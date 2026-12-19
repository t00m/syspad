//! Tasks view of the left panel: open records and task boxes not ticked yet, across all notes.

use eframe::egui;

use super::SyspadApp;
use crate::session::Action;
use crate::store::NoteMeta;
use crate::tasks::OpenWork;

/// Cached open work, for an index generation, and the text of the view's filter.
#[derive(Default)]
pub(super) struct TasksState {
    work: Option<(u64, OpenWork)>,
    pub query: String,
    pub focus: bool,
}

/// Title of a note for a row: its heading text, or its file name.
fn title(meta: &NoteMeta) -> String {
    let t = crate::links::plain_title(&meta.title);
    if t.is_empty() { meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned() } else { t.to_string() }
}

fn matches(query: &str, parts: &[&str]) -> bool {
    let q = crate::search::fold(query.trim());
    q.is_empty() || parts.iter().any(|p| crate::search::fold(p).contains(&q))
}

/// A heading of the view with its count.
fn section(ui: &mut egui::Ui, name: &str, n: usize) {
    ui.add_space(4.0);
    ui.strong(format!("{name} ({n})"));
}

/// A two-line row, as wide as the panel: the main text, then a weak line.
fn row(ui: &mut egui::Ui, main: &str, sub: &str) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let small = egui::TextStyle::Small.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    job.append(main, 0.0, egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER));
    job.append(&format!("\n{sub}"), 0.0, egui::TextFormat::simple(small, ui.visuals().weak_text_color()));
    job.wrap.max_width = ui.available_width();
    let width = ui.available_width().max(ui.spacing().interact_size.x);
    ui.add(egui::Button::selectable(false, job).min_size(egui::vec2(width, 0.0)))
}

pub(super) fn list(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    if app.tasks.work.as_ref().is_none_or(|(g, _)| *g != app.index_gen) {
        app.tasks.work = Some((app.index_gen, app.index.open_work()));
    }
    let edit = egui::TextEdit::singleline(&mut app.tasks.query).hint_text("Filter tasks").desired_width(f32::INFINITY);
    let resp = ui.add(edit);
    if std::mem::take(&mut app.tasks.focus) {
        resp.request_focus();
    }
    let query = app.tasks.query.clone();
    let Some((_, work)) = &app.tasks.work else { return };
    let mut open: Option<(NoteMeta, Option<usize>)> = None;
    egui::ScrollArea::vertical().id_salt("tasks-list").show(ui, |ui| {
        let records: Vec<_> = work
            .records
            .iter()
            .filter(|r| matches(&query, &[&title(&r.meta), &r.meta.project, &r.work, &r.status, r.priority.as_deref().unwrap_or("")]))
            .collect();
        section(ui, "Open records", records.len());
        if records.is_empty() {
            let tip = "A Change, Incident, Task or Meeting whose Status is New, Open, Draft or Planned shows here.";
            ui.add(egui::Label::new(egui::RichText::new(tip).weak()).wrap());
        }
        for r in records {
            let priority = r.priority.as_deref().map(|p| format!(" · {p}")).unwrap_or_default();
            let sub = format!("{} · {}{priority} · {} · {}", r.work, r.status, r.meta.project, r.meta.timestamp.format("%Y-%m-%d"));
            if row(ui, &title(&r.meta), &sub).clicked() {
                open = Some((r.meta.clone(), None));
            }
        }
        ui.separator();
        let boxes: Vec<_> = work
            .boxes
            .iter()
            .map(|(meta, lines)| {
                let head = [title(meta), meta.project.clone()];
                let kept: Vec<_> = lines.iter().filter(|t| matches(&query, &[&t.text, &head[0], &head[1]])).collect();
                (meta, kept)
            })
            .filter(|(_, kept)| !kept.is_empty())
            .collect();
        section(ui, "Open boxes", boxes.iter().map(|(_, k)| k.len()).sum());
        if boxes.is_empty() {
            ui.add(egui::Label::new(egui::RichText::new("Unticked `- [ ]` boxes of every note show here.").weak()).wrap());
        }
        for (meta, lines) in boxes {
            ui.add(egui::Label::new(egui::RichText::new(format!("{} · {}", title(meta), meta.project)).weak()).truncate());
            for t in lines {
                let text = if t.text.is_empty() { "(empty)".to_string() } else { format!("☐ {}", t.text) };
                let width = ui.available_width().max(ui.spacing().interact_size.x);
                let button = egui::Button::selectable(false, text).wrap().min_size(egui::vec2(width, 0.0));
                if ui.add(button).on_hover_text("Open the note at this box").clicked() {
                    open = Some((meta.clone(), Some(t.at)));
                }
            }
        }
    });
    if let Some((meta, at)) = open {
        let path = meta.path.clone();
        app.request(Action::Open { meta, edit: false, query: String::new() }, &ctx);
        if app.session.meta.as_ref().is_some_and(|m| m.path == path) {
            app.goto = at;
        }
    }
}

//! Tasks view of the left panel: a tree of open records, by type of work, and of task boxes not ticked yet, by note.

use eframe::egui;

use super::sidebar::RowAction;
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

/// A node of the tree, with its count. While the filter has text, every node shows open. Returns its header.
fn node(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    name: &str,
    n: usize,
    open: bool,
    filtering: bool,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let header = egui::CollapsingHeader::new(format!("{name} ({n})")).id_salt(id).default_open(open);
    let header = if filtering { header.open(Some(true)) } else { header };
    header.show(ui, add).header_response
}

/// What the note menus of the view need: bookmarks and the repositories a note can move to.
struct Menus<'a> {
    bookmarks: &'a crate::bookmarks::Bookmarks,
    targets: Vec<(usize, String)>,
}

impl Menus<'_> {
    /// The note menu on a right click, as in the Notes view, with Show in Notes.
    fn attach(&self, resp: &egui::Response, meta: &NoteMeta, clicked: &mut Option<RowAction>) {
        let marked = self.bookmarks.contains(&meta.path);
        resp.context_menu(|ui| super::sidebar::note_menu(ui, meta, marked, &self.targets, false, clicked));
    }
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
    let menus = Menus { bookmarks: &app.bookmarks, targets: super::transfer::targets(app) };
    let Some((_, work)) = &app.tasks.work else { return };
    let mut open: Option<(NoteMeta, Option<usize>)> = None;
    let mut action: Option<RowAction> = None;
    egui::ScrollArea::vertical().id_salt("tasks-list").show(ui, |ui| {
        let filtering = !query.trim().is_empty();
        let records: Vec<_> = work
            .records
            .iter()
            .filter(|r| matches(&query, &[&title(&r.meta), &r.meta.project, &r.work, &r.status, r.priority.as_deref().unwrap_or("")]))
            .collect();
        node(ui, "tasks-records", "Open records", records.len(), true, filtering, |ui| {
            if records.is_empty() {
                let tip = "A Change, Incident, Task or Meeting whose Status is New, Open, Draft or Planned shows here.";
                ui.add(egui::Label::new(egui::RichText::new(tip).weak()).wrap());
            }
            // One node per type of work, in the order of the types; the records keep their order.
            for work in crate::tasks::RECORD_WORK {
                let of: Vec<_> = records.iter().filter(|r| r.work == *work).collect();
                if of.is_empty() {
                    continue;
                }
                node(ui, ("tasks-records", *work), work, of.len(), false, filtering, |ui| {
                    for r in of {
                        let priority = r.priority.as_deref().map(|p| format!(" · {p}")).unwrap_or_default();
                        let sub = format!("{} · {}{priority} · {} · {}", r.work, r.status, r.meta.project, r.meta.timestamp.format("%Y-%m-%d"));
                        let resp = row(ui, &title(&r.meta), &sub);
                        menus.attach(&resp, &r.meta, &mut action);
                        if resp.clicked() {
                            open = Some((r.meta.clone(), None));
                        }
                    }
                });
            }
        });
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
        node(ui, "tasks-boxes", "Open boxes", boxes.iter().map(|(_, k)| k.len()).sum(), true, filtering, |ui| {
            if boxes.is_empty() {
                ui.add(egui::Label::new(egui::RichText::new("Unticked `- [ ]` boxes of every note show here.").weak()).wrap());
            }
            // One node per note.
            for (meta, lines) in boxes {
                let name = format!("{} · {}", title(meta), meta.project);
                let header = node(ui, ("tasks-boxes", &meta.path), &name, lines.len(), false, filtering, |ui| {
                    for t in lines {
                        let text = if t.text.is_empty() { "(empty)".to_string() } else { format!("☐ {}", t.text) };
                        let width = ui.available_width().max(ui.spacing().interact_size.x);
                        let button = egui::Button::selectable(false, text).wrap().min_size(egui::vec2(width, 0.0));
                        let resp = ui.add(button).on_hover_text("Open the note at this box");
                        menus.attach(&resp, meta, &mut action);
                        if resp.clicked() {
                            open = Some((meta.clone(), Some(t.at)));
                        }
                    }
                });
                menus.attach(&header, meta, &mut action);
            }
        });
    });
    if let Some(action) = action {
        super::sidebar::run_row_action(app, action, &ctx);
    }
    if let Some((meta, at)) = open {
        let path = meta.path.clone();
        app.request(Action::Open { meta, edit: false, query: String::new() }, &ctx);
        if app.session.meta.as_ref().is_some_and(|m| m.path == path) {
            app.goto = at;
        }
    }
}

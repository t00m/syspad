//! Tasks view of the left panel: a tree of open records, by type of work, and of task boxes not ticked yet, by note.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};

use eframe::egui;

use super::sidebar::RowAction;
use super::SyspadApp;
use crate::session::Action;
use crate::store::NoteMeta;
use crate::tasks::OpenWork;

/// Pairs of notes, by path.
type Pairs = Vec<(PathBuf, PathBuf)>;

/// Cached open work, for an index generation, and the text of the view's filter.
#[derive(Default)]
pub(super) struct TasksState {
    work: Option<(u64, OpenWork)>,
    /// Notes that need care, for an index generation and a day.
    care: Option<((u64, chrono::NaiveDate), crate::care::Care)>,
    /// Near copies, the index generation they are for, and the search for newer ones.
    copies: Pairs,
    copies_gen: Option<u64>,
    copies_job: Option<(u64, Receiver<Pairs>)>,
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
    agent: bool,
}

impl Menus<'_> {
    /// The note menu on a right click, as in the Notes view, with Show in Notes.
    fn attach(&self, resp: &egui::Response, meta: &NoteMeta, clicked: &mut Option<RowAction>) {
        let marked = self.bookmarks.contains(&meta.path);
        resp.context_menu(|ui| super::sidebar::note_menu(ui, meta, marked, &self.targets, false, self.agent, clicked));
    }
}

/// A two-line row, as wide as the panel: the main text, then a weak line, or one in `color`.
fn row(ui: &mut egui::Ui, main: &str, sub: &str, color: Option<egui::Color32>) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let small = super::sidebar::second_font(ui);
    let mut job = egui::text::LayoutJob::default();
    job.append(main, 0.0, egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER));
    let color = color.unwrap_or(ui.visuals().weak_text_color());
    job.append(&format!("\n{sub}"), 0.0, egui::TextFormat::simple(small, color));
    job.wrap.max_width = ui.available_width();
    let width = ui.available_width().max(ui.spacing().interact_size.x);
    ui.add(egui::Button::selectable(false, job).min_size(egui::vec2(width, 0.0)))
}

/// The open work of the notes, read again when the notes changed.
pub(super) fn open_work(app: &mut SyspadApp) -> &OpenWork {
    if app.tasks.work.as_ref().is_none_or(|(g, _)| *g != app.index_gen) {
        app.tasks.work = Some((app.index_gen, app.index.open_work()));
    }
    &app.tasks.work.as_ref().expect("just set").1
}

/// Keeps the notes that need care up to date. Near copies are looked for in a thread, one search at a time.
fn refresh_care(app: &mut SyspadApp, ctx: &egui::Context) {
    let (generation, now) = (app.index_gen, super::now());
    match app.tasks.copies_job.as_ref().map(|(g, job)| (*g, job.try_recv())) {
        Some((g, Ok(found))) => {
            app.tasks.copies = found;
            app.tasks.copies_gen = Some(g);
            (app.tasks.copies_job, app.tasks.care) = (None, None);
        }
        Some((g, Err(TryRecvError::Disconnected))) => (app.tasks.copies_job, app.tasks.copies_gen) = (None, Some(g)),
        Some((_, Err(TryRecvError::Empty))) | None => {}
    }
    if app.tasks.copies_job.is_none() && app.tasks.copies_gen != Some(generation) {
        let (send, job) = std::sync::mpsc::channel();
        let (words, ctx) = (app.index.words(), ctx.clone());
        std::thread::spawn(move || {
            let _ = send.send(crate::care::copies(&words));
            ctx.request_repaint();
        });
        app.tasks.copies_job = Some((generation, job));
    }
    let key = (generation, now.date());
    if app.tasks.care.as_ref().is_none_or(|(k, _)| *k != key) {
        app.tasks.care = Some((key, app.index.care(now, &app.tasks.copies)));
    }
}

/// Open records due today or before.
pub(super) fn due_count(app: &mut SyspadApp) -> usize {
    let today = super::now().date();
    open_work(app).records.iter().filter(|r| r.is_due(today)).count()
}

/// In the status bar, while records are due: how many, in the warning color. A click shows the Tasks view.
pub(super) fn due_reminder(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let n = due_count(app);
    if n == 0 {
        return;
    }
    let text = egui::RichText::new(format!("{} {}", egui_phosphor::regular::ALARM, crate::tr!("tasks-due-count", n = n)));
    let button = egui::Button::new(text.color(ui.visuals().warn_fg_color)).frame(false);
    if ui.add(button).on_hover_text(crate::tr!("tasks-due-count-hover")).clicked() {
        super::sidebar::show_view(app, super::sidebar::Tab::Tasks);
    }
    ui.separator();
}

/// When a record is due, in words, and the color that says how late it is: red when late, orange today.
pub(super) fn due_text(ui: &egui::Ui, due: chrono::NaiveDate, today: chrono::NaiveDate) -> (String, Option<egui::Color32>) {
    let days = (due - today).num_days();
    let late = days.abs();
    match days {
        ..0 => (crate::tr!("tasks-late", n = late), Some(ui.visuals().error_fg_color)),
        0 => (crate::tr!("tasks-due-today"), Some(ui.visuals().warn_fg_color)),
        1..=14 => (crate::tr!("tasks-due-in", n = days), None),
        // Far away, a date says more than a number of days.
        _ => (crate::tr!("tasks-due-on", day = due.format("%Y-%m-%d").to_string()), None),
    }
}

pub(super) fn list(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    open_work(app);
    let today = super::now().date();
    refresh_care(app, &ctx);
    let edit = egui::TextEdit::singleline(&mut app.tasks.query).hint_text(crate::tr!("tasks-filter")).desired_width(f32::INFINITY);
    let resp = ui.add(edit);
    if std::mem::take(&mut app.tasks.focus) {
        resp.request_focus();
    }
    let query = app.tasks.query.clone();
    let menus = Menus { bookmarks: &app.bookmarks, targets: super::transfer::targets(app), agent: app.desktop.agent.is_some() };
    let (Some((_, work)), Some((_, care))) = (&app.tasks.work, &app.tasks.care) else { return };
    let mut open: Option<(NoteMeta, Option<usize>)> = None;
    let mut action: Option<RowAction> = None;
    egui::ScrollArea::vertical().id_salt("tasks-list").show(ui, |ui| {
        let filtering = !query.trim().is_empty();
        let records: Vec<_> = work
            .records
            .iter()
            .filter(|r| matches(&query, &[&title(&r.meta), &r.meta.project, &r.work, &r.status, r.priority.as_deref().unwrap_or("")]))
            .collect();
        // Records with a Due date, the earliest first, above everything else.
        let mut due: Vec<_> = records.iter().filter(|r| r.due.is_some()).collect();
        due.sort_by_key(|r| r.due);
        if !due.is_empty() {
            node(ui, "tasks-due", &crate::tr!("tasks-due"), due.len(), true, filtering, |ui| {
                for r in due {
                    let (when, color) = due_text(ui, r.due.expect("filtered"), today);
                    let sub = format!("{when} · {} · {} · {}", r.work, r.status, r.meta.project);
                    let day = r.due.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default();
                    let resp = row(ui, &title(&r.meta), &sub, color).on_hover_text(crate::tr!("tasks-due-on", day = day));
                    menus.attach(&resp, &r.meta, &mut action);
                    if resp.clicked() {
                        open = Some((r.meta.clone(), None));
                    }
                }
            });
        }
        // Each record shows once: those with a due date are above.
        let all_due = !records.is_empty() && records.iter().all(|r| r.due.is_some());
        let records: Vec<_> = records.into_iter().filter(|r| r.due.is_none()).collect();
        let mut others = |ui: &mut egui::Ui| _ = node(ui, "tasks-records", &crate::tr!("tasks-records"), records.len(), true, filtering, |ui| {
            if records.is_empty() {
                let tip = crate::tr!("tasks-records-tip");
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
                        let resp = row(ui, &title(&r.meta), &sub, None);
                        menus.attach(&resp, &r.meta, &mut action);
                        if resp.clicked() {
                            open = Some((r.meta.clone(), None));
                        }
                    }
                });
            }
        });
        if !all_due {
            others(ui);
        }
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
        node(ui, "tasks-boxes", &crate::tr!("tasks-boxes"), boxes.iter().map(|(_, k)| k.len()).sum(), true, filtering, |ui| {
            if boxes.is_empty() {
                ui.add(egui::Label::new(egui::RichText::new(crate::tr!("tasks-boxes-tip")).weak()).wrap());
            }
            // One node per note.
            for (meta, lines) in boxes {
                let name = format!("{} · {}", title(meta), meta.project);
                let header = node(ui, ("tasks-boxes", &meta.path), &name, lines.len(), false, filtering, |ui| {
                    for t in lines {
                        let text = if t.text.is_empty() { "(empty)".to_string() } else { format!("☐ {}", t.text) };
                        let width = ui.available_width().max(ui.spacing().interact_size.x);
                        let button = egui::Button::selectable(false, text).wrap().min_size(egui::vec2(width, 0.0));
                        let resp = ui.add(button).on_hover_text(crate::tr!("tasks-open-box"));
                        menus.attach(&resp, meta, &mut action);
                        if resp.clicked() {
                            open = Some((meta.clone(), Some(t.at)));
                        }
                    }
                });
                menus.attach(&header, meta, &mut action);
            }
        });
        if care.count() == 0 {
            return;
        }
        // Each row: the note, and what is wrong with it.
        let old = |list: &[(NoteMeta, i64)], text: &dyn Fn(i64) -> String| list.iter().map(|(m, d)| (m.clone(), text(*d))).collect::<Vec<_>>();
        let groups = [
            ("drafts", crate::tr!("tasks-care-drafts"), old(&care.drafts, &|days| crate::tr!("tasks-care-draft", n = days))),
            ("records", crate::tr!("tasks-care-records"), old(&care.records, &|days| crate::tr!("tasks-care-record", n = days))),
            (
                "copies",
                crate::tr!("tasks-care-copies"),
                care.copies.iter().map(|(older, newer)| (newer.clone(), crate::tr!("tasks-care-copy", title = title(older)))).collect(),
            ),
        ];
        let groups = groups.map(|(id, name, rows)| {
            let rows: Vec<_> = rows.into_iter().filter(|(m, sub)| matches(&query, &[&title(m), &m.project, sub])).collect();
            (id, name, rows)
        });
        node(ui, "tasks-care", &crate::tr!("tasks-care"), groups.iter().map(|(_, _, r)| r.len()).sum(), false, filtering, |ui| {
            for (id, name, rows) in groups.iter().filter(|(_, _, rows)| !rows.is_empty()) {
                node(ui, ("tasks-care", *id), name, rows.len(), false, filtering, |ui| {
                    for (i, (meta, sub)) in rows.iter().enumerate() {
                        let resp = ui.push_id(i, |ui| row(ui, &title(meta), &format!("{sub} · {}", meta.project), None)).inner;
                        menus.attach(&resp, meta, &mut action);
                        if resp.clicked() {
                            open = Some((meta.clone(), None));
                        }
                    }
                });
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

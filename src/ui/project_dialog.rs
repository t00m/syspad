//! The "Set project" window: gives the selected notes one project by renaming their files.

use eframe::egui;

use super::SyspadApp;
use crate::picker::PickerState;
use crate::session::Action;
use crate::store::NoteMeta;

/// Most suggestions shown under the field.
const MAX_SUGGESTIONS: usize = 8;

pub(super) struct ProjectDialog {
    notes: Vec<NoteMeta>,
    picker: PickerState,
    focus: bool,
}

/// Opens the window for these notes, with an empty field.
pub(super) fn open(app: &mut SyspadApp, notes: Vec<NoteMeta>) {
    app.project_dialog = Some(ProjectDialog { notes, picker: PickerState::default(), focus: true });
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(d) = &mut app.project_dialog else { return };
    let matches: Vec<String> = d.picker.matches(&app.projects).into_iter().take(MAX_SUGGESTIONS).collect();
    let (mut set, mut cancel) = (false, false);
    let modal = egui::Modal::new(egui::Id::unique("set-project")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.heading(crate::tr!("set-project-title", n = d.notes.len()));
        let label = ui.label(crate::tr!("editor-project"));
        let edit = egui::TextEdit::singleline(&mut d.picker.input).hint_text(crate::tr!("set-project-hint")).desired_width(f32::INFINITY);
        let resp = ui.add(edit).labelled_by(label.id);
        if std::mem::take(&mut d.focus) {
            resp.request_focus();
        }
        if resp.changed() {
            d.picker.highlight = None;
        }
        if resp.has_focus() {
            let (down, up) = ui.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown), i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)));
            if down {
                d.picker.move_highlight(1, matches.len());
            }
            if up {
                d.picker.move_highlight(-1, matches.len());
            }
        }
        set = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        // The known projects that match, to click or pick with Up, Down and Enter.
        for (i, name) in matches.iter().enumerate() {
            if ui.add(egui::Button::selectable(d.picker.highlight == Some(i), name).truncate()).clicked() {
                d.picker.input = name.clone();
                d.picker.highlight = None;
                d.focus = true;
            }
        }
        ui.label(egui::RichText::new(crate::tr!("set-project-help")).weak());
        ui.horizontal(|ui| {
            set |= ui.button(crate::tr!("set-project-set")).clicked();
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    cancel |= modal.should_close();
    if set {
        let project = d.picker.accept(&app.projects);
        let notes = std::mem::take(&mut d.notes);
        app.project_dialog = None;
        app.request(Action::SetProject(notes, project), ctx);
    } else if cancel {
        app.project_dialog = None;
    }
}

/// A project that gets notes from a stricter one, and has no choice of its own, becomes as strict.
fn keep_closed(notes_dir: &std::path::Path, old: &str, new: &str) -> std::io::Result<()> {
    let mut access = crate::access::Access::load(notes_dir);
    if access.projects.contains_key(new) || access.level(old) >= access.level(new) {
        return Ok(());
    }
    access.set(new, access.level(old));
    access.save(notes_dir)
}

/// Renames each note, oldest first, to the project. Stops at the first that fails and says why.
pub(super) fn apply(app: &mut SyspadApp, mut notes: Vec<NoteMeta>, typed: &str) {
    let project = crate::naming::sanitize_project(typed);
    notes.sort_by_key(|n| n.timestamp);
    let mut done = 0;
    let mut problems = Vec::new();
    for meta in notes {
        let meta = super::retime::current(app, meta);
        match app.store.set_project(&meta, &project) {
            Ok(new) if new.path == meta.path => {}
            Ok(new) => {
                done += 1;
                if let Err(e) = keep_closed(app.store.dir(), &meta.project, &project) {
                    problems.push(crate::tr!("ai-cant-save", error = e.to_string()));
                }
                let (bookmarks, _) = app.renamed(&meta.path, new);
                if let Err(e) = bookmarks {
                    problems.push(crate::tr!("retime-no-bookmarks", error = e.to_string()));
                }
            }
            Err(e) => {
                let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                problems.push(crate::tr!("set-project-cant", name = name, error = e.to_string()));
                break;
            }
        }
    }
    let head = (done > 0).then(|| crate::tr!("set-project-done", n = done, project = project.clone()));
    app.status = Some(head.into_iter().chain(problems).collect::<Vec<_>>().join(". "));
}

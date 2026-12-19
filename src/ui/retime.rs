//! The "Change timestamp" window: gives a saved note another date and time by renaming its file.

use std::io;
use std::path::Path;

use eframe::egui;

use super::SyspadApp;
use crate::naming::{parse_typed, TYPED_FORMAT};
use crate::store::{sort_notes, NoteMeta};

pub(super) const BAD_FORM: &str = "Use the form YYYY-MM-DD HH:MM:SS";

pub(super) struct RetimeDialog {
    pub(super) meta: NoteMeta,
    pub(super) input: String,
    error: Option<String>,
    focus: bool,
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The note as it is now: a save just before may have renamed it by its project, and then the open note is the one meant.
pub(super) fn current(app: &SyspadApp, meta: NoteMeta) -> NoteMeta {
    match &app.session.meta {
        Some(m) if !meta.path.exists() && m.timestamp == meta.timestamp && m.sep == meta.sep && m.path.parent() == meta.path.parent() => m.clone(),
        _ => meta,
    }
}

/// Opens the window for this note, with its timestamp to edit.
pub(super) fn open(app: &mut SyspadApp, meta: NoteMeta) {
    let meta = current(app, meta);
    let input = meta.timestamp.format(TYPED_FORMAT).to_string();
    app.retime_dialog = Some(RetimeDialog { meta, input, error: None, focus: true });
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(d) = &mut app.retime_dialog else { return };
    let (mut change, mut cancel) = (false, false);
    let modal = egui::Modal::new(egui::Id::unique("retime")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("Change timestamp");
        ui.label(file_name(&d.meta.path));
        ui.horizontal(|ui| {
            let label = ui.label("Timestamp:");
            let resp = ui.add(egui::TextEdit::singleline(&mut d.input).desired_width(f32::INFINITY)).labelled_by(label.id);
            if std::mem::take(&mut d.focus) {
                resp.request_focus();
            }
            change = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        });
        ui.label(egui::RichText::new("YYYY-MM-DD HH:MM:SS. The file is renamed; its text stays as it is.").weak());
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.horizontal(|ui| {
            change |= ui.button("Change").clicked();
            cancel = ui.button("Cancel").clicked();
        });
    });
    cancel |= modal.should_close();
    if change {
        let (meta, input) = (d.meta.clone(), d.input.clone());
        let result = match parse_typed(&input) {
            None => Err(BAD_FORM.to_string()),
            Some(ts) => app.store.retime(&meta, ts).map_err(|e| match e.kind() {
                io::ErrorKind::AlreadyExists => e.to_string(),
                _ => format!("Can't change the timestamp of {}: {e}", file_name(&meta.path)),
            }),
        };
        match result {
            Ok(new) => {
                app.retime_dialog = None;
                if new.path != meta.path {
                    app.retimed(&meta.path, new);
                }
            }
            Err(e) => {
                if let Some(d) = &mut app.retime_dialog {
                    d.error = Some(e);
                    // Back to the field, so it can be fixed at once.
                    d.focus = true;
                }
            }
        }
    } else if cancel {
        app.retime_dialog = None;
    }
}

impl SyspadApp {
    /// Updates tabs, lists, bookmarks and git after a note got another timestamp.
    fn retimed(&mut self, old: &Path, new: NoteMeta) {
        self.renamed_in_tabs(old, &new);
        self.sidebar.days.reveal(new.timestamp.date());
        self.sidebar.selection.renamed(old, &new.path);
        if let Some(path) = self.files.iter_mut().flat_map(|f| &mut f.notes).find(|p| *p == old) {
            path.clone_from(&new.path);
        }
        let text = self.store.load_lossy(&new.path);
        self.index.replace(Some(old), &new, &text);
        self.notes.retain(|n| n.path != old);
        self.notes.push(new.clone());
        sort_notes(&mut self.notes);
        self.lists_changed();
        self.status = Some(format!("Renamed {} to {}", file_name(old), file_name(&new.path)));
        if let Err(e) = self.bookmarks.rename(old, &new.path) {
            self.status = Some(format!("Changed the timestamp, but couldn't update bookmarks: {e}"));
        }
        self.commit_saved(Some(old), &new.path);
        if let Some(done) = self.relink(old, &new.path) {
            self.status = Some(format!("{}, {done}", self.status.clone().unwrap_or_default()));
        }
    }
}

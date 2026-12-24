//! The "Change timestamp" window: gives a saved note another date and time by renaming its file.

use std::io;
use std::path::Path;

use eframe::egui;

use super::SyspadApp;
use crate::naming::{parse_typed, TYPED_FORMAT};
use crate::store::{sort_notes, NoteMeta};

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
        ui.heading(crate::tr!("retime-title"));
        ui.label(file_name(&d.meta.path));
        ui.horizontal(|ui| {
            let label = ui.label(crate::tr!("retime-label"));
            let resp = ui.add(egui::TextEdit::singleline(&mut d.input).desired_width(f32::INFINITY)).labelled_by(label.id);
            if std::mem::take(&mut d.focus) {
                resp.request_focus();
            }
            change = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        });
        ui.label(egui::RichText::new(crate::tr!("retime-help")).weak());
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.horizontal(|ui| {
            change |= ui.button(crate::tr!("retime-change")).clicked();
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    cancel |= modal.should_close();
    if change {
        let (meta, input) = (d.meta.clone(), d.input.clone());
        let result = match parse_typed(&input) {
            None => Err(crate::tr!("retime-bad-form")),
            Some(ts) => app.store.retime(&meta, ts).map_err(|e| match e.kind() {
                io::ErrorKind::AlreadyExists => e.to_string(),
                _ => crate::tr!("retime-cant", name = file_name(&meta.path).to_string(), error = e.to_string()),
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
        let new_path = new.path.clone();
        let (bookmarks, links) = self.renamed(old, new);
        self.status = Some(crate::tr!("retime-renamed", old = file_name(old).to_string(), new = file_name(&new_path).to_string()));
        if let Err(e) = bookmarks {
            self.status = Some(crate::tr!("retime-no-bookmarks", error = e.to_string()));
        }
        if let Some(done) = links {
            self.status = Some(format!("{}, {done}", self.status.clone().unwrap_or_default()));
        }
    }

    /// Updates tabs, lists, bookmarks, git and links after a note's file got another name.
    /// Returns the result of the bookmark update and what was done to links.
    pub(super) fn renamed(&mut self, old: &Path, new: NoteMeta) -> (io::Result<()>, Option<String>) {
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
        let bookmarks = self.bookmarks.rename(old, &new.path);
        self.commit_saved(Some(old), &new.path);
        (bookmarks, self.relink(old, &new.path))
    }
}

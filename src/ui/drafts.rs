//! Drafts of the unsaved note: written while it is unsaved, offered back after a crash.

use std::path::PathBuf;

use eframe::egui;

use super::SyspadApp;
use crate::drafts::{Draft, Writer};

impl SyspadApp {
    /// Keeps drafts of this notes folder in a folder of their own in `root`.
    pub(super) fn use_drafts(&mut self, root: PathBuf) {
        // The text of the old folder is saved or discarded by now.
        if let Some(old) = &mut self.draft {
            old.tick(0.0, None);
        }
        let writer = Writer::new(root.clone(), self.store.dir());
        // Drafts here are from runs that ended without saving.
        self.found_drafts = crate::drafts::list(writer.dir());
        self.draft = Some(writer);
        self.drafts_root = Some(root);
    }

    /// Opens a draft in the editor as unsaved text, in its note if that still exists.
    fn restore_draft(&mut self, draft: Draft) {
        let path = draft.note.as_ref().map(|n| self.store.dir().join(n));
        let meta = path.and_then(|p| self.notes.iter().find(|n| n.path == p).cloned());
        match meta {
            Some(meta) => self.open_note(meta),
            None => {
                if !self.session.is_blank() {
                    self.add_tab();
                }
                self.picker = super::picker_for(&draft.project);
                self.session.project = draft.project.clone();
            }
        }
        self.session.text = draft.text;
        self.session.mark_typing(super::now());
        self.preview = false;
        self.focus_editor = true;
    }

    /// Writes the draft when due, or deletes it once nothing is unsaved.
    pub(super) fn draft_tick(&mut self, now: f64) {
        let Some(writer) = &mut self.draft else { return };
        let draft = self.session.needs_save().then(|| Draft {
            note: self.session.meta.as_ref().and_then(|m| m.path.file_name()).map(|n| n.to_string_lossy().into_owned()),
            project: self.session.project.clone(),
            time: super::now(),
            text: self.session.text.clone(),
        });
        if let Some(message) = writer.tick(now, draft) {
            self.status = Some(message);
        }
    }
}

/// Row of the start dialog: note or "New note", project, time.
fn row_label(draft: &Draft) -> String {
    let name = draft.note.as_deref().unwrap_or(super::tabs::BLANK);
    format!("{name} · {} · {}", draft.project, draft.time.format("%Y-%m-%d %H:%M"))
}

/// Offers the drafts that earlier runs left behind.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.found_drafts.is_empty() {
        return;
    }
    let (mut restore, mut discard, mut all, mut later) = (None, None, false, false);
    egui::Modal::new(egui::Id::unique("drafts")).show(ctx, |ui| {
        ui.heading("Unsaved text found");
        ui.label("syspad closed before this text was saved. Restore opens one of them as an unsaved note.");
        egui::Grid::new("draft-rows").num_columns(3).show(ui, |ui| {
            for (i, (_, draft)) in app.found_drafts.iter().enumerate() {
                ui.label(row_label(draft));
                if ui.button("Restore").clicked() {
                    restore = Some(i);
                }
                if ui.button("Discard").clicked() {
                    discard = Some(i);
                }
                ui.end_row();
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            all = ui.button("Discard all").clicked();
            later = ui.button("Later").on_hover_text("Keep them for the next start").clicked();
        });
    });
    if let Some(i) = restore {
        let (file, draft) = app.found_drafts.remove(i);
        let _ = std::fs::remove_file(file);
        app.restore_draft(draft);
        // The others stay on disk for the next start: only one note can be unsaved.
        app.found_drafts.clear();
    }
    if let Some(i) = discard {
        let (file, _) = app.found_drafts.remove(i);
        let _ = std::fs::remove_file(file);
    }
    if all {
        for (file, _) in app.found_drafts.drain(..) {
            let _ = std::fs::remove_file(file);
        }
    }
    if later {
        app.found_drafts.clear();
    }
}

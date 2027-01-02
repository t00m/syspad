//! Drafts of unsaved notes, one per tab: written while a tab is unsaved, offered back after a crash.

use std::path::PathBuf;

use eframe::egui;

use super::SyspadApp;
use crate::drafts::{Draft, Writer};

impl SyspadApp {
    /// Keeps drafts of this notes folder in a folder of their own in `root`.
    pub(super) fn use_drafts(&mut self, root: PathBuf) {
        // The text of the old folder is saved or discarded by now.
        for (_, mut old) in self.draft_writers.drain() {
            old.tick(0.0, None);
        }
        let dir = root.join(crate::drafts::folder_id(self.store.dir()));
        // Drafts here are from runs that ended without saving.
        self.found_drafts = crate::drafts::list(&dir);
        self.drafts_dir = Some(dir);
        self.drafts_root = Some(root);
    }

    /// Opens a draft in the editor as unsaved text, in its note if that still exists.
    fn restore_draft(&mut self, draft: Draft) {
        // A draft of a file outside the notes folder holds its full path.
        if let Some(file) = draft.note.as_deref().map(std::path::Path::new).filter(|p| p.is_absolute())
            && self.open_outside(file.to_path_buf()).is_ok()
        {
            self.session.text = draft.text;
            return;
        }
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

    /// Writes the draft of each unsaved tab when due, and deletes it once the tab is saved, discarded or closed.
    pub(super) fn draft_tick(&mut self, now: f64) {
        let Some(root) = self.drafts_root.clone() else { return };
        let mut messages = Vec::new();
        self.draft_writers.retain(|id, writer| {
            let open = self.tabs.iter().any(|t| t.id == *id);
            if !open {
                messages.extend(writer.tick(now, None));
            }
            open
        });
        for i in 0..self.tabs.len() {
            let session = self.tab_session(i);
            let draft = session.needs_save().then(|| Draft {
                note: session.meta.as_ref().and_then(|m| m.path.file_name()).map(|n| n.to_string_lossy().into_owned())
                    .or(session.outside().map(|p| p.to_string_lossy().into_owned())),
                project: session.project.clone(),
                time: super::now(),
                text: session.text.clone(),
            });
            let id = self.tabs[i].id;
            if draft.is_none() && !self.draft_writers.contains_key(&id) {
                continue;
            }
            let notes_dir = self.store.dir().to_path_buf();
            let writer = self.draft_writers.entry(id).or_insert_with(|| Writer::new(root.clone(), &notes_dir, id));
            messages.extend(writer.tick(now, draft));
        }
        if let Some(message) = messages.pop() {
            self.status = Some(message);
        }
    }
}

/// Row of the start dialog: note or "New note", project, time.
fn row_label(draft: &Draft) -> String {
    let name = draft.note.clone().unwrap_or_else(|| crate::tr!("tabs-new-note"));
    format!("{name} · {} · {}", draft.project, draft.time.format("%Y-%m-%d %H:%M"))
}

/// Offers the drafts that earlier runs left behind.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.found_drafts.is_empty() {
        return;
    }
    let (mut restore, mut discard, mut all, mut later) = (None, None, false, false);
    egui::Modal::new(egui::Id::unique("drafts")).show(ctx, |ui| {
        ui.heading(crate::tr!("drafts-title"));
        ui.label(crate::tr!("drafts-about"));
        egui::Grid::new("draft-rows").num_columns(3).show(ui, |ui| {
            for (i, (_, draft)) in app.found_drafts.iter().enumerate() {
                ui.label(row_label(draft));
                if ui.button(crate::tr!("drafts-restore")).clicked() {
                    restore = Some(i);
                }
                if ui.button(crate::tr!("drafts-discard")).clicked() {
                    discard = Some(i);
                }
                ui.end_row();
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            all = ui.button(crate::tr!("drafts-discard-all")).clicked();
            later = ui.button(crate::tr!("drafts-later")).on_hover_text(crate::tr!("drafts-later-hover")).clicked();
        });
    });
    if let Some(i) = restore {
        let (file, draft) = app.found_drafts.remove(i);
        let _ = std::fs::remove_file(file);
        // The others stay offered: each restored draft gets a tab of its own.
        app.restore_draft(draft);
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

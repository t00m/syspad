//! Drafts of the unsaved note: written while it is unsaved, offered back after a crash.

use std::path::PathBuf;

use super::SyspadApp;
use crate::drafts::{Draft, Writer};

impl SyspadApp {
    /// Keeps drafts of this notes folder in a folder of their own in `root`.
    pub(super) fn use_drafts(&mut self, root: PathBuf) {
        // The text of the old folder is saved or discarded by now.
        if let Some(old) = &mut self.draft {
            old.tick(0.0, None);
        }
        self.draft = Some(Writer::new(root.clone(), self.store.dir()));
        self.drafts_root = Some(root);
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

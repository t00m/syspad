//! The note being edited and the unsaved-changes guard.

use chrono::NaiveDateTime;

use crate::naming::sanitize_project;
use crate::store::{NoteMeta, NoteStore, SaveError};

/// Something that would replace or drop the current note.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    New,
    Open(NoteMeta),
    Edit(NoteMeta),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Save,
    Discard,
    Cancel,
}

pub struct Session {
    pub meta: Option<NoteMeta>,
    pub timestamp: NaiveDateTime,
    pub text: String,
    pub project: String,
    saved_text: String,
    saved_project: String,
    started: bool,
    pub pending: Option<Action>,
}

impl Session {
    pub fn new(now: NaiveDateTime) -> Self {
        Self {
            meta: None,
            timestamp: now,
            text: String::new(),
            project: String::new(),
            saved_text: String::new(),
            saved_project: String::new(),
            started: false,
            pending: None,
        }
    }

    /// Sets the timestamp of a new note when the user starts typing.
    pub fn mark_typing(&mut self, now: NaiveDateTime) {
        if self.meta.is_none() && !self.started {
            self.timestamp = now;
            self.started = true;
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.text != self.saved_text || self.project != self.saved_project
    }

    /// Returns the action if it can run now, or holds it until the user decides.
    pub fn request(&mut self, action: Action) -> Option<Action> {
        if self.is_dirty() {
            self.pending = Some(action);
            None
        } else {
            self.pending = None;
            Some(action)
        }
    }

    /// Applies the user's answer. Returns the held action when it may run.
    pub fn resolve(&mut self, choice: Choice, store: &NoteStore) -> Result<Option<Action>, SaveError> {
        match choice {
            Choice::Cancel => {
                self.pending = None;
                Ok(None)
            }
            Choice::Discard => Ok(self.pending.take()),
            Choice::Save => {
                self.save(store)?;
                Ok(self.pending.take())
            }
        }
    }

    /// Writes the note. On error nothing in the session changes.
    pub fn save(&mut self, store: &NoteStore) -> Result<(), SaveError> {
        // An untouched project keeps its name, so files from other tools are not renamed.
        let project = match &self.meta {
            Some(m) if self.project == self.saved_project => m.project.clone(),
            _ => sanitize_project(&self.project),
        };
        let meta = match &self.meta {
            Some(old) => store.save_existing(old, &project, &self.text)?,
            None => store.save_new(self.timestamp, &project, &self.text)?,
        };
        self.timestamp = meta.timestamp;
        self.meta = Some(meta);
        self.project = project.clone();
        self.saved_project = project;
        self.saved_text = self.text.clone();
        Ok(())
    }

    pub fn open(&mut self, meta: NoteMeta, text: String) {
        self.timestamp = meta.timestamp;
        self.project = meta.project.clone();
        self.saved_project = meta.project.clone();
        self.text = text.clone();
        self.saved_text = text;
        self.meta = Some(meta);
        self.pending = None;
    }

    pub fn reset(&mut self, now: NaiveDateTime) {
        *self = Session::new(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use std::fs;

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 1).unwrap().and_hms_opt(10, 0, 0).unwrap()
    }

    fn dirty() -> Session {
        let mut s = Session::new(now());
        s.text = "df -h".into();
        s
    }

    #[test]
    fn new_session_is_clean() {
        assert!(!Session::new(now()).is_dirty());
    }

    #[test]
    fn typing_makes_dirty() {
        assert!(dirty().is_dirty());
    }

    #[test]
    fn request_on_clean_passes_through() {
        let mut s = Session::new(now());
        assert_eq!(s.request(Action::New), Some(Action::New));
        assert_eq!(s.pending, None);
    }

    #[test]
    fn request_on_dirty_waits() {
        let mut s = dirty();
        assert_eq!(s.request(Action::New), None);
        assert_eq!(s.pending, Some(Action::New));
    }

    #[test]
    fn cancel_keeps_text_and_drops_pending() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let mut s = dirty();
        s.request(Action::New);
        assert_eq!(s.resolve(Choice::Cancel, &store).unwrap(), None);
        assert_eq!(s.text, "df -h");
        assert_eq!(s.pending, None);
    }

    #[test]
    fn discard_returns_pending() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let mut s = dirty();
        s.request(Action::New);
        assert_eq!(s.resolve(Choice::Discard, &store).unwrap(), Some(Action::New));
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
    }

    #[test]
    fn save_then_returns_pending() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let mut s = dirty();
        s.request(Action::Close);
        assert_eq!(s.resolve(Choice::Save, &store).unwrap(), Some(Action::Close));
        assert!(!s.is_dirty());
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[test]
    fn failed_save_keeps_text() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("notes");
        fs::write(&file, "x").unwrap();
        let store = NoteStore::new(file);
        let mut s = dirty();
        s.project = "Infra".into();
        assert!(s.save(&store).is_err());
        assert_eq!(s.text, "df -h");
        assert_eq!(s.project, "Infra");
        assert!(s.is_dirty());
        assert_eq!(s.meta, None);
    }

    #[test]
    fn empty_project_saves_as_unknown() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let mut s = dirty();
        s.save(&store).unwrap();
        assert_eq!(s.project, "unknown");
        assert!(tmp.path().join("20261201_100000-unknown.md").exists());
    }

    #[test]
    fn saving_unchanged_foreign_project_keeps_name() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        for name in ["20261201_191608_Project_Setup.md", "20261201_191609_my notes.md"] {
            fs::write(tmp.path().join(name), "a").unwrap();
            let meta = store.scan().unwrap().into_iter().find(|m| m.path.ends_with(name)).unwrap();
            let mut s = Session::new(now());
            s.open(meta, "a".into());
            s.text.push_str(" b");
            s.save(&store).unwrap();
            assert!(tmp.path().join(name).exists(), "{name} was renamed");
        }
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 2);
    }

    #[test]
    fn second_save_of_new_note_overwrites() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let mut s = dirty();
        s.save(&store).unwrap();
        s.text.push_str("\nfree -m");
        s.save(&store).unwrap();
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
        assert!(s.meta.is_some());
    }
}

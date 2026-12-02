//! Bookmarked notes, kept as filenames in a text file next to the notes.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = ".bookmarks";

#[derive(Debug, Default)]
pub struct Bookmarks {
    file: PathBuf,
    names: BTreeSet<String>,
}

fn name_of(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

impl Bookmarks {
    /// Reads the bookmarks of a notes folder. A missing file means none.
    pub fn load(notes_dir: &Path) -> Self {
        let file = notes_dir.join(FILE_NAME);
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let names = text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect();
        Self { file, names }
    }

    pub fn contains(&self, note: &Path) -> bool {
        self.names.contains(&name_of(note))
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Adds or removes a bookmark, then saves.
    pub fn toggle(&mut self, note: &Path) -> std::io::Result<()> {
        let name = name_of(note);
        if !self.names.remove(&name) {
            self.names.insert(name);
        }
        self.save()
    }

    /// Moves a bookmark to the note's new filename.
    pub fn rename(&mut self, old: &Path, new: &Path) -> std::io::Result<()> {
        if !self.names.remove(&name_of(old)) {
            return Ok(());
        }
        self.names.insert(name_of(new));
        self.save()
    }

    pub fn remove(&mut self, note: &Path) -> std::io::Result<()> {
        if self.names.remove(&name_of(note)) {
            self.save()?;
        }
        Ok(())
    }

    fn save(&self) -> std::io::Result<()> {
        if let Some(dir) = self.file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut text: String = self.names.iter().map(|n| format!("{n}\n")).collect();
        if text.is_empty() {
            text.push('\n');
        }
        std::fs::write(&self.file, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_saves_and_reloads() {
        let tmp = tempfile::tempdir().unwrap();
        let note = tmp.path().join("20261201_090000-infra.md");
        let mut b = Bookmarks::load(tmp.path());
        assert!(!b.contains(&note));
        b.toggle(&note).unwrap();
        assert!(b.contains(&note));
        assert!(Bookmarks::load(tmp.path()).contains(&note));
        b.toggle(&note).unwrap();
        assert!(!Bookmarks::load(tmp.path()).contains(&note));
    }

    #[test]
    fn follows_renames_and_removals() {
        let tmp = tempfile::tempdir().unwrap();
        let old = tmp.path().join("20261201_090000-infra.md");
        let new = tmp.path().join("20261201_090000-ops.md");
        let mut b = Bookmarks::load(tmp.path());
        b.toggle(&old).unwrap();
        b.rename(&old, &new).unwrap();
        assert!(b.contains(&new) && !b.contains(&old));
        b.remove(&new).unwrap();
        assert!(!Bookmarks::load(tmp.path()).contains(&new));
    }

    #[test]
    fn rename_of_unmarked_note_changes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let mut b = Bookmarks::load(tmp.path());
        b.rename(&tmp.path().join("a.md"), &tmp.path().join("b.md")).unwrap();
        assert!(!tmp.path().join(FILE_NAME).exists());
    }

    #[test]
    fn blank_lines_are_ignored() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join(FILE_NAME), "\n  a.md \n\n").unwrap();
        let b = Bookmarks::load(tmp.path());
        assert!(b.contains(&tmp.path().join("a.md")));
        assert_eq!(b.len(), 1);
    }
}

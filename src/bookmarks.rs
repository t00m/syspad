//! Bookmarked notes, kept as filenames in a text file next to the notes.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = ".bookmarks";

#[derive(Debug, Default)]
pub struct Bookmarks {
    file: PathBuf,
    names: BTreeSet<String>,
}

fn read(file: &Path) -> BTreeSet<String> {
    parse(&std::fs::read_to_string(file).unwrap_or_default())
}

pub fn parse(text: &str) -> BTreeSet<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
}

fn name_of(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

impl Bookmarks {
    /// Reads the bookmarks of a notes folder. A missing file means none.
    pub fn load(notes_dir: &Path) -> Self {
        let file = notes_dir.join(FILE_NAME);
        let names = read(&file);
        Self { file, names }
    }

    /// Picks up changes made by another syspad on the same folder.
    pub fn reload(&mut self) {
        self.names = read(&self.file);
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
        self.change(|names| {
            if !names.remove(&name) {
                names.insert(name);
            }
            true
        })
    }

    /// Adds or removes the bookmarks of several notes, then saves once.
    pub fn set<'a>(&mut self, notes: impl IntoIterator<Item = &'a Path>, on: bool) -> std::io::Result<()> {
        self.change(|names| {
            let before = names.len();
            for name in notes.into_iter().map(name_of) {
                if on { names.insert(name) } else { names.remove(&name) };
            }
            names.len() != before
        })
    }

    /// Moves a bookmark to the note's new filename.
    pub fn rename(&mut self, old: &Path, new: &Path) -> std::io::Result<()> {
        self.change(|names| names.remove(&name_of(old)) && names.insert(name_of(new)))
    }

    /// Adds filenames from a backup.
    pub fn add(&mut self, new: impl IntoIterator<Item = String>) -> std::io::Result<()> {
        self.change(|names| {
            let before = names.len();
            names.extend(new);
            names.len() > before
        })
    }

    /// Applies an edit to the file's current content, so other instances' bookmarks survive.
    /// Saves only when `edit` reports a change; memory changes only if the save works.
    fn change(&mut self, edit: impl FnOnce(&mut BTreeSet<String>) -> bool) -> std::io::Result<()> {
        let mut names = read(&self.file);
        if !edit(&mut names) {
            self.names = names;
            return Ok(());
        }
        if let Some(dir) = self.file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut text: String = names.iter().map(|n| format!("{n}\n")).collect();
        if text.is_empty() {
            text.push('\n');
        }
        crate::store::write_atomic(&self.file, &text)?;
        self.names = names;
        Ok(())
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
        b.set([new.as_path()], false).unwrap();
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
    fn two_instances_keep_each_others_bookmarks() {
        let tmp = tempfile::tempdir().unwrap();
        let (x, y) = (tmp.path().join("x.md"), tmp.path().join("y.md"));
        let mut a = Bookmarks::load(tmp.path());
        let mut b = Bookmarks::load(tmp.path());
        a.toggle(&x).unwrap();
        b.toggle(&y).unwrap();
        let both = Bookmarks::load(tmp.path());
        assert!(both.contains(&x) && both.contains(&y));
        a.reload();
        assert!(a.contains(&y));
    }

    #[test]
    fn failed_save_leaves_bookmarks_unchanged() {
        let tmp = tempfile::tempdir().unwrap();
        let file_as_dir = tmp.path().join("notes");
        std::fs::write(&file_as_dir, "not a folder").unwrap();
        let mut b = Bookmarks::load(&file_as_dir);
        assert!(b.toggle(&file_as_dir.join("x.md")).is_err());
        assert!(!b.contains(&file_as_dir.join("x.md")));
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

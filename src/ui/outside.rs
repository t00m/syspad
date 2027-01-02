//! Files edited where they are, outside the notes folder. They have a tab but no project, no sync and no place in the lists.

use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use super::SyspadApp;

/// Largest file that opens: the editor lays out the whole text.
const LIMIT: u64 = 5 * 1024 * 1024;

/// The text of a file, or an empty text for one that does not exist yet.
fn read(path: &Path) -> std::io::Result<String> {
    let meta = match std::fs::metadata(path) {
        // The folder must be there, or the first save would fail.
        Err(e) if e.kind() == ErrorKind::NotFound && path.parent().is_some_and(Path::is_dir) => return Ok(String::new()),
        found => found?,
    };
    if !meta.is_file() {
        return Err(Error::other(crate::tr!("outside-not-a-file")));
    }
    if meta.len() > LIMIT {
        return Err(Error::other(crate::tr!("outside-too-big")));
    }
    String::from_utf8(std::fs::read(path)?).map_err(|_| Error::other(crate::tr!("outside-not-text")))
}

/// True for a file whose text is Markdown, so headings and lists are styled.
pub(super) fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|e| ["md", "markdown", "txt"].iter().any(|k| e.eq_ignore_ascii_case(k)))
}

impl SyspadApp {
    /// Opens each file in a tab of its own. A note of this folder opens as the note it is.
    pub(super) fn edit_files(&mut self, files: &[String]) {
        let mut problems = Vec::new();
        for file in files {
            let path = PathBuf::from(file);
            let path = std::fs::canonicalize(&path).unwrap_or(path);
            let same = |p: &Path| p == path || crate::store::same_file(p, &path);
            if let Some(meta) = self.notes.iter().find(|n| n.path.file_name() == path.file_name() && same(&n.path)).cloned() {
                self.open_note(meta);
                self.preview = false;
            } else if let Some(i) = (0..self.tabs.len()).find(|&i| self.tab_session(i).outside().is_some_and(same)) {
                self.activate(i);
            } else if let Err(e) = self.open_outside(path.clone()) {
                problems.push(crate::tr!("cant-open", path = path.display().to_string(), error = e.to_string()));
            }
        }
        if !problems.is_empty() {
            self.status = Some(problems.join(". "));
        }
    }

    pub(super) fn open_outside(&mut self, path: PathBuf) -> std::io::Result<()> {
        let text = read(&path)?;
        if !self.session.is_blank() {
            self.add_tab();
        }
        self.show_outside(path, text);
        Ok(())
    }

    /// Puts the text of a file in the active tab.
    fn show_outside(&mut self, path: PathBuf, text: String) {
        self.picker = Default::default();
        self.preview = false;
        self.session.open_outside(path, text);
        self.renew_editor();
        self.entered();
    }

    /// Loads the file of the active tab again.
    pub(super) fn load_outside(&mut self, path: PathBuf) -> std::io::Result<()> {
        let text = read(&path)?;
        self.show_outside(path, text);
        Ok(())
    }

    /// Like `reload_active`, for a file outside the notes folder.
    pub(super) fn reload_outside(&mut self, path: PathBuf) {
        if self.session.is_dirty() {
            return;
        }
        match self.store.changed(&path, &self.session.on_disk()) {
            Ok(false) => {}
            Ok(true) => {
                if let Err(e) = self.load_outside(path.clone()) {
                    self.status = Some(crate::tr!("cant-read", path = path.display().to_string(), error = e.to_string()));
                }
            }
            Err(e) => self.status = Some(crate::tr!("cant-read", path = path.display().to_string(), error = e.to_string())),
        }
    }
}

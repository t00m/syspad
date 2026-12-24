//! Reads and writes note files in the notes folder.

use std::io;
use std::path::{Path, PathBuf};

use std::fmt;
use std::fs;
use std::io::{BufRead, BufReader, Write};

use chrono::{Duration, NaiveDateTime};

use crate::naming::{note_filename, parse_filename, NEW_SEP};

const TITLE_MAX: usize = 80;

#[derive(Clone, Debug, PartialEq)]
pub struct NoteMeta {
    pub path: PathBuf,
    pub timestamp: NaiveDateTime,
    pub sep: char,
    pub project: String,
    pub title: String,
}

#[derive(Debug)]
pub enum SaveError {
    Empty,
    /// Another program changed the file since it was loaded or saved.
    Changed,
    Io(io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Empty => write!(f, "Nothing to save: the note is empty"),
            SaveError::Changed => write!(f, "The file was changed by another program"),
            SaveError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl From<io::Error> for SaveError {
    fn from(e: io::Error) -> Self {
        SaveError::Io(e)
    }
}

pub struct NoteStore {
    dir: PathBuf,
}

impl NoteStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Lists all notes, oldest first. A missing folder means no notes.
    pub fn scan(&self) -> io::Result<Vec<NoteMeta>> {
        self.scan_known(|_, _| None)
    }

    /// Like `scan`, but a note whose title `known` gives for the file as it is now is not opened.
    pub fn scan_known(&self, known: impl Fn(&Path, &fs::Metadata) -> Option<String>) -> io::Result<Vec<NoteMeta>> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut notes = Vec::new();
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            let Some((timestamp, sep, project)) = name.to_str().and_then(parse_filename) else {
                continue;
            };
            let path = entry.path();
            let title = entry.metadata().ok().and_then(|m| known(&path, &m));
            let title = title.unwrap_or_else(|| read_title(&path).unwrap_or_default());
            notes.push(NoteMeta { path, timestamp, sep, project, title });
        }
        sort_notes(&mut notes);
        Ok(notes)
    }

    pub fn load(&self, path: &Path) -> io::Result<String> {
        let bytes = fs::read(path)?;
        String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// True when the file exists and no longer holds `expected`.
    pub fn changed(&self, path: &Path, expected: &str) -> io::Result<bool> {
        match fs::read(path) {
            Ok(bytes) => Ok(bytes != expected.as_bytes()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Reads a note for the search index; bad UTF-8 bytes become U+FFFD.
    pub fn load_lossy(&self, path: &Path) -> String {
        fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
    }

    /// Saves a new note. Moves to the next free second if the name is taken.
    pub fn save_new(&self, ts: NaiveDateTime, project: &str, text: &str) -> Result<NoteMeta, SaveError> {
        check_not_empty(text)?;
        fs::create_dir_all(&self.dir)?;
        let mut ts = ts;
        loop {
            let path = self.path_for(ts, NEW_SEP, project);
            match create_file(&path, text.as_bytes()) {
                Ok(()) => return Ok(self.meta(path, ts, NEW_SEP, project, text)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => ts += Duration::seconds(1),
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Saves an existing note. Renames the file if the project changed.
    pub fn save_existing(&self, meta: &NoteMeta, project: &str, text: &str) -> Result<NoteMeta, SaveError> {
        check_not_empty(text)?;
        fs::create_dir_all(&self.dir)?;
        let path = self.path_for(meta.timestamp, meta.sep, project);
        if path != meta.path && path.exists() && !same_file(&path, &meta.path) {
            let msg = format!("{} already exists", path.display());
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, msg).into());
        }
        // On Windows a case-only change (Infra to infra) names the same file: rename it, never delete it.
        // A symlink moves too, so its target keeps getting the text.
        let moved = path != meta.path && (meta.path.is_symlink() || same_file(&path, &meta.path));
        if moved {
            fs::rename(&meta.path, &path)?;
        }
        write_like(&path, text.as_bytes(), if moved { &path } else { &meta.path }).inspect_err(|_| {
            if moved {
                let _ = fs::rename(&path, &meta.path);
            }
        })?;
        // The new file holds the text, so a locked old file is not an error.
        if path != meta.path && !moved && meta.path.exists() {
            let _ = fs::remove_file(&meta.path);
        }
        Ok(self.meta(path, meta.timestamp, meta.sep, project, text))
    }

    /// Gives a note another timestamp by renaming its file. Refuses a name that is taken.
    pub fn retime(&self, meta: &NoteMeta, ts: NaiveDateTime) -> io::Result<NoteMeta> {
        if ts == meta.timestamp {
            return Ok(meta.clone());
        }
        let path = self.path_for(ts, meta.sep, &meta.project);
        if path.exists() && !same_file(&path, &meta.path) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{name} already exists")));
        }
        // A rename keeps the bytes and the mode, and moves a symlink as a symlink.
        fs::rename(&meta.path, &path)?;
        Ok(NoteMeta { path, timestamp: ts, ..meta.clone() })
    }

    /// Gives a note another project by renaming its file. Refuses a name that is taken.
    pub fn set_project(&self, meta: &NoteMeta, project: &str) -> io::Result<NoteMeta> {
        let path = self.path_for(meta.timestamp, meta.sep, project);
        if path == meta.path {
            return Ok(meta.clone());
        }
        // A case-only change on Windows names the same file, which is not taken.
        if path.exists() && !same_file(&path, &meta.path) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{name} already exists")));
        }
        // A rename keeps the bytes and the mode, and moves a symlink as a symlink.
        fs::rename(&meta.path, &path)?;
        Ok(NoteMeta { path, project: project.to_string(), ..meta.clone() })
    }

    /// Moves a note, template or attachment into `.trash`, adding ` (2)`, ` (3)` and so on before the extension if the name is taken.
    pub fn trash(&self, file: &Path) -> io::Result<PathBuf> {
        let trash = self.dir.join(".trash");
        fs::create_dir_all(&trash)?;
        let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let mut target = trash.join(&name);
        let mut n = 2;
        while target.exists() {
            target = trash.join(crate::attachments::numbered_name(&name, n));
            n += 1;
        }
        fs::rename(file, &target)?;
        Ok(target)
    }

    fn path_for(&self, ts: NaiveDateTime, sep: char, project: &str) -> PathBuf {
        self.dir.join(note_filename(ts, sep, project))
    }

    fn meta(&self, path: PathBuf, timestamp: NaiveDateTime, sep: char, project: &str, text: &str) -> NoteMeta {
        let title = title_in(text);
        NoteMeta { path, timestamp, sep, project: project.to_string(), title }
    }
}

/// Title of a note with this text.
pub fn title_in(text: &str) -> String {
    let mut finder = TitleFinder::default();
    text.lines().find_map(|l| finder.push(l)).or_else(|| finder.finish()).unwrap_or_default()
}

/// Finds the title of a note line by line, after any YAML front matter.
///
/// Front matter is a first line of `---` up to a line of `---` or `...`, as in the preview.
/// If it never ends, it was no front matter, and its lines can hold the title.
#[derive(Default)]
pub(crate) struct TitleFinder {
    lines: usize,
    // Lines of the open front matter.
    held: Option<Vec<String>>,
}

impl TitleFinder {
    /// The title, once this line gives it.
    pub(crate) fn push(&mut self, line: &str) -> Option<String> {
        self.lines += 1;
        let t = line.trim_end();
        if self.lines == 1 && t == "---" {
            self.held = Some(Vec::new());
            return None;
        }
        if let Some(held) = &mut self.held {
            if held.is_empty() && t.is_empty() {
                // A blank line right after `---`: a rule, not front matter.
                self.held = None;
            } else if !held.is_empty() && (t == "---" || t == "...") {
                self.held = None;
            } else {
                held.push(line.to_string());
            }
            return None;
        }
        title_of(line)
    }

    /// The title when the text ends here.
    pub(crate) fn finish(self) -> Option<String> {
        self.held?.iter().find_map(|l| title_of(l))
    }
}

/// Oldest first, then by project.
pub fn sort_notes(notes: &mut [NoteMeta]) {
    notes.sort_by(|a, b| a.timestamp.cmp(&b.timestamp).then(a.project.cmp(&b.project)));
}

/// True when both paths name one file, as on case-insensitive file systems.
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

fn check_not_empty(text: &str) -> Result<(), SaveError> {
    if text.trim().is_empty() { Err(SaveError::Empty) } else { Ok(()) }
}

/// Writes a file that must not exist yet. Two programs can never both create it.
pub(crate) fn create_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    create_file_like(path, bytes, path)
}

/// Like `create_file`, with the mode of the file `like`.
pub(crate) fn create_file_like(path: &Path, bytes: &[u8], like: &Path) -> io::Result<()> {
    fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    write_like(path, bytes, like).inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

/// Writes to a temp file first, then renames it over the target. The file keeps its mode.
pub(crate) fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    write_like(path, text.as_bytes(), path)
}

/// Like `write_atomic`, with the mode of the file `like`, if it exists.
fn write_like(path: &Path, text: &[u8], like: &Path) -> io::Result<()> {
    // Write to the target of a symlink, so the link stays.
    let path = if path.is_symlink() { fs::canonicalize(path)? } else { path.to_path_buf() };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    write_synced(&tmp, text, like).and_then(|()| fs::rename(&tmp, &path)).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Writes a file and waits until it is on disk, so a power cut can't leave it empty.
fn write_synced(file: &Path, text: &[u8], like: &Path) -> io::Result<()> {
    let mut f = fs::File::create(file)?;
    // Before the text goes in, so a private note is never readable by others.
    #[cfg(unix)]
    if let Ok(m) = fs::metadata(like) {
        f.set_permissions(m.permissions())?;
    }
    #[cfg(not(unix))]
    let _ = like;
    f.write_all(text)?;
    f.sync_all()
}

/// A line counts as a title unless it is empty or only `-` and `=` characters.
pub(crate) fn title_of(line: &str) -> Option<String> {
    let t = line.trim();
    let rule = t.chars().all(|c| c == '-' || c == '=');
    (!rule).then(|| t.chars().take(TITLE_MAX).collect())
}

/// Reads lines until the title, without loading the whole file.
fn read_title(path: &Path) -> io::Result<String> {
    let mut reader = BufReader::new(fs::File::open(path)?);
    let mut buf = Vec::new();
    let mut finder = TitleFinder::default();
    loop {
        buf.clear();
        if reader.read_until(b'\n', &mut buf)? == 0 {
            return Ok(finder.finish().unwrap_or_default());
        }
        if let Some(t) = finder.push(&String::from_utf8_lossy(&buf)) {
            return Ok(t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, NaiveDate};
    use std::fs;

    fn dt(h: u32, mi: u32, s: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 1).unwrap().and_hms_opt(h, mi, s).unwrap()
    }

    #[test]
    fn scan_missing_dir_is_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().join("nope"));
        assert_eq!(store.scan().unwrap(), vec![]);
    }

    #[test]
    fn save_new_creates_dir_and_file() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().join("notes"));
        let meta = store.save_new(dt(19, 34, 0), "infra", "df -h").unwrap();
        let path = tmp.path().join("notes/20261201_193400-infra.md");
        assert_eq!(meta.path, path);
        assert_eq!(fs::read_to_string(path).unwrap(), "df -h");
    }

    #[test]
    fn save_new_rejects_blank_text() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        assert!(matches!(store.save_new(dt(1, 0, 0), "x", "  \n "), Err(SaveError::Empty)));
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
    }

    #[test]
    fn save_new_bumps_second_on_collision() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let a = store.save_new(dt(10, 0, 0), "x", "one").unwrap();
        let b = store.save_new(dt(10, 0, 0), "x", "two").unwrap();
        assert_eq!(b.timestamp, a.timestamp + Duration::seconds(1));
        assert_eq!(fs::read_to_string(&a.path).unwrap(), "one");
        assert_eq!(fs::read_to_string(&b.path).unwrap(), "two");
    }

    #[test]
    fn save_existing_renames_on_project_change() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let old = store.save_new(dt(10, 0, 0), "infra", "a").unwrap();
        let new = store.save_existing(&old, "ops", "b").unwrap();
        assert!(!old.path.exists());
        assert_eq!(new.path, tmp.path().join("20261201_100000-ops.md"));
        assert_eq!(new.timestamp, old.timestamp);
        assert_eq!(fs::read_to_string(&new.path).unwrap(), "b");
    }

    #[cfg(unix)]
    #[test]
    fn save_existing_survives_locked_old_file() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let locked = tmp.path().join("locked");
        fs::create_dir(&locked).unwrap();
        let old_path = locked.join("20261201_100000-infra.md");
        fs::write(&old_path, "a").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
        if !crate::read_only_works(&locked) {
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
            return;
        }
        let store = NoteStore::new(tmp.path().join("notes"));
        let old = NoteMeta { path: old_path.clone(), timestamp: dt(10, 0, 0), sep: '-', project: "infra".into(), title: "a".into() };
        let new = store.save_existing(&old, "ops", "b").unwrap();
        assert!(old_path.exists());
        assert_eq!(fs::read_to_string(&new.path).unwrap(), "b");
        let again = store.save_existing(&new, "ops", "c").unwrap();
        assert_eq!(fs::read_to_string(&again.path).unwrap(), "c");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn save_existing_same_project_overwrites() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let old = store.save_new(dt(10, 0, 0), "infra", "a").unwrap();
        let new = store.save_existing(&old, "infra", "b").unwrap();
        assert_eq!(new.path, old.path);
        assert_eq!(fs::read_to_string(&new.path).unwrap(), "b");
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[test]
    fn scan_sorts_and_ignores_foreign() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path();
        fs::write(d.join("20261201_120000-b.md"), "late").unwrap();
        fs::write(d.join("20261201_090000-a.md"), "early").unwrap();
        fs::write(d.join("readme.md"), "x").unwrap();
        fs::write(d.join(".20261201_100000-a.md.tmp"), "x").unwrap();
        let notes = NoteStore::new(d.to_path_buf()).scan().unwrap();
        let titles: Vec<_> = notes.iter().map(|n| n.title.as_str()).collect();
        assert_eq!(titles, ["early", "late"]);
        assert_eq!(notes[0].project, "a");
    }

    #[test]
    fn title_is_first_non_empty_line() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        store.save_new(dt(10, 0, 0), "x", "\n\n  # Disk full  \nmore").unwrap();
        assert_eq!(store.scan().unwrap()[0].title, "# Disk full");
    }

    #[test]
    fn scan_reads_underscore_files() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("20261201_191608_project_setup.md"), "x").unwrap();
        let notes = NoteStore::new(tmp.path().to_path_buf()).scan().unwrap();
        assert_eq!(notes[0].project, "project_setup");
        assert_eq!(notes[0].sep, '_');
    }

    fn scanned(store: &NoteStore, name: &str) -> NoteMeta {
        store.scan().unwrap().into_iter().find(|n| n.path.ends_with(name)).unwrap()
    }

    #[test]
    fn save_existing_keeps_underscore() {
        let tmp = tempfile::tempdir().unwrap();
        let name = "20261201_191608_project_setup.md";
        fs::write(tmp.path().join(name), "a").unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let new = store.save_existing(&scanned(&store, name), "project_setup", "b").unwrap();
        assert_eq!(new.path, tmp.path().join(name));
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[test]
    fn rename_keeps_underscore() {
        let tmp = tempfile::tempdir().unwrap();
        let name = "20261201_191608_project_setup.md";
        fs::write(tmp.path().join(name), "a").unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let new = store.save_existing(&scanned(&store, name), "ops", "b").unwrap();
        assert_eq!(new.path, tmp.path().join("20261201_191608_ops.md"));
        assert_eq!(new.sep, '_');
    }

    #[test]
    fn separator_twins_are_separate_notes() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("20261201_100000_a.md"), "under").unwrap();
        fs::write(tmp.path().join("20261201_100000-a.md"), "dash").unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        assert_eq!(store.scan().unwrap().len(), 2);
        store.save_existing(&scanned(&store, "20261201_100000_a.md"), "a", "under2").unwrap();
        assert_eq!(fs::read_to_string(tmp.path().join("20261201_100000_a.md")).unwrap(), "under2");
        assert_eq!(fs::read_to_string(tmp.path().join("20261201_100000-a.md")).unwrap(), "dash");
    }

    #[test]
    fn title_skips_rule_lines() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("20261201_100000-a.md"), "---\n===\n\n  real  \n").unwrap();
        assert_eq!(NoteStore::new(tmp.path().to_path_buf()).scan().unwrap()[0].title, "real");
    }

    #[test]
    fn title_skips_front_matter() {
        let text = "---\nAuthor: Tomás\nTag: git\n---\n\n# Real title\n";
        assert_eq!(title_in(text), "# Real title");
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("20261201_100000-a.md"), text).unwrap();
        assert_eq!(NoteStore::new(tmp.path().to_path_buf()).scan().unwrap()[0].title, "# Real title");
    }

    #[test]
    fn front_matter_may_end_with_dots() {
        assert_eq!(title_in("---\na: 1\n...\nbody\n"), "body");
    }

    #[test]
    fn unclosed_front_matter_keeps_its_first_line_as_title() {
        assert_eq!(title_in("---\nAuthor: Tomás\nno end\n"), "Author: Tomás");
    }

    #[test]
    fn note_with_only_front_matter_has_no_title() {
        assert_eq!(title_in("---\nAuthor: Tomás\n---\n"), "");
    }

    #[test]
    fn trash_moves_file() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let meta = store.save_new(dt(10, 0, 0), "a", "x").unwrap();
        let moved = store.trash(&meta.path).unwrap();
        assert_eq!(moved, tmp.path().join(".trash/20261201_100000-a.md"));
        assert!(!meta.path.exists());
        assert_eq!(fs::read_to_string(moved).unwrap(), "x");
    }

    #[test]
    fn trash_name_clash_adds_suffix() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let first = store.save_new(dt(10, 0, 0), "a", "one").unwrap();
        store.trash(&first.path).unwrap();
        let second = store.save_new(dt(10, 0, 0), "a", "two").unwrap();
        let moved = store.trash(&second.path).unwrap();
        assert_eq!(moved, tmp.path().join(".trash/20261201_100000-a (2).md"));
    }

    #[test]
    fn trash_keeps_the_extension_of_other_files() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let dir = tmp.path().join(".attachments");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(tmp.path().join(".trash")).unwrap();
        fs::write(tmp.path().join(".trash/a.txt"), "old").unwrap();
        fs::write(dir.join("a.txt"), "new").unwrap();
        let moved = store.trash(&dir.join("a.txt")).unwrap();
        assert_eq!(moved, tmp.path().join(".trash/a (2).txt"));
        assert_eq!(fs::read_to_string(moved).unwrap(), "new");
    }

    #[test]
    fn scan_ignores_trash() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let meta = store.save_new(dt(10, 0, 0), "a", "x").unwrap();
        store.trash(&meta.path).unwrap();
        assert_eq!(store.scan().unwrap(), vec![]);
    }

    #[test]
    fn trash_fails_when_trash_is_a_file() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let meta = store.save_new(dt(10, 0, 0), "a", "x").unwrap();
        fs::write(tmp.path().join(".trash"), "file").unwrap();
        assert!(store.trash(&meta.path).is_err());
        assert!(meta.path.exists());
    }

    #[test]
    fn load_non_utf8_is_invalid_data() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("20261201_100000-x.md");
        fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        let err = NoteStore::new(tmp.path().to_path_buf()).load(&path).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn load_lossy_reads_non_utf8() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("20261201_100000-x.md");
        fs::write(&path, [b'o', b'k', 0xff]).unwrap();
        let text = NoteStore::new(tmp.path().to_path_buf()).load_lossy(&path);
        assert!(text.starts_with("ok"));
    }

    #[test]
    fn save_into_unwritable_dir_is_io_error() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("notes");
        fs::write(&file, "not a dir").unwrap();
        let store = NoteStore::new(file);
        assert!(matches!(store.save_new(dt(10, 0, 0), "x", "a"), Err(SaveError::Io(_))));
    }

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[cfg(unix)]
    #[test]
    fn save_keeps_the_file_mode() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let note = store.save_new(dt(10, 0, 0), "infra", "a").unwrap();
        for m in [0o600, 0o640] {
            fs::set_permissions(&note.path, fs::Permissions::from_mode(m)).unwrap();
            store.save_existing(&note, "infra", "b").unwrap();
            assert_eq!(mode(&note.path), m);
        }
        // A new project gives a new file, with the mode of the old one.
        let moved = store.save_existing(&note, "ops", "c").unwrap();
        assert_eq!(mode(&moved.path), 0o640);
    }

    #[cfg(unix)]
    #[test]
    fn save_writes_through_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let real = tmp.path().join("real.txt");
        fs::write(&real, "a").unwrap();
        let link = tmp.path().join("20261201_100000-infra.md");
        std::os::unix::fs::symlink("real.txt", &link).unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let note = scanned(&store, "20261201_100000-infra.md");
        store.save_existing(&note, "infra", "b").unwrap();
        assert!(link.is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), "b");
        let moved = store.save_existing(&note, "ops", "c").unwrap();
        assert!(moved.path.is_symlink() && !link.is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), "c");
    }

    fn day(d: u32, h: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap().and_hms_opt(h, 0, 0).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn retime_renames_and_keeps_text_and_mode() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let note = store.save_new(dt(19, 34, 0), "infra", "# Disk\ndf -h").unwrap();
        fs::set_permissions(&note.path, fs::Permissions::from_mode(0o640)).unwrap();
        let new = store.retime(&note, day(30, 8)).unwrap();
        assert_eq!(new.path, tmp.path().join("20261130_080000-infra.md"));
        assert_eq!((new.timestamp, new.sep, new.project.as_str(), new.title.as_str()), (day(30, 8), '-', "infra", "# Disk"));
        assert_eq!(fs::read_to_string(&new.path).unwrap(), "# Disk\ndf -h");
        assert_eq!(mode(&new.path), 0o640);
        assert!(!note.path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn set_project_renames_and_keeps_text_and_mode() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let note = store.save_new(dt(19, 34, 0), "unknown", "# Disk\ndf -h").unwrap();
        fs::set_permissions(&note.path, fs::Permissions::from_mode(0o640)).unwrap();
        let new = store.set_project(&note, "db-01").unwrap();
        assert_eq!(new.path, tmp.path().join("20261201_193400-db-01.md"));
        assert_eq!((new.timestamp, new.sep, new.project.as_str(), new.title.as_str()), (dt(19, 34, 0), '-', "db-01", "# Disk"));
        assert_eq!(fs::read_to_string(&new.path).unwrap(), "# Disk\ndf -h");
        assert_eq!(mode(&new.path), 0o640);
        assert!(!note.path.exists());
        fs::write(tmp.path().join("20261201_191608_web.md"), "a").unwrap();
        let new = store.set_project(&scanned(&store, "20261201_191608_web.md"), "db-01").unwrap();
        assert_eq!(new.path, tmp.path().join("20261201_191608_db-01.md"), "the separator stays");
        assert_eq!(store.set_project(&new, "db-01").unwrap(), new, "the same project changes nothing");
    }

    #[test]
    fn set_project_refuses_a_taken_name() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let taken = store.save_new(dt(19, 34, 0), "infra", "first").unwrap();
        let note = store.save_new(dt(19, 34, 0), "web", "second").unwrap();
        assert_eq!(note.timestamp, taken.timestamp);
        let err = store.set_project(&note, "infra").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(err.to_string(), "20261201_193400-infra.md already exists");
        assert_eq!(fs::read_to_string(&taken.path).unwrap(), "first");
        assert_eq!(fs::read_to_string(&note.path).unwrap(), "second");
    }

    #[test]
    fn retime_keeps_underscore() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        fs::write(tmp.path().join("20261201_191608_project_setup.md"), "a").unwrap();
        let new = store.retime(&scanned(&store, "20261201_191608_project_setup.md"), day(30, 8)).unwrap();
        assert_eq!(new.path, tmp.path().join("20261130_080000_project_setup.md"));
    }

    #[test]
    fn retime_refuses_a_taken_name() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let taken = store.save_new(day(30, 8), "infra", "first").unwrap();
        let note = store.save_new(dt(19, 34, 0), "infra", "second").unwrap();
        let err = store.retime(&note, day(30, 8)).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(err.to_string(), "20261130_080000-infra.md already exists");
        assert_eq!(fs::read_to_string(&taken.path).unwrap(), "first");
        assert_eq!(fs::read_to_string(&note.path).unwrap(), "second");
    }

    #[test]
    fn retime_to_the_same_time_changes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let note = store.save_new(dt(19, 34, 0), "infra", "a").unwrap();
        assert_eq!(store.retime(&note, dt(19, 34, 0)).unwrap(), note);
        assert!(note.path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn retime_failure_keeps_the_old_file() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let note = store.save_new(dt(19, 34, 0), "infra", "a").unwrap();
        fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o555)).unwrap();
        let result = store.retime(&note, day(30, 8));
        fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o755)).unwrap();
        // Root may write anywhere, so the failure can only be seen as another user.
        if result.is_ok() {
            return;
        }
        assert_eq!(fs::read_to_string(&note.path).unwrap(), "a");
        assert!(!tmp.path().join("20261130_080000-infra.md").exists());
    }
}

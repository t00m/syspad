//! Reads and writes note files in the notes folder.

use std::io;
use std::path::{Path, PathBuf};

use std::fmt;
use std::fs;
use std::io::{BufRead, BufReader};

use chrono::{Duration, NaiveDateTime};

use crate::naming::{note_filename, parse_filename};

const TITLE_MAX: usize = 80;

#[derive(Clone, Debug, PartialEq)]
pub struct NoteMeta {
    pub path: PathBuf,
    pub timestamp: NaiveDateTime,
    pub project: String,
    pub title: String,
}

#[derive(Debug)]
pub enum SaveError {
    Empty,
    Io(io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Empty => write!(f, "Nothing to save: the note is empty"),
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
        let entries = match fs::read_dir(&self.dir) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut notes = Vec::new();
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            let Some((timestamp, project)) = name.to_str().and_then(parse_filename) else {
                continue;
            };
            let path = entry.path();
            let title = read_title(&path).unwrap_or_default();
            notes.push(NoteMeta { path, timestamp, project, title });
        }
        notes.sort_by(|a, b| a.timestamp.cmp(&b.timestamp).then(a.project.cmp(&b.project)));
        Ok(notes)
    }

    pub fn load(&self, path: &Path) -> io::Result<String> {
        let bytes = fs::read(path)?;
        String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// Saves a new note. Moves to the next free second if the name is taken.
    pub fn save_new(&self, ts: NaiveDateTime, project: &str, text: &str) -> Result<NoteMeta, SaveError> {
        check_not_empty(text)?;
        fs::create_dir_all(&self.dir)?;
        let mut ts = ts;
        while self.path_for(ts, project).exists() {
            ts += Duration::seconds(1);
        }
        let path = self.path_for(ts, project);
        write_atomic(&path, text)?;
        Ok(self.meta(path, ts, project, text))
    }

    /// Saves an existing note. Renames the file if the project changed.
    pub fn save_existing(&self, meta: &NoteMeta, project: &str, text: &str) -> Result<NoteMeta, SaveError> {
        check_not_empty(text)?;
        fs::create_dir_all(&self.dir)?;
        let path = self.path_for(meta.timestamp, project);
        if path != meta.path && path.exists() {
            let msg = format!("{} already exists", path.display());
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, msg).into());
        }
        write_atomic(&path, text)?;
        // The new file holds the text, so a locked old file is not an error.
        if path != meta.path && meta.path.exists() {
            let _ = fs::remove_file(&meta.path);
        }
        Ok(self.meta(path, meta.timestamp, project, text))
    }

    fn path_for(&self, ts: NaiveDateTime, project: &str) -> PathBuf {
        self.dir.join(note_filename(ts, project))
    }

    fn meta(&self, path: PathBuf, timestamp: NaiveDateTime, project: &str, text: &str) -> NoteMeta {
        let title = text.lines().find_map(title_of).unwrap_or_default();
        NoteMeta { path, timestamp, project: project.to_string(), title }
    }
}

fn check_not_empty(text: &str) -> Result<(), SaveError> {
    if text.trim().is_empty() { Err(SaveError::Empty) } else { Ok(()) }
}

/// Writes to a temp file first, then renames it over the target.
fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

fn title_of(line: &str) -> Option<String> {
    let t = line.trim();
    (!t.is_empty()).then(|| t.chars().take(TITLE_MAX).collect())
}

/// Reads lines until the first non-empty one, without loading the whole file.
fn read_title(path: &Path) -> io::Result<String> {
    let mut reader = BufReader::new(fs::File::open(path)?);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        if reader.read_until(b'\n', &mut buf)? == 0 {
            return Ok(String::new());
        }
        if let Some(t) = title_of(&String::from_utf8_lossy(&buf)) {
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

    #[test]
    fn save_existing_survives_locked_old_file() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let locked = tmp.path().join("locked");
        fs::create_dir(&locked).unwrap();
        let old_path = locked.join("20261201_100000-infra.md");
        fs::write(&old_path, "a").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
        let store = NoteStore::new(tmp.path().join("notes"));
        let old = NoteMeta { path: old_path.clone(), timestamp: dt(10, 0, 0), project: "infra".into(), title: "a".into() };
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
    fn load_non_utf8_is_invalid_data() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("20261201_100000-x.md");
        fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        let err = NoteStore::new(tmp.path().to_path_buf()).load(&path).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn save_into_unwritable_dir_is_io_error() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("notes");
        fs::write(&file, "not a dir").unwrap();
        let store = NoteStore::new(file);
        assert!(matches!(store.save_new(dt(10, 0, 0), "x", "a"), Err(SaveError::Io(_))));
    }
}

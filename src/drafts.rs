//! Drafts of unsaved text, kept outside the notes folder so a crash loses nothing.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;

/// Seconds between two drafts of the same tab.
pub const EVERY: f64 = 30.0;
const EXTENSION: &str = "draft";
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

/// Unsaved text and the note it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// File name of the note, or None for a new note.
    pub note: Option<String>,
    pub project: String,
    pub time: NaiveDateTime,
    pub text: String,
}

impl Draft {
    /// Three header lines, a `---` line, then the text as it is.
    pub fn to_text(&self) -> String {
        let note = self.note.as_deref().unwrap_or("");
        format!("note: {note}\nproject: {}\ntime: {}\n---\n{}", self.project, self.time.format(TIME_FORMAT), self.text)
    }

    pub fn parse(file: &str) -> Option<Self> {
        let mut parts = file.splitn(5, '\n');
        let mut field = |key: &str| parts.next()?.strip_prefix(key).map(str::to_string);
        let note = field("note: ")?;
        let project = field("project: ")?;
        let time = NaiveDateTime::parse_from_str(&field("time: ")?, TIME_FORMAT).ok()?;
        field("---")?;
        let text = parts.next().unwrap_or("").to_string();
        Some(Self { note: (!note.is_empty()).then_some(note), project, time, text })
    }
}

/// FNV-1a: a hash that stays the same in every Rust version.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3))
}

/// Name of the draft folder of a notes folder.
pub fn folder_id(notes_dir: &Path) -> String {
    let path = fs::canonicalize(notes_dir).unwrap_or_else(|_| notes_dir.to_path_buf());
    format!("{:016x}", fnv(path.to_string_lossy().as_bytes()))
}

/// Drafts in a folder, newest first. Files that are not drafts are skipped.
pub fn list(dir: &Path) -> Vec<(PathBuf, Draft)> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut drafts: Vec<_> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == EXTENSION))
        .filter_map(|p| fs::read_to_string(&p).ok().and_then(|t| Draft::parse(&t)).map(|d| (p, d)))
        .collect();
    drafts.sort_by_key(|a| std::cmp::Reverse(a.1.time));
    drafts
}

/// Makes a folder that only its owner can read.
fn private_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Keeps the draft of one tab of this run in step with its unsaved text.
pub struct Writer {
    dir: PathBuf,
    notes_dir: PathBuf,
    file: PathBuf,
    /// Hash of the last draft written.
    last: Option<u64>,
    /// When the next draft may be written; None while the text is saved.
    due: Option<f64>,
    /// The last write failed and the user was told.
    failed: bool,
}

impl Writer {
    /// Drafts of `notes_dir` go to a folder of their own in `root`; each tab has its own file.
    pub fn new(root: PathBuf, notes_dir: &Path, tab: u64) -> Self {
        let dir = root.join(folder_id(notes_dir));
        let millis = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let file = dir.join(format!("{millis}-{}-{tab}.{EXTENSION}", std::process::id()));
        Self { dir, notes_dir: notes_dir.to_path_buf(), file, last: None, due: None, failed: false }
    }

    /// Folder with the drafts of this notes folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Call often. `draft` is None when nothing is unsaved. Returns a message for the status bar.
    pub fn tick(&mut self, now: f64, draft: Option<Draft>) -> Option<String> {
        let Some(draft) = draft else {
            if self.last.take().is_some() {
                let _ = fs::remove_file(&self.file);
            }
            self.due = None;
            return None;
        };
        let due = *self.due.get_or_insert(now + EVERY);
        if now < due {
            return None;
        }
        self.due = Some(now + EVERY);
        // The time is left out: it changes on every tick.
        let key = format!("{:?}\n{}\n{}", draft.note, draft.project, draft.text);
        let hash = fnv(key.as_bytes());
        if self.last == Some(hash) {
            return None;
        }
        match self.write(&draft.to_text()) {
            Ok(()) => {
                self.last = Some(hash);
                self.failed = false;
                None
            }
            Err(e) if !self.failed => {
                self.failed = true;
                Some(format!("Can't write draft: {e}"))
            }
            Err(_) => None,
        }
    }

    fn write(&self, text: &str) -> io::Result<()> {
        private_dir(&self.dir)?;
        let folder = self.dir.join("folder");
        if !folder.exists() {
            fs::write(folder, self.notes_dir.to_string_lossy().as_bytes())?;
        }
        crate::store::write_atomic(&self.file, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn at(h: u32, m: u32, s: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 15).unwrap().and_hms_opt(h, m, s).unwrap()
    }

    fn draft(text: &str) -> Draft {
        Draft { note: Some("20261215_090000-infra.md".into()), project: "infra".into(), time: at(10, 0, 0), text: text.into() }
    }

    #[test]
    fn draft_round_trips_with_separator_lines_in_text() {
        let d = draft("a\n---\nb\n");
        assert_eq!(Draft::parse(&d.to_text()), Some(d));
        let new = Draft { note: None, ..draft("x") };
        assert_eq!(Draft::parse(&new.to_text()), Some(new));
    }

    #[test]
    fn bad_draft_is_none() {
        assert_eq!(Draft::parse("hello"), None);
        assert_eq!(Draft::parse("note: \nproject: x\ntime: soon\n---\n"), None);
    }

    #[test]
    fn folder_id_is_stable() {
        assert_eq!(fnv(b"/home/u/notes"), 0xf91941094b6d9113);
        assert_eq!(folder_id(Path::new("/no/such/dir")).len(), 16);
    }

    #[test]
    fn list_is_newest_first_and_skips_bad_files() {
        let tmp = tempfile::tempdir().unwrap();
        let old = Draft { time: at(9, 0, 0), ..draft("old") };
        std::fs::write(tmp.path().join("1-1.draft"), old.to_text()).unwrap();
        std::fs::write(tmp.path().join("2-2.draft"), draft("new").to_text()).unwrap();
        std::fs::write(tmp.path().join("3-3.draft"), "junk").unwrap();
        std::fs::write(tmp.path().join("folder"), "/x").unwrap();
        let texts: Vec<_> = list(tmp.path()).into_iter().map(|(_, d)| d.text).collect();
        assert_eq!(texts, ["new", "old"]);
        assert!(list(&tmp.path().join("missing")).is_empty());
    }

    fn files(dir: &Path) -> Vec<String> {
        list(dir).into_iter().map(|(_, d)| d.text).collect()
    }

    #[test]
    fn writer_waits_30_seconds_then_writes() {
        let tmp = tempfile::tempdir().unwrap();
        let mut w = Writer::new(tmp.path().to_path_buf(), Path::new("/n"), 1);
        assert_eq!(w.tick(0.0, Some(draft("x"))), None);
        assert_eq!(w.tick(29.0, Some(draft("x"))), None);
        assert!(files(w.dir()).is_empty());
        assert_eq!(w.tick(30.0, Some(draft("x"))), None);
        assert_eq!(files(w.dir()), ["x"]);
    }

    #[test]
    fn writer_skips_unchanged_text() {
        let tmp = tempfile::tempdir().unwrap();
        let mut w = Writer::new(tmp.path().to_path_buf(), Path::new("/n"), 1);
        w.tick(0.0, Some(draft("x")));
        w.tick(30.0, Some(draft("x")));
        let file = list(w.dir()).remove(0).0;
        std::fs::write(&file, "changed by hand").unwrap();
        w.tick(60.0, Some(draft("x")));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "changed by hand");
        w.tick(90.0, Some(draft("xy")));
        assert_eq!(files(w.dir()), ["xy"]);
    }

    #[test]
    fn writer_ignores_a_new_time_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let mut w = Writer::new(tmp.path().to_path_buf(), Path::new("/n"), 1);
        w.tick(0.0, Some(draft("x")));
        w.tick(30.0, Some(draft("x")));
        let file = list(w.dir()).remove(0).0;
        std::fs::write(&file, "changed by hand").unwrap();
        w.tick(60.0, Some(Draft { time: at(10, 1, 0), ..draft("x") }));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "changed by hand");
    }

    #[test]
    fn writer_deletes_the_draft_when_clean() {
        let tmp = tempfile::tempdir().unwrap();
        let mut w = Writer::new(tmp.path().to_path_buf(), Path::new("/n"), 1);
        w.tick(0.0, Some(draft("x")));
        w.tick(30.0, Some(draft("x")));
        w.tick(31.0, None);
        assert!(files(w.dir()).is_empty());
        // Dirty again: the clock starts over.
        w.tick(40.0, Some(draft("y")));
        w.tick(41.0, Some(draft("y")));
        assert!(files(w.dir()).is_empty());
    }

    #[test]
    fn write_error_is_reported_once() {
        let tmp = tempfile::tempdir().unwrap();
        let blocked = tmp.path().join("file");
        std::fs::write(&blocked, "").unwrap();
        let mut w = Writer::new(blocked, Path::new("/n"), 1);
        w.tick(0.0, Some(draft("x")));
        let first = w.tick(30.0, Some(draft("x"))).unwrap();
        assert!(first.starts_with("Can't write draft: "), "{first}");
        assert_eq!(w.tick(60.0, Some(draft("xy"))), None);
    }
}

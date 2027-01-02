//! Which projects an AI may read, and the log of what agents read. Both stay on this computer: sync leaves them out.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;

pub const FILE_NAME: &str = ".syspad.access";
pub const LOG_NAME: &str = ".syspad-agents.log";

/// The log is cut to its newer half when it grows over this size.
const LOG_MAX: u64 = 512 * 1024;
/// The longest name of an agent in the log.
const CLIENT_MAX: usize = 40;

/// How far the notes of a project may go. A higher level allows all lower ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// No AI reads them.
    #[default]
    Closed,
    /// Only an AI that runs on this computer.
    Local,
    /// Also an AI on a remote service.
    Remote,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Closed, Level::Local, Level::Remote];

    pub fn name(self) -> &'static str {
        match self {
            Level::Closed => "closed",
            Level::Local => "local",
            Level::Remote => "remote",
        }
    }

    /// Anything unknown is closed.
    fn parse(value: &str) -> Self {
        Level::ALL.into_iter().find(|l| l.name() == value.trim()).unwrap_or_default()
    }
}

/// The level of each project, and the one of projects without a choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Access {
    pub default: Level,
    pub projects: BTreeMap<String, Level>,
}

pub fn path(notes_dir: &Path) -> PathBuf {
    notes_dir.join(FILE_NAME)
}

impl Access {
    /// A file that is missing or can't be read closes everything.
    pub fn load(notes_dir: &Path) -> Self {
        Self::parse(&std::fs::read_to_string(path(notes_dir)).unwrap_or_default())
    }

    /// Reads `default = level` and `project.NAME = level` lines. Of two lines for one project, the stricter one counts.
    pub fn parse(text: &str) -> Self {
        let mut access = Self::default();
        let mut default = None;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let level = Level::parse(value);
            match key.trim() {
                "default" => default = Some(default.map_or(level, |d: Level| d.min(level))),
                key => {
                    if let Some(name) = key.strip_prefix("project.").filter(|n| !n.is_empty()) {
                        access.projects.entry(name.to_string()).and_modify(|l| *l = level.min(*l)).or_insert(level);
                    }
                }
            }
        }
        access.default = default.unwrap_or_default();
        access
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("default = {}\n", self.default.name());
        for (name, level) in &self.projects {
            text.push_str(&format!("project.{name} = {}\n", level.name()));
        }
        text
    }

    pub fn save(&self, notes_dir: &Path) -> io::Result<()> {
        crate::store::write_atomic(&path(notes_dir), &self.to_text())
    }

    pub fn level(&self, project: &str) -> Level {
        self.projects.get(project).copied().unwrap_or(self.default)
    }

    /// True if an AI at this distance may read the project. Nothing may read a closed one.
    pub fn allows(&self, project: &str, needed: Level) -> bool {
        let level = self.level(project);
        level != Level::Closed && level >= needed
    }

    /// Sets a project; a level equal to the default still counts as a choice, so a later change of the default keeps it.
    pub fn set(&mut self, project: &str, level: Level) {
        self.projects.insert(project.to_string(), level);
    }
}

/// One line for the log: control characters would break its columns.
fn clean(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().to_string()
}

/// Adds what an agent read: time, agent, tool and file names, with tabs between them. Never the text of a note.
pub fn log(notes_dir: &Path, now: NaiveDateTime, client: &str, tool: &str, files: &[String]) -> io::Result<()> {
    let file = notes_dir.join(LOG_NAME);
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > LOG_MAX) {
        let text = String::from_utf8_lossy(&std::fs::read(&file)?).into_owned();
        let half = text.floor_char_boundary(text.len() / 2);
        let from = text[half..].find('\n').map_or(text.len(), |i| half + i + 1);
        crate::store::write_atomic(&file, &text[from..])?;
    }
    let client: String = clean(client).chars().take(CLIENT_MAX).collect();
    let client = if client.is_empty() { "unknown".to_string() } else { client };
    let files: Vec<String> = files.iter().map(|f| clean(f)).collect();
    let line = format!("{}\t{client}\t{}\t{}\n", now.format("%Y-%m-%d %H:%M:%S"), clean(tool), files.join(", "));
    std::fs::OpenOptions::new().create(true).append(true).open(&file)?.write_all(line.as_bytes())
}

/// The newest lines of the log first.
pub fn read_log(notes_dir: &Path, max: usize) -> Vec<String> {
    let bytes = std::fs::read(notes_dir.join(LOG_NAME)).unwrap_or_default();
    String::from_utf8_lossy(&bytes).lines().rev().take(max).map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_closed_until_opened() {
        let tmp = tempfile::tempdir().unwrap();
        let access = Access::load(tmp.path());
        for level in Level::ALL {
            assert!(!access.allows("sap", level));
        }
    }

    #[test]
    fn levels_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let mut access = Access::default();
        access.set("sap", Level::Remote);
        access.set("acme", Level::Local);
        access.save(tmp.path()).unwrap();
        let read = Access::load(tmp.path());
        assert_eq!(read, access);
        assert!(read.allows("sap", Level::Remote) && read.allows("sap", Level::Local));
        assert!(read.allows("acme", Level::Local) && !read.allows("acme", Level::Remote));
        assert!(!read.allows("new", Level::Local));
    }

    #[test]
    fn a_closed_project_wins_over_an_open_default() {
        let access = Access::parse("default = remote\nproject.acme = closed\n");
        assert!(access.allows("new", Level::Remote));
        assert!(!access.allows("acme", Level::Local));
        assert!(!access.allows("acme", Level::Closed));
    }

    #[test]
    fn mistakes_in_the_file_close() {
        let access = Access::parse("default = everything\nproject.a = Remote\nproject.b = remote\nproject.b = closed\nproject. = remote\n");
        assert_eq!(access.default, Level::Closed);
        assert_eq!((access.level("a"), access.level("b"), access.level("")), (Level::Closed, Level::Closed, Level::Closed));
    }

    #[test]
    fn the_log_has_one_line_per_call_and_stays_small() {
        let tmp = tempfile::tempdir().unwrap();
        let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(3, 4, 5).unwrap();
        log(tmp.path(), now, "evil\nname\t", "read_note", &["a.md".into(), "b.md".into()]).unwrap();
        assert_eq!(read_log(tmp.path(), 9), ["2027-01-02 03:04:05\tevil name\tread_note\ta.md, b.md"]);
        std::fs::write(tmp.path().join(LOG_NAME), "é line\n".repeat(80_000)).unwrap();
        log(tmp.path(), now, "", "search_notes", &[]).unwrap();
        assert!(std::fs::metadata(tmp.path().join(LOG_NAME)).unwrap().len() < LOG_MAX);
        let lines = read_log(tmp.path(), usize::MAX);
        assert_eq!(lines[0], "2027-01-02 03:04:05\tunknown\tsearch_notes\t");
        assert_eq!(lines.last().unwrap(), "é line");
    }
}

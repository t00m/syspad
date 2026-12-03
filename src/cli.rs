//! Command line: options, and notes captured from standard input.

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::PathBuf;

use chrono::NaiveDateTime;

use crate::naming::sanitize_project;
use crate::store::{NoteMeta, NoteStore, SaveError};

pub const USAGE: &str = "\
syspad, a Markdown notepad for system administrators

Usage:
  syspad [--notes DIR]                  open the window
  syspad [--notes DIR] [-p PROJECT] -   save standard input as a note

Options:
  --notes DIR            use this notes folder, for this run only
  -p, --project PROJECT  project of the captured note (default: unknown)
  -h, --help             show this help
  -V, --version          show the version

Example:
  journalctl -u nginx | syspad -p infra -
";

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    Window { notes: Option<PathBuf> },
    Capture { notes: Option<PathBuf>, project: String },
}

/// Reads the arguments, without the program name.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut args = args.into_iter();
    let (mut notes, mut project, mut capture) = (None, None, false);
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy().into_owned();
        // Long options also take their value after `=`.
        let (name, inline) = match text.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(OsString::from(v))),
            _ => (text, None),
        };
        let mut value = || {
            let v = inline.clone().or_else(|| args.next());
            v.filter(|v| !v.is_empty()).ok_or_else(|| format!("{name} needs a value"))
        };
        match name.as_str() {
            "--notes" => notes = Some(PathBuf::from(value()?)),
            "-p" | "--project" => project = Some(value()?.to_string_lossy().into_owned()),
            "-" => capture = true,
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            _ => return Err(format!("unknown argument: {name}")),
        }
    }
    match (capture, project) {
        (true, project) => Ok(Command::Capture { notes, project: project.unwrap_or_default() }),
        (false, Some(_)) => Err("-p only works with -, to save standard input".into()),
        (false, None) => Ok(Command::Window { notes }),
    }
}

/// Saves everything the reader gives as a new note. Bad UTF-8 bytes become U+FFFD.
pub fn capture(store: &NoteStore, now: NaiveDateTime, project: &str, mut from: impl Read) -> Result<NoteMeta, SaveError> {
    let mut bytes = Vec::new();
    from.read_to_end(&mut bytes).map_err(|e| io::Error::new(e.kind(), format!("can't read standard input: {e}")))?;
    store.save_new(now, &sanitize_project(project), &String::from_utf8_lossy(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn run(args: &[&str]) -> Result<Command, String> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn no_arguments_open_the_window() {
        assert_eq!(run(&[]), Ok(Command::Window { notes: None }));
    }

    #[test]
    fn notes_folder_in_both_forms() {
        let want = Ok(Command::Window { notes: Some("/srv/notes".into()) });
        assert_eq!(run(&["--notes", "/srv/notes"]), want);
        assert_eq!(run(&["--notes=/srv/notes"]), want);
    }

    #[test]
    fn dash_captures_with_or_without_project() {
        assert_eq!(run(&["-p", "infra", "-"]), Ok(Command::Capture { notes: None, project: "infra".into() }));
        assert_eq!(
            run(&["-", "--project=a=b", "--notes", "x"]),
            Ok(Command::Capture { notes: Some("x".into()), project: "a=b".into() })
        );
        assert_eq!(run(&["-"]), Ok(Command::Capture { notes: None, project: String::new() }));
    }

    #[test]
    fn mistakes_are_reported() {
        assert!(run(&["--notes"]).unwrap_err().contains("needs a value"));
        assert!(run(&["--notes="]).unwrap_err().contains("needs a value"));
        assert!(run(&["-p", "infra"]).unwrap_err().contains("only works with -"));
        assert!(run(&["notes.md"]).unwrap_err().contains("notes.md"));
    }

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 3).unwrap().and_hms_opt(10, 0, 0).unwrap()
    }

    #[test]
    fn capture_saves_the_input() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().join("notes"));
        let meta = capture(&store, now(), "My Infra", &b"line 1\nbad \xff\n"[..]).unwrap();
        assert_eq!(meta.path, tmp.path().join("notes/20261203_100000-my-infra.md"));
        assert_eq!(std::fs::read_to_string(meta.path).unwrap(), "line 1\nbad \u{fffd}\n");
    }

    #[test]
    fn capture_without_project_is_unknown_and_empty_input_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        assert_eq!(capture(&store, now(), "", &b"x"[..]).unwrap().project, "unknown");
        assert!(matches!(capture(&store, now(), "", &b" \n"[..]), Err(SaveError::Empty)));
    }

    #[test]
    fn parallel_captures_never_overwrite_each_other() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_path_buf();
        let jobs: Vec<_> = (0..16)
            .map(|i| {
                let store = NoteStore::new(dir.clone());
                std::thread::spawn(move || capture(&store, now(), "x", format!("note {i}").as_bytes()).unwrap())
            })
            .collect();
        jobs.into_iter().for_each(|j| _ = j.join().unwrap());
        let mut texts: Vec<_> =
            std::fs::read_dir(&dir).unwrap().map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap()).collect();
        texts.sort();
        texts.dedup();
        assert_eq!(texts.len(), 16);
    }
}

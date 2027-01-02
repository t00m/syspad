//! Command line: options, and notes captured from standard input.

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::PathBuf;

use chrono::NaiveDateTime;

use crate::naming::sanitize_project;
use crate::store::{NoteMeta, NoteStore, SaveError};

pub const USAGE: &str = "\
syspad, a Markdown editor for system administrators

Usage:
  syspad [--notes DIR]                                       open the window
  syspad [--notes DIR] [-p PROJECT] [--redact] [-t TITLE] -  save standard input as a note
  syspad [--notes DIR] [-p PROJECT] [--redact] FILE...       copy files into new notes, then open the window
  syspad [--notes DIR] [-p PROJECT] [--redact] --run CMD     run a shell command and save its output as a note
  syspad [--notes DIR] [-p PROJECT] --import                 open the window and pick files to copy into notes
  syspad [--notes DIR] [-p PROJECT] [--template NAME] --new  open the window with a new note
  syspad [--notes DIR] --open NOTE                           open the window with this note of the notes folder
  syspad [--notes DIR] --edit FILE...                        open the window and edit these files where they are
  syspad [--notes DIR] --list [--json]                       print all notes, newest first
  syspad [--notes DIR] --tasks [--json]                      print the open records and boxes, due ones first
  syspad [--notes DIR] [-p PROJECT] --search TEXT [--json]   print the notes that hold every word, newest first
  syspad [--notes DIR] [--redact] --show NOTE [--json]       print the text of this note
  syspad [--notes DIR] --mcp [--local]                       let an AI agent search and read the notes of open projects
  syspad --register                                          add syspad to \"Open with\" in Windows Explorer
  syspad --unregister                                        remove syspad from \"Open with\" in Windows Explorer

Options:
  --notes DIR            use this notes folder, for this run only
  -p, --project PROJECT  project of the new notes (default: unknown)
  --redact               hide passwords, tokens and private keys in the new notes
  -t, --title TITLE      with - or --run: the note gets this heading
  --template NAME        with --new, --run or -: start the note from this template
  --json                 with --list, --tasks, --search or --show: print JSON
  --local                with --mcp: the agent's AI runs on this computer
  --run CMD              run CMD in the shell; the note holds the command, host, exit code and output
  -h, --help             show this help
  -V, --version          show the version

Examples:
  journalctl -u nginx | syspad -p infra -
  env | syspad --redact -p infra -
  journalctl -u nginx -p err | syspad -p web01 -t \"nginx errors\" -
  syspad -p web01 --run \"df -h; free -m\"
  syspad -p infra /etc/nginx/nginx.conf
  syspad -p web01 --template Incident --new
  syspad --edit /etc/nginx/nginx.conf
  syspad --search \"archive full\"
";

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    Window { notes: Option<PathBuf> },
    Capture { notes: Option<PathBuf>, project: String, redact: bool, title: Option<String>, template: Option<String> },
    Import { notes: Option<PathBuf>, project: String, files: Vec<PathBuf>, redact: bool },
    Pick { notes: Option<PathBuf>, project: String },
    Run { notes: Option<PathBuf>, project: String, command: String, redact: bool, title: Option<String>, template: Option<String> },
    New { notes: Option<PathBuf>, project: String, template: Option<String> },
    Open { notes: Option<PathBuf>, note: String },
    Edit { notes: Option<PathBuf>, files: Vec<PathBuf> },
    List { notes: Option<PathBuf>, json: bool },
    Tasks { notes: Option<PathBuf>, json: bool },
    Search { notes: Option<PathBuf>, query: String, project: Option<String>, json: bool },
    Show { notes: Option<PathBuf>, note: String, redact: bool, json: bool },
    Mcp { notes: Option<PathBuf>, local: bool },
    Register,
    Unregister,
}

/// Reads the arguments, without the program name.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut args = args.into_iter();
    let (mut notes, mut project, mut capture, mut pick) = (None, None, false, false);
    let (mut files, mut register, mut others, mut redact) = (Vec::new(), None, false, false);
    let mut command: Option<String> = None;
    let mut title: Option<String> = None;
    let (mut template, mut note, mut json, mut local) = (None::<String>, None::<String>, false, false);
    // The first of these options; they don't mix with each other.
    let mut mode: Option<&'static str> = None;
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy().into_owned();
        if !text.starts_with('-') {
            files.push(PathBuf::from(arg));
            others = true;
            continue;
        }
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
            "--import" => pick = true,
            "--redact" => redact = true,
            "-t" | "--title" => title = Some(value()?.to_string_lossy().into_owned()),
            "--template" => template = Some(value()?.to_string_lossy().into_owned()),
            "--json" => json = true,
            "--local" => local = true,
            "--new" | "--open" | "--edit" | "--list" | "--tasks" | "--search" | "--show" | "--mcp" => {
                let known = ["--new", "--open", "--edit", "--list", "--tasks", "--search", "--show", "--mcp"];
                let this = known.into_iter().find(|k| *k == name).unwrap_or_default();
                if matches!(this, "--open" | "--search" | "--show") {
                    note = Some(value()?.to_string_lossy().into_owned());
                }
                match mode {
                    Some(first) if first != this => return Err(format!("{first} and {this} can't be used together")),
                    _ => mode = Some(this),
                }
            }
            "--run" => command = Some(value()?.to_string_lossy().into_owned()),
            "--register" | "--unregister" if register.is_none() => {
                others |= inline.is_some();
                register = Some(name);
                continue;
            }
            "--register" | "--unregister" => {}
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            _ => return Err(format!("unknown argument: {name}")),
        }
        others = true;
    }
    if let Some(flag) = register {
        return if others {
            Err(format!("{flag} can't be used with other arguments"))
        } else if !cfg!(windows) {
            Err(format!("{flag} only works on Windows"))
        } else if flag == "--register" {
            Ok(Command::Register)
        } else {
            Ok(Command::Unregister)
        };
    }
    if local && mode != Some("--mcp") {
        return Err("--local only works with --mcp".into());
    }
    const PRINTS: [&str; 4] = ["--list", "--tasks", "--search", "--show"];
    if let Some(mode) = mode {
        if capture || pick || (redact && mode != "--show") || title.is_some() || command.is_some() || (!files.is_empty() && mode != "--edit") {
            return Err(format!("{mode} can't be used with -, -t, --redact, --run, --import{}", if mode == "--edit" { "" } else { " or files" }));
        }
        if project.is_some() && mode != "--new" && mode != "--search" {
            return Err(format!("{mode} takes no project"));
        }
        if template.is_some() && mode != "--new" {
            return Err("--template only works with --new, --run or -".into());
        }
        if json && !PRINTS.contains(&mode) {
            return Err("--json only works with --list, --tasks, --search or --show".into());
        }
        return match mode {
            "--new" => Ok(Command::New { notes, project: project.unwrap_or_default(), template }),
            "--open" => Ok(Command::Open { notes, note: note.unwrap_or_default() }),
            "--edit" if files.is_empty() => Err("--edit needs a file".into()),
            "--edit" => Ok(Command::Edit { notes, files }),
            "--list" => Ok(Command::List { notes, json }),
            "--search" => Ok(Command::Search { notes, query: note.unwrap_or_default(), project, json }),
            "--show" => Ok(Command::Show { notes, note: note.unwrap_or_default(), redact, json }),
            "--mcp" => Ok(Command::Mcp { notes, local }),
            _ => Ok(Command::Tasks { notes, json }),
        };
    }
    if json {
        return Err("--json only works with --list, --tasks, --search or --show".into());
    }
    if template.is_some() && !capture && command.is_none() {
        return Err("--template only works with --new, --run or -".into());
    }
    if title.is_some() && !capture && command.is_none() {
        return Err("-t only works with - or --run".into());
    }
    if let Some(command) = command {
        if capture || pick || !files.is_empty() {
            return Err("--run can't be used with -, files or --import".into());
        }
        return Ok(Command::Run { notes, project: project.unwrap_or_default(), command, redact, title, template });
    }
    if redact && !capture && files.is_empty() {
        return Err("--redact only works with -, files or --run".into());
    }
    match (capture, pick, files.is_empty(), project) {
        (_, true, _, _) if capture || !files.is_empty() => Err("--import can't be used with - or files".into()),
        (true, _, false, _) => Err("- and files can't be used together".into()),
        (true, _, _, project) => Ok(Command::Capture { notes, project: project.unwrap_or_default(), redact, title, template }),
        (_, true, _, project) => Ok(Command::Pick { notes, project: project.unwrap_or_default() }),
        (_, _, false, project) => Ok(Command::Import { notes, project: project.unwrap_or_default(), files, redact }),
        (_, _, true, Some(_)) => Err("-p only works with -, files, --new, --import or --run".into()),
        (_, _, true, None) => Ok(Command::Window { notes }),
    }
}

/// Saves everything the reader gives as a new note. Bad UTF-8 bytes become U+FFFD.
/// With `redact`, secrets are hidden first; the count says how many.
/// With a title, the note gets it as heading, with host and time, and the input goes in a code block.
/// With the text of a template, the note is that template with the input in it.
#[allow(clippy::too_many_arguments)]
pub fn capture(
    store: &NoteStore,
    now: NaiveDateTime,
    project: &str,
    mut from: impl Read,
    redact: bool,
    title: Option<&str>,
    template: Option<&str>,
) -> Result<(NoteMeta, usize), SaveError> {
    let mut bytes = Vec::new();
    from.read_to_end(&mut bytes).map_err(|e| io::Error::new(e.kind(), format!("can't read standard input: {e}")))?;
    let text = String::from_utf8_lossy(&bytes);
    if text.trim().is_empty() {
        return Err(SaveError::Empty);
    }
    let vars = crate::templates::Vars::here(now);
    let text = match title {
        _ if template.is_some() => {
            let input = crate::run::captured_block(&vars.host, now, &text);
            std::borrow::Cow::Owned(crate::templates::with_input(template.unwrap_or_default(), &vars, title, &input))
        }
        Some(title) => std::borrow::Cow::Owned(crate::run::captured_text(title, &vars.host, now, &text)),
        None => text,
    };
    let (text, hidden) = if redact { crate::redact::redact(&text) } else { (text.into_owned(), 0) };
    Ok((store.save_new(now, &sanitize_project(project), &text)?, hidden))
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
        assert_eq!(run(&["-p", "infra", "-"]), Ok(Command::Capture { notes: None, project: "infra".into(), redact: false, title: None, template: None }));
        assert_eq!(
            run(&["-", "--project=a=b", "--notes", "x"]),
            Ok(Command::Capture { notes: Some("x".into()), project: "a=b".into(), redact: false, title: None, template: None })
        );
        assert_eq!(run(&["-"]), Ok(Command::Capture { notes: None, project: String::new(), redact: false, title: None, template: None }));
    }

    #[test]
    fn mistakes_are_reported() {
        assert!(run(&["--notes"]).unwrap_err().contains("needs a value"));
        assert!(run(&["--notes="]).unwrap_err().contains("needs a value"));
        assert!(run(&["--bogus"]).unwrap_err().contains("unknown argument: --bogus"));
    }

    #[test]
    fn project_needs_stdin_files_or_import() {
        assert_eq!(run(&["-p", "infra"]).unwrap_err(), "-p only works with -, files, --new, --import or --run");
        assert_eq!(
            run(&["notes.md"]),
            Ok(Command::Import { notes: None, project: String::new(), files: vec!["notes.md".into()], redact: false })
        );
    }

    #[test]
    fn project_applies_to_files() {
        assert_eq!(
            run(&["-p", "My Infra", "x.txt", "--notes", "n", "/tmp/y.log"]),
            Ok(Command::Import { notes: Some("n".into()), project: "My Infra".into(), files: vec!["x.txt".into(), "/tmp/y.log".into()], redact: false })
        );
        assert_eq!(sanitize_project("My Infra"), "my-infra");
    }

    #[test]
    fn files_default_to_unknown_project() {
        assert_eq!(run(&["x.txt"]), Ok(Command::Import { notes: None, project: String::new(), files: vec!["x.txt".into()], redact: false }));
        assert_eq!(sanitize_project(""), "unknown");
    }

    #[test]
    fn rejects_stdin_with_files() {
        assert_eq!(run(&["-", "x.txt"]).unwrap_err(), "- and files can't be used together");
        assert_eq!(run(&["x.txt", "-p", "a", "-"]).unwrap_err(), "- and files can't be used together");
    }

    #[test]
    fn usage_lists_import_forms() {
        for form in [
            "syspad [--notes DIR] [-p PROJECT] [--redact] [-t TITLE] -",
            "syspad [--notes DIR] [-p PROJECT] [--redact] FILE...",
            "syspad [--notes DIR] [-p PROJECT] [--redact] --run CMD",
            "syspad [--notes DIR] [-p PROJECT] --import",
            "syspad --register",
            "syspad --unregister",
        ] {
            let line = USAGE.lines().find(|l| l.trim_start().starts_with(form)).unwrap_or_else(|| panic!("{form}"));
            assert!(line.len() > form.len() + 4, "{form} has no description");
        }
    }

    #[test]
    fn search_show_and_mcp() {
        let search = |project: Option<&str>, json| Ok(Command::Search { notes: None, query: "disk full".into(), project: project.map(str::to_string), json });
        assert_eq!(run(&["--search", "disk full"]), search(None, false));
        assert_eq!(run(&["--json", "-p", "ops", "--search=disk full"]), search(Some("ops"), true));
        assert_eq!(run(&["--redact", "--show", "a.md"]), Ok(Command::Show { notes: None, note: "a.md".into(), redact: true, json: false }));
        assert_eq!(run(&["--mcp", "--notes", "n"]), Ok(Command::Mcp { notes: Some("n".into()), local: false }));
        assert_eq!(run(&["--mcp", "--local"]), Ok(Command::Mcp { notes: None, local: true }));
        for bad in [&["--local"][..], &["--mcp", "--json"], &["--search"], &["--show", "a", "--search", "b"], &["--mcp", "-p", "x"], &["--list", "--redact"]] {
            assert!(run(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn import_flag_opens_picker() {
        assert_eq!(run(&["--import"]), Ok(Command::Pick { notes: None, project: String::new() }));
        assert_eq!(
            run(&["--notes=n", "-p", "infra", "--import"]),
            Ok(Command::Pick { notes: Some("n".into()), project: "infra".into() })
        );
    }

    #[test]
    fn import_flag_rejects_files() {
        assert_eq!(run(&["--import", "x.txt"]).unwrap_err(), "--import can't be used with - or files");
        assert_eq!(run(&["-", "--import"]).unwrap_err(), "--import can't be used with - or files");
    }

    #[test]
    fn register_takes_no_arguments() {
        assert_eq!(run(&["--register", "x.txt"]).unwrap_err(), "--register can't be used with other arguments");
        assert_eq!(run(&["--notes", "n", "--unregister"]).unwrap_err(), "--unregister can't be used with other arguments");
        assert_eq!(run(&["--register", "--unregister"]).unwrap_err(), "--register can't be used with other arguments");
    }

    #[cfg(not(windows))]
    #[test]
    fn register_is_windows_only() {
        assert_eq!(run(&["--register"]).unwrap_err(), "--register only works on Windows");
        assert_eq!(run(&["--unregister"]).unwrap_err(), "--unregister only works on Windows");
    }

    #[cfg(windows)]
    #[test]
    fn register_parses_on_windows() {
        assert_eq!(run(&["--register"]), Ok(Command::Register));
        assert_eq!(run(&["--unregister"]), Ok(Command::Unregister));
    }

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 3).unwrap().and_hms_opt(10, 0, 0).unwrap()
    }

    #[test]
    fn capture_saves_the_input() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().join("notes"));
        let meta = capture(&store, now(), "My Infra", &b"line 1\nbad \xff\n"[..], false, None, None).unwrap().0;
        assert_eq!(meta.path, tmp.path().join("notes/20261203_100000-my-infra.md"));
        assert_eq!(std::fs::read_to_string(meta.path).unwrap(), "line 1\nbad \u{fffd}\n");
    }

    #[test]
    fn capture_without_project_is_unknown_and_empty_input_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        assert_eq!(capture(&store, now(), "", &b"x"[..], false, None, None).unwrap().0.project, "unknown");
        assert!(matches!(capture(&store, now(), "", &b" \n"[..], false, None, None), Err(SaveError::Empty)));
    }

    #[test]
    fn redact_flag_with_stdin_and_files() {
        assert_eq!(run(&["--redact", "-"]), Ok(Command::Capture { notes: None, project: String::new(), redact: true, title: None, template: None }));
        assert_eq!(
            run(&["x.txt", "--redact"]),
            Ok(Command::Import { notes: None, project: String::new(), files: vec!["x.txt".into()], redact: true })
        );
        assert_eq!(run(&["--redact"]).unwrap_err(), "--redact only works with -, files or --run");
        assert_eq!(run(&["--redact", "--import"]).unwrap_err(), "--redact only works with -, files or --run");
    }

    #[test]
    fn run_takes_a_command() {
        assert_eq!(
            run(&["-p", "web01", "--run", "df -h; free -m", "--redact"]),
            Ok(Command::Run { notes: None, project: "web01".into(), command: "df -h; free -m".into(), redact: true, title: None, template: None })
        );
        assert_eq!(
            run(&["--run=uptime"]),
            Ok(Command::Run { notes: None, project: String::new(), command: "uptime".into(), redact: false, title: None, template: None })
        );
        assert_eq!(
            run(&["--template", "Incident", "-t", "nginx is down", "--run", "uptime"]),
            Ok(Command::Run {
                notes: None,
                project: String::new(),
                command: "uptime".into(),
                redact: false,
                title: Some("nginx is down".into()),
                template: Some("Incident".into()),
            })
        );
        assert!(run(&["--run"]).unwrap_err().contains("needs a value"));
        for args in [&["--run", "x", "-"][..], &["--run", "x", "a.txt"], &["--import", "--run", "x"]] {
            assert_eq!(run(args).unwrap_err(), "--run can't be used with -, files or --import");
        }
    }

    #[test]
    fn title_needs_stdin_or_a_command() {
        assert_eq!(
            run(&["-t", "nginx errors", "-"]),
            Ok(Command::Capture { notes: None, project: String::new(), redact: false, title: Some("nginx errors".into()), template: None })
        );
        assert_eq!(run(&["--title=x", "a.txt"]).unwrap_err(), "-t only works with - or --run");
    }

    #[test]
    fn titled_capture_wraps_the_input() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let (meta, _) = capture(&store, now(), "", &b"err 1\nerr 2\n"[..], false, Some("nginx errors"), None).unwrap();
        let host = crate::templates::Vars::here(now()).host;
        let place = if host.is_empty() { String::new() } else { format!(" on `{host}`") };
        let want = format!("# nginx errors\nCaptured{place} at 2026-12-03 10:00:00.\n\n```\nerr 1\nerr 2\n```\n");
        assert_eq!(std::fs::read_to_string(meta.path).unwrap(), want);
        assert!(matches!(capture(&store, now(), "", &b"\n"[..], false, Some("t"), None), Err(SaveError::Empty)));
    }

    #[test]
    fn capture_can_hide_secrets() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let (meta, hidden) = capture(&store, now(), "", &b"PASSWORD=hunter2\nHOME=/root\n"[..], true, None, None).unwrap();
        assert_eq!(hidden, 1);
        assert_eq!(std::fs::read_to_string(meta.path).unwrap(), "PASSWORD=[REDACTED]\nHOME=/root\n");
    }

    #[test]
    fn parallel_captures_never_overwrite_each_other() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_path_buf();
        let jobs: Vec<_> = (0..16)
            .map(|i| {
                let store = NoteStore::new(dir.clone());
                std::thread::spawn(move || capture(&store, now(), "x", format!("note {i}").as_bytes(), false, None, None).unwrap())
            })
            .collect();
        jobs.into_iter().for_each(|j| _ = j.join().unwrap());
        let mut texts: Vec<_> =
            std::fs::read_dir(&dir).unwrap().map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap()).collect();
        texts.sort();
        texts.dedup();
        assert_eq!(texts.len(), 16);
    }

    #[test]
    fn window_modes() {
        assert_eq!(run(&["--new"]), Ok(Command::New { notes: None, project: String::new(), template: None }));
        assert_eq!(
            run(&["--template=Incident", "-p", "web01", "--new"]),
            Ok(Command::New { notes: None, project: "web01".into(), template: Some("Incident".into()) })
        );
        assert_eq!(run(&["--open", "20261201_090000-a.md"]), Ok(Command::Open { notes: None, note: "20261201_090000-a.md".into() }));
        assert_eq!(run(&["--edit", "a", "b"]), Ok(Command::Edit { notes: None, files: vec!["a".into(), "b".into()] }));
        assert_eq!(run(&["--notes", "n", "--list"]), Ok(Command::List { notes: Some("n".into()), json: false }));
        assert_eq!(run(&["--tasks", "--json"]), Ok(Command::Tasks { notes: None, json: true }));
    }

    #[test]
    fn window_modes_do_not_mix() {
        for (args, want) in [
            (&["--new", "--list"][..], "--new and --list can't be used together"),
            (&["--edit"], "--edit needs a file"),
            (&["--new", "x.txt"], "--new can't be used with"),
            (&["--list", "-"], "--list can't be used with"),
            (&["--edit", "x", "-p", "infra"], "--edit takes no project"),
            (&["--open"], "needs a value"),
            (&["--json"], "--json only works with"),
            (&["--new", "--json"], "--json only works with"),
            (&["--template", "Note"], "--template only works with"),
            (&["--list", "--template", "Note"], "--template only works with"),
        ] {
            let e = run(args).unwrap_err();
            assert!(e.contains(want), "{args:?}: {e}");
        }
    }

    #[test]
    fn capture_into_a_template() {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().to_path_buf());
        let template = "---\nWorkType: Incident\n---\n\n# Title\n\n## Summary\n\n## References\n";
        let (meta, hidden) = capture(&store, now(), "", &b"{{date}} TOKEN=abc123secret\n"[..], true, Some("Crash of foot"), Some(template)).unwrap();
        let text = std::fs::read_to_string(meta.path).unwrap();
        assert_eq!(hidden, 1);
        assert!(text.contains("\n# Crash of foot\n"), "{text}");
        assert!(!text.contains("# Title"), "{text}");
        // The input is not a template: its braces stay.
        assert!(text.contains("{{date}} TOKEN=[REDACTED]"), "{text}");
        assert!(text.find("```").unwrap() < text.find("## References").unwrap(), "{text}");
    }
}

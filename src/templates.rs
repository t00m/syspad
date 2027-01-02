//! Templates for new notes: `.md` files in the `resources/templates` folder inside the notes folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::naming::sanitize_file_stem;
use crate::store::{create_file, write_atomic};

pub const DIR_NAME: &str = crate::resources::TEMPLATES;

fn invalid(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg)
}

fn folder(notes_dir: &Path) -> PathBuf {
    crate::resources::dir(notes_dir, DIR_NAME)
}

pub fn path(notes_dir: &Path, name: &str) -> PathBuf {
    folder(notes_dir).join(format!("{name}.md"))
}

/// Text of the template with this name, whatever its case. A new notes folder has the default ones.
pub fn read(notes_dir: &Path, name: &str) -> io::Result<String> {
    let same = |n: &str| n.to_lowercase() == name.to_lowercase();
    if let Some(found) = list(notes_dir)?.into_iter().find(|n| same(n)) {
        return fs::read_to_string(path(notes_dir, &found));
    }
    let default = DEFAULTS.iter().find(|(n, _)| same(n) && !folder(notes_dir).exists());
    default.map(|(_, text)| text.to_string()).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no template named {name}")))
}

/// Template names, sorted without looking at case. A missing folder means none.
pub fn list(notes_dir: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder(notes_dir)) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut names = Vec::new();
    for entry in entries {
        let file = entry?;
        let name = file.file_name();
        if let Some(stem) = name.to_str().and_then(|n| n.strip_suffix(".md"))
            && !stem.is_empty()
            && !stem.starts_with('.')
            && file.path().is_file()
        {
            names.push(stem.to_string());
        }
    }
    names.sort_by_key(|n| (n.to_lowercase(), n.clone()));
    Ok(names)
}

/// Saves a template and returns its name. `old` is the name and text it had when it was opened.
pub fn save(notes_dir: &Path, old: Option<(&str, &str)>, name: &str, text: &str) -> io::Result<String> {
    // A name that was not edited stays as it is, even if syspad would not create it.
    let name = match old {
        Some((o, _)) if o == name => name.to_string(),
        _ => sanitize_file_stem(name).ok_or_else(|| invalid(crate::tr!("templates-give-name")))?,
    };
    if text.trim().is_empty() {
        return Err(invalid(crate::tr!("templates-empty")));
    }
    fs::create_dir_all(folder(notes_dir))?;
    let target = path(notes_dir, &name);
    let Some((old_name, old_text)) = old else {
        create(&target, &name, text)?;
        return Ok(name);
    };
    let source = path(notes_dir, old_name);
    match fs::read(&source) {
        Ok(now) if now != old_text.as_bytes() => {
            return Err(io::Error::other(crate::tr!("templates-changed-elsewhere")));
        }
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    if name == old_name {
        write_atomic(&target, text)?;
    } else if crate::store::same_file(&source, &target) {
        // Only the case of the name changed, on a file system that ignores case.
        fs::rename(&source, &target)?;
        write_atomic(&target, text)?;
    } else {
        create(&target, &name, text)?;
        if source.exists() {
            fs::remove_file(&source)?;
        }
    }
    Ok(name)
}

/// Templates a new notes folder starts with: the techdoc skeletons of KB4IT.
pub const DEFAULTS: &[(&str, &str)] = &[
    ("Change", include_str!("../assets/templates/Change.md")),
    ("Incident", include_str!("../assets/templates/Incident.md")),
    ("Meeting", include_str!("../assets/templates/Meeting.md")),
    ("Note", include_str!("../assets/templates/Note.md")),
    ("Post", include_str!("../assets/templates/Post.md")),
    ("Procedure", include_str!("../assets/templates/Procedure.md")),
    ("Report", include_str!("../assets/templates/Report.md")),
    ("Task", include_str!("../assets/templates/Task.md")),
];

/// The text syspad ships for a template.
pub fn default_text(name: &str) -> Option<&'static str> {
    DEFAULTS.iter().find(|(n, _)| *n == name).map(|(_, text)| *text)
}

/// Adds the default templates to a notes folder without a template folder. Returns how many it added.
pub fn add_defaults(notes_dir: &Path) -> io::Result<usize> {
    let dir = folder(notes_dir);
    // A missing folder and one with a template folder, even empty, stay as they are.
    if !notes_dir.is_dir() || fs::symlink_metadata(&dir).is_ok() {
        return Ok(0);
    }
    fs::create_dir_all(&dir)?;
    for (name, text) in DEFAULTS {
        create(&path(notes_dir, name), name, text)?;
    }
    Ok(DEFAULTS.len())
}

fn create(target: &Path, name: &str, text: &str) -> io::Result<()> {
    create_file(target, text.as_bytes()).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => io::Error::new(e.kind(), crate::tr!("templates-name-taken", name = name.to_string())),
        _ => e,
    })
}

/// Values that fill the `{{name}}` placeholders of a template.
#[derive(Clone, Debug, PartialEq)]
pub struct Vars {
    pub now: chrono::NaiveDateTime,
    pub host: String,
    pub user: String,
}

impl Vars {
    /// The values of this computer at this time.
    pub fn here(now: chrono::NaiveDateTime) -> Vars {
        Vars { now, host: hostname(), user: username() }
    }
}

/// Where captured text goes in a template.
const INPUT: &str = "{{input}}";

/// Placeholders a template can hold, with what they become.
pub const PLACEHOLDERS: &[(&str, &str)] = &[
    ("{{date}}", "date, such as 2026-12-08"),
    ("{{time}}", "time, such as 22:10"),
    ("{{datetime}}", "date and time, such as 2026-12-08 22:10"),
    ("{{hostname}}", "name of this computer"),
    ("{{user}}", "your user name"),
    ("{{os}}", "linux or windows"),
    (INPUT, "text captured with --template, or nothing"),
];

/// The template text with each known placeholder replaced. Others, such as Jinja `{{ var }}`, stay.
pub fn fill(text: &str, vars: &Vars) -> String {
    if !text.contains("{{") {
        return text.to_string();
    }
    let values = [
        vars.now.format("%Y-%m-%d").to_string(),
        vars.now.format("%H:%M").to_string(),
        vars.now.format("%Y-%m-%d %H:%M").to_string(),
        vars.host.clone(),
        vars.user.clone(),
        std::env::consts::OS.to_string(),
        String::new(),
    ];
    let mut out = text.to_string();
    for ((name, _), value) in PLACEHOLDERS.iter().zip(values) {
        out = out.replace(name, &value);
    }
    out
}

/// The filled template with captured text in it: at `{{input}}`, or in a section of its own before the references.
/// A title replaces the first level-1 heading.
pub fn with_input(template: &str, vars: &Vars, title: Option<&str>, input: &str) -> String {
    let (before, after) = match template.split_once(INPUT) {
        Some((before, after)) => (fill(before, vars), fill(after, vars)),
        None => {
            let text = fill(template, vars);
            let at = outside_code(&text).find(|(_, l)| l.trim_end() == "## References").map_or(text.len(), |(at, _)| at);
            let gap = if at == 0 || text[..at].ends_with("\n\n") { "" } else if text[..at].ends_with('\n') { "\n" } else { "\n\n" };
            (format!("{}{gap}## Captured text\n\n", &text[..at]), format!("\n{}", &text[at..]))
        }
    };
    let Some(title) = title else { return format!("{before}{input}{after}").trim_end().to_string() + "\n" };
    let heading = crate::run::heading(title);
    let start = crate::metadata::find(&before).map_or(0, |m| m.range.end);
    let line = outside_code(&before).find(|(at, l)| *at >= start && l.starts_with("# "));
    let before = match line {
        Some((at, l)) => format!("{}{heading}\n{}", &before[..at], &before[at + l.len()..]),
        None => format!("{}\n{heading}\n\n{}", &before[..start], before[start..].trim_start_matches('\n')).trim_start_matches('\n').to_string(),
    };
    format!("{before}{input}{after}").trim_end().to_string() + "\n"
}

/// The lines outside fenced code blocks, each with the byte it starts at.
fn outside_code(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let (mut at, mut code) = (0, false);
    text.split_inclusive('\n').filter_map(move |line| {
        let start = at;
        at += line.len();
        let fence = line.trim_start().starts_with("```");
        let shown = !code && !fence;
        code ^= fence;
        shown.then_some((start, line))
    })
}

/// Name of this computer, or an empty string.
fn hostname() -> String {
    let from_env = ["COMPUTERNAME", "HOSTNAME"].iter().find_map(|k| std::env::var(k).ok());
    let name = from_env.or_else(|| fs::read_to_string("/proc/sys/kernel/hostname").ok()).or_else(|| fs::read_to_string("/etc/hostname").ok());
    name.map(|n| n.trim().to_string()).unwrap_or_default()
}

/// Name of the user running syspad, or an empty string.
fn username() -> String {
    ["USER", "USERNAME", "LOGNAME"].iter().find_map(|k| std::env::var(k).ok()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap().and_hms_opt(9, 5, 0).unwrap();
        Vars { now, host: "web01".into(), user: "root".into() }
    }

    #[test]
    fn fill_replaces_known_placeholders() {
        let text = "# {{hostname}} {{date}}\n{{user}}@{{hostname}} at {{time}}, {{datetime}} on {{os}}\n";
        let want = format!("# web01 2026-12-08\nroot@web01 at 09:05, 2026-12-08 09:05 on {}\n", std::env::consts::OS);
        assert_eq!(fill(text, &vars()), want);
    }

    #[test]
    fn input_goes_to_its_place() {
        let text = with_input("# T\n\n## Log\n\n{{input}}\n## End {{date}}\n", &vars(), None, "{{date}}\n");
        assert_eq!(text, "# T\n\n## Log\n\n{{date}}\n\n## End 2026-12-08\n");
        // A new note from the same template has nothing there.
        assert_eq!(fill("a{{input}}b", &vars()), "ab");
    }

    #[test]
    fn input_without_a_place_goes_before_the_references() {
        let text = with_input("# T\n\n```\n## References\n```\n\n## References\n\n- x\n", &vars(), Some("New"), "IN\n");
        assert_eq!(text, "# New\n\n```\n## References\n```\n\n## Captured text\n\nIN\n\n## References\n\n- x\n");
        assert_eq!(with_input("", &vars(), Some("New"), "IN\n"), "# New\n\n## Captured text\n\nIN\n");
        for (name, template) in DEFAULTS {
            let text = with_input(template, &vars(), Some("Crash of foot"), "IN\n");
            assert!(text.contains("\n# Crash of foot\n") && text.contains("\nIN\n"), "{name}: {text}");
            assert_eq!(text.lines().filter(|l| l.starts_with("# ")).count(), 1, "{name}");
        }
    }

    #[test]
    fn fill_keeps_other_braces() {
        let text = "{{ inventory_hostname }} {{date }} {{unknown}} {date}";
        assert_eq!(fill(text, &vars()), text);
        assert_eq!(fill("plain", &vars()), "plain");
    }

    #[test]
    fn here_reads_this_computer() {
        let v = Vars::here(vars().now);
        assert!(!v.host.contains('\n'));
    }

    fn read(dir: &Path, name: &str) -> String {
        fs::read_to_string(path(dir, name)).unwrap()
    }

    #[test]
    fn defaults_go_into_any_folder_without_templates() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(add_defaults(&tmp.path().join("missing")).unwrap(), 0);
        assert!(!tmp.path().join("missing").exists());
        // A git checkout gets them too.
        let repo = tmp.path().join("repo");
        fs::create_dir_all(repo.join(".git")).unwrap();
        assert_eq!(add_defaults(&repo).unwrap(), 8);
        assert_eq!(add_defaults(tmp.path()).unwrap(), 8);
        assert_eq!(list(tmp.path()).unwrap(), ["Change", "Incident", "Meeting", "Note", "Post", "Procedure", "Report", "Task"]);
        fs::remove_file(path(tmp.path(), "Note")).unwrap();
        assert_eq!(add_defaults(tmp.path()).unwrap(), 0);
        assert_eq!(list(tmp.path()).unwrap().len(), 7);
    }

    #[test]
    fn defaults_follow_the_metadata_rules() {
        let now = vars().now;
        for (name, text) in DEFAULTS {
            let text = fill(text, &vars());
            assert!(text.starts_with("---\nAuthor: root\n"), "{name}");
            assert!(text.contains("Date: 2026-12-08\n"), "{name}");
            assert!(!text.contains('\u{2014}'), "{name}");
            let ctx = crate::metadata::Context { now, products: &[] };
            // Only the fields the user fills in are left to do.
            for issue in crate::metadata::check(&text, &ctx) {
                assert!(issue.fix.is_none(), "{name}: {}", issue.text);
            }
        }
    }

    #[test]
    fn lists_only_md_files() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(list(tmp.path()).unwrap(), Vec::<String>::new());
        let dir = tmp.path().join(DIR_NAME);
        fs::create_dir_all(dir.join("folder.md")).unwrap();
        for f in ["b.md", "Incident report.md", "a.md", ".x.md.tmp", ".hidden.md", "notes.txt"] {
            fs::write(dir.join(f), "x").unwrap();
        }
        assert_eq!(list(tmp.path()).unwrap(), ["a", "b", "Incident report"]);
    }

    #[test]
    fn creates_edits_and_renames() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(save(tmp.path(), None, " Change: DB/01 ", "one").unwrap(), "Change DB01");
        save(tmp.path(), Some(("Change DB01", "one")), "Change DB01", "two").unwrap();
        assert_eq!(read(tmp.path(), "Change DB01"), "two");
        save(tmp.path(), Some(("Change DB01", "two")), "change", "three").unwrap();
        assert_eq!(list(tmp.path()).unwrap(), ["change"]);
        assert_eq!(read(tmp.path(), "change"), "three");
    }

    #[test]
    fn never_overwrites_another_template() {
        let tmp = tempfile::tempdir().unwrap();
        save(tmp.path(), None, "a", "one").unwrap();
        save(tmp.path(), None, "b", "two").unwrap();
        assert!(save(tmp.path(), None, "a", "x").unwrap_err().to_string().contains("already"));
        assert!(save(tmp.path(), Some(("b", "two")), "a", "x").is_err());
        assert_eq!((read(tmp.path(), "a"), read(tmp.path(), "b")), ("one".into(), "two".into()));
    }

    #[test]
    fn refuses_outside_changes_and_blank_input() {
        let tmp = tempfile::tempdir().unwrap();
        save(tmp.path(), None, "a", "one").unwrap();
        fs::write(path(tmp.path(), "a"), "outside").unwrap();
        assert!(save(tmp.path(), Some(("a", "one")), "a", "mine").is_err());
        assert_eq!(read(tmp.path(), "a"), "outside");
        assert!(save(tmp.path(), None, " .. ", "x").is_err());
        assert!(save(tmp.path(), None, "empty", " \n").is_err());
    }

    #[test]
    fn french_template_errors() {
        crate::i18n::set_current(std::rc::Rc::new(crate::i18n::Texts::new(crate::i18n::Lang::Fr).unwrap()));
        let tmp = tempfile::tempdir().unwrap();
        let err = |r: io::Result<String>| r.unwrap_err().to_string();
        save(tmp.path(), None, "a", "one").unwrap();
        assert_eq!(err(save(tmp.path(), None, "a", "x")), "Il existe déjà un modèle nommé a");
        assert_eq!(err(save(tmp.path(), None, " .. ", "x")), "Donnez un nom au modèle");
        assert_eq!(err(save(tmp.path(), None, "b", " \n")), "Le modèle est vide");
        fs::write(path(tmp.path(), "a"), "outside").unwrap();
        assert_eq!(err(save(tmp.path(), Some(("a", "one")), "a", "mine")), "Un autre programme a modifié ce modèle. Annulez et rouvrez-le");
    }
}

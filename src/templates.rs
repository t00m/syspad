//! Templates for new notes: `.md` files in the `.template` folder inside the notes folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::naming::sanitize_file_stem;
use crate::store::{create_file, write_atomic};

pub const DIR_NAME: &str = ".template";

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg)
}

fn folder(notes_dir: &Path) -> PathBuf {
    notes_dir.join(DIR_NAME)
}

pub fn path(notes_dir: &Path, name: &str) -> PathBuf {
    folder(notes_dir).join(format!("{name}.md"))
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
        _ => sanitize_file_stem(name).ok_or_else(|| invalid("Give the template a name"))?,
    };
    if text.trim().is_empty() {
        return Err(invalid("The template is empty"));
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
            return Err(io::Error::other("Another program changed this template. Cancel and open it again"));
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

fn create(target: &Path, name: &str, text: &str) -> io::Result<()> {
    create_file(target, text.as_bytes()).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => io::Error::new(e.kind(), format!("There is already a template called {name}")),
        _ => e,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(dir: &Path, name: &str) -> String {
        fs::read_to_string(path(dir, name)).unwrap()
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
}

//! The `resources` folder of a notes folder, laid out as KB4IT expects, and the move of older folders into it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::attachments::{self, Kind};
use crate::store::write_atomic;

pub const TEMPLATES: &str = "resources/templates";
pub const ATTACHMENTS: &str = "resources/attachments";
pub const IMAGES: &str = "resources/images";
/// Folders of syspad 1.5.0 and older.
pub const OLD_TEMPLATES: &str = ".template";
pub const OLD_ATTACHMENTS: &str = ".attachments";

/// A folder given as `a/b`, inside the notes folder.
pub fn dir(notes_dir: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(notes_dir.to_path_buf(), |p, part| p.join(part))
}

/// What a move to `resources` did: paths it changed, relative and with `/`, notes it rewrote and errors.
#[derive(Debug, Default, PartialEq)]
pub struct Moved {
    pub paths: Vec<String>,
    pub notes: Vec<PathBuf>,
    pub errors: Vec<String>,
}

/// Moves the files of `.template` and `.attachments` into `resources`, and points the links in notes to the new place.
pub fn migrate(notes_dir: &Path) -> Moved {
    let mut moved = Moved::default();
    let mut links = Vec::new();
    for old in [OLD_TEMPLATES, OLD_ATTACHMENTS] {
        let folder = dir(notes_dir, old);
        let Ok(entries) = fs::read_dir(&folder) else { continue };
        let mut names: Vec<String> = entries
            .filter_map(|e| e.ok())
            .filter(|e| fs::metadata(e.path()).is_ok_and(|m| m.is_file()))
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter(|n| !n.starts_with('.'))
            .collect();
        names.sort();
        for name in names {
            let target = if old == OLD_TEMPLATES { TEMPLATES } else { Kind::of(&name).dir() };
            let from = format!("{old}/{name}");
            match move_one(notes_dir, &from, target, &name) {
                Ok(new) => {
                    let to = format!("{target}/{new}");
                    if old == OLD_ATTACHMENTS {
                        links.push((name, to.clone()));
                    }
                    moved.paths.extend([from, to]);
                }
                Err(e) => moved.errors.push(format!("Can't move {from} to resources: {e}")),
            }
        }
        // Only an empty folder goes; anything left stays where it is.
        let _ = fs::remove_dir(&folder);
    }
    if !links.is_empty() {
        rewrite_notes(notes_dir, &links, &mut moved);
    }
    moved
}

/// Moves one file, or drops it when the target holds the same bytes. Returns the name it has now.
fn move_one(notes_dir: &Path, from: &str, target: &str, name: &str) -> io::Result<String> {
    let source = dir(notes_dir, from);
    let folder = dir(notes_dir, target);
    fs::create_dir_all(&folder)?;
    let mut n = 1;
    loop {
        let candidate = attachments::numbered_name(name, n);
        let path = folder.join(&candidate);
        if fs::symlink_metadata(&path).is_err() {
            fs::rename(&source, &path)?;
            return Ok(candidate);
        }
        if path.is_file() && fs::read(&path)? == fs::read(&source)? {
            fs::remove_file(&source)?;
            return Ok(candidate);
        }
        n += 1;
    }
}

fn rewrite_notes(notes_dir: &Path, links: &[(String, String)], moved: &mut Moved) {
    let Ok(entries) = fs::read_dir(notes_dir) else { return };
    let mut notes: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| !n.starts_with('.') && n.to_lowercase().ends_with(".md")))
        .collect();
    notes.sort();
    for note in notes {
        let Ok(text) = fs::read_to_string(&note) else { continue };
        let new = rewrite_links(&text, links);
        if new == text {
            continue;
        }
        let name = note.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match write_atomic(&note, &new) {
            Ok(()) => {
                moved.paths.push(name);
                moved.notes.push(note);
            }
            Err(e) => moved.errors.push(format!("Can't update the links in {name}: {e}")),
        }
    }
}

/// Points `(.attachments/name)` and `(<.attachments/name>)` to the new path of each moved file.
pub fn rewrite_links(text: &str, links: &[(String, String)]) -> String {
    let mut text = text.to_string();
    for (name, to) in links {
        let bracketed = format!("(<{to}>)");
        let plain = if attachments::needs_brackets(to) { bracketed.clone() } else { format!("({to})") };
        text = text.replace(&format!("(<{OLD_ATTACHMENTS}/{name}>)"), &bracketed);
        text = text.replace(&format!("({OLD_ATTACHMENTS}/{name})"), &plain);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(dir: &Path, rel: &str, text: &str) {
        let path = super::dir(dir, rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn get(dir: &Path, rel: &str) -> String {
        fs::read_to_string(super::dir(dir, rel)).unwrap()
    }

    #[test]
    fn folders_follow_kb4it() {
        let notes = Path::new("notes");
        assert_eq!(dir(notes, TEMPLATES), notes.join("resources").join("templates"));
        assert_eq!(dir(notes, ATTACHMENTS), notes.join("resources").join("attachments"));
        assert_eq!(dir(notes, IMAGES), notes.join("resources").join("images"));
    }

    #[test]
    fn nothing_to_move() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(migrate(tmp.path()), Moved::default());
        assert!(!tmp.path().join("resources").exists());
    }

    #[test]
    fn templates_move() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), ".template/change.md", "# Change");
        let moved = migrate(tmp.path());
        assert_eq!(get(tmp.path(), "resources/templates/change.md"), "# Change");
        assert!(!tmp.path().join(".template").exists());
        assert_eq!(moved.paths, [".template/change.md", "resources/templates/change.md"]);
        assert!(moved.errors.is_empty());
    }

    #[test]
    fn attachments_and_images_move_apart() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), ".attachments/a.PNG", "png");
        put(tmp.path(), ".attachments/b.pdf", "pdf");
        migrate(tmp.path());
        assert_eq!(get(tmp.path(), "resources/images/a.PNG"), "png");
        assert_eq!(get(tmp.path(), "resources/attachments/b.pdf"), "pdf");
        assert!(!tmp.path().join(".attachments").exists());
    }

    #[test]
    fn links_in_notes_follow() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), ".attachments/a.png", "png");
        put(tmp.path(), ".attachments/my doc.pdf", "pdf");
        let note = "![a.png](.attachments/a.png) and [my doc.pdf](<.attachments/my doc.pdf>), not `.attachments/a.png`";
        put(tmp.path(), "20261213_101010-ops.md", note);
        put(tmp.path(), "other.md", "no links");
        let moved = migrate(tmp.path());
        let want = "![a.png](resources/images/a.png) and [my doc.pdf](<resources/attachments/my doc.pdf>), not `.attachments/a.png`";
        assert_eq!(get(tmp.path(), "20261213_101010-ops.md"), want);
        assert_eq!(get(tmp.path(), "other.md"), "no links");
        assert_eq!(moved.notes, [tmp.path().join("20261213_101010-ops.md")]);
        assert!(moved.paths.contains(&"20261213_101010-ops.md".to_string()));
    }

    #[test]
    fn taken_name_keeps_both() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), ".template/change.md", "old");
        put(tmp.path(), "resources/templates/change.md", "new");
        put(tmp.path(), ".attachments/a.png", "old");
        put(tmp.path(), "resources/images/a.png", "new");
        put(tmp.path(), "n.md", "![a](.attachments/a.png)");
        migrate(tmp.path());
        assert_eq!(get(tmp.path(), "resources/templates/change.md"), "new");
        assert_eq!(get(tmp.path(), "resources/templates/change (2).md"), "old");
        assert_eq!(get(tmp.path(), "resources/images/a (2).png"), "old");
        assert_eq!(get(tmp.path(), "n.md"), "![a](<resources/images/a (2).png>)");
    }

    #[test]
    fn same_content_is_dropped() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), ".template/change.md", "same");
        put(tmp.path(), "resources/templates/change.md", "same");
        let moved = migrate(tmp.path());
        assert!(!tmp.path().join(".template").exists());
        assert!(!tmp.path().join("resources/templates/change (2).md").exists());
        assert_eq!(moved.paths, [".template/change.md", "resources/templates/change.md"]);
    }

    #[test]
    fn folders_and_hidden_files_stay() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), ".attachments/sub/x", "x");
        put(tmp.path(), ".attachments/.hidden", "h");
        put(tmp.path(), ".attachments/a.txt", "a");
        migrate(tmp.path());
        assert_eq!(get(tmp.path(), ".attachments/sub/x"), "x");
        assert_eq!(get(tmp.path(), ".attachments/.hidden"), "h");
        assert_eq!(get(tmp.path(), "resources/attachments/a.txt"), "a");
    }

    #[test]
    fn failed_move_is_reported_and_kept() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), ".attachments/a.png", "png");
        put(tmp.path(), "n.md", "![a](.attachments/a.png)");
        fs::write(tmp.path().join("resources"), "a file, not a folder").unwrap();
        let moved = migrate(tmp.path());
        assert_eq!(moved.errors.len(), 1);
        assert!(moved.errors[0].starts_with("Can't move .attachments/a.png to resources: "), "{:?}", moved.errors);
        assert_eq!(get(tmp.path(), ".attachments/a.png"), "png");
        assert_eq!(get(tmp.path(), "n.md"), "![a](.attachments/a.png)");
        assert!(moved.paths.is_empty());
    }
}

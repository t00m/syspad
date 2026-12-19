//! Moves a note from one notes folder to another, with the attachments and images it links.

use std::fs;
use std::io;
use std::path::Path;

use crate::resources::{ATTACHMENTS, IMAGES};
use crate::store::create_file_like;

#[derive(Debug)]
pub enum MoveError {
    /// This path, relative to the target folder, holds another file already.
    Taken(String),
    Io(io::Error),
}

impl From<io::Error> for MoveError {
    fn from(e: io::Error) -> Self {
        MoveError::Io(e)
    }
}

/// Targets of links and images in `resources/attachments` and `resources/images`, each once, in order.
pub fn linked_files(text: &str) -> Vec<String> {
    use pulldown_cmark::{Event, Parser, Tag};
    let mut found: Vec<String> = Vec::new();
    for event in Parser::new(text) {
        let dest = match event {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => dest_url.to_string(),
            _ => continue,
        };
        let inside = [ATTACHMENTS, IMAGES].iter().any(|d| dest.strip_prefix(d).is_some_and(|n| n.starts_with('/')));
        if inside && !dest.split('/').any(|p| p == ".." || p == ".") && !found.contains(&dest) {
            found.push(dest);
        }
    }
    found
}

fn local(dir: &Path, rel: &str) -> std::path::PathBuf {
    crate::resources::dir(dir, rel)
}

/// Moves the note at `note` from folder `from` to folder `to` under the same name, and copies the files it links
/// that `to` lacks. Checks everything before it writes; on an error it removes what it wrote and the source stays.
/// Returns the paths it created in `to`, relative and with `/`.
pub fn move_note(note: &Path, from: &Path, to: &Path) -> Result<Vec<String>, MoveError> {
    let name = note.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let bytes = fs::read(note)?;
    if to.join(&name).exists() {
        return Err(MoveError::Taken(name));
    }
    let mut copies = Vec::new();
    for rel in linked_files(&String::from_utf8_lossy(&bytes)) {
        // A link to a missing file stays as it is.
        let Ok(source) = fs::read(local(from, &rel)) else { continue };
        match fs::read(local(to, &rel)) {
            Ok(there) if there == source => {}
            Ok(_) => return Err(MoveError::Taken(rel)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => copies.push((rel, source)),
            Err(e) => return Err(e.into()),
        }
    }
    let mut created: Vec<String> = Vec::new();
    let undo = |created: &[String]| {
        for rel in created {
            let _ = fs::remove_file(local(to, rel));
        }
    };
    let result = (|| -> io::Result<()> {
        for (rel, source) in &copies {
            let path = local(to, rel);
            fs::create_dir_all(path.parent().unwrap_or(to))?;
            create_file_like(&path, source, &local(from, rel))?;
            created.push(rel.clone());
        }
        create_file_like(&to.join(&name), &bytes, note)?;
        created.push(name.clone());
        fs::remove_file(note)
    })();
    match result {
        Ok(()) => Ok(created),
        Err(e) => {
            undo(&created);
            Err(e.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    const NOTE: &str = "20261201_193400-infra.md";

    fn two() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let (work, home) = (tmp.path().join("work"), tmp.path().join("home"));
        fs::create_dir_all(&work).unwrap();
        fs::create_dir_all(&home).unwrap();
        (tmp, work, home)
    }

    fn put(dir: &Path, rel: &str, bytes: &[u8]) {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn linked_files_are_resources_only() {
        let text = "![e](resources/images/error.png) [c](resources/attachments/nginx.conf)\n\
                    [m](<resources/attachments/vendor manual (v2).pdf>) [w](https://x.org) [u](../resources/images/a.png)\n\
                    [d](resources/attachments/../../etc/passwd) [again](resources/images/error.png) [t](resources/templates/x.md)";
        assert_eq!(
            linked_files(text),
            ["resources/images/error.png", "resources/attachments/nginx.conf", "resources/attachments/vendor manual (v2).pdf"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn move_keeps_name_text_and_mode() {
        use std::os::unix::fs::PermissionsExt;
        let (_tmp, work, home) = two();
        put(&work, NOTE, b"# Disk\ndf -h");
        fs::set_permissions(work.join(NOTE), fs::Permissions::from_mode(0o640)).unwrap();
        let created = move_note(&work.join(NOTE), &work, &home).unwrap();
        assert_eq!(created, [NOTE]);
        assert_eq!(fs::read(home.join(NOTE)).unwrap(), b"# Disk\ndf -h");
        assert_eq!(fs::metadata(home.join(NOTE)).unwrap().permissions().mode() & 0o777, 0o640);
        assert!(!work.join(NOTE).exists());
    }

    #[test]
    fn move_copies_linked_files() {
        let (_tmp, work, home) = two();
        put(&work, NOTE, b"![e](resources/images/error.png) [c](resources/attachments/nginx.conf) [gone](resources/images/gone.png)");
        put(&work, "resources/images/error.png", b"png");
        put(&work, "resources/attachments/nginx.conf", b"conf");
        let created = move_note(&work.join(NOTE), &work, &home).unwrap();
        assert_eq!(created, ["resources/images/error.png", "resources/attachments/nginx.conf", NOTE]);
        assert_eq!(fs::read(home.join("resources/images/error.png")).unwrap(), b"png");
        assert_eq!(fs::read(home.join("resources/attachments/nginx.conf")).unwrap(), b"conf");
        assert!(work.join("resources/images/error.png").exists() && work.join("resources/attachments/nginx.conf").exists());
    }

    #[test]
    fn move_reuses_identical_files() {
        let (_tmp, work, home) = two();
        put(&work, NOTE, b"![e](resources/images/error.png)");
        put(&work, "resources/images/error.png", b"png");
        put(&home, "resources/images/error.png", b"png");
        assert_eq!(move_note(&work.join(NOTE), &work, &home).unwrap(), [NOTE]);
        assert!(home.join(NOTE).exists());
    }

    #[test]
    fn move_refuses_a_taken_name() {
        let (_tmp, work, home) = two();
        put(&work, NOTE, b"work");
        put(&home, NOTE, b"home");
        assert!(matches!(move_note(&work.join(NOTE), &work, &home), Err(MoveError::Taken(p)) if p == NOTE));
        assert_eq!(fs::read(work.join(NOTE)).unwrap(), b"work");
        assert_eq!(fs::read(home.join(NOTE)).unwrap(), b"home");
    }

    #[test]
    fn move_refuses_a_different_linked_file() {
        let (_tmp, work, home) = two();
        put(&work, NOTE, b"[c](resources/attachments/a.conf) ![e](resources/images/error.png)");
        put(&work, "resources/attachments/a.conf", b"a");
        put(&work, "resources/images/error.png", b"png");
        put(&home, "resources/images/error.png", b"other");
        let err = move_note(&work.join(NOTE), &work, &home).unwrap_err();
        assert!(matches!(&err, MoveError::Taken(p) if p == "resources/images/error.png"), "{err:?}");
        // The checks come first: nothing was copied.
        assert!(!home.join("resources/attachments/a.conf").exists());
        assert!(!home.join(NOTE).exists() && work.join(NOTE).exists());
    }

    #[cfg(unix)]
    #[test]
    fn move_failure_leaves_the_source() {
        use std::os::unix::fs::PermissionsExt;
        let (_tmp, work, home) = two();
        put(&work, NOTE, b"![e](resources/images/error.png)");
        put(&work, "resources/images/error.png", b"png");
        // The source folder can't lose the note, so the copies must go again.
        fs::set_permissions(&work, fs::Permissions::from_mode(0o555)).unwrap();
        let result = move_note(&work.join(NOTE), &work, &home);
        fs::set_permissions(&work, fs::Permissions::from_mode(0o755)).unwrap();
        // Root may write anywhere, so the failure can only be seen as another user.
        if result.is_ok() {
            return;
        }
        assert!(matches!(result, Err(MoveError::Io(_))));
        assert!(work.join(NOTE).exists());
        assert!(!home.join(NOTE).exists());
        assert!(!home.join("resources/images/error.png").exists());
    }
}

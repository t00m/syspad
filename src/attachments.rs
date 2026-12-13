//! Attachments: any files, kept as they are in the `.attachments` folder inside the notes folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::naming::sanitize_file_stem;
use crate::store::create_file;

pub const DIR_NAME: &str = ".attachments";
/// Largest file that can be attached: 10 MB.
pub const LIMIT: u64 = 10 * 1024 * 1024;
const IMAGES: &[&str] = &["png", "jpg", "jpeg", "gif", "svg", "webp", "bmp"];

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    pub name: String,
    pub size: u64,
}

pub fn folder(notes_dir: &Path) -> PathBuf {
    notes_dir.join(DIR_NAME)
}

pub fn path(notes_dir: &Path, name: &str) -> PathBuf {
    folder(notes_dir).join(name)
}

/// Files directly in the folder, sorted without looking at case. Hidden files and folders are left out.
pub fn list(notes_dir: &Path) -> io::Result<Vec<Attachment>> {
    let entries = match fs::read_dir(folder(notes_dir)) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_string) else { continue };
        // Follows symlinks, so a linked file counts and a linked folder does not.
        match fs::metadata(entry.path()) {
            Ok(meta) if meta.is_file() && !name.starts_with('.') => found.push(Attachment { name, size: meta.len() }),
            _ => {}
        }
    }
    found.sort_by_key(|a| (a.name.to_lowercase(), a.name.clone()));
    Ok(found)
}

/// True when the name holds the query, without looking at case.
pub fn matches(name: &str, query: &str) -> bool {
    name.to_lowercase().contains(&query.trim().to_lowercase())
}

/// Markdown link to an attachment. Images get `!`, names with spaces or parentheses a `<...>` target.
pub fn link(name: &str) -> String {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    let bang = if IMAGES.contains(&ext.as_str()) { "!" } else { "" };
    let target = format!("{DIR_NAME}/{name}");
    let target = if name.contains([' ', '(', ')']) { format!("<{target}>") } else { target };
    format!("{bang}[{name}]({target})")
}

/// `stem (n).ext` for n of 2 and more, the name itself for less.
pub fn numbered_name(name: &str, n: u32) -> String {
    if n < 2 {
        return name.to_string();
    }
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => format!("{stem} ({n}).{ext}"),
        _ => format!("{name} ({n})"),
    }
}

/// Copies a file into the folder under its name, or the first free ` (n)` name. Returns the name used.
pub fn add(notes_dir: &Path, source: &Path) -> io::Result<String> {
    let meta = fs::metadata(source)?;
    if meta.is_dir() {
        return Err(io::Error::other("it is a folder"));
    }
    if meta.len() > LIMIT {
        return Err(io::Error::other("larger than 10 MB"));
    }
    let name = source.file_name().and_then(|n| n.to_str()).and_then(sanitize_file_stem).ok_or_else(|| io::Error::other("the file has no usable name"))?;
    let bytes = fs::read(source)?;
    fs::create_dir_all(folder(notes_dir))?;
    let mut n = 1;
    loop {
        let candidate = numbered_name(&name, n);
        match create_file(&path(notes_dir, &candidate), &bytes) {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Renames an attachment and returns its new name.
pub fn rename(notes_dir: &Path, old: &str, new: &str) -> io::Result<String> {
    let new = sanitize_file_stem(new).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Give the attachment a name"))?;
    let (source, target) = (path(notes_dir, old), path(notes_dir, &new));
    if new == old {
        return Ok(new);
    }
    let case_only = crate::store::same_file(&source, &target);
    if target.exists() && !case_only {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("There is already an attachment called {new}")));
    }
    fs::rename(&source, &target)?;
    Ok(new)
}

/// Text that the secret finder can read: UTF-8 without NUL bytes.
pub fn is_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    fn names(dir: &Path) -> Vec<String> {
        list(dir).unwrap().into_iter().map(|a| a.name).collect()
    }

    #[test]
    fn add_copies_into_a_new_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let (notes, src) = (tmp.path().join("notes"), tmp.path().join("src"));
        fs::create_dir(&notes).unwrap();
        let source = put(&src, "nginx.conf", b"server {}\n");
        assert_eq!(add(&notes, &source).unwrap(), "nginx.conf");
        assert_eq!(fs::read(path(&notes, "nginx.conf")).unwrap(), b"server {}\n");
        assert_eq!(fs::read(&source).unwrap(), b"server {}\n");
    }

    #[test]
    fn lists_only_visible_files() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(list(tmp.path()).unwrap(), []);
        let dir = folder(tmp.path());
        put(&dir, "b.pdf", b"12345");
        put(&dir, "A.png", b"1");
        put(&dir, ".hidden", b"x");
        fs::create_dir_all(dir.join("sub")).unwrap();
        let want = [Attachment { name: "A.png".into(), size: 1 }, Attachment { name: "b.pdf".into(), size: 5 }];
        assert_eq!(list(tmp.path()).unwrap(), want);
    }

    #[test]
    fn matches_ignores_case() {
        assert!(matches("nginx.conf", "NGI"));
        assert!(matches("nginx.conf", ""));
        assert!(!matches("app.log", "ngi"));
    }

    #[test]
    fn plain_link() {
        assert_eq!(link("nginx.conf"), "[nginx.conf](.attachments/nginx.conf)");
    }

    #[test]
    fn image_link() {
        assert_eq!(link("error.PNG"), "![error.PNG](.attachments/error.PNG)");
        assert_eq!(link("a.jpeg"), "![a.jpeg](.attachments/a.jpeg)");
    }

    #[test]
    fn link_with_spaces_parses() {
        let name = "vendor manual (v2).pdf";
        let link = link(name);
        assert_eq!(link, "[vendor manual (v2).pdf](<.attachments/vendor manual (v2).pdf>)");
        let dests: Vec<String> = pulldown_cmark::Parser::new(&link)
            .filter_map(|e| match e {
                pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link { dest_url, .. }) => Some(dest_url.to_string()),
                _ => None,
            })
            .collect();
        assert_eq!(dests, [format!(".attachments/{name}")]);
    }

    #[test]
    fn numbered_names() {
        assert_eq!(numbered_name("nginx.conf", 1), "nginx.conf");
        assert_eq!(numbered_name("nginx.conf", 2), "nginx (2).conf");
        assert_eq!(numbered_name("archive.tar.gz", 3), "archive.tar (3).gz");
        assert_eq!(numbered_name("README", 2), "README (2)");
    }

    #[test]
    fn taken_name_is_numbered() {
        let tmp = tempfile::tempdir().unwrap();
        put(&folder(tmp.path()), "nginx.conf", b"first");
        let source = put(&tmp.path().join("src"), "nginx.conf", b"second");
        assert_eq!(add(tmp.path(), &source).unwrap(), "nginx (2).conf");
        assert_eq!(add(tmp.path(), &source).unwrap(), "nginx (3).conf");
        assert_eq!(fs::read(path(tmp.path(), "nginx.conf")).unwrap(), b"first");
        assert_eq!(fs::read(path(tmp.path(), "nginx (2).conf")).unwrap(), b"second");
    }

    #[test]
    fn size_limit() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        fs::create_dir(&src).unwrap();
        let exact = src.join("ok.iso");
        fs::File::create(&exact).unwrap().set_len(LIMIT).unwrap();
        let big = src.join("big.iso");
        fs::File::create(&big).unwrap().set_len(LIMIT + 1).unwrap();
        assert_eq!(add(tmp.path(), &exact).unwrap(), "ok.iso");
        assert_eq!(add(tmp.path(), &big).unwrap_err().to_string(), "larger than 10 MB");
        assert_eq!(names(tmp.path()), ["ok.iso"]);
    }

    #[test]
    fn folders_and_missing_files_are_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let etc = tmp.path().join("etc");
        fs::create_dir(&etc).unwrap();
        assert_eq!(add(tmp.path(), &etc).unwrap_err().to_string(), "it is a folder");
        assert!(add(tmp.path(), &tmp.path().join("gone.txt")).is_err());
        assert_eq!(names(tmp.path()), Vec::<String>::new());
    }

    #[test]
    fn rename() {
        let tmp = tempfile::tempdir().unwrap();
        put(&folder(tmp.path()), "a.txt", b"a");
        put(&folder(tmp.path()), "b.txt", b"b");
        assert_eq!(super::rename(tmp.path(), "a.txt", " c.txt ").unwrap(), "c.txt");
        assert_eq!(names(tmp.path()), ["b.txt", "c.txt"]);
        assert_eq!(super::rename(tmp.path(), "c.txt", "C.txt").unwrap(), "C.txt");
        assert_eq!(names(tmp.path()), ["b.txt", "C.txt"]);
    }

    #[test]
    fn rename_refuses_taken_and_empty() {
        let tmp = tempfile::tempdir().unwrap();
        put(&folder(tmp.path()), "a.txt", b"a");
        put(&folder(tmp.path()), "b.txt", b"b");
        let err = super::rename(tmp.path(), "a.txt", "b.txt").unwrap_err();
        assert_eq!(err.to_string(), "There is already an attachment called b.txt");
        let err = super::rename(tmp.path(), "a.txt", " .. ").unwrap_err();
        assert_eq!(err.to_string(), "Give the attachment a name");
        assert_eq!(names(tmp.path()), ["a.txt", "b.txt"]);
        assert_eq!(fs::read(path(tmp.path(), "b.txt")).unwrap(), b"b");
    }

    #[test]
    fn text_is_utf8_without_nul() {
        assert!(is_text(b"password=hunter2\n"));
        assert!(!is_text(b"\x89PNG\x00password=hunter2"));
        assert!(!is_text(&[0xff, 0xfe, b'a']));
    }
}

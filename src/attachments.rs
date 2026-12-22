//! Attachments and images: any files, kept as they are in `resources/attachments` and `resources/images` inside the notes folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::naming::sanitize_file_stem;
use crate::resources;
use crate::store::create_file;

/// Largest file that can be attached: 10 MB.
pub const LIMIT: u64 = 10 * 1024 * 1024;
const IMAGES: &[&str] = &["png", "jpg", "jpeg", "gif", "svg", "webp", "bmp"];

/// Where a file goes: images to `resources/images`, any other file to `resources/attachments`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Attachment,
    Image,
}

impl Kind {
    /// The kind a file name has, by its extension.
    pub fn of(name: &str) -> Kind {
        if is_image(name) { Kind::Image } else { Kind::Attachment }
    }

    /// The folder, relative to the notes folder, with `/`.
    pub fn dir(self) -> &'static str {
        match self {
            Kind::Attachment => resources::ATTACHMENTS,
            Kind::Image => resources::IMAGES,
        }
    }

    /// The word for one file of this kind.
    pub fn noun(self) -> &'static str {
        match self {
            Kind::Attachment => "attachment",
            Kind::Image => "image",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    pub name: String,
    pub size: u64,
}

fn is_image(name: &str) -> bool {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    IMAGES.contains(&ext.as_str())
}

pub fn folder(notes_dir: &Path, kind: Kind) -> PathBuf {
    resources::dir(notes_dir, kind.dir())
}

pub fn path(notes_dir: &Path, kind: Kind, name: &str) -> PathBuf {
    folder(notes_dir, kind).join(name)
}

/// Files directly in the folder, sorted without looking at case. Hidden files and folders are left out.
pub fn list(notes_dir: &Path, kind: Kind) -> io::Result<Vec<Attachment>> {
    let entries = match fs::read_dir(folder(notes_dir, kind)) {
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

/// True when a link target needs `<...>` to stay one target in Markdown.
pub fn needs_brackets(target: &str) -> bool {
    target.contains([' ', '(', ')'])
}

/// Markdown link to a file. Images get `!`, names with spaces or parentheses a `<...>` target.
pub fn link(kind: Kind, name: &str) -> String {
    let bang = if is_image(name) { "!" } else { "" };
    let target = format!("{}/{name}", kind.dir());
    let target = if needs_brackets(&target) { format!("<{target}>") } else { target };
    format!("{bang}[{name}]({target})")
}

/// Markdown link to an image with an alternative text; the file name stands in for an empty one.
pub fn image_with_alt(name: &str, alt: &str) -> String {
    let alt = alt.split_whitespace().collect::<Vec<_>>().join(" ");
    if alt.is_empty() {
        return link(Kind::Image, name);
    }
    let mut text = String::new();
    for c in alt.chars() {
        // These would end the text early or open a code span.
        if matches!(c, '\\' | '[' | ']' | '`') {
            text.push('\\');
        }
        text.push(c);
    }
    let target = format!("{}/{name}", Kind::Image.dir());
    let target = if needs_brackets(&target) { format!("<{target}>") } else { target };
    format!("![{text}]({target})")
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

/// Copies a file into the folder its extension gives, under its name or the first free ` (n)` name.
/// Returns where it went and the name used.
pub fn add(notes_dir: &Path, source: &Path) -> io::Result<(Kind, String)> {
    let meta = fs::metadata(source)?;
    if meta.is_dir() {
        return Err(io::Error::other(crate::tr!("attach-is-folder")));
    }
    if meta.len() > LIMIT {
        return Err(io::Error::other(crate::tr!("attach-too-big")));
    }
    let name = source.file_name().and_then(|n| n.to_str()).and_then(sanitize_file_stem).ok_or_else(|| io::Error::other(crate::tr!("attach-no-name")))?;
    add_bytes(notes_dir, &name, &fs::read(source)?)
}

/// Writes bytes as a new file named `name` in the folder its extension gives, or under the first free ` (n)` name.
pub fn add_bytes(notes_dir: &Path, name: &str, bytes: &[u8]) -> io::Result<(Kind, String)> {
    if bytes.len() as u64 > LIMIT {
        return Err(io::Error::other(crate::tr!("attach-too-big")));
    }
    let kind = Kind::of(name);
    fs::create_dir_all(folder(notes_dir, kind))?;
    let mut n = 1;
    loop {
        let candidate = numbered_name(name, n);
        match create_file(&path(notes_dir, kind, &candidate), bytes) {
            Ok(()) => return Ok((kind, candidate)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Writes bytes as a new image with exactly this name. A taken name is an `AlreadyExists` error.
pub fn add_image(notes_dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder(notes_dir, Kind::Image))?;
    create_file(&path(notes_dir, Kind::Image, name), bytes)
}

/// A picture as PNG bytes, from its size and its pixels as RGBA.
pub fn png(width: u32, height: u32, rgba: Vec<u8>) -> io::Result<Vec<u8>> {
    let image = image::RgbaImage::from_raw(width, height, rgba).ok_or_else(|| io::Error::other(crate::tr!("attach-bad-picture")))?;
    let mut out = io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).map_err(io::Error::other)?;
    Ok(out.into_inner())
}

/// Renames a file in its folder and returns its new name.
pub fn rename(notes_dir: &Path, kind: Kind, old: &str, new: &str) -> io::Result<String> {
    let noun = kind.noun();
    let new = sanitize_file_stem(new).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, crate::tr!("attach-give-name", kind = noun)))?;
    let (source, target) = (path(notes_dir, kind, old), path(notes_dir, kind, &new));
    if new == old {
        return Ok(new);
    }
    let case_only = crate::store::same_file(&source, &target);
    if target.exists() && !case_only {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, crate::tr!("attach-name-taken", kind = noun, name = new.clone())));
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
        list(dir, Kind::Attachment).unwrap().into_iter().map(|a| a.name).collect()
    }

    /// Makes `tr!` on this test's thread use Spanish.
    fn spanish() {
        crate::i18n::set_current(std::rc::Rc::new(crate::i18n::Texts::new(crate::i18n::Lang::Es).unwrap()));
    }

    #[test]
    fn errors_follow_the_language() {
        spanish();
        let tmp = tempfile::tempdir().unwrap();
        let notes = tmp.path();
        let err = |r: io::Result<(Kind, String)>| r.unwrap_err().to_string();
        assert_eq!(err(add(notes, tmp.path())), "es una carpeta");
        assert_eq!(err(add_bytes(notes, "big.bin", &vec![0; LIMIT as usize + 1])), "mayor de 10 MB");
        let source = put(&tmp.path().join("src"), "??", b"x");
        assert_eq!(err(add(notes, &source)), "el archivo no tiene un nombre que se pueda usar");
        assert_eq!(png(2, 2, vec![0; 3]).unwrap_err().to_string(), "la imagen no tiene el tamaño correcto");
        add_bytes(notes, "a.png", b"a").unwrap();
        add_bytes(notes, "b.png", b"b").unwrap();
        assert_eq!(super::rename(notes, Kind::Image, "a.png", "??").unwrap_err().to_string(), "Dale un nombre a la imagen");
        assert_eq!(super::rename(notes, Kind::Image, "a.png", "b.png").unwrap_err().to_string(), "Ya hay una imagen llamada b.png");
        add_bytes(notes, "a.txt", b"a").unwrap();
        assert_eq!(super::rename(notes, Kind::Attachment, "a.txt", "?").unwrap_err().to_string(), "Dale un nombre al adjunto");
    }

    #[test]
    fn too_big_in_spanish() {
        spanish();
        let tmp = tempfile::tempdir().unwrap();
        let source = put(tmp.path(), "big.iso", &vec![0; LIMIT as usize + 1]);
        assert_eq!(add(&tmp.path().join("notes"), &source).unwrap_err().to_string(), "mayor de 10 MB");
    }

    #[test]
    fn add_copies_into_a_new_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let (notes, src) = (tmp.path().join("notes"), tmp.path().join("src"));
        fs::create_dir(&notes).unwrap();
        let source = put(&src, "nginx.conf", b"server {}\n");
        assert_eq!(add(&notes, &source).unwrap(), (Kind::Attachment, "nginx.conf".to_string()));
        assert_eq!(fs::read(path(&notes, Kind::Attachment, "nginx.conf")).unwrap(), b"server {}\n");
        assert_eq!(fs::read(&source).unwrap(), b"server {}\n");
    }

    #[test]
    fn lists_only_visible_files() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(list(tmp.path(), Kind::Attachment).unwrap(), []);
        let dir = folder(tmp.path(), Kind::Attachment);
        put(&dir, "b.pdf", b"12345");
        put(&dir, "A.png", b"1");
        put(&dir, ".hidden", b"x");
        fs::create_dir_all(dir.join("sub")).unwrap();
        let want = [Attachment { name: "A.png".into(), size: 1 }, Attachment { name: "b.pdf".into(), size: 5 }];
        assert_eq!(list(tmp.path(), Kind::Attachment).unwrap(), want);
    }

    #[test]
    fn matches_ignores_case() {
        assert!(matches("nginx.conf", "NGI"));
        assert!(matches("nginx.conf", ""));
        assert!(!matches("app.log", "ngi"));
    }

    #[test]
    fn plain_link() {
        assert_eq!(link(Kind::Attachment, "nginx.conf"), "[nginx.conf](resources/attachments/nginx.conf)");
    }

    #[test]
    fn image_link() {
        assert_eq!(link(Kind::Image, "error.PNG"), "![error.PNG](resources/images/error.PNG)");
        assert_eq!(link(Kind::Image, "a.jpeg"), "![a.jpeg](resources/images/a.jpeg)");
    }

    #[test]
    fn image_link_keeps_the_alternative_text() {
        assert_eq!(image_with_alt("a.png", "  "), "![a.png](resources/images/a.png)");
        for alt in ["Disk usage on db01", r"C:\", "[db01] ] [", "a ` b", r"\[x\]"] {
            let text = format!("{}\n\nThen `code`.", image_with_alt("a b.png", alt));
            let blocks = crate::markdown::parse(&text);
            let crate::markdown::Block::Paragraph(spans) = &blocks[0].0 else { panic!("{blocks:?}") };
            let shown: String = spans.iter().map(|s| s.text.as_str()).collect();
            assert_eq!(shown, alt, "{text}");
            assert!(spans.iter().all(|s| s.image && s.link.as_deref() == Some("resources/images/a b.png")), "{spans:?}");
        }
    }

    #[test]
    fn link_with_spaces_parses() {
        let name = "vendor manual (v2).pdf";
        let link = link(Kind::Attachment, name);
        assert_eq!(link, "[vendor manual (v2).pdf](<resources/attachments/vendor manual (v2).pdf>)");
        let dests: Vec<String> = pulldown_cmark::Parser::new(&link)
            .filter_map(|e| match e {
                pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link { dest_url, .. }) => Some(dest_url.to_string()),
                _ => None,
            })
            .collect();
        assert_eq!(dests, [format!("resources/attachments/{name}")]);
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
        put(&folder(tmp.path(), Kind::Attachment), "nginx.conf", b"first");
        let source = put(&tmp.path().join("src"), "nginx.conf", b"second");
        assert_eq!(add(tmp.path(), &source).unwrap().1, "nginx (2).conf");
        assert_eq!(add(tmp.path(), &source).unwrap().1, "nginx (3).conf");
        assert_eq!(fs::read(path(tmp.path(), Kind::Attachment, "nginx.conf")).unwrap(), b"first");
        assert_eq!(fs::read(path(tmp.path(), Kind::Attachment, "nginx (2).conf")).unwrap(), b"second");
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
        assert_eq!(add(tmp.path(), &exact).unwrap().1, "ok.iso");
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
        put(&folder(tmp.path(), Kind::Attachment), "a.txt", b"a");
        put(&folder(tmp.path(), Kind::Attachment), "b.txt", b"b");
        assert_eq!(super::rename(tmp.path(), Kind::Attachment, "a.txt", " c.txt ").unwrap(), "c.txt");
        assert_eq!(names(tmp.path()), ["b.txt", "c.txt"]);
        assert_eq!(super::rename(tmp.path(), Kind::Attachment, "c.txt", "C.txt").unwrap(), "C.txt");
        assert_eq!(names(tmp.path()), ["b.txt", "C.txt"]);
    }

    #[test]
    fn rename_refuses_taken_and_empty() {
        let tmp = tempfile::tempdir().unwrap();
        put(&folder(tmp.path(), Kind::Attachment), "a.txt", b"a");
        put(&folder(tmp.path(), Kind::Attachment), "b.txt", b"b");
        let err = super::rename(tmp.path(), Kind::Attachment, "a.txt", "b.txt").unwrap_err();
        assert_eq!(err.to_string(), "There is already an attachment called b.txt");
        let err = super::rename(tmp.path(), Kind::Attachment, "a.txt", " .. ").unwrap_err();
        assert_eq!(err.to_string(), "Give the attachment a name");
        assert_eq!(names(tmp.path()), ["a.txt", "b.txt"]);
        assert_eq!(fs::read(path(tmp.path(), Kind::Attachment, "b.txt")).unwrap(), b"b");
    }

    #[test]
    fn text_is_utf8_without_nul() {
        assert!(is_text(b"password=hunter2\n"));
        assert!(!is_text(b"\x89PNG\x00password=hunter2"));
        assert!(!is_text(&[0xff, 0xfe, b'a']));
    }

    #[test]
    fn images_go_to_their_own_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        let png = put(&src, "Error.PNG", b"png");
        let conf = put(&src, "b.conf", b"conf");
        assert_eq!(add(tmp.path(), &png).unwrap(), (Kind::Image, "Error.PNG".to_string()));
        assert_eq!(add(tmp.path(), &conf).unwrap(), (Kind::Attachment, "b.conf".to_string()));
        assert_eq!(fs::read(tmp.path().join("resources/images/Error.PNG")).unwrap(), b"png");
        assert_eq!(fs::read(tmp.path().join("resources/attachments/b.conf")).unwrap(), b"conf");
        assert_eq!(list(tmp.path(), Kind::Image).unwrap().len(), 1);
        assert_eq!(names(tmp.path()), ["b.conf"]);
    }

    #[test]
    fn image_rename_says_image() {
        let tmp = tempfile::tempdir().unwrap();
        put(&folder(tmp.path(), Kind::Image), "a.png", b"a");
        put(&folder(tmp.path(), Kind::Image), "b.png", b"b");
        assert_eq!(super::rename(tmp.path(), Kind::Image, "a.png", "").unwrap_err().to_string(), "Give the image a name");
        assert_eq!(super::rename(tmp.path(), Kind::Image, "a.png", "b.png").unwrap_err().to_string(), "There is already an image called b.png");
    }
}

//! Backs notes up to a zip file, and restores them from a zip file or a folder.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Datelike, Duration, Local, NaiveDateTime, Timelike};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::bookmarks::{self, Bookmarks};
use crate::naming::{format_timestamp, note_filename, parse_filename};
use crate::store::create_file;
use crate::attachments::{self, Kind};
use crate::{resources, templates};

pub fn default_name(now: NaiveDateTime) -> String {
    format!("syspad-backup-{}.zip", format_timestamp(now))
}

pub fn export_name(now: NaiveDateTime) -> String {
    format!("syspad-export-{}.zip", format_timestamp(now))
}

/// What a restore did.
#[derive(Debug, Default, PartialEq)]
pub struct Restored {
    pub added: usize,
    /// Already in the notes folder, with the same content.
    pub same: usize,
    /// Added under another name, because a file with other content has the name.
    pub kept_both: usize,
}

impl std::fmt::Display for Restored {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let new = self.added + self.kept_both;
        write!(f, "Restored {new} {}", if new == 1 { "file" } else { "files" })?;
        if self.kept_both > 0 {
            write!(f, ", {} of them next to a different version", self.kept_both)?;
        }
        if self.same > 0 {
            write!(f, ". {} already here", self.same)?;
        }
        Ok(())
    }
}

fn context(e: impl std::fmt::Display, what: &Path) -> io::Error {
    io::Error::other(format!("{}: {e}", what.display()))
}

fn is_md(name: &str) -> bool {
    !name.starts_with('.') && name.len() > 3 && name.to_lowercase().ends_with(".md") && !name.contains(['/', '\\', '\0'])
}

/// A file name without folders, that is not hidden.
fn is_plain(file: &str) -> bool {
    !file.is_empty() && !file.starts_with('.') && !file.contains(['/', '\\', '\0'])
}

/// True for names a backup may hold. Anything else in a zip is ignored, so it can't write elsewhere.
/// The folders of syspad 1.5.0, `.template` and `.attachments`, are known too, so its backups restore.
fn is_known(name: &str) -> bool {
    let inside = |dir: &str| name.strip_prefix(dir).and_then(|n| n.strip_prefix('/'));
    for dir in [resources::ATTACHMENTS, resources::IMAGES, resources::OLD_ATTACHMENTS] {
        if let Some(file) = inside(dir) {
            return is_plain(file);
        }
    }
    let template = inside(templates::DIR_NAME).or_else(|| inside(resources::OLD_TEMPLATES));
    name == bookmarks::FILE_NAME || is_md(template.unwrap_or(name))
}

/// Where a known name goes now: names of syspad 1.5.0 move into `resources`.
fn current_name(name: &str) -> String {
    let inside = |dir: &str| name.strip_prefix(dir).and_then(|n| n.strip_prefix('/'));
    if let Some(file) = inside(resources::OLD_TEMPLATES) {
        return format!("{}/{file}", templates::DIR_NAME);
    }
    if let Some(file) = inside(resources::OLD_ATTACHMENTS) {
        return format!("{}/{file}", Kind::of(file).dir());
    }
    name.to_string()
}

/// Files of a notes folder that belong in a backup, with their name in the zip.
fn files(dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    let mut folders = vec![(dir.to_path_buf(), String::new())];
    for rel in [templates::DIR_NAME, resources::ATTACHMENTS, resources::IMAGES, resources::OLD_TEMPLATES, resources::OLD_ATTACHMENTS] {
        folders.push((resources::dir(dir, rel), format!("{rel}/")));
    }
    for (folder, prefix) in folders {
        let entries = match fs::read_dir(&folder) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !prefix.is_empty() => continue,
            Err(e) => return Err(context(e, &folder)),
        };
        for entry in entries {
            let path = entry?.path();
            let name = format!("{prefix}{}", path.file_name().unwrap_or_default().to_string_lossy());
            if is_known(&name) && path.is_file() {
                found.push((name, path));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Opens a new file that only the owner may read, because notes can hold secrets.
pub(crate) fn private_file(path: &Path) -> io::Result<File> {
    let mut open = File::options();
    open.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, 0o600);
    open.open(path)
}

/// Writes to a temporary file first, so a failure never leaves half a file.
/// An existing file is replaced only if `replace` is set.
pub(crate) fn write_target(target: &Path, replace: bool, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let name = target.file_name().ok_or_else(|| io::Error::other(crate::tr!("files-no-file-name")))?;
    if target.is_dir() || (target.exists() && !replace) {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, crate::tr!("files-exists", path = target.display().to_string())));
    }
    let tmp = target.with_file_name(format!(".{}.tmp", name.to_string_lossy()));
    write(&tmp).and_then(|()| fs::rename(&tmp, target)).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Copies one note to a file, or several notes to a zip file. A missing note fails the whole export.
pub fn export(notes: &[PathBuf], target: &Path, replace: bool) -> io::Result<()> {
    write_target(target, replace, |tmp| match notes {
        [] => Err(io::Error::other(crate::tr!("files-nothing-to-export"))),
        [note] => {
            let bytes = fs::read(note).map_err(|e| context(e, note))?;
            let mut file = private_file(tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()
        }
        _ => {
            let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            write_zip(tmp, &notes.iter().map(|p| (name(p), p.clone())).collect::<Vec<_>>())
        }
    })
}

/// Writes one note as a self-contained HTML page. Its images, found in `notes_dir`, go inside the page.
/// `linked_from` names the notes that link to it.
pub fn export_html(note: &Path, notes_dir: &Path, linked_from: &[String], target: &Path, replace: bool) -> io::Result<()> {
    let text = fs::read_to_string(note).map_err(|e| context(e, note))?;
    let title = crate::links::plain_title(&crate::store::title_in(&text)).to_string();
    let title = if title.is_empty() { note.file_name().unwrap_or_default().to_string_lossy().into_owned() } else { title };
    let page = crate::html::page(&text, notes_dir, &title, linked_from);
    write_target(target, replace, |tmp| {
        let mut file = private_file(tmp)?;
        file.write_all(page.as_bytes())?;
        file.sync_all()
    })
}

/// Writes all notes, templates, attachments and bookmarks to a zip file. Returns how many files it holds, bookmarks left out.
/// An existing file is replaced only if `replace` is set.
pub fn backup(notes_dir: &Path, target: &Path, replace: bool) -> io::Result<usize> {
    let files = files(notes_dir)?;
    let count = files.iter().filter(|(n, _)| n != bookmarks::FILE_NAME).count();
    if count == 0 {
        return Err(io::Error::other(crate::tr!("files-nothing-to-back-up")));
    }
    write_target(target, replace, |tmp| write_zip(tmp, &files))?;
    Ok(count)
}

fn write_zip(file: &Path, files: &[(String, PathBuf)]) -> io::Result<()> {
    let mut zip = ZipWriter::new(private_file(file)?);
    for (name, path) in files {
        let bytes = fs::read(path).map_err(|e| context(e, path))?;
        let time = fs::metadata(path).and_then(|m| m.modified()).ok().and_then(zip_time).unwrap_or_default();
        let large = bytes.len() as u64 >= u32::MAX as u64;
        zip.start_file(name, SimpleFileOptions::default().last_modified_time(time).large_file(large))?;
        zip.write_all(&bytes)?;
    }
    zip.finish()?.sync_all()
}

pub(crate) fn zip_time(t: SystemTime) -> Option<zip::DateTime> {
    let t: DateTime<Local> = t.into();
    let part = |n: u32| n as u8;
    let year = u16::try_from(t.year()).ok()?;
    zip::DateTime::from_date_and_time(year, part(t.month()), part(t.day()), part(t.hour()), part(t.minute()), part(t.second())).ok()
}

/// Reads everything first, so a damaged backup changes nothing.
fn read_source(source: &Path) -> io::Result<Vec<(String, Vec<u8>)>> {
    if source.is_dir() {
        let read = |(name, path): (String, PathBuf)| Ok((name, fs::read(&path).map_err(|e| context(e, &path))?));
        return files(source)?.into_iter().map(read).collect();
    }
    let file = File::open(source).map_err(|e| context(e, source))?;
    let mut zip = ZipArchive::new(file).map_err(|e| context(e, source))?;
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| context(e, source))?;
        let name = entry.name().map_err(|e| context(e, source))?.into_owned();
        if entry.is_file() && is_known(&name) {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(|e| context(e, source))?;
            out.push((name, bytes));
        }
    }
    Ok(out)
}

/// Adds the notes, templates, attachments and bookmarks of a backup. Never deletes or overwrites a file.
pub fn restore(notes_dir: &Path, source: &Path) -> io::Result<Restored> {
    let files = read_source(source)?;
    if files.iter().all(|(n, _)| n == bookmarks::FILE_NAME) {
        return Err(io::Error::other(crate::tr!("files-no-notes-in", path = source.display().to_string())));
    }
    let mut done = Restored::default();
    let mut marked = BTreeSet::new();
    for (name, bytes) in &files {
        if name == bookmarks::FILE_NAME {
            marked = bookmarks::parse(&String::from_utf8_lossy(bytes));
        }
    }
    let mut marks = Vec::new();
    for (name, bytes) in files.iter().filter(|(n, _)| n != bookmarks::FILE_NAME) {
        let (used, written) = place(notes_dir, &current_name(name), bytes)?;
        match (written, used == current_name(name)) {
            (false, _) => done.same += 1,
            (true, true) => done.added += 1,
            (true, false) => done.kept_both += 1,
        }
        if marked.contains(name) {
            marks.push(used);
        }
    }
    Bookmarks::load(notes_dir).add(marks)?;
    Ok(done)
}

/// Writes a file under its name, or the next one that is free or holds the same content.
/// Returns the name, and whether a file was written.
fn place(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<(String, bool)> {
    let mut n = 0;
    loop {
        let candidate = numbered(name, n);
        let path = dir.join(&candidate);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        match create_file(&path, bytes) {
            Ok(()) => return Ok((candidate, true)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                if fs::read(&path).is_ok_and(|b| b == bytes) {
                    return Ok((candidate, false));
                }
                n += 1;
            }
            Err(e) => return Err(context(e, &path)),
        }
    }
}

/// The name for the n-th try: notes move by a second, other files get ` (2)`, ` (3)` and so on before the extension.
fn numbered(name: &str, n: u32) -> String {
    match parse_filename(name) {
        _ if n == 0 => name.to_string(),
        Some((ts, sep, project)) => note_filename(ts + Duration::seconds(n.into()), sep, &project),
        None => attachments::numbered_name(name, n + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_follow_the_language() {
        crate::i18n::set_current(std::rc::Rc::new(crate::i18n::Texts::new(crate::i18n::Lang::Es).unwrap()));
        let tmp = tempfile::tempdir().unwrap();
        let (notes, empty) = (tmp.path().join("notes"), tmp.path().join("empty"));
        fs::create_dir_all(&notes).unwrap();
        fs::create_dir_all(&empty).unwrap();
        fs::write(notes.join("20261201_090000-infra.md"), "Disk full").unwrap();
        let err = |e: io::Error| e.to_string();
        assert_eq!(err(backup(&notes, Path::new("/"), false).unwrap_err()), "la ruta necesita un nombre de archivo");
        let taken = tmp.path().join("taken.zip");
        fs::write(&taken, "x").unwrap();
        assert_eq!(err(backup(&notes, &taken, false).unwrap_err()), format!("{} ya existe", taken.display()));
        assert_eq!(err(export(&[], &tmp.path().join("out.zip"), false).unwrap_err()), "no hay notas que exportar");
        assert_eq!(err(backup(&empty, &tmp.path().join("b.zip"), false).unwrap_err()), "no hay notas que copiar");
        assert_eq!(err(restore(&notes, &empty).unwrap_err()), format!("no se encontraron notas en {}", empty.display()));
    }

    const A: &str = "20261201_090000-infra.md";
    const B: &str = "20261201_191608_ops.md";

    fn put(dir: &Path, name: &str, text: &str) {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn get(dir: &Path, name: &str) -> String {
        fs::read_to_string(dir.join(name)).unwrap()
    }

    fn sample(dir: &Path) {
        put(dir, A, "infra");
        put(dir, B, "ops");
        put(dir, "readme.md", "other tool");
        put(dir, "resources/templates/change.md", "# Change");
        put(dir, ".bookmarks", &format!("{A}\n20200101_000000-gone.md\n"));
        put(dir, ".trash/20261201_080000-old.md", "old");
        put(dir, ".syspad.conf", "font_size = 20\n");
    }

    fn all(dir: &Path) -> Vec<String> {
        files(dir).unwrap().into_iter().map(|(n, _)| n).collect()
    }

    #[test]
    fn zip_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, dst, zip) = (tmp.path().join("a"), tmp.path().join("b"), tmp.path().join("x.zip"));
        sample(&src);
        assert_eq!(backup(&src, &zip, false).unwrap(), 4);
        assert_eq!(restore(&dst, &zip).unwrap(), Restored { added: 4, same: 0, kept_both: 0 });
        assert_eq!(all(&dst), [".bookmarks", A, B, "readme.md", "resources/templates/change.md"]);
        assert_eq!(get(&dst, "resources/templates/change.md"), "# Change");
        assert_eq!(get(&dst, ".bookmarks"), format!("{A}\n"));
        assert!(!dst.join(".trash").exists() && !dst.join(".syspad.conf").exists());
    }

    #[test]
    fn attachments_are_backed_up() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, zip) = (tmp.path().join("a"), tmp.path().join("x.zip"));
        put(&src, A, "infra");
        let png = [0x89, b'P', b'N', b'G', 0, 1, 2];
        fs::create_dir_all(src.join("resources/images/sub")).unwrap();
        fs::write(src.join("resources/images/a.png"), png).unwrap();
        fs::write(src.join("resources/images/.hidden"), "x").unwrap();
        put(&src, "resources/attachments/b.conf", "conf");
        assert_eq!(backup(&src, &zip, false).unwrap(), 3);
        let mut archive = ZipArchive::new(File::open(&zip).unwrap()).unwrap();
        let mut names: Vec<String> = archive.file_names().map(|n| n.unwrap().into_owned()).collect();
        names.sort();
        assert_eq!(names, [A, "resources/attachments/b.conf", "resources/images/a.png"]);
        let mut bytes = Vec::new();
        archive.by_name("resources/images/a.png").unwrap().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, png);
    }

    #[test]
    fn attachments_are_restored_without_overwrite() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, dst) = (tmp.path().join("a"), tmp.path().join("b"));
        put(&src, A, "infra");
        put(&src, "resources/images/a.png", "backup");
        put(&src, "resources/attachments/same.txt", "same");
        put(&dst, "resources/images/a.png", "local");
        put(&dst, "resources/attachments/same.txt", "same");
        let done = restore(&dst, &src).unwrap();
        assert_eq!(done, Restored { added: 1, same: 1, kept_both: 1 });
        assert_eq!(get(&dst, "resources/images/a.png"), "local");
        assert_eq!(get(&dst, "resources/images/a (2).png"), "backup");
        assert!(!dst.join("resources/attachments/same (2).txt").exists());
    }

    #[test]
    fn only_plain_attachment_names_are_known() {
        for dir in ["resources/attachments", "resources/images", ".attachments"] {
            assert!(is_known(&format!("{dir}/a.png")));
            for file in [".hidden", "sub/a.png", "../a.png", "", "a\\b"] {
                assert!(!is_known(&format!("{dir}/{file}")), "{dir}/{file}");
            }
        }
        assert!(is_known(".template/change.md") && is_known("resources/templates/change.md"));
        assert!(!is_known("resources/change.md") && !is_known("resources/templates/run.sh"));
    }

    #[test]
    fn old_backups_restore_into_resources() {
        let tmp = tempfile::tempdir().unwrap();
        let (dst, zip) = (tmp.path().join("b"), tmp.path().join("x.zip"));
        let mut w = ZipWriter::new(File::create(&zip).unwrap());
        for (name, text) in [(A, "infra"), (".template/change.md", "# Change"), (".attachments/a.png", "png"), (".attachments/b.pdf", "pdf")] {
            w.start_file(name, SimpleFileOptions::default()).unwrap();
            w.write_all(text.as_bytes()).unwrap();
        }
        w.finish().unwrap();
        assert_eq!(restore(&dst, &zip).unwrap(), Restored { added: 4, same: 0, kept_both: 0 });
        assert_eq!(get(&dst, "resources/templates/change.md"), "# Change");
        assert_eq!(get(&dst, "resources/images/a.png"), "png");
        assert_eq!(get(&dst, "resources/attachments/b.pdf"), "pdf");
        assert!(!dst.join(".template").exists() && !dst.join(".attachments").exists());
        assert_eq!(restore(&dst, &zip).unwrap(), Restored { added: 0, same: 4, kept_both: 0 });
    }

    #[test]
    fn restores_from_a_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, dst) = (tmp.path().join("a"), tmp.path().join("b"));
        sample(&src);
        assert_eq!(restore(&dst, &src).unwrap().added, 4);
        assert_eq!(get(&dst, B), "ops");
    }

    #[test]
    fn restore_keeps_both_versions_and_repeats_safely() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, dst) = (tmp.path().join("a"), tmp.path().join("b"));
        sample(&src);
        put(&dst, A, "newer");
        put(&dst, B, "ops");
        put(&dst, "resources/templates/change.md", "newer");
        assert_eq!(restore(&dst, &src).unwrap(), Restored { added: 1, same: 1, kept_both: 2 });
        assert_eq!(get(&dst, A), "newer");
        assert_eq!(get(&dst, "20261201_090001-infra.md"), "infra");
        assert_eq!(get(&dst, "resources/templates/change (2).md"), "# Change");
        // The bookmark follows the restored note.
        assert_eq!(get(&dst, ".bookmarks"), "20261201_090001-infra.md\n");
        assert_eq!(restore(&dst, &src).unwrap(), Restored { added: 0, same: 4, kept_both: 0 });
    }

    #[test]
    fn zip_names_can_not_leave_the_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let (dst, zip) = (tmp.path().join("b/notes"), tmp.path().join("x.zip"));
        let mut w = ZipWriter::new(File::create(&zip).unwrap());
        for name in ["../evil.md", "/evil.md", "sub/evil.md", "..\\evil.md", ".template/../evil.md", "run.sh", A] {
            w.start_file(name, SimpleFileOptions::default()).unwrap();
            w.write_all(b"x").unwrap();
        }
        w.finish().unwrap();
        assert_eq!(restore(&dst, &zip).unwrap().added, 1);
        assert_eq!(all(&dst), [A]);
        assert_eq!(fs::read_dir(tmp.path().join("b")).unwrap().count(), 1);
    }

    #[test]
    fn damaged_or_foreign_sources_change_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, dst, zip) = (tmp.path().join("a"), tmp.path().join("b"), tmp.path().join("x.zip"));
        sample(&src);
        backup(&src, &zip, false).unwrap();
        let mut bytes = fs::read(&zip).unwrap();
        // Inside the data of the last file.
        let at = bytes.windows(9).rposition(|w| w == b"readme.md").unwrap();
        let data = bytes[..at].windows(9).position(|w| w == b"readme.md").unwrap() + 11;
        bytes[data] ^= 0xff;
        fs::write(&zip, bytes).unwrap();
        assert!(restore(&dst, &zip).is_err());
        fs::write(&zip, "not a zip").unwrap();
        assert!(restore(&dst, &zip).is_err());
        assert!(restore(&dst, &tmp.path().join("missing")).is_err());
        fs::create_dir(tmp.path().join("empty")).unwrap();
        assert!(restore(&dst, &tmp.path().join("empty")).unwrap_err().to_string().contains("no notes"));
        assert!(!dst.exists());
    }

    #[test]
    fn backup_replaces_a_file_only_when_told() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, zip) = (tmp.path().join("a"), tmp.path().join("x.zip"));
        fs::write(&zip, "keep me").unwrap();
        sample(&src);
        assert!(backup(&src, &zip, false).unwrap_err().to_string().contains("already exists"));
        assert_eq!(get(tmp.path(), "x.zip"), "keep me");
        backup(&src, &zip, true).unwrap();
        assert_eq!(restore(&tmp.path().join("b"), &zip).unwrap().added, 4);
        // No temp file stays behind.
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 3);
    }

    #[test]
    fn export_of_a_missing_note_writes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let (note, out) = (tmp.path().join("a.md"), tmp.path().join("out"));
        fs::write(&note, "a").unwrap();
        fs::create_dir(&out).unwrap();
        let gone = tmp.path().join("gone.md");
        assert!(export(&[note, gone.clone()], &out.join("x.zip"), false).unwrap_err().to_string().contains("gone.md"));
        assert!(export(&[gone], &out.join("x.md"), false).is_err());
        assert!(export(&[], &out.join("x.zip"), false).is_err());
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);
    }

    #[test]
    fn empty_folder_gives_no_backup() {
        let tmp = tempfile::tempdir().unwrap();
        let zip = tmp.path().join("x.zip");
        assert!(backup(tmp.path(), &zip, false).is_err());
        assert!(!zip.exists());
    }

    #[cfg(unix)]
    #[test]
    fn backup_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let (src, zip) = (tmp.path().join("a"), tmp.path().join("x.zip"));
        sample(&src);
        backup(&src, &zip, false).unwrap();
        assert_eq!(fs::metadata(&zip).unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn summary_reads_well() {
        assert_eq!(Restored { added: 1, same: 0, kept_both: 0 }.to_string(), "Restored 1 file");
        assert_eq!(
            Restored { added: 2, same: 3, kept_both: 1 }.to_string(),
            "Restored 3 files, 1 of them next to a different version. 3 already here"
        );
    }
}

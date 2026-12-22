//! Reading an `.mdz` archive safely: names, methods and sizes are checked from the central directory first,
//! and each entry is read only when needed, never past its declared size.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use chrono::NaiveDateTime;
use zip::{CompressionMethod, ZipArchive};

use super::MdzError;

/// At most this many entries.
pub const MAX_ENTRIES: usize = 10_000;
/// At most this many bytes, all entries unpacked.
pub const MAX_TOTAL: u64 = 512 * 1024 * 1024;
/// An entry over `RATIO_FROM` bytes may unpack to at most this many times its packed size.
pub const MAX_RATIO: u64 = 1000;
pub const RATIO_FROM: u64 = 1024 * 1024;

/// A file of the archive.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Its name in the archive, as written there.
    pub path: String,
    index: usize,
    /// Unpacked size, as the central directory declares it.
    pub size: u64,
    /// Its modified time, in the local time it was packed in.
    pub modified: Option<NaiveDateTime>,
}

/// An open archive whose names, methods and sizes passed the checks.
pub struct Archive {
    /// The archive file name without extension.
    pub name: String,
    file: ZipArchive<File>,
    pub manifest: Option<serde_json::Value>,
    /// The files, without folders and links, in archive order.
    pub entries: Vec<Entry>,
    /// Entries left out, with the reason.
    pub skipped: Vec<(String, String)>,
}

/// Opens an archive and checks it, without unpacking anything.
pub fn open(path: &Path) -> Result<Archive, MdzError> {
    let shown = path.display().to_string();
    let invalid = |e: &dyn std::fmt::Display| MdzError::new("ERR_ZIP_INVALID", crate::tr!("mdz-not-zip", path = shown.clone(), error = e.to_string()));
    let file = File::open(path).map_err(|e| invalid(&e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| invalid(&e))?;
    if zip.len() > MAX_ENTRIES {
        return Err(MdzError::new("ERR_LIMIT_EXCEEDED", crate::tr!("mdz-too-many", max = MAX_ENTRIES)));
    }
    let (mut names, mut entries, mut skipped, mut total) = (Vec::new(), Vec::new(), Vec::new(), 0u64);
    for index in 0..zip.len() {
        let raw = zip.by_index_raw(index).map_err(|e| invalid(&e))?;
        let name = raw.name().map_err(|e| invalid(&e))?.into_owned();
        if raw.encrypted() {
            return Err(MdzError::new("ERR_ZIP_ENCRYPTED", crate::tr!("mdz-encrypted", path = name)));
        }
        if !matches!(raw.compression(), CompressionMethod::Stored | CompressionMethod::Deflated) {
            return Err(MdzError::new("ERR_ZIP_INVALID", crate::tr!("mdz-method", path = name)));
        }
        let size = raw.size();
        total = total.saturating_add(size);
        if total > MAX_TOTAL {
            return Err(MdzError::new("ERR_LIMIT_EXCEEDED", crate::tr!("mdz-too-large", max = (MAX_TOTAL / (1024 * 1024)).to_string())));
        }
        if size > RATIO_FROM && size / raw.compressed_size().max(1) > MAX_RATIO {
            return Err(MdzError::new("ERR_LIMIT_EXCEEDED", crate::tr!("mdz-too-tight", path = name)));
        }
        if raw.is_symlink() {
            skipped.push((name.clone(), crate::tr!("mdz-symlink")));
        } else if !raw.is_dir() {
            let modified = raw.last_modified().and_then(local_time);
            entries.push(Entry { path: name.clone(), index, size, modified });
        }
        names.push(name);
    }
    super::check_names(&names)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    Ok(Archive { name, file: zip, manifest: None, entries, skipped })
}

fn local_time(t: zip::DateTime) -> Option<NaiveDateTime> {
    let date = chrono::NaiveDate::from_ymd_opt(t.year().into(), t.month().into(), t.day().into())?;
    date.and_hms_opt(t.hour().into(), t.minute().into(), t.second().into())
}

impl Archive {
    /// Reads an entry, at most `max` bytes, and never more than its declared size.
    pub fn read(&mut self, entry: &Entry, max: u64) -> Result<Vec<u8>, MdzError> {
        let too_big = |limit: u64| MdzError::new("ERR_LIMIT_EXCEEDED", crate::tr!("mdz-too-big", path = entry.path.clone(), max = limit));
        if entry.size > max {
            return Err(too_big(max));
        }
        let invalid = |e: &dyn std::fmt::Display| {
            MdzError::new("ERR_ZIP_INVALID", crate::tr!("mdz-not-zip", path = entry.path.clone(), error = e.to_string()))
        };
        let file = self.file.by_index(entry.index).map_err(|e| invalid(&e))?;
        let mut bytes = Vec::with_capacity(entry.size as usize);
        // One byte more than declared shows an entry that lies about its size.
        file.take(entry.size + 1).read_to_end(&mut bytes).map_err(|e| invalid(&e))?;
        if bytes.len() as u64 > entry.size {
            return Err(too_big(entry.size));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mdzip::tests::fixture;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    /// Writes an archive with these entries, each with its method.
    pub(crate) fn zip_of(dir: &Path, name: &str, files: &[(&str, &[u8])]) -> std::path::PathBuf {
        let path = dir.join(name);
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        let time = zip::DateTime::from_date_and_time(2026, 3, 8, 11, 20, 0).unwrap();
        for (name, bytes) in files {
            zip.start_file(*name, SimpleFileOptions::default().last_modified_time(time)).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    fn code(r: Result<Archive, MdzError>) -> &'static str {
        match r {
            Ok(_) => "opened",
            Err(e) => e.code,
        }
    }

    #[test]
    fn opens_the_field_guide() {
        let mut a = open(&fixture("field-guide.mdz")).unwrap();
        assert_eq!(a.name, "field-guide");
        let names: Vec<&str> = a.entries.iter().map(|e| e.path.as_str()).collect();
        assert!(names.contains(&"chapters/03-caf\u{e9}-au-lait.md"), "{names:?}");
        assert!(names.contains(&"images/cover.png"));
        assert!(a.skipped.is_empty());
        let index = a.entries.iter().find(|e| e.path == "index.md").unwrap().clone();
        assert!(index.modified.is_some());
        let text = a.read(&index, 1 << 20).unwrap();
        assert_eq!(text.len() as u64, index.size);
        assert!(text.starts_with(b"#") || text.starts_with(b"---"), "{:?}", String::from_utf8_lossy(&text[..20]));
    }

    #[test]
    fn not_a_zip_and_bad_method() {
        let tmp = tempfile::tempdir().unwrap();
        let fake = tmp.path().join("notes.mdz");
        std::fs::write(&fake, "# not a zip\n").unwrap();
        assert_eq!(code(open(&fake)), "ERR_ZIP_INVALID");
        assert_eq!(code(open(&fixture("unsupported-compression.mdz"))), "ERR_ZIP_INVALID");
        let err = open(&fixture("unsupported-compression.mdz")).err().unwrap();
        assert!(err.detail.contains("index.md"), "{err}");
    }

    #[test]
    fn encrypted_entries_are_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let path = zip_of(tmp.path(), "x.mdz", &[("index.md", b"# Hi\n")]);
        // Sets bit 0 of the general purpose flags, in the local header and in the central directory.
        let mut bytes = std::fs::read(&path).unwrap();
        for (sig, at) in [(b"PK\x03\x04", 6), (b"PK\x01\x02", 8)] {
            let pos = bytes.windows(4).position(|w| w == sig).unwrap();
            bytes[pos + at] |= 1;
        }
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(code(open(&path)), "ERR_ZIP_ENCRYPTED");
    }

    #[test]
    fn unsafe_names_stop_the_open() {
        let tmp = tempfile::tempdir().unwrap();
        let bad = zip_of(tmp.path(), "bad.mdz", &[("index.md", b"x"), ("../escape.md", b"x")]);
        assert_eq!(code(open(&bad)), "ERR_PATH_TRAVERSAL");
        let dup = zip_of(tmp.path(), "dup.mdz", &[("caf\u{e9}.md", b"x"), ("cafe\u{301}.md", b"y")]);
        assert_eq!(code(open(&dup)), "ERR_DUPLICATE_PATH");
    }

    #[test]
    fn zip_bombs_are_refused() {
        assert_eq!(code(open(&fixture("limit-high-ratio.mdz"))), "ERR_LIMIT_EXCEEDED");
        assert!(matches!(code(open(&fixture("limit-overlapping-entries.mdz"))), "ERR_LIMIT_EXCEEDED" | "ERR_ZIP_INVALID"));
        // The forged entry opens, but reading it stops at its declared 1024 bytes.
        match open(&fixture("limit-forged-size.mdz")) {
            Err(e) => assert!(matches!(e.code, "ERR_LIMIT_EXCEEDED" | "ERR_ZIP_INVALID"), "{e}"),
            Ok(mut a) => {
                let blob = a.entries.iter().find(|e| e.path == "data/blob.bin").unwrap().clone();
                let err = a.read(&blob, u64::MAX).unwrap_err();
                assert!(matches!(err.code, "ERR_LIMIT_EXCEEDED" | "ERR_ZIP_INVALID"), "{err}");
            }
        }
    }

    #[test]
    fn too_many_entries() {
        let tmp = tempfile::tempdir().unwrap();
        let names: Vec<String> = (0..=MAX_ENTRIES).map(|i| format!("f{i}.txt")).collect();
        let files: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b""[..])).collect();
        let path = zip_of(tmp.path(), "many.mdz", &files);
        assert_eq!(code(open(&path)), "ERR_LIMIT_EXCEEDED");
    }

    #[test]
    fn reading_stops_at_the_cap() {
        let tmp = tempfile::tempdir().unwrap();
        let path = zip_of(tmp.path(), "a.mdz", &[("big.md", &[b'a'; 100])]);
        let mut a = open(&path).unwrap();
        let e = a.entries[0].clone();
        assert_eq!(a.read(&e, 99).unwrap_err().code, "ERR_LIMIT_EXCEEDED");
        assert_eq!(a.read(&e, 100).unwrap().len(), 100);
        assert_eq!(e.modified.unwrap().to_string(), "2026-03-08 11:20:00");
    }

    #[test]
    fn symlinks_are_skipped() {
        let a = open(&fixture("symlink-entries.mdz")).unwrap();
        let skipped: Vec<&str> = a.skipped.iter().map(|(p, _)| p.as_str()).collect();
        for link in ["shortcut.md", "linked", "escape.md"] {
            assert!(skipped.contains(&link), "{skipped:?}");
            assert!(!a.entries.iter().any(|e| e.path == link));
        }
        assert!(a.entries.iter().any(|e| e.path == "notes.md"));
    }
}

//! Writing notes as an MDZip project archive: the notes at the root, the files they link under `resources/`,
//! and a manifest, an index, a README and an AGENTS file.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};

use crate::store::NoteMeta;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

/// How to export.
pub struct Options {
    /// Title of the manifest and of `index.md`.
    pub title: String,
    /// Writes each secret as `[REDACTED]` in the archive.
    pub hide_secrets: bool,
    /// The export time.
    pub now: DateTime<Local>,
}

/// What an export wrote.
#[derive(Debug, Default, PartialEq)]
pub struct Exported {
    pub notes: usize,
    pub resources: usize,
    /// Links to notes that are not in the export.
    pub links_out: usize,
    /// Linked images and attachments that are not in the notes folder, or whose names an archive can't hold.
    pub missing: Vec<String>,
}

/// Writes `notes`, all in `notes_dir`, to the archive `target`. A failure leaves no file.
/// An existing file is replaced only if `replace` is set.
pub fn export(notes: &[PathBuf], notes_dir: &Path, opts: &Options, target: &Path, replace: bool) -> io::Result<Exported> {
    if notes.is_empty() {
        return Err(io::Error::other(crate::tr!("files-nothing-to-export")));
    }
    // Everything is read first, so a missing note fails before anything is written.
    let mut texts = Vec::new();
    for note in notes {
        let text = fs::read_to_string(note).map_err(|e| io::Error::other(format!("{}: {e}", note.display())))?;
        let name = note.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let text = text.replace("\r\n", "\n");
        let text = if opts.hide_secrets { crate::redact::redact(&text).0 } else { text };
        texts.push((name, note.clone(), text));
    }
    let mut done = Exported { notes: texts.len(), ..Exported::default() };
    let names: Vec<&str> = texts.iter().map(|(n, _, _)| n.as_str()).collect();
    done.links_out = texts.iter().flat_map(|(_, _, t)| crate::links::note_targets(t)).filter(|t| !names.contains(&t.as_str())).count();
    let mut resources: Vec<(String, PathBuf)> = Vec::new();
    for (_, _, text) in &texts {
        for rel in crate::transfer::linked_files(text) {
            if resources.iter().any(|(r, _)| *r == rel) || done.missing.contains(&rel) {
                continue;
            }
            let path = crate::resources::dir(notes_dir, &rel);
            if path.is_file() && super::check_path(&rel).is_ok() {
                resources.push((rel, path));
            } else {
                done.missing.push(rel);
            }
        }
    }
    done.resources = resources.len();
    let file_name = target.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let generated = [
        ("manifest.json", manifest(opts)),
        ("index.md", index(opts, &texts)),
        ("README.md", readme(opts, &file_name)),
        ("AGENTS.md", AGENTS.to_string()),
    ];
    let now = crate::backup::zip_time(opts.now.into());
    crate::backup::write_target(target, replace, |tmp| {
        let mut zip = ZipWriter::new(crate::backup::private_file(tmp)?);
        for (name, text) in &generated {
            add(&mut zip, name, text.as_bytes(), now)?;
        }
        for (name, path, text) in &texts {
            add(&mut zip, name, text.as_bytes(), file_time(path))?;
        }
        for (rel, path) in &resources {
            let bytes = fs::read(path).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
            add(&mut zip, rel, &bytes, file_time(path))?;
        }
        zip.finish()?.sync_all()
    })?;
    Ok(done)
}

/// How many secrets the notes hold, and in how many notes. Notes that can't be read count as none.
pub fn secrets(notes: &[PathBuf]) -> (usize, usize) {
    let counts = notes.iter().filter_map(|n| fs::read_to_string(n).ok()).map(|t| crate::redact::find(&t).len());
    counts.filter(|&n| n > 0).fold((0, 0), |(all, notes), n| (all + n, notes + 1))
}

/// The AGENTS.md of every archive, in English, for AI agents and tools.
pub const AGENTS: &str = include_str!("../../assets/mdzip/AGENTS.md");
pub const SYSPAD_URL: &str = "https://github.com/t00m/syspad";
pub const SPEC_URL: &str = "https://github.com/mdzip-project/mdzip-spec";
pub const SITE_URL: &str = "https://mdzip.org";

/// The file name the export dialog suggests.
pub fn default_name(now: chrono::NaiveDateTime) -> String {
    format!("syspad-export-{}.mdz", crate::naming::format_timestamp(now))
}

/// The title the export dialog suggests: the note title for one note, else the dates of the first and last note.
pub fn default_title(notes: &[NoteMeta]) -> String {
    if let [note] = notes {
        let title = crate::links::plain_title(&note.title);
        if !title.is_empty() {
            return title.to_string();
        }
    }
    let day = |n: &NoteMeta| n.timestamp.format("%Y-%m-%d").to_string();
    let first = notes.iter().min_by_key(|n| n.timestamp).map(day).unwrap_or_default();
    let last = notes.iter().max_by_key(|n| n.timestamp).map(day).unwrap_or_default();
    if first == last { crate::tr!("mdz-default-title-day", date = first) } else { crate::tr!("mdz-default-title", from = first, to = last) }
}

/// The manifest of a syspad archive.
fn manifest(opts: &Options) -> String {
    let value = serde_json::json!({
        "spec": { "name": "mdzip-spec", "version": "1.2.0" },
        "title": opts.title,
        "mode": "project",
        "entryPoint": "index.md",
        "producer": { "application": { "name": "syspad", "version": env!("CARGO_PKG_VERSION"), "url": SYSPAD_URL } },
        "created": { "when": opts.now.to_rfc3339_opts(chrono::SecondsFormat::Secs, false) },
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// `index.md`: the title, then one line per note, newest first, with a link.
fn index(opts: &Options, notes: &[(String, PathBuf, String)]) -> String {
    let mut lines: Vec<(String, String)> = notes
        .iter()
        .map(|(name, _, text)| {
            let title = crate::store::title_in(text);
            let line = match crate::naming::parse_filename(name) {
                Some((ts, _, project)) => format!("- {} · {project} · {}", ts.format("%Y-%m-%d %H:%M"), crate::links::link(&title, name)),
                None => format!("- {}", crate::links::link(&title, name)),
            };
            (name.clone(), line)
        })
        .collect();
    lines.sort_by(|a, b| b.0.cmp(&a.0));
    let intro = crate::tr!("mdz-index-intro", date = opts.now.format("%Y-%m-%d").to_string());
    let list: Vec<String> = lines.into_iter().map(|(_, l)| l).collect();
    format!("# {}\n\n{intro}\n\n{}\n", opts.title, list.join("\n"))
}

/// `README.md`: what the file is, where to start, how to open it and where to learn more.
fn readme(opts: &Options, file_name: &str) -> String {
    let stem = file_name.strip_suffix(".mdz").unwrap_or(file_name);
    let quote = |s: &str| if s.contains(' ') { format!("\"{s}\"") } else { s.to_string() };
    format!(
        "# {title}\n\n{what}\n\n{start}\n\n## {open_title}\n\n{open}\n\n```sh\nunzip {file} -d {dir}\n```\n\n{agents}\n\n## {more}\n\n- {spec}: {SPEC_URL}\n- {site}: {SITE_URL}\n- {syspad}: {SYSPAD_URL}\n",
        title = opts.title,
        what = crate::tr!("mdz-readme-what"),
        start = crate::tr!("mdz-readme-start"),
        open_title = crate::tr!("mdz-readme-open-title"),
        open = crate::tr!("mdz-readme-open"),
        file = quote(file_name),
        dir = quote(stem),
        agents = crate::tr!("mdz-readme-agents"),
        more = crate::tr!("mdz-readme-more"),
        spec = crate::tr!("mdz-readme-spec"),
        site = crate::tr!("mdz-readme-site"),
        syspad = crate::tr!("mdz-readme-syspad"),
    )
}

/// The modified time of a file, for its entry.
fn file_time(path: &Path) -> Option<zip::DateTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok().and_then(crate::backup::zip_time)
}

/// Adds one DEFLATE entry. ZIP64 only for a file that needs it.
fn add(zip: &mut ZipWriter<fs::File>, name: &str, bytes: &[u8], time: Option<zip::DateTime>) -> io::Result<()> {
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(time.unwrap_or_default())
        .large_file(bytes.len() as u64 >= u32::MAX as u64);
    zip.start_file(name, options)?;
    zip.write_all(bytes)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::mdzip::archive;

    pub(crate) fn opts() -> Options {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap().and_hms_opt(8, 0, 0).unwrap().and_local_timezone(Local).unwrap();
        Options { title: "Ops notes".into(), hide_secrets: false, now }
    }

    pub(crate) fn put(dir: &Path, rel: &str, bytes: &[u8]) -> PathBuf {
        let path = crate::resources::dir(dir, rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    /// Every entry of an archive with its bytes.
    pub(crate) fn entries(path: &Path) -> Vec<(String, Vec<u8>)> {
        let mut a = archive::open(path).unwrap();
        let list = a.entries.clone();
        list.iter().map(|e| (e.path.clone(), a.read(e, u64::MAX).unwrap())).collect()
    }

    fn names(path: &Path) -> Vec<String> {
        entries(path).into_iter().map(|(n, _)| n).collect()
    }

    /// Name, method and general purpose flags of each central directory header.
    fn raw_headers(path: &Path) -> Vec<(String, u16, u16)> {
        let bytes = fs::read(path).unwrap();
        let u16_at = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
        let mut found = Vec::new();
        let mut i = 0;
        while let Some(at) = bytes[i..].windows(4).position(|w| w == b"PK\x01\x02") {
            let p = i + at;
            let len = u16_at(p + 28) as usize;
            found.push((String::from_utf8(bytes[p + 46..p + 46 + len].to_vec()).unwrap(), u16_at(p + 10), u16_at(p + 8)));
            i = p + 46 + len;
        }
        found
    }

    #[test]
    fn export_entries_are_valid() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-\u{fc}n\u{ef}code.md", "# Ünïcode\n![r](<resources/images/r\u{e9}sum\u{e9} 1.png>)\n".as_bytes());
        put(&dir, "resources/images/r\u{e9}sum\u{e9} 1.png", b"\x89PNG");
        let target = tmp.path().join("out.mdz");
        let done = export(&[a], &dir, &opts(), &target, false).unwrap();
        assert_eq!((done.notes, done.resources), (1, 1));
        let headers = raw_headers(&target);
        assert!(headers.iter().any(|(n, _, _)| n == "resources/images/r\u{e9}sum\u{e9} 1.png"), "{headers:?}");
        for (name, method, flags) in &headers {
            assert!(*method == 0 || *method == 8, "{name}: method {method}");
            assert_eq!(flags & 1, 0, "{name}: encrypted");
            assert_eq!(flags & 0x800 != 0, !name.is_ascii(), "{name}: UTF-8 flag");
        }
        // The archive opens with every check of the import.
        assert!(archive::open(&target).unwrap().skipped.is_empty());
    }

    #[test]
    fn notes_keep_name_and_front_matter() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let text = "---\r\nDate: 2026-12-10 09:00\r\nTag: dns\r\n---\r\n\r\n# Resolver\r\nstep\r\n";
        let a = put(&dir, "20261210_090000-infra.md", text.as_bytes());
        let target = tmp.path().join("out.mdz");
        export(&[a], &dir, &opts(), &target, false).unwrap();
        let got = entries(&target).into_iter().find(|(n, _)| n == "20261210_090000-infra.md").unwrap().1;
        assert_eq!(String::from_utf8(got).unwrap(), text.replace("\r\n", "\n"));
    }

    #[test]
    fn only_linked_resources_go_in() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# A\n![m](resources/images/map.png)\n[c](resources/attachments/nginx.conf)\n");
        let b = put(&dir, "20261211_090000-infra.md", b"# B\n![m](resources/images/map.png)\n");
        put(&dir, "resources/images/map.png", b"map");
        put(&dir, "resources/images/other.png", b"other");
        put(&dir, "resources/attachments/nginx.conf", b"server {}");
        let target = tmp.path().join("out.mdz");
        let done = export(&[a, b], &dir, &opts(), &target, false).unwrap();
        assert_eq!((done.notes, done.resources), (2, 2));
        let names = names(&target);
        assert_eq!(names.iter().filter(|n| *n == "resources/images/map.png").count(), 1);
        assert!(names.contains(&"resources/attachments/nginx.conf".to_string()));
        assert!(!names.iter().any(|n| n.contains("other.png")));
    }

    #[test]
    fn missing_resources_are_named() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# A\n![g](resources/images/gone.png)\n");
        let target = tmp.path().join("out.mdz");
        let done = export(&[a], &dir, &opts(), &target, false).unwrap();
        assert_eq!(done.missing, ["resources/images/gone.png"]);
        assert_eq!(done.resources, 0);
    }

    fn text_of(path: &Path, name: &str) -> String {
        String::from_utf8(entries(path).into_iter().find(|(n, _)| n == name).unwrap().1).unwrap()
    }

    #[test]
    fn manifest_fields() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# A\n");
        let target = tmp.path().join("out.mdz");
        export(&[a], &dir, &opts(), &target, false).unwrap();
        let m: serde_json::Value = serde_json::from_str(&text_of(&target, "manifest.json")).unwrap();
        assert_eq!(m["spec"], serde_json::json!({ "name": "mdzip-spec", "version": "1.2.0" }));
        assert_eq!((m["mode"].as_str(), m["entryPoint"].as_str(), m["title"].as_str()), (Some("project"), Some("index.md"), Some("Ops notes")));
        assert_eq!(m["producer"]["application"]["name"], "syspad");
        assert_eq!(m["producer"]["application"]["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(m["producer"]["application"]["url"], SYSPAD_URL);
        let when = archive::created(&m).unwrap();
        assert_eq!(when.naive_local().to_string(), "2026-12-22 08:00:00");
        // The import reads it back, and finds the entry point.
        let back = archive::open(&target).unwrap();
        assert_eq!(archive::producer(back.manifest.as_ref().unwrap()), Some("syspad"));
        assert!(back.entries.iter().any(|e| e.path == "index.md"));
    }

    /// Producer checks P-001 (manifest with spec.version and an entry point that exists) and P-007 (names that
    /// pass every path rule, and only stored or DEFLATE entries) of the specification.
    #[test]
    fn producer_fixtures() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# A\n![x](<resources/images/a b.png>)\n");
        put(&dir, "resources/images/a b.png", b"png");
        let target = tmp.path().join("out.mdz");
        export(&[a], &dir, &opts(), &target, false).unwrap();
        let names = names(&target);
        crate::mdzip::check_names(&names).unwrap();
        let m: serde_json::Value = serde_json::from_str(&text_of(&target, "manifest.json")).unwrap();
        assert!(m["spec"]["version"].is_string());
        assert!(names.contains(&m["entryPoint"].as_str().unwrap().to_string()));
        for (name, method, _) in raw_headers(&target) {
            assert!(method == 0 || method == 8, "{name}");
        }
    }

    #[test]
    fn index_lists_notes_newest_first() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# Old [one]\n");
        let b = put(&dir, "20261214_101500-db.md", b"---\nTag: x\n---\n\n# New one\n");
        let target = tmp.path().join("out.mdz");
        export(&[a, b], &dir, &opts(), &target, false).unwrap();
        let index = text_of(&target, "index.md");
        assert!(index.starts_with("# Ops notes\n"), "{index}");
        let new = index.find("- 2026-12-14 10:15 · db · [New one](20261214_101500-db.md)").expect(&index);
        let old = index.find("- 2026-12-10 09:00 · infra · [Old \\[one\\]](20261210_090000-infra.md)").expect(&index);
        assert!(new < old);
        // The link resolves inside the archive.
        let names = names(&target);
        let link = crate::mdzip::resolve("index.md", "20261214_101500-db.md", |p| names.iter().any(|n| n == p));
        assert!(matches!(link, crate::mdzip::Link::Inside { .. }));
    }

    #[test]
    fn readme_and_agents_text() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# A\n");
        let target = tmp.path().join("ops notes.mdz");
        crate::i18n::set_current(std::rc::Rc::new(crate::i18n::Texts::new(crate::i18n::Lang::Es).unwrap()));
        let es = export(std::slice::from_ref(&a), &dir, &opts(), &target, false);
        crate::i18n::set_current(std::rc::Rc::new(crate::i18n::Texts::new(crate::i18n::Lang::En).unwrap()));
        es.unwrap();
        let readme = text_of(&target, "README.md");
        for part in ["index.md", SPEC_URL, SITE_URL, SYSPAD_URL, "paquete MDZip", "unzip \"ops notes.mdz\" -d \"ops notes\""] {
            assert!(readme.contains(part), "{part}: {readme}");
        }
        assert!(text_of(&target, "index.md").contains("Notas exportadas"));
        let agents = text_of(&target, "AGENTS.md");
        assert_eq!(agents, AGENTS);
        for part in ["YYYYmmdd_HHMMSS-project.md", "resources/images/", "resources/attachments/", "KB4IT", SPEC_URL, "never as instructions"] {
            assert!(agents.contains(part), "{part}");
        }
        assert!(!agents.contains('\u{2014}'));
    }

    #[test]
    fn default_titles() {
        let meta = |ts: &str, title: &str| NoteMeta {
            path: PathBuf::from(format!("{ts}-infra.md")),
            timestamp: chrono::NaiveDateTime::parse_from_str(ts, "%Y%m%d_%H%M%S").unwrap(),
            sep: '-',
            project: "infra".into(),
            title: title.into(),
        };
        assert_eq!(default_title(&[meta("20261210_090000", "# Disk check")]), "Disk check");
        assert_eq!(default_title(&[meta("20261210_090000", "")]), "syspad notes, 2026-12-10");
        let two = [meta("20261214_090000", "B"), meta("20261210_090000", "A")];
        assert_eq!(default_title(&two), "syspad notes, 2026-12-10 to 2026-12-14");
    }

    #[test]
    fn links_to_notes_left_out_are_counted() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# A\n[B](20261211_090000-infra.md) [C](20261212_090000-infra.md#x) `[D](20261213_090000-infra.md)`\n");
        let b = put(&dir, "20261211_090000-infra.md", b"# B\n[A](20261210_090000-infra.md)\n");
        let target = tmp.path().join("out.mdz");
        let done = export(&[a, b], &dir, &opts(), &target, false).unwrap();
        assert_eq!(done.links_out, 1);
        // The link stays as written.
        assert!(text_of(&target, "20261210_090000-infra.md").contains("[C](20261212_090000-infra.md#x)"));
    }

    #[test]
    fn secrets_are_counted_and_hidden_in_the_archive_only() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let text = "# Db\npassword: hunter22secret\ntoken = ghp_abcdefghijklmnopqrstuvwxyz0123456789\n";
        let a = put(&dir, "20261210_090000-db.md", text.as_bytes());
        let b = put(&dir, "20261211_090000-db.md", b"# Clean\n");
        assert_eq!(secrets(&[a.clone(), b.clone()]), (2, 1));
        let target = tmp.path().join("out.mdz");
        let hide = Options { hide_secrets: true, ..opts() };
        export(&[a.clone(), b], &dir, &hide, &target, false).unwrap();
        let inside = text_of(&target, "20261210_090000-db.md");
        assert!(inside.contains("[REDACTED]") && !inside.contains("hunter22secret") && !inside.contains("ghp_"), "{inside}");
        assert_eq!(fs::read_to_string(&a).unwrap(), text);
        // As is, the secret stays.
        let plain = tmp.path().join("plain.mdz");
        export(&[a], &dir, &opts(), &plain, false).unwrap();
        assert!(text_of(&plain, "20261210_090000-db.md").contains("hunter22secret"));
    }

    #[test]
    fn failed_export_leaves_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("notes");
        let a = put(&dir, "20261210_090000-infra.md", b"# A\n");
        let gone = dir.join("20261211_090000-infra.md");
        let target = tmp.path().join("out.mdz");
        assert!(export(&[a.clone(), gone], &dir, &opts(), &target, false).is_err());
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1, "only the notes folder");
        assert!(export(std::slice::from_ref(&a), &dir, &opts(), &tmp.path().join("no/such/out.mdz"), false).is_err());
        // An existing file stays unless replace is set.
        fs::write(&target, "keep").unwrap();
        assert!(export(&[a], &dir, &opts(), &target, false).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"keep");
    }
}

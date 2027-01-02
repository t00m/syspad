//! Files from outside the notes folder, saved as new notes.

use std::borrow::Cow;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;

use crate::naming::sanitize_project;
use crate::store::{NoteMeta, NoteStore};

/// Largest file imported, 5 MB.
pub const LIMIT: u64 = 5 * 1024 * 1024;

/// One line about one file: a problem, or a warning when `failed` is false.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub line: String,
    pub failed: bool,
}

/// What an import did: the notes saved, in order, and the reports.
#[derive(Debug, Default)]
pub struct Outcome {
    pub saved: Vec<NoteMeta>,
    pub reports: Vec<Report>,
}

impl Outcome {
    /// 1 if any file was not imported.
    pub fn exit_code(&self) -> u8 {
        u8::from(self.reports.iter().any(|r| r.failed))
    }

    /// The path of each new note, one per line.
    pub fn stdout(&self) -> String {
        self.saved.iter().map(|m| format!("{}\n", m.path.display())).collect()
    }

    /// Each report, one per line.
    pub fn stderr(&self) -> String {
        self.reports.iter().map(|r| format!("syspad: {}\n", r.line)).collect()
    }
}

/// How the window starts.
#[derive(Debug)]
pub enum Start {
    Plain,
    /// Files from the command line, already saved.
    Imported(Outcome),
    /// Open the file picker; the notes get this project.
    Pick(String),
    /// A new note with this project, from this template if there is one.
    New { project: String, template: Option<String> },
    /// The note with this file name.
    Note(String),
    /// Files to edit where they are.
    Edit(Vec<String>),
}

impl Start {
    /// Exit code when the window closes normally.
    pub fn exit_code(&self) -> u8 {
        match self {
            Start::Imported(out) => out.exit_code(),
            _ => 0,
        }
    }
}

/// The path, joined to `base` if it is relative.
pub fn absolute(base: &Path, path: &Path) -> PathBuf {
    base.join(path)
}

/// Saves each file as a new note, in order.
pub fn run(store: &NoteStore, now: NaiveDateTime, project: &str, files: &[PathBuf]) -> Outcome {
    run_with(store, now, project, files, false)
}

/// Like `run`; with `redact`, secrets are hidden in each note and a warning says how many.
pub fn run_with(store: &NoteStore, now: NaiveDateTime, project: &str, files: &[PathBuf], redact: bool) -> Outcome {
    let project = sanitize_project(project);
    let mut out = Outcome::default();
    for path in files {
        let report = |what: String, failed| Report { line: format!("{}: {what}", path.display()), failed };
        let (text, replaced) = match read(path) {
            Ok(read) => read,
            Err(what) => {
                out.reports.push(report(what, true));
                continue;
            }
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let (text, hidden) = if redact { crate::redact::redact(&text) } else { (text, 0) };
        match store.save_new(now, &project, &note_text(&name, path, &text)) {
            Ok(meta) => out.saved.push(meta),
            Err(e) => {
                out.reports.push(report(crate::tr!("import-cant-save", dir = store.dir().display().to_string(), error = e.to_string()), true));
                continue;
            }
        }
        if replaced {
            out.reports.push(report(crate::tr!("import-bad-utf8"), false));
        }
        if hidden > 0 {
            out.reports.push(report(crate::tr!("import-check-note", hidden = hidden_line(hidden)), false));
        }
    }
    out
}

/// "1 secret hidden" or "N secrets hidden", in the language of this thread: English on the command line.
pub fn hidden_line(count: usize) -> String {
    crate::tr!("import-secrets-hidden", n = count)
}

/// Reads a file for import. Err holds what went wrong, without the path.
pub fn read(path: &Path) -> Result<(String, bool), String> {
    let cant_read = |e: io::Error| crate::tr!("import-cant-read", error = e.to_string());
    let meta = match fs::metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(crate::tr!("import-not-found")),
        meta => meta.map_err(cant_read)?,
    };
    let too_big = || crate::tr!("import-too-big");
    if meta.is_dir() {
        return Err(crate::tr!("import-folder"));
    }
    if meta.len() > LIMIT {
        return Err(too_big());
    }
    // One byte past the limit is enough to see that a growing file is too big.
    let mut bytes = Vec::new();
    File::open(path).and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes)).map_err(cant_read)?;
    if bytes.len() as u64 > LIMIT {
        return Err(too_big());
    }
    if bytes.contains(&0) {
        return Err(crate::tr!("import-binary"));
    }
    Ok(clean(&bytes))
}

/// Builds the note: file name as heading, source path, empty line, then the text.
pub fn note_text(name: &str, source: &Path, text: &str) -> String {
    let mut out = format!("# {}\n{}\n\n", escape_heading(name), code_span(&source.display().to_string()));
    if is_markdown(name) {
        out.push_str(text);
        return out;
    }
    // Longer than any backtick run in the text, so the text can't close the block.
    let fence = "`".repeat(longest_run(text).max(2) + 1);
    out.push_str(&fence);
    out.push_str(language(name).unwrap_or_default());
    out.push('\n');
    out.push_str(text);
    if !text.is_empty() && !text.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&fence);
    out.push('\n');
    out
}

/// Drops a byte order mark, turns CRLF into LF and replaces bad UTF-8. True if bytes were replaced.
pub fn clean(bytes: &[u8]) -> (String, bool) {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = String::from_utf8_lossy(bytes);
    let replaced = matches!(text, Cow::Owned(_));
    (text.replace("\r\n", "\n"), replaced)
}

fn is_markdown(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
}

/// Language name for the code block, from the file name or its extension.
fn language(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    match lower.as_str() {
        "nginx.conf" => return Some("nginx"),
        "dockerfile" => return Some("dockerfile"),
        "makefile" => return Some("makefile"),
        _ => {}
    }
    Some(match Path::new(&lower).extension()?.to_str()? {
        "sh" | "bash" => "sh",
        "py" => "python",
        "yml" | "yaml" => "yaml",
        "json" => "json",
        "toml" => "toml",
        "ini" => "ini",
        "rs" => "rust",
        "ps1" => "powershell",
        _ => return None,
    })
}

pub(crate) fn longest_run(text: &str) -> usize {
    text.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

/// Inline code that shows the text exactly, backticks included.
pub(crate) fn code_span(text: &str) -> String {
    let ticks = "`".repeat(longest_run(text) + 1);
    // Markdown drops one space on each side, so a backtick at an end doesn't touch the delimiter.
    let pad = if text.starts_with('`') || text.ends_with('`') { " " } else { "" };
    format!("{ticks}{pad}{text}{pad}{ticks}")
}

/// Escapes only what Markdown would change, so most names stay readable in tab titles.
pub(crate) fn escape_heading(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let word = |i: Option<usize>| i.and_then(|i| chars.get(i)).is_some_and(|c| c.is_alphanumeric());
    // A trailing run of # would close the heading.
    let hashes = chars.len() - chars.iter().rev().take_while(|&&c| c == '#').count();
    let mut out = String::with_capacity(name.len());
    for (i, &c) in chars.iter().enumerate() {
        let special = matches!(c, '\\' | '`' | '*' | '[' | ']' | '<' | '>' | '&');
        let edge_underscore = c == '_' && !(word(i.checked_sub(1)) && word(Some(i + 1)));
        if special || edge_underscore || i >= hashes {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::{parse, Block, Span};
    use crate::store::NoteStore;

    fn joined(spans: &[Span]) -> String {
        spans.iter().map(|s| s.text.as_str()).collect()
    }

    fn blocks(note: &str) -> Vec<Block> {
        parse(note).into_iter().map(|(b, _)| b).collect()
    }

    fn body(note: &str) -> &str {
        note.splitn(4, '\n').nth(3).unwrap()
    }

    #[test]
    fn heading_shows_file_name_literally() {
        for name in ["my*draft_[1].txt", "nginx.conf", "my_script.sh", "_x_.txt", "a<b>&c.md", "back`tick\\.txt", "tag#"] {
            let note = note_text(name, Path::new("/tmp/x"), "");
            match &blocks(&note)[0] {
                Block::Heading(1, spans) => assert_eq!(joined(spans), name),
                other => panic!("{name}: {other:?}"),
            }
        }
    }

    #[test]
    fn bare_names_need_no_escape() {
        let note = note_text("my_script.sh", Path::new("/tmp/x"), "");
        assert!(note.starts_with("# my_script.sh\n"));
    }

    #[test]
    fn path_line_is_literal_code_span() {
        let path = "/tmp/a_b/*x*.txt";
        let note = note_text("x.txt", Path::new(path), "");
        assert_eq!(note.lines().nth(1).unwrap(), "`/tmp/a_b/*x*.txt`");
        match &blocks(&note)[1] {
            Block::Paragraph(spans) => {
                assert_eq!(spans.len(), 1);
                assert!(spans[0].code);
                assert_eq!(spans[0].text, path);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn path_with_backtick_stays_one_code_span() {
        for path in ["/tmp/a`b.txt", "/tmp/``x", "`/tmp/x`"] {
            let note = note_text("x.txt", Path::new(path), "");
            match &blocks(&note)[1] {
                Block::Paragraph(spans) => {
                    assert_eq!(spans.len(), 1, "{path}");
                    assert!(spans[0].code);
                    assert_eq!(spans[0].text, path);
                }
                other => panic!("{path}: {other:?}"),
            }
        }
    }

    #[test]
    fn third_line_is_empty() {
        let note = note_text("x.txt", Path::new("/tmp/x.txt"), "text\n");
        assert_eq!(note.lines().nth(2), Some(""));
    }

    #[test]
    fn markdown_body_is_copied_as_is() {
        let text = "# Title\n\ntext\n";
        assert_eq!(body(&note_text("README.MD", Path::new("/r/README.MD"), text)), text);
        assert_eq!(body(&note_text("a.markdown", Path::new("/r/a.markdown"), text)), text);
    }

    #[test]
    fn other_files_go_in_code_block() {
        let text = "# comment\necho hi\n";
        let note = note_text("run.sh", Path::new("/r/run.sh"), text);
        assert_eq!(body(&note), "```sh\n# comment\necho hi\n```\n");
        // The preview drops the last line break of a block.
        assert!(blocks(&note).contains(&Block::Code { lang: "sh".into(), text: text.trim_end().into() }));
    }

    #[test]
    fn fence_grows_past_backtick_runs() {
        let text = "before\n```\nafter\n";
        let note = note_text("notes.txt", Path::new("/r/notes.txt"), text);
        assert_eq!(body(&note), "````\nbefore\n```\nafter\n````\n");
        assert!(blocks(&note).contains(&Block::Code { lang: String::new(), text: text.trim_end().into() }));
    }

    #[test]
    fn fence_language_from_extension() {
        assert!(body(&note_text("deploy.yml", Path::new("/r/deploy.yml"), "a: 1\n")).starts_with("```yaml\n"));
        assert!(body(&note_text("X.PY", Path::new("/r/X.PY"), "")).starts_with("```python\n"));
    }

    #[test]
    fn fence_language_from_file_name() {
        assert!(body(&note_text("Dockerfile", Path::new("/r/Dockerfile"), "")).starts_with("```dockerfile\n"));
        assert!(body(&note_text("makefile", Path::new("/r/makefile"), "")).starts_with("```makefile\n"));
        assert!(body(&note_text("nginx.conf", Path::new("/r/nginx.conf"), "")).starts_with("```nginx\n"));
    }

    #[test]
    fn unknown_extension_has_no_language() {
        assert!(body(&note_text("data.xyz", Path::new("/r/data.xyz"), "x\n")).starts_with("```\n"));
        assert!(body(&note_text("site.conf", Path::new("/r/site.conf"), "x\n")).starts_with("```\n"));
    }

    #[test]
    fn closing_fence_on_own_line() {
        assert_eq!(body(&note_text("a.txt", Path::new("/r/a.txt"), "last")), "```\nlast\n```\n");
    }

    #[test]
    fn empty_file_is_imported() {
        assert_eq!(note_text("empty.txt", Path::new("/r/empty.txt"), ""), "# empty.txt\n`/r/empty.txt`\n\n```\n```\n");
        assert_eq!(note_text("empty.md", Path::new("/r/empty.md"), ""), "# empty.md\n`/r/empty.md`\n\n");
    }

    #[test]
    fn crlf_becomes_lf() {
        assert_eq!(clean(b"a\r\nb\r\n"), ("a\nb\n".to_string(), false));
    }

    #[test]
    fn bom_is_dropped() {
        assert_eq!(clean(b"\xEF\xBB\xBF# Title\n"), ("# Title\n".to_string(), false));
    }

    #[test]
    fn bad_utf8_is_replaced() {
        assert_eq!(clean(b"caf\xE9\n"), ("caf\u{fffd}\n".to_string(), true));
    }

    fn now() -> chrono::NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap().and_hms_opt(10, 0, 0).unwrap()
    }

    /// A notes folder and a folder for source files.
    fn setup() -> (tempfile::TempDir, NoteStore, std::path::PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let store = NoteStore::new(tmp.path().join("notes"));
        let src = tmp.path().join("src");
        std::fs::create_dir(&src).unwrap();
        (tmp, store, src)
    }

    fn file(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn notes(store: &NoteStore) -> Vec<std::path::PathBuf> {
        let Ok(dir) = std::fs::read_dir(store.dir()) else { return Vec::new() };
        let mut all: Vec<_> = dir.map(|e| e.unwrap().path()).collect();
        all.sort();
        all
    }

    fn lines(out: &Outcome) -> Vec<&str> {
        out.reports.iter().map(|r| r.line.as_str()).collect()
    }

    #[test]
    fn redact_hides_secrets_and_warns() {
        let (_tmp, store, src) = setup();
        let env = file(&src, "app.env", b"DB_PASSWORD=hunter2\nAPI_TOKEN=abc\nPORT=80\n");
        let out = run_with(&store, now(), "app", std::slice::from_ref(&env), true);
        assert_eq!(out.exit_code(), 0);
        let text = std::fs::read_to_string(&out.saved[0].path).unwrap();
        assert!(text.contains("DB_PASSWORD=[REDACTED]\nAPI_TOKEN=[REDACTED]\nPORT=80\n"), "{text}");
        assert_eq!(lines(&out), [format!("{}: 2 secrets hidden, check the note", env.display())]);
    }

    #[test]
    fn without_redact_text_is_kept_and_no_warning() {
        let (_tmp, store, src) = setup();
        let env = file(&src, "app.env", b"DB_PASSWORD=hunter2\n");
        let out = run(&store, now(), "app", &[env]);
        assert!(std::fs::read_to_string(&out.saved[0].path).unwrap().contains("hunter2"));
        assert!(out.reports.is_empty());
        assert_eq!(hidden_line(1), "1 secret hidden");
    }

    #[test]
    fn imports_one_file_as_new_note() {
        let (_tmp, store, src) = setup();
        let conf = file(&src, "nginx.conf", b"server {}\n");
        let out = run(&store, now(), "", std::slice::from_ref(&conf));
        assert_eq!(notes(&store), vec![store.dir().join("20261203_100000-unknown.md")]);
        assert_eq!(std::fs::read_to_string(&notes(&store)[0]).unwrap(), note_text("nginx.conf", &conf, "server {}\n"));
        assert_eq!(out.saved.len(), 1);
        assert!(out.reports.is_empty());
    }

    #[test]
    fn imports_each_file_as_its_own_note() {
        let (_tmp, store, src) = setup();
        let files = [file(&src, "a.txt", b"a"), file(&src, "b.txt", b"b")];
        let out = run(&store, now(), "My Infra", &files);
        let saved: Vec<_> = out.saved.iter().map(|m| m.path.clone()).collect();
        assert_eq!(saved, notes(&store));
        assert_eq!(saved.len(), 2);
        assert!(saved[0].ends_with("20261203_100000-my-infra.md"));
        assert!(std::fs::read_to_string(&saved[1]).unwrap().starts_with("# b.txt\n"));
    }

    #[test]
    fn relative_path_joins_base() {
        assert_eq!(absolute(Path::new("/tmp/a"), Path::new("x.txt")), Path::new("/tmp/a/x.txt"));
        assert_eq!(absolute(Path::new("/tmp/a"), Path::new("/etc/hosts")), Path::new("/etc/hosts"));
    }

    #[test]
    fn source_file_is_untouched() {
        let (_tmp, store, src) = setup();
        let path = file(&src, "x.txt", b"a\r\nb\xff");
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(old).unwrap();
        run(&store, now(), "", std::slice::from_ref(&path));
        assert_eq!(std::fs::read(&path).unwrap(), b"a\r\nb\xff");
        assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), old);
    }

    #[test]
    fn bad_utf8_is_replaced_and_reported() {
        let (_tmp, store, src) = setup();
        let path = file(&src, "latin1.txt", b"caf\xe9\n");
        let out = run(&store, now(), "", std::slice::from_ref(&path));
        assert!(std::fs::read_to_string(&out.saved[0].path).unwrap().contains("caf\u{fffd}\n"));
        assert_eq!(lines(&out), [format!("{}: not valid UTF-8, bad bytes replaced", path.display())]);
        assert!(!out.reports[0].failed);
    }

    #[test]
    fn binary_file_is_refused() {
        let (_tmp, store, src) = setup();
        let path = file(&src, "tool.bin", b"ELF\0\x01");
        let out = run(&store, now(), "", std::slice::from_ref(&path));
        assert!(notes(&store).is_empty());
        assert_eq!(lines(&out), [format!("{}: binary file, not imported", path.display())]);
        assert!(out.reports[0].failed);
    }

    #[test]
    fn large_file_is_refused() {
        let (_tmp, store, src) = setup();
        let path = file(&src, "big.log", &vec![b'a'; LIMIT as usize + 1]);
        let out = run(&store, now(), "", std::slice::from_ref(&path));
        assert!(notes(&store).is_empty());
        assert_eq!(lines(&out), [format!("{}: larger than 5 MB, not imported", path.display())]);
    }

    #[test]
    fn file_at_limit_is_imported() {
        let (_tmp, store, src) = setup();
        assert_eq!(LIMIT, 5_242_880);
        let path = file(&src, "big.log", &vec![b'a'; LIMIT as usize]);
        let out = run(&store, now(), "", &[path]);
        assert_eq!(out.saved.len(), 1);
        assert!(out.reports.is_empty());
    }

    #[test]
    fn missing_file_is_reported() {
        let (_tmp, store, src) = setup();
        let path = src.join("missing.txt");
        let out = run(&store, now(), "", std::slice::from_ref(&path));
        assert!(notes(&store).is_empty());
        assert_eq!(lines(&out), [format!("{}: file not found", path.display())]);
        assert!(out.reports[0].failed);
    }

    #[test]
    fn folder_is_refused() {
        let (_tmp, store, src) = setup();
        let out = run(&store, now(), "", std::slice::from_ref(&src));
        assert!(notes(&store).is_empty());
        assert_eq!(lines(&out), [format!("{}: is a folder, not imported", src.display())]);
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_file_is_reported() {
        use std::os::unix::fs::PermissionsExt;
        let (_tmp, store, src) = setup();
        let path = file(&src, "secret.txt", b"x");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads any file, so there is nothing to check.
        if std::fs::read(&path).is_ok() {
            return;
        }
        let out = run(&store, now(), "", std::slice::from_ref(&path));
        assert!(notes(&store).is_empty());
        assert!(lines(&out)[0].starts_with(&format!("{}: can't read: ", path.display())), "{:?}", lines(&out));
        assert!(out.reports[0].failed);
    }

    #[test]
    fn save_error_is_reported() {
        let (tmp, _, src) = setup();
        let blocked = file(tmp.path(), "notes-file", b"not a folder");
        let store = NoteStore::new(blocked.clone());
        let path = file(&src, "x.txt", b"x");
        let out = run(&store, now(), "", std::slice::from_ref(&path));
        let want = format!("{}: can't save to {}: ", path.display(), blocked.display());
        assert!(lines(&out)[0].starts_with(&want), "{:?}", lines(&out));
        assert!(out.reports[0].failed);
    }

    #[test]
    fn reports_new_note_path() {
        let (_tmp, store, src) = setup();
        let files = [file(&src, "a.txt", b"a"), file(&src, "b.txt", b"b")];
        let out = run(&store, now(), "", &files);
        let want: String = out.saved.iter().map(|m| format!("{}\n", m.path.display())).collect();
        assert_eq!(out.stdout(), want);
        assert_eq!(out.stdout().lines().count(), 2);
    }

    #[test]
    fn reports_go_to_stderr() {
        let (_tmp, store, src) = setup();
        let gone = src.join("gone.txt");
        let latin = file(&src, "latin1.txt", b"\xe9");
        let out = run(&store, now(), "", &[gone.clone(), latin.clone()]);
        assert_eq!(
            out.stderr(),
            format!(
                "syspad: {}: file not found\nsyspad: {}: not valid UTF-8, bad bytes replaced\n",
                gone.display(),
                latin.display()
            )
        );
        assert_eq!(out.stdout().lines().count(), 1);
    }

    #[test]
    fn failed_import_gives_exit_code_1() {
        let (_tmp, store, src) = setup();
        let out = run(&store, now(), "", &[src.join("gone.txt"), file(&src, "a.txt", b"a")]);
        assert_eq!(out.exit_code(), 1);
        assert_eq!(Start::Imported(out).exit_code(), 1);
    }

    #[test]
    fn replaced_bytes_still_exit_0() {
        let (_tmp, store, src) = setup();
        let out = run(&store, now(), "", &[file(&src, "latin1.txt", b"\xe9")]);
        assert_eq!(out.exit_code(), 0);
        assert_eq!(Start::Imported(out).exit_code(), 0);
    }

    #[test]
    fn pick_start_exits_0() {
        assert_eq!(Start::Pick("infra".into()).exit_code(), 0);
        assert_eq!(Start::Plain.exit_code(), 0);
    }
}

//! Files from outside the notes folder, saved as new notes.

use std::borrow::Cow;
use std::path::Path;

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

fn longest_run(text: &str) -> usize {
    text.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

/// Inline code that shows the text exactly, backticks included.
fn code_span(text: &str) -> String {
    let ticks = "`".repeat(longest_run(text) + 1);
    // Markdown drops one space on each side, so a backtick at an end doesn't touch the delimiter.
    let pad = if text.starts_with('`') || text.ends_with('`') { " " } else { "" };
    format!("{ticks}{pad}{text}{pad}{ticks}")
}

/// Escapes only what Markdown would change, so most names stay readable in tab titles.
fn escape_heading(name: &str) -> String {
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
}

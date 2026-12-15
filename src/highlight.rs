//! Markdown styles for the editor: which bytes of a note look how. The text itself never changes.

use std::ops::Range;

/// Notes with more chars than this are shown plain, to keep typing smooth.
pub const LIMIT: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Plain,
    Heading,
    Strong,
    Code,
    Link,
    Weak,
}

/// Byte ranges and their styles, in order, covering the whole text.
pub fn spans(text: &str) -> Vec<(Range<usize>, Style)> {
    let mut out = Out::default();
    if text.chars().nth(LIMIT).is_some() {
        out.push(0..text.len(), Style::Plain);
        return out.0;
    }
    let mut at = 0;
    if let Some(meta) = crate::metadata::find(text) {
        out.push(0..meta.range.end, Style::Weak);
        at = meta.range.end;
    }
    // The fence char and length of an open code block.
    let mut fence: Option<(char, usize)> = None;
    for line in text[at..].split_inclusive('\n') {
        let range = at..at + line.len();
        at = range.end;
        if let Some((c, n)) = fence {
            out.push(range, Style::Code);
            if closes(line, c, n) {
                fence = None;
            }
        } else if let Some(open) = opens(line) {
            fence = Some(open);
            out.push(range, Style::Code);
        } else if is_heading(line) {
            out.push(range, Style::Heading);
        } else {
            inline(line, range.start, &mut out);
        }
    }
    out.0
}

#[derive(Default)]
struct Out(Vec<(Range<usize>, Style)>);

impl Out {
    /// Adds a part, joined to the last one when the style is the same.
    fn push(&mut self, range: Range<usize>, style: Style) {
        if range.is_empty() {
            return;
        }
        match self.0.last_mut() {
            Some((last, s)) if *s == style && last.end == range.start => last.end = range.end,
            _ => self.0.push((range, style)),
        }
    }
}

/// The line without up to three spaces of indent.
fn unindent(line: &str) -> &str {
    let spaces = line.bytes().take(3).take_while(|b| *b == b' ').count();
    &line[spaces..]
}

/// Fence char and length when the line opens a code block.
fn opens(line: &str) -> Option<(char, usize)> {
    let rest = unindent(line);
    let c = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = rest.chars().take_while(|x| *x == c).count();
    let info = &rest[n..];
    (n >= 3 && !(c == '`' && info.contains('`'))).then_some((c, n))
}

fn closes(line: &str, c: char, n: usize) -> bool {
    let rest = unindent(line);
    let run = rest.chars().take_while(|x| *x == c).count();
    run >= n && rest[run..].trim().is_empty()
}

fn is_heading(line: &str) -> bool {
    let rest = unindent(line);
    let hashes = rest.bytes().take_while(|b| *b == b'#').count();
    let after = &rest[hashes..];
    (1..=6).contains(&hashes) && (after.trim().is_empty() || after.starts_with([' ', '\t']))
}

/// Length of a run of backticks at the start of `s`.
fn ticks(s: &str) -> usize {
    s.bytes().take_while(|b| *b == b'`').count()
}

/// End of the inline code that starts here, if it closes on this line.
fn code_end(line: &str, at: usize) -> Option<usize> {
    let n = ticks(&line[at..]);
    let mut i = at + n;
    while i < line.len() {
        let run = ticks(&line[i..]);
        if run == n {
            return Some(i + n);
        }
        i += if run > 0 { run } else { line[i..].chars().next().map_or(1, char::len_utf8) };
    }
    None
}

/// End of a `[text](url)` link that starts here.
fn link_end(line: &str, at: usize) -> Option<usize> {
    let close = at + line[at..].find(']')?;
    if !line[close + 1..].starts_with('(') {
        return None;
    }
    line[close..].find(')').map(|i| close + i + 1)
}

fn is_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

/// End of a bare URL: up to a space or a closing mark, without punctuation at its end.
fn url_end(line: &str, at: usize) -> usize {
    let len = line[at..].find(|c: char| c.is_whitespace() || matches!(c, ')' | '>' | ']' | '"' | '\'' | '<')).unwrap_or(line.len() - at);
    at + line[at..at + len].trim_end_matches(['.', ',', ';', ':', '!', '?']).len()
}

/// Styles inside one line of prose.
fn inline(line: &str, base: usize, out: &mut Out) {
    let mut plain = 0;
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        let prev_word = line[..i].chars().next_back().is_some_and(char::is_alphanumeric);
        let found = if rest.starts_with('`') {
            code_end(line, i).map(|e| (e, Style::Code))
        } else if rest.starts_with(crate::redact::MARK) {
            Some((i + crate::redact::MARK.len(), Style::Weak))
        } else if rest.starts_with('[') {
            link_end(line, i).map(|e| (e, Style::Link))
        } else if rest.strip_prefix('<').is_some_and(is_url) {
            rest.find('>').filter(|e| !rest[..*e].contains(' ')).map(|e| (i + e + 1, Style::Link))
        } else if is_url(rest) && !prev_word {
            Some((url_end(line, i), Style::Link))
        } else if let Some(after) = rest.strip_prefix("**") {
            after.find("**").filter(|e| *e > 0).map(|e| (i + e + 4, Style::Strong))
        } else {
            None
        };
        match found {
            Some((end, style)) => {
                out.push(base + plain..base + i, Style::Plain);
                out.push(base + i..base + end, style);
                i = end;
                plain = end;
            }
            None if rest.starts_with('`') => i += ticks(rest),
            None => i += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    out.push(base + plain..base + line.len(), Style::Plain);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of each styled part, without the plain ones.
    fn styled(text: &str) -> Vec<(&str, Style)> {
        spans(text).into_iter().filter(|(_, s)| *s != Style::Plain).map(|(r, s)| (&text[r], s)).collect()
    }

    #[test]
    fn spans_cover_the_text_in_order() {
        let text = "# T\n\nsee `x` and [a](b) **c** [REDACTED]\n```\ncode\n```\nend";
        let mut at = 0;
        for (range, _) in spans(text) {
            assert_eq!(range.start, at);
            assert!(range.end > range.start);
            at = range.end;
        }
        assert_eq!(at, text.len());
        assert!(spans("").is_empty());
    }

    #[test]
    fn heading_line_is_strong() {
        assert_eq!(styled("# Disk full\ntext"), [("# Disk full\n", Style::Heading)]);
        assert_eq!(styled("###### six\n####### seven\n#no"), [("###### six\n", Style::Heading)]);
    }

    #[test]
    fn heading_inside_fence_is_code() {
        assert_eq!(styled("```\n# not a heading\n```"), [("```\n# not a heading\n```", Style::Code)]);
        assert_eq!(styled("~~~sh\nls\n~~~\nx"), [("~~~sh\nls\n~~~\n", Style::Code)]);
    }

    #[test]
    fn fence_closes_only_with_a_long_enough_run() {
        assert_eq!(styled("````\n```\n````\nx"), [("````\n```\n````\n", Style::Code)]);
    }

    #[test]
    fn unclosed_fence_runs_to_the_end() {
        assert_eq!(styled("a\n```\nb\nc"), [("```\nb\nc", Style::Code)]);
    }

    #[test]
    fn inline_code() {
        assert_eq!(styled("run `df -h` now"), [("`df -h`", Style::Code)]);
        assert_eq!(styled("a ``x ` y`` b"), [("``x ` y``", Style::Code)]);
        assert_eq!(styled("open ` only"), []);
    }

    #[test]
    fn unicode_never_splits() {
        assert_eq!(styled("`é` ñ"), [("`é`", Style::Code)]);
        assert_eq!(styled("`é ñ **ü"), []);
        assert_eq!(styled("ü https://ñ.es/ä ö"), [("https://ñ.es/ä", Style::Link)]);
    }

    #[test]
    fn links() {
        let text = "see [rb](https://x.org) and https://y.org/a, <http://z.org>.";
        assert_eq!(
            styled(text),
            [("[rb](https://x.org)", Style::Link), ("https://y.org/a", Style::Link), ("<http://z.org>", Style::Link)]
        );
    }

    #[test]
    fn redacted_is_weak() {
        assert_eq!(styled("password=[REDACTED] x"), [("[REDACTED]", Style::Weak)]);
    }

    #[test]
    fn strong_text() {
        assert_eq!(styled("a **b c** d **e"), [("**b c**", Style::Strong)]);
    }

    #[test]
    fn front_matter_is_weak() {
        let text = "---\nCategory: Procedure\n---\n# T\n";
        assert_eq!(styled(text), [("---\nCategory: Procedure\n---\n", Style::Weak), ("# T\n", Style::Heading)]);
    }

    #[test]
    fn long_note_is_plain() {
        let text = format!("# T\n{}", "a".repeat(LIMIT));
        assert_eq!(spans(&text), [(0..text.len(), Style::Plain)]);
    }
}

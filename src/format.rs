//! Formatting edits of the Markdown toolbar, as plain functions on text and char positions.

use crate::edit::Edit;

/// Wraps the selection in a style marker such as `**`, or takes the marker away when it is there.
/// A selection over several lines is wrapped line by line; empty lines are skipped.
pub fn wrap(text: &str, start: usize, end: usize, marker: &str) -> Edit {
    let chars: Vec<char> = text.chars().collect();
    let mark: Vec<char> = marker.chars().collect();
    if start == end {
        let mut out = chars.clone();
        out.splice(start..start, mark.iter().chain(&mark).copied());
        let at = start + mark.len();
        return Edit { text: out.into_iter().collect(), start: at, end: at };
    }
    // The touched part of each line, as char ranges.
    let mut parts = Vec::new();
    let mut from = start;
    for (i, &c) in chars.iter().enumerate().take(end).skip(start) {
        if c == '\n' {
            parts.push(from..i);
            from = i + 1;
        }
    }
    parts.push(from..end);
    let single = parts.len() == 1;
    let mut out = Vec::with_capacity(chars.len() + 8);
    let mut at = 0;
    let (mut new_start, mut new_end) = (start, end);
    for part in parts {
        if part.is_empty() {
            continue;
        }
        let (a, b) = (part.start, part.end);
        // Markers right outside a one-line selection come off too.
        let outside = single && boundary(&chars[..a], &mark, true) && boundary(&chars[b..], &mark, false);
        if outside {
            out.extend_from_slice(&chars[at..a - mark.len()]);
            new_start = out.len();
            out.extend_from_slice(&chars[a..b]);
            new_end = out.len();
            at = b + mark.len();
            continue;
        }
        out.extend_from_slice(&chars[at..a]);
        let inner = &chars[a..b];
        let wrapped = inner.len() > 2 * mark.len() && boundary(inner, &mark, false) && boundary(inner, &mark, true);
        if single {
            new_start = out.len();
        }
        if wrapped {
            out.extend_from_slice(&inner[mark.len()..inner.len() - mark.len()]);
        } else {
            out.extend_from_slice(&mark);
            if single {
                new_start = out.len();
            }
            out.extend_from_slice(inner);
            if single {
                new_end = out.len();
            }
            out.extend_from_slice(&mark);
        }
        if single && wrapped {
            new_end = out.len();
        }
        at = b;
    }
    out.extend_from_slice(&chars[at..]);
    if !single {
        new_end = out.len() - (chars.len() - end);
    }
    Edit { text: out.into_iter().collect(), start: new_start, end: new_end }
}

/// Whether the run of marker chars at the end (`at_end`) or start of `side` is exactly this marker.
/// A run of three `*` holds both `*` and `**`.
fn boundary(side: &[char], mark: &[char], at_end: bool) -> bool {
    let c = mark[0];
    let run = if at_end { side.iter().rev().take_while(|&&x| x == c).count() } else { side.iter().take_while(|&&x| x == c).count() };
    run == mark.len() || (c == '*' && run == 3)
}

/// Line prefixes of the list and quote buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefix {
    Bullet,
    Numbered,
    Task,
    Quote,
}

/// Sets heading level 1 to 5 on the touched lines, or removes it with 0 or the level a line has.
pub fn heading(text: &str, start: usize, end: usize, level: usize) -> Edit {
    crate::edit::change_lines(text, start, end, |line| {
        let hashes = line.bytes().take_while(|&b| b == b'#').count();
        let had = if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') { hashes } else { 0 };
        let body = if had > 0 { &line[had + 1..] } else { line };
        if level == 0 || level == had || body.trim().is_empty() {
            body.to_string()
        } else {
            format!("{} {body}", "#".repeat(level))
        }
    })
}

/// Kind and length in bytes of the list or quote prefix after the indent of a line.
fn has_prefix(rest: &str) -> Option<(Prefix, usize)> {
    for bullet in ["- ", "* ", "+ "] {
        if let Some(tail) = rest.strip_prefix(bullet) {
            for b in ["[ ] ", "[x] ", "[X] "] {
                if tail.starts_with(b) {
                    return Some((Prefix::Task, 2 + b.len()));
                }
            }
            return Some((Prefix::Bullet, 2));
        }
    }
    if rest.starts_with("> ") {
        return Some((Prefix::Quote, 2));
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits) && rest[digits..].starts_with(['.', ')']) && rest[digits + 1..].starts_with(' ') {
        return Some((Prefix::Numbered, digits + 2));
    }
    None
}

/// Puts a list or quote prefix on the touched lines, or takes it away when all have it.
/// A line with another prefix gets the new one in its place.
pub fn prefix(text: &str, start: usize, end: usize, kind: Prefix) -> Edit {
    let (first, last) = crate::edit::touched(text, start, end);
    let split = |line: &str| {
        let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
        (indent, has_prefix(&line[indent..]))
    };
    let off = text[first..last]
        .split('\n')
        .filter(|l| !l.trim().is_empty())
        .all(|l| matches!(split(l).1, Some((k, _)) if k == kind));
    let count = std::cell::Cell::new(0);
    crate::edit::change_lines(text, start, end, |line| {
        if line.trim().is_empty() {
            return line.to_string();
        }
        let (indent, had) = split(line);
        let body = &line[indent + had.map_or(0, |(_, n)| n)..];
        if off {
            return format!("{}{body}", &line[..indent]);
        }
        let mark = match kind {
            Prefix::Bullet => "- ".to_string(),
            Prefix::Numbered => {
                count.set(count.get() + 1);
                format!("{}. ", count.get())
            }
            Prefix::Task => "- [ ] ".to_string(),
            Prefix::Quote => "> ".to_string(),
        };
        format!("{}{mark}{body}", &line[..indent])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Text and selection of an edit, with the selection shown as `[` and `]`.
    fn shown(e: &Edit) -> String {
        let mut out = String::new();
        for (i, c) in e.text.chars().enumerate() {
            if i == e.start {
                out.push('[');
            }
            if i == e.end {
                out.push(']');
            }
            out.push(c);
        }
        let n = e.text.chars().count();
        if e.start == n {
            out.push('[');
        }
        if e.end == n {
            out.push(']');
        }
        out
    }

    #[test]
    fn bold_wraps_the_selection() {
        assert_eq!(shown(&wrap("make it fast", 8, 12, "**")), "make it **[fast]**");
    }

    #[test]
    fn bold_wraps_each_line() {
        assert_eq!(shown(&wrap("one\ntwo", 0, 7, "**")), "[**one**\n**two**]");
        // Empty lines get no markers.
        assert_eq!(wrap("one\n\ntwo", 0, 8, "**").text, "**one**\n\n**two**");
    }

    #[test]
    fn code_without_selection_puts_cursor_inside() {
        assert_eq!(shown(&wrap("", 0, 0, "`")), "`[]`");
        assert_eq!(shown(&wrap("a b", 2, 2, "~~")), "a ~~[]~~b");
    }

    #[test]
    fn bold_twice_removes_markers() {
        assert_eq!(shown(&wrap("**fast**", 0, 8, "**")), "[fast]");
    }

    #[test]
    fn bold_removes_markers_around_selection() {
        assert_eq!(shown(&wrap("go **fast** now", 5, 9, "**")), "go [fast] now");
    }

    #[test]
    fn italic_inside_bold_adds_markers() {
        assert_eq!(shown(&wrap("**fast**", 2, 6, "*")), "***[fast]***");
        // A run of three holds both, so italic comes off again.
        assert_eq!(shown(&wrap("***fast***", 3, 7, "*")), "**[fast]**");
        assert_eq!(shown(&wrap("***fast***", 3, 7, "**")), "*[fast]*");
    }

    #[test]
    fn wrap_counts_chars_not_bytes() {
        assert_eq!(shown(&wrap("café olé", 5, 8, "*")), "café *[olé]*");
    }

    #[test]
    fn heading_replaces_the_level() {
        assert_eq!(heading("## Setup", 0, 0, 1).text, "# Setup");
    }

    #[test]
    fn same_heading_removes_it() {
        assert_eq!(heading("# Setup", 3, 3, 1).text, "Setup");
    }

    #[test]
    fn heading_five() {
        assert_eq!(heading("Setup", 0, 0, 5).text, "##### Setup");
        // Each touched line, but not the empty ones.
        assert_eq!(heading("a\n\nb", 0, 4, 2).text, "## a\n\n## b");
    }

    #[test]
    fn normal_text_removes_heading() {
        assert_eq!(heading("### Setup", 0, 0, 0).text, "Setup");
        assert_eq!(heading("Setup", 0, 0, 0).text, "Setup");
    }

    #[test]
    fn numbered_list_counts_and_skips_empty_lines() {
        assert_eq!(prefix("a\n\nb", 0, 4, Prefix::Numbered).text, "1. a\n\n2. b");
    }

    #[test]
    fn bullet_list_toggles_off() {
        assert_eq!(prefix("- a\n- b", 0, 7, Prefix::Bullet).text, "a\nb");
        // Only some lines with it: all get it.
        assert_eq!(prefix("- a\nb", 0, 5, Prefix::Bullet).text, "- a\n- b");
    }

    #[test]
    fn numbered_replaces_bullet() {
        assert_eq!(prefix("- a", 0, 0, Prefix::Numbered).text, "1. a");
        assert_eq!(prefix("3. a\n7. b", 0, 9, Prefix::Numbered).text, "a\nb");
        assert_eq!(prefix("- [x] a", 0, 0, Prefix::Quote).text, "> a");
    }

    #[test]
    fn task_list_prefix() {
        assert_eq!(prefix("a", 0, 0, Prefix::Task).text, "- [ ] a");
        assert_eq!(prefix("- a", 0, 0, Prefix::Task).text, "- [ ] a");
        assert_eq!(prefix("- [ ] a", 0, 0, Prefix::Task).text, "a");
    }

    #[test]
    fn quote_prefix() {
        assert_eq!(prefix("a\nb", 0, 3, Prefix::Quote).text, "> a\n> b");
        // The prefix goes after the indent.
        assert_eq!(prefix("  a", 0, 0, Prefix::Bullet).text, "  - a");
    }
}

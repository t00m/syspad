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
}

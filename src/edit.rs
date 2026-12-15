//! Text edits of the note editor, as plain functions on text and char positions.

/// New text and the char range to select after an edit.
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// Indent added by Tab, enough for a nested Markdown list.
const INDENT: &str = "  ";

fn byte_at(text: &str, index: usize) -> usize {
    text.char_indices().nth(index).map_or(text.len(), |(i, _)| i)
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

/// Byte start and end of the line that holds a byte.
fn line_bounds(text: &str, at: usize) -> (usize, usize) {
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
    (start, end)
}

/// Byte span of the lines a char range touches. A range that ends at a line start leaves that line out.
fn touched(text: &str, start: usize, end: usize) -> (usize, usize) {
    let from = byte_at(text, start);
    let mut to = byte_at(text, end);
    if end > start && text[..to].ends_with('\n') {
        to -= 1;
    }
    (line_bounds(text, from).0, line_bounds(text, to.max(from)).1)
}

/// The list marker at the start of a line.
struct Marker {
    /// Bytes of indent before the bullet.
    indent: usize,
    /// `-`, `*`, `+`, or a number with `.` or `)`.
    bullet: String,
    task: bool,
    /// Bytes of indent, bullet and box together.
    len: usize,
}

fn marker(line: &str) -> Option<Marker> {
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    let rest = &line[indent..];
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let bullet = if rest.starts_with(['-', '*', '+']) && rest[1..].starts_with(' ') {
        &rest[..1]
    } else if (1..=9).contains(&digits) && rest[digits..].starts_with(['.', ')']) && rest[digits + 1..].starts_with(' ') {
        &rest[..=digits]
    } else {
        return None;
    };
    let after = indent + bullet.len() + 1;
    let tail = &line[after..];
    let boxed = ["[ ]", "[x]", "[X]"].iter().any(|b| tail.starts_with(b));
    let (task, len) = match (boxed, tail.get(3..4)) {
        (true, Some(" ")) => (true, after + 4),
        (true, None) => (true, after + 3),
        _ => (false, after),
    };
    Some(Marker { indent, bullet: bullet.to_string(), task, len })
}

/// Marker of the next item: same indent, number plus one, unticked box.
fn next_marker(line: &str, m: &Marker) -> String {
    let bullet = match m.bullet.split_at(m.bullet.len() - 1) {
        (number, delim) if !number.is_empty() => {
            let n: u64 = number.parse().unwrap_or(0);
            format!("{}{delim}", n.saturating_add(1))
        }
        _ => m.bullet.clone(),
    };
    let task = if m.task { "[ ] " } else { "" };
    format!("{}{bullet} {task}", &line[..m.indent])
}

/// Whether the cursor is on a list item.
pub fn on_list_item(text: &str, cursor: usize) -> bool {
    let (start, end) = line_bounds(text, byte_at(text, cursor));
    marker(&text[start..end]).is_some()
}

/// Enter on a list item: continue the list, or end it on an empty item. None means a plain newline.
pub fn enter(text: &str, cursor: usize) -> Option<Edit> {
    let at = byte_at(text, cursor);
    let (start, end) = line_bounds(text, at);
    let line = &text[start..end];
    let m = marker(line)?;
    if at < start + m.len {
        return None;
    }
    if line[m.len..].trim().is_empty() {
        let new = format!("{}{}", &text[..start], &text[end..]);
        let to = chars(&text[..start]);
        return Some(Edit { text: new, start: to, end: to });
    }
    let prefix = next_marker(line, &m);
    let new = format!("{}\n{prefix}{}", &text[..at], &text[at..]);
    let to = cursor + 1 + chars(&prefix);
    Some(Edit { text: new, start: to, end: to })
}

/// Rewrites each touched line. With no selection the cursor moves by the change on its line.
fn change_lines(text: &str, start: usize, end: usize, change: impl Fn(&str) -> String) -> Edit {
    let (first, last) = touched(text, start, end);
    let block: Vec<String> = text[first..last].split('\n').map(change).collect();
    let block = block.join("\n");
    let new = format!("{}{block}{}", &text[..first], &text[last..]);
    let from = chars(&text[..first]);
    if start == end {
        let before = chars(&text[first..last]) as isize;
        let moved = chars(&block) as isize - before;
        let to = (start as isize + moved).max(from as isize) as usize;
        return Edit { text: new, start: to, end: to };
    }
    Edit { text: new, start: from, end: from + chars(&block) }
}

/// Ctrl+T: a `- HH:MM ` line in place of a blank cursor line, or below a line with text.
pub fn timeline(text: &str, cursor: usize, time: &str) -> Edit {
    let (start, end) = line_bounds(text, byte_at(text, cursor));
    let entry = format!("- {time} ");
    let (before, after) = if text[start..end].trim().is_empty() {
        (&text[..start], &text[end..])
    } else {
        (&text[..end], &text[end..])
    };
    let lead = if before.len() == start { "" } else { "\n" };
    let new = format!("{before}{lead}{entry}{after}");
    let to = chars(before) + chars(lead) + chars(&entry);
    Edit { text: new, start: to, end: to }
}

/// Tab: indents the touched lines.
pub fn indent(text: &str, start: usize, end: usize) -> Edit {
    change_lines(text, start, end, |line| format!("{INDENT}{line}"))
}

/// Shift+Tab: removes one tab or up to two spaces at the start of each touched line.
pub fn outdent(text: &str, start: usize, end: usize) -> Edit {
    change_lines(text, start, end, |line| {
        let cut = if line.starts_with('\t') { 1 } else { line.bytes().take(INDENT.len()).take_while(|b| *b == b' ').count() };
        line[cut..].to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(text: &str, start: usize, end: usize) -> Edit {
        Edit { text: text.into(), start, end }
    }

    #[test]
    fn enter_continues_bullet() {
        assert_eq!(enter("- disk full", 11), Some(edit("- disk full\n- ", 14, 14)));
    }

    #[test]
    fn enter_continues_numbered() {
        assert_eq!(enter("  9. step", 9), Some(edit("  9. step\n  10. ", 16, 16)));
        assert_eq!(enter("1) a", 4), Some(edit("1) a\n2) ", 8, 8)));
    }

    #[test]
    fn enter_continues_task_unticked() {
        assert_eq!(enter("- [x] drain web01", 17), Some(edit("- [x] drain web01\n- [ ] ", 24, 24)));
        assert_eq!(enter("* [ ] a", 7), Some(edit("* [ ] a\n* [ ] ", 14, 14)));
    }

    #[test]
    fn enter_on_plain_line_is_default() {
        assert_eq!(enter("df -h", 5), None);
        assert_eq!(enter("-x", 2), None);
        assert_eq!(enter("", 0), None);
    }

    #[test]
    fn enter_splits_item() {
        assert_eq!(enter("- abc", 3), Some(edit("- a\n- bc", 6, 6)));
    }

    #[test]
    fn enter_inside_marker_is_default() {
        assert_eq!(enter("- abc", 1), None);
    }

    #[test]
    fn enter_on_empty_item_ends_list() {
        assert_eq!(enter("- a\n- ", 6), Some(edit("- a\n", 4, 4)));
        assert_eq!(enter("- a\n  - [ ] \nb", 12), Some(edit("- a\n\nb", 4, 4)));
    }

    #[test]
    fn enter_works_on_later_lines_with_unicode() {
        assert_eq!(enter("ñ\n- é", 5), Some(edit("ñ\n- é\n- ", 8, 8)));
    }

    #[test]
    fn tab_indents_selected_lines() {
        assert_eq!(indent("a\nb\nc", 0, 3), edit("  a\n  b\nc", 0, 7));
    }

    #[test]
    fn tab_indents_list_item_and_moves_cursor() {
        assert_eq!(indent("- item", 6, 6), edit("  - item", 8, 8));
    }

    #[test]
    fn selection_ending_at_line_start_skips_that_line() {
        assert_eq!(indent("a\nb", 0, 2), edit("  a\nb", 0, 3));
    }

    #[test]
    fn shift_tab_outdents_selected_lines() {
        assert_eq!(outdent("  a\n\tb\nc", 0, 8), edit("a\nb\nc", 0, 5));
    }

    #[test]
    fn shift_tab_outdents_cursor_line() {
        assert_eq!(outdent("x\n    - a", 9, 9), edit("x\n  - a", 7, 7));
        assert_eq!(outdent(" a", 0, 0), edit("a", 0, 0));
    }

    #[test]
    fn timeline_on_empty_line() {
        assert_eq!(timeline("", 0, "09:41"), edit("- 09:41 ", 8, 8));
        assert_eq!(timeline("a\n\nb", 2, "09:41"), edit("a\n- 09:41 \nb", 10, 10));
    }

    #[test]
    fn timeline_goes_below_text() {
        assert_eq!(timeline("- 09:40 alert", 4, "09:41"), edit("- 09:40 alert\n- 09:41 ", 22, 22));
        assert_eq!(timeline("x\ny", 0, "09:41"), edit("x\n- 09:41 \ny", 10, 10));
    }

    #[test]
    fn list_item_detection() {
        assert!(on_list_item("x\n1. a", 3));
        assert!(!on_list_item("x\n1. a", 0));
    }
}

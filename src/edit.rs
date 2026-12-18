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

pub(crate) fn byte_at(text: &str, index: usize) -> usize {
    text.char_indices().nth(index).map_or(text.len(), |(i, _)| i)
}

pub(crate) fn chars(text: &str) -> usize {
    text.chars().count()
}

/// Byte start and end of the line that holds a byte.
pub(crate) fn line_bounds(text: &str, at: usize) -> (usize, usize) {
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
    (start, end)
}

/// Byte span of the lines a char range touches. A range that ends at a line start leaves that line out.
pub(crate) fn touched(text: &str, start: usize, end: usize) -> (usize, usize) {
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

/// Line and column of a char position, both counted from 1.
pub fn position(text: &str, cursor: usize) -> (usize, usize) {
    let before = &text[..byte_at(text, cursor)];
    let line = before.matches('\n').count() + 1;
    let column = chars(&before[line_bounds(before, before.len()).0..]) + 1;
    (line, column)
}

/// Char position of `line` or `line:column` in the text. A column past the end goes to the line end.
pub fn parse_goto(input: &str, text: &str) -> Result<usize, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let error = || format!("Line 1 to {}", lines.len());
    let (line, column) = input.trim().split_once(':').map_or((input.trim(), None), |(l, c)| (l, Some(c)));
    let line: usize = line.parse().ok().filter(|n| (1..=lines.len()).contains(n)).ok_or_else(error)?;
    let column: usize = match column {
        Some(c) => c.parse().ok().filter(|n| *n >= 1).ok_or_else(error)?,
        None => 1,
    };
    let before: usize = lines[..line - 1].iter().map(|l| chars(l) + 1).sum();
    Ok(before + (column - 1).min(chars(lines[line - 1])))
}

/// Line number for each laid out row, given whether each row ends a line. Wrapped rows get none.
pub fn numbered_rows(ends_line: impl IntoIterator<Item = bool>) -> Vec<Option<usize>> {
    let mut line = 0;
    let mut starts = true;
    ends_line
        .into_iter()
        .map(|ends| {
            let number = starts.then(|| {
                line += 1;
                line
            });
            starts = ends;
            number
        })
        .collect()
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
pub(crate) fn change_lines(text: &str, start: usize, end: usize, change: impl Fn(&str) -> String) -> Edit {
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

/// Text without terminal escape sequences and carriage returns.
fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\r' => {}
            '\x1b' => match it.next() {
                // CSI: parameters up to a final byte from @ to ~.
                Some('[') => {
                    for c in it.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                // OSC: up to BEL or ESC \.
                Some(']') => {
                    while let Some(c) = it.next() {
                        if c == '\x07' || (c == '\x1b' && it.next_if_eq(&'\\').is_some()) {
                            break;
                        }
                    }
                }
                _ => {}
            },
            c => out.push(c),
        }
    }
    out
}

/// Pasted text as a fenced code block, or None if nothing is left to paste.
pub fn code_block(pasted: &str) -> Option<String> {
    let clean = strip_ansi(pasted);
    let body = clean.trim_end_matches(['\n', ' ', '\t']);
    if body.trim().is_empty() {
        return None;
    }
    let first = body.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let lang = if first.starts_with("$ ") { "console" } else { "" };
    let longest = body.lines().map(|l| l.trim_start().bytes().take_while(|b| *b == b'`').count()).max().unwrap_or(0);
    let fence = "`".repeat(if longest >= 3 { longest + 1 } else { 3 });
    Some(format!("{fence}{lang}\n{body}\n{fence}"))
}

/// Moves a char range by a signed number of chars.
fn shifted(start: usize, end: usize, by: isize) -> (usize, usize) {
    ((start as isize + by).max(0) as usize, (end as isize + by).max(0) as usize)
}

/// Copies the touched lines below themselves and selects the copy.
pub fn duplicate(text: &str, start: usize, end: usize) -> Edit {
    let (first, last) = touched(text, start, end);
    let block = &text[first..last];
    let new = format!("{}\n{block}{}", &text[..last], &text[last..]);
    let (start, end) = shifted(start, end, chars(block) as isize + 1);
    Edit { text: new, start, end }
}

/// Removes the touched lines with their line break.
pub fn delete(text: &str, start: usize, end: usize) -> Edit {
    let (first, last) = touched(text, start, end);
    let (new, at) = if last < text.len() {
        (format!("{}{}", &text[..first], &text[last + 1..]), first)
    } else if first > 0 {
        let new = format!("{}{}", &text[..first - 1], &text[last..]);
        let at = line_bounds(&new, first - 1).0;
        (new, at)
    } else {
        (String::new(), 0)
    };
    let to = chars(&new[..at]);
    Edit { text: new, start: to, end: to }
}

/// Swaps the touched lines with the line above or below. None at the first or last line.
pub fn move_lines(text: &str, start: usize, end: usize, up: bool) -> Option<Edit> {
    let (first, last) = touched(text, start, end);
    let block = &text[first..last];
    let (new, by) = if up {
        if first == 0 {
            return None;
        }
        let above = line_bounds(text, first - 1).0;
        let prev = &text[above..first - 1];
        (format!("{}{block}\n{prev}{}", &text[..above], &text[last..]), -(chars(prev) as isize + 1))
    } else {
        if last == text.len() {
            return None;
        }
        let below = line_bounds(text, last + 1).1;
        let next = &text[last + 1..below];
        (format!("{}{next}\n{block}{}", &text[..first], &text[below..]), chars(next) as isize + 1)
    };
    let (start, end) = shifted(start, end, by);
    Some(Edit { text: new, start, end })
}

/// Commands of the Lines menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lines {
    Sort,
    Unique,
    Reverse,
    Trim,
}

/// Applies a Lines command to the touched lines, or to the whole note when nothing is selected.
pub fn lines(text: &str, start: usize, end: usize, op: Lines) -> Edit {
    let whole = start == end;
    let (first, last) = if whole { (0, text.strip_suffix('\n').map_or(text.len(), str::len)) } else { touched(text, start, end) };
    let mut rows: Vec<String> = text[first..last].split('\n').map(str::to_string).collect();
    match op {
        Lines::Sort => rows.sort(),
        Lines::Unique => {
            let mut seen = std::collections::HashSet::new();
            rows.retain(|r| seen.insert(r.clone()));
        }
        Lines::Reverse => rows.reverse(),
        Lines::Trim => rows.iter_mut().for_each(|r| r.truncate(r.trim_end_matches([' ', '\t']).len())),
    }
    let block = rows.join("\n");
    let new = format!("{}{block}{}", &text[..first], &text[last..]);
    if whole {
        let to = start.min(chars(&new));
        return Edit { text: new, start: to, end: to };
    }
    let from = chars(&text[..first]);
    Edit { text: new, start: from, end: from + chars(&block) }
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
    fn code_block_strips_ansi() {
        assert_eq!(code_block("\x1b[0;32mOK\x1b[0m\n").as_deref(), Some("```\nOK\n```"));
        assert_eq!(code_block("\x1b]0;title\x07a\r\nb\x1b]8;;x\x1b\\").as_deref(), Some("```\na\nb\n```"));
    }

    #[test]
    fn code_block_of_empty_is_none() {
        assert_eq!(code_block(""), None);
        assert_eq!(code_block("\n \n\x1b[0m"), None);
    }

    #[test]
    fn code_block_guesses_console() {
        let block = code_block("$ uptime\n 09:41 up 3 days\n\n").unwrap();
        assert_eq!(block, "```console\n$ uptime\n 09:41 up 3 days\n```");
        assert!(code_block("\n$ ls").unwrap().starts_with("```console\n"));
        assert!(code_block("ls\n$ x").unwrap().starts_with("```\n"));
    }

    #[test]
    fn code_block_longer_fence() {
        assert_eq!(code_block("```sh\nls\n```").as_deref(), Some("````\n```sh\nls\n```\n````"));
        assert!(code_block("a\n  `````").unwrap().starts_with("``````\n"));
    }

    #[test]
    fn duplicate_line() {
        assert_eq!(duplicate("a\nb", 0, 0), edit("a\na\nb", 2, 2));
        assert_eq!(duplicate("a\nb", 0, 3), edit("a\nb\na\nb", 4, 7));
    }

    #[test]
    fn delete_lines() {
        assert_eq!(delete("a\nb\nc", 3, 3), edit("a\nc", 2, 2));
        assert_eq!(delete("a\nb", 3, 3), edit("a", 0, 0));
        assert_eq!(delete("a", 1, 1), edit("", 0, 0));
    }

    #[test]
    fn move_lines_up() {
        assert_eq!(move_lines("a\nb\nc", 2, 5, true), Some(edit("b\nc\na", 0, 3)));
    }

    #[test]
    fn move_lines_down() {
        assert_eq!(move_lines("a\nb\nc", 1, 1, false), Some(edit("b\na\nc", 3, 3)));
    }

    #[test]
    fn move_past_top_is_noop() {
        assert_eq!(move_lines("a\nb", 0, 0, true), None);
        assert_eq!(move_lines("a\nb", 3, 3, false), None);
    }

    #[test]
    fn sort_and_unique() {
        let sorted = lines("web02\nweb01\nweb02", 0, 17, Lines::Sort);
        assert_eq!(sorted, edit("web01\nweb02\nweb02", 0, 17));
        assert_eq!(lines(&sorted.text, 0, 17, Lines::Unique), edit("web01\nweb02", 0, 11));
    }

    #[test]
    fn unique_keeps_first_copy_in_place() {
        assert_eq!(lines("b\na\nb", 0, 5, Lines::Unique).text, "b\na");
    }

    #[test]
    fn trim_whole_note() {
        assert_eq!(lines("a  \nb\t", 0, 0, Lines::Trim), edit("a\nb", 0, 0));
    }

    #[test]
    fn whole_note_keeps_final_newline() {
        assert_eq!(lines("b\na\n", 4, 4, Lines::Sort).text, "a\nb\n");
    }

    #[test]
    fn reverse_lines() {
        assert_eq!(lines("a\nb\nc\nd", 0, 5, Lines::Reverse), edit("c\nb\na\nd", 0, 5));
    }

    #[test]
    fn cursor_position_counts_from_one() {
        assert_eq!(position("ab\ncd", 4), (2, 2));
        assert_eq!(position("", 0), (1, 1));
        assert_eq!(position("ñé\n", 2), (1, 3));
        assert_eq!(position("a\n", 2), (2, 1));
    }

    #[test]
    fn wrapped_rows_get_one_number() {
        assert_eq!(numbered_rows([false, true, true, false]), [Some(1), None, Some(2), Some(3)]);
        assert!(numbered_rows([]).is_empty());
    }

    #[test]
    fn goto_takes_a_line_and_a_column() {
        let text = "ab\ncdé\nf";
        assert_eq!(parse_goto("2", text), Ok(3));
        assert_eq!(parse_goto(" 2:3 ", text), Ok(5));
        // A column past the end goes to the end of the line.
        assert_eq!(parse_goto("2:99", text), Ok(6));
        assert_eq!(parse_goto("3", text), Ok(7));
    }

    #[test]
    fn goto_refuses_what_is_not_a_line() {
        let err = Err("Line 1 to 3".to_string());
        for bad in ["", "0", "4", "abc", "2:0", "2:x", "-1", "1.5"] {
            assert_eq!(parse_goto(bad, "a\nb\nc"), err, "{bad}");
        }
    }

    #[test]
    fn list_item_detection() {
        assert!(on_list_item("x\n1. a", 3));
        assert!(!on_list_item("x\n1. a", 0));
    }
}

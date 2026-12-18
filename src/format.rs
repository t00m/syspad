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

/// Puts the touched lines, or an empty line, in a fenced code block for a language ("" for plain).
/// The cursor goes to the start of the first line inside.
pub fn code_block(text: &str, start: usize, end: usize, lang: &str) -> Edit {
    let open = format!("```{lang}\n");
    if start != end {
        let (first, last) = crate::edit::touched(text, start, end);
        let new = format!("{}{open}{}\n```{}", &text[..first], &text[first..last], &text[last..]);
        let at = chars(&text[..first]) + chars(&open);
        return Edit { text: new, start: at, end: at };
    }
    let (from, to, lead) = below(text, start);
    let new = format!("{}{lead}{open}\n```{}", &text[..from], &text[to..]);
    let at = chars(&text[..from]) + chars(lead) + chars(&open);
    Edit { text: new, start: at, end: at }
}

/// Where a block goes with no selection: in place of a blank cursor line, or below it.
/// Gives the byte span it replaces and the newline that goes first.
fn below(text: &str, cursor: usize) -> (usize, usize, &'static str) {
    let (line_start, line_end) = crate::edit::line_bounds(text, crate::edit::byte_at(text, cursor));
    if text[line_start..line_end].trim().is_empty() { (line_start, line_end, "") } else { (line_end, line_end, "\n") }
}

fn chars(s: &str) -> usize {
    s.chars().count()
}

/// Makes the selection the text of a link and selects `url`; with no selection inserts `[text](url)` and selects `text`.
pub fn link(text: &str, start: usize, end: usize) -> Edit {
    let (from, to) = (crate::edit::byte_at(text, start), crate::edit::byte_at(text, end));
    if start == end {
        let new = format!("{}[text](url){}", &text[..from], &text[from..]);
        return Edit { text: new, start: start + 1, end: start + 5 };
    }
    let label = &text[from..to];
    let new = format!("{}[{label}](url){}", &text[..from], &text[to..]);
    let at = start + 1 + chars(label) + 2;
    Edit { text: new, start: at, end: at + 3 }
}

/// Puts a block on lines of its own, with an empty line before and after it, at the cursor line.
/// Returns the new text and the char where the block starts.
pub fn own_lines(text: &str, cursor: usize, block: &str) -> (String, usize) {
    let (line_start, line_end) = crate::edit::line_bounds(text, crate::edit::byte_at(text, cursor));
    let pos = if text[line_start..line_end].trim().is_empty() { line_start } else { line_end };
    let before = &text[..pos];
    let after = &text[line_end..];
    let lead = if before.is_empty() || before.ends_with("\n\n") {
        ""
    } else if before.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    let trail = if after.starts_with("\n\n") { "" } else { "\n" };
    let at = chars(before) + chars(lead);
    (format!("{before}{lead}{block}{trail}{after}"), at)
}

/// A `---` line at the cursor line, with an empty line before and after it. The cursor goes below it.
pub fn rule(text: &str, start: usize, _end: usize) -> Edit {
    let (new, at) = own_lines(text, start, "---");
    let to = at + 4;
    Edit { text: new, start: to, end: to }
}

/// A `!!! kind "Kind"` line with the touched lines, or one line of four spaces, indented below it.
pub fn admonition(text: &str, start: usize, end: usize, kind: &str) -> Edit {
    let mut title = kind.chars();
    let title: String = title.next().map(|c| c.to_uppercase().chain(title).collect()).unwrap_or_default();
    let head = format!("!!! {kind} \"{title}\"\n");
    if start != end {
        let (first, last) = crate::edit::touched(text, start, end);
        let body: Vec<String> =
            text[first..last].split('\n').map(|l| if l.trim().is_empty() { l.to_string() } else { format!("    {l}") }).collect();
        let block = format!("{head}{}", body.join("\n"));
        let new = format!("{}{block}{}", &text[..first], &text[last..]);
        let from = chars(&text[..first]);
        return Edit { text: new, start: from, end: from + chars(&block) };
    }
    let (from, to, lead) = below(text, start);
    let new = format!("{}{lead}{head}    {}", &text[..from], &text[to..]);
    let at = chars(&text[..from]) + chars(lead) + chars(&head) + 4;
    Edit { text: new, start: at, end: at }
}

/// Where a table's headers go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// In the first row.
    Horizontal,
    /// In the first column.
    Vertical,
}

/// An empty table on lines of its own at the cursor line. Selects the first header text.
pub fn table(text: &str, cursor: usize, layout: Layout, cols: usize, rows: usize) -> Edit {
    let row = |cells: Vec<String>| format!("| {} |", cells.join(" | "));
    let empty = |n: usize| vec![String::new(); n];
    let (head, body): (String, Vec<String>) = match layout {
        Layout::Horizontal => {
            let names = (1..=cols).map(|i| format!("Column {i}")).collect();
            (row(names), vec![row(empty(cols)); rows])
        }
        Layout::Vertical => {
            let line = |i: usize| row(std::iter::once(format!("**Row {i}**")).chain(empty(cols - 1)).collect());
            (row(empty(cols)), (1..=rows).map(line).collect())
        }
    };
    let rule = format!("|{}|", vec!["---"; cols].join("|"));
    let block = format!("{head}\n{rule}\n{}", body.join("\n"));
    let (new, at) = own_lines(text, cursor, &block);
    let (from, len) = match layout {
        Layout::Horizontal => (at + 2, "Column 1".len()),
        Layout::Vertical => (at + chars(&head) + 1 + chars(&rule) + 1 + 4, "Row 1".len()),
    };
    Edit { text: new, start: from, end: from + len }
}

/// Admonition types of the toolbar, in menu order.
pub const ADMONITIONS: [&str; 12] = ["note", "info", "tip", "success", "question", "warning", "failure", "danger", "bug", "example", "quote", "important"];

/// Code block languages of the toolbar, in menu order, after Plain.
pub const LANGUAGES: [&str; 25] = [
    "console", "bash", "sh", "powershell", "bat", "sql", "python", "perl", "yaml", "json", "toml", "ini", "xml", "html", "css",
    "javascript", "go", "rust", "c", "java", "dockerfile", "nginx", "apache", "diff", "log",
];

/// One choice of the toolbar. Toolbar, keys and palette all run these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Bold,
    Italic,
    Strike,
    Code,
    /// 0 is Normal text.
    Heading(usize),
    List(Prefix),
    /// Language, "" for plain.
    CodeBlock(&'static str),
    /// Opens the table dialog.
    Table,
    Link,
    Rule,
    Admonition(&'static str),
}

impl Action {
    /// Name in hover texts and the palette.
    pub fn name(self) -> String {
        match self {
            Action::Bold => "Bold".into(),
            Action::Italic => "Italic".into(),
            Action::Strike => "Strikethrough".into(),
            Action::Code => "Inline code".into(),
            Action::Heading(0) => "Normal text".into(),
            Action::Heading(n) => format!("Heading {n}"),
            Action::List(Prefix::Bullet) => "Bullet list".into(),
            Action::List(Prefix::Numbered) => "Numbered list".into(),
            Action::List(Prefix::Task) => "Task list".into(),
            Action::List(Prefix::Quote) => "Quote".into(),
            Action::CodeBlock("") => "Code block plain".into(),
            Action::CodeBlock(lang) => format!("Code block {lang}"),
            Action::Table => "Table…".into(),
            Action::Link => "Link".into(),
            Action::Rule => "Horizontal rule".into(),
            Action::Admonition(kind) => format!("Admonition {kind}"),
        }
    }

    pub fn key(self) -> Option<&'static str> {
        match self {
            Action::Bold => Some("Ctrl+B"),
            Action::Italic => Some("Ctrl+I"),
            Action::Link => Some("Ctrl+K"),
            _ => None,
        }
    }

    /// The edit on text and a char range. None for Table, which asks its size first.
    pub fn apply(self, text: &str, start: usize, end: usize) -> Option<Edit> {
        Some(match self {
            Action::Bold => wrap(text, start, end, "**"),
            Action::Italic => wrap(text, start, end, "*"),
            Action::Strike => wrap(text, start, end, "~~"),
            Action::Code => wrap(text, start, end, "`"),
            Action::Heading(level) => heading(text, start, end, level),
            Action::List(kind) => prefix(text, start, end, kind),
            Action::CodeBlock(lang) => code_block(text, start, end, lang),
            Action::Table => return None,
            Action::Link => link(text, start, end),
            Action::Rule => rule(text, start, end),
            Action::Admonition(kind) => admonition(text, start, end, kind),
        })
    }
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

    #[test]
    fn code_block_wraps_lines() {
        assert_eq!(shown(&code_block("ls -l", 0, 5, "bash")), "```bash\n[]ls -l\n```");
        assert_eq!(code_block("a\nls\nb", 2, 4, "sh").text, "a\n```sh\nls\n```\nb");
    }

    #[test]
    fn plain_code_block() {
        assert_eq!(shown(&code_block("", 0, 0, "")), "```\n[]\n```");
        // Below a line with text.
        assert_eq!(shown(&code_block("text", 4, 4, "sql")), "text\n```sql\n[]\n```");
    }

    #[test]
    fn link_selects_url() {
        let e = link("see docs now", 4, 8);
        assert_eq!(e.text, "see [docs](url) now");
        assert_eq!((e.start, e.end), (11, 14));
    }

    #[test]
    fn link_without_selection_selects_text() {
        let e = link("go ", 3, 3);
        assert_eq!(e.text, "go [text](url)");
        assert_eq!((e.start, e.end), (4, 8));
    }

    #[test]
    fn rule_on_its_own_line() {
        let e = rule("text", 4, 4);
        assert_eq!(e.text, "text\n\n---\n");
        assert_eq!((e.start, e.end), (10, 10));
        assert_eq!(rule("a\nb", 0, 0).text, "a\n\n---\n\nb");
        assert_eq!(rule("", 0, 0).text, "---\n");
    }

    #[test]
    fn admonition_indents_the_selection() {
        assert_eq!(admonition("Back up first.", 0, 14, "warning").text, "!!! warning \"Warning\"\n    Back up first.");
        assert_eq!(admonition("a\n\nb", 0, 4, "tip").text, "!!! tip \"Tip\"\n    a\n\n    b");
    }

    #[test]
    fn empty_admonition() {
        assert_eq!(shown(&admonition("", 0, 0, "note")), "!!! note \"Note\"\n    []");
        assert_eq!(shown(&admonition("text", 2, 2, "bug")), "text\n!!! bug \"Bug\"\n    []");
    }

    #[test]
    fn actions_name_their_choices() {
        assert_eq!(Action::Admonition("warning").name(), "Admonition warning");
        assert_eq!(Action::CodeBlock("").name(), "Code block plain");
        assert_eq!(Action::Heading(0).name(), "Normal text");
        assert_eq!(Action::Heading(3).name(), "Heading 3");
        assert_eq!(Action::Bold.key(), Some("Ctrl+B"));
        assert_eq!(Action::Rule.apply("text", 4, 4).unwrap().text, "text\n\n---\n");
        assert!(Action::Table.apply("", 0, 0).is_none());
        assert_eq!(ADMONITIONS.len(), 12);
        assert_eq!(LANGUAGES.len(), 25);
    }

    #[test]
    fn horizontal_table() {
        let e = table("", 0, Layout::Horizontal, 3, 2);
        assert_eq!(e.text, "| Column 1 | Column 2 | Column 3 |\n|---|---|---|\n|  |  |  |\n|  |  |  |\n");
        assert_eq!(shown(&e).lines().next().unwrap(), "| [Column 1] | Column 2 | Column 3 |");
    }

    #[test]
    fn table_on_lines_of_its_own() {
        let e = table("text", 4, Layout::Horizontal, 1, 1);
        assert_eq!(e.text, "text\n\n| Column 1 |\n|---|\n|  |\n");
    }

    #[test]
    fn vertical_table() {
        let e = table("", 0, Layout::Vertical, 3, 2);
        assert_eq!(e.text, "|  |  |  |\n|---|---|---|\n| **Row 1** |  |  |\n| **Row 2** |  |  |\n");
        assert_eq!(shown(&e).lines().nth(2).unwrap(), "| **[Row 1]** |  |  |");
    }
}

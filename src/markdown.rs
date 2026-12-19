//! Turns Markdown into simple blocks the preview can draw.

use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub text: String,
    pub strong: bool,
    pub italic: bool,
    pub code: bool,
    pub strike: bool,
    pub link: Option<String>,
    /// Alt text of an image, whose file is `link`.
    pub image: bool,
}

/// Check box of a task list item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Task {
    pub done: bool,
    /// Source byte of its `[`.
    pub at: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(u8, Vec<Span>),
    Paragraph(Vec<Span>),
    Code { lang: String, text: String },
    /// `task` is set for `- [ ]` and `- [x]` items.
    Item { depth: usize, marker: String, task: Option<Task>, spans: Vec<Span> },
    Quote(Vec<Span>),
    /// Rows of cells, the header row first. A cell holds its spans.
    Table(Vec<Vec<Vec<Span>>>),
    Rule,
    /// A KB4IT `!!! kind "title"` box. No title for `""`. `depth` is that of the list item it sits in.
    Admonition { kind: String, title: Option<String>, depth: usize, body: Vec<(Block, Range<usize>)> },
    /// YAML front matter as key and value pairs. A line that is not `key: value` has an empty key.
    Properties(Vec<(String, String)>),
}

#[derive(Default)]
struct Builder {
    out: Vec<(Block, Range<usize>)>,
    // Source range of the current event, and where the open block and item start.
    pos: Range<usize>,
    start: usize,
    item_start: usize,
    // Headings, code blocks and table rows can sit inside items and quotes, so they keep their own start.
    inner_start: usize,
    spans: Vec<Span>,
    strong: usize,
    strike: usize,
    italic: usize,
    link: Option<String>,
    lists: Vec<Option<u64>>,
    // Depth and marker. The marker is empty once the item's first text is out.
    item: Option<(usize, String)>,
    // Items that hold the open quotes.
    outer: Vec<Option<(usize, String)>>,
    quote: usize,
    code: Option<(String, String)>,
    // Rows of the open table.
    table: Option<Vec<Vec<Vec<Span>>>>,
    // Check box of the open item.
    task: Option<Task>,
    // Text of the open front matter.
    meta: Option<String>,
    // Spans before the open image, to give an image without alt text a span of its own.
    image: Option<usize>,
}

impl Builder {
    fn push_text(&mut self, text: &str, code: bool) {
        self.spans.push(Span {
            text: text.to_string(),
            strong: self.strong > 0,
            italic: self.italic > 0,
            code,
            strike: self.strike > 0,
            link: self.link.clone(),
            image: self.image.is_some(),
        });
    }

    fn take_spans(&mut self) -> Vec<Span> {
        std::mem::take(&mut self.spans)
    }

    /// Adds a block that started at `start` and ends where the current event ends.
    fn emit(&mut self, block: Block, start: usize) {
        self.out.push((block, start..self.pos.end));
    }

    /// Emits the pending list item, if any, ending at `end`.
    fn flush_item(&mut self, end: usize) {
        if let Some((depth, marker)) = self.item.take() {
            let spans = self.take_spans();
            let task = self.task.take().filter(|_| !marker.is_empty());
            if !marker.is_empty() || !spans.is_empty() {
                self.out.push((Block::Item { depth, marker, task, spans }, self.item_start..end));
            }
        }
    }

    /// Emits the text so far of the open item or quote, because another block starts inside it.
    fn break_text(&mut self) {
        let at = self.pos.start;
        if let Some((depth, _)) = self.item {
            self.flush_item(at);
            self.item = Some((depth, String::new()));
            self.item_start = at;
        } else if self.quote > 0 {
            self.flush_quote(at);
            self.start = at;
        }
    }

    fn flush_quote(&mut self, end: usize) {
        let spans = self.take_spans();
        if !spans.is_empty() {
            self.out.push((Block::Quote(spans), self.start..end));
        }
    }

    fn start(&mut self, tag: Tag) {
        let top = self.item.is_none() && self.quote == 0;
        match tag {
            Tag::Heading { .. } | Tag::CodeBlock(_) | Tag::Table(_) => {
                self.break_text();
                self.inner_start = self.pos.start;
            }
            Tag::Paragraph if top => self.start = self.pos.start,
            Tag::Paragraph if self.item.as_ref().is_some_and(|(_, m)| m.is_empty()) || !self.spans.is_empty() => {
                if self.item.is_some() {
                    self.break_text();
                } else {
                    // An empty line between two paragraphs of a quote.
                    self.push_text("\n", false);
                    self.push_text("\n", false);
                }
            }
            _ => {}
        }
        match tag {
            Tag::Strong => self.strong += 1,
            Tag::Strikethrough => self.strike += 1,
            Tag::Emphasis => self.italic += 1,
            Tag::Link { dest_url, .. } => self.link = Some(dest_url.to_string()),
            // An image is its alt text, marked as image, with its file as link.
            Tag::Image { dest_url, .. } => {
                self.link = Some(dest_url.to_string());
                self.image = Some(self.spans.len());
            }
            Tag::BlockQuote(_) => {
                self.break_text();
                self.outer.push(self.item.take());
                self.quote += 1;
                self.start = self.pos.start;
            }
            Tag::Table(_) => self.table = Some(Vec::new()),
            Tag::TableHead | Tag::TableRow => self.table.get_or_insert_default().push(Vec::new()),
            Tag::CodeBlock(kind) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.split_whitespace().next().unwrap_or("").to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang, String::new()));
            }
            Tag::List(start) => {
                self.break_text();
                self.item = None;
                self.lists.push(start);
            }
            Tag::Item => {
                self.flush_item(self.pos.start);
                self.item_start = self.pos.start;
                let depth = self.lists.len().saturating_sub(1);
                let marker = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}.", *n - 1)
                    }
                    _ => "•".to_string(),
                };
                self.item = Some((depth, marker));
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Strong => self.strong = self.strong.saturating_sub(1),
            TagEnd::Strikethrough => self.strike = self.strike.saturating_sub(1),
            TagEnd::Emphasis => self.italic = self.italic.saturating_sub(1),
            TagEnd::Link => self.link = None,
            TagEnd::Image => {
                if self.image.is_some_and(|before| before == self.spans.len()) {
                    self.push_text("", false);
                }
                self.image = None;
                self.link = None;
            }
            TagEnd::Heading(level) => {
                let spans = self.take_spans();
                self.emit(Block::Heading(heading_level(level), spans), self.inner_start);
            }
            TagEnd::Paragraph if self.item.is_none() && self.quote == 0 => {
                let spans = self.take_spans();
                self.emit(Block::Paragraph(spans), self.start);
            }
            TagEnd::BlockQuote(_) => {
                self.flush_quote(self.pos.end);
                self.quote = self.quote.saturating_sub(1);
                self.item = self.outer.pop().flatten();
                self.start = self.pos.end;
                self.item_start = self.pos.end;
            }
            TagEnd::CodeBlock => {
                if let Some((lang, text)) = self.code.take() {
                    let text = text.strip_suffix('\n').unwrap_or(&text).to_string();
                    self.emit(Block::Code { lang, text }, self.inner_start);
                }
            }
            TagEnd::Item => self.flush_item(self.pos.end),
            TagEnd::List(_) => {
                self.flush_item(self.pos.end);
                self.lists.pop();
            }
            TagEnd::TableCell => {
                let cell = self.take_spans();
                if let Some(row) = self.table.as_mut().and_then(|t| t.last_mut()) {
                    row.push(cell);
                }
            }
            TagEnd::Table => {
                if let Some(rows) = self.table.take() {
                    self.emit(Block::Table(rows), self.inner_start);
                }
            }
            _ => {}
        }
    }
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[cfg(test)]
fn blocks(markdown: &str) -> Vec<Block> {
    parse(markdown).into_iter().map(|(b, _)| b).collect()
}

/// Index of the block that shows this byte of the source: the last one that starts before it.
pub fn block_at(blocks: &[(Block, Range<usize>)], byte: usize) -> Option<usize> {
    let inside = blocks.iter().rposition(|(_, r)| r.contains(&byte));
    inside.or_else(|| blocks.iter().rposition(|(_, r)| r.start <= byte)).or(if blocks.is_empty() { None } else { Some(0) })
}

/// Key and value pairs of a front matter.
pub type Pairs = Vec<(String, String)>;

/// The front matter's key and value pairs and its bytes, from the first `---` to the end of the last, as the preview reads it.
pub fn front_matter(text: &str) -> Option<(Pairs, Range<usize>)> {
    match parse(text).into_iter().next() {
        Some((Block::Properties(pairs), range)) => Some((pairs, range)),
        _ => None,
    }
}

/// Whether the note has text to read after its front matter.
pub fn has_body(text: &str) -> bool {
    parse(text).iter().any(|(b, _)| !matches!(b, Block::Properties(_)))
}

/// Blocks with the source range each one comes from.
pub fn parse(markdown: &str) -> Vec<(Block, Range<usize>)> {
    let found = admonitions(markdown);
    if found.is_empty() {
        return parse_plain(markdown);
    }
    // pulldown-cmark reads the note with each admonition blanked out, so byte offsets stay the same.
    let mut masked = markdown.as_bytes().to_vec();
    for a in &found {
        for b in &mut masked[a.range.clone()] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
    }
    let masked = String::from_utf8(masked).unwrap_or_default();
    let mut out = parse_plain(&masked);
    for a in found {
        let at = out.iter().position(|(_, r)| r.start >= a.range.start).unwrap_or(out.len());
        let mut body = parse(&a.body);
        shift(&mut body, &a.lines);
        let block = Block::Admonition { kind: a.kind, title: a.title, depth: a.depth, body };
        out.insert(at, (block, a.range));
    }
    out
}

/// An admonition found in the source: its bytes, type, title and body with the indent removed.
struct Found {
    range: Range<usize>,
    kind: String,
    title: Option<String>,
    depth: usize,
    body: String,
    /// Where each body line starts, in the body and in the source.
    lines: Vec<(usize, usize)>,
}

/// Moves the ranges and task boxes of blocks parsed from a body to where they are in the source.
fn shift(blocks: &mut [(Block, Range<usize>)], lines: &[(usize, usize)]) {
    let to_source = |at: usize| {
        let i = lines.partition_point(|&(body, _)| body <= at).saturating_sub(1);
        lines.get(i).map_or(at, |&(body, source)| source + (at - body))
    };
    for (block, range) in blocks {
        *range = to_source(range.start)..to_source(range.end);
        match block {
            Block::Item { task: Some(task), .. } => task.at = to_source(task.at),
            Block::Admonition { body, .. } => shift(body, lines),
            _ => {}
        }
    }
}

/// Whether a line, after its indent, starts with a list marker.
fn is_item(rest: &str) -> bool {
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    (rest.starts_with(['-', '*', '+']) && rest[1..].starts_with(' '))
        || ((1..=9).contains(&digits) && rest[digits..].starts_with(['.', ')']) && rest[digits + 1..].starts_with(' '))
}

/// Width of the leading spaces and tabs of a line; a tab counts as four.
fn indent_width(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ' || *c == '\t').map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// The line without its first `width` columns of indent.
fn strip_indent(line: &str, width: usize) -> &str {
    let mut cols = 0;
    for (i, c) in line.char_indices() {
        if cols >= width || (c != ' ' && c != '\t') {
            return &line[i..];
        }
        cols += if c == '\t' { 4 } else { 1 };
    }
    ""
}

/// Type and title of a `!!! type "title"` line, as python-markdown reads it. None if it is not one.
pub(crate) fn admonition_head(line: &str) -> Option<(String, Option<String>)> {
    let rest = line.strip_prefix("!!!")?;
    let rest = rest.strip_prefix(' ').unwrap_or(rest).trim_end();
    let (words, title) = match rest.find('"') {
        Some(q) => {
            let quoted = &rest[q + 1..];
            let close = quoted.find('"')?;
            if !quoted[close + 1..].trim().is_empty() {
                return None;
            }
            (&rest[..q], Some(quoted[..close].to_string()))
        }
        None => (rest, None),
    };
    let word = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
    let words: Vec<&str> = words.split(' ').filter(|w| !w.is_empty()).collect();
    if words.is_empty() || !words.iter().all(|w| word(w)) || rest.starts_with(' ') {
        return None;
    }
    let kind = words[0].to_lowercase();
    let title = match title {
        Some(t) if t.is_empty() => None,
        Some(t) => Some(t),
        None => {
            let mut c = kind.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect())
        }
    };
    Some((kind, title))
}

/// The admonitions of a text at the top level, outside fenced code.
fn admonitions(text: &str) -> Vec<Found> {
    let mut lines = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        lines.push((at, line.trim_end_matches(['\n', '\r'])));
        at += line.len();
    }
    let mut found = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut i = 0;
    while i < lines.len() {
        let (start, line) = lines[i];
        i += 1;
        let width = indent_width(line);
        let rest = line.trim_start_matches([' ', '\t']);
        let run = |c: char| rest.chars().take_while(|&x| x == c).count();
        // Lines inside fenced code are never admonitions.
        match fence {
            Some((c, n)) if run(c) >= n && rest.trim_start_matches(c).trim().is_empty() => {
                fence = None;
                continue;
            }
            Some(_) => continue,
            None if run('`') >= 3 => {
                fence = Some(('`', run('`')));
                continue;
            }
            None if run('~') >= 3 => {
                fence = Some(('~', run('~')));
                continue;
            }
            None => {}
        }
        let Some((kind, title)) = admonition_head(rest) else { continue };
        // Indented, it belongs to the list items above it, one level each; else it is not one.
        let mut depth = 0;
        let mut under = width;
        for &(_, above) in lines[..i - 1].iter().rev() {
            let w = indent_width(above);
            if above.trim().is_empty() || w >= under {
                continue;
            }
            if !is_item(above.trim_start_matches([' ', '\t'])) {
                break;
            }
            depth += 1;
            under = w;
            if w == 0 {
                break;
            }
        }
        if width > 3 && depth == 0 {
            continue;
        }
        // The body: following lines that are blank or indented four more, without trailing blank lines.
        let mut last = i;
        let mut j = i;
        while j < lines.len() && (lines[j].1.trim().is_empty() || indent_width(lines[j].1) >= width + 4) {
            if !lines[j].1.trim().is_empty() {
                last = j + 1;
            }
            j += 1;
        }
        let mut body = String::new();
        let mut map = Vec::new();
        for (k, &(at, l)) in lines[i..last].iter().enumerate() {
            let kept = strip_indent(l, width + 4);
            if k > 0 {
                body.push('\n');
            }
            map.push((body.len(), at + (l.len() - kept.len())));
            body.push_str(kept);
        }
        let end = if last > i { lines[last - 1].0 + lines[last - 1].1.len() } else { start + line.len() };
        found.push(Found { range: start..end, kind, title, depth, body, lines: map });
        i = last;
    }
    found
}

/// Blocks of Markdown with no admonitions, with the source range each one comes from.
fn parse_plain(markdown: &str) -> Vec<(Block, Range<usize>)> {
    let mut b = Builder::default();
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    for (event, range) in Parser::new_ext(markdown, options).into_offset_iter() {
        b.pos = range;
        match event {
            Event::Start(Tag::MetadataBlock(_)) => b.meta = Some(String::new()),
            Event::End(TagEnd::MetadataBlock(_)) => {
                let text = b.meta.take().unwrap_or_default();
                b.emit(Block::Properties(properties(&text)), b.pos.start);
            }
            Event::Start(tag) => b.start(tag),
            Event::End(tag) => b.end(tag),
            Event::Text(t) => match (&mut b.meta, &mut b.code) {
                (Some(meta), _) => meta.push_str(&t),
                (None, Some((_, code))) => code.push_str(&t),
                (None, None) => b.push_text(&t, false),
            },
            Event::Code(t) => b.push_text(&t, true),
            Event::SoftBreak | Event::HardBreak => b.push_text("\n", false),
            Event::Rule => {
                b.break_text();
                b.emit(Block::Rule, b.pos.start);
            }
            Event::Html(t) | Event::InlineHtml(t) => b.push_text(&t, false),
            Event::TaskListMarker(done) if b.item.is_some() => b.task = Some(Task { done, at: b.pos.start }),
            _ => {}
        }
    }
    b.flush_item(markdown.len());
    b.out
}

/// Splits front matter into `key: value` pairs, one per line. No YAML parsing: other lines keep their text with no key.
fn properties(text: &str) -> Vec<(String, String)> {
    let pair = |line: &str| {
        let (key, value) = line.split_once(':')?;
        let simple = !key.is_empty() && !key.starts_with([' ', '\t', '-', '#']) && !key.contains(['"', '\'']);
        simple.then(|| (key.trim().to_string(), value.trim().to_string()))
    };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| pair(l).unwrap_or_else(|| (String::new(), l.trim().to_string())))
        .collect()
}

/// Headings of the note, for the outline: level, plain text and source byte where each starts.
pub fn outline(markdown: &str) -> Vec<(u8, String, usize)> {
    parse(markdown)
        .into_iter()
        .filter_map(|(block, range)| match block {
            Block::Heading(level, spans) => Some((level, spans.iter().map(|s| s.text.as_str()).collect(), range.start)),
            _ => None,
        })
        .collect()
}

/// Ticks or clears the check box whose `[` is at `at`. False if there is none there.
pub fn toggle_task(text: &mut String, at: usize) -> bool {
    let new = match text.get(at..at + 3) {
        Some("[ ]") => "[x]",
        Some("[x]" | "[X]") => "[ ]",
        _ => return false,
    };
    text.replace_range(at..at + 3, new);
    true
}

/// A task list box of a note: ticked or not, the source byte of its `[`, and the text after it.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskLine {
    pub done: bool,
    pub at: usize,
    pub text: String,
}

/// Task list boxes of the note, outside code blocks, in order.
pub fn task_lines(text: &str) -> Vec<TaskLine> {
    let (mut found, mut fence, mut start) = (Vec::new(), None::<String>, 0);
    for line in text.split_inclusive('\n') {
        let line_start = start;
        start += line.len();
        let line = line.trim_end_matches(['\n', '\r']);
        let t = line.trim_start();
        let run: String = t.chars().take_while(|c| *c == '`' || *c == '~').collect();
        if run.len() >= 3 {
            match &fence {
                Some(open) if run.starts_with(open.as_str()) && t[run.len()..].trim().is_empty() => fence = None,
                None => fence = Some(run),
                _ => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let item = t.strip_prefix(['-', '*', '+']).or_else(|| {
            let digits = t.find(|c: char| !c.is_ascii_digit()).filter(|n| *n > 0)?;
            t[digits..].strip_prefix(['.', ')'])
        });
        let Some(rest) = item.and_then(|r| r.strip_prefix([' ', '\t'])) else { continue };
        let rest = rest.trim_start();
        let after = |r: &str| r.is_empty() || r.starts_with([' ', '\t']);
        let done = match rest.get(..3) {
            Some("[ ]") => false,
            Some("[x]" | "[X]") => true,
            _ => continue,
        };
        if !after(&rest[3..]) {
            continue;
        }
        let at = line_start + (line.len() - rest.len());
        found.push(TaskLine { done, at, text: rest[3..].trim().to_string() });
    }
    found
}

/// Ticked and total task list boxes in the note, outside code blocks.
pub fn task_count(text: &str) -> (usize, usize) {
    let lines = task_lines(text);
    (lines.iter().filter(|t| t.done).count(), lines.len())
}

#[cfg(test)]
mod task_line_tests {
    use super::*;

    #[test]
    fn task_lines_give_box_position_and_text() {
        let text = "# T\n- [ ] drain web01\n  - [x] done one\n```\n- [ ] in code\n```\n1. [ ]  patch db01 \n- [ ]x not a box\n";
        let lines = task_lines(text);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_eq!((lines[0].done, lines[0].text.as_str()), (false, "drain web01"));
        assert_eq!(&text[lines[0].at..lines[0].at + 3], "[ ]");
        assert_eq!((lines[1].done, &text[lines[1].at..lines[1].at + 3]), (true, "[x]"));
        assert_eq!((lines[2].text.as_str(), &text[lines[2].at..lines[2].at + 3]), ("patch db01", "[ ]"));
    }
}

/// What the Copy button of a code block copies. In a `console` block, only the
/// commands after a `$ ` or `# ` prompt, with the prompt taken off; otherwise all.
pub fn code_to_copy(lang: &str, text: &str) -> String {
    if !matches!(lang, "console" | "shell-session" | "terminal") {
        return text.to_string();
    }
    let mut commands = Vec::new();
    let mut continued = false;
    for line in text.lines() {
        if continued {
            commands.push(line);
        } else if let Some(cmd) = line.strip_prefix("$ ").or_else(|| line.strip_prefix("# ")) {
            commands.push(cmd);
        } else {
            continue;
        }
        // A trailing backslash carries the command to the next line.
        continued = line.ends_with('\\');
    }
    if commands.is_empty() { text.to_string() } else { commands.join("\n") }
}

/// Text the preview shows for a block, list marker included.
fn shown(block: &Block) -> String {
    let join = |spans: &[Span]| spans.iter().map(|s| s.text.as_str()).collect::<String>();
    match block {
        Block::Heading(_, spans) | Block::Paragraph(spans) | Block::Quote(spans) => join(spans),
        Block::Item { marker, spans, .. } => format!("{marker}{}", join(spans)),
        Block::Code { text, .. } => text.clone(),
        Block::Table(rows) => {
            let row = |cells: &Vec<Vec<Span>>| cells.iter().map(|c| join(c)).collect::<Vec<_>>().join(" ");
            rows.iter().map(row).collect::<Vec<_>>().join("\n")
        }
        Block::Rule => String::new(),
        Block::Admonition { title, body, .. } => {
            let inner = body.iter().map(|(b, _)| shown(b)).collect::<Vec<_>>().join("\n");
            // The preview shows the title in upper case.
            format!("{}\n{inner}", title.as_deref().unwrap_or_default().to_uppercase())
        }
        Block::Properties(pairs) => pairs.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join("\n"),
    }
}

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Markdown source for text copied from the preview.
///
/// Plain words inside one block stay as they are. Otherwise the source of every
/// block the selection touches is returned, so links and markup are kept.
pub fn copy_source(markdown: &str, copied: &str) -> String {
    let lines: Vec<String> = copied.lines().map(squash).filter(|l| !l.is_empty()).collect();
    let (Some(head), Some(tail)) = (lines.first(), lines.last()) else {
        return copied.to_string();
    };
    let parsed = parse(markdown);
    let texts: Vec<String> = parsed.iter().map(|(b, _)| squash(&shown(b))).collect();
    let Some(first) = texts.iter().position(|t| t.contains(head.as_str())) else {
        return copied.to_string();
    };
    let Some(last) = (first..texts.len()).find(|&i| texts[i].contains(tail.as_str())) else {
        return copied.to_string();
    };
    let (block, range) = &parsed[first];
    if first == last {
        let wanted = copied.trim();
        let has_link = |spans: &[Span]| {
            spans.iter().any(|s| s.link.is_some() && (wanted.contains(&s.text) || s.text.contains(wanted)))
        };
        let keep = match block {
            Block::Code { .. } | Block::Properties(_) => true,
            Block::Heading(_, spans) | Block::Paragraph(spans) | Block::Quote(spans) | Block::Item { spans, .. } => {
                markdown[range.clone()].contains(wanted) && !has_link(spans)
            }
            Block::Table(rows) => {
                let links = rows.iter().flatten().any(|c| has_link(c));
                markdown[range.clone()].contains(wanted) && !links
            }
            // As in a table; a link anywhere in the box keeps its source.
            Block::Admonition { .. } => markdown[range.clone()].contains(wanted) && !markdown[range.clone()].contains("]("),
            Block::Rule => false,
        };
        if keep {
            return copied.to_string();
        }
    }
    markdown[range.start..parsed[last].1.end].trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: &str) -> Span {
        Span { text: s.into(), ..Span::default() }
    }

    #[test]
    fn outline_lists_headings_with_level_and_start() {
        let text = "---\ntitle: x\n---\n# Disk **full**\n\ntext\n\n```\n# not a heading\n```\n\n## Fix\n";
        let o = outline(text);
        assert_eq!(o, vec![(1, "Disk full".to_string(), text.find("# Disk").unwrap()), (2, "Fix".to_string(), text.find("## Fix").unwrap())]);
    }

    #[test]
    fn outline_of_text_without_headings_is_empty() {
        assert!(outline("just text\n\n- item\n").is_empty());
    }

    #[test]
    fn heading_and_paragraph() {
        let b = blocks("# Disk full\n\nCheck **db01** now.");
        assert_eq!(b[0], Block::Heading(1, vec![plain("Disk full")]));
        assert_eq!(
            b[1],
            Block::Paragraph(vec![
                plain("Check "),
                Span { text: "db01".into(), strong: true, ..Span::default() },
                plain(" now."),
            ])
        );
    }

    #[test]
    fn fenced_code_keeps_text_and_language() {
        let b = blocks("```bash\ndf -h /var\ndu -sh *\n```");
        assert_eq!(b, [Block::Code { lang: "bash".into(), text: "df -h /var\ndu -sh *".into() }]);
    }

    #[test]
    fn inline_code_and_emphasis() {
        let b = blocks("Run `uptime` *first*");
        assert_eq!(
            b[0],
            Block::Paragraph(vec![
                plain("Run "),
                Span { text: "uptime".into(), code: true, ..Span::default() },
                plain(" "),
                Span { text: "first".into(), italic: true, ..Span::default() },
            ])
        );
    }

    #[test]
    fn bullet_and_numbered_lists() {
        let b = blocks("- one\n- two\n  - nested\n\n3. three");
        assert_eq!(b[0], Block::Item { depth: 0, marker: "•".into(), task: None, spans: vec![plain("one")] });
        assert_eq!(b[1], Block::Item { depth: 0, marker: "•".into(), task: None, spans: vec![plain("two")] });
        assert_eq!(b[2], Block::Item { depth: 1, marker: "•".into(), task: None, spans: vec![plain("nested")] });
        assert_eq!(b[3], Block::Item { depth: 0, marker: "3.".into(), task: None, spans: vec![plain("three")] });
    }

    #[test]
    fn task_lists_keep_their_box() {
        let text = "- [ ] stop nginx\n- [x] backup\n  - [X] nested\n- plain\n";
        let b = blocks(text);
        let task = |b: &Block| match b {
            Block::Item { task, .. } => *task,
            _ => panic!("{b:?}"),
        };
        assert_eq!(task(&b[0]), Some(Task { done: false, at: 2 }));
        assert_eq!(task(&b[1]), Some(Task { done: true, at: 19 }));
        assert_eq!(task(&b[2]).map(|t| t.done), Some(true));
        assert_eq!(task(&b[3]), None);
        assert_eq!(&text[19..22], "[x]");
        let Block::Item { spans, .. } = &b[0] else { panic!() };
        assert_eq!(spans, &vec![plain("stop nginx")]);
    }

    #[test]
    fn task_count_skips_code_and_plain_brackets() {
        let text = "- [ ] a\n- [x] b\n* [X] c\n1. [ ] d\n- [ ]x not a box\n[ ] no list\n```\n- [ ] in code\n```\n  - [x] nested\n";
        assert_eq!(task_count(text), (3, 5));
        assert_eq!(task_count("no tasks"), (0, 0));
        // An unclosed fence hides the rest, as in the preview.
        assert_eq!(task_count("~~~\n- [ ] x\n"), (0, 0));
    }

    #[test]
    fn console_blocks_copy_only_commands() {
        let text = "$ df -h /\nFilesystem Size\n/dev/sda2 92G\n# systemctl restart \\\n    nginx\nok";
        assert_eq!(code_to_copy("console", text), "df -h /\nsystemctl restart \\\n    nginx");
        assert_eq!(code_to_copy("bash", text), text);
        assert_eq!(code_to_copy("console", "no prompt here"), "no prompt here");
    }

    #[test]
    fn toggle_task_flips_only_a_box() {
        let mut text = "- [ ] a\n- [X] b\n".to_string();
        assert!(toggle_task(&mut text, 2));
        assert_eq!(text, "- [x] a\n- [X] b\n");
        assert!(toggle_task(&mut text, 10));
        assert_eq!(text, "- [x] a\n- [ ] b\n");
        assert!(!toggle_task(&mut text, 0));
        assert!(!toggle_task(&mut text, 100));
        assert_eq!(text, "- [x] a\n- [ ] b\n");
    }

    #[test]
    fn link_keeps_url() {
        let b = blocks("[docs](https://example.org)");
        let Block::Paragraph(spans) = &b[0] else { panic!("{b:?}") };
        assert_eq!(spans[0].link.as_deref(), Some("https://example.org"));
        assert_eq!(spans[0].text, "docs");
    }

    #[test]
    fn image_is_a_link_to_its_file() {
        let b = blocks("![error.png](.attachments/error.png)");
        let Block::Paragraph(spans) = &b[0] else { panic!("{b:?}") };
        assert_eq!(spans[0].link.as_deref(), Some(".attachments/error.png"));
        assert_eq!(spans[0].text, "error.png");
        assert!(spans[0].image);
    }

    #[test]
    fn image_without_alt_text_keeps_a_span() {
        let b = blocks("See ![](resources/images/a.png) and [docs](x.md)");
        let Block::Paragraph(spans) = &b[0] else { panic!("{b:?}") };
        assert_eq!((spans[1].text.as_str(), spans[1].image), ("", true));
        assert_eq!(spans[1].link.as_deref(), Some("resources/images/a.png"));
        assert!(!spans[3].image, "{spans:?}");
    }

    #[test]
    fn rule_and_quote() {
        let b = blocks("> careful\n\n---");
        assert_eq!(b, [Block::Quote(vec![plain("careful")]), Block::Rule]);
    }

    #[test]
    fn copy_of_link_paragraph_gives_markdown() {
        let md = "See [docs](https://x.org) now.";
        assert_eq!(copy_source(md, "See docs now."), md);
        assert_eq!(copy_source(md, "docs"), md);
    }

    #[test]
    fn copy_of_plain_words_is_unchanged() {
        assert_eq!(copy_source("Check **db01** now.", "db01"), "db01");
    }

    #[test]
    fn copy_across_blocks_gives_their_source() {
        let md = "# Disk\n\nRun:\n\n```bash\ndf -h\n```\n\nDone.";
        assert_eq!(copy_source(md, "Disk\n\nRun:\n\ndf -h"), "# Disk\n\nRun:\n\n```bash\ndf -h\n```");
    }

    #[test]
    fn copy_of_list_items_keeps_markers_and_links() {
        let md = "- one\n- [two](http://t)\n- three";
        assert_eq!(copy_source(md, "• one\n• two"), "- one\n- [two](http://t)");
    }

    #[test]
    fn nested_code_and_heading_start_at_their_own_line() {
        let md = "Intro\n\n- step:\n\n  ```\n  df -h\n  ```\n\nDone [x](y).";
        assert!(copy_source(md, "df -h\nDone x.").starts_with("```"));
        let md = "Intro\n\n- # Title\n\nDone [x](y).";
        assert_eq!(copy_source(md, "Title\nDone x."), "# Title\n\nDone [x](y).");
    }

    #[test]
    fn copy_inside_code_block_is_unchanged() {
        assert_eq!(copy_source("```\na *b* c\n```", "*b*"), "*b*");
    }

    #[test]
    fn copy_of_unknown_text_is_unchanged() {
        assert_eq!(copy_source("hello", "something else"), "something else");
    }

    #[test]
    fn soft_break_becomes_newline() {
        let b = blocks("line one\nline two");
        assert_eq!(b[0], Block::Paragraph(vec![plain("line one"), plain("\n"), plain("line two")]));
    }

    /// Blocks as short text, to check their order.
    fn order(md: &str) -> Vec<String> {
        blocks(md)
            .iter()
            .map(|b| match b {
                Block::Heading(..) => format!("H {}", shown(b)),
                Block::Paragraph(_) => format!("P {}", shown(b)),
                Block::Code { .. } => format!("C {}", shown(b)),
                Block::Item { .. } => format!("I {}", shown(b)),
                Block::Quote(_) => format!("Q {}", shown(b)),
                Block::Table(_) => format!("T {}", shown(b)),
                Block::Rule => "R".into(),
                Block::Admonition { kind, .. } => format!("A {kind}"),
                Block::Properties(_) => format!("M {}", shown(b)),
            })
            .collect()
    }

    #[test]
    fn code_in_a_list_item_comes_after_its_text() {
        let md = "1. Run this:\n\n   ```bash\n   df -h\n   ```\n\n   Then check.\n2. Next";
        assert_eq!(order(md), ["I 1.Run this:", "C df -h", "I Then check.", "I 2.Next"]);
        assert_eq!(order("- ```\n  df\n  ```"), ["I •", "C df"]);
    }

    #[test]
    fn paragraphs_in_an_item_stay_apart() {
        assert_eq!(order("- one\n\n  two\n- three"), ["I •one", "I two", "I •three"]);
    }

    #[test]
    fn blocks_in_a_quote_keep_their_order() {
        assert_eq!(order("> Run:\n>\n> ```\n> df\n> ```\n>\n> Done"), ["Q Run:", "C df", "Q Done"]);
        assert_eq!(order("> Steps\n> - a\n> - b"), ["Q Steps", "I •a", "I •b"]);
        assert_eq!(order("> first\n>\n> second"), ["Q first\n\nsecond"]);
    }

    #[test]
    fn quote_and_table_in_an_item_keep_their_order() {
        assert_eq!(order("- text\n\n  > careful\n\n  more"), ["I •text", "Q careful", "I more"]);
        assert_eq!(order("- hosts\n\n  | a | b |\n  |---|---|\n  | 1 | 2 |"), ["I •hosts", "T a b\n1 2"]);
    }

    #[test]
    fn table_keeps_header_rows_and_cells() {
        let md = "| Host | **Disk** |\n|---|---|\n| db01 | `90%` |\n| web01 | 40% |";
        let b = blocks(md);
        let Block::Table(rows) = &b[0] else { panic!("{b:?}") };
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], [vec![plain("Host")], vec![Span { text: "Disk".into(), strong: true, ..Span::default() }]]);
        assert_eq!(rows[1][1], [Span { text: "90%".into(), code: true, ..Span::default() }]);
        assert_eq!(rows[2], [vec![plain("web01")], vec![plain("40%")]]);
        assert_eq!(parse(md)[0].1, 0..md.len());
    }

    #[test]
    fn empty_table_cell_has_no_spans() {
        let b = blocks("| a | b |\n|---|---|\n| 1 |   |");
        let Block::Table(rows) = &b[0] else { panic!("{b:?}") };
        assert_eq!(rows[1], [vec![plain("1")], vec![]]);
    }

    #[test]
    fn text_around_a_table_stays_apart() {
        assert_eq!(order("Disks:\n\n| a |\n|---|\n| 1 |\n\nDone."), ["P Disks:", "T a\n1", "P Done."]);
    }

    #[test]
    fn copy_of_table_cells_gives_the_table_source() {
        let md = "Intro\n\n| Host | Disk |\n|---|---|\n| [db01](http://d) | 90% |";
        assert_eq!(copy_source(md, "Host\tDisk\ndb01\t90%"), "| Host | Disk |\n|---|---|\n| [db01](http://d) | 90% |");
        assert_eq!(copy_source(md, "90%"), "90%");
    }

    #[test]
    fn copy_of_a_list_step_and_its_code_gives_both() {
        let md = "1. Run this:\n\n   ```bash\n   df -h\n   ```\n2. Next";
        assert_eq!(copy_source(md, "1. Run this:\ndf -h"), "1. Run this:\n\n   ```bash\n   df -h\n   ```");
    }

    #[test]
    fn block_at_finds_the_block_of_a_match() {
        let text = "# Title\n\n- one\n- two\n  - deep\n\n```\ncode\n```\n";
        let all = parse(text);
        let shown_at = |word: &str| shown(&all[block_at(&all, text.find(word).unwrap()).unwrap()].0);
        assert_eq!(shown_at("Title"), "Title");
        assert_eq!(shown_at("one"), "•one");
        assert_eq!(shown_at("two"), "•two");
        assert_eq!(shown_at("deep"), "•deep");
        assert_eq!(shown_at("code"), "code");
        assert_eq!(block_at(&[], 3), None);
    }

    #[test]
    fn front_matter_gives_pairs_and_range() {
        let md = "---\nAuthor: Tomás\nStatus: Completed\n---\n# Title\n";
        let (pairs, range) = front_matter(md).unwrap();
        assert_eq!(pairs, [("Author".to_string(), "Tomás".to_string()), ("Status".to_string(), "Completed".to_string())]);
        assert_eq!(&md[range], "---\nAuthor: Tomás\nStatus: Completed\n---");
        assert_eq!(front_matter("# Title\n"), None);
        assert_eq!(front_matter("---\nAuthor: Tomás\n\n# Title\n"), None);
    }

    #[test]
    fn body_is_text_after_the_front_matter() {
        assert!(!has_body(""));
        assert!(!has_body("  \n\n"));
        assert!(!has_body("---\nAuthor: Tomás\n---\n\n  \n"));
        assert!(has_body("---\nAuthor: Tomás\n---\n# Title\n"));
        assert!(has_body("df -h\n"));
        assert!(has_body("---\nAuthor: Tomás\n"), "a front matter without its closing line is text");
    }

    fn props(pairs: &[(&str, &str)]) -> Block {
        Block::Properties(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
    }

    #[test]
    fn front_matter_becomes_properties_not_a_heading() {
        let md = "---\nAuthor: Tomás\nTag: setup, git\n---\n# Title\n";
        let heading = Block::Heading(1, vec![plain("Title")]);
        assert_eq!(blocks(md), vec![props(&[("Author", "Tomás"), ("Tag", "setup, git")]), heading]);
        assert_eq!(&md[parse(md)[0].1.clone()], "---\nAuthor: Tomás\nTag: setup, git\n---");
    }

    #[test]
    fn front_matter_may_end_with_dots_and_keep_odd_lines() {
        let md = "---\ntitle: \"a: b\"\ntags:\n  - one\n...\n\ntext\n";
        assert_eq!(blocks(md)[0], props(&[("title", "\"a: b\""), ("tags", ""), ("", "- one")]));
    }

    #[test]
    fn rules_later_in_the_note_are_not_front_matter() {
        assert_eq!(blocks("text\n\n---\n\nmore\n")[1], Block::Rule);
    }

    #[test]
    fn strikethrough_span() {
        let spans = match &blocks("was ~~old~~ now")[0] {
            Block::Paragraph(spans) => spans.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(spans[1], Span { text: "old".into(), strike: true, ..Span::default() });
    }

    /// Type, title and body blocks of the admonition at `i`, or a panic.
    fn adm(blocks: &[Block], i: usize) -> (String, Option<String>, Vec<Block>) {
        match &blocks[i] {
            Block::Admonition { kind, title, body, .. } => (kind.clone(), title.clone(), body.iter().map(|(b, _)| b.clone()).collect()),
            other => panic!("not an admonition: {other:?}"),
        }
    }

    #[test]
    fn admonition_with_default_title() {
        let b = blocks("!!! note\n    Body.\n");
        assert_eq!(b.len(), 1);
        assert_eq!(adm(&b, 0), ("note".into(), Some("Note".into()), vec![Block::Paragraph(vec![plain("Body.")])]));
    }

    #[test]
    fn admonition_body_after_blank_line() {
        let b = blocks("!!! tip\n\n    Body.\n");
        assert_eq!(adm(&b, 0).2, vec![Block::Paragraph(vec![plain("Body.")])]);
    }

    #[test]
    fn admonition_ends_at_unindented_line() {
        let b = blocks("Before.\n\n!!! note\n    Body.\n\nAfter.\n");
        assert_eq!(b.len(), 3, "{b:?}");
        assert_eq!(b[0], Block::Paragraph(vec![plain("Before.")]));
        assert_eq!(adm(&b, 1).2, vec![Block::Paragraph(vec![plain("Body.")])]);
        assert_eq!(b[2], Block::Paragraph(vec![plain("After.")]));
        // The block covers its own lines only.
        let parsed = parse("Before.\n\n!!! note\n    Body.\n\nAfter.\n");
        assert_eq!(parsed[1].1, 9..27);
    }

    #[test]
    fn admonition_custom_title() {
        assert_eq!(adm(&blocks("!!! danger \"Do not run on prod\"\n    x\n"), 0).1, Some("Do not run on prod".into()));
    }

    #[test]
    fn admonition_empty_title() {
        assert_eq!(adm(&blocks("!!! note \"\"\n    x\n"), 0).1, None);
    }

    #[test]
    fn admonition_ignores_extra_classes() {
        let (kind, title, _) = adm(&blocks("!!! danger highlight \"Careful\"\n    x\n"), 0);
        assert_eq!((kind.as_str(), title.as_deref()), ("danger", Some("Careful")));
    }

    #[test]
    fn bare_bangs_stay_text() {
        assert_eq!(blocks("!!!\n"), vec![Block::Paragraph(vec![plain("!!!")])]);
        assert_eq!(blocks("!!! \"Title\"\n"), vec![Block::Paragraph(vec![plain("!!! \"Title\"")])]);
    }

    #[test]
    fn admonition_lines_in_code_stay_code() {
        let b = blocks("```\n!!! note\n    x\n```\n");
        assert!(matches!(&b[0], Block::Code { text, .. } if text == "!!! note\n    x"), "{b:?}");
    }

    #[test]
    fn admonition_body_is_markdown() {
        let md = "!!! note\n    - [ ] check backups\n\n    ```sh\n    df -h\n    ```\n";
        let parsed = parse(md);
        let Block::Admonition { body, .. } = &parsed[0].0 else { panic!("{parsed:?}") };
        assert!(matches!(&body[0].0, Block::Item { task: Some(_), .. }), "{body:?}");
        assert_eq!(body[1].0, Block::Code { lang: "sh".into(), text: "df -h".into() });
        // Ranges and task boxes point into the note itself.
        let Block::Item { task: Some(task), .. } = &body[0].0 else { unreachable!() };
        assert_eq!(&md[task.at..task.at + 3], "[ ]");
        assert_eq!(&md[body[1].1.clone()], "```sh\n    df -h\n    ```");
    }

    #[test]
    fn nested_admonition_ranges_point_into_the_note() {
        let md = "!!! note\n    !!! tip\n        - [x] done\n";
        let parsed = parse(md);
        let Block::Admonition { body, .. } = &parsed[0].0 else { panic!() };
        let Block::Admonition { kind, body: inner, .. } = &body[0].0 else { panic!("{body:?}") };
        assert_eq!(kind, "tip");
        let Block::Item { task: Some(task), .. } = &inner[0].0 else { panic!("{inner:?}") };
        assert_eq!(&md[task.at..task.at + 3], "[x]");
        assert_eq!(&md[body[0].1.clone()], "!!! tip\n        - [x] done");
    }

    #[test]
    fn admonition_inside_list_item() {
        let parsed = parse("- item\n    !!! note\n        Body.\n");
        assert!(matches!(&parsed[0].0, Block::Item { depth: 0, .. }), "{parsed:?}");
        let Block::Admonition { depth, body, .. } = &parsed[1].0 else { panic!("{parsed:?}") };
        assert_eq!(*depth, 1);
        assert_eq!(body[0].0, Block::Paragraph(vec![plain("Body.")]));
    }

    #[test]
    fn copy_source_of_admonition() {
        let md = "Before.\n\n!!! warning\n    Back up **first**.\n";
        // The preview shows the title in upper case.
        assert_eq!(copy_source(md, "Before.\nWARNING\nBack up first."), md.trim_end());
        assert_eq!(copy_source(md, "WARNING\nBack up first."), "!!! warning\n    Back up **first**.");
        // Plain words inside it stay as they are, as in a table.
        assert_eq!(copy_source(md, "Back up"), "Back up");
    }
}

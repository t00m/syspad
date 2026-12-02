//! Turns Markdown into simple blocks the preview can draw.

use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub text: String,
    pub strong: bool,
    pub italic: bool,
    pub code: bool,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(u8, Vec<Span>),
    Paragraph(Vec<Span>),
    Code { lang: String, text: String },
    Item { depth: usize, marker: String, spans: Vec<Span> },
    Quote(Vec<Span>),
    Rule,
}

#[derive(Default)]
struct Builder {
    out: Vec<(Block, Range<usize>)>,
    // Source range of the current event, and where the open block and item start.
    pos: Range<usize>,
    start: usize,
    item_start: usize,
    // Headings and code blocks can sit inside items and quotes, so they keep their own start.
    inner_start: usize,
    spans: Vec<Span>,
    strong: usize,
    italic: usize,
    link: Option<String>,
    lists: Vec<Option<u64>>,
    item: Option<(usize, String)>,
    quote: usize,
    code: Option<(String, String)>,
}

impl Builder {
    fn push_text(&mut self, text: &str, code: bool) {
        self.spans.push(Span {
            text: text.to_string(),
            strong: self.strong > 0,
            italic: self.italic > 0,
            code,
            link: self.link.clone(),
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
            self.out.push((Block::Item { depth, marker, spans }, self.item_start..end));
        }
    }

    fn start(&mut self, tag: Tag) {
        let top = self.item.is_none() && self.quote == 0;
        match tag {
            Tag::Heading { .. } | Tag::CodeBlock(_) => self.inner_start = self.pos.start,
            Tag::Paragraph | Tag::TableHead | Tag::TableRow if top => self.start = self.pos.start,
            Tag::BlockQuote(_) if self.quote == 0 => self.start = self.pos.start,
            _ => {}
        }
        match tag {
            Tag::Strong => self.strong += 1,
            Tag::Emphasis => self.italic += 1,
            Tag::Link { dest_url, .. } => self.link = Some(dest_url.to_string()),
            Tag::BlockQuote(_) => self.quote += 1,
            Tag::CodeBlock(kind) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.split_whitespace().next().unwrap_or("").to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang, String::new()));
            }
            Tag::List(start) => {
                self.flush_item(self.pos.start);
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
            TagEnd::Emphasis => self.italic = self.italic.saturating_sub(1),
            TagEnd::Link => self.link = None,
            TagEnd::Heading(level) => {
                let spans = self.take_spans();
                self.emit(Block::Heading(heading_level(level), spans), self.inner_start);
            }
            TagEnd::Paragraph if self.item.is_none() && self.quote == 0 => {
                let spans = self.take_spans();
                self.emit(Block::Paragraph(spans), self.start);
            }
            TagEnd::BlockQuote(_) => {
                self.quote = self.quote.saturating_sub(1);
                if self.quote == 0 {
                    let spans = self.take_spans();
                    self.emit(Block::Quote(spans), self.start);
                }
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
            TagEnd::TableCell => self.push_text(" | ", false),
            TagEnd::TableHead | TagEnd::TableRow => {
                let spans = self.take_spans();
                self.emit(Block::Paragraph(spans), self.start);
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

pub fn blocks(markdown: &str) -> Vec<Block> {
    parse(markdown).into_iter().map(|(b, _)| b).collect()
}

/// Blocks with the source range each one comes from.
fn parse(markdown: &str) -> Vec<(Block, Range<usize>)> {
    let mut b = Builder::default();
    for (event, range) in Parser::new_ext(markdown, Options::ENABLE_TABLES).into_offset_iter() {
        b.pos = range;
        match event {
            Event::Start(tag) => b.start(tag),
            Event::End(tag) => b.end(tag),
            Event::Text(t) => match &mut b.code {
                Some((_, code)) => code.push_str(&t),
                None => b.push_text(&t, false),
            },
            Event::Code(t) => b.push_text(&t, true),
            Event::SoftBreak | Event::HardBreak => b.push_text("\n", false),
            Event::Rule => b.emit(Block::Rule, b.pos.start),
            Event::Html(t) | Event::InlineHtml(t) => b.push_text(&t, false),
            _ => {}
        }
    }
    b.flush_item(markdown.len());
    b.out
}

/// Text the preview shows for a block, list marker included.
fn shown(block: &Block) -> String {
    let join = |spans: &[Span]| spans.iter().map(|s| s.text.as_str()).collect::<String>();
    match block {
        Block::Heading(_, spans) | Block::Paragraph(spans) | Block::Quote(spans) => join(spans),
        Block::Item { marker, spans, .. } => format!("{marker}{}", join(spans)),
        Block::Code { text, .. } => text.clone(),
        Block::Rule => String::new(),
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
            Block::Code { .. } => true,
            Block::Heading(_, spans) | Block::Paragraph(spans) | Block::Quote(spans) | Block::Item { spans, .. } => {
                markdown[range.clone()].contains(wanted) && !has_link(spans)
            }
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
        assert_eq!(b[0], Block::Item { depth: 0, marker: "•".into(), spans: vec![plain("one")] });
        assert_eq!(b[1], Block::Item { depth: 0, marker: "•".into(), spans: vec![plain("two")] });
        assert_eq!(b[2], Block::Item { depth: 1, marker: "•".into(), spans: vec![plain("nested")] });
        assert_eq!(b[3], Block::Item { depth: 0, marker: "3.".into(), spans: vec![plain("three")] });
    }

    #[test]
    fn link_keeps_url() {
        let b = blocks("[docs](https://example.org)");
        let Block::Paragraph(spans) = &b[0] else { panic!("{b:?}") };
        assert_eq!(spans[0].link.as_deref(), Some("https://example.org"));
        assert_eq!(spans[0].text, "docs");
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
}

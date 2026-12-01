//! Turns Markdown into simple blocks the preview can draw.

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
    out: Vec<Block>,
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

    /// Emits the pending list item, if any.
    fn flush_item(&mut self) {
        if let Some((depth, marker)) = self.item.take() {
            let spans = self.take_spans();
            self.out.push(Block::Item { depth, marker, spans });
        }
    }

    fn start(&mut self, tag: Tag) {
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
                self.flush_item();
                self.lists.push(start);
            }
            Tag::Item => {
                self.flush_item();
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
                self.out.push(Block::Heading(heading_level(level), spans));
            }
            TagEnd::Paragraph if self.item.is_none() && self.quote == 0 => {
                let spans = self.take_spans();
                self.out.push(Block::Paragraph(spans));
            }
            TagEnd::BlockQuote(_) => {
                self.quote = self.quote.saturating_sub(1);
                if self.quote == 0 {
                    let spans = self.take_spans();
                    self.out.push(Block::Quote(spans));
                }
            }
            TagEnd::CodeBlock => {
                if let Some((lang, text)) = self.code.take() {
                    let text = text.strip_suffix('\n').unwrap_or(&text).to_string();
                    self.out.push(Block::Code { lang, text });
                }
            }
            TagEnd::Item => self.flush_item(),
            TagEnd::List(_) => {
                self.flush_item();
                self.lists.pop();
            }
            TagEnd::TableCell => self.push_text(" | ", false),
            TagEnd::TableHead | TagEnd::TableRow => {
                let spans = self.take_spans();
                self.out.push(Block::Paragraph(spans));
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
    let mut b = Builder::default();
    for event in Parser::new_ext(markdown, Options::ENABLE_TABLES) {
        match event {
            Event::Start(tag) => b.start(tag),
            Event::End(tag) => b.end(tag),
            Event::Text(t) => match &mut b.code {
                Some((_, code)) => code.push_str(&t),
                None => b.push_text(&t, false),
            },
            Event::Code(t) => b.push_text(&t, true),
            Event::SoftBreak | Event::HardBreak => b.push_text("\n", false),
            Event::Rule => b.out.push(Block::Rule),
            Event::Html(t) | Event::InlineHtml(t) => b.push_text(&t, false),
            _ => {}
        }
    }
    b.flush_item();
    b.out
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
    fn soft_break_becomes_newline() {
        let b = blocks("line one\nline two");
        assert_eq!(b[0], Block::Paragraph(vec![plain("line one"), plain("\n"), plain("line two")]));
    }
}

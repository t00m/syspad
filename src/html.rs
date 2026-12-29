//! A note as one self-contained HTML page: styled like the preview, images inside, ready to print to PDF.

use std::path::Path;

use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};

use crate::markdown::{admonitions, front_matter, indent_width, text_column};

/// Pictures larger than this stay links, so the page stays small enough to mail.
const MAX_IMAGE: u64 = 10 * 1024 * 1024;

const STYLE: &str = r#"
:root { color-scheme: light; }
body { font-family: -apple-system, "Segoe UI", Ubuntu, Cantarell, "Noto Sans", sans-serif; font-size: 15px; line-height: 1.55;
  color: #1a1a1a; background: #fff; max-width: 50em; margin: 2em auto; padding: 0 1.5em; }
h1, h2 { border-bottom: 1px solid #ddd; padding-bottom: .2em; }
h1, h2, h3, h4, h5 { line-height: 1.25; margin: 1.4em 0 .5em; }
a { color: #0b5cad; }
code, pre { font-family: "Hack", "DejaVu Sans Mono", Consolas, monospace; font-size: 13px; }
code { background: #f2f2f2; padding: .1em .3em; border-radius: 3px; }
pre { background: #f5f5f5; padding: .8em 1em; border-radius: 6px; overflow-x: auto; white-space: pre-wrap; word-wrap: break-word; }
pre code { background: none; padding: 0; }
blockquote { margin: 0 0 1em; padding: 0 1em; border-left: 3px solid #bbb; color: #444; }
table { border-collapse: collapse; margin: 1em 0; }
th, td { border: 1px solid #ccc; padding: 6px 10px; text-align: left; vertical-align: top; }
th { background: #eee; }
tr:nth-child(even) td { background: #fafafa; }
img { max-width: 100%; height: auto; }
.diagram img { background: #fff; }
ul.contains-task-list, li:has(> input[type=checkbox]) { list-style: none; }
li > input[type=checkbox] { margin: 0 .4em 0 -1.3em; }
.metadata { margin-top: 3em; }
.properties { font-size: 13px; color: #444; margin: 0 0 1.5em; }
.properties th { background: #f2f2f2; font-weight: 600; white-space: nowrap; }
.admonition { border-left: 4px solid #aaa; background: #f8f8f8; padding: .5em 1em; margin: 1em 0; border-radius: 3px; }
.admonition > :last-child { margin-bottom: .3em; }
.admonition-title { font-weight: 700; text-transform: uppercase; margin: .2em 0 .4em; }
.admonition.note { border-color: #5bc0de; background: #f0f8ff; } .admonition.note .admonition-title { color: #31708f; }
.admonition.tip { border-color: #5cb85c; background: #f0fff0; } .admonition.tip .admonition-title { color: #3c763d; }
.admonition.warning { border-color: #f0ad4e; background: #fffdf0; } .admonition.warning .admonition-title { color: #8a6d3b; }
.admonition.important, .admonition.caution { border-color: #d9534f; background: #fff5f5; }
.admonition.important .admonition-title, .admonition.caution .admonition-title { color: #a94442; }
@media print {
  body { margin: 0; max-width: none; font-size: 11pt; }
  pre, table, img, .admonition, blockquote { break-inside: avoid; }
  h1, h2, h3, h4, h5 { break-after: avoid; }
  a { color: inherit; }
  .metadata { margin-top: 0; break-before: page; }
}
"#;

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// Standard base64, for images inside the page.
fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ABC[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The picture at a local link as a `data:` address, or None to keep the link.
fn data_uri(base: &Path, url: &str) -> Option<String> {
    if url.contains("://") || url.starts_with("data:") {
        return None;
    }
    let path = Path::new(url);
    let file = if path.is_absolute() { path.to_path_buf() } else { base.join(path) };
    let ext = file.extension()?.to_str()?.to_ascii_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        _ => return None,
    };
    if std::fs::metadata(&file).ok()?.len() > MAX_IMAGE {
        return None;
    }
    let bytes = std::fs::read(&file).ok()?;
    Some(format!("data:{mime};base64,{}", base64(&bytes)))
}

/// Markdown to HTML, with local images put inside the page and Mermaid diagrams drawn as pictures.
fn markdown_html(text: &str, base: &Path) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut events = Vec::new();
    // The events of a Mermaid block, held until its end shows whether it can be drawn.
    let mut diagram: Option<Vec<Event>> = None;
    for e in Parser::new_ext(text, options) {
        match e {
            Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
                let dest_url = data_uri(base, &dest_url).map_or(dest_url, CowStr::from);
                events.push(Event::Start(Tag::Image { link_type, dest_url, title, id }));
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(ref lang)))
                if lang.split_whitespace().next().is_some_and(|l| l.eq_ignore_ascii_case("mermaid")) =>
            {
                diagram = Some(vec![e]);
            }
            Event::End(TagEnd::CodeBlock) if diagram.is_some() => {
                let mut held = diagram.take().unwrap_or_default();
                let source: String = held.iter().filter_map(|e| if let Event::Text(t) = e { Some(t.as_ref()) } else { None }).collect();
                match crate::mermaid::svg(&source) {
                    Ok(svg) => events.push(Event::Html(CowStr::from(format!(
                        "<p class=\"diagram\"><img alt=\"Diagram\" src=\"data:image/svg+xml;base64,{}\"></p>\n",
                        base64(web_svg(&svg).as_bytes())
                    )))),
                    Err(_) => {
                        held.push(e);
                        events.append(&mut held);
                    }
                }
            }
            e => match diagram.as_mut() {
                Some(held) => held.push(e),
                None => events.push(e),
            },
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

/// A diagram for the web browser: the family syspad maps to Ubuntu becomes fonts a browser has.
fn web_svg(svg: &str) -> String {
    svg.replace(crate::mermaid::FONT, "Ubuntu, Cantarell, 'Noto Sans', sans-serif")
}

/// The body of a note as HTML. KB4IT boxes (`!!! kind "title"`) become tinted boxes, also inside list items.
fn body_html(text: &str, base: &Path) -> String {
    markdown_html(&boxes(text), base)
}

/// The text with each box as a `<div>` around its Markdown, at the indent of the list item it belongs to.
fn boxes(text: &str) -> String {
    let (mut out, mut at) = (String::new(), 0);
    for a in admonitions(text) {
        out.push_str(&text[at..a.range.start]);
        let pad = " ".repeat(if a.depth == 0 { 0 } else { item_column(&text[..a.range.start], indent_width(&text[a.range.clone()])) });
        let kind: String = a.kind.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        out.push_str(&format!("\n{pad}<div class=\"admonition {kind}\">\n"));
        if let Some(title) = a.title {
            out.push_str(&format!("{pad}<p class=\"admonition-title\">{}</p>\n", escape(&title)));
        }
        out.push('\n');
        for line in boxes(&a.body).lines() {
            if !line.is_empty() {
                out.push_str(&pad);
                out.push_str(line);
            }
            out.push('\n');
        }
        out.push_str(&format!("\n{pad}</div>\n"));
        at = a.range.end;
    }
    out.push_str(&text[at..]);
    out
}

/// The column where the text starts of the list item above that holds a line with this indent.
fn item_column(above: &str, indent: usize) -> usize {
    let mut under = indent;
    for line in above.lines().rev().filter(|l| !l.trim().is_empty()) {
        let width = indent_width(line);
        if width >= under {
            continue;
        }
        if width == 0 || text_column(line) <= indent {
            return text_column(line);
        }
        under = width;
    }
    0
}

/// The whole page of a note. `base` is the notes folder, where its images are.
/// `linked_from` names the notes that link to this one; they follow the body, and the metadata comes last, on a page of its own when printed.
pub fn page(text: &str, base: &Path, title: &str, linked_from: &[String]) -> String {
    let (props, body) = match front_matter(text) {
        Some((pairs, range)) => (pairs, &text[range.end..]),
        None => (Vec::new(), text),
    };
    let mut links = String::new();
    if !linked_from.is_empty() {
        links.push_str(&format!("<section class=\"linked-from\">\n<h2>{}</h2>\n<ul>\n", escape(&crate::tr!("preview-linked-from"))));
        for name in linked_from {
            links.push_str(&format!("<li>{}</li>\n", escape(name)));
        }
        links.push_str("</ul>\n</section>\n");
    }
    let mut table = String::new();
    let pairs: Vec<_> = props.iter().filter(|(k, _)| !k.is_empty()).collect();
    if !pairs.is_empty() {
        table.push_str(&format!("<section class=\"metadata\">\n<h2>{}</h2>\n<table class=\"properties\">\n", escape(&crate::tr!("html-metadata"))));
        for (k, v) in pairs {
            table.push_str(&format!("<tr><th>{}</th><td>{}</td></tr>\n", escape(k), escape(v)));
        }
        table.push_str("</table>\n</section>\n");
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"generator\" content=\"syspad\">\n<title>{}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n{}{links}{table}</body>\n</html>\n",
        crate::i18n::current().tag(),
        escape(title),
        body_html(body, base)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn page_has_title_properties_and_body() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "---\nStatus: Open\nSummary: Fix <disk>.\n---\n# Disk full\n\n- [ ] extend /var\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
        let html = page(text, tmp.path(), "Disk full & more", &["Patch weekend · infra".into()]);
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("<title>Disk full &amp; more</title>"));
        assert!(html.contains("<tr><th>Summary</th><td>Fix &lt;disk&gt;.</td></tr>"), "{html}");
        assert!(html.contains("<h1>Disk full</h1>"));
        assert!(html.contains("type=\"checkbox\""));
        assert!(html.contains("<table>"));
        assert!(!html.contains("<script"));
        // Body first, then the notes that link here, then the metadata.
        let (body, links, meta) = (html.find("<h1>Disk full</h1>"), html.find("<h2>Linked from</h2>"), html.find("<h2>Metadata</h2>"));
        assert!(body < links && links < meta && body.is_some(), "{html}");
        assert!(html.contains("<li>Patch weekend · infra</li>"));
        assert!(html.contains("break-before: page"));
    }

    #[test]
    fn headings_follow_the_language() {
        crate::i18n::set_current(std::rc::Rc::new(crate::i18n::Texts::new(crate::i18n::Lang::Es).unwrap()));
        let tmp = tempfile::tempdir().unwrap();
        let html = page("---\nStatus: Open\n---\n# Disk full\n", tmp.path(), "Disk full", &["Patch weekend · infra".into()]);
        assert!(html.contains("<html lang=\"es\">"), "{html}");
        assert!(html.contains("<h2>Enlazada desde</h2>") && html.contains("<h2>Metadatos</h2>"), "{html}");
        assert!(!html.contains("Linked from") && !html.contains("<h2>Metadata</h2>"), "{html}");
    }

    #[test]
    fn page_without_metadata_or_links_has_no_empty_sections() {
        let tmp = tempfile::tempdir().unwrap();
        let html = page("# Plain\n", tmp.path(), "Plain", &[]);
        assert!(!html.contains("<h2>Metadata</h2>") && !html.contains("<h2>Linked from</h2>"), "{html}");
    }

    #[test]
    fn admonitions_become_boxes_but_not_in_code() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "!!! warning \"Back up\"\n    Run the **backup**.\n\n    ```sh\n    tar czf x\n    ```\n\nAfter.\n\n```\n!!! note\n    not a box\n```\n";
        let html = body_html(text, tmp.path());
        assert!(html.contains("<div class=\"admonition warning\">\n<p class=\"admonition-title\">Back up</p>"), "{html}");
        assert!(html.contains("<strong>backup</strong>"));
        assert!(html.contains("tar czf x"));
        assert!(html.contains("<p>After.</p>"));
        assert_eq!(html.matches("class=\"admonition ").count(), 1, "{html}");
        assert!(html.contains("!!! note"));
    }

    #[test]
    fn admonitions_in_list_items_stay_in_them() {
        let tmp = tempfile::tempdir().unwrap();
        let html = body_html("1. Update:\n\n    !!! warning \"Risk & <co>\"\n        Run `a`.\n\n        !!! tip\n            Inner.\n\n2. Reboot.\n", tmp.path());
        assert_eq!(html.matches("<ol").count(), 1, "{html}");
        assert!(html.contains("<p class=\"admonition-title\">Risk &amp; &lt;co&gt;</p>"), "{html}");
        let (inner, end) = (html.find("Inner.").unwrap(), html.find("</li>").unwrap());
        assert!(html.contains("<code>a</code>") && inner < end && html.matches("</div>").count() == 2, "{html}");
    }

    #[test]
    fn local_images_go_inside_the_page() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("resources/images")).unwrap();
        std::fs::write(tmp.path().join("resources/images/a.png"), b"PNG").unwrap();
        let html = body_html("![a](resources/images/a.png) ![b](resources/images/missing.png) ![c](https://x.org/c.png)\n", tmp.path());
        assert!(html.contains("src=\"data:image/png;base64,UE5H\""), "{html}");
        assert!(html.contains("src=\"resources/images/missing.png\""));
        assert!(html.contains("src=\"https://x.org/c.png\""));
    }

    #[test]
    fn mermaid_becomes_an_image() {
        let html = body_html("Before.\n\n```mermaid\nflowchart TD\n  A[Start] --> B[End]\n```\n\nAfter.\n", Path::new("."));
        assert!(html.contains("<p class=\"diagram\"><img alt=\"Diagram\" src=\"data:image/svg+xml;base64,"), "{html}");
        assert!(!html.contains("<pre") && !html.contains("<script") && !html.contains("flowchart TD"), "{html}");
        assert!(html.contains("Before.") && html.contains("After."), "{html}");
    }

    #[test]
    fn diagram_names_fonts_a_browser_has() {
        let svg = crate::mermaid::svg("flowchart TD\n  A[Start]").unwrap();
        let web = web_svg(&svg);
        assert!(!web.contains(crate::mermaid::FONT) && web.contains("sans-serif"), "{web}");
    }

    #[test]
    fn broken_mermaid_stays_code() {
        let html = body_html("```mermaid\nflowchart TD\n  A -->\n```\n", Path::new("."));
        assert!(html.contains("<pre><code class=\"language-mermaid\">flowchart TD"), "{html}");
        assert!(!html.contains("diagram"), "{html}");
    }
}

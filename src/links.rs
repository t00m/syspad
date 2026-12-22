//! Links between notes: `[Title](20261201_193400-infra.md)`, as KB4IT writes them.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag};

/// File name of the note a link points to, or None for any other link.
/// `./` in front and an `#anchor` after are allowed; a folder is not, because notes sit in one folder.
pub fn note_target(url: &str) -> Option<&str> {
    let url = url.strip_prefix("./").unwrap_or(url);
    let name = url.split_once('#').map_or(url, |(name, _)| name);
    if name.contains(['/', '\\']) || url.contains("://") {
        return None;
    }
    crate::naming::parse_filename(name).map(|_| name)
}

/// The notes the text links to, once per link, in order. Links in code are not links.
pub fn note_targets(text: &str) -> Vec<String> {
    links(text).into_iter().filter_map(|(_, url)| note_target(&url).map(str::to_string)).collect()
}

/// Source range and destination of every link of the text. Links in code are not links.
fn links(text: &str) -> Vec<(Range<usize>, String)> {
    Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS)
        .into_offset_iter()
        .filter_map(|(event, range)| match event {
            Event::Start(Tag::Link { dest_url, .. }) => Some((range, dest_url.to_string())),
            _ => None,
        })
        .collect()
}

/// True when the text links to the note with this file name.
pub fn links_to(text: &str, name: &str) -> bool {
    // Cheap test first: most notes don't name it at all.
    text.contains(name) && links(text).iter().any(|(_, url)| note_target(url) == Some(name))
}

/// The text with every link to note `old` pointing to note `new`, and how many links changed.
/// Only the destination changes; the link text stays as written.
pub fn relink(text: &str, old: &str, new: &str) -> (String, usize) {
    if !text.contains(old) {
        return (text.to_string(), 0);
    }
    let mut out = text.to_string();
    let mut count = 0;
    // From the end, so earlier ranges stay right.
    for (range, url) in links(text).into_iter().rev() {
        if note_target(&url) != Some(old) {
            continue;
        }
        // The destination is the last `](` of the link, before its closing `)`.
        let Some(open) = text[range.clone()].rfind("](") else { continue };
        let dest = range.start + open + 2..range.end;
        let Some(at) = text[dest.clone()].find(old) else { continue };
        let start = dest.start + at;
        out.replace_range(start..start + old.len(), new);
        count += 1;
    }
    (out, count)
}

/// A note title without the `#` of a heading.
pub fn plain_title(title: &str) -> &str {
    let t = title.trim();
    let bare = t.trim_start_matches('#');
    if bare.len() < t.len() && (bare.is_empty() || bare.starts_with(' ')) { bare.trim() } else { t }
}

/// Markdown link to a note. A link text with brackets gets them escaped.
pub fn link(title: &str, name: &str) -> String {
    let title = plain_title(title);
    let title = if title.is_empty() { name } else { title };
    let title = title.replace('[', "\\[").replace(']', "\\]");
    format!("[{title}]({name})")
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "20261201_193400-infra.md";
    const B: &str = "20261130_080000-infra.md";

    #[test]
    fn only_note_files_are_note_links() {
        assert_eq!(note_target(A), Some(A));
        assert_eq!(note_target(&format!("./{A}#steps")), Some(A));
        assert_eq!(note_target("20261201_191608_project_setup.md"), Some("20261201_191608_project_setup.md"));
        for url in ["https://example.org/20261201_193400-infra.md", "resources/attachments/x.md", "README.md", "other/20261201_193400-infra.md"] {
            assert_eq!(note_target(url), None, "{url}");
        }
    }

    #[test]
    fn links_to_skips_code_and_plain_names() {
        assert!(links_to(&format!("See [backup]({A}) first."), A));
        assert!(links_to(&format!("See [backup](<{A}#steps>)."), A));
        assert!(!links_to(&format!("The file {A} is old."), A));
        assert!(!links_to(&format!("```\n[x]({A})\n```\n"), A));
        assert!(!links_to(&format!("[x]({B})"), A));
    }

    #[test]
    fn relink_changes_only_destinations() {
        let text = format!("[{A}]({A}) and [steps](./{A}#steps), not `{A}` nor [web](https://x/{A}).\n");
        let (new, n) = relink(&text, A, B);
        assert_eq!(n, 2);
        assert_eq!(new, format!("[{A}]({B}) and [steps](./{B}#steps), not `{A}` nor [web](https://x/{A}).\n"));
        assert_eq!(relink("nothing here", A, B), ("nothing here".to_string(), 0));
    }

    #[test]
    fn link_uses_the_title_and_escapes_brackets() {
        assert_eq!(link("Kernel [RHEL 9]", A), format!("[Kernel \\[RHEL 9\\]]({A})"));
        assert_eq!(link("  ", A), format!("[{A}]({A})"));
        assert_eq!(link("## Kernel", A), format!("[Kernel]({A})"));
        assert_eq!(plain_title("#hashtag"), "#hashtag");
    }
}

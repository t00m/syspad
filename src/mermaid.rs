//! Mermaid diagrams drawn from the text of a ```mermaid block, with no browser.

/// Font family written in the SVG. No system has it, so the drawer finds no font to measure with,
/// uses its built-in widths and copies no font to `~/.cache/mmdr`. Drawing maps it to the bundled Ubuntu.
pub const FONT: &str = "syspad-diagram";

/// The diagram as SVG, or the reason it cannot be drawn.
pub fn svg(source: &str) -> Result<String, String> {
    let source = without_style_tags(source);
    let mut options = mermaid_rs_renderer::RenderOptions::modern();
    options.layout.fast_text_metrics = true;
    options.theme.font_family = String::from(FONT);
    // A young crate may panic on odd input: that is one more diagram it cannot draw.
    let drawn = std::panic::catch_unwind(move || mermaid_rs_renderer::render_with_options(&source, options));
    match drawn {
        Ok(Ok(svg)) => Ok(svg),
        Ok(Err(e)) => Err(first_line(&e.to_string())),
        Err(_) => Err(String::from("the diagram drawer stopped")),
    }
}

fn first_line(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("unknown error");
    line.to_string()
}

/// The source without the HTML style tags the drawer would print as text. `<br>` stays: it breaks lines.
fn without_style_tags(source: &str) -> String {
    const TAGS: [&str; 8] = ["<b>", "</b>", "<i>", "</i>", "<strong>", "</strong>", "<em>", "</em>"];
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    'outer: while !rest.is_empty() {
        if rest.starts_with('<') {
            for tag in TAGS {
                if rest.get(..tag.len()).is_some_and(|s| s.eq_ignore_ascii_case(tag)) {
                    rest = &rest[tag.len()..];
                    continue 'outer;
                }
            }
        }
        let c = rest.chars().next().unwrap_or_default();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) const FLOWCHART: &str = "flowchart TD\n    START([Start]) --> LIST[\"<b>List</b> the source folder<br/>rclone lsjson\"]\n    LIST --> BACKUP[\"<b>1. Drive backup</b><br/>rclone copy\"]\n    BACKUP --> V1{Names and<br/>MD5 match?}\n    V1 -- Yes --> OK([End])\n    V1 -- No --> STOP([Stop])\n    classDef drive fill:#dbeafe,stroke:#1d4ed8,color:#111827\n    class LIST,BACKUP drive\n";

    #[test]
    fn labels_lose_their_tags() {
        assert_eq!(without_style_tags("<b>1. Drive</b><br/>x <I>y</I> <strong>z</STRONG> <em>w</em>"), "1. Drive<br/>x y z w");
        let svg = svg(FLOWCHART).unwrap();
        assert!(svg.contains("1. Drive backup") && svg.contains("rclone copy"), "{svg}");
        assert!(!svg.contains("&lt;b&gt;") && !svg.contains("<b>"), "{svg}");
    }

    #[test]
    fn text_uses_the_diagram_font() {
        let svg = svg(FLOWCHART).unwrap();
        assert!(svg.contains(FONT), "{svg}");
    }

    #[test]
    fn other_diagram_types_give_svg() {
        for source in [
            "sequenceDiagram\n    Alice->>Bob: Hello\n    Bob-->>Alice: Hi",
            "classDiagram\n    Animal <|-- Duck\n    Animal : +int age",
            "stateDiagram-v2\n    [*] --> Still\n    Still --> Moving\n    Moving --> [*]",
            "pie title Pets\n    \"Dogs\" : 386\n    \"Cats\" : 85",
        ] {
            let svg = svg(source).unwrap_or_else(|e| panic!("{source}: {e}"));
            assert!(svg.contains("<svg"), "{source}");
        }
    }

    #[test]
    fn broken_diagram_gives_a_reason() {
        let reason = svg("flowchart TD\n  A -->").unwrap_err();
        assert!(!reason.is_empty() && !reason.contains('\n'), "{reason}");
    }

    #[test]
    fn unknown_diagram_type_gives_a_reason() {
        let reason = svg("noSuchDiagram\n  A --> B").unwrap_err();
        assert!(!reason.is_empty(), "{reason}");
    }
}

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

/// The SVG of a diagram as RGBA pixels on white, `scale` pixels per SVG unit,
/// made smaller if a side would pass `max_side`, the largest texture the graphics chip takes.
pub fn image(svg: &str, scale: f32, max_side: u32) -> Result<(Vec<u8>, [u32; 2]), String> {
    use resvg::{tiny_skia, usvg};
    let mut options = usvg::Options { fontdb: std::sync::Arc::new(fonts()), ..Default::default() };
    options.font_family = String::from("Ubuntu");
    let tree = usvg::Tree::from_str(svg, &options).map_err(|e| first_line(&e.to_string()))?;
    let size = tree.size();
    let longest = size.width().max(size.height()).max(1.0);
    let scale = scale.min(max_side.max(1) as f32 / longest);
    let w = ((size.width() * scale).round() as u32).clamp(1, max_side.max(1));
    let h = ((size.height() * scale).round() as u32).clamp(1, max_side.max(1));
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or_else(|| String::from("the diagram is too large"))?;
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Ok((pixmap.take(), [w, h]))
}

/// The bundled faces: Ubuntu for text, Hack for code. Any family the diagram names falls back to them.
fn fonts() -> resvg::usvg::fontdb::Database {
    let mut db = resvg::usvg::fontdb::Database::new();
    let defaults = eframe::egui::FontDefinitions::default();
    for name in ["Ubuntu-Light", "Hack"] {
        if let Some(data) = defaults.font_data.get(name) {
            db.load_font_data((*data.font).as_ref().to_vec());
        }
    }
    db.load_font_data(crate::fonts::UBUNTU_BOLD.to_vec());
    db.load_font_data(crate::fonts::HACK_BOLD.to_vec());
    db.set_serif_family("Ubuntu");
    db.set_sans_serif_family("Ubuntu");
    db.set_monospace_family("Hack");
    db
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

    fn dark_pixels(rgba: &[u8]) -> usize {
        rgba.chunks(4).filter(|p| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 240).count()
    }

    #[test]
    fn image_is_on_white_with_text() {
        let (rgba, [w, h]) = image(&svg(FLOWCHART).unwrap(), 1.0, 4096).unwrap();
        assert_eq!(rgba.len() as u32, w * h * 4);
        assert!(w > 100 && h > 100, "{w}x{h}");
        assert_eq!(&rgba[..4], &[255, 255, 255, 255], "corner");
        let short = image(&svg("flowchart TD\n  A[x]").unwrap(), 1.0, 4096).unwrap().0;
        let long = image(&svg("flowchart TD\n  A[Wide label with many letters]").unwrap(), 1.0, 4096).unwrap().0;
        assert!(dark_pixels(&long) > dark_pixels(&short) + 100, "text is drawn: {} vs {}", dark_pixels(&long), dark_pixels(&short));
    }

    #[test]
    fn image_follows_the_scale() {
        let svg = svg(FLOWCHART).unwrap();
        let [w1, h1] = image(&svg, 1.0, 8192).unwrap().1;
        let [w2, h2] = image(&svg, 2.0, 8192).unwrap().1;
        assert!(w2.abs_diff(2 * w1) <= 2 && h2.abs_diff(2 * h1) <= 2, "{w1}x{h1} {w2}x{h2}");
    }

    #[test]
    fn image_keeps_within_the_side_limit() {
        let svg = svg(FLOWCHART).unwrap();
        let [w, h] = image(&svg, 1.0, 8192).unwrap().1;
        let [sw, sh] = image(&svg, 2.0, 256).unwrap().1;
        assert!(sw <= 256 && sh <= 256 && sw.max(sh) >= 250, "{sw}x{sh}");
        let (ratio, small) = (w as f32 / h as f32, sw as f32 / sh as f32);
        assert!((ratio - small).abs() < 0.05, "{ratio} {small}");
    }

    #[test]
    fn bad_svg_gives_a_reason() {
        assert!(image("<svg", 1.0, 1024).is_err());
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

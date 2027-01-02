//! Colours of the light and dark themes: palette A, neutral grey with more contrast than egui's own.

use eframe::egui;
use egui::Color32;

/// One mode's colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Palette {
    text: Color32,
    weak: Color32,
    strong: Color32,
    panel: Color32,
    editor: Color32,
    button: Color32,
    hover: Color32,
    accent: Color32,
    link: Color32,
    code: Color32,
    /// Page of the preview, and code in it.
    page: Color32,
    page_code: Color32,
}

const DARK: Palette = Palette {
    text: Color32::from_rgb(0xe3, 0xe3, 0xe3),
    weak: Color32::from_rgb(0xa0, 0xa0, 0xa0),
    strong: Color32::WHITE,
    panel: Color32::from_rgb(0x20, 0x21, 0x24),
    editor: Color32::from_rgb(0x17, 0x18, 0x1a),
    button: Color32::from_rgb(0x34, 0x36, 0x3a),
    hover: Color32::from_rgb(0x42, 0x45, 0x4a),
    accent: Color32::from_rgb(0x2f, 0x6f, 0xb0),
    link: Color32::from_rgb(0x7a, 0xb8, 0xff),
    code: Color32::from_rgb(0x2d, 0x2f, 0x33),
    // A step lighter than the panel.
    page: Color32::from_rgb(0x2b, 0x2d, 0x31),
    page_code: Color32::from_rgb(0x3a, 0x3c, 0x41),
};

const LIGHT: Palette = Palette {
    text: Color32::from_rgb(0x1c, 0x1c, 0x1c),
    weak: Color32::from_rgb(0x5f, 0x5f, 0x5f),
    strong: Color32::BLACK,
    panel: Color32::from_rgb(0xf3, 0xf3, 0xf3),
    editor: Color32::WHITE,
    button: Color32::from_rgb(0xe2, 0xe2, 0xe2),
    hover: Color32::from_rgb(0xd4, 0xd4, 0xd4),
    accent: Color32::from_rgb(0x2f, 0x6f, 0xb0),
    link: Color32::from_rgb(0x0b, 0x5f, 0xc0),
    code: Color32::from_rgb(0xec, 0xec, 0xec),
    page: Color32::WHITE,
    page_code: Color32::from_rgb(0xec, 0xec, 0xec),
};

thread_local! {
    /// The colours of the Omarchy theme in use, with its mode. The window draws on one thread, as `tr!` also assumes.
    static OMARCHY: std::cell::Cell<Option<(bool, Palette)>> = const { std::cell::Cell::new(None) };
}

/// Uses the colours of this Omarchy theme in its mode, or syspad's own for None.
pub(super) fn set_omarchy(theme: Option<&crate::omarchy::Theme>) {
    OMARCHY.set(theme.map(|t| (t.dark, omarchy_palette(t))));
}

/// The colours in use for one mode, and whether they are those of Omarchy.
fn palette(dark: bool) -> (Palette, bool) {
    match OMARCHY.get() {
        Some((mode, p)) if mode == dark => (p, true),
        _ => (if dark { DARK } else { LIGHT }, false),
    }
}

/// syspad's colours from those of an Omarchy theme, moved as little as needed to read well.
fn omarchy_palette(t: &crate::omarchy::Theme) -> Palette {
    let rgb = |c: crate::omarchy::Rgb| Color32::from_rgb(c[0], c[1], c[2]);
    let (bg, fg) = (rgb(t.background), rgb(t.foreground));
    let far = if t.dark { Color32::WHITE } else { Color32::BLACK };
    let step = |amount: f32| mix(bg, fg, amount);
    let (panel, button, hover, code) = (step(0.05), step(0.14), step(0.2), step(0.1));
    let pages = [bg, panel, code];
    let text = readable(fg, &pages, far, 7.0);
    let strong = readable(rgb(t.bright), &[bg, panel, code, button, hover], far, 7.0);
    // The accent is a fill: it gives way until the text on it reads.
    let accent = readable(rgb(t.accent), &[strong, text], bg, 4.5);
    Palette {
        text,
        weak: readable(mix(fg, bg, 0.35), &pages, far, 4.5),
        strong,
        panel,
        editor: bg,
        button,
        hover,
        accent,
        link: readable(rgb(t.link), &pages, far, 4.5),
        code,
        page: bg,
        page_code: code,
    }
}

/// The colour, moved towards `to` until its contrast with each of the others is at least `ratio`.
fn readable(colour: Color32, others: &[Color32], to: Color32, ratio: f32) -> Color32 {
    let reads = |c: &Color32| others.iter().all(|o| contrast(*c, *o) >= ratio);
    (0..=20).map(|i| mix(colour, to, i as f32 / 20.0)).find(reads).unwrap_or(to)
}

/// WCAG contrast ratio of two colours, from 1 to 21.
fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let ch = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.039_28 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The theme for one mode: egui's own, with syspad's colours.
pub(super) fn visuals(dark: bool) -> egui::Visuals {
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let (p, omarchy) = palette(dark);
    v.override_text_color = None;
    v.weak_text_color = Some(p.weak);
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.editor;
    v.text_edit_bg_color = Some(p.editor);
    // The soft tint egui uses for stripes; the editor shows inline code on it.
    v.faint_bg_color = p.code;
    v.hyperlink_color = p.link;
    v.selection.bg_fill = p.accent;
    v.selection.stroke.color = if omarchy { p.strong } else { Color32::WHITE };
    let w = &mut v.widgets;
    w.noninteractive.fg_stroke.color = p.text;
    w.noninteractive.bg_fill = p.panel;
    w.noninteractive.weak_bg_fill = p.panel;
    for (state, fill) in [(&mut w.inactive, p.button), (&mut w.hovered, p.hover), (&mut w.active, p.hover), (&mut w.open, p.button)] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
    }
    w.inactive.fg_stroke.color = p.text;
    w.open.fg_stroke.color = p.text;
    w.hovered.fg_stroke.color = p.strong;
    w.active.fg_stroke.color = p.strong;
    v
}

/// Fill and hover fill of a tab with unsaved text. One red reads on both panels, with white text on it.
pub(super) fn unsaved(_dark: bool) -> (Color32, Color32) {
    (Color32::from_rgb(0xd3, 0x2f, 0x2f), Color32::from_rgb(0xc6, 0x28, 0x28))
}

/// Fill and text of the project field: red while the note would be saved as `unknown`, green once a project is typed.
/// Solid colours with white text, as the unsaved tab, so they read on both panels.
pub(super) fn project_field(known: bool) -> (Color32, Color32) {
    let fill = if known { Color32::from_rgb(0x2e, 0x7d, 0x32) } else { Color32::from_rgb(0xd3, 0x2f, 0x2f) };
    (fill, Color32::WHITE)
}

/// Background of the note preview and of code in it: a page that stands out from the window.
pub(super) fn preview(dark: bool) -> (Color32, Color32) {
    let (p, _) = palette(dark);
    (p.page, p.page_code)
}

/// Bar, background and title colours of an admonition box of this type.
/// The light colours are those of the KB4IT techdoc theme; other types get its grey base box.
pub(super) fn admonition(kind: &str, dark: bool) -> (Color32, Color32, Color32) {
    let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    let (bar, bg, title) = match kind {
        "note" => (0x5bc0de, 0xf0f8ff, Some(0x31708f)),
        "tip" => (0x5cb85c, 0xf0fff0, Some(0x3c763d)),
        "warning" => (0xf0ad4e, 0xfffdf0, Some(0x8a6d3b)),
        "important" | "caution" => (0xd9534f, 0xfff5f5, Some(0xa94442)),
        _ => (0xaaaaaa, 0xf8f8f8, None),
    };
    let bar = rgb(bar);
    let (p, omarchy) = palette(dark);
    if omarchy {
        let bg = mix(p.page, bar, 0.12);
        let title = if title.is_some() { readable(bar, &[bg], if dark { Color32::WHITE } else { Color32::BLACK }, 4.5) } else { p.text };
        return (bar, bg, title);
    }
    if !dark {
        return (bar, rgb(bg), title.map_or(LIGHT.text, rgb));
    }
    // Dark: a faint tint of the bar over the preview page, and a light version of the bar for the title.
    let bg = mix(DARK.page, bar, 0.15);
    let title = if title.is_some() { mix(bar, Color32::WHITE, 0.35) } else { DARK.text };
    (bar, bg, title)
}

/// The colour `t` of the way from `a` to `b`.
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let ch = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(rgb: u32) -> Color32 {
        Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
    }

    #[test]
    fn project_field_colours_read_with_white_text() {
        let (red, fg) = project_field(false);
        assert_eq!((red, fg), (hex(0xd32f2f), Color32::WHITE));
        let (green, fg) = project_field(true);
        assert_eq!((green, fg), (hex(0x2e7d32), Color32::WHITE));
        for bg in [red, green] {
            assert!(contrast(bg, fg) >= 4.5, "{bg:?}: {}", contrast(bg, fg));
        }
    }

    #[test]
    fn colours_are_palette_a() {
        for (dark, text, weak, strong, panel, editor, button, accent, link) in [
            (true, 0xe3e3e3, 0xa0a0a0, 0xffffff, 0x202124, 0x17181a, 0x34363a, 0x2f6fb0, 0x7ab8ff),
            (false, 0x1c1c1c, 0x5f5f5f, 0x000000, 0xf3f3f3, 0xffffff, 0xe2e2e2, 0x2f6fb0, 0x0b5fc0),
        ] {
            let v = visuals(dark);
            assert_eq!(v.dark_mode, dark);
            assert_eq!(v.text_color(), hex(text));
            assert_eq!(v.weak_text_color(), hex(weak));
            assert_eq!(v.strong_text_color(), hex(strong));
            assert_eq!(v.panel_fill, hex(panel));
            assert_eq!(v.window_fill, hex(panel));
            assert_eq!(v.extreme_bg_color, hex(editor));
            assert_eq!(v.widgets.inactive.weak_bg_fill, hex(button));
            assert_eq!(v.selection.bg_fill, hex(accent));
            assert_eq!(v.hyperlink_color, hex(link));
        }
    }

    #[test]
    fn text_is_easy_to_read() {
        for dark in [true, false] {
            let v = visuals(dark);
            for bg in [v.panel_fill, v.extreme_bg_color] {
                assert!(contrast(v.text_color(), bg) >= 7.0, "text, dark {dark}: {}", contrast(v.text_color(), bg));
                assert!(contrast(v.weak_text_color(), bg) >= 4.5, "faded, dark {dark}: {}", contrast(v.weak_text_color(), bg));
                assert!(contrast(v.hyperlink_color, bg) >= 4.5, "link, dark {dark}: {}", contrast(v.hyperlink_color, bg));
            }
            // Text on buttons, selected rows and code.
            // Pressed buttons and the active tab: selection text on the accent.
            assert!(contrast(v.selection.stroke.color, v.selection.bg_fill) >= 4.5, "selected, dark {dark}");
            // The project chip: the accent at 45% over the panel.
            let mix = |a: u8, b: u8| (a as f32 * 0.45 + b as f32 * 0.55) as u8;
            let (a, p) = (v.selection.bg_fill, v.panel_fill);
            let chip = Color32::from_rgb(mix(a.r(), p.r()), mix(a.g(), p.g()), mix(a.b(), p.b()));
            for bg in [v.widgets.inactive.weak_bg_fill, chip] {
                assert!(contrast(v.strong_text_color(), bg) >= 4.5, "on fill, dark {dark}: {}", contrast(v.strong_text_color(), bg));
            }
        }
    }

    #[test]
    fn unsaved_red_reads_in_both_themes() {
        for dark in [true, false] {
            let (fill, hover) = unsaved(dark);
            for bg in [fill, hover] {
                assert!(contrast(Color32::WHITE, bg) >= 4.5, "white on red, dark {dark}: {}", contrast(Color32::WHITE, bg));
            }
            assert_ne!(fill, hover, "hover shows no change, dark {dark}");
            let panel = visuals(dark).panel_fill;
            assert!(contrast(fill, panel) >= 3.0, "red on the panel, dark {dark}: {}", contrast(fill, panel));
        }
    }

    #[test]
    fn preview_background_per_theme() {
        assert_eq!(preview(false), (Color32::WHITE, hex(0xececec)));
        assert_eq!(preview(true), (hex(0x2b2d31), hex(0x3a3c41)));
        // Lighter than the panel of the window, so the page stands out.
        assert_ne!(preview(true).0, visuals(true).panel_fill);
    }

    #[test]
    fn preview_text_reads() {
        for dark in [true, false] {
            let v = visuals(dark);
            let (bg, code) = preview(dark);
            assert!(contrast(v.text_color(), bg) >= 7.0, "text, dark {dark}: {}", contrast(v.text_color(), bg));
            assert!(contrast(v.text_color(), code) >= 7.0, "code, dark {dark}: {}", contrast(v.text_color(), code));
            assert!(contrast(v.weak_text_color(), bg) >= 4.5, "faded, dark {dark}: {}", contrast(v.weak_text_color(), bg));
            assert!(contrast(v.hyperlink_color, bg) >= 4.5, "link, dark {dark}: {}", contrast(v.hyperlink_color, bg));
        }
    }

    const KINDS: [&str; 13] = ["note", "info", "tip", "success", "question", "warning", "failure", "danger", "bug", "example", "quote", "important", "caution"];

    #[test]
    fn admonition_colours_read() {
        for dark in [false, true] {
            for kind in KINDS {
                let (_, bg, title) = admonition(kind, dark);
                assert!(contrast(title, bg) >= 4.5, "{kind}, dark {dark}: {}", contrast(title, bg));
                // Body text is drawn in the normal text colour on the same tint.
                let text = visuals(dark).widgets.noninteractive.fg_stroke.color;
                assert!(contrast(text, bg) >= 4.5, "{kind} body, dark {dark}: {}", contrast(text, bg));
            }
        }
    }

    #[test]
    fn admonition_colours_match_techdoc() {
        for (kind, bar, bg, title) in [
            ("note", 0x5bc0de, 0xf0f8ff, 0x31708f),
            ("tip", 0x5cb85c, 0xf0fff0, 0x3c763d),
            ("warning", 0xf0ad4e, 0xfffdf0, 0x8a6d3b),
            ("important", 0xd9534f, 0xfff5f5, 0xa94442),
            ("caution", 0xd9534f, 0xfff5f5, 0xa94442),
        ] {
            assert_eq!(admonition(kind, false), (hex(bar), hex(bg), hex(title)), "{kind}");
            // The dark theme keeps the bar.
            assert_eq!(admonition(kind, true).0, hex(bar), "{kind} dark");
        }
    }

    #[test]
    fn other_admonitions_use_the_base_box() {
        for kind in ["bug", "custom", "info", "danger"] {
            let (bar, bg, title) = admonition(kind, false);
            assert_eq!((bar, bg), (hex(0xaaaaaa), hex(0xf8f8f8)), "{kind}");
            assert_eq!(title, visuals(false).widgets.noninteractive.fg_stroke.color, "{kind}");
        }
    }

    /// Checks every pair of colours that text is drawn with.
    fn reads_well(name: &str, t: &crate::omarchy::Theme) {
        set_omarchy(Some(t));
        let dark = t.dark;
        let v = visuals(dark);
        let (page, code) = preview(dark);
        let at_least = |what: &str, a: Color32, b: Color32, min: f32| assert!(contrast(a, b) >= min, "{name}, {what}: {}", contrast(a, b));
        for bg in [v.panel_fill, v.extreme_bg_color, v.faint_bg_color, page, code] {
            at_least("text", v.text_color(), bg, 7.0);
            at_least("faded", v.weak_text_color(), bg, 4.5);
            at_least("link", v.hyperlink_color, bg, 4.5);
        }
        for bg in [v.widgets.inactive.weak_bg_fill, v.widgets.hovered.weak_bg_fill, v.selection.bg_fill] {
            at_least("on fill", v.strong_text_color(), bg, 4.5);
        }
        at_least("text on a button", v.text_color(), v.widgets.inactive.weak_bg_fill, 4.5);
        at_least("selected", v.selection.stroke.color, v.selection.bg_fill, 4.5);
        at_least("selected text", v.text_color(), v.selection.bg_fill, 4.5);
        for kind in KINDS {
            let (_, bg, title) = admonition(kind, dark);
            at_least(kind, title, bg, 4.5);
            at_least(kind, v.text_color(), bg, 4.5);
        }
        // The other mode keeps syspad's colours.
        assert_eq!(visuals(!dark).panel_fill, if dark { LIGHT.panel } else { DARK.panel });
        set_omarchy(None);
    }

    #[test]
    fn omarchy_colours_read() {
        let theme = |dark, [background, foreground, bright, accent, link]: [[u8; 3]; 5]| crate::omarchy::Theme { dark, background, foreground, bright, accent, link };
        let all = [
            ("tokyo-night", theme(true, [[0x1a, 0x1b, 0x26], [0xa9, 0xb1, 0xd6], [0xc0, 0xca, 0xf5], [0x7a, 0xa2, 0xf7], [0x7a, 0xa2, 0xf7]])),
            ("latte", theme(false, [[0xef, 0xf1, 0xf5], [0x4c, 0x4f, 0x69], [0x4c, 0x4f, 0x69], [0x1e, 0x66, 0xf5], [0x1e, 0x66, 0xf5]])),
            ("mono", theme(true, [[0, 0, 0], [0xff, 0xff, 0xff], [0xff, 0xff, 0xff], [0xff, 0xff, 0xff], [0xff, 0xff, 0xff]])),
        ];
        for (name, t) in &all {
            reads_well(name, t);
        }
    }

    /// Runs only where Omarchy is installed.
    #[test]
    fn stock_omarchy_themes_read() {
        let Ok(themes) = std::fs::read_dir("/usr/share/omarchy/themes") else { return };
        for dir in themes.flatten() {
            let file = dir.path().join("colors.toml");
            if let Some(t) = crate::omarchy::load(std::slice::from_ref(&file)) {
                reads_well(&file.display().to_string(), &t);
            }
        }
    }

    #[test]
    fn omarchy_keeps_its_background() {
        let t = crate::omarchy::parse("background = \"#1a1b26\"\nforeground = \"#a9b1d6\"\n").unwrap();
        set_omarchy(Some(&t));
        assert_eq!(visuals(true).extreme_bg_color, hex(0x1a1b26));
        assert_eq!(preview(true).0, hex(0x1a1b26));
        set_omarchy(None);
        assert_eq!(visuals(true).extreme_bg_color, DARK.editor);
    }
}

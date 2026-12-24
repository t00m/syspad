//! Colours of the light and dark themes: palette A, neutral grey with more contrast than egui's own.

use eframe::egui;
use egui::Color32;

/// One mode's colours.
struct Palette {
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
};

/// The theme for one mode: egui's own, with syspad's colours.
pub(super) fn visuals(dark: bool) -> egui::Visuals {
    let (mut v, p) = if dark { (egui::Visuals::dark(), DARK) } else { (egui::Visuals::light(), LIGHT) };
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
    v.selection.stroke.color = Color32::WHITE;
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
    if dark { (PREVIEW_DARK, Color32::from_rgb(0x3a, 0x3c, 0x41)) } else { (Color32::WHITE, LIGHT.code) }
}

/// The dark page of the preview, a step lighter than the panel.
const PREVIEW_DARK: Color32 = Color32::from_rgb(0x2b, 0x2d, 0x31);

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
    if !dark {
        return (bar, rgb(bg), title.map_or(LIGHT.text, rgb));
    }
    // Dark: a faint tint of the bar over the preview page, and a light version of the bar for the title.
    let bg = mix(PREVIEW_DARK, bar, 0.15);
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
}

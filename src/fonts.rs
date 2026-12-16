//! Font size and system font families for the editor and preview.

use eframe::egui;

/// Name of the user's font inside egui's font definitions.
const USER_FONT: &str = "syspad-user";

/// Fonts installed on this computer.
pub struct SystemFonts {
    db: fontdb::Database,
}

impl SystemFonts {
    /// Scans the system font folders. This can take a moment.
    pub fn load() -> Self {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        Self { db }
    }

    /// Fonts from memory, for tests.
    pub fn from_data(fonts: Vec<Vec<u8>>) -> Self {
        let mut db = fontdb::Database::new();
        for data in fonts {
            db.load_font_data(data);
        }
        Self { db }
    }

    /// Family names, sorted and without duplicates.
    pub fn families(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .db
            .faces()
            // The cheap check only; `data` runs the full one before a font is used.
            .filter(|f| self.db.with_face_data(f.id, |d, i| skrifa::FontRef::from_index(d, i).is_ok()).unwrap_or(false))
            .filter_map(|f| f.families.first().map(|(name, _)| name.clone()))
            .collect();
        names.sort_by_key(|n| n.to_lowercase());
        names.dedup();
        names
    }

    /// Bytes and face index of the regular face of a family.
    pub fn data(&self, family: &str) -> Option<(Vec<u8>, u32)> {
        let query = fontdb::Query { families: &[fontdb::Family::Name(family)], ..Default::default() };
        let id = self.db.query(&query)?;
        self.db.with_face_data(id, |data, index| (data.to_vec(), index)).filter(|(d, i)| usable(d, *i))
    }
}

/// True when egui can load this face. egui panics on fonts it cannot parse.
pub fn usable(data: &[u8], index: u32) -> bool {
    // The same two checks egui runs when it builds a font family.
    skrifa::FontRef::from_index(data, index).is_ok() && harfrust::Font::new(data.to_vec(), index).is_some()
}

const EDITOR_PROP: &str = "syspad-editor";
const EDITOR_MONO: &str = "syspad-editor-mono";

/// Font family of the editor and preview, monospace or not.
pub fn editor_family(mono: bool) -> egui::FontFamily {
    egui::FontFamily::Name(if mono { EDITOR_MONO } else { EDITOR_PROP }.into())
}

/// Name of the Phosphor icon font in the font definitions.
pub const ICONS: &str = "phosphor";

/// egui's fonts plus the editor families, with the user's font first in those.
pub fn definitions(user: Option<(Vec<u8>, u32)>) -> egui::FontDefinitions {
    let mut defs = egui::FontDefinitions::default();
    // Icons: second in both families, so they never shadow the text font. The editor families copy them below.
    egui_phosphor::add_to_fonts(&mut defs, egui_phosphor::Variant::Regular);
    if let Some(mono) = defs.families.get_mut(&egui::FontFamily::Monospace) {
        mono.insert(mono.len().min(1), ICONS.into());
    }
    for (mono, base) in [(false, egui::FontFamily::Proportional), (true, egui::FontFamily::Monospace)] {
        // The built-in fonts stay behind the user's font for icons and missing glyphs.
        let fonts = defs.families.get(&base).cloned().unwrap_or_default();
        defs.families.insert(editor_family(mono), fonts);
    }
    if let Some((bytes, index)) = user {
        let mut data = egui::FontData::from_owned(bytes);
        data.index = index;
        defs.font_data.insert(USER_FONT.into(), data.into());
        for mono in [false, true] {
            defs.families.entry(editor_family(mono)).or_default().insert(0, USER_FONT.into());
        }
    }
    defs
}

/// Text styles for the editor and preview area: body text is `size` points.
pub fn editor_style(style: &mut egui::Style, size: f32) {
    use egui::TextStyle;
    let prop = editor_family(false);
    style.text_styles.insert(TextStyle::Body, egui::FontId::new(size, prop.clone()));
    style.text_styles.insert(TextStyle::Monospace, egui::FontId::new(size, editor_family(true)));
    style.text_styles.insert(TextStyle::Heading, egui::FontId::new(size * 1.4, prop.clone()));
    style.text_styles.insert(TextStyle::Small, egui::FontId::new(size * 0.75, prop));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hack() -> Vec<u8> {
        egui::FontDefinitions::default().font_data["Hack"].font.as_ref().as_ref().to_vec()
    }

    #[test]
    fn icons_are_in_every_family() {
        for user in [None, Some((hack(), 0))] {
            let defs = definitions(user);
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace, editor_family(false), editor_family(true)] {
                assert!(defs.families[&family].iter().any(|f| f == ICONS), "{family:?}");
            }
        }
    }

    #[test]
    fn only_fonts_egui_can_read_are_usable() {
        assert!(usable(&hack(), 0));
        assert!(!usable(b"not a font at all", 0));
        assert!(!usable(&hack(), 3));
    }

    #[test]
    fn lists_families_once_and_sorted() {
        let fonts = SystemFonts::from_data(vec![hack(), hack()]);
        assert_eq!(fonts.families(), ["Hack"]);
    }

    #[test]
    fn finds_data_of_a_family() {
        let fonts = SystemFonts::from_data(vec![hack()]);
        assert!(fonts.data("Hack").is_some());
        assert!(fonts.data("No Such Font").is_none());
    }

    #[test]
    fn user_font_goes_first_only_in_editor_families() {
        let defs = definitions(Some((hack(), 0)));
        for family in [editor_family(false), editor_family(true)] {
            assert_eq!(defs.families[&family][0], USER_FONT);
        }
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            assert_ne!(defs.families[&family][0], USER_FONT);
        }
        let plain = definitions(None);
        assert!(!plain.font_data.contains_key(USER_FONT));
        assert_eq!(plain.families[&editor_family(true)], plain.families[&egui::FontFamily::Monospace]);
    }

    #[test]
    fn editor_style_sets_sizes_and_families() {
        let mut style = egui::Style::default();
        editor_style(&mut style, 20.0);
        let body = &style.text_styles[&egui::TextStyle::Body];
        assert_eq!((body.size, body.family.clone()), (20.0, editor_family(false)));
        let mono = &style.text_styles[&egui::TextStyle::Monospace];
        assert_eq!((mono.size, mono.family.clone()), (20.0, editor_family(true)));
        assert!(style.text_styles[&egui::TextStyle::Heading].size > 20.0);
    }
}

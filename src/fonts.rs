//! Font size and system font families for the whole window.

use eframe::egui;

use crate::settings::DEFAULT_SIZE;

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

/// egui's fonts, with the user's font first when there is one.
pub fn definitions(user: Option<(Vec<u8>, u32)>) -> egui::FontDefinitions {
    let mut defs = egui::FontDefinitions::default();
    if let Some((bytes, index)) = user {
        let mut data = egui::FontData::from_owned(bytes);
        data.index = index;
        defs.font_data.insert(USER_FONT.into(), data.into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            // The built-in fonts stay behind it for icons and missing glyphs.
            defs.families.entry(family).or_default().insert(0, USER_FONT.into());
        }
    }
    defs
}

/// Text sizes scaled so body text is `size` points.
pub fn apply_size(ctx: &egui::Context, size: f32) {
    let base = egui::Style::default().text_styles;
    ctx.all_styles_mut(|style| {
        for (ts, font) in style.text_styles.iter_mut() {
            if let Some(b) = base.get(ts) {
                font.size = b.size * size / DEFAULT_SIZE;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hack() -> Vec<u8> {
        egui::FontDefinitions::default().font_data["Hack"].font.as_ref().as_ref().to_vec()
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
    fn user_font_goes_first_in_both_families() {
        let defs = definitions(Some((hack(), 0)));
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            assert_eq!(defs.families[&family][0], USER_FONT);
        }
        assert!(!definitions(None).font_data.contains_key(USER_FONT));
    }

    #[test]
    fn size_scales_all_text_styles() {
        let ctx = egui::Context::default();
        apply_size(&ctx, DEFAULT_SIZE * 2.0);
        let body = ctx.global_style().text_styles[&egui::TextStyle::Body].size;
        let base = egui::Style::default().text_styles[&egui::TextStyle::Body].size;
        assert_eq!(body, base * 2.0);
    }
}

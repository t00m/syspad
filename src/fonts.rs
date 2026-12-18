//! Font size and system font families for the editor and preview.

use eframe::egui;

/// Name of the user's font inside egui's font definitions.
const USER_FONT: &str = "syspad-user";
/// Name of the bold face of the user's font.
const USER_BOLD: &str = "syspad-user-bold";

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

impl SystemFonts {
    /// Bytes and face index of the bold face of a family, if it has a real one.
    pub fn bold_data(&self, family: &str) -> Option<(Vec<u8>, u32)> {
        let query = fontdb::Query { families: &[fontdb::Family::Name(family)], weight: fontdb::Weight::BOLD, ..Default::default() };
        let id = self.db.query(&query)?;
        // fontdb gives the nearest weight; a family with no bold face gives its regular one.
        if self.db.face(id)?.weight.0 < 600 {
            return None;
        }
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

/// Bold face bundled for proportional text, matching egui's Ubuntu Light.
pub const UBUNTU_BOLD: &[u8] = include_bytes!("../assets/fonts/Ubuntu-Bold.ttf");
/// Bold face bundled for monospace text, as wide as egui's Hack Regular.
pub const HACK_BOLD: &[u8] = include_bytes!("../assets/fonts/Hack-Bold.ttf");

/// Font family for bold text of the editor and preview, monospace or not.
pub fn bold_family(mono: bool) -> egui::FontFamily {
    egui::FontFamily::Name(if mono { "syspad-bold-mono" } else { "syspad-bold" }.into())
}

/// egui's fonts plus the editor families, with the user's font first in those, and the bold families.
pub fn definitions(user: Option<(Vec<u8>, u32)>, user_bold: Option<(Vec<u8>, u32)>) -> egui::FontDefinitions {
    definitions_with(user, user_bold, [UBUNTU_BOLD, HACK_BOLD])
}

/// `definitions` with these bundled bold faces, proportional then monospace.
fn definitions_with(user: Option<(Vec<u8>, u32)>, user_bold: Option<(Vec<u8>, u32)>, bundled: [&'static [u8]; 2]) -> egui::FontDefinitions {
    let mut defs = definitions_of(user);
    let user_bold = user_bold.filter(|(d, i)| usable(d, *i));
    if let Some((bytes, index)) = user_bold.clone() {
        let mut data = egui::FontData::from_owned(bytes);
        data.index = index;
        defs.font_data.insert(USER_BOLD.into(), data.into());
    }
    for (mono, (name, bytes)) in [(false, ("Ubuntu-Bold", bundled[0])), (true, ("Hack-Bold", bundled[1]))] {
        // The bold face first, then the regular family for missing glyphs and icons.
        let mut fonts = defs.families.get(&editor_family(mono)).cloned().unwrap_or_default();
        if user_bold.is_some() {
            fonts.insert(0, USER_BOLD.into());
        } else if usable(bytes, 0) {
            defs.font_data.insert(name.into(), egui::FontData::from_static(bytes).into());
            fonts.insert(0, name.into());
        }
        defs.families.insert(bold_family(mono), fonts);
    }
    defs
}

fn definitions_of(user: Option<(Vec<u8>, u32)>) -> egui::FontDefinitions {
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
            let defs = definitions(user, None);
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
        let defs = definitions(Some((hack(), 0)), None);
        for family in [editor_family(false), editor_family(true)] {
            assert_eq!(defs.families[&family][0], USER_FONT);
        }
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            assert_ne!(defs.families[&family][0], USER_FONT);
        }
        let plain = definitions(None, None);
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

    fn hack_bold() -> Vec<u8> {
        HACK_BOLD.to_vec()
    }

    #[test]
    fn bold_face_of_the_chosen_family() {
        let fonts = SystemFonts::from_data(vec![hack(), hack_bold()]);
        let (data, _) = fonts.bold_data("Hack").expect("Hack has a bold face");
        assert_eq!(data.len(), HACK_BOLD.len());
        let defs = definitions(Some((hack(), 0)), Some((data, 0)));
        assert_eq!(defs.families[&bold_family(false)][0], USER_BOLD);
        assert_eq!(defs.families[&bold_family(true)][0], USER_BOLD);
    }

    #[test]
    fn bold_falls_back_to_the_bundled_one() {
        // Only a regular face: no bold from the system.
        assert!(SystemFonts::from_data(vec![hack()]).bold_data("Hack").is_none());
        let defs = definitions(Some((hack(), 0)), None);
        assert_eq!(defs.families[&bold_family(false)][0], "Ubuntu-Bold");
        assert_eq!(defs.families[&bold_family(true)][0], "Hack-Bold");
        // Then the regular family, for glyphs the bold face lacks and for icons.
        assert!(defs.families[&bold_family(true)].iter().any(|f| f == ICONS));
    }

    #[test]
    fn hack_bold_keeps_the_width() {
        use skrifa::MetadataProvider;
        let advance = |data: &[u8], c: char| {
            let font = skrifa::FontRef::new(data).unwrap();
            let glyph = font.charmap().map(c).unwrap();
            font.glyph_metrics(skrifa::instance::Size::unscaled(), skrifa::instance::LocationRef::default()).advance_width(glyph)
        };
        for c in ['M', 'i', '*', ' '] {
            assert_eq!(advance(&hack(), c), advance(HACK_BOLD, c), "{c:?}");
        }
    }

    #[test]
    fn unusable_bold_falls_back_to_regular() {
        let defs = definitions_with(None, None, [b"not a font".as_slice(), b"nor this".as_slice()]);
        for mono in [false, true] {
            assert_eq!(defs.families[&bold_family(mono)], defs.families[&editor_family(mono)]);
        }
    }

    #[test]
    fn bundled_fonts_have_licences() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts");
        for file in ["Ubuntu-Bold.ttf", "UFL.txt", "Hack-Bold.ttf", "Hack-LICENSE.md"] {
            assert!(dir.join(file).is_file(), "{file} is missing");
        }
        assert!(usable(UBUNTU_BOLD, 0) && usable(HACK_BOLD, 0));
        let readme = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")).unwrap();
        assert!(readme.contains("Ubuntu Bold") && readme.contains("Hack Bold"), "README names the bundled fonts");
    }
}

//! User preferences: the look of the window, kept for the computer, and git sync, kept next to the notes.

use std::path::{Path, PathBuf};

use crate::i18n::Lang;

pub const FILE_NAME: &str = ".syspad.conf";
pub const DEFAULT_SIZE: f32 = 13.0;
pub const MIN_SIZE: f32 = 8.0;
pub const MAX_SIZE: f32 = 32.0;
/// Minutes between two git syncs, and the allowed range.
pub const DEFAULT_SYNC_MINUTES: u32 = 5;
pub const SYNC_MINUTES: std::ops::RangeInclusive<u32> = 1..=1440;
/// Seconds a git command may run, and the allowed range.
pub const DEFAULT_GIT_TIMEOUT: u32 = 60;
pub const GIT_TIMEOUT: std::ops::RangeInclusive<u32> = 10..=600;

/// Colors of the window: those of the system, or always light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// Language of the interface: the system's, or one chosen in Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Language {
    #[default]
    System,
    Fixed(Lang),
}

impl Language {
    pub fn name(self) -> &'static str {
        match self {
            Language::System => "system",
            Language::Fixed(lang) => lang.tag(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub font_size: f32,
    /// A system font family, or None for the built-in fonts.
    pub font_family: Option<String>,
    /// The outline of headings shows at the right of the note.
    pub outline: bool,
    /// The Note's metadata editor shows at the right of the note.
    pub metadata: bool,
    /// The editor shows the number of each line at its left.
    pub line_numbers: bool,
    /// The notes folder is synced with its git upstream.
    pub git_sync: bool,
    pub git_sync_interval: u32,
    pub git_timeout: u32,
    pub theme: Theme,
    pub language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: DEFAULT_SIZE,
            font_family: None,
            outline: true,
            metadata: false,
            line_numbers: false,
            git_sync: false,
            git_sync_interval: DEFAULT_SYNC_MINUTES,
            git_timeout: DEFAULT_GIT_TIMEOUT,
            theme: Theme::System,
            language: Language::System,
        }
    }
}

/// Keys of the look of the window, kept for the whole computer. The others belong to the notes folder.
pub const LOOK_KEYS: [&str; 7] = ["font_size", "font_family", "outline", "metadata", "line_numbers", "theme", "language"];

/// True if the text sets any part of the look.
pub fn has_look(text: &str) -> bool {
    text.lines().any(|l| l.split_once('=').is_some_and(|(k, _)| LOOK_KEYS.contains(&k.trim())))
}

impl Settings {
    /// Reads `key = value` lines from a file. A missing file gives the defaults.
    pub fn load(file: &Path) -> Self {
        Self::parse(&std::fs::read_to_string(file).unwrap_or_default())
    }

    /// Reads `key = value` lines. Unknown keys and bad values are skipped.
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim();
            match key.trim() {
                "font_size" => {
                    // NaN and infinity parse fine but would break every text size.
                    if let Some(size) = value.parse::<f32>().ok().filter(|v| v.is_finite()) {
                        s.font_size = size.clamp(MIN_SIZE, MAX_SIZE);
                    }
                }
                "font_family" => s.font_family = (!value.is_empty()).then(|| value.to_string()),
                "outline" => s.outline = value != "false",
                "metadata" => s.metadata = value == "true",
                "line_numbers" => s.line_numbers = value == "true",
                // Only an explicit true turns sync on: it sends notes to a server.
                "git_sync" => s.git_sync = value == "true",
                "git_sync_interval" => s.git_sync_interval = in_range(value, SYNC_MINUTES, DEFAULT_SYNC_MINUTES),
                "git_timeout" => s.git_timeout = in_range(value, GIT_TIMEOUT, DEFAULT_GIT_TIMEOUT),
                "theme" => {
                    s.theme = match value {
                        "light" => Theme::Light,
                        "dark" => Theme::Dark,
                        _ => Theme::System,
                    }
                }
                // An unknown tag follows the system, like a bad theme.
                "language" => s.language = Lang::from_tag(value).map_or(Language::System, Language::Fixed),
                _ => {}
            }
        }
        s
    }

    /// Writes every setting to one file.
    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        self.write(file, &format!("{}{}", self.look_text(), self.folder_text()))
    }

    /// Writes the settings of the notes folder only.
    pub fn save_folder(&self, file: &Path) -> std::io::Result<()> {
        self.write(file, &self.folder_text())
    }

    fn write(&self, file: &Path, text: &str) -> std::io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(file, text)
    }

    /// The lines of the look, as in `LOOK_KEYS`.
    pub fn look_text(&self) -> String {
        let family = self.font_family.as_deref().unwrap_or("");
        format!(
            "font_size = {}\nfont_family = {family}\noutline = {}\nmetadata = {}\nline_numbers = {}\ntheme = {}\nlanguage = {}\n",
            self.font_size,
            self.outline,
            self.metadata,
            self.line_numbers,
            self.theme.name(),
            self.language.name()
        )
    }

    /// The lines of the notes folder: git sync and its timing.
    pub fn folder_text(&self) -> String {
        format!("git_sync = {}\ngit_sync_interval = {}\ngit_timeout = {}\n", self.git_sync, self.git_sync_interval, self.git_timeout)
    }

    /// These settings with the look of `other`.
    pub fn with_look_of(&self, other: &Settings) -> Settings {
        Settings {
            font_size: other.font_size,
            font_family: other.font_family.clone(),
            outline: other.outline,
            metadata: other.metadata,
            line_numbers: other.line_numbers,
            theme: other.theme,
            language: other.language,
            ..self.clone()
        }
    }

    /// Changes the font size by `delta` points, within the limits.
    pub fn step_size(&mut self, delta: f32) {
        self.font_size = (self.font_size + delta).clamp(MIN_SIZE, MAX_SIZE);
    }
}

/// The number in the value if it is in the range, else the default.
fn in_range(value: &str, range: std::ops::RangeInclusive<u32>, default: u32) -> u32 {
    value.parse().ok().filter(|v| range.contains(v)).unwrap_or(default)
}

pub fn path(notes_dir: &Path) -> PathBuf {
    notes_dir.join(FILE_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_round_trips_and_bad_values_follow_the_system() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        for theme in [Theme::System, Theme::Light, Theme::Dark] {
            let s = Settings { theme, ..Settings::default() };
            s.save(&file).unwrap();
            assert_eq!(Settings::load(&file), s);
        }
        std::fs::write(&file, "theme = purple\n").unwrap();
        assert_eq!(Settings::load(&file).theme, Theme::System);
        assert_eq!(Settings::default().theme, Theme::System);
    }

    #[test]
    fn missing_file_gives_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(Settings::load(&path(tmp.path())), Settings::default());
    }

    #[test]
    fn outline_is_shown_unless_turned_off() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        std::fs::write(&file, "outline = false\n").unwrap();
        assert!(!Settings::load(&file).outline);
        std::fs::write(&file, "outline = maybe\n").unwrap();
        assert!(Settings::load(&file).outline);
    }

    #[test]
    fn metadata_editor_is_closed_unless_opened() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        assert!(!Settings::load(&file).metadata);
        std::fs::write(&file, "metadata = true\n").unwrap();
        assert!(Settings::load(&file).metadata);
    }

    #[test]
    fn line_numbers_are_off_unless_turned_on() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE_NAME);
        assert!(!Settings::load(&file).line_numbers);
        std::fs::write(&file, "line_numbers = yes\n").unwrap();
        assert!(!Settings::load(&file).line_numbers);
        let s = Settings { line_numbers: true, ..Settings::default() };
        s.save(&file).unwrap();
        assert!(std::fs::read_to_string(&file).unwrap().contains("line_numbers = true\n"));
        assert!(Settings::load(&file).line_numbers);
    }

    #[test]
    fn save_then_load_round_trips() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(&tmp.path().join("notes"));
        let s = Settings { font_size: 17.0, font_family: Some("DejaVu Sans Mono".into()), outline: false, metadata: true, ..Settings::default() };
        s.save(&file).unwrap();
        assert_eq!(Settings::load(&file), s);
    }

    #[test]
    fn bad_lines_are_ignored_and_size_is_clamped() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        std::fs::write(&file, "junk\nfont_size = 99\nfont_family =  \nother = 1\n").unwrap();
        assert_eq!(Settings::load(&file), Settings { font_size: MAX_SIZE, font_family: None, outline: true, ..Settings::default() });
    }

    #[test]
    fn non_finite_size_is_ignored() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        std::fs::write(&file, "font_size = NaN\n").unwrap();
        assert_eq!(Settings::load(&file).font_size, DEFAULT_SIZE);
        std::fs::write(&file, "font_size = inf\n").unwrap();
        assert_eq!(Settings::load(&file).font_size, DEFAULT_SIZE);
    }

    #[test]
    fn git_sync_round_trips() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        let s = Settings { git_sync: true, git_sync_interval: 15, git_timeout: 120, ..Settings::default() };
        s.save(&file).unwrap();
        assert_eq!(Settings::load(&file), s);
    }

    #[test]
    fn git_sync_is_off_by_default_and_only_true_turns_it_on() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        assert!(!Settings::default().git_sync);
        std::fs::write(&file, "git_sync = yes\n").unwrap();
        assert!(!Settings::load(&file).git_sync);
        std::fs::write(&file, "git_sync = true\n").unwrap();
        assert!(Settings::load(&file).git_sync);
    }

    #[test]
    fn git_timing_is_read() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        std::fs::write(&file, "git_sync_interval = 15\ngit_timeout = 120\n").unwrap();
        let s = Settings::load(&file);
        assert_eq!((s.git_sync_interval, s.git_timeout), (15, 120));
    }

    #[test]
    fn bad_git_timing_uses_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        let defaults = (DEFAULT_SYNC_MINUTES, DEFAULT_GIT_TIMEOUT);
        assert_eq!(defaults, (5, 60));
        for text in ["git_sync_interval = 0\ngit_timeout = soon\n", "git_sync_interval = 1441\ngit_timeout = 9\n", "git_timeout = 601\n"] {
            std::fs::write(&file, text).unwrap();
            let s = Settings::load(&file);
            assert_eq!((s.git_sync_interval, s.git_timeout), defaults, "{text}");
        }
        std::fs::write(&file, "git_sync_interval = 1\ngit_timeout = 10\n").unwrap();
        let s = Settings::load(&file);
        assert_eq!((s.git_sync_interval, s.git_timeout), (1, 10));
        std::fs::write(&file, "git_sync_interval = 1440\ngit_timeout = 600\n").unwrap();
        let s = Settings::load(&file);
        assert_eq!((s.git_sync_interval, s.git_timeout), (1440, 600));
    }

    #[test]
    fn look_and_git_keys_are_kept_apart() {
        let s = Settings { font_size: 17.0, theme: Theme::Dark, line_numbers: true, git_sync: true, git_timeout: 120, ..Settings::default() };
        let (look, folder) = (s.look_text(), s.folder_text());
        for key in LOOK_KEYS {
            assert!(look.contains(&format!("{key} = ")), "{key}");
            assert!(!folder.contains(&format!("{key} = ")), "{key}");
        }
        assert!(!look.contains("git_"));
        assert!(folder.contains("git_sync = true\n") && folder.contains("git_timeout = 120\n"));
        assert!(has_look(&look) && !has_look(&folder) && !has_look("notes = /srv\n"));
        // Only the look is taken from the other settings.
        let other = Settings::parse(&look);
        let mixed = Settings::default().with_look_of(&other);
        assert_eq!((mixed.font_size, mixed.theme, mixed.line_numbers, mixed.git_sync), (17.0, Theme::Dark, true, false));
        assert_eq!(Settings::parse(&format!("{look}{folder}")), s);
    }

    #[test]
    fn step_changes_size_within_limits() {
        let mut s = Settings::default();
        s.step_size(1.0);
        assert_eq!(s.font_size, DEFAULT_SIZE + 1.0);
        s.font_size = MIN_SIZE;
        s.step_size(-1.0);
        assert_eq!(s.font_size, MIN_SIZE);
    }

    #[test]
    fn language_round_trips() {
        let tmp = tempfile::tempdir().unwrap();
        let file = path(tmp.path());
        let s = Settings { language: Language::Fixed(Lang::Es), ..Settings::default() };
        s.save(&file).unwrap();
        assert!(std::fs::read_to_string(&file).unwrap().contains("language = es\n"));
        assert_eq!(Settings::load(&file).language, Language::Fixed(Lang::Es));
        for lang in Lang::ALL {
            let s = Settings { language: Language::Fixed(lang), ..Settings::default() };
            assert_eq!(Settings::parse(&s.look_text()).language, Language::Fixed(lang), "{}", lang.tag());
        }
        assert!(Settings::default().look_text().contains("language = system\n"));
    }

    #[test]
    fn language_is_a_look_key() {
        let s = Settings { language: Language::Fixed(Lang::PtBr), ..Settings::default() };
        assert!(LOOK_KEYS.contains(&"language"));
        assert!(s.look_text().contains("language = pt-BR\n"));
        assert!(!s.folder_text().contains("language"));
        assert!(has_look("language = es\n"));
        assert_eq!(Settings::default().with_look_of(&s).language, Language::Fixed(Lang::PtBr));
    }

    #[test]
    fn unknown_language_means_system() {
        for value in ["xx", "ES", "pt", "pt-br", " "] {
            assert_eq!(Settings::parse(&format!("language = {value}\n")).language, Language::System, "{value}");
        }
    }

    #[test]
    fn missing_language_means_system() {
        assert_eq!(Settings::parse("theme = dark\n").language, Language::System);
        assert_eq!(Settings::default().language, Language::System);
    }
}

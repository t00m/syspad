//! User preferences kept in a small text file next to the notes.

use std::path::{Path, PathBuf};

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
        }
    }
}

impl Settings {
    /// Reads `key = value` lines. Unknown keys and bad values are skipped.
    pub fn load(file: &Path) -> Self {
        let mut s = Self::default();
        let Ok(text) = std::fs::read_to_string(file) else { return s };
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
                _ => {}
            }
        }
        s
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let family = self.font_family.as_deref().unwrap_or("");
        let text = format!(
            "font_size = {}\nfont_family = {family}\noutline = {}\nmetadata = {}\nline_numbers = {}\ntheme = {}\ngit_sync = {}\ngit_sync_interval = {}\ngit_timeout = {}\n",
            self.font_size,
            self.outline,
            self.metadata,
            self.line_numbers,
            self.theme.name(),
            self.git_sync,
            self.git_sync_interval,
            self.git_timeout
        );
        std::fs::write(file, text)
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
    fn step_changes_size_within_limits() {
        let mut s = Settings::default();
        s.step_size(1.0);
        assert_eq!(s.font_size, DEFAULT_SIZE + 1.0);
        s.font_size = MIN_SIZE;
        s.step_size(-1.0);
        assert_eq!(s.font_size, MIN_SIZE);
    }
}

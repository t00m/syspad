//! The window as it was left: its size, the widths of its side panels and the notes open in tabs.
//! Kept per computer in `.syspad.layout` of the notes folder, which sync leaves out.

use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = ".syspad.layout";

/// Sizes outside these bounds are ignored, so a broken file can't hide the window.
const MIN_WINDOW: f32 = 400.0;
const MAX_WINDOW: f32 = 10000.0;
const MIN_PANEL: f32 = 100.0;
const MAX_PANEL: f32 = 3000.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layout {
    pub window: Option<[f32; 2]>,
    pub sidebar: Option<f32>,
    pub outline: Option<f32>,
    pub metadata: Option<f32>,
    /// File names of the notes open in tabs, in order.
    pub tabs: Vec<String>,
    /// The tab that was active.
    pub active: usize,
    /// The regex toggles of the find bar and of the notes search.
    pub find_regex: bool,
    pub search_regex: bool,
    /// The notes show as a tree while browsing, or in a search. Off is the default layout, a list by day.
    pub browse_tree: bool,
    pub search_tree: bool,
    /// Name of the last pasted picture, without `.png`, so the next one goes on with its series.
    pub last_picture: Option<String>,
}

pub fn path(notes_dir: &Path) -> PathBuf {
    notes_dir.join(FILE_NAME)
}

fn width(value: &str) -> Option<f32> {
    value.parse::<f32>().ok().filter(|w| (MIN_PANEL..=MAX_PANEL).contains(w))
}

fn size(value: &str) -> Option<[f32; 2]> {
    let (w, h) = value.split_once('x')?;
    let ok = |v: &str| v.trim().parse::<f32>().ok().filter(|v| (MIN_WINDOW..=MAX_WINDOW).contains(v));
    Some([ok(w)?, ok(h)?])
}

/// A plain note file name: no folders, so a file can't point outside the notes folder.
fn plain(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\']) && name.ends_with(".md")
}

/// A plain picture name: no folders and not hidden.
fn picture(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\'])
}

impl Layout {
    pub fn load(notes_dir: &Path) -> Self {
        Self::parse(&std::fs::read_to_string(path(notes_dir)).unwrap_or_default())
    }

    /// Reads `key = value` lines. Unknown keys and bad values are skipped.
    pub fn parse(text: &str) -> Self {
        let mut l = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim();
            match key.trim() {
                "window" => l.window = size(value),
                "sidebar" => l.sidebar = width(value),
                "outline" => l.outline = width(value),
                "metadata" => l.metadata = width(value),
                "tab" if plain(value) => l.tabs.push(value.to_string()),
                "active" => l.active = value.parse().unwrap_or(0),
                "find_regex" => l.find_regex = value == "on",
                "search_regex" => l.search_regex = value == "on",
                "browse_tree" => l.browse_tree = value == "on",
                "search_tree" => l.search_tree = value == "on",
                "last_picture" if picture(value) => l.last_picture = Some(value.to_string()),
                _ => {}
            }
        }
        l.active = l.active.min(l.tabs.len().saturating_sub(1));
        l
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        if let Some([w, h]) = self.window {
            out.push_str(&format!("window = {}x{}\n", w.round(), h.round()));
        }
        for (key, value) in [("sidebar", self.sidebar), ("outline", self.outline), ("metadata", self.metadata)] {
            if let Some(v) = value {
                out.push_str(&format!("{key} = {}\n", v.round()));
            }
        }
        for tab in &self.tabs {
            out.push_str(&format!("tab = {tab}\n"));
        }
        if !self.tabs.is_empty() {
            out.push_str(&format!("active = {}\n", self.active));
        }
        let toggles = [
            ("find_regex", self.find_regex),
            ("search_regex", self.search_regex),
            ("browse_tree", self.browse_tree),
            ("search_tree", self.search_tree),
        ];
        for (key, on) in toggles {
            if on {
                out.push_str(&format!("{key} = on\n"));
            }
        }
        if let Some(name) = &self.last_picture {
            out.push_str(&format!("last_picture = {name}\n"));
        }
        out
    }

    /// Writes the file, if the notes folder exists. Nothing is created for a folder that isn't there.
    pub fn save(&self, notes_dir: &Path) -> std::io::Result<()> {
        if !notes_dir.is_dir() {
            return Ok(());
        }
        std::fs::write(path(notes_dir), self.render())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_round_trips() {
        let l = Layout {
            window: Some([1280.0, 800.0]),
            sidebar: Some(320.0),
            outline: Some(250.0),
            metadata: None,
            tabs: vec!["20261201_090000-infra.md".into(), "20261202_100000-db.md".into()],
            active: 1,
            find_regex: true,
            search_regex: false,
            browse_tree: true,
            search_tree: true,
            last_picture: Some("disk-02".into()),
        };
        let tmp = tempfile::tempdir().unwrap();
        l.save(tmp.path()).unwrap();
        assert_eq!(Layout::load(tmp.path()), l);
    }

    #[test]
    fn bad_values_are_skipped() {
        let l = Layout::parse("window = 10x10\nsidebar = -5\noutline = abc\ntab = ../etc/passwd\ntab = .hidden.md\ntab = a.md\nactive = 9\n");
        assert_eq!(l, Layout { tabs: vec!["a.md".into()], ..Default::default() });
    }

    #[test]
    fn keeps_last_picture() {
        let l = Layout { last_picture: Some("db01-patch-1".into()), ..Default::default() };
        assert!(l.render().contains("last_picture = db01-patch-1\n"));
        assert_eq!(Layout::parse(&l.render()), l);
        for bad in ["../x", "a/b", "a\\b", ".hidden", ""] {
            assert_eq!(Layout::parse(&format!("last_picture = {bad}\n")).last_picture, None, "{bad}");
        }
    }

    #[test]
    fn a_missing_folder_gets_no_file() {
        let tmp = tempfile::tempdir().unwrap();
        let gone = tmp.path().join("gone");
        Layout::default().save(&gone).unwrap();
        assert!(!gone.exists());
    }
}

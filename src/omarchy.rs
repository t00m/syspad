//! The Omarchy desktop: the colours of its current theme, and whether it is there at all.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub type Rgb = [u8; 3];

/// The colours of a theme that syspad uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub dark: bool,
    pub background: Rgb,
    pub foreground: Rgb,
    pub bright: Rgb,
    pub accent: Rgb,
    pub link: Rgb,
}

/// Places of `colors.toml`, the newest Omarchy first.
pub fn theme_files(env: impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let absolute = |name: &str| env(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let home = absolute("HOME");
    let under = |var: &str, rest: &str| absolute(var).or_else(|| home.as_ref().map(|h| h.join(rest)));
    let bases = [under("XDG_STATE_HOME", ".local/state"), under("XDG_CONFIG_HOME", ".config")];
    bases.into_iter().flatten().map(|b| b.join("omarchy/current/theme/colors.toml")).collect()
}

/// The theme in the first of these files that holds one. None on other desktops, and while Omarchy swaps themes.
pub fn load(files: &[PathBuf]) -> Option<Theme> {
    files.iter().find_map(|f| parse(&std::fs::read_to_string(f).ok()?))
}

/// Reads the `key = "value"` lines of `colors.toml`.
pub fn parse(text: &str) -> Option<Theme> {
    let value = |key: &str| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim() == key).then(|| v.trim().strip_prefix('"')?.split_once('"').map(|(v, _)| v)).flatten()
        })
    };
    let colour = |key: &str| value(key).and_then(hex);
    let (background, foreground) = (colour("background")?, colour("foreground")?);
    let accent = colour("accent").unwrap_or(foreground);
    let light = |c: Rgb| c.iter().map(|v| u32::from(*v)).sum::<u32>();
    // Themes without a mode say it with their colours.
    let dark = value("mode").map_or(light(background) < light(foreground), |m| m != "light");
    Some(Theme {
        dark,
        background,
        foreground,
        bright: colour("bright_foreground").unwrap_or(foreground),
        accent,
        link: colour("blue").unwrap_or(accent),
    })
}

fn hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6 && d.is_ascii())?;
    let part = |i: usize| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

/// Full path of a program in `PATH`.
pub fn program(name: &str, env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    std::env::split_paths(&env("PATH")?).map(|d| d.join(name)).find(|p| is_program(p))
}

#[cfg(unix)]
fn is_program(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_program(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKYO: &str = "mode = \"dark\"\n\naccent = \"#7aa2f7\"\nbackground = \"#1a1b26\"\ndark_background = \"#13141c\"\nforeground = \"#a9b1d6\"\nbright_foreground = \"#c0caf5\"\nblue = \"#7aa2f7\" # note\n";

    #[test]
    fn reads_the_colours() {
        let t = parse(TOKYO).unwrap();
        assert!(t.dark);
        assert_eq!((t.background, t.foreground, t.bright), ([0x1a, 0x1b, 0x26], [0xa9, 0xb1, 0xd6], [0xc0, 0xca, 0xf5]));
        assert_eq!((t.accent, t.link), ([0x7a, 0xa2, 0xf7], [0x7a, 0xa2, 0xf7]));
    }

    #[test]
    fn mode_comes_from_the_colours_when_missing() {
        assert!(!parse("background = \"#ffffff\"\nforeground = \"#000000\"\n").unwrap().dark);
        assert!(parse("background = \"#000000\"\nforeground = \"#ffffff\"\n").unwrap().dark);
        assert!(!parse("mode = \"light\"\nbackground = \"#000000\"\nforeground = \"#ffffff\"\n").unwrap().dark);
    }

    #[test]
    fn a_broken_file_is_no_theme() {
        for text in ["", "background = \"#ffffff\"", "background = \"#fff\"\nforeground = \"#000000\"", "background = #ffffff\nforeground = \"#000000\"", "background = \"#ffé12\"\nforeground = \"#000000\""] {
            assert_eq!(parse(text), None, "{text}");
        }
    }

    #[test]
    fn looks_in_the_state_folder_then_in_the_old_place() {
        let env = |k: &str| (k == "HOME").then(|| OsString::from("/home/ana"));
        let files = theme_files(env);
        assert_eq!(files, [
            PathBuf::from("/home/ana/.local/state/omarchy/current/theme/colors.toml"),
            PathBuf::from("/home/ana/.config/omarchy/current/theme/colors.toml"),
        ]);
        let tmp = tempfile::tempdir().unwrap();
        let (new, old) = (tmp.path().join("new"), tmp.path().join("old"));
        std::fs::write(&old, TOKYO).unwrap();
        assert!(load(&[new.clone(), old.clone()]).is_some());
        assert_eq!(load(&[new]), None);
    }

    #[cfg(unix)]
    #[test]
    fn finds_programs_only() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("tool");
        std::fs::write(&path, "#!/bin/sh\n").unwrap();
        let dir = tmp.path().as_os_str().to_os_string();
        let env = |k: &str| (k == "PATH").then(|| dir.clone());
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(program("tool", env), None);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(program("tool", env), Some(path));
    }
}

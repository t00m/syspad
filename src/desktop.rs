//! The desktop entry and icons that show syspad's icon on Linux.
//! On Wayland a window can't carry its icon: the desktop takes it from `syspad.desktop`.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const ENTRY: &str = include_str!("../assets/syspad.desktop");
/// Marks an entry that syspad wrote itself, so it can follow the program when it moves.
const MARK: &str = "X-Syspad-Written=true";

/// Icons as desktops look for them, under `icons/hicolor`.
pub const ICONS: &[(&str, &[u8])] = &[
    ("scalable/apps/syspad.svg", include_bytes!("../assets/icon.svg")),
    ("16x16/apps/syspad.png", include_bytes!("../assets/icons/16.png")),
    ("24x24/apps/syspad.png", include_bytes!("../assets/icons/24.png")),
    ("32x32/apps/syspad.png", include_bytes!("../assets/icons/32.png")),
    ("48x48/apps/syspad.png", include_bytes!("../assets/icons/48.png")),
    ("64x64/apps/syspad.png", include_bytes!("../assets/icons/64.png")),
    ("128x128/apps/syspad.png", include_bytes!("../assets/icons/128.png")),
    ("256x256/apps/syspad.png", include_bytes!("../assets/icon.png")),
];

/// The user's data folder and the system ones, as the XDG base directory rules give them.
pub fn data_dirs(env: impl Fn(&str) -> Option<OsString>) -> Option<(PathBuf, Vec<PathBuf>)> {
    let absolute = |p: PathBuf| p.is_absolute().then_some(p);
    let home = env("XDG_DATA_HOME")
        .and_then(|v| absolute(PathBuf::from(v)))
        .or_else(|| env("HOME").and_then(|h| absolute(PathBuf::from(h).join(".local/share"))))?;
    let mut system: Vec<PathBuf> = env("XDG_DATA_DIRS")
        .map(|v| std::env::split_paths(&v).filter(|p| p.is_absolute()).collect())
        .unwrap_or_default();
    if system.is_empty() {
        system = vec![PathBuf::from("/usr/local/share"), PathBuf::from("/usr/share")];
    }
    Some((home, system))
}

/// The entry for the program at `exe`, or None for a path a desktop entry can't hold.
fn entry_for(exe: &Path) -> Option<String> {
    let exe = exe.to_str()?;
    if exe.contains(['"', '`', '$', '\\', '%', '|', '&', '\n', '\r']) {
        return None;
    }
    Some(ENTRY.replace("@BIN@", exe).replacen("[Desktop Entry]\n", &format!("[Desktop Entry]\n{MARK}\n"), 1))
}

/// Writes the entry and the icons to the user's data folder `home` when no desktop entry for syspad is found.
/// An entry syspad wrote for a program that has moved is written again. Returns true when it wrote.
pub fn add_entry(home: &Path, system: &[PathBuf], exe: &Path) -> io::Result<bool> {
    let Some(wanted) = entry_for(exe) else { return Ok(false) };
    let file = home.join("applications/syspad.desktop");
    match fs::read_to_string(&file) {
        Ok(own) if !own.contains(MARK) || own == wanted => return Ok(false),
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if system.iter().any(|d| d.join("applications/syspad.desktop").is_file()) {
                return Ok(false);
            }
        }
        Err(e) => return Err(e),
    }
    let icons = home.join("icons/hicolor");
    for (name, bytes) in ICONS {
        let path = icons.join(name);
        // Icons put there by an install script or by hand stay.
        if !path.exists() {
            fs::create_dir_all(path.parent().unwrap_or(&icons))?;
            fs::write(&path, bytes)?;
        }
    }
    fs::create_dir_all(home.join("applications"))?;
    crate::store::write_atomic(&file, &wanted)?;
    Ok(true)
}

/// The program as the desktop should start it. An AppImage runs from a temporary folder, so its own file is used.
pub fn program(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let exe = env("APPIMAGE").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::current_exe().ok())?;
    // A build in a source tree is not worth a menu entry.
    if exe.ancestors().skip(1).any(|a| a.join("Cargo.toml").is_file()) {
        return None;
    }
    Some(exe)
}

/// Adds the desktop entry for this program if the desktop has none. Errors are ignored: it is only for the icon.
pub fn add_for_user() {
    let env = |k: &str| std::env::var_os(k);
    if let (Some((home, system)), Some(exe)) = (data_dirs(env), program(env)) {
        let _ = add_entry(&home, &system, &exe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dirs_follow_xdg() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|p| p.0 == k).map(|p| OsString::from(p.1));
        let (home, system) = data_dirs(env(&[("HOME", "/home/ana")])).unwrap();
        assert_eq!(home, PathBuf::from("/home/ana/.local/share"));
        assert_eq!(system, [PathBuf::from("/usr/local/share"), PathBuf::from("/usr/share")]);
        let (home, system) = data_dirs(env(&[("HOME", "/home/ana"), ("XDG_DATA_HOME", "/data"), ("XDG_DATA_DIRS", "/opt/share:rel")])).unwrap();
        assert_eq!(home, PathBuf::from("/data"));
        assert_eq!(system, [PathBuf::from("/opt/share")]);
        assert!(data_dirs(env(&[])).is_none());
    }

    #[test]
    fn writes_the_entry_and_icons_once() {
        let tmp = tempfile::tempdir().unwrap();
        let (home, system) = (tmp.path().join("home"), vec![tmp.path().join("usr")]);
        let exe = PathBuf::from("/opt/apps/syspad-1.5.0-x86_64.AppImage");
        assert!(add_entry(&home, &system, &exe).unwrap());
        let text = fs::read_to_string(home.join("applications/syspad.desktop")).unwrap();
        assert!(text.starts_with("[Desktop Entry]\nX-Syspad-Written=true\n"));
        assert!(text.contains("Exec=\"/opt/apps/syspad-1.5.0-x86_64.AppImage\" %F\n"));
        assert!(text.contains("Icon=syspad\n"));
        for (name, bytes) in ICONS {
            assert_eq!(fs::read(home.join("icons/hicolor").join(name)).unwrap(), *bytes);
        }
        assert!(!add_entry(&home, &system, &exe).unwrap());
        // The program moved: the entry follows it.
        let moved = PathBuf::from("/home/ana/Apps/syspad.AppImage");
        assert!(add_entry(&home, &system, &moved).unwrap());
        assert!(fs::read_to_string(home.join("applications/syspad.desktop")).unwrap().contains("TryExec=/home/ana/Apps/syspad.AppImage\n"));
    }

    #[test]
    fn leaves_other_entries_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let (home, usr) = (tmp.path().join("home"), tmp.path().join("usr"));
        let exe = PathBuf::from("/opt/syspad");
        // Installed by a package.
        fs::create_dir_all(usr.join("applications")).unwrap();
        fs::write(usr.join("applications/syspad.desktop"), "x").unwrap();
        assert!(!add_entry(&home, std::slice::from_ref(&usr), &exe).unwrap());
        assert!(!home.exists());
        // Installed by scripts/install.sh or written by hand.
        fs::create_dir_all(home.join("applications")).unwrap();
        fs::write(home.join("applications/syspad.desktop"), "mine").unwrap();
        assert!(!add_entry(&home, &[], &exe).unwrap());
        assert_eq!(fs::read_to_string(home.join("applications/syspad.desktop")).unwrap(), "mine");
        // A path with characters that mean something in an entry.
        assert!(!add_entry(&tmp.path().join("other"), &[], Path::new("/opt/100%/syspad")).unwrap());
    }

    #[test]
    fn a_build_in_the_source_tree_gets_no_entry() {
        assert_eq!(program(|_| None), None);
        assert_eq!(program(|k| (k == "APPIMAGE").then(|| OsString::from("/opt/syspad.AppImage"))), Some(PathBuf::from("/opt/syspad.AppImage")));
    }
}

//! Checks the desktop entry template that the packages and `scripts/install.sh` install.

const ENTRY: &str = include_str!("../assets/syspad.desktop");

/// The lines of one `[group]`, without the group line.
fn group(name: &str) -> Vec<&'static str> {
    let header = format!("[{name}]");
    ENTRY.lines().skip_while(|l| *l != header).skip(1).take_while(|l| !l.starts_with('[')).collect()
}

#[test]
fn exec_passes_files() {
    let main = group("Desktop Entry");
    assert!(main.contains(&"Exec=\"@BIN@\" %F"), "{main:?}");
}

#[test]
fn declares_text_types() {
    assert!(group("Desktop Entry").contains(&"MimeType=text/plain;text/markdown;"));
}

#[test]
fn import_action() {
    assert!(group("Desktop Entry").contains(&"Actions=import;"));
    let action = group("Desktop Action import");
    assert!(action.contains(&"Name=Import into syspad"), "{action:?}");
    assert!(action.contains(&"Exec=\"@BIN@\" --import"), "{action:?}");
}

#[test]
fn edit_entry_opens_files_in_place() {
    let entry = include_str!("../assets/syspad-edit.desktop");
    for line in ["Exec=\"@BIN@\" --edit %F", "MimeType=text/plain;text/markdown;", "NoDisplay=true"] {
        assert!(entry.lines().any(|l| l == line), "{line}");
    }
}

#[test]
fn the_arch_package_has_the_same_version() {
    let build = include_str!("../packaging/arch/PKGBUILD");
    assert!(build.lines().any(|l| l == concat!("pkgver=", env!("CARGO_PKG_VERSION"))), "update packaging/arch/PKGBUILD");
}

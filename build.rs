//! Puts the icon and the version into the Windows program, and rebuilds when a translation is added.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    // rust-embed sees a new translation file only when the crate is built again.
    println!("cargo:rerun-if-changed=assets/i18n");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.compile().expect("the Windows resource compiler is needed for the icon");
    }
}

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;

use syspad::ui::SyspadApp;

/// The `notes` folder next to the executable.
pub fn notes_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.join("notes")))
        .unwrap_or_else(|| PathBuf::from("notes"))
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("syspad")
            .with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };
    let dir = notes_dir();
    eframe::run_native("syspad", options, Box::new(|_cc| Ok(Box::new(SyspadApp::new(dir)))))
}

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::cell::Cell;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use syspad::cli::{self, Command};
use syspad::folder::FolderConfig;
use syspad::import::{self, Start};
use syspad::store::NoteStore;
use syspad::ui::{now, SyspadApp};

fn main() -> ExitCode {
    match cli::parse(std::env::args_os().skip(1)) {
        Ok(Command::Help) => say(cli::USAGE, 0),
        Ok(Command::Version) => say(&format!("syspad {}\n", env!("CARGO_PKG_VERSION")), 0),
        Ok(Command::Window { notes }) => window(notes, Start::Plain),
        Ok(Command::Import { notes, project, files }) => {
            let folders = FolderConfig::of_program();
            let dir = notes_dir(notes, &folders);
            let base = std::env::current_dir().unwrap_or_default();
            let files: Vec<_> = files.iter().map(|f| import::absolute(&base, f)).collect();
            let outcome = import::run(&NoteStore::new(dir.clone()), now(), &project, &files);
            print(&outcome.stdout(), &outcome.stderr());
            window(Some(dir), Start::Imported(outcome))
        }
        Ok(Command::Pick { notes, project }) => window(notes, Start::Pick(project)),
        Ok(Command::Register) => registration(true),
        Ok(Command::Unregister) => registration(false),
        Ok(Command::Capture { notes, project }) => {
            let store = NoteStore::new(notes_dir(notes, &FolderConfig::of_program()));
            match cli::capture(&store, now(), &project, std::io::stdin().lock()) {
                Ok(meta) => say(&format!("{}\n", meta.path.display()), 0),
                Err(e) => say(&format!("syspad: can't save to {}: {e}\n", store.dir().display()), 1),
            }
        }
        Err(e) => say(&format!("syspad: {e}\nTry: syspad --help\n"), 2),
    }
}

/// The folder given on the command line, or the remembered one, or the default one.
fn notes_dir(given: Option<PathBuf>, folders: &FolderConfig) -> PathBuf {
    match given {
        Some(dir) => std::path::absolute(&dir).unwrap_or(dir),
        None => folders.load().unwrap_or_else(|| folders.default_dir()),
    }
}

/// Prints to standard output, or to standard error if the exit code is not 0.
fn say(text: &str, code: u8) -> ExitCode {
    #[cfg(windows)]
    attach_console();
    // A closed pipe is no reason to fail.
    let _ = if code == 0 { std::io::stdout().write_all(text.as_bytes()) } else { std::io::stderr().write_all(text.as_bytes()) };
    ExitCode::from(code)
}

/// Prints both texts, each to its own stream.
fn print(out: &str, err: &str) {
    #[cfg(windows)]
    attach_console();
    let _ = std::io::stdout().write_all(out.as_bytes());
    let _ = std::io::stderr().write_all(err.as_bytes());
}

/// Adds syspad to "Open with" in Windows Explorer, or removes it.
#[cfg(windows)]
fn registration(add: bool) -> ExitCode {
    let result = if add {
        std::env::current_exe().map_err(|e| format!("syspad: can't register: {e}")).and_then(|exe| syspad::register::register(&exe))
    } else {
        syspad::register::unregister()
    };
    match result {
        Ok(line) => say(&format!("{line}\n"), 0),
        Err(line) => say(&format!("{line}\n"), 1),
    }
}

/// The command line refuses these flags off Windows; this only keeps the match complete.
#[cfg(not(windows))]
fn registration(add: bool) -> ExitCode {
    say(&format!("syspad: --{}register only works on Windows\n", if add { "" } else { "un" }), 2)
}

/// A Windows program without a console can still print to the one it was started from.
#[cfg(windows)]
fn attach_console() {
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    const PARENT: u32 = u32::MAX;
    // With a redirected output there is already a place to print to.
    if std::io::stdout().as_raw_handle().is_null() {
        // SAFETY: takes no pointers; on failure it only returns 0.
        unsafe { AttachConsole(PARENT) };
    }
}

fn window(notes: Option<PathBuf>, start: Start) -> ExitCode {
    let code = start.exit_code();
    // The first renderer may fail before the app is made, so the start waits here until then.
    let start = Cell::new(Some(start));
    let folders = FolderConfig::of_program();
    let dir = notes_dir(notes, &folders);
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default();
    let opened = Cell::new(false);
    let open = |renderer| {
        let options = eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_title("syspad")
                // Desktops use it to find syspad.desktop and its icon.
                .with_app_id("syspad")
                .with_icon(icon.clone())
                .with_inner_size([1000.0, 700.0]),
            renderer,
            ..Default::default()
        };
        let app = |_cc: &eframe::CreationContext| {
            opened.set(true);
            let app = SyspadApp::with_folders(dir.clone(), folders.clone());
            let app = app.start(start.take().unwrap_or(Start::Plain));
            Ok(Box::new(app) as Box<dyn eframe::App>)
        };
        eframe::run_native("syspad", options, Box::new(app))
    };
    let mut result = open(eframe::Renderer::Wgpu);
    // Old graphics chips, such as the one in a Raspberry Pi 3, only have OpenGL ES 2.
    if result.is_err() && !opened.get() {
        result = open(eframe::Renderer::Glow);
    }
    match result {
        Ok(()) => ExitCode::from(code),
        Err(e) => say(&format!("syspad: can't open the window: {e}\n"), 1),
    }
}

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::cell::Cell;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use syspad::cli::{self, Command};
use syspad::folder::FolderConfig;
use syspad::import::{self, Start};
use syspad::instance::{self, Claim, Message, Server};
use syspad::store::NoteStore;
use syspad::ui::{now, SyspadApp};

fn main() -> ExitCode {
    match cli::parse(std::env::args_os().skip(1)) {
        Ok(Command::Help) => say(cli::USAGE, 0),
        Ok(Command::Version) => say(&format!("syspad {}\n", env!("CARGO_PKG_VERSION")), 0),
        Ok(Command::Window { notes }) => start(notes, Message::Show, Start::Plain),
        Ok(Command::Import { notes, project, files, redact }) => {
            let folders = FolderConfig::of_program();
            let dir = notes_dir(notes, &folders);
            let base = std::env::current_dir().unwrap_or_default();
            let files: Vec<_> = files.iter().map(|f| import::absolute(&base, f)).collect();
            let outcome = import::run_with(&NoteStore::new(dir.clone()), now(), &project, &files, redact);
            print(&outcome.stdout(), &outcome.stderr());
            let name = |m: &syspad::store::NoteMeta| m.path.file_name().map(|n| n.to_string_lossy().into_owned());
            let notes = outcome.saved.iter().filter_map(name).collect();
            let reports = outcome.reports.iter().map(|r| r.line.clone()).collect();
            start(Some(dir), Message::Open { notes, reports }, Start::Imported(outcome))
        }
        Ok(Command::Pick { notes, project }) => start(notes, Message::Pick(project.clone()), Start::Pick(project)),
        Ok(Command::New { notes, project, template }) => {
            let message = Message::New { project: project.clone(), template: template.clone() };
            start(notes, message, Start::New { project, template })
        }
        Ok(Command::Open { notes, note }) => {
            let dir = notes_dir(notes, &FolderConfig::of_program());
            // A full path works too, as `--list --json` prints it.
            let name = std::path::Path::new(&note).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if !dir.join(&name).is_file() {
                return say(&format!("syspad: no note {name} in {}\n", dir.display()), 1);
            }
            start(Some(dir), Message::Note(name.clone()), Start::Note(name))
        }
        Ok(Command::Edit { notes, files }) => {
            let full = |f: &PathBuf| std::path::absolute(f).unwrap_or_else(|_| f.clone()).to_string_lossy().into_owned();
            let files: Vec<String> = files.iter().map(full).collect();
            start(notes, Message::Edit(files.clone()), Start::Edit(files))
        }
        Ok(Command::List { notes, json }) => listed(syspad::listing::notes(&NoteStore::new(notes_dir(notes, &FolderConfig::of_program())), json)),
        Ok(Command::Tasks { notes, json }) => {
            let store = NoteStore::new(notes_dir(notes, &FolderConfig::of_program()));
            listed(syspad::listing::open_work(&store).map(|work| syspad::listing::tasks(&work, now().date(), json)))
        }
        Ok(Command::Search { notes, query, project, json }) => {
            let store = NoteStore::new(notes_dir(notes, &FolderConfig::of_program()));
            let project = project.map(|p| syspad::naming::sanitize_project(&p));
            listed(syspad::listing::found(&store, &query, project.as_deref(), json))
        }
        Ok(Command::Show { notes, note, redact, json }) => {
            let store = NoteStore::new(notes_dir(notes, &FolderConfig::of_program()));
            let name = std::path::Path::new(&note).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let meta = store.scan().ok().and_then(|all| all.into_iter().find(|m| m.path.file_name().is_some_and(|n| n == name.as_str())));
            let Some(mut meta) = meta else { return say(&format!("syspad: no note {name} in {}\n", store.dir().display()), 1) };
            listed(store.load(&meta.path).map(|text| {
                if !redact {
                    return syspad::listing::shown(&meta, &text, json);
                }
                meta.title = syspad::redact::redact(&meta.title).0;
                syspad::listing::shown(&meta, &syspad::redact::redact(&text).0, json)
            }))
        }
        Ok(Command::Mcp { notes, local }) => {
            let store = NoteStore::new(notes_dir(notes, &FolderConfig::of_program()));
            match syspad::mcp::Server::new(store, local, now).serve(std::io::stdin().lock(), std::io::stdout().lock()) {
                Ok(()) => ExitCode::SUCCESS,
                // The agent closed its end, which is how a session stops.
                Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(e) => say(&format!("syspad: {e}\n"), 1),
            }
        }
        Ok(Command::Register) => registration(true),
        Ok(Command::Unregister) => registration(false),
        Ok(Command::Capture { notes, project, redact, title, template }) => {
            let store = NoteStore::new(notes_dir(notes, &FolderConfig::of_program()));
            let template = match template.map(|name| syspad::templates::read(store.dir(), &name)).transpose() {
                Ok(text) => text,
                Err(e) => return say(&format!("syspad: {e}\n"), 1),
            };
            match cli::capture(&store, now(), &project, std::io::stdin().lock(), redact, title.as_deref(), template.as_deref()) {
                Ok((meta, hidden)) => {
                    let warn = if redact { format!("syspad: {}\n", import::hidden_line(hidden)) } else { String::new() };
                    print(&format!("{}\n", meta.path.display()), &warn);
                    ExitCode::SUCCESS
                }
                Err(e) => say(&format!("syspad: can't save to {}: {e}\n", store.dir().display()), 1),
            }
        }
        Ok(Command::Run { notes, project, command, redact, title, template }) => {
            let store = NoteStore::new(notes_dir(notes, &FolderConfig::of_program()));
            // Before the command runs, so a wrong name loses no output.
            let template = match template.map(|name| syspad::templates::read(store.dir(), &name)).transpose() {
                Ok(template) => template,
                Err(e) => return say(&format!("syspad: {e}\n"), 1),
            };
            let ran = match syspad::run::execute(&command) {
                Ok(ran) => ran,
                Err(e) => return say(&format!("syspad: can't run the command: {e}\n"), 1),
            };
            let now = now();
            let text = syspad::run::note_from(&command, &syspad::templates::Vars::here(now), now, &ran, title.as_deref(), template.as_deref());
            let (text, hidden) = if redact { syspad::redact::redact(&text) } else { (text, 0) };
            let project = syspad::naming::sanitize_project(&project);
            match store.save_new(now, &project, &text) {
                Ok(meta) => {
                    let mut warn = String::new();
                    if redact {
                        warn.push_str(&format!("syspad: {}\n", import::hidden_line(hidden)));
                    }
                    if ran.code != Some(0) {
                        warn.push_str(&format!("syspad: the command ended with {}\n", syspad::run::ending(&ran)));
                    }
                    print(&format!("{}\n", meta.path.display()), &warn);
                    ExitCode::SUCCESS
                }
                Err(e) => say(&format!("syspad: can't save to {}: {e}\n", store.dir().display()), 1),
            }
        }
        Err(e) => say(&format!("syspad: {e}\nTry: syspad --help\n"), 2),
    }
}

/// Prints a list, or why there is none.
fn listed(text: std::io::Result<String>) -> ExitCode {
    match text {
        Ok(text) => say(&text, 0),
        Err(e) => say(&format!("syspad: can't read the notes: {e}\n"), 1),
    }
}

/// Hands the work to the window already open on the notes folder, or opens one.
fn start(notes: Option<PathBuf>, message: Message, start: Start) -> ExitCode {
    let folders = FolderConfig::of_program();
    let dir = notes_dir(notes, &folders);
    let Some(locks) = instance::lock_dir() else { return window(dir, folders, start, None) };
    #[cfg(windows)]
    allow_focus();
    match instance::claim(&locks, &dir, &message) {
        Claim::Sent => ExitCode::from(start.exit_code()),
        Claim::First(server) => window(dir, folders, start, Some(server)),
    }
}

/// Lets the window that is open come to the front when this start hands work to it.
#[cfg(windows)]
fn allow_focus() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn AllowSetForegroundWindow(process: u32) -> i32;
    }
    const ANY: u32 = u32::MAX;
    // SAFETY: takes no pointers; on failure it only returns 0.
    unsafe { AllowSetForegroundWindow(ANY) };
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

fn window(dir: PathBuf, folders: FolderConfig, start: Start, server: Option<Server>) -> ExitCode {
    let code = start.exit_code();
    // The first renderer may fail before the app is made, so the start waits here until then.
    let start = Cell::new(Some(start));
    let server = Cell::new(server);
    // Wayland desktops show the icon of syspad.desktop, not the one of the window.
    #[cfg(target_os = "linux")]
    syspad::desktop::add_for_user();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default();
    let opened = Cell::new(false);
    let open = |renderer| {
        let options = eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_title("syspad")
                // Desktops use it to find syspad.desktop and its icon.
                .with_app_id("syspad")
                .with_icon(icon.clone())
                .with_inner_size(syspad::layout::Layout::load(&dir).window.unwrap_or([1000.0, 700.0])),
            renderer,
            ..Default::default()
        };
        let app = |cc: &eframe::CreationContext| {
            opened.set(true);
            let mut app = SyspadApp::with_folders(dir.clone(), folders.clone()).follow_desktop(&cc.egui_ctx);
            if let Some(server) = server.take() {
                app = app.listen(server, &cc.egui_ctx);
            }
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

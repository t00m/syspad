//! Files imported as notes: the file picker, their tabs and the `Import` dialog.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use eframe::egui;

use super::{now, SyspadApp};
use crate::import::{self, Outcome, Start};
use crate::instance::{Message, Server};

/// Answer of the file picker: the chosen files, or None if it was cancelled.
pub(super) type Picked = Receiver<Option<Vec<PathBuf>>>;
/// Opens the file picker. Tests put a fake in its place.
pub(super) type Launcher = Box<dyn Fn(&egui::Context) -> Picked>;

/// The Windows "Open with" registration, as two calls so tests can fake the registry.
pub(super) struct FileTypes {
    pub registered: Box<dyn Fn() -> bool>,
    /// True registers, false unregisters. Ok and Err hold the line to show.
    pub toggle: Box<dyn Fn(bool) -> Result<String, String>>,
}

impl FileTypes {
    /// The real registry on Windows; nothing elsewhere.
    pub(super) fn of_system() -> Option<Self> {
        #[cfg(windows)]
        {
            use crate::register;
            let toggle = |add| {
                if add {
                    let exe = std::env::current_exe().map_err(|e| format!("syspad: can't register: {e}"))?;
                    register::register(&exe)
                } else {
                    register::unregister()
                }
            };
            Some(Self { registered: Box::new(register::registered), toggle: Box::new(toggle) })
        }
        #[cfg(not(windows))]
        None
    }
}

/// Line added when the open note can't be saved before the imported notes open.
pub(super) const NOT_OPEN: &str = "Imported notes are not open: the open note is not saved";

/// Opens the system file picker in a thread, so the window stays alive.
pub(super) fn pick_files(ctx: &egui::Context) -> Picked {
    pick(ctx, "Import files")
}

/// The file picker of "+ Add attachment".
pub(super) fn pick_attachments(ctx: &egui::Context) -> Picked {
    pick(ctx, "Add attachments")
}

fn pick(ctx: &egui::Context, title: &'static str) -> Picked {
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let _ = tx.send(rfd::FileDialog::new().set_title(title).pick_files());
        ctx.request_repaint();
    });
    rx
}

impl SyspadApp {
    /// Applies how the window starts.
    pub fn start(mut self, start: Start) -> Self {
        match start {
            // The only tab is empty, so nothing needs saving first.
            Start::Imported(outcome) => self.show_imported(outcome),
            Start::Pick(project) => self.pick_on_start = Some(project),
            Start::Plain => {}
        }
        self
    }

    /// Takes the work of later starts on the same notes folder.
    pub fn listen(mut self, mut server: Server, ctx: &egui::Context) -> Self {
        let ctx = ctx.clone();
        server.on_message(move || ctx.request_repaint());
        self.messages = server.messages();
        self.instance = Some(server);
        self
    }

    /// Takes messages from this channel, as if later starts sent them.
    #[cfg(test)]
    pub(super) fn listen_to(mut self, messages: Receiver<Message>) -> Self {
        self.messages = Some(messages);
        self
    }

    /// Does the work later starts sent, and comes to the front for each.
    pub(super) fn poll_messages(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.messages else { return };
        let messages: Vec<Message> = rx.try_iter().collect();
        for message in messages {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            match message {
                Message::Show => {}
                Message::Pick(project) => self.pick_import(project, ctx),
                Message::Open { notes, reports } => self.open_sent(&notes, reports),
            }
        }
    }

    /// Opens notes another start saved in this folder, like an import from the picker.
    fn open_sent(&mut self, names: &[String], reports: Vec<String>) {
        self.rescan();
        let named = |n: &&crate::store::NoteMeta| n.path.file_name().is_some_and(|f| names.iter().any(|m| f == m.as_str()));
        let mut saved: Vec<_> = self.notes.iter().filter(named).cloned().collect();
        // In the order the files were given.
        saved.sort_by_key(|n| names.iter().position(|m| n.path.file_name().is_some_and(|f| f == m.as_str())));
        self.commit_imported(&saved);
        let outcome = Outcome { saved, reports: reports.into_iter().map(|line| import::Report { line, failed: true }).collect() };
        if self.may_leave() {
            self.show_imported(outcome);
        } else {
            self.import_reports.extend(outcome.reports.into_iter().map(|r| r.line));
            self.import_reports.push(NOT_OPEN.into());
        }
    }

    /// Opens the file picker; the notes get this project.
    pub(super) fn pick_import(&mut self, project: String, ctx: &egui::Context) {
        if self.import_pick.is_none() {
            self.import_pick = Some((project, (self.pick_files)(ctx)));
        }
    }

    /// Imports what the picker returned, once it answers.
    pub(super) fn poll_import(&mut self, ctx: &egui::Context) {
        if let Some(project) = self.pick_on_start.take() {
            self.pick_import(project, ctx);
        }
        let Some((project, rx)) = &self.import_pick else { return };
        let files = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(files) => files,
            Err(TryRecvError::Disconnected) => None,
        };
        let project = project.clone();
        self.import_pick = None;
        let Some(files) = files else { return };
        let outcome = import::run(&self.store, now(), &project, &files);
        self.finish_import(outcome);
    }

    /// Commits and lists the notes of an import, and opens them if the open note allows it.
    pub(super) fn finish_import(&mut self, outcome: Outcome) {
        self.commit_imported(&outcome.saved);
        self.rescan();
        // Only the active tab may hold unsaved text, so others open only when it has none.
        if self.may_leave() {
            self.show_imported(outcome);
        } else {
            self.import_reports.extend(outcome.reports.into_iter().map(|r| r.line));
            self.import_reports.push(NOT_OPEN.into());
        }
    }

    /// Opens each new note in its own tab, in order, and keeps the reports for the dialog.
    /// The lists must already hold the new notes.
    fn show_imported(&mut self, outcome: Outcome) {
        for meta in outcome.saved {
            self.open_note(meta);
        }
        self.import_reports.extend(outcome.reports.into_iter().map(|r| r.line));
    }
}

/// The ☰ item that adds syspad to "Open with" or removes it.
pub(super) fn file_types_item(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let Some(types) = &app.file_types else { return };
    let registered = (types.registered)();
    let label = if registered { "Unregister file types" } else { "Register file types" };
    if ui.button(label).clicked() {
        let line = (types.toggle)(!registered).unwrap_or_else(|e| e);
        app.file_types_result = Some(line);
        ui.close();
    }
}

/// The result of the last registration.
pub(super) fn show_file_types(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(line) = &app.file_types_result else { return };
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("file types")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("File types");
        ui.add_space(6.0);
        ui.label(line);
        ui.add_space(6.0);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button("OK").clicked();
        });
    });
    if close || modal.should_close() {
        app.file_types_result = None;
    }
}

/// One line per file that was not imported cleanly.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.import_reports.is_empty() {
        return;
    }
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("import")).show(ctx, |ui| {
        ui.set_width(520.0);
        ui.heading("Import");
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for line in &app.import_reports {
                ui.label(line);
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button("OK").clicked();
        });
    });
    if close || modal.should_close() {
        app.import_reports.clear();
    }
}

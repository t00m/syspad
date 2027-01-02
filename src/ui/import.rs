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

/// Opens the system file picker in a thread, so the window stays alive.
pub(super) fn pick_files(ctx: &egui::Context) -> Picked {
    pick(ctx, crate::tr!("import-pick"))
}

/// The file picker of "+ Add attachment".
pub(super) fn pick_attachments(ctx: &egui::Context) -> Picked {
    pick(ctx, crate::tr!("attach-pick"))
}

fn pick(ctx: &egui::Context, title: String) -> Picked {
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
            Start::Plain => self.restore_tabs(),
            Start::New { project, template } => {
                self.restore_tabs();
                self.start_note(project, template.as_deref());
            }
            Start::Note(name) => {
                self.restore_tabs();
                self.show_note_named(&name);
            }
            Start::Edit(files) => {
                self.restore_tabs();
                self.edit_files(&files);
            }
        }
        self
    }

    /// Takes the work of later starts on the same notes folder.
    pub fn listen(mut self, mut server: Server, ctx: &egui::Context) -> Self {
        let ctx = ctx.clone();
        server.on_message(move || {
            ctx.request_repaint();
            #[cfg(target_os = "linux")]
            crate::raise::show();
        });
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
            // Wayland has no focus call for programs. A request for attention asks the desktop to show the window.
            if std::env::var_os("WAYLAND_DISPLAY").is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
            }
            match message {
                Message::Show => {}
                Message::Pick(project) => self.pick_import(project, ctx),
                Message::Open { notes, reports } => self.open_sent(&notes, reports),
                Message::New { project, template } => self.start_note(project, template.as_deref()),
                Message::Note(name) => self.show_note_named(&name),
                Message::Edit(files) => self.edit_files(&files),
            }
        }
    }

    /// Starts a note with this project, from a template if one is named. Unsaved text stays in its tab.
    fn start_note(&mut self, project: String, template: Option<&str>) {
        self.sync_project();
        match template.map(|t| self.templates.iter().find(|n| n.to_lowercase() == t.to_lowercase()).cloned().ok_or(t)) {
            None => self.new_note(),
            Some(Ok(name)) => self.new_from_template(&name),
            Some(Err(name)) => {
                self.new_note();
                self.status = Some(crate::tr!("templates-not-found", name = name.to_string()));
            }
        }
        if !project.trim().is_empty() {
            self.picker = super::picker_for(&crate::naming::sanitize_project(&project));
            self.sync_project();
        }
        self.preview = false;
    }

    /// Opens the note with this file name.
    fn show_note_named(&mut self, name: &str) {
        self.sync_project();
        // Another program may have written it a moment ago.
        self.rescan();
        match self.notes.iter().find(|m| super::note_name(&m.path) == name).cloned() {
            Some(meta) => self.open_note(meta),
            None => self.status = Some(crate::tr!("note-not-found", name = name.to_string())),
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
        self.show_imported(outcome);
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
        // An `.mdz` archive opens the Import MDZip window; other files become notes as before.
        let (archives, files): (Vec<PathBuf>, Vec<PathBuf>) = files.into_iter().partition(|f| super::mdzip::is_mdz(f));
        self.open_mdz(archives);
        if !files.is_empty() {
            let outcome = import::run(&self.store, now(), &project, &files);
            self.finish_import(outcome);
        }
    }

    /// Commits and lists the notes of an import, and opens them, each in a new tab.
    pub(super) fn finish_import(&mut self, outcome: Outcome) {
        self.commit_imported(&outcome.saved);
        self.rescan();
        self.show_imported(outcome);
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
    let label = if registered { crate::tr!("menu-unregister") } else { crate::tr!("menu-register") };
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
        ui.heading(crate::tr!("file-types-title"));
        ui.add_space(6.0);
        ui.label(line);
        ui.add_space(6.0);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button(crate::tr!("ok")).clicked();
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
        ui.heading(crate::tr!("import-title"));
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for line in &app.import_reports {
                ui.label(line);
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button(crate::tr!("ok")).clicked();
        });
    });
    if close || modal.should_close() {
        app.import_reports.clear();
    }
}

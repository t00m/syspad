//! The syspad window.

mod dialog;
mod editor;
mod preview;
mod sidebar;

use std::path::PathBuf;

use chrono::{Local, NaiveDateTime, Timelike};
use eframe::egui;

use crate::picker::PickerState;
use crate::query::{project_counts, ProjectCount};
use crate::search::SearchIndex;
use crate::session::{Action, Session};
use crate::store::{NoteMeta, NoteStore, SaveError};

pub struct SyspadApp {
    store: NoteStore,
    notes: Vec<NoteMeta>,
    projects: Vec<ProjectCount>,
    session: Session,
    picker: PickerState,
    status: Option<String>,
    preview: bool,
    focus_editor: bool,
    focus_picker: bool,
    allow_close: bool,
    sidebar: sidebar::SidebarState,
    pending_delete: Option<NoteMeta>,
    index: SearchIndex,
    index_gen: u64,
    show_help: bool,
}

impl SyspadApp {
    pub fn new(notes_dir: PathBuf) -> Self {
        let mut app = Self {
            store: NoteStore::new(notes_dir),
            notes: Vec::new(),
            projects: Vec::new(),
            session: Session::new(now()),
            picker: PickerState::default(),
            status: None,
            preview: false,
            focus_editor: true,
            focus_picker: false,
            allow_close: false,
            sidebar: sidebar::SidebarState::default(),
            pending_delete: None,
            index: SearchIndex::default(),
            index_gen: 0,
            show_help: false,
        };
        app.rescan();
        app
    }

    fn rescan(&mut self) {
        match self.store.scan() {
            Ok(notes) => self.notes = notes,
            Err(e) => self.status = Some(format!("Can't read {}: {e}", self.store.dir().display())),
        }
        self.projects = project_counts(&self.notes);
        let store = &self.store;
        self.index.update(&self.notes, |p| store.load_lossy(p));
        self.index_gen += 1;
        // Forget filters that point to a project with no notes left.
        let known = |p: &String| self.projects.iter().any(|c| &c.name == p);
        if self.sidebar.project.as_ref().is_some_and(|p| !known(p)) {
            self.sidebar.project = None;
        }
        if self.sidebar.day_filter.as_ref().is_some_and(|p| !known(p)) {
            self.sidebar.day_filter = None;
        }
        if self.sidebar.search_project.as_ref().is_some_and(|p| !known(p)) {
            self.sidebar.search_project = None;
        }
    }

    /// Takes the highlighted match, or the typed text, as the note's project.
    fn sync_project(&mut self) {
        self.session.project = self.picker.accept(&self.projects);
    }

    fn save_error(&mut self, e: SaveError) {
        self.status = Some(match e {
            SaveError::Empty => e.to_string(),
            SaveError::Io(_) => format!("Can't save to {}: {e}", self.store.dir().display()),
        });
    }

    fn save(&mut self) {
        self.sync_project();
        let old = self.session.meta.as_ref().map(|m| m.path.clone());
        match self.session.save(&self.store) {
            Ok(()) => self.after_save(old),
            Err(e) => self.save_error(e),
        }
    }

    /// Updates picker, status and lists after a save. Warns about a leftover old file.
    fn after_save(&mut self, old: Option<PathBuf>) {
        self.picker = PickerState { input: self.session.project.clone(), highlight: None };
        let new = self.session.meta.as_ref().map(|m| m.path.clone());
        let name = new.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
        self.status = name.map(|n| format!("Saved {n}"));
        if let Some(old) = old.filter(|o| Some(o) != new.as_ref() && o.exists()) {
            self.status = Some(format!("Saved, but couldn't remove {}", old.display()));
        }
        self.rescan();
    }

    /// True when the note at this path is open in the editor.
    fn is_open(&self, meta: &NoteMeta) -> bool {
        self.session.meta.as_ref().is_some_and(|m| m.path == meta.path)
    }

    /// Moves a note to the trash. Resets the editor if that note was open.
    fn delete(&mut self, meta: NoteMeta) {
        let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match self.store.trash(&meta) {
            Ok(_) => {
                if self.is_open(&meta) {
                    self.session.reset(now());
                    self.picker = PickerState::default();
                    self.preview = false;
                    self.focus_editor = true;
                }
                self.status = Some(format!("Moved {name} to the trash"));
            }
            Err(e) => self.status = Some(format!("Can't move {name} to the trash: {e}")),
        }
        self.rescan();
    }

    /// Runs the action now, or holds it behind the unsaved-changes prompt.
    fn request(&mut self, action: Action, ctx: &egui::Context) {
        self.sync_project();
        if let Some(action) = self.session.request(action) {
            self.run(action, ctx);
        }
    }

    fn run(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::New => {
                self.session.reset(now());
                self.picker = PickerState::default();
                self.preview = false;
                self.focus_editor = true;
            }
            Action::Edit(meta) => {
                self.preview = false;
                self.run(Action::Open(meta), ctx);
            }
            Action::Open(meta) => match self.store.load(&meta.path) {
                Ok(text) => {
                    self.picker = PickerState { input: meta.project.clone(), highlight: None };
                    self.session.open(meta, text);
                    self.focus_editor = true;
                }
                Err(e) => self.status = Some(format!("Can't open {}: {e}", meta.path.display())),
            },
            Action::Close => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let cmd = egui::Modifiers::COMMAND;
        let (save, new, preview, picker, rescan, find) = ctx.input_mut(|i| {
            (
                i.consume_key(cmd, egui::Key::S),
                i.consume_key(cmd, egui::Key::N),
                i.consume_key(cmd, egui::Key::P),
                i.consume_key(cmd, egui::Key::L),
                i.consume_key(egui::Modifiers::NONE, egui::Key::F5),
                i.consume_key(cmd, egui::Key::F),
            )
        });
        if find {
            self.sidebar.tab = sidebar::Tab::Search;
            self.sidebar.focus_search = true;
        }
        if save {
            self.save();
        }
        if new {
            self.request(Action::New, ctx);
        }
        if preview {
            self.preview = !self.preview;
        }
        if picker {
            self.focus_picker = true;
        }
        if rescan {
            self.rescan();
        }
    }

    fn handle_close(&mut self, ctx: &egui::Context) {
        let asked = ctx.input(|i| i.viewport().close_requested());
        self.sync_project();
        if asked && !self.allow_close && self.session.is_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.session.request(Action::Close);
        }
    }
}

impl eframe::App for SyspadApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Ignored after the first frame: egui adds a plugin type only once.
        ctx.add_plugin(preview::MarkdownCopy);
        self.handle_close(&ctx);
        if self.session.pending.is_none() && self.pending_delete.is_none() && !self.show_help {
            self.shortcuts(&ctx);
        }
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.label(self.status.as_deref().unwrap_or(""));
        });
        let max = ui.available_width() / 3.0;
        egui::Panel::left("sidebar").resizable(true).default_size(300.0_f32.min(max)).max_size(max).show(ui, |ui| sidebar::show(self, ui));
        egui::CentralPanel::default().show(ui, |ui| editor::show(self, ui));
        dialog::show(self, &ctx);
        dialog::show_delete(self, &ctx);
        dialog::show_help(self, &ctx);
    }
}

/// Current local time without fractions of a second.
fn now() -> NaiveDateTime {
    let t = Local::now().naive_local();
    t.with_nanosecond(0).unwrap_or(t)
}

#[cfg(test)]
mod tests;

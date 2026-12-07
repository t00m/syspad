//! The syspad window.

mod dialog;
mod editor;
mod files;
mod find;
mod import;
mod preview;
mod sidebar;
mod tabs;
mod templates;

use std::path::PathBuf;

use chrono::{Local, NaiveDateTime, Timelike};
use eframe::egui;

use crate::picker::PickerState;
use crate::query::{project_counts, ProjectCount};
use crate::bookmarks::Bookmarks;
use crate::folder::FolderConfig;
use crate::fonts::{definitions, SystemFonts};
use crate::search::SearchIndex;
use crate::session::{Action, Session};
use crate::settings::Settings;
use crate::naming::UNKNOWN;
use crate::store::{sort_notes, NoteMeta, NoteStore, SaveError};

/// Seconds without typing before the note is saved.
const SAVE_PAUSE: f64 = 2.0;
/// Longest time in seconds that text stays unsaved while typing goes on.
const SAVE_MAX: f64 = 10.0;
/// Seconds to wait after a failed autosave.
const SAVE_RETRY: f64 = 5.0;
/// Seconds between two looks at the notes folder for notes other programs wrote.
const WATCH_EVERY: f64 = 2.0;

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
    /// Notes to confirm a move to the trash for.
    pending_delete: Vec<NoteMeta>,
    index: SearchIndex,
    index_gen: u64,
    show_help: bool,
    bookmarks: Bookmarks,
    settings: Settings,
    style_ready: bool,
    /// Pass in which the editor font families were installed.
    fonts_pass: u64,
    /// Loaded on first use, with the family names.
    system_fonts: Option<(SystemFonts, Vec<String>)>,
    /// Open preview context menu: where, and the selection when it opened.
    preview_menu: Option<(egui::Pos2, String)>,
    /// Editor selection saved during a right click.
    kept_cursor: Option<egui::text_edit::TextEditState>,
    /// Editor selection at the last mouse press, if the editor had focus.
    press_selection: Option<String>,
    /// Preview selection at the last right press, for the menu that opens on release.
    right_press_selection: String,
    /// Open notes. The state of the active one is in `session`, `picker` and `preview`.
    tabs: Vec<tabs::Tab>,
    active: usize,
    last_id: u64,
    /// Text boxes no tab uses anymore; their state can go.
    dead_editors: Vec<u64>,
    /// Scroll the tab bar to the active tab.
    show_active_tab: bool,
    /// Open question: the file of this note was changed by another program.
    conflict: bool,
    /// Autosave times, in egui seconds.
    last_edit: f64,
    dirty_since: Option<f64>,
    retry_at: f64,
    find: find::Find,
    /// Names of the templates.
    templates: Vec<String>,
    /// Template open in its dialog, and the one to confirm a delete for.
    template: Option<templates::TemplateDialog>,
    template_delete: Option<String>,
    /// Open dialog for backup, restore or the notes folder.
    files: Option<files::FilesDialog>,
    /// Where the notes folder is remembered. None keeps the choice for this session only.
    folders: Option<FolderConfig>,
    /// Lines of the open `Import` dialog.
    import_reports: Vec<String>,
    /// Open file picker for an import: the project of the notes and its answer.
    import_pick: Option<(String, import::Picked)>,
    /// Project for the file picker that opens on the first frame.
    pick_on_start: Option<String>,
    pick_files: import::Launcher,
    /// Windows "Open with" registration; None on other systems.
    file_types: Option<import::FileTypes>,
    /// Line of the open `File types` dialog.
    file_types_result: Option<String>,
    /// Change time of the notes folder at the last scan, and when to look at it again.
    folder_stamp: Option<std::time::SystemTime>,
    next_watch: f64,
    /// Listens for later starts on this notes folder, and what they sent.
    instance: Option<crate::instance::Server>,
    messages: Option<std::sync::mpsc::Receiver<crate::instance::Message>>,
}

/// Picker for a project. `unknown` shows as empty, so a name can be typed right away.
fn picker_for(project: &str) -> PickerState {
    let input = if project == UNKNOWN { String::new() } else { project.to_string() };
    PickerState { input, highlight: None }
}

impl SyspadApp {
    pub fn new(notes_dir: PathBuf) -> Self {
        let settings = Settings::load(&crate::settings::path(&notes_dir));
        let bookmarks = Bookmarks::load(&notes_dir);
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
            pending_delete: Vec::new(),
            index: SearchIndex::default(),
            index_gen: 0,
            show_help: false,
            bookmarks,
            settings,
            style_ready: false,
            fonts_pass: 0,
            system_fonts: None,
            preview_menu: None,
            kept_cursor: None,
            press_selection: None,
            right_press_selection: String::new(),
            tabs: vec![tabs::Tab::new(0)],
            active: 0,
            last_id: 0,
            dead_editors: Vec::new(),
            show_active_tab: false,
            conflict: false,
            last_edit: 0.0,
            dirty_since: None,
            retry_at: 0.0,
            find: find::Find::default(),
            templates: Vec::new(),
            template: None,
            template_delete: None,
            files: None,
            folders: None,
            import_reports: Vec::new(),
            import_pick: None,
            pick_on_start: None,
            pick_files: Box::new(import::pick_files),
            file_types: import::FileTypes::of_system(),
            file_types_result: None,
            folder_stamp: None,
            next_watch: 0.0,
            instance: None,
            messages: None,
        };
        app.rescan();
        app
    }

    /// Like `new`, and remembers the notes folder the user chooses.
    pub fn with_folders(notes_dir: PathBuf, folders: FolderConfig) -> Self {
        let missing = notes_dir != folders.default_dir() && !notes_dir.exists();
        let mut app = Self::new(notes_dir);
        if missing {
            // A typo or a drive that is not plugged in.
            app.status = Some(format!("{} does not exist yet. The first save creates it", app.store.dir().display()));
        }
        app.folders = Some(folders);
        app
    }

    /// Closes all tabs, shows another notes folder and remembers it.
    fn use_folder(&mut self, dir: PathBuf) {
        self.close_all_tabs();
        self.status = Some(format!("Notes folder: {}", dir.display()));
        if let Some(folders) = &self.folders
            && let Err(e) = folders.save(&dir)
        {
            self.status = Some(format!("Using {}, but can't remember it: {e}", dir.display()));
        }
        // Later starts on the new folder come here; those on the old one get their own window.
        if let Some(server) = &mut self.instance
            && !server.move_to(&dir)
        {
            self.status = Some(format!("Notes folder: {}. Another syspad window shows it too", dir.display()));
        }
        self.bookmarks = Bookmarks::load(&dir);
        self.store = NoteStore::new(dir);
        self.sidebar = sidebar::SidebarState { tab: self.sidebar.tab, ..Default::default() };
        // A folder without settings takes over the current ones.
        let file = crate::settings::path(self.store.dir());
        if file.exists() {
            self.settings = Settings::load(&file);
            self.style_ready = false;
        } else if self.settings != Settings::default() {
            self.save_settings();
        }
        self.rescan();
    }

    fn rescan(&mut self) {
        // Taken first, so a note that lands during the scan is found on the next look.
        self.folder_stamp = folder_stamp(self.store.dir());
        // Only new and changed notes are opened: this runs after each save, and on Windows opening is slow.
        match self.store.scan_known(self.index.known_title()) {
            Ok(notes) => self.notes = notes,
            Err(e) => self.status = Some(format!("Can't read {}: {e}", self.store.dir().display())),
        }
        self.bookmarks.reload();
        self.reload_templates();
        let store = &self.store;
        self.index.update(&self.notes, |p| store.load_lossy(p));
        self.lists_changed();
    }

    /// Reads the notes folder again when another program, or another syspad, changed it.
    fn watch_folder(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if now >= self.next_watch {
            self.next_watch = now + WATCH_EVERY;
            if folder_stamp(self.store.dir()) != self.folder_stamp {
                self.rescan();
            }
        }
        ctx.request_repaint_after_secs((self.next_watch - now) as f32);
    }

    /// Puts the note just saved in the lists, without reading the folder again.
    fn list_saved_note(&mut self, old: Option<&PathBuf>) {
        let Some(meta) = self.session.meta.clone() else { return };
        self.notes.retain(|n| n.path != meta.path && Some(&n.path) != old);
        self.index.replace(old.map(PathBuf::as_path), &meta, &self.session.text);
        self.notes.push(meta);
        sort_notes(&mut self.notes);
        self.lists_changed();
    }

    fn lists_changed(&mut self) {
        self.projects = project_counts(&self.notes);
        self.index_gen += 1;
        // Forget filters that point to a project with no notes left.
        let known = |p: &String| self.projects.iter().any(|c| &c.name == p);
        if self.sidebar.project.as_ref().is_some_and(|p| !known(p)) {
            self.sidebar.project = None;
        }
    }

    pub fn set_system_fonts(&mut self, fonts: SystemFonts) {
        let names = fonts.families();
        self.system_fonts = Some((fonts, names));
    }

    /// System font families, scanned the first time they are needed.
    fn font_families(&mut self) -> &[String] {
        if self.system_fonts.is_none() {
            self.set_system_fonts(SystemFonts::load());
        }
        self.system_fonts.as_ref().map_or(&[], |(_, names)| names.as_slice())
    }

    fn save_settings(&mut self) {
        let file = crate::settings::path(self.store.dir());
        if let Err(e) = self.settings.save(&file) {
            self.status = Some(format!("Can't save settings to {}: {e}", file.display()));
        }
    }

    fn change_font_size(&mut self, delta: f32) {
        self.settings.step_size(delta);
        self.save_settings();
    }

    /// Uses a system font family, or the built-in fonts for None.
    fn set_font_family(&mut self, family: Option<String>, ctx: &egui::Context) {
        let data = match &family {
            Some(name) => {
                self.font_families();
                self.system_fonts.as_ref().and_then(|(fonts, _)| fonts.data(name))
            }
            None => None,
        };
        if family.is_some() && data.is_none() {
            self.status = Some(format!("Font {} not found", family.unwrap_or_default()));
            return;
        }
        ctx.set_fonts(definitions(data));
        self.settings.font_family = family;
        self.save_settings();
    }

    /// Applies the saved font size and family on the first frame.
    fn setup_style(&mut self, ctx: &egui::Context) {
        if std::mem::replace(&mut self.style_ready, true) {
            return;
        }
        let mut data = None;
        if let Some(family) = self.settings.font_family.clone() {
            self.font_families();
            data = self.system_fonts.as_ref().and_then(|(fonts, _)| fonts.data(&family));
            if data.is_none() {
                self.status = Some(format!("Font {family} not found, using the default"));
            }
        }
        // The editor families exist from the next pass on.
        ctx.set_fonts(definitions(data));
        self.fonts_pass = ctx.cumulative_pass_nr();
    }

    /// Takes the highlighted match, or the typed text, as the note's project.
    fn sync_project(&mut self) {
        self.session.project = self.picker.accept(&self.projects);
    }

    fn save_error(&mut self, e: SaveError) {
        self.status = Some(match e {
            SaveError::Empty => e.to_string(),
            SaveError::Changed => {
                self.conflict = true;
                e.to_string()
            }
            SaveError::Io(_) => format!("Can't save to {}: {e}", self.store.dir().display()),
        });
    }

    fn save(&mut self) {
        self.sync_project();
        let old = self.session.meta.as_ref().map(|m| m.path.clone());
        match self.session.save(&self.store) {
            Ok(()) => {
                self.after_save(old);
                self.rescan();
            }
            Err(e) => self.save_error(e),
        }
    }

    /// Saves before the note is left. True when nothing would be lost.
    fn save_before_leaving(&mut self) -> bool {
        self.sync_project();
        if !self.session.needs_save() {
            return true;
        }
        let old = self.session.meta.as_ref().map(|m| m.path.clone());
        match self.session.save(&self.store) {
            Ok(()) => {
                self.after_save(old);
                true
            }
            Err(e) => {
                self.save_error(e);
                false
            }
        }
    }

    /// Saves after a pause in typing, or as soon as another project is chosen.
    fn autosave(&mut self, ctx: &egui::Context) {
        if self.allow_close || self.conflict || self.session.pending.is_some() || !self.pending_delete.is_empty() {
            return;
        }
        self.sync_project();
        // A half-typed project name must not rename the file.
        let naming = editor::picker_focused(ctx);
        let project = !naming && self.session.project_dirty();
        if !(project || self.session.text_dirty()) || self.session.text.trim().is_empty() {
            self.dirty_since = None;
            return;
        }
        let now = ctx.input(|i| i.time);
        let since = *self.dirty_since.get_or_insert(now);
        let pause_over = (self.last_edit.max(since) + SAVE_PAUSE).min(since + SAVE_MAX);
        let due = if project { since } else { pause_over }.max(self.retry_at);
        if now < due {
            ctx.request_repaint_after_secs((due - now) as f32);
            return;
        }
        let old = self.session.meta.as_ref().map(|m| m.path.clone());
        let result = if naming { self.session.save_text(&self.store) } else { self.session.save(&self.store) };
        match result {
            Ok(()) => {
                self.dirty_since = None;
                let typed = naming.then(|| self.picker.clone());
                self.after_save(old);
                if let Some(typed) = typed {
                    self.picker = typed;
                }
            }
            Err(e) => {
                self.retry_at = now + SAVE_RETRY;
                ctx.request_repaint_after_secs(SAVE_RETRY as f32);
                self.save_error(e);
            }
        }
    }

    /// Updates picker, status and lists after a save. Warns about a leftover old file.
    fn after_save(&mut self, old: Option<PathBuf>) {
        self.picker = picker_for(&self.session.project);
        let new = self.session.meta.as_ref().map(|m| m.path.clone());
        self.list_saved_note(old.as_ref());
        if let (Some(old), Some(new)) = (&old, &new) {
            self.sidebar.selection.renamed(old, new);
            if let Some(path) = self.files.iter_mut().flat_map(|f| &mut f.notes).find(|p| *p == old) {
                path.clone_from(new);
            }
        }
        let name = new.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
        self.status = name.map(|n| format!("Saved {n}"));
        if let (Some(old), Some(new)) = (&old, &new)
            && old != new
            && let Err(e) = self.bookmarks.rename(old, new)
        {
            self.status = Some(format!("Saved, but couldn't update bookmarks: {e}"));
        }
        if let Some(old) = old.filter(|o| Some(o) != new.as_ref() && o.exists()) {
            self.status = Some(format!("Saved, but couldn't remove {}", old.display()));
        }
    }

    /// Saves the text of a note again as a new note of the same project, and opens it.
    fn duplicate(&mut self, meta: &NoteMeta) {
        let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let text = match self.store.load(&meta.path) {
            Ok(text) => text,
            Err(e) => {
                self.status = Some(format!("Can't duplicate {name}: {e}"));
                return;
            }
        };
        match self.store.save_new(now(), &meta.project, &text) {
            Ok(copy) => {
                self.rescan();
                let copy_name = copy.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.open_note(copy);
                self.status = Some(format!("Duplicated as {copy_name}"));
            }
            Err(e) => self.status = Some(format!("Can't duplicate {name}: {e}")),
        }
    }

    fn toggle_bookmark(&mut self, meta: &NoteMeta) {
        if let Err(e) = self.bookmarks.toggle(&meta.path) {
            self.status = Some(format!("Can't save bookmarks: {e}"));
        }
    }

    /// True when the note at this path is in the active tab.
    fn is_open(&self, meta: &NoteMeta) -> bool {
        self.session.meta.as_ref().is_some_and(|m| m.path == meta.path)
    }

    /// Marks all these notes, or none of them if all are marked.
    fn bookmark_all(&mut self, notes: &[NoteMeta]) {
        let on = !notes.iter().all(|n| self.bookmarks.contains(&n.path));
        if let Err(e) = self.bookmarks.set(notes.iter().map(|n| n.path.as_path()), on) {
            self.status = Some(format!("Can't save bookmarks: {e}"));
        }
    }

    /// Moves notes to the trash and closes their tabs. A note that fails doesn't stop the others.
    fn delete(&mut self, notes: Vec<NoteMeta>) {
        let (mut moved, mut errors) = (Vec::new(), Vec::new());
        for meta in notes {
            let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            match self.store.trash(&meta.path) {
                Ok(_) => {
                    if let Some(i) = self.tab_of(&meta.path) {
                        self.close_tab(i);
                    }
                    moved.push((name, meta.path));
                }
                Err(e) => errors.push(format!("Can't move {name} to the trash: {e}")),
            }
        }
        if let Err(e) = self.bookmarks.set(moved.iter().map(|(_, p)| p.as_path()), false) {
            errors.push(format!("Can't update bookmarks: {e}"));
        }
        let done = match moved.as_slice() {
            [] => None,
            [(name, _)] if errors.is_empty() => Some(format!("Moved {name} to the trash")),
            _ => Some(format!("Moved {} to the trash", count_notes(moved.len()))),
        };
        self.status = Some(done.into_iter().chain(errors).collect::<Vec<_>>().join(". "));
        self.rescan();
    }

    /// Saves the note, then runs the action. Asks only when the save fails.
    fn request(&mut self, action: Action, ctx: &egui::Context) {
        self.sync_project();
        // The save may rename the open note, so its own row only saves it.
        if self.session.needs_save() && matches!(&action, Action::Open { meta, .. } if self.is_open(meta)) {
            self.save_before_leaving();
            self.focus_editor = true;
            if let Action::Open { query, .. } = &action {
                self.show_match(query, ctx);
            }
            return;
        }
        // Closing another tab doesn't touch the active one.
        let other = matches!(action, Action::CloseTab(id) if id != self.tabs[self.active].id);
        // Saving may rename the open note, so a copy of it takes the name it has after the save.
        let copy_open = matches!(&action, Action::Duplicate(meta) if self.is_open(meta));
        if other || self.save_before_leaving() {
            let action = match (copy_open, &self.session.meta) {
                (true, Some(meta)) => Action::Duplicate(meta.clone()),
                _ => action,
            };
            self.run(action, ctx);
        } else {
            self.session.pending = Some(action);
        }
    }

    fn run(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::New => self.new_note(),
            Action::Open { meta, edit, query } => {
                self.open_note(meta.clone());
                if self.is_open(&meta) {
                    self.preview &= !edit;
                    self.show_match(&query, ctx);
                }
            }
            Action::Template(name) => self.new_from_template(&name),
            Action::Duplicate(meta) => self.duplicate(&meta),
            Action::UseFolder(dir) => self.use_folder(dir),
            Action::Switch(id) => {
                if let Some(i) = self.tab_index(id) {
                    self.activate(i);
                }
            }
            Action::CloseTab(id) => {
                if let Some(i) = self.tab_index(id) {
                    self.close_tab(i);
                }
            }
            Action::Close => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let cmd = egui::Modifiers::COMMAND;
        // Shift first: without it, Ctrl+Tab also matches Ctrl+Shift+Tab.
        let (back, forward, close) = ctx.input_mut(|i| {
            (
                i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::Tab) || i.consume_key(cmd, egui::Key::PageUp),
                i.consume_key(cmd, egui::Key::Tab) || i.consume_key(cmd, egui::Key::PageDown),
                i.consume_key(cmd, egui::Key::W),
            )
        });
        if back {
            self.step_tab(-1, ctx);
        }
        if forward {
            self.step_tab(1, ctx);
        }
        if close {
            self.request(Action::CloseTab(self.tabs[self.active].id), ctx);
        }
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
        let (in_note, back, next, escape) = ctx.input_mut(|i| {
            (
                i.consume_key(cmd, egui::Key::G),
                i.consume_key(egui::Modifiers::SHIFT, egui::Key::F3),
                i.consume_key(egui::Modifiers::NONE, egui::Key::F3),
                self.find.open && i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        });
        if in_note || ((back || next) && !self.find.open) {
            self.open_find();
        }
        if back || next {
            self.step_match(next, ctx);
        }
        if escape {
            self.close_find();
        } else if !self.sidebar.selection.paths.is_empty()
            && !egui::Popup::is_any_open(ctx)
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.sidebar.selection.paths.clear();
        }
        if find {
            self.sidebar.tab = sidebar::Tab::Notes;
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
        if asked && !self.allow_close && self.template_blocks_close() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        } else if asked && !self.allow_close && !self.save_before_leaving() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.session.pending = Some(Action::Close);
        }
    }
}

impl eframe::App for SyspadApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Ignored after the first frame: egui adds a plugin type only once.
        ctx.add_plugin(preview::MarkdownCopy);
        self.setup_style(&ctx);
        self.handle_close(&ctx);
        let asking = self.session.pending.is_some() || self.conflict || !self.pending_delete.is_empty();
        let dialog = self.show_help
            || self.files.is_some()
            || self.template.is_some()
            || self.template_delete.is_some()
            || !self.import_reports.is_empty()
            || self.file_types_result.is_some();
        if !asking && !dialog {
            self.shortcuts(&ctx);
        }
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.status.as_deref().unwrap_or(""));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let ts = self.session.timestamp.format("%Y-%m-%d %H:%M:%S");
                    let mark = if self.session.is_dirty() { " *" } else { "" };
                    ui.weak(format!("{ts}{mark}"));
                });
            });
        });
        let max = ui.available_width() / 3.0;
        egui::Panel::left("sidebar").resizable(true).default_size(300.0_f32.min(max)).max_size(max).show(ui, |ui| sidebar::show(self, ui));
        egui::CentralPanel::default().show(ui, |ui| editor::show(self, ui));
        dialog::show(self, &ctx);
        dialog::show_conflict(self, &ctx);
        dialog::show_delete(self, &ctx);
        dialog::show_help(self, &ctx);
        files::show(self, &ctx);
        templates::show(self, &ctx);
        import::show(self, &ctx);
        import::show_file_types(self, &ctx);
        self.poll_import(&ctx);
        self.poll_messages(&ctx);
        self.autosave(&ctx);
        self.watch_folder(&ctx);
    }
}

/// Last change of the folder. Adding, removing or renaming a file in it changes this.
fn folder_stamp(dir: &std::path::Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(dir).and_then(|m| m.modified()).ok()
}

fn count_notes(n: usize) -> String {
    if n == 1 { "1 note".into() } else { format!("{n} notes") }
}

/// Current local time without fractions of a second.
pub fn now() -> NaiveDateTime {
    let t = Local::now().naive_local();
    t.with_nanosecond(0).unwrap_or(t)
}

#[cfg(test)]
mod tests;

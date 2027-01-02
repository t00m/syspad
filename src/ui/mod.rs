//! The syspad window.

mod ai;
mod carry;
mod command;
mod dialog;
mod drafts;
mod editor;
mod files;
mod find;
mod format;
mod help;
mod import;
mod mdzip;
mod meaning;
mod metadata;
mod palette;
mod proposals;
mod theme;
mod look;
mod outside;
mod agent;
mod answer;
mod preview;
mod diagrams;
mod repos;
mod settings;
mod sidebar;
mod switcher;
mod sync;
mod tabs;
mod templates;
mod attachments;
mod retime;
mod project_dialog;
mod transfer;
mod tasks;
mod searches;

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
    /// The next paste goes in as a code block.
    paste_code: bool,
    focus_picker: bool,
    allow_close: bool,
    sidebar: sidebar::SidebarState,
    /// Notes to confirm a move to the trash for.
    pending_delete: Vec<NoteMeta>,
    index: SearchIndex,
    index_gen: u64,
    /// Notes that link to the open note, as label and file name, for this note and index generation.
    backlinks: Backlinks,
    tasks: tasks::TasksState,
    /// Values used in the metadata of the notes, kept in step with the index.
    dictionary: crate::dictionary::Dictionary,
    meta_panel: metadata::Panel,
    show_about: bool,
    help: help::HelpState,
    /// The settings window is open.
    show_settings: bool,
    /// Source byte of a heading picked in the outline, to show on the next frame.
    goto: Option<usize>,
    bookmarks: Bookmarks,
    searches: crate::searches::Searches,
    /// Window size, panel widths and open tabs, kept between runs.
    layout: crate::layout::Layout,
    settings: Settings,
    /// The look of the desktop, for the System theme.
    desktop: look::Desktop,
    style_ready: bool,
    /// Pass in which the editor font families were installed.
    fonts_pass: u64,
    /// Loaded on first use, with the family names.
    system_fonts: Option<(SystemFonts, Vec<String>)>,
    /// Texts of the interface in the language in use.
    texts: std::rc::Rc<crate::i18n::Texts>,
    /// The language the system reported at start.
    system_locale: Option<String>,
    /// Loads the texts of a language; tests swap it for one that fails.
    load_texts: fn(crate::i18n::Lang) -> Result<crate::i18n::Texts, String>,
    /// The language that failed to load, so it isn't tried on every frame.
    texts_failed: Option<crate::i18n::Lang>,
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
    /// Text boxes whose metadata is not folded.
    unfolded: std::collections::BTreeSet<u64>,
    /// Scroll the tab bar to the active tab.
    show_active_tab: bool,
    /// Open question: the file of this note was changed by another program.
    conflict: bool,
    /// The last save of the open note failed; its error is in the status line.
    save_failed: bool,
    find: find::Find,
    /// Names of the templates.
    templates: Vec<String>,
    /// Files in the attachments folder and in the images folder.
    attachments: Vec<crate::attachments::Attachment>,
    images: Vec<crate::attachments::Attachment>,
    /// Attachment open in the rename dialog, and the one to confirm a delete for.
    attachment_dialog: Option<attachments::RenameDialog>,
    paste_dialog: Option<attachments::PasteDialog>,
    /// The name of the last pasted picture, without `.png`, for the next suggestion.
    attachment_delete: Option<(crate::attachments::Kind, String)>,
    /// Opens files with the system's program, and the answers still to come.
    open_file: attachments::Opener,
    opening: Vec<(String, std::sync::mpsc::Receiver<Result<(), String>>)>,
    /// Commits of moved notes in their new repository: what was moved, and the answer still to come.
    target_commits: Vec<(String, std::sync::mpsc::Receiver<Result<(), String>>)>,
    /// File picker of "+ Add attachment", and its open answer.
    pick_attachments: import::Launcher,
    attach_pick: Option<import::Picked>,
    /// Dropped files waiting for the answer: attachments or notes.
    drop_ask: Option<Vec<PathBuf>>,
    /// The notes folder did not exist when it was opened: the first save creates it.
    folder_missing: bool,
    /// Template open in its dialog, and the one to confirm a delete for.
    template: Option<templates::TemplateDialog>,
    template_delete: Option<String>,
    /// The "Choose a template" window of a new note.
    new_dialog: Option<templates::NewNoteDialog>,
    /// The "Change timestamp" window.
    retime_dialog: Option<retime::RetimeDialog>,
    project_dialog: Option<project_dialog::ProjectDialog>,
    /// Open dialog for backup, restore or the notes folder.
    files: Option<files::FilesDialog>,
    /// Where the notes folder is remembered. None keeps the choice for this session only.
    folders: Option<FolderConfig>,
    /// The notes repositories of `syspad.conf`. Empty without one.
    repos: Vec<crate::repos::Repo>,
    /// The open window that manages the repository list.
    repo_manager: Option<repos::Manager>,
    /// Lines of the open `Import` dialog.
    import_reports: Vec<String>,
    /// The open Import MDZip window.
    mdzip: Option<mdzip::MdzipWindow>,
    /// Archives that wait for it.
    mdz_queue: Vec<PathBuf>,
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
    /// Open `Run a command` dialog, and the last command it ran.
    command: Option<command::CommandDialog>,
    last_command: String,
    /// The AI the user chose, and the keys of services.
    assistant: crate::assistant::Choice,
    keys: crate::keys::Keys,
    /// The open window that sends notes to an AI.
    agent_dialog: Option<agent::AgentDialog>,
    /// The last question to the AI, and its answer.
    answer: Option<answer::AnswerPanel>,
    meaning: meaning::Meaning,
    /// How git is started; tests isolate it from the user's git config.
    git_options: crate::git::Options,
    sync: sync::SyncState,
    /// Where drafts go, and the folder with the drafts of this notes folder. None writes no drafts.
    drafts_root: Option<PathBuf>,
    drafts_dir: Option<PathBuf>,
    /// The draft of each tab of this run, by tab id.
    draft_writers: std::collections::HashMap<u64, crate::drafts::Writer>,
    /// Drafts of earlier runs to offer back.
    found_drafts: Vec<(PathBuf, crate::drafts::Draft)>,
    /// The open "Go to line" box.
    go_to_line: Option<editor::GoToLine>,
    /// The open Table dialog of the Markdown toolbar.
    table: Option<format::TableDialog>,
    /// The open command palette.
    palette: Option<palette::Palette>,
    /// The open list of open notes, and the corner of its button that it hangs from.
    switcher: Option<switcher::Switcher>,
    ai_window: Option<ai::AiWindow>,
    /// What AI proposes to write, the state of its folder when it was read, and the open window.
    proposals: Vec<crate::proposals::Proposal>,
    proposals_stamp: Option<std::time::SystemTime>,
    proposal_window: Option<proposals::Window>,
    /// Past incidents like the open one of the active tab.
    similar: Backlinks,
    switcher_at: Option<egui::Pos2>,
    /// Files on their way to another program.
    carry: carry::Carry,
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
        let notes_dir_for_searches = notes_dir.clone();
        let folder_missing = !notes_dir.exists();
        let mut app = Self {
            store: NoteStore::new(notes_dir),
            notes: Vec::new(),
            projects: Vec::new(),
            session: Session::new(now()),
            picker: PickerState::default(),
            status: None,
            preview: false,
            focus_editor: true,
            paste_code: false,
            focus_picker: false,
            allow_close: false,
            sidebar: sidebar::SidebarState::default(),
            pending_delete: Vec::new(),
            index: SearchIndex::default(),
            index_gen: 0,
            backlinks: (None, Vec::new()),
            tasks: Default::default(),
            dictionary: Default::default(),
            meta_panel: Default::default(),
            show_about: false,
            help: help::HelpState::default(),
            show_settings: false,
            goto: None,
            bookmarks,
            layout: crate::layout::Layout::load(&notes_dir_for_searches),
            searches: crate::searches::Searches::load(&notes_dir_for_searches),
            settings,
            desktop: look::Desktop::default(),
            style_ready: false,
            fonts_pass: 0,
            system_fonts: None,
            texts: std::rc::Rc::new(crate::i18n::Texts::english()),
            system_locale: crate::i18n::system_locale(),
            load_texts: crate::i18n::Texts::new,
            texts_failed: None,
            preview_menu: None,
            kept_cursor: None,
            press_selection: None,
            right_press_selection: String::new(),
            tabs: vec![tabs::Tab::new(0)],
            active: 0,
            last_id: 0,
            dead_editors: Vec::new(),
            unfolded: Default::default(),
            show_active_tab: false,
            conflict: false,
            save_failed: false,
            find: find::Find::default(),
            templates: Vec::new(),
            attachments: Vec::new(),
            images: Vec::new(),
            attachment_dialog: None,
            paste_dialog: None,
            attachment_delete: None,
            open_file: Box::new(crate::opener::open),
            opening: Vec::new(),
            target_commits: Vec::new(),
            pick_attachments: Box::new(import::pick_attachments),
            attach_pick: None,
            drop_ask: None,
            folder_missing,
            template: None,
            template_delete: None,
            new_dialog: None,
            retime_dialog: None,
            project_dialog: None,
            files: None,
            folders: None,
            repos: Vec::new(),
            repo_manager: None,
            import_reports: Vec::new(),
            mdzip: None,
            mdz_queue: Vec::new(),
            import_pick: None,
            pick_on_start: None,
            pick_files: Box::new(import::pick_files),
            file_types: import::FileTypes::of_system(),
            file_types_result: None,
            folder_stamp: None,
            next_watch: 0.0,
            instance: None,
            messages: None,
            command: None,
            last_command: String::new(),
            assistant: Default::default(),
            keys: Default::default(),
            agent_dialog: None,
            answer: None,
            meaning: Default::default(),
            git_options: crate::git::Options::default(),
            sync: sync::SyncState::default(),
            drafts_root: None,
            drafts_dir: None,
            draft_writers: std::collections::HashMap::new(),
            found_drafts: Vec::new(),
            go_to_line: None,
            table: None,
            palette: None,
            switcher: None,
            ai_window: None,
            proposals: Vec::new(),
            proposals_stamp: None,
            proposal_window: None,
            similar: (None, Vec::new()),
            switcher_at: None,
            carry: Default::default(),
        };
        app.rescan();
        app
    }

    /// Like `new`, and remembers the notes folder the user chooses.
    pub fn with_folders(notes_dir: PathBuf, folders: FolderConfig) -> Self {
        let missing = notes_dir != folders.default_dir() && !notes_dir.exists();
        let default = notes_dir == folders.default_dir();
        let mut app = Self::new(notes_dir);
        // The default folder is made now, so a new installation starts with the templates.
        if default {
            let _ = std::fs::create_dir_all(app.store.dir());
        }
        app.add_default_templates();
        if missing {
            // A typo or a drive that is not plugged in.
            app.status = Some(crate::tr!("folder-missing", path = app.store.dir().display().to_string()));
        }
        app.use_drafts(folders.drafts_dir());
        app.repos = folders.repos();
        app.assistant = crate::assistant::Choice::parse(&folders.text().unwrap_or_default());
        app.meaning = meaning::Meaning::of(&folders);
        app.folders = Some(folders);
        app.load_look();
        app.remember_repo();
        app
    }

    /// Whether a repository of the list can be switched to: it exists and is not in use.
    fn can_switch_to(&self, i: usize) -> bool {
        self.repos.get(i).is_some_and(|r| r.dir.is_dir() && !crate::repos::same_dir(&r.dir, self.store.dir()))
    }

    /// Switches to a repository of the list, after asking about unsaved text.
    fn switch_repo(&mut self, i: usize, ctx: &egui::Context) {
        if self.can_switch_to(i) {
            self.request(Action::UseFolder(self.repos[i].dir.clone()), ctx);
        }
    }

    /// Adds the folder in use to the repository list, with the address of its git upstream.
    fn remember_repo(&mut self) {
        let Some(folders) = &self.folders else { return };
        let dir = self.store.dir().to_path_buf();
        if self.repos.iter().any(|r| crate::repos::same_dir(&r.dir, &dir)) {
            return;
        }
        let name = crate::repos::unique_name(&self.repos, &crate::repos::name_of(&dir));
        let git = crate::git::Git::new(dir.clone(), self.git_options.clone(), std::time::Duration::from_secs(5));
        let mut url = git.inspect().ok().and_then(|r| r.upstream).map(|u| u.url);
        if url.as_deref().is_some_and(crate::repos::secret_in) {
            url = None;
            self.status = Some(crate::tr!("repos-secret-address", name = name.to_string()));
        }
        self.repos.push(crate::repos::Repo { name, dir, url });
        if let Err(e) = folders.save_repos(&self.repos) {
            let file = folders.file().unwrap_or_default();
            self.status = Some(crate::tr!("repos-cant-save", path = file.display().to_string(), error = e.to_string()));
        }
    }

    /// Takes the look from this computer's `syspad.conf`. The first time, the look of the notes
    /// folder moves there, so nothing changes on screen.
    fn load_look(&mut self) {
        let Some(folders) = &self.folders else { return };
        match folders.text().filter(|t| crate::settings::has_look(t)) {
            Some(text) => self.settings = self.settings.with_look_of(&Settings::parse(&text)),
            None => {
                self.save_look();
                // The folder file keeps only its own lines from now on.
                let file = crate::settings::path(self.store.dir());
                if file.exists() {
                    self.save_settings();
                }
            }
        }
    }

    /// Closes all tabs, shows another notes folder and remembers it.
    fn use_folder(&mut self, dir: PathBuf) {
        self.save_layout();
        self.close_all_tabs();
        self.status = Some(crate::tr!("folder-now", path = dir.display().to_string()));
        if let Some(folders) = &self.folders
            && let Err(e) = folders.save(&dir)
        {
            self.status = Some(crate::tr!("folder-not-remembered", path = dir.display().to_string(), error = e.to_string()));
        }
        // Later starts on the new folder come here; those on the old one get their own window.
        if let Some(server) = &mut self.instance
            && !server.move_to(&dir)
        {
            self.status = Some(crate::tr!("folder-shared", path = dir.display().to_string()));
        }
        self.answer = None;
        self.bookmarks = Bookmarks::load(&dir);
        self.searches = crate::searches::Searches::load(&dir);
        self.layout = crate::layout::Layout::load(&dir);
        self.folder_missing = !dir.exists();
        self.store = NoteStore::new(dir);
        // Tabs are closed, so the old draft is gone; drafts of the new folder go to their own place.
        if let Some(root) = self.drafts_root.clone() {
            self.use_drafts(root);
        }
        self.reset_sync();
        self.sidebar = sidebar::SidebarState { tab: self.sidebar.tab, ..Default::default() };
        // A folder without settings takes over the current ones, but not sync: it needs the user's yes.
        let file = crate::settings::path(self.store.dir());
        if file.exists() {
            let loaded = Settings::load(&file);
            if self.folders.is_some() {
                // The look belongs to this computer.
                self.settings = loaded.with_look_of(&self.settings);
            } else {
                self.settings = loaded;
                self.style_ready = false;
            }
        } else {
            self.settings.git_sync = false;
            if self.settings != Settings::default() {
                self.save_settings();
            }
        }
        self.add_default_templates();
        self.rescan();
        self.remember_repo();
        self.restore_tabs();
    }

    fn rescan(&mut self) {
        // Taken first, so a note that lands during the scan is found on the next look.
        self.folder_stamp = folder_stamp(self.store.dir());
        // Only new and changed notes are opened, each once: this runs after each save, and on Windows opening is slow.
        let store = &self.store;
        let known = self.index.known_title();
        let read = std::cell::RefCell::new(std::collections::HashMap::new());
        let title = |p: &std::path::Path, m: &std::fs::Metadata| {
            known(p, m).or_else(|| {
                let text = store.load_lossy(p);
                let title = crate::store::title_in(&text);
                read.borrow_mut().insert(p.to_path_buf(), text);
                Some(title)
            })
        };
        let scanned = store.scan_known(title);
        drop(known);
        match scanned {
            Ok(notes) => self.notes = notes,
            Err(e) => self.status = Some(crate::tr!("cant-read", path = self.store.dir().display().to_string(), error = e.to_string())),
        }
        let mut read = read.into_inner();
        let store = &self.store;
        self.index.update(&self.notes, |p| read.remove(p).unwrap_or_else(|| store.load_lossy(p)));
        self.bookmarks.reload();
        self.searches.reload();
        self.reload_templates();
        self.reload_attachments();
        self.load_proposals();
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
            self.watch_proposals();
            self.reload_colours(ctx);
        }
        ctx.request_repaint_after_secs((self.next_watch - now) as f32);
    }

    /// Puts the note just saved in the lists, without reading the folder again.
    fn list_saved_note(&mut self, old: Option<&PathBuf>) {
        let Some(meta) = self.session.meta.clone() else { return };
        self.sidebar.days.reveal(meta.timestamp.date());
        self.notes.retain(|n| n.path != meta.path && Some(&n.path) != old);
        self.index.replace(old.map(PathBuf::as_path), &meta, &self.session.text);
        self.notes.push(meta);
        sort_notes(&mut self.notes);
        self.lists_changed();
    }

    fn lists_changed(&mut self) {
        self.projects = project_counts(&self.notes);
        self.index_gen += 1;
        self.dictionary = self.index.dictionary();
        if let Err(e) = self.dictionary.save(self.store.dir()) {
            self.status = Some(crate::tr!("cant-write", path = crate::dictionary::FILE_NAME, error = e.to_string()));
        }
        metadata::forget_missing(self);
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

    /// Saves the look in this computer's `syspad.conf` and the rest in the notes folder. Without
    /// a `syspad.conf` all of them stay in the notes folder.
    fn save_settings(&mut self) {
        let file = crate::settings::path(self.store.dir());
        let saved = if self.folders.is_some() {
            self.save_look();
            self.settings.save_folder(&file)
        } else {
            self.settings.save(&file)
        };
        if let Err(e) = saved {
            self.status = Some(crate::tr!("settings-cant-save", path = file.display().to_string(), error = e.to_string()));
        }
    }

    fn save_look(&mut self) {
        let Some(folders) = &self.folders else { return };
        let keys = crate::settings::LOOK_KEYS;
        if let Err(e) = folders.write_keys(|k| keys.contains(&k), &self.settings.look_text()) {
            let file = folders.file().unwrap_or_default();
            self.status = Some(crate::tr!("settings-cant-save", path = file.display().to_string(), error = e.to_string()));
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
            self.status = Some(crate::tr!("font-not-found", name = family.unwrap_or_default()));
            return;
        }
        ctx.set_fonts(definitions(data, self.bold_of(family.as_deref())));
        self.settings.font_family = family;
        self.save_settings();
    }

    /// The bold face of a system font family, if it has one.
    fn bold_of(&self, family: Option<&str>) -> Option<(Vec<u8>, u32)> {
        self.system_fonts.as_ref().and_then(|(fonts, _)| fonts.bold_data(family?))
    }

    /// Loads the texts again when the language to show has changed.
    fn refresh_texts(&mut self) {
        let want = crate::i18n::resolve(self.settings.language, self.system_locale.as_deref());
        if want != self.texts.lang() && self.texts_failed != Some(want) {
            self.load_language(want);
        }
        // `tr!` on this thread reads them.
        crate::i18n::set_current(self.texts.clone());
    }

    fn load_language(&mut self, want: crate::i18n::Lang) {
        match (self.load_texts)(want) {
            Ok(texts) => {
                self.texts = std::rc::Rc::new(texts);
                self.texts_failed = None;
            }
            Err(e) => {
                self.texts_failed = Some(want);
                self.status = Some(crate::tr!("texts-cant-load", language = want.native(), error = e));
            }
        }
    }

    /// Uses and saves the theme of the window.
    fn set_theme(&mut self, theme: crate::settings::Theme, ctx: &egui::Context) {
        self.settings.theme = theme;
        self.apply_theme(ctx);
        self.save_settings();
    }

    /// Applies the saved theme, font size and family on the first frame.
    fn setup_style(&mut self, ctx: &egui::Context) {
        if std::mem::replace(&mut self.style_ready, true) {
            return;
        }
        self.apply_theme(ctx);
        let mut data = None;
        if let Some(family) = self.settings.font_family.clone() {
            self.font_families();
            data = self.system_fonts.as_ref().and_then(|(fonts, _)| fonts.data(&family));
            if data.is_none() {
                self.status = Some(crate::tr!("font-not-found-default", name = family.to_string()));
            }
        }
        // The editor families exist from the next pass on.
        let bold = if data.is_some() { self.bold_of(self.settings.font_family.clone().as_deref()) } else { None };
        ctx.set_fonts(definitions(data, bold));
        self.fonts_pass = ctx.cumulative_pass_nr();
    }

    /// Takes the highlighted match, or the typed text, as the note's project.
    fn sync_project(&mut self) {
        self.session.project = self.picker.accept(&self.projects);
    }

    fn save_error(&mut self, e: SaveError) {
        self.save_failed = true;
        self.status = Some(match e {
            SaveError::Empty => crate::tr!("save-empty"),
            SaveError::Changed => {
                self.conflict = true;
                crate::tr!("save-changed")
            }
            SaveError::Io(_) => crate::tr!("save-cant", path = self.session.outside().unwrap_or(self.store.dir()).display().to_string(), error = e.to_string()),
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

    /// True when the note can be left without losing anything. Notes are saved only on purpose.
    fn may_leave(&mut self) -> bool {
        self.sync_project();
        !self.session.needs_save()
    }

    /// Updates picker, status and lists after a save. Warns about a leftover old file.
    fn after_save(&mut self, old: Option<PathBuf>) {
        self.save_failed = false;
        self.picker = picker_for(&self.session.project);
        if let Some(path) = self.session.outside() {
            self.status = Some(crate::tr!("saved", name = path.display().to_string()));
            return;
        }
        let new = self.session.meta.as_ref().map(|m| m.path.clone());
        self.list_saved_note(old.as_ref());
        if let (Some(old), Some(new)) = (&old, &new) {
            self.sidebar.selection.renamed(old, new);
            if let Some(path) = self.files.iter_mut().flat_map(|f| &mut f.notes).find(|p| *p == old) {
                path.clone_from(new);
            }
        }
        let name = new.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
        self.status = name.map(|n| crate::tr!("saved", name = n.to_string()));
        if let (Some(old), Some(new)) = (&old, &new)
            && old != new
            && let Err(e) = self.bookmarks.rename(old, new)
        {
            self.status = Some(crate::tr!("saved-no-bookmarks", error = e.to_string()));
        }
        if let Some(new) = &new {
            self.commit_saved(old.as_deref(), new);
            // The first save into a missing folder creates it, and it gets the templates then.
            if std::mem::take(&mut self.folder_missing) {
                self.add_default_templates();
            }
        }
        if let (Some(old), Some(new)) = (&old, &new)
            && let Some(done) = self.relink(old, new)
        {
            self.status = Some(format!("{}, {done}", self.status.clone().unwrap_or_default()));
        }
        if let Some(old) = old.filter(|o| Some(o) != new.as_ref() && o.exists()) {
            self.status = Some(crate::tr!("saved-not-removed", path = old.display().to_string()));
        }
    }

    /// Saves the text of a note again as a new note of the same project, and opens it.
    fn duplicate(&mut self, meta: &NoteMeta) {
        let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let text = match self.store.load(&meta.path) {
            Ok(text) => text,
            Err(e) => {
                self.status = Some(crate::tr!("duplicate-cant", name = name.to_string(), error = e.to_string()));
                return;
            }
        };
        match self.store.save_new(now(), &meta.project, &text) {
            Ok(copy) => {
                self.commit_saved(None, &copy.path);
                self.rescan();
                let copy_name = copy.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.open_note(copy);
                // A copy is made to be changed.
                self.preview = false;
                self.status = Some(crate::tr!("duplicated", name = copy_name.to_string()));
            }
            Err(e) => self.status = Some(crate::tr!("duplicate-cant", name = name.to_string(), error = e.to_string())),
        }
    }

    fn toggle_bookmark(&mut self, meta: &NoteMeta) {
        if let Err(e) = self.bookmarks.toggle(&meta.path) {
            self.status = Some(crate::tr!("bookmarks-cant-save", error = e.to_string()));
        }
        self.commit_bookmarks();
    }

    /// Points the links of other notes at a renamed note to its new file name, and saves them.
    /// A note with unsaved text in a tab is left as it is. Returns the text for the status bar, if any.
    fn relink(&mut self, old: &std::path::Path, new: &std::path::Path) -> Option<String> {
        let (old_name, new_name) = (note_name(old), note_name(new));
        if old_name == new_name {
            return None;
        }
        let targets: Vec<NoteMeta> = self.index.linking_to(&old_name).into_iter().filter(|m| m.path != new).cloned().collect();
        let (mut changed, mut skipped, mut failed) = (Vec::new(), 0, None);
        for meta in targets {
            if self.tab_of(&meta.path).is_some_and(|i| self.tab_session(i).needs_save()) {
                skipped += 1;
                continue;
            }
            let text = match self.store.load(&meta.path) {
                Ok(text) => text,
                Err(e) => {
                    failed = Some(format!("{}: {e}", note_name(&meta.path)));
                    continue;
                }
            };
            let (text, n) = crate::links::relink(&text, &old_name, &new_name);
            if n == 0 {
                continue;
            }
            match self.store.save_existing(&meta, &meta.project, &text) {
                Ok(saved) => {
                    self.index.replace(None, &saved, &text);
                    changed.push(saved.path);
                }
                Err(e) => failed = Some(format!("{}: {e}", note_name(&meta.path))),
            }
        }
        if !changed.is_empty() {
            self.index_gen += 1;
            let rels = changed.iter().map(|p| self.rel(p)).collect();
            self.commit_paths(rels, crate::git::links_message(&new_name));
            // The active tab shows the new links at once; other tabs load them when shown.
            self.reload_active();
        }
        let notes = |n: usize| crate::tr!("notes-count", n = n);
        let mut parts = Vec::new();
        if !changed.is_empty() {
            parts.push(crate::tr!("links-updated", notes = notes(changed.len())));
        }
        if skipped > 0 {
            parts.push(crate::tr!("links-skipped", notes = notes(skipped)));
        }
        if let Some(e) = failed {
            parts.push(crate::tr!("links-failed", error = e));
        }
        (!parts.is_empty()).then(|| parts.join("; "))
    }

    /// Opens the note a preview link points to.
    fn open_note_link(&mut self, ctx: &egui::Context) {
        let Some(name) = preview::take_note_click(ctx) else { return };
        match self.notes.iter().find(|m| m.path.file_name().is_some_and(|n| *n == *name)) {
            Some(meta) => {
                let meta = meta.clone();
                self.request(Action::Open { meta, edit: false, query: String::new() }, ctx);
            }
            None => self.status = Some(crate::tr!("note-not-found", name = name.to_string())),
        }
    }

    /// Notes that link to the note with this file name, as label and file name.
    fn backlink_rows(&self, name: &str) -> Vec<(String, String)> {
        self.index.linking_to(name).into_iter().map(|m| (note_label(m), note_name(&m.path))).collect()
    }

    /// For an open incident, the past incidents most like it, as label and file name.
    fn similar(&mut self) -> &[(String, String)] {
        let path = self.session.meta.as_ref().map(|m| m.path.clone());
        let key = path.map(|p| (p, self.index_gen));
        if self.similar.0 != key {
            let text = &self.session.text;
            let rows = key.as_ref().filter(|_| crate::tasks::is_open_incident(text)).map(|(path, _)| {
                let found = self.index.similar(text, Some(&note_name(path)), Some("Incident"), 5);
                found.into_iter().map(|(m, _)| (format!("{} · {}", note_label(m), m.timestamp.format("%Y-%m-%d")), note_name(&m.path))).collect()
            });
            self.similar = (key, rows.unwrap_or_default());
        }
        &self.similar.1
    }

    /// Notes that link to the note of the active tab, as label and file name.
    fn backlinks(&mut self) -> &[(String, String)] {
        let path = self.session.meta.as_ref().map(|m| m.path.clone());
        let key = path.clone().map(|p| (p, self.index_gen));
        if self.backlinks.0 != key {
            let name = path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
            let rows = name.map(|name| self.backlink_rows(&name));
            self.backlinks = (key, rows.unwrap_or_default());
        }
        &self.backlinks.1
    }

    /// True when the note at this path is in the active tab.
    fn is_open(&self, meta: &NoteMeta) -> bool {
        self.session.meta.as_ref().is_some_and(|m| m.path == meta.path)
    }

    /// Marks all these notes, or none of them if all are marked.
    fn bookmark_all(&mut self, notes: &[NoteMeta]) {
        let on = !notes.iter().all(|n| self.bookmarks.contains(&n.path));
        if let Err(e) = self.bookmarks.set(notes.iter().map(|n| n.path.as_path()), on) {
            self.status = Some(crate::tr!("bookmarks-cant-save", error = e.to_string()));
        }
        self.commit_bookmarks();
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
                Err(e) => errors.push(crate::tr!("trash-cant", name = name.to_string(), error = e.to_string())),
            }
        }
        if let Err(e) = self.bookmarks.set(moved.iter().map(|(_, p)| p.as_path()), false) {
            errors.push(crate::tr!("bookmarks-cant-update", error = e.to_string()));
        }
        self.commit_deleted(&moved.iter().map(|(_, p)| p.clone()).collect::<Vec<_>>());
        self.commit_bookmarks();
        let done = match moved.as_slice() {
            [] => None,
            [(name, _)] if errors.is_empty() => Some(crate::tr!("trashed", name = name.to_string())),
            _ => Some(crate::tr!("trashed-many", n = moved.len())),
        };
        self.status = Some(done.into_iter().chain(errors).collect::<Vec<_>>().join(". "));
        self.rescan();
    }

    /// Runs the action, or first asks what to do with unsaved changes.
    fn request(&mut self, action: Action, ctx: &egui::Context) {
        self.sync_project();
        // The row of the open note only goes back to it.
        if self.session.needs_save() && matches!(&action, Action::Open { meta, .. } if self.is_open(meta)) {
            self.focus_editor = true;
            if let Action::Open { query, .. } = &action {
                self.show_match(query, ctx);
            }
            return;
        }
        // Closing another tab doesn't touch the active one, but its own text is shown before it is asked about.
        if let Action::CloseTab(id) = action
            && id != self.tabs[self.active].id
            && let Some(i) = self.tab_index(id)
            && self.tab_session(i).needs_save()
        {
            self.activate(i);
            self.session.pending = Some(action);
            return;
        }
        // A note with unsaved text is asked about in its tab before it gets another timestamp.
        if let Action::Retime(meta) = &action
            && let Some(i) = self.tab_of(&meta.path)
            && self.tab_session(i).needs_save()
        {
            if i != self.active {
                self.activate(i);
            }
            self.session.pending = Some(action);
            return;
        }
        let other = matches!(action, Action::CloseTab(id) if id != self.tabs[self.active].id);
        // Saving may rename the open note, so a copy of it takes the name it has after the save.
        let copy_open = matches!(&action, Action::Duplicate(meta) if self.is_open(meta));
        // These keep the unsaved text in its tab, which stays red.
        let keeps = match &action {
            Action::Open { .. } | Action::New | Action::Template(_) | Action::Switch(_) | Action::Retime(_) => true,
            // These ask for each tab of these notes with unsaved text when they run.
            Action::MoveTo(..) | Action::SetProject(..) => true,
            // These ask for each tab with unsaved text when they run.
            Action::UseFolder(_) | Action::Close | Action::CloseTabs(_) => true,
            Action::Duplicate(_) => !copy_open,
            Action::CloseTab(_) => false,
        };
        if keeps || other || self.may_leave() {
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
            Action::Retime(meta) => retime::open(self, meta),
            Action::MoveTo(notes, i) => {
                let paths: Vec<PathBuf> = notes.iter().map(|n| n.path.clone()).collect();
                if !self.ask_for(&paths, Action::MoveTo(notes.clone(), i)) {
                    transfer::move_notes(self, notes, i);
                }
            }
            Action::SetProject(notes, project) => {
                let paths: Vec<PathBuf> = notes.iter().map(|n| n.path.clone()).collect();
                if !self.ask_for(&paths, Action::SetProject(notes.clone(), project.clone())) {
                    project_dialog::apply(self, notes, &project);
                }
            }
            Action::UseFolder(dir) => {
                if !self.ask_next(Action::UseFolder(dir.clone())) {
                    self.use_folder(dir);
                }
            }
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
            Action::CloseTabs(ids) => {
                if !self.ask_tabs(&ids, Action::CloseTabs(ids.clone())) {
                    self.close_tabs(&ids);
                }
            }
            Action::Close => {
                if !self.ask_next(Action::Close) {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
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
        // Before Ctrl+P, which also matches Ctrl+Shift+P.
        if ctx.input_mut(|i| i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::P)) {
            palette::open(self);
        }
        // Before Ctrl+O, which also matches Ctrl+Shift+O.
        if self.folders.is_some() && ctx.input_mut(|i| i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::O)) {
            self.sidebar.open_repos = true;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::O)) {
            palette::open_notes(self);
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::E)) {
            switcher::open(self);
        }
        if ctx.input_mut(|i| i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::C)) {
            self.copy_active_file(ctx, false);
        }
        for (tab, _, _, key) in sidebar::VIEWS {
            if ctx.input_mut(|i| i.consume_key(cmd, key)) {
                sidebar::show_view(self, tab);
            }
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
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::R)) {
            self.open_command();
        }
        if !self.preview && ctx.input_mut(|i| i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::V)) {
            editor::paste_as_code(self, ctx);
        }
        if !self.preview && ctx.input_mut(|i| i.consume_key(cmd, egui::Key::T)) {
            editor::insert_timeline(self, ctx);
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::H)) {
            self.open_replace();
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::J)) {
            editor::open_go_to_line(self);
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::M)) {
            metadata::toggle(self);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.help.open = true;
        }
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
            self.ask_new_note(ctx);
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
        // An open template waits first; then each tab with unsaved text is asked about in turn.
        if asked && !self.allow_close && (self.template_blocks_close() || self.ask_next(Action::Close)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }
}

impl eframe::App for SyspadApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_layout();
        self.carry_stop();
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.carry_release(ctx, input);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.carry_tick(&ctx, frame);
        // Ignored after the first frame: egui adds a plugin type only once.
        ctx.add_plugin(preview::PlainCopy);
        self.refresh_texts();
        self.setup_style(&ctx);
        self.poll_mode(&ctx);
        self.handle_close(&ctx);
        if let Some(r) = ctx.input(|i| i.viewport().inner_rect) {
            self.layout.window = Some([r.width(), r.height()]);
        }
        let asking = self.session.pending.is_some() || self.conflict || !self.pending_delete.is_empty();
        let dialog = self.show_about
            || self.show_settings
            || self.files.is_some()
            || self.template.is_some()
            || self.template_delete.is_some()
            || self.new_dialog.is_some()
            || self.retime_dialog.is_some()
            || self.project_dialog.is_some()
            || self.attachment_dialog.is_some()
            || self.paste_dialog.is_some()
            || self.attachment_delete.is_some()
            || self.drop_ask.is_some()
            || !self.import_reports.is_empty()
            || self.mdzip.is_some()
            || self.file_types_result.is_some()
            || self.command.is_some()
            || self.agent_dialog.is_some()
            || self.sync.window.open
            || !self.sync.secrets.is_empty()
            || !self.found_drafts.is_empty()
            || self.palette.is_some()
            || self.switcher.is_some()
            || self.ai_window.is_some()
            || self.proposal_window.is_some()
            || self.repo_manager.is_some();
        if !asking && !dialog {
            self.shortcuts(&ctx);
            self.paste_image(&ctx);
        }
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                if self.folders.is_some() {
                    sidebar::repo_picker(self, ui);
                    ui.separator();
                }
                let text = &self.session.text;
                if metadata::applies(self) {
                    ui.label(kind_name(text));
                    ui.separator();
                }
                let words = crate::tr!("status-words", n = text.split_whitespace().count());
                let characters = crate::tr!("status-characters", n = text.chars().count());
                ui.label(crate::tr!("status-lines", n = text.lines().count())).on_hover_text(format!("{words}\n{characters}"));
                if !self.preview {
                    let (line, column) = crate::edit::position(&self.session.text, editor::caret(self, &ctx));
                    ui.separator();
                    ui.label(crate::tr!("status-position", line = line, column = column));
                }
                let (done, total) = crate::markdown::task_count(&self.session.text);
                if total > 0 {
                    ui.separator();
                    ui.label(crate::tr!("status-done", done = done, total = total)).on_hover_text(crate::tr!("status-done-hover"));
                }
                if let Some(status) = &self.status {
                    ui.separator();
                    ui.label(status);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.save_state(ui);
                    sync::status(self, ui);
                    tasks::due_reminder(self, ui);
                    proposals::waiting(self, ui);
                });
            });
        });
        answer::poll(self);
        self.watch_meaning(ui.ctx());
        let max = ui.available_width() / 3.0;
        let wide = self.layout.sidebar.unwrap_or(300.0).min(max);
        let side = egui::Panel::left("sidebar").resizable(true).default_size(wide).max_size(max).show(ui, |ui| sidebar::show(self, ui));
        self.layout.sidebar = Some(side.response.rect.width());
        egui::CentralPanel::default().show(ui, |ui| editor::show(self, ui));
        dialog::show(self, &ctx);
        dialog::show_conflict(self, &ctx);
        dialog::show_delete(self, &ctx);
        dialog::show_about(self, &ctx);
        help::show(self, &ctx);
        settings::show(self, &ctx);
        repos::show(self, &ctx);
        files::show(self, &ctx);
        templates::show(self, &ctx);
        retime::show(self, &ctx);
        project_dialog::show(self, &ctx);
        attachments::show(self, &ctx);
        mdzip::show(self, &ctx);
        import::show(self, &ctx);
        import::show_file_types(self, &ctx);
        command::show(self, &ctx);
        agent::show(self, &ctx);
        ai::show(self, &ctx);
        proposals::show(self, &ctx);
        sync::show(self, &ctx);
        sync::show_secret(self, &ctx);
        drafts::show(self, &ctx);
        editor::show_go_to_line(self, &ctx);
        format::show_table(self, &ctx);
        palette::show(self, &ctx);
        switcher::show(self, &ctx);
        self.poll_import(&ctx);
        self.take_dropped(&ctx);
        self.open_linked(&ctx);
        self.open_note_link(&ctx);
        self.poll_opening();
        transfer::poll(self, &ctx);
        self.poll_attachment_pick();
        self.poll_sync(&ctx);
        self.poll_messages(&ctx);
        self.watch_folder(&ctx);
        self.draft_tick(ctx.input(|i| i.time));
    }
}

/// Kind of note from its metadata, or that it has none.
fn kind_name(text: &str) -> String {
    let kind = crate::metadata::find(text).and_then(|m| {
        let value = |key: &str| m.get(key).map(|f| f.value.clone()).filter(|v| !v.is_empty());
        let (category, work_type) = (value("Category"), value("WorkType"));
        let kind = crate::metadata::Kind::of(category.as_deref(), work_type.as_deref());
        kind.map(|k| k.name().to_string()).or(category)
    });
    kind.unwrap_or_else(|| crate::tr!("status-unclassified"))
}

impl SyspadApp {
    /// Whether the text is saved, at the right end of the status bar. The time of the note shows on hover.
    fn save_state(&self, ui: &mut egui::Ui) {
        if self.session.is_blank() {
            return;
        }
        let text = if self.session.is_dirty() {
            egui::RichText::new(format!("• {}", crate::tr!("status-unsaved"))).color(ui.visuals().text_color())
        } else {
            egui::RichText::new(crate::tr!("status-saved")).color(ui.visuals().weak_text_color())
        };
        let label = ui.label(text);
        if self.session.outside().is_none() {
            let time = self.session.timestamp.format("%Y-%m-%d %H:%M:%S").to_string();
            label.on_hover_text(crate::tr!("status-note-time", time = time));
        }
    }
}

/// Last change of the folder. Adding, removing or renaming a file in it changes this.
fn folder_stamp(dir: &std::path::Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(dir).and_then(|m| m.modified()).ok()
}

fn count_notes(n: usize) -> String {
    crate::tr!("notes-count", n = n)
}

/// Current local time without fractions of a second.
pub fn now() -> NaiveDateTime {
    let t = Local::now().naive_local();
    t.with_nanosecond(0).unwrap_or(t)
}

#[cfg(test)]
mod tests;

/// The note and index generation backlinks were found for, and the backlinks as label and file name.
type Backlinks = (Option<(PathBuf, u64)>, Vec<(String, String)>);

/// Title and project of a note, for lists of links.
fn note_label(m: &NoteMeta) -> String {
    let title = crate::links::plain_title(&m.title);
    let title = if title.is_empty() { note_name(&m.path) } else { title.to_string() };
    format!("{title} · {}", m.project)
}

/// File name of a note, for links and labels.
fn note_name(path: &std::path::Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

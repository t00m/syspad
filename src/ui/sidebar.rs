//! Left panel: menu, the Notes view (search, project, period, calendar) and Bookmarks.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use chrono::{Datelike, Local, NaiveDate};
use eframe::egui;

use super::{attachments, files, templates, SyspadApp};
use crate::bookmarks::Bookmarks;
use crate::query::{month_grid, Period};
use crate::search::{MetaFilter, SearchCache};
use crate::session::Action;
use crate::store::NoteMeta;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tab {
    Notes,
    Bookmarks,
    Templates,
    Attachments,
    Images,
    Tasks,
    Searches,
}

pub(super) struct SidebarState {
    pub tab: Tab,
    /// Ctrl+Shift+O asks for the repository dropdown to open on the next frame.
    pub open_repos: bool,
    pub query: String,
    /// The search is a regular expression.
    pub regex: bool,
    /// The search looks for notes with a similar meaning.
    pub meaning: bool,
    /// The notes show as a tree while browsing, or in a search. Off is the default layout, a list by day.
    pub browse_tree: bool,
    pub search_tree: bool,
    pub project: Option<String>,
    pub period: Period,
    /// Metadata filters: a note must give each value to its property.
    pub meta_filters: Vec<MetaFilter>,
    /// Property picked in the Metadata dropdown, waiting for its value.
    pub meta_key: Option<String>,
    pub focus_search: bool,
    pub cache: SearchCache,
    pub selection: Selection,
    /// Open and closed days of the notes list.
    pub days: Days,
    /// A note the Notes list scrolls to once, after Show in Notes.
    pub scroll_to: Option<PathBuf>,
    /// Search of the Attachments view, and a request to focus it.
    pub attach_query: String,
    pub attach_focus: bool,
    /// The same for the Images view.
    pub image_query: String,
    pub image_focus: bool,
    /// Name typed for the search to save, while its field shows.
    pub save_name: Option<String>,
    pub save_focus: bool,
    /// A search to save, once the panel is drawn.
    pub to_save: Option<crate::searches::Saved>,
    /// What the metadata of each note says, read again when the notes changed.
    pub facts: Option<(u64, Facts)>,
}

/// What the metadata of each note says about its work.
pub(super) type Facts = std::collections::HashMap<PathBuf, crate::tasks::Facts>;

/// Selected rows of the note list. Only notes the list shows can be selected.
#[derive(Default)]
pub(super) struct Selection {
    pub paths: BTreeSet<PathBuf>,
    /// Last row clicked, where a Shift+click range starts.
    anchor: Option<PathBuf>,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            tab: Tab::Notes,
            open_repos: false,
            query: String::new(),
            regex: false,
            meaning: false,
            browse_tree: false,
            search_tree: false,
            project: None,
            period: Period::recent(Local::now().date_naive()),
            meta_filters: Vec::new(),
            meta_key: None,
            focus_search: false,
            cache: SearchCache::default(),
            selection: Selection::default(),
            days: Days::default(),
            scroll_to: None,
            attach_query: String::new(),
            attach_focus: false,
            image_query: String::new(),
            image_focus: false,
            save_name: None,
            save_focus: false,
            to_save: None,
            facts: None,
        }
    }
}

impl SidebarState {
    /// True if the notes show as a tree. Browsing and searching each keep their own choice.
    fn as_tree(&self) -> bool {
        if self.query.trim().is_empty() { self.browse_tree } else { self.search_tree }
    }

    /// Switches between tree and list, for browsing or for searching, whichever is on.
    fn switch_layout(&mut self) {
        let choice = if self.query.trim().is_empty() { &mut self.browse_tree } else { &mut self.search_tree };
        *choice = !*choice;
    }

    /// Adds a metadata filter, unless the same one is set already. Values ignore case, as the filter does.
    pub fn add_filter(&mut self, key: &str, value: &str) {
        let same = |(k, v): &MetaFilter| k == key && v.to_lowercase() == value.to_lowercase();
        if !self.meta_filters.iter().any(same) {
            self.meta_filters.push((key.to_string(), value.to_string()));
        }
    }
}

impl Selection {
    /// Follows a note whose file got another name.
    pub fn renamed(&mut self, old: &Path, new: &Path) {
        if self.paths.remove(old) {
            self.paths.insert(new.to_path_buf());
        }
        if self.anchor.as_deref() == Some(old) {
            self.anchor = Some(new.to_path_buf());
        }
    }

    /// Ctrl+click adds or removes a row. Shift+click takes the rows since the last click, Ctrl+Shift+click adds them.
    fn select(&mut self, list: &[(&NoteMeta, &str)], path: &Path, modifiers: egui::Modifiers) {
        let row = |p: &Path| list.iter().position(|(n, _)| n.path == p);
        if modifiers.shift {
            if !modifiers.command {
                self.paths.clear();
            }
            let Some(end) = row(path) else { return };
            let start = self.anchor.as_deref().and_then(row).unwrap_or(end);
            self.paths.extend(list[start.min(end)..=start.max(end)].iter().map(|(n, _)| n.path.clone()));
            return;
        }
        if !self.paths.remove(path) {
            self.paths.insert(path.to_path_buf());
        }
        self.anchor = Some(path.to_path_buf());
    }
}

/// A year, month or day row of the notes list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Node {
    Year(i32),
    Month(i32, u32),
    Day(NaiveDate),
}

impl Node {
    /// True if the date falls in this year, month or day.
    fn holds(self, date: NaiveDate) -> bool {
        match self {
            Node::Year(y) => date.year() == y,
            Node::Month(y, m) => date.year() == y && date.month() == m,
            Node::Day(d) => date == d,
        }
    }

    /// The year, month and day rows a date sits under.
    fn path(date: NaiveDate) -> [Node; 3] {
        [Node::Year(date.year()), Node::Month(date.year(), date.month()), Node::Day(date)]
    }

    /// How many steps in the row sits: 0 for a year.
    fn depth(self) -> usize {
        match self {
            Node::Year(_) => 0,
            Node::Month(..) => 1,
            Node::Day(_) => 2,
        }
    }

    /// `2026`, `12 December` or `17 Thu`, in the window's language.
    fn label(self) -> String {
        match self {
            Node::Year(y) => y.to_string(),
            Node::Month(_, m) => format!("{m:02} {}", month_name(m)),
            Node::Day(d) => format!("{:02} {}", d.day(), weekday_name(d, "weekday-short")),
        }
    }
}

/// Which years, months and days of the notes list are open. Kept in memory only, so each start shows the path to
/// the newest day open.
#[derive(Default)]
pub(super) struct Days {
    opened: BTreeSet<Node>,
    closed: BTreeSet<Node>,
    /// Rows closed during the search for `search_for`.
    search_closed: BTreeSet<Node>,
    search_for: String,
}

impl Days {
    /// True if there is a search. A new text forgets the rows closed during the last one.
    fn searching(&mut self, query: &str) -> bool {
        let query = query.trim();
        if self.search_for != query {
            self.search_for = query.to_string();
            self.search_closed.clear();
        }
        !query.is_empty()
    }

    /// Opens or closes the year, month and day of every date.
    pub fn set_all(&mut self, dates: impl Iterator<Item = NaiveDate>, open: bool, query: &str) {
        let searching = self.searching(query);
        for node in dates.flat_map(Node::path) {
            let (add, remove) = match (searching, open) {
                (true, true) => {
                    self.search_closed.remove(&node);
                    continue;
                }
                (true, false) => {
                    self.search_closed.insert(node);
                    continue;
                }
                (false, true) => (&mut self.opened, &mut self.closed),
                (false, false) => (&mut self.closed, &mut self.opened),
            };
            remove.remove(&node);
            add.insert(node);
        }
    }

    /// True if the row shows what is under it. `newest` is the date of the newest note in the list: its year, month
    /// and day are open unless the user closed them. While searching, every row is open unless closed during this
    /// search.
    pub fn is_open(&mut self, node: Node, newest: NaiveDate, query: &str) -> bool {
        if self.searching(query) {
            return !self.search_closed.contains(&node);
        }
        self.opened.contains(&node) || (node.holds(newest) && !self.closed.contains(&node))
    }

    /// Opens a closed row, closes an open one. What is open under it stays so.
    pub fn toggle(&mut self, node: Node, newest: NaiveDate, query: &str) {
        let open = self.is_open(node, newest, query);
        if !query.trim().is_empty() {
            if open {
                self.search_closed.insert(node);
            } else {
                self.search_closed.remove(&node);
            }
        } else if open {
            self.opened.remove(&node);
            self.closed.insert(node);
        } else {
            self.closed.remove(&node);
            self.opened.insert(node);
        }
    }

    /// Opens the year, month and day of a note that was opened from outside the list.
    pub fn reveal(&mut self, day: NaiveDate) {
        for node in Node::path(day) {
            self.closed.remove(&node);
            self.search_closed.remove(&node);
            self.opened.insert(node);
        }
    }
}

/// Notes open in tabs, so the list can mark them.
#[derive(Default)]
pub(super) struct OpenNotes {
    pub paths: BTreeSet<PathBuf>,
    pub active: Option<PathBuf>,
    /// Repositories a note can move to, as index and name.
    pub targets: Vec<(usize, String)>,
    /// There is an AI to send notes to.
    pub agent: bool,
    /// Rows can be dragged into other programs.
    pub drag: bool,
}

/// What the user did on a row of the note list.
pub(super) enum RowAction {
    Open(NoteMeta),
    Edit(NoteMeta),
    Duplicate(NoteMeta),
    Retime(NoteMeta),
    MoveTo(NoteMeta, usize),
    Delete(NoteMeta),
    Bookmark(NoteMeta),
    Export(NoteMeta),
    ExportMdzip(NoteMeta),
    ExportHtml(NoteMeta),
    ShowInNotes(NoteMeta),
    Agent(NoteMeta),
    CopyPath(NoteMeta),
    CopyName(NoteMeta),
    /// Takes these files along with the pointer.
    Drag(Vec<PathBuf>),
}

const TIME_FORMAT: &str = "%Y-%m-%d %H:%M";
/// Time of a note row under its day row.
const DAY_TIME_FORMAT: &str = "%H:%M";
/// How far note rows sit right of their day row.
const DAY_INDENT: f32 = 14.0;
/// Width of the project filter, so both filters fit one row of the default panel.
const PROJECT_WIDTH: f32 = 76.0;
/// Widest repository name in the status bar; a longer one is cut with "…".
const REPO_WIDTH: f32 = 160.0;
/// Narrowest repository list, so rows with their folder keep their width.
const REPO_LIST_WIDTH: f32 = 260.0;

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    // The repository dropdown is in the status bar, so the menu and the view dropdown share the row.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        menu(app, ui);
        ui.spacing_mut().button_padding.x = 4.0;
        if let Some(tab) = view_picker(ui, app.sidebar.tab) {
            show_view(app, tab);
        }
    });
    ui.separator();
    if matches!(app.sidebar.tab, Tab::Templates | Tab::Attachments | Tab::Images | Tab::Tasks | Tab::Searches) {
        app.sidebar.selection.paths.clear();
    }
    selection_bar(app, ui);
    let action = match app.sidebar.tab {
        Tab::Notes => notes(app, ui),
        Tab::Bookmarks => bookmarks(app, ui),
        Tab::Templates => {
            templates::list(app, ui);
            None
        }
        Tab::Attachments => {
            attachments::list(app, ui, crate::attachments::Kind::Attachment);
            None
        }
        Tab::Images => {
            attachments::list(app, ui, crate::attachments::Kind::Image);
            None
        }
        Tab::Tasks => {
            super::tasks::list(app, ui);
            None
        }
        Tab::Searches => {
            super::searches::list(app, ui);
            None
        }
    };
    if let Some(action) = action {
        run_row_action(app, action, &ctx);
    }
    if let Some(search) = app.sidebar.to_save.take() {
        super::searches::save(app, search);
    }
}

/// Does what a note menu or a row click asked for, from any view or a tab.
pub(super) fn run_row_action(app: &mut SyspadApp, action: RowAction, ctx: &egui::Context) {
    // Only the Notes view has a search; its results open at the match.
    // Notes found by meaning rarely have its words.
    let words = !(app.sidebar.meaning && app.meaning.is_on());
    let query = if app.sidebar.tab == Tab::Notes && words { app.sidebar.query.clone() } else { String::new() };
    match action {
        RowAction::Open(meta) => {
            app.sidebar.selection = Selection { paths: BTreeSet::new(), anchor: Some(meta.path.clone()) };
            app.request(Action::Open { meta, edit: false, query }, ctx);
        }
        RowAction::Edit(meta) if app.is_open(&meta) => {
            app.preview = false;
            app.show_match(&query, ctx);
        }
        RowAction::Edit(meta) => app.request(Action::Open { meta, edit: true, query }, ctx),
        RowAction::Duplicate(meta) => app.request(Action::Duplicate(meta), ctx),
        RowAction::Retime(meta) => app.request(Action::Retime(meta), ctx),
        RowAction::MoveTo(meta, i) => app.request(Action::MoveTo(vec![meta], i), ctx),
        RowAction::Delete(meta) => app.pending_delete = vec![meta],
        RowAction::Bookmark(meta) => app.toggle_bookmark(&meta),
        RowAction::Export(meta) => app.open_export(vec![meta.path]),
        RowAction::ExportMdzip(meta) => app.open_export_mdzip(vec![meta.path]),
        RowAction::ExportHtml(meta) => app.open_export_html(meta.path),
        RowAction::Agent(meta) => app.open_agent(&[meta]),
        RowAction::ShowInNotes(meta) => show_in_notes(app, meta, ctx),
        RowAction::CopyPath(meta) => app.copy_to_clipboard(ctx, super::carry::full(&meta.path)),
        RowAction::CopyName(meta) => app.copy_to_clipboard(ctx, super::note_name(&meta.path)),
        RowAction::Drag(paths) => app.drag_out(ctx, &paths),
    }
}

/// Switches to the Notes view with the note in sight: the filters that hide it are cleared, its day opens,
/// the list scrolls to it, and it opens in a tab if it is not the active one.
pub(super) fn show_in_notes(app: &mut SyspadApp, meta: NoteMeta, ctx: &egui::Context) {
    show_view(app, Tab::Notes);
    let s = &mut app.sidebar;
    if !s.period.contains(meta.timestamp) {
        s.period = Period::All;
    }
    if s.project.as_deref().is_some_and(|p| p != meta.project) {
        s.project = None;
    }
    let found = |hits: Vec<crate::search::Hit>| hits.iter().any(|h| h.meta.path == meta.path);
    let hits = if s.regex {
        crate::search::pattern(&s.query).map(|re| app.index.search_regex(&re, None, Period::All, &[])).unwrap_or_default()
    } else {
        app.index.search_with(&s.query, None, Period::All, &[])
    };
    if !s.query.trim().is_empty() && !found(hits) {
        s.query.clear();
    }
    // Only the metadata filters the note doesn't match go.
    let index = &app.index;
    s.meta_filters.retain(|f| found(index.search_with("", None, Period::All, std::slice::from_ref(f))));
    s.days.reveal(meta.timestamp.date());
    s.scroll_to = Some(meta.path.clone());
    if !app.is_open(&meta) {
        app.request(Action::Open { meta, edit: false, query: String::new() }, ctx);
    }
}

/// The ☰ menu: files, import, git sync, settings and help.
fn menu(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = 4.0;
        let (name, hover) = (crate::tr!("menu-name"), crate::tr!("menu-hover"));
        let menu = egui::containers::menu::MenuButton::new(icon_text(ui, egui_phosphor::regular::LIST, ""));
        let (menu, _) = menu.ui(ui, |ui| {
            let files = [
                (crate::tr!("menu-backup"), files::Kind::Backup),
                (crate::tr!("menu-restore"), files::Kind::Restore),
                (crate::tr!("menu-folder"), files::Kind::Folder),
            ];
            for (label, kind) in files {
                if ui.button(label).clicked() {
                    app.open_files(kind);
                    ui.close();
                }
            }
            if ui.button(crate::tr!("menu-import")).clicked() {
                app.pick_import(String::new(), &ctx);
                ui.close();
            }
            super::import::file_types_item(app, ui);
            super::sync::menu_item(app, ui);
            ui.separator();
            let (settings, settings_hover) = (crate::tr!("menu-settings"), crate::tr!("menu-settings-hover"));
            let (help, help_hover, about) = (crate::tr!("menu-help"), crate::tr!("menu-help-hover"), crate::tr!("menu-about"));
            if ui.button(settings).on_hover_text(settings_hover).clicked() {
                app.show_settings = true;
                ui.close();
            }
            if ui.button(crate::tr!("menu-ai")).on_hover_text(crate::tr!("menu-ai-hover")).clicked() {
                super::ai::open(app);
                ui.close();
            }
            ui.separator();
            if ui.button(help).on_hover_text(help_hover).clicked() {
                app.help.open = true;
                ui.close();
            }
            if ui.button(about).clicked() {
                app.show_about = true;
                ui.close();
            }
        });
        menu.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        menu.on_hover_text(hover);
    });
}

/// Actions for the selected notes. It sits below the list, so rows don't move when it shows up.
fn selection_bar(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if app.sidebar.selection.paths.is_empty() {
        return;
    }
    let notes: Vec<NoteMeta> = app.notes.iter().filter(|n| app.sidebar.selection.paths.contains(&n.path)).cloned().collect();
    egui::Panel::bottom("selection").resizable(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(crate::tr!("sidebar-selected", n = notes.len()));
            if ui.button(crate::tr!("sidebar-clear")).on_hover_text("Esc").clicked() {
                app.sidebar.selection.paths.clear();
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(crate::tr!("note-open")).clicked() {
                // In the order of the list, newest first.
                let mut list = notes.clone();
                list.sort_by_key(|n| std::cmp::Reverse(n.timestamp));
                app.open_notes_all(&list);
            }
            if ui.button(crate::tr!("note-export-mdzip")).clicked() {
                app.open_export_mdzip(notes.iter().map(|n| n.path.clone()).collect());
            }
            if ui.button(crate::tr!("sidebar-copy-paths")).clicked() {
                let paths: Vec<String> = notes.iter().map(|n| super::carry::full(&n.path)).collect();
                app.copy_to_clipboard(&ui.ctx().clone(), paths.join("\n"));
            }
            if app.has_agent() && ui.button(crate::tr!("note-agent")).clicked() {
                app.open_agent(&notes);
            }
            let marked = notes.iter().all(|n| app.bookmarks.contains(&n.path));
            if ui.button(bookmark_label(marked)).clicked() {
                app.bookmark_all(&notes);
            }
            if ui.button(crate::tr!("note-trash")).clicked() {
                app.pending_delete = notes.clone();
            }
            if ui.button(crate::tr!("sidebar-set-project")).clicked() {
                super::project_dialog::open(app, notes.clone());
            }
            if let Some(i) = move_menu(ui, &super::transfer::targets(app)) {
                app.request(Action::MoveTo(notes.clone(), i), &ui.ctx().clone());
            }
        });
    });
}

fn bookmark_label(marked: bool) -> String {
    if marked { crate::tr!("note-unbookmark") } else { crate::tr!("note-bookmark") }
}

/// Search box, project and period filters, a calendar for short periods, then the notes.
fn notes(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let open = app.open_notes();
    let s = &mut app.sidebar;
    if s.facts.as_ref().is_none_or(|(g, _)| *g != app.index_gen) {
        s.facts = Some((app.index_gen, app.index.facts()));
    }
    // Right to left: the regex toggle at the right end, then the box in the width left.
    let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let resp = ui
        .allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tip = if s.regex { crate::tr!("find-regex-off") } else { crate::tr!("find-regex-on") };
            if ui.selectable_label(s.regex, ".*").on_hover_text(tip).clicked() {
                s.regex = !s.regex;
                s.meaning &= !s.regex;
            }
            if app.meaning.is_on() {
                let name = crate::tr!("meaning-title");
                let glyph = icon_text(ui, egui_phosphor::regular::BRAIN, "");
                let toggle = ui.add(egui::Button::selectable(s.meaning, glyph));
                toggle.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, s.meaning, &name));
                let tip = if s.meaning { crate::tr!("meaning-off") } else { crate::tr!("meaning-on") };
                if toggle.on_hover_text(tip).clicked() {
                    s.meaning = !s.meaning;
                    s.regex &= !s.meaning;
                }
            }
            let edit = egui::TextEdit::singleline(&mut s.query).hint_text(crate::tr!("sidebar-search")).desired_width(ui.available_width());
            ui.add(edit)
        })
        .inner;
    if std::mem::take(&mut s.focus_search) {
        resp.request_focus();
        // Select the old query so typing replaces it.
        let mut state = egui::TextEdit::load_state(ui.ctx(), resp.id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::select_all_str(&s.query)));
        state.store(ui.ctx(), resp.id);
    }
    if app.notes.is_empty() {
        empty_folder(app, ui);
        return None;
    }
    // Both filters on one row, a separator between them. A narrow panel wraps it.
    ui.horizontal_wrapped(|ui| {
        let label = ui.label(crate::tr!("sidebar-project"));
        let current = s.project.clone().unwrap_or_else(|| crate::tr!("sidebar-all"));
        egui::ComboBox::from_id_salt("project-filter")
            .width(PROJECT_WIDTH)
            .selected_text(current)
            .truncate()
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.project, None, crate::tr!("sidebar-all"));
                for p in &app.projects {
                    ui.selectable_value(&mut s.project, Some(p.name.clone()), format!("{} ({})", p.name, p.count));
                }
            })
            .response
            .labelled_by(label.id);
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        let label = ui.label(crate::tr!("sidebar-period"));
        period_kind_picker(ui, &mut s.period).labelled_by(label.id);
    });
    period_stepper(ui, &mut s.period);
    if matches!(s.period, Period::Month(..) | Period::Week(..) | Period::Day(_)) {
        calendar(ui, &app.notes, s.project.as_deref(), &mut s.period);
    }
    if app.dictionary.notes > 0 {
        metadata_filter(ui, &app.dictionary, s);
    }
    let by_meaning = s.meaning && app.meaning.is_on() && !s.query.trim().is_empty();
    if !by_meaning {
        super::searches::save_row(ui, s);
    }
    ui.separator();
    // Recent never limits a search or a metadata filter. Without them, the notes it hides are counted, from the same search.
    let recent = matches!(s.period, Period::Recent(_));
    let tree = s.as_tree();
    let asked = if recent { Period::All } else { s.period };
    if by_meaning {
        let all = s.cache.rows(&app.index, app.index_gen, ("", false), s.project.as_deref(), asked, &s.meta_filters);
        let found = app.meaning.closest(&s.query, all);
        let rows: Vec<_> = found.iter().map(|(m, line)| (m, line.as_str())).collect();
        app.meaning.heading(ui);
        return note_list(ui, &rows, &app.bookmarks, s.facts.as_ref().map(|f| &f.1), &mut s.selection, &open, Shape::Ranked, &mut s.scroll_to);
    }
    let found = s.cache.rows(&app.index, app.index_gen, (&s.query, s.regex), s.project.as_deref(), asked, &s.meta_filters);
    let limit = recent && s.query.trim().is_empty() && s.meta_filters.is_empty();
    let rows: Vec<_> =
        found.iter().filter(|(m, _)| !limit || s.period.contains(m.timestamp)).map(|(m, line)| (m, line.as_str())).collect();
    let hidden = found.len() - rows.len();
    let invalid = s.regex.then(|| crate::search::pattern(&s.query).err()).flatten();
    let picked = count_row(ui, rows.len(), invalid.map(|e| e.to_string()), tree);
    if let Some(ListButton::Expand | ListButton::Collapse) = picked {
        s.days.set_all(rows.iter().map(|(n, _)| n.timestamp.date()), picked == Some(ListButton::Expand), &s.query);
    }
    let switch = picked == Some(ListButton::Switch);
    let shape = if tree { Shape::Tree(&mut s.days, &s.query) } else { Shape::List };
    if hidden == 0 {
        let action = note_list(ui, &rows, &app.bookmarks, s.facts.as_ref().map(|f| &f.1), &mut s.selection, &open, shape, &mut s.scroll_to);
        if switch {
            s.switch_layout();
        }
        return action;
    }
    // The list scrolls in what is left above the older row, so the row stays in sight.
    let spacing = ui.spacing();
    let reserve = spacing.interact_size.y + 3.0 * spacing.item_spacing.y + 1.0;
    let size = egui::vec2(ui.available_width(), (ui.available_height() - reserve).max(0.0));
    let action = ui.allocate_ui(size, |ui| note_list(ui, &rows, &app.bookmarks, s.facts.as_ref().map(|f| &f.1), &mut s.selection, &open, shape, &mut s.scroll_to)).inner;
    if switch {
        s.switch_layout();
    }
    if older_row(ui, hidden) {
        s.period = Period::All;
    }
    action
}

/// What a folder without notes shows instead of filters and a list: how to get the first notes.
fn empty_folder(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    ui.add_space(DAY_GAP);
    ui.add(egui::Label::new(crate::tr!("empty-folder")).wrap());
    ui.add_space(DAY_GAP);
    let button = |ui: &mut egui::Ui, text: String| ui.add(egui::Button::new(text).min_size(egui::vec2(ui.available_width(), 0.0))).clicked();
    if button(ui, crate::tr!("empty-new")) {
        app.ask_new_note(&ctx);
    }
    if button(ui, crate::tr!("menu-import")) {
        app.pick_import(String::new(), &ctx);
    }
    if app.folders.is_some() && button(ui, crate::tr!("empty-other")) {
        app.open_files(files::Kind::Folder);
    }
}

/// A button of the note count line.
#[derive(Clone, Copy, PartialEq)]
enum ListButton {
    Expand,
    Collapse,
    Switch,
}

/// The number of notes, or that the pattern is not valid, then at the right end the buttons of the tree and the one
/// that switches between tree and list. Returns the button clicked.
fn count_row(ui: &mut egui::Ui, count: usize, invalid: Option<String>, tree: bool) -> Option<ListButton> {
    use egui_phosphor::regular as ph;
    let mut picked = None;
    let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let mut button = |ui: &mut egui::Ui, glyph: &str, name: String, what: ListButton| {
            let resp = ui.add(egui::Button::new(icon_text(ui, glyph, "")).frame_when_inactive(false));
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            if resp.on_hover_text(&name).clicked() {
                picked = Some(what);
            }
        };
        // Right to left. The switch shows the layout it goes to.
        if tree {
            button(ui, ph::LIST_BULLETS, crate::tr!("sidebar-as-list"), ListButton::Switch);
            if count > 0 {
                button(ui, ph::MINUS_SQUARE, crate::tr!("sidebar-collapse"), ListButton::Collapse);
                button(ui, ph::PLUS_SQUARE, crate::tr!("sidebar-expand"), ListButton::Expand);
            }
        } else {
            button(ui, ph::TREE_VIEW, crate::tr!("sidebar-as-tree"), ListButton::Switch);
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| match invalid {
            Some(e) => {
                ui.label(egui::RichText::new(crate::tr!("find-invalid")).color(ui.visuals().warn_fg_color)).on_hover_text(e);
            }
            None => note_count(ui, count),
        });
    });
    picked
}

/// Last row of a Recent list: how many notes it hides, and a link to show them. True on a click.
fn older_row(ui: &mut egui::Ui, hidden: usize) -> bool {
    ui.separator();
    ui.horizontal(|ui| {
        ui.weak(crate::tr!("sidebar-older", n = hidden));
        ui.link(crate::tr!("sidebar-show-all")).clicked()
    })
    .inner
}

/// Notes whose metadata gives a value to a property. Picking a property, then a value, adds a filter.
/// The filters add up, and each one shows below with a button that removes it.
fn metadata_filter(ui: &mut egui::Ui, d: &crate::dictionary::Dictionary, s: &mut SidebarState) {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        let label = ui.label(crate::tr!("sidebar-metadata")).on_hover_text(crate::tr!("sidebar-metadata-hover"));
        egui::ComboBox::from_id_salt("metadata-key-filter")
            .width(PROJECT_WIDTH)
            .selected_text(s.meta_key.clone().unwrap_or_else(|| crate::tr!("sidebar-choose")))
            .truncate()
            .show_ui(ui, |ui| {
                // Free text and dates make poor filters; the Period filter has the dates.
                for (key, p) in d.properties.iter().filter(|(k, _)| !unfiltered(k)) {
                    ui.selectable_value(&mut s.meta_key, Some(key.clone()), format!("{key} ({})", p.notes));
                }
            })
            .response
            .labelled_by(label.id);
        let Some(key) = s.meta_key.clone() else { return };
        let Some(p) = d.properties.get(&key) else { return };
        let mut values: Vec<(&String, &usize)> = p.values.iter().collect();
        values.sort_by(|a, b| b.1.cmp(a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        let is = ui.label(crate::tr!("sidebar-is"));
        egui::ComboBox::from_id_salt("metadata-value-filter")
            .width(PROJECT_WIDTH)
            .selected_text(crate::tr!("sidebar-choose"))
            .truncate()
            .show_ui(ui, |ui| {
                for (v, n) in values {
                    if ui.selectable_label(false, format!("{v} ({n})")).clicked() {
                        picked = Some((key.clone(), v.clone()));
                    }
                }
            })
            .response
            .labelled_by(is.id);
    });
    if let Some((k, v)) = picked {
        s.add_filter(&k, &v);
        s.meta_key = None;
    }
    filter_chips(ui, s);
}

/// The metadata filters in use, each with a button that removes it, and a link that removes them all.
fn filter_chips(ui: &mut egui::Ui, s: &mut SidebarState) {
    if s.meta_filters.is_empty() {
        return;
    }
    let mut remove = None;
    let mut clear = false;
    ui.horizontal_wrapped(|ui| {
        // An item that doesn't fit goes to the next row whole.
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        for (n, (k, v)) in s.meta_filters.iter().enumerate() {
            let text = format!("{k}: {v} {}", egui_phosphor::regular::X);
            let chip = ui.add(egui::Button::new(text).small().corner_radius(8.0));
            if chip.on_hover_text(crate::tr!("sidebar-filter-remove")).clicked() {
                remove = Some(n);
            }
        }
        if s.meta_filters.len() > 1 && ui.link(crate::tr!("sidebar-filter-clear")).clicked() {
            clear = true;
        }
    });
    if clear {
        s.meta_filters.clear();
    } else if let Some(n) = remove {
        s.meta_filters.remove(n);
    }
}

/// Properties the metadata filter leaves out: free text and dates.
pub(super) fn unfiltered(key: &str) -> bool {
    crate::metadata::TEXT_KEYS.contains(&key) || crate::metadata::is_date(key)
}

/// Bookmarked notes, newest first.
fn bookmarks(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let mut list: Vec<&NoteMeta> = app.notes.iter().filter(|n| app.bookmarks.contains(&n.path)).collect();
    list.sort_by_key(|n| std::cmp::Reverse(n.timestamp));
    note_count(ui, list.len());
    let rows: Vec<_> = list.iter().map(|n| (*n, n.title.as_str())).collect();
    let open = app.open_notes();
    if app.sidebar.facts.as_ref().is_none_or(|(g, _)| *g != app.index_gen) {
        app.sidebar.facts = Some((app.index_gen, app.index.facts()));
    }
    let facts = app.sidebar.facts.as_ref().map(|f| &f.1);
    note_list(ui, &rows, &app.bookmarks, facts, &mut app.sidebar.selection, &open, Shape::Bookmarks, &mut None)
}

pub(super) fn period_kind(p: Period) -> String {
    match p {
        Period::Recent(_) => crate::tr!("period-recent"),
        Period::All => crate::tr!("sidebar-all"),
        Period::Year(..) => crate::tr!("period-year"),
        Period::Month(..) => crate::tr!("period-month"),
        Period::Week(..) => crate::tr!("period-week"),
        Period::Day(_) => crate::tr!("period-day"),
    }
}

/// Kind of period. A new kind starts around the current period, or today.
fn period_kind_picker(ui: &mut egui::Ui, period: &mut Period) -> egui::Response {
    let day = period.reference_day().unwrap_or_else(|| Local::now().date_naive());
    let kind = period_kind(*period);
    let choices = [Period::recent(Local::now().date_naive()), Period::All, Period::year_of(day), Period::month_of(day), Period::week_of(day), Period::day_of(day)];
    egui::ComboBox::from_id_salt("period")
        .width(60.0)
        .selected_text(kind.clone())
        .show_ui(ui, |ui| {
            for choice in choices {
                let name = period_kind(choice);
                if ui.selectable_label(kind == name, &name).clicked() && kind != name {
                    *period = choice;
                }
            }
        })
        .response
}

/// Arrows to step to the previous or next period, then its name.
fn period_stepper(ui: &mut egui::Ui, period: &mut Period) {
    if matches!(period, Period::All | Period::Recent(_)) {
        return;
    }
    // Arrows first, so a long label wraps instead of widening the panel.
    ui.horizontal(|ui| {
        if ui.button("<").clicked() {
            *period = period.prev();
        }
        if ui.button(">").clicked() {
            *period = period.next();
        }
        ui.add(egui::Label::new(period_label(*period)).wrap());
    });
}

/// Month of the period. Days with notes are underlined; a click shows that day, or its week.
fn calendar(ui: &mut egui::Ui, notes: &[NoteMeta], project: Option<&str>, period: &mut Period) {
    let Some(shown) = period.reference_day() else { return };
    let (year, month) = (shown.year(), shown.month());
    let marked: std::collections::BTreeSet<u32> = notes
        .iter()
        .filter(|n| project.is_none_or(|p| n.project == p))
        .filter(|n| n.timestamp.year() == year && n.timestamp.month() == month)
        .map(|n| n.timestamp.day())
        .collect();
    let today = Local::now().date_naive();
    egui::Grid::new("month").num_columns(7).spacing([4.0, 2.0]).show(ui, |ui| {
        for n in 1..=7 {
            ui.weak(text_of(&format!("weekday-min-{n}")));
        }
        ui.end_row();
        for week in month_grid(year, month) {
            for cell in week {
                let Some(date) = cell.and_then(|d| NaiveDate::from_ymd_opt(year, month, d)) else {
                    ui.label("");
                    continue;
                };
                let mut text = egui::RichText::new(date.day().to_string());
                if marked.contains(&date.day()) {
                    text = text.strong().underline();
                }
                let inside = period.contains(date.and_hms_opt(12, 0, 0).unwrap_or_default());
                let mut button = egui::Button::selectable(inside, text);
                if date == today {
                    button = button.stroke(ui.visuals().selection.stroke);
                }
                if ui.add(button).clicked() {
                    *period = period.clicked(date);
                }
            }
            ui.end_row();
        }
    });
}

fn note_count(ui: &mut egui::Ui, n: usize) {
    match n {
        0 => {}
        n => _ = ui.weak(crate::tr!("notes-count", n = n)),
    }
}

/// Space above a day of the list.
const DAY_GAP: f32 = 8.0;

/// Height of a note in a list: its title, then a line in small text.
fn note_row_height(ui: &egui::Ui) -> f32 {
    let lines = ui.text_style_height(&egui::TextStyle::Body) + ui.fonts_mut(|f| f.row_height(&second_font(ui)));
    (lines + 2.0 + 2.0 * ROW_PADDING).round()
}

/// Font of the second line of a row: smaller than the title, still easy to read.
pub(super) fn second_font(ui: &egui::Ui) -> egui::FontId {
    let body = egui::TextStyle::Body.resolve(ui.style());
    egui::FontId::new((body.size * 0.85).round(), body.family)
}

/// Space above and below the text of a note row.
const ROW_PADDING: f32 = 3.0;

/// How a note row is drawn.
#[derive(Clone, Copy)]
struct RowLook {
    marked: bool,
    selected: bool,
    open: bool,
    active: bool,
    time_format: &'static str,
    day_shown: bool,
    /// It can be dragged into another program.
    drag: bool,
}

/// Today, Yesterday, or the day with its weekday, and its year if that is another one.
pub(super) fn day_label(date: NaiveDate, today: NaiveDate) -> String {
    match (today - date).num_days() {
        0 => crate::tr!("day-today"),
        1 => crate::tr!("day-yesterday"),
        _ => crate::tr!("day-other", weekday = weekday_name(date, "weekday-short"), date = short_date(date, date.year() != today.year())),
    }
}

/// A note in a list: its title and time, then its project, kind and status, and how late it is.
/// In a search the line that was found takes the place of kind and status.
fn note_row(ui: &mut egui::Ui, n: &NoteMeta, text: &str, facts: Option<&crate::tasks::Facts>, look: RowLook, today: NaiveDate) -> egui::Response {
    let title = crate::links::plain_title(&n.title);
    let title = if title.is_empty() { super::note_name(&n.path) } else { title.to_string() };
    let found = crate::links::plain_title(text);
    let size = egui::vec2(ui.available_width(), note_row_height(ui));
    let (rect, resp) = ui.allocate_exact_size(size, super::carry::sense(ui, look.drag));
    let star = if look.marked { "★ " } else { "" };
    let name = format!("{star}{} {} {found}", n.timestamp.format(look.time_format), n.project);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, look.selected, &name));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let v = ui.visuals().clone();
    let radius = v.widgets.inactive.corner_radius;
    let fill = match (look.selected, look.open) {
        (true, _) => v.selection.bg_fill,
        // A light tint for every open note, plus an outline for the one being edited.
        (_, true) => v.selection.bg_fill.gamma_multiply(0.3),
        _ => egui::Color32::TRANSPARENT,
    };
    if resp.hovered() && !look.selected {
        ui.painter().rect_filled(rect, radius, v.widgets.hovered.weak_bg_fill);
    }
    let stroke = match (look.active, resp.has_focus()) {
        (true, _) => v.selection.stroke,
        // Where the keyboard is.
        (_, true) => egui::Stroke::new(1.0, v.hyperlink_color),
        _ => egui::Stroke::NONE,
    };
    ui.painter().rect(rect, radius, fill, stroke, egui::StrokeKind::Inside);
    // Weak text can't be read on the color of a selected row.
    let on = |color: egui::Color32| if look.selected { v.selection.stroke.color } else { color };
    let (body, small) = (egui::TextStyle::Body.resolve(ui.style()), second_font(ui));
    let inner = rect.shrink2(egui::vec2(6.0, ROW_PADDING));
    let side = |ui: &egui::Ui, text: String, color: egui::Color32| ui.painter().layout_no_wrap(text, small.clone(), on(color));
    let line = |ui: &egui::Ui, mut job: egui::text::LayoutJob, width: f32| {
        job.wrap = egui::text::TextWrapping { max_width: width.max(0.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        ui.fonts_mut(|f| f.layout_job(job))
    };
    // First line: the title, then the time at the right end.
    let time = side(ui, n.timestamp.format(look.time_format_shown()).to_string(), v.weak_text_color());
    let mut job = egui::text::LayoutJob::default();
    job.append(&format!("{star}{title}"), 0.0, egui::TextFormat::simple(body, on(v.text_color())));
    let first = line(ui, job, inner.width() - time.size().x - 8.0);
    let base = inner.top() + (first.size().y - time.size().y) / 2.0;
    ui.painter().galley(egui::pos2(inner.right() - time.size().x, base), time, v.text_color());
    let second = inner.top() + first.size().y + 2.0;
    let cut = first.elided;
    ui.painter().galley(inner.min, first, v.text_color());
    // Second line: the project, what kind of note it is and its status, then when it is due.
    let due = facts.and_then(|f| f.due).map(|d| super::tasks::due_text(ui, d, today));
    let due = due.map(|(text, color)| side(ui, text, color.unwrap_or(v.weak_text_color())));
    let mut job = egui::text::LayoutJob::default();
    let chip = egui::TextFormat {
        background: if look.selected { egui::Color32::TRANSPARENT } else { v.selection.bg_fill.gamma_multiply(if v.dark_mode { 0.45 } else { 0.2 }) },
        ..egui::TextFormat::simple(small.clone(), on(v.strong_text_color()))
    };
    job.append(&format!(" {} ", n.project), 0.0, chip);
    let about = if found == title || found.is_empty() {
        facts.map(|f| [f.kind.as_deref(), f.status.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(", ")).unwrap_or_default()
    } else {
        found.to_string()
    };
    job.append(&about, 6.0, egui::TextFormat::simple(small.clone(), on(v.weak_text_color())));
    let used = due.as_ref().map_or(0.0, |g| g.size().x + 8.0);
    let galley = line(ui, job, inner.width() - used);
    ui.painter().galley(egui::pos2(inner.left(), second), galley, v.text_color());
    if let Some(due) = due {
        ui.painter().galley(egui::pos2(inner.right() - due.size().x, second), due, v.text_color());
    }
    if cut { resp.on_hover_text(title) } else { resp }
}

impl RowLook {
    /// The time on the row: without the day when a line above has it.
    fn time_format_shown(&self) -> &'static str {
        if self.day_shown { DAY_TIME_FORMAT } else { self.time_format }
    }
}

/// The views of the left panel: icon, name and key.
pub(super) const VIEWS: [(Tab, &str, &str, egui::Key); 7] = {
    use egui_phosphor::regular as ph;
    [
        (Tab::Notes, ph::NOTE, "Notes", egui::Key::Num1),
        (Tab::Bookmarks, ph::BOOKMARK_SIMPLE, "Bookmarks", egui::Key::Num2),
        (Tab::Templates, ph::STACK, "Templates", egui::Key::Num3),
        (Tab::Attachments, ph::PAPERCLIP, "Attachments", egui::Key::Num4),
        (Tab::Images, ph::IMAGE, "Images", egui::Key::Num5),
        (Tab::Tasks, ph::CHECK_SQUARE, "Tasks", egui::Key::Num6),
        (Tab::Searches, ph::MAGNIFYING_GLASS, "Searches", egui::Key::Num7),
    ]
};

/// Icons are this much larger than the text next to them.
pub(super) const ICON_SCALE: f32 = 1.3;

/// An icon at `ICON_SCALE` times the body size, then a word at the body size.
pub(super) fn icon_text(ui: &egui::Ui, icon: &str, word: &str) -> egui::text::LayoutJob {
    let font = egui::TextStyle::Button.resolve(ui.style());
    // Filled in by the widget, so a selected button or a hovered row gets its own text colour.
    let color = egui::Color32::PLACEHOLDER;
    let big = egui::FontId::new(font.size * ICON_SCALE, font.family.clone());
    let mut job = egui::text::LayoutJob::default();
    job.append(icon, 0.0, egui::TextFormat { valign: egui::Align::Center, ..egui::TextFormat::simple(big, color) });
    if !word.is_empty() {
        job.append(word, 4.0, egui::TextFormat { valign: egui::Align::Center, ..egui::TextFormat::simple(font, color) });
    }
    job
}

/// What the repository dropdown asked for.
enum RepoPick {
    Switch(usize),
    Add,
    Manage,
}

/// The repository dropdown of the status bar: the folders of `syspad.conf`, and a way to add one.
pub(super) fn repo_picker(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let current = crate::repos::position(&app.repos, app.store.dir());
    let name = current.map_or_else(|| crate::repos::name_of(app.store.dir()), |i| app.repos[i].name.clone());
    let home = std::env::home_dir();
    let mut picked = None;
    let text = icon_text(ui, egui_phosphor::regular::FOLDER, &name);
    let wide = ui.fonts_mut(|f| f.layout_job(text.clone()).size().x).min(REPO_WIDTH);
    let width = wide + ui.spacing().icon_width + ui.spacing().item_spacing.x + 2.0 * ui.spacing().button_padding.x;
    // Truncation follows the room the dropdown has, so it gets only this much.
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    let combo = ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        // The popup id of a ComboBox is its own id with "popup"; its own id comes from `IdSalt::new(salt)`.
        if std::mem::take(&mut app.sidebar.open_repos) {
            egui::Popup::open_id(&ctx, ui.make_persistent_id(egui::IdSalt::new("repository")).with("popup"));
        }
        egui::ComboBox::from_id_salt("repository")
            .width(width)
            .truncate()
            .selected_text(text)
            .show_ui(ui, |ui| {
                ui.set_min_width(REPO_LIST_WIDTH);
                for (i, r) in app.repos.iter().enumerate() {
                    let found = r.dir.is_dir();
                    let side = if found { crate::repos::branch(&r.dir) } else { Some(crate::tr!("repos-not-found")) };
                    let path = crate::repos::short_path(&r.dir, home.as_deref(), 34);
                    let selected = Some(i) == current;
                    let row = full_row(ui, found, selected, repo_row(ui, &r.name, &path, selected), side.as_deref());
                    row.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, found, selected, &r.name));
                    if row.clicked() {
                        picked = Some(RepoPick::Switch(i));
                    }
                    row.on_hover_text(r.dir.display().to_string()).on_disabled_hover_text(r.dir.display().to_string());
                }
                ui.separator();
                if ui.button(crate::tr!("repos-add")).on_hover_text(crate::tr!("repos-add-hover")).clicked() {
                    picked = Some(RepoPick::Add);
                }
                if ui.button(crate::tr!("repos-manage")).on_hover_text(crate::tr!("repos-manage-hover")).clicked() {
                    picked = Some(RepoPick::Manage);
                }
            })
    })
    .inner;
    combo.response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, crate::tr!("repos-picker"));
        info.current_text_value = Some(name.clone());
        info
    });
    combo.response.on_hover_text(format!("{name}\n{}\n\n{}", app.store.dir().display(), crate::tr!("repos-picker-hover")));
    match picked {
        Some(RepoPick::Switch(i)) => app.switch_repo(i, &ctx),
        Some(RepoPick::Add) => app.open_files(files::Kind::Folder),
        Some(RepoPick::Manage) => super::repos::open(app),
        None => {}
    }
}

/// A row of the repository dropdown: the name, and the folder under it in small faded text. On the
/// selected row the folder takes the row's text colour, which reads on the accent.
fn repo_row(ui: &egui::Ui, name: &str, path: &str, selected: bool) -> egui::text::LayoutJob {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let small = egui::TextStyle::Small.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    job.append(name, 0.0, egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER));
    let faded = if selected { egui::Color32::PLACEHOLDER } else { ui.visuals().weak_text_color() };
    job.append(&format!("\n{path}"), 0.0, egui::TextFormat::simple(small, faded));
    job
}

/// A dropdown row as wide as the list, so it hovers and clicks anywhere. `side` is drawn on it at the right.
fn full_row(ui: &mut egui::Ui, enabled: bool, selected: bool, text: egui::text::LayoutJob, side: Option<&str>) -> egui::Response {
    let side_width = side.map_or(0.0, |t| {
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.fonts_mut(|f| f.layout_no_wrap(t.to_string(), font, egui::Color32::PLACEHOLDER).size().x) + 2.0 * ui.spacing().item_spacing.x
    });
    let width = ui.available_width().max(ui.spacing().interact_size.x);
    let button = egui::Button::selectable(selected, text).min_size(egui::vec2(width, 0.0));
    let row = ui.add_enabled_ui(enabled, |ui| ui.add(button)).inner;
    if let Some(side) = side {
        // On the selected row the text takes the row colour, which reads on the accent.
        let color = if selected { ui.visuals().selection.stroke.color } else { ui.visuals().weak_text_color() };
        let at = egui::Rect::from_min_max(egui::pos2(row.rect.right() - side_width, row.rect.top()), row.rect.max);
        let label = egui::Label::new(egui::RichText::new(side).color(color)).selectable(false);
        ui.place(at, label);
    }
    row
}

/// The name of a view in the window's language.
pub(super) fn view_label(tab: Tab) -> String {
    match tab {
        Tab::Notes => crate::tr!("view-notes"),
        Tab::Bookmarks => crate::tr!("view-bookmarks"),
        Tab::Templates => crate::tr!("view-templates"),
        Tab::Attachments => crate::tr!("view-attachments"),
        Tab::Images => crate::tr!("view-images"),
        Tab::Tasks => crate::tr!("view-tasks"),
        Tab::Searches => crate::tr!("view-searches"),
    }
}

/// The view dropdown. Returns the view picked this frame.
fn view_picker(ui: &mut egui::Ui, current: Tab) -> Option<Tab> {
    let (_, icon, _, _) = VIEWS.iter().find(|v| v.0 == current).copied().unwrap_or(VIEWS[0]);
    let name = view_label(current);
    let mut picked = None;
    let combo = egui::ComboBox::from_id_salt("view")
        .width(ui.available_width())
        .selected_text(icon_text(ui, icon, &name))
        .show_ui(ui, |ui| {
            for (n, (tab, icon, _, _)) in VIEWS.into_iter().enumerate() {
                let key = format!("Ctrl+{}", n + 1);
                let name = view_label(tab);
                let row = full_row(ui, true, tab == current, icon_text(ui, icon, &name), Some(&key));
                row.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, tab == current, &name));
                if row.clicked() {
                    picked = Some(tab);
                }
            }
        });
    combo.response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, crate::tr!("view-name"));
        info.current_text_value = Some(name.clone());
        info
    });
    picked
}

/// Shows a view, as a pick in the dropdown, its key or the palette does.
pub(super) fn show_view(app: &mut SyspadApp, tab: Tab) {
    app.sidebar.tab = tab;
    match tab {
        Tab::Templates => app.reload_templates(),
        Tab::Attachments => {
            app.reload_attachments();
            app.sidebar.attach_focus = true;
        }
        Tab::Images => {
            app.reload_attachments();
            app.sidebar.image_focus = true;
        }
        Tab::Tasks => app.tasks.focus = true,
        Tab::Searches => app.searches.reload(),
        Tab::Notes | Tab::Bookmarks => {}
    }
}

/// A small frameless icon button, to leave room for the row text.
pub(super) fn icon(ui: &mut egui::Ui, glyph: &str) -> egui::Response {
    ui.add(egui::Button::new(glyph).small().frame(false))
}

/// Everything that can be done with one note.
/// Actions of a note. Outside the Notes view the menu also has Show in Notes.
pub(super) fn note_menu(
    ui: &mut egui::Ui,
    note: &NoteMeta,
    marked: bool,
    targets: &[(usize, String)],
    in_notes: bool,
    agent: bool,
    clicked: &mut Option<RowAction>,
) {
    let mut item = |label: String, action: fn(NoteMeta) -> RowAction| {
        if ui.button(label).clicked() {
            *clicked = Some(action(note.clone()));
            ui.close();
        }
    };
    if !in_notes {
        item(crate::tr!("note-show"), RowAction::ShowInNotes);
    }
    item(crate::tr!("note-open"), RowAction::Open);
    item(crate::tr!("note-edit"), RowAction::Edit);
    item(crate::tr!("note-duplicate"), RowAction::Duplicate);
    item(crate::tr!("note-retime"), RowAction::Retime);
    item(bookmark_label(marked), RowAction::Bookmark);
    item(crate::tr!("note-copy-path"), RowAction::CopyPath);
    item(crate::tr!("note-copy-name"), RowAction::CopyName);
    item(crate::tr!("note-export"), RowAction::Export);
    item(crate::tr!("note-export-mdzip"), RowAction::ExportMdzip);
    item(crate::tr!("note-export-html"), RowAction::ExportHtml);
    if agent {
        item(crate::tr!("note-agent"), RowAction::Agent);
    }
    item(crate::tr!("note-trash"), RowAction::Delete);
    if let Some(target) = move_menu(ui, targets) {
        *clicked = Some(RowAction::MoveTo(note.clone(), target));
    }
}

/// The "Move to repository" submenu, if there is anywhere to move to. Returns the index of the repository picked.
fn move_menu(ui: &mut egui::Ui, targets: &[(usize, String)]) -> Option<usize> {
    if targets.is_empty() {
        return None;
    }
    let mut picked = None;
    ui.menu_button(crate::tr!("note-move"), |ui| {
        for (i, name) in targets {
            if ui.button(name).clicked() {
                picked = Some(*i);
                ui.close();
            }
        }
    });
    picked
}

/// A row of the notes list: a day with its note count and whether it is open, or the note at this index.
enum Row {
    /// A year, month or day, its number of notes in the list, and whether it is open.
    Group(Node, usize, bool),
    /// The day of the notes below it, in the list.
    Day(NaiveDate),
    Note(usize),
}

/// How a note list shows its notes.
enum Shape<'a> {
    /// A flat list outside the Notes view.
    Bookmarks,
    /// The Notes view, the best match first.
    Ranked,
    /// A list in the Notes view, under a line per day.
    List,
    /// Under year, month and day rows, with the rows that are open and the search text.
    Tree(&'a mut Days, &'a str),
}

/// One row per note with a menu. Notes open in tabs are tinted. In a tree, the year, month and day rows open and
/// close on a click. Updates the selection; returns any other action.
#[allow(clippy::too_many_arguments)]
fn note_list(
    ui: &mut egui::Ui,
    list: &[(&NoteMeta, &str)],
    bookmarks: &Bookmarks,
    facts: Option<&Facts>,
    selection: &mut Selection,
    open: &OpenNotes,
    mut shape: Shape<'_>,
    scroll_to: &mut Option<PathBuf>,
) -> Option<RowAction> {
    if list.is_empty() {
        selection.paths.clear();
        ui.weak(crate::tr!("sidebar-no-notes"));
        return None;
    }
    let newest = list[0].0.timestamp.date();
    let rows: Vec<Row> = match &mut shape {
        Shape::Bookmarks | Shape::Ranked => (0..list.len()).map(Row::Note).collect(),
        Shape::List => {
            let mut rows = Vec::new();
            let mut day = None;
            for (i, (n, _)) in list.iter().enumerate() {
                let date = n.timestamp.date();
                if day.replace(date) != Some(date) {
                    rows.push(Row::Day(date));
                }
                rows.push(Row::Note(i));
            }
            rows
        }
        Shape::Tree(days, query) => {
            let mut rows = Vec::new();
            tree_rows(list, 0, days, newest, query, &mut rows);
            rows
        }
    };
    // Notes on screen: those of open days. Only they can be selected, so no action reaches a note the user can't see.
    let shown: Vec<(&NoteMeta, &str)> = rows.iter().filter_map(|r| if let Row::Note(i) = r { Some(list[*i]) } else { None }).collect();
    if !selection.paths.is_empty() {
        let paths: BTreeSet<&Path> = shown.iter().map(|(n, _)| n.path.as_path()).collect();
        selection.paths.retain(|p| paths.contains(p.as_path()));
    }
    let grouped = matches!(shape, Shape::Tree(..));
    let in_notes = !matches!(shape, Shape::Bookmarks);
    let time_format = if grouped { DAY_TIME_FORMAT } else { TIME_FORMAT };
    let mut clicked = None;
    let mut toggled = None;
    let row_height = ui.spacing().interact_size.y.max(ui.text_style_height(&egui::TextStyle::Body));
    let gap = ui.spacing().item_spacing.y;
    let note_height = note_row_height(ui);
    // Where each row starts, and where the last one ends.
    let mut tops = Vec::with_capacity(rows.len() + 1);
    let mut y = 0.0;
    for (i, row) in rows.iter().enumerate() {
        tops.push(y);
        y += gap + match row {
            Row::Note(_) => note_height,
            // Room above a day, so its notes read as one group.
            Row::Day(_) if i > 0 => row_height + DAY_GAP,
            _ => row_height,
        };
    }
    tops.push(y);
    let mut area = egui::ScrollArea::vertical().id_salt(if grouped { "note-tree" } else { "note-list" });
    // Show in Notes: the row of the note comes into view, a third down the list.
    if let Some(path) = scroll_to.take()
        && let Some(at) = rows.iter().position(|r| matches!(r, Row::Note(i) if list[*i].0.path == path))
    {
        area = area.vertical_scroll_offset((tops[at] - ui.available_height() / 3.0).max(0.0));
    }
    let today = super::now().date();
    // Only the rows in view are laid out, so long lists stay fast.
    area.show_viewport(ui, |ui, view| {
        ui.set_width(ui.available_width());
        ui.set_height(y);
        let origin = ui.max_rect().min;
        let first = tops.partition_point(|t| *t <= view.top()).saturating_sub(1);
        for (at, row) in rows.iter().enumerate().skip(first).take_while(|(at, _)| tops[*at] < view.bottom()) {
            let size = egui::vec2(ui.max_rect().width(), tops[at + 1] - tops[at] - gap);
            let place = egui::Rect::from_min_size(origin + egui::vec2(0.0, tops[at]), size);
            let (n, text) = match *row {
                Row::Note(i) => list[i],
                Row::Day(date) => {
                    let text = egui::RichText::new(day_label(date, today)).strong();
                    let builder = egui::UiBuilder::new().max_rect(place).layout(egui::Layout::left_to_right(egui::Align::Max));
                    ui.scope_builder(builder, |ui| ui.add(egui::Label::new(text).truncate().selectable(false)));
                    continue;
                }
                Row::Group(node, count, is_open) => {
                    let builder = egui::UiBuilder::new().max_rect(place);
                    if ui.scope_builder(builder, |ui| group_row(ui, node, count, is_open, row_height)).inner {
                        toggled = Some(node);
                    }
                    continue;
                }
            };
            let marked = bookmarks.contains(&n.path);
            let row = |ui: &mut egui::Ui| {
                if grouped {
                    // Under its day: three steps in.
                    ui.add_space(3.0 * DAY_INDENT);
                }
                let dots = egui::Button::new("•••").small().frame(false);
                egui::containers::menu::MenuButton::from_button(dots).ui(ui, |ui| note_menu(ui, n, marked, &open.targets, in_notes, open.agent, &mut clicked));
                let look = RowLook {
                    marked,
                    selected: selection.paths.contains(&n.path),
                    open: open.paths.contains(&n.path),
                    active: open.active.as_ref() == Some(&n.path),
                    time_format,
                    // The day is above it, or in front of its time.
                    day_shown: !matches!(shape, Shape::Bookmarks | Shape::Ranked),
                    drag: open.drag,
                };
                let resp = note_row(ui, n, text, facts.and_then(|f| f.get(&n.path)), look, today);
                resp.context_menu(|ui| note_menu(ui, n, marked, &open.targets, in_notes, open.agent, &mut clicked));
                if super::carry::pulled(ui, &resp) {
                    // A selected row takes the other selected ones along.
                    let all = selection.paths.contains(&n.path);
                    let paths = if all { selection.paths.iter().cloned().collect() } else { vec![n.path.clone()] };
                    clicked = Some(RowAction::Drag(paths));
                }
                if resp.clicked() {
                    let modifiers = ui.input(|i| i.modifiers);
                    if modifiers.command || modifiers.shift {
                        selection.select(&shown, &n.path, modifiers);
                    } else {
                        clicked = Some(RowAction::Open((*n).clone()));
                    }
                }
            };
            // The id comes from the file, so an open menu stays with its note when rows move.
            let id = egui::Id::unique(("note-row", &n.path));
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            ui.scope_builder(egui::UiBuilder::new().scope_id(id).max_rect(place).layout(layout), row);
        }
    });
    if let (Some(node), Shape::Tree(days, query)) = (toggled, shape) {
        days.toggle(node, newest, query);
    }
    clicked
}

/// Rows of the notes list from `depth` down: a year, then if open its months, then if open their days, then if open
/// their notes. The list is newest first, so the notes of a year, month or day follow each other.
fn tree_rows(list: &[(&NoteMeta, &str)], start: usize, days: &mut Days, newest: NaiveDate, query: &str, rows: &mut Vec<Row>) {
    tree_level(list, start, list.len(), 0, days, newest, query, rows);
}

/// Rows for the notes `start..end`, grouped at `depth`: 0 years, 1 months, 2 days.
#[allow(clippy::too_many_arguments)]
fn tree_level(
    list: &[(&NoteMeta, &str)],
    mut start: usize,
    end: usize,
    depth: usize,
    days: &mut Days,
    newest: NaiveDate,
    query: &str,
    rows: &mut Vec<Row>,
) {
    if depth == 3 {
        rows.extend((start..end).map(Row::Note));
        return;
    }
    while start < end {
        let node = Node::path(list[start].0.timestamp.date())[depth];
        let stop = start + list[start..end].iter().take_while(|(n, _)| node.holds(n.timestamp.date())).count();
        let is_open = days.is_open(node, newest, query);
        rows.push(Row::Group(node, stop - start, is_open));
        if is_open {
            tree_level(list, start, stop, depth + 1, days, newest, query, rows);
        }
        start = stop;
    }
}

/// A year, month or day of the notes list: a step in per level, an arrow, the label and its number of notes, one row
/// high and as wide as the list. True on a click.
fn group_row(ui: &mut egui::Ui, node: Node, count: usize, is_open: bool, height: f32) -> bool {
    use egui_phosphor::regular as ph;
    let arrow = if is_open { ph::CARET_DOWN } else { ph::CARET_RIGHT };
    let text = format!("{arrow} {} ({count})", node.label());
    let indent = node.depth() as f32 * DAY_INDENT;
    // A fixed size, so the row is as high as a note row and never pushes the panel wider.
    let size = egui::vec2(ui.available_width(), height);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    // The row starts at its step in, so the hover and the click area line up with the label.
    let rect = rect.with_min_x(rect.left() + indent);
    let resp = ui.interact(rect, egui::Id::unique(("group-row", node)), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&resp);
        if resp.hovered() {
            ui.painter().rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
        }
        let font = egui::TextStyle::Body.resolve(ui.style());
        let at = egui::pos2(rect.left() + ui.spacing().button_padding.x, rect.center().y);
        ui.painter().text(at, egui::Align2::LEFT_CENTER, text, font, visuals.text_color());
    }
    resp.clicked()
}


/// A text of the window's language by its id, for ids built at run time.
fn text_of(id: &str) -> String {
    crate::i18n::with(|loader| loader.get(id))
}

/// The name of a month, 1 to 12.
fn month_name(m: u32) -> String {
    text_of(&format!("month-{m}"))
}

/// The name of the weekday of a date: `kind` is `weekday` (Tuesday), `weekday-short` (Tue) or `weekday-min` (Tu).
fn weekday_name(d: NaiveDate, kind: &str) -> String {
    text_of(&format!("{kind}-{}", d.weekday().number_from_monday()))
}

/// `Dec 1`, or `Dec 1, 2026` with the year.
fn short_date(d: NaiveDate, year: bool) -> String {
    let month = text_of(&format!("month-short-{}", d.month()));
    if year {
        crate::tr!("date-short-year", month = month, day = d.day(), year = d.year())
    } else {
        crate::tr!("date-short", month = month, day = d.day())
    }
}

/// What a period shows above the list, in the window's language. `Period::label` stays English.
pub(super) fn period_label(period: Period) -> String {
    match period {
        Period::All => crate::tr!("sidebar-all"),
        Period::Recent(_) => crate::tr!("period-recent"),
        Period::Year(y) => y.to_string(),
        Period::Month(y, m) => crate::tr!("date-month-year", month = month_name(m), year = y),
        Period::Week(y, w) => match period.week_start() {
            Some(mon) => {
                let sun = mon + chrono::Duration::days(6);
                // Show years only when the week spans two of them.
                let both = mon.year() != sun.year();
                crate::tr!("period-week-label", week = w, year = y, from = short_date(mon, both), to = short_date(sun, both))
            }
            None => crate::tr!("period-week-plain", week = w, year = y),
        },
        Period::Day(d) => crate::tr!(
            "date-long",
            weekday = weekday_name(d, "weekday"),
            month = text_of(&format!("month-short-{}", d.month())),
            day = d.day(),
            year = d.year()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn day(d: u32) -> Node {
        Node::Day(date(2026, 12, d))
    }

    const YEAR: Node = Node::Year(2026);
    const DECEMBER: Node = Node::Month(2026, 12);

    #[test]
    fn the_path_to_the_newest_day_starts_open() {
        let mut days = Days::default();
        let newest = date(2026, 12, 17);
        for node in [YEAR, DECEMBER, day(17)] {
            assert!(days.is_open(node, newest, ""), "{node:?}");
        }
        for node in [day(15), Node::Month(2026, 11), Node::Year(2025), Node::Month(2025, 12)] {
            assert!(!days.is_open(node, newest, ""), "{node:?}");
        }
    }

    #[test]
    fn a_click_opens_and_closes_every_level() {
        let mut days = Days::default();
        let newest = date(2026, 12, 17);
        for node in [YEAR, DECEMBER, day(17), day(15), Node::Year(2025)] {
            let open = days.is_open(node, newest, "");
            days.toggle(node, newest, "");
            assert_eq!(days.is_open(node, newest, ""), !open, "{node:?}");
            days.toggle(node, newest, "");
            assert_eq!(days.is_open(node, newest, ""), open, "{node:?}");
        }
    }

    #[test]
    fn closing_a_year_keeps_what_is_open_under_it() {
        let mut days = Days::default();
        let newest = date(2026, 12, 17);
        days.toggle(day(15), newest, "");
        days.toggle(YEAR, newest, "");
        assert!(!days.is_open(YEAR, newest, ""));
        days.toggle(YEAR, newest, "");
        for node in [YEAR, DECEMBER, day(17), day(15)] {
            assert!(days.is_open(node, newest, ""), "{node:?}");
        }
    }

    #[test]
    fn rows_hold_while_the_newest_day_changes() {
        let mut days = Days::default();
        days.toggle(DECEMBER, date(2026, 12, 17), "");
        // A filter leaves a November note as the newest; its month opens. Then the filter goes.
        assert!(days.is_open(Node::Month(2026, 11), date(2026, 11, 30), ""));
        assert!(!days.is_open(DECEMBER, date(2026, 12, 17), ""));
        assert!(!days.is_open(Node::Month(2026, 11), date(2026, 12, 17), ""));
    }

    #[test]
    fn a_search_opens_every_level_until_the_user_closes_one() {
        let mut days = Days::default();
        let newest = date(2026, 12, 17);
        let old = Node::Year(2025);
        assert!(days.is_open(old, newest, "disk"));
        assert!(days.is_open(day(15), newest, "disk"));
        days.toggle(old, newest, "disk");
        assert!(!days.is_open(old, newest, "disk"));
        assert!(days.is_open(old, newest, "disk full"), "new text, every row opens again");
        days.toggle(old, newest, "disk full");
        // Clearing the search brings back the rows as they were.
        assert!(!days.is_open(old, newest, ""));
        assert!(!days.is_open(day(15), newest, ""));
        assert!(days.is_open(day(17), newest, ""));
    }

    #[test]
    fn reveal_opens_the_whole_path() {
        let mut days = Days::default();
        let newest = date(2026, 12, 17);
        days.toggle(YEAR, newest, "");
        days.reveal(date(2025, 6, 1));
        days.reveal(date(2026, 12, 15));
        for node in [Node::Year(2025), Node::Month(2025, 6), Node::Day(date(2025, 6, 1)), YEAR, DECEMBER, day(15)] {
            assert!(days.is_open(node, newest, ""), "{node:?}");
        }
    }

    #[test]
    fn group_labels_read_year_month_and_day() {
        let d = date(2026, 12, 17);
        assert_eq!(Node::Year(2026).label(), "2026");
        assert_eq!(Node::Month(2026, 12).label(), "12 December");
        assert_eq!(Node::Day(d).label(), "17 Thu");
        assert_eq!(Node::Month(2026, 6).label(), "06 June");
        assert_eq!([Node::Year(2026).depth(), Node::Month(2026, 12).depth(), Node::Day(d).depth()], [0, 1, 2]);
    }
}

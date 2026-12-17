//! Left panel: menu, the Notes view (search, project, period, calendar) and Bookmarks.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use chrono::{Datelike, Local, NaiveDate};
use eframe::egui;

use super::{attachments, files, templates, SyspadApp};
use crate::bookmarks::Bookmarks;
use crate::query::{month_grid, Period};
use crate::search::SearchCache;
use crate::session::Action;
use crate::store::NoteMeta;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tab {
    Notes,
    Bookmarks,
    Templates,
    Attachments,
    Images,
}

pub(super) struct SidebarState {
    pub tab: Tab,
    /// Ctrl+Shift+O asks for the repository dropdown to open on the next frame.
    pub open_repos: bool,
    pub query: String,
    pub project: Option<String>,
    pub period: Period,
    /// Filter on the metadata: a property, and one of its values.
    pub meta_key: Option<String>,
    pub meta_value: Option<String>,
    pub focus_search: bool,
    pub cache: SearchCache,
    pub selection: Selection,
    /// Open and closed days of the notes list.
    pub days: Days,
    /// Search of the Attachments view, and a request to focus it.
    pub attach_query: String,
    pub attach_focus: bool,
    /// The same for the Images view.
    pub image_query: String,
    pub image_focus: bool,
}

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
            project: None,
            period: Period::recent(Local::now().date_naive()),
            meta_key: None,
            meta_value: None,
            focus_search: false,
            cache: SearchCache::default(),
            selection: Selection::default(),
            days: Days::default(),
            attach_query: String::new(),
            attach_focus: false,
            image_query: String::new(),
            image_focus: false,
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

/// Which days of the notes list are open. Kept in memory only, so each start shows the newest day open.
#[derive(Default)]
pub(super) struct Days {
    opened: BTreeSet<NaiveDate>,
    closed: BTreeSet<NaiveDate>,
    /// Days closed during the search for `search_for`.
    search_closed: BTreeSet<NaiveDate>,
    search_for: String,
}

impl Days {
    /// True if the day shows its notes. `newest` is the newest day of the list, open unless the user closed it.
    /// While searching, every day is open unless closed during this search.
    pub fn is_open(&mut self, day: NaiveDate, newest: NaiveDate, query: &str) -> bool {
        let query = query.trim();
        if self.search_for != query {
            self.search_for = query.to_string();
            self.search_closed.clear();
        }
        if !query.is_empty() {
            return !self.search_closed.contains(&day);
        }
        self.opened.contains(&day) || (day == newest && !self.closed.contains(&day))
    }

    /// Opens a closed day, closes an open one.
    pub fn toggle(&mut self, day: NaiveDate, newest: NaiveDate, query: &str) {
        let open = self.is_open(day, newest, query);
        if !query.trim().is_empty() {
            if open {
                self.search_closed.insert(day);
            } else {
                self.search_closed.remove(&day);
            }
        } else if open {
            self.opened.remove(&day);
            self.closed.insert(day);
        } else {
            self.closed.remove(&day);
            self.opened.insert(day);
        }
    }

    /// Opens the day of a note that was opened from outside the list.
    pub fn reveal(&mut self, day: NaiveDate) {
        self.closed.remove(&day);
        self.search_closed.remove(&day);
        self.opened.insert(day);
    }
}

/// Notes open in tabs, so the list can mark them.
#[derive(Default)]
pub(super) struct OpenNotes {
    pub paths: BTreeSet<PathBuf>,
    pub active: Option<PathBuf>,
}

/// What the user did on a row of the note list.
pub(super) enum RowAction {
    Open(NoteMeta),
    Edit(NoteMeta),
    Duplicate(NoteMeta),
    Delete(NoteMeta),
    Bookmark(NoteMeta),
    Export(NoteMeta),
}

const TIME_FORMAT: &str = "%Y-%m-%d %H:%M";
/// Time of a note row under its day row.
const DAY_TIME_FORMAT: &str = "%H:%M";
/// How far note rows sit right of their day row.
const DAY_INDENT: f32 = 14.0;
/// Width of the project filter, so both filters fit one row of the default panel.
const PROJECT_WIDTH: f32 = 76.0;

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    if app.folders.is_some() {
        repo_picker(app, ui);
    }
    // The menu, then the view dropdown in the rest of the row.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().button_padding.x = 4.0;
        let menu = egui::containers::menu::MenuButton::new(icon_text(ui, egui_phosphor::regular::LIST, ""));
        let (menu, _) = menu.ui(ui, |ui| {
            for (label, kind) in
                [("Back up…", files::Kind::Backup), ("Restore…", files::Kind::Restore), ("Notes folder…", files::Kind::Folder)]
            {
                if ui.button(label).clicked() {
                    app.open_files(kind);
                    ui.close();
                }
            }
            if ui.button("Import files…").clicked() {
                app.pick_import(String::new(), &ctx);
                ui.close();
            }
            super::import::file_types_item(app, ui);
            super::sync::menu_item(app, ui);
            ui.separator();
            if ui.button("Settings…").on_hover_text("The look of syspad on this computer, and git sync of this notes folder").clicked() {
                app.show_settings = true;
                ui.close();
            }
            ui.separator();
            if ui.button("Help…").on_hover_text("How to work with syspad (F1)").clicked() {
                app.help.open = true;
                ui.close();
            }
            if ui.button("About syspad…").clicked() {
                app.show_about = true;
                ui.close();
            }
        });
        menu.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Menu"));
        menu.on_hover_text("Backup, restore, notes folder, import, git sync, settings and help");
        if let Some(tab) = view_picker(ui, app.sidebar.tab) {
            show_view(app, tab);
        }
    });
    ui.separator();
    if matches!(app.sidebar.tab, Tab::Templates | Tab::Attachments | Tab::Images) {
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
    };
    // Only the Notes view has a search; its results open at the match.
    let query = if app.sidebar.tab == Tab::Notes { app.sidebar.query.clone() } else { String::new() };
    match action {
        Some(RowAction::Open(meta)) => {
            app.sidebar.selection = Selection { paths: BTreeSet::new(), anchor: Some(meta.path.clone()) };
            app.request(Action::Open { meta, edit: false, query }, &ctx);
        }
        Some(RowAction::Edit(meta)) if app.is_open(&meta) => {
            app.preview = false;
            app.show_match(&query, &ctx);
        }
        Some(RowAction::Edit(meta)) => app.request(Action::Open { meta, edit: true, query }, &ctx),
        Some(RowAction::Duplicate(meta)) => app.request(Action::Duplicate(meta), &ctx),
        Some(RowAction::Delete(meta)) => app.pending_delete = vec![meta],
        Some(RowAction::Bookmark(meta)) => app.toggle_bookmark(&meta),
        Some(RowAction::Export(meta)) => app.open_export(vec![meta.path]),
        None => {}
    }
}

/// Actions for the selected notes. It sits below the list, so rows don't move when it shows up.
fn selection_bar(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if app.sidebar.selection.paths.is_empty() {
        return;
    }
    let notes: Vec<NoteMeta> = app.notes.iter().filter(|n| app.sidebar.selection.paths.contains(&n.path)).cloned().collect();
    egui::Panel::bottom("selection").resizable(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{} selected", notes.len()));
            if ui.button("Clear").on_hover_text("Esc").clicked() {
                app.sidebar.selection.paths.clear();
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Export…").clicked() {
                app.open_export(notes.iter().map(|n| n.path.clone()).collect());
            }
            let marked = notes.iter().all(|n| app.bookmarks.contains(&n.path));
            if ui.button(bookmark_label(marked)).clicked() {
                app.bookmark_all(&notes);
            }
            if ui.button("Move to trash").clicked() {
                app.pending_delete = notes.clone();
            }
        });
    });
}

fn bookmark_label(marked: bool) -> &'static str {
    if marked { "Remove bookmark" } else { "Bookmark" }
}

/// Search box, project and period filters, a calendar for short periods, then the notes.
fn notes(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let open = app.open_notes();
    let s = &mut app.sidebar;
    let resp = ui.add(egui::TextEdit::singleline(&mut s.query).hint_text("Search notes").desired_width(f32::INFINITY));
    if std::mem::take(&mut s.focus_search) {
        resp.request_focus();
        // Select the old query so typing replaces it.
        let mut state = egui::TextEdit::load_state(ui.ctx(), resp.id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::select_all_str(&s.query)));
        state.store(ui.ctx(), resp.id);
    }
    // Both filters on one row, a separator between them. A narrow panel wraps it.
    ui.horizontal_wrapped(|ui| {
        let label = ui.label("Project:");
        let current = s.project.clone().unwrap_or_else(|| "All".into());
        egui::ComboBox::from_id_salt("project-filter")
            .width(PROJECT_WIDTH)
            .selected_text(current)
            .truncate()
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.project, None, "All");
                for p in &app.projects {
                    ui.selectable_value(&mut s.project, Some(p.name.clone()), format!("{} ({})", p.name, p.count));
                }
            })
            .response
            .labelled_by(label.id);
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        let label = ui.label("Period:");
        period_kind_picker(ui, &mut s.period).labelled_by(label.id);
    });
    period_stepper(ui, &mut s.period);
    if matches!(s.period, Period::Month(..) | Period::Week(..) | Period::Day(_)) {
        calendar(ui, &app.notes, s.project.as_deref(), &mut s.period);
    }
    if app.dictionary.notes > 0 {
        metadata_filter(ui, &app.dictionary, s);
    }
    ui.separator();
    let property = s.meta_key.as_deref().zip(s.meta_value.as_deref());
    // Recent never limits a search. Without one, the notes it hides are counted, from the same search.
    let recent = matches!(s.period, Period::Recent(_));
    let asked = if recent { Period::All } else { s.period };
    let found = s.cache.rows(&app.index, app.index_gen, &s.query, s.project.as_deref(), asked, property);
    let limit = recent && s.query.trim().is_empty();
    let rows: Vec<_> =
        found.iter().filter(|(m, _)| !limit || s.period.contains(m.timestamp)).map(|(m, line)| (m, line.as_str())).collect();
    let hidden = found.len() - rows.len();
    note_count(ui, rows.len());
    if hidden == 0 {
        return note_list(ui, &rows, &app.bookmarks, &mut s.selection, &open, Some((&mut s.days, &s.query)));
    }
    // The list scrolls in what is left above the older row, so the row stays in sight.
    let spacing = ui.spacing();
    let reserve = spacing.interact_size.y + 3.0 * spacing.item_spacing.y + 1.0;
    let size = egui::vec2(ui.available_width(), (ui.available_height() - reserve).max(0.0));
    let days = Some((&mut s.days, s.query.as_str()));
    let action = ui.allocate_ui(size, |ui| note_list(ui, &rows, &app.bookmarks, &mut s.selection, &open, days)).inner;
    if older_row(ui, hidden) {
        s.period = Period::All;
    }
    action
}

/// Last row of a Recent list: how many notes it hides, and a link to show them. True on a click.
fn older_row(ui: &mut egui::Ui, hidden: usize) -> bool {
    ui.separator();
    ui.horizontal(|ui| {
        ui.weak(if hidden == 1 { "1 older note ·".to_string() } else { format!("{hidden} older notes ·") });
        ui.link("Show all").clicked()
    })
    .inner
}

/// Notes whose metadata gives a value to a property: the property, then one of its values.
fn metadata_filter(ui: &mut egui::Ui, d: &crate::dictionary::Dictionary, s: &mut SidebarState) {
    ui.horizontal_wrapped(|ui| {
        let label = ui.label("Metadata:").on_hover_text("Show the notes whose metadata has this value");
        let before = s.meta_key.clone();
        egui::ComboBox::from_id_salt("metadata-key-filter")
            .width(PROJECT_WIDTH)
            .selected_text(s.meta_key.clone().unwrap_or_else(|| "All".into()))
            .truncate()
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.meta_key, None, "All");
                // Free text and dates make poor filters; the Period filter has the dates.
                for (key, p) in d.properties.iter().filter(|(k, _)| !matches!(k.as_str(), "Summary" | "Date")) {
                    ui.selectable_value(&mut s.meta_key, Some(key.clone()), format!("{key} ({})", p.notes));
                }
            })
            .response
            .labelled_by(label.id);
        if s.meta_key != before {
            s.meta_value = None;
        }
        let Some(p) = s.meta_key.as_ref().and_then(|k| d.properties.get(k)) else { return };
        let mut values: Vec<(&String, &usize)> = p.values.iter().collect();
        values.sort_by(|a, b| b.1.cmp(a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        let is = ui.label("is");
        egui::ComboBox::from_id_salt("metadata-value-filter")
            .width(PROJECT_WIDTH)
            .selected_text(s.meta_value.clone().unwrap_or_else(|| "(choose)".into()))
            .truncate()
            .show_ui(ui, |ui| {
                for (v, n) in values {
                    ui.selectable_value(&mut s.meta_value, Some(v.clone()), format!("{v} ({n})"));
                }
            })
            .response
            .labelled_by(is.id);
    });
}

/// Bookmarked notes, newest first.
fn bookmarks(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let mut list: Vec<&NoteMeta> = app.notes.iter().filter(|n| app.bookmarks.contains(&n.path)).collect();
    list.sort_by_key(|n| std::cmp::Reverse(n.timestamp));
    note_count(ui, list.len());
    let rows: Vec<_> = list.iter().map(|n| (*n, n.title.as_str())).collect();
    let open = app.open_notes();
    note_list(ui, &rows, &app.bookmarks, &mut app.sidebar.selection, &open, None)
}

fn period_kind(p: Period) -> &'static str {
    match p {
        Period::Recent(_) => "Recent",
        Period::All => "All",
        Period::Year(..) => "Year",
        Period::Month(..) => "Month",
        Period::Week(..) => "Week",
        Period::Day(_) => "Day",
    }
}

/// Kind of period. A new kind starts around the current period, or today.
fn period_kind_picker(ui: &mut egui::Ui, period: &mut Period) -> egui::Response {
    let day = period.reference_day().unwrap_or_else(|| Local::now().date_naive());
    let kind = period_kind(*period);
    let choices = [Period::recent(Local::now().date_naive()), Period::All, Period::year_of(day), Period::month_of(day), Period::week_of(day), Period::day_of(day)];
    egui::ComboBox::from_id_salt("period")
        .width(60.0)
        .selected_text(kind)
        .show_ui(ui, |ui| {
            for choice in choices {
                let name = period_kind(choice);
                if ui.selectable_label(kind == name, name).clicked() && kind != name {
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
        ui.add(egui::Label::new(period.label()).wrap());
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
        for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
            ui.weak(name);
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
        1 => _ = ui.weak("1 note"),
        n => _ = ui.weak(format!("{n} notes")),
    }
}

/// Row text: a star if bookmarked, weak timestamp in `time_format`, the project as a tinted chip, then the title.
fn row_text(ui: &egui::Ui, meta: &NoteMeta, text: &str, marked: bool, selected: bool, time_format: &str) -> egui::text::LayoutJob {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let visuals = ui.visuals();
    // Weak text can't be read on the color of a selected row.
    let (weak, normal) = match selected {
        true => (visuals.selection.stroke.color, visuals.selection.stroke.color),
        false => (visuals.weak_text_color(), visuals.text_color()),
    };
    let mut job = egui::text::LayoutJob::default();
    let time = egui::TextFormat::simple(font.clone(), weak);
    if marked {
        job.append("★ ", 0.0, egui::TextFormat::simple(font.clone(), normal));
    }
    job.append(&meta.timestamp.format(time_format).to_string(), 0.0, time);
    // A tinted chip in both themes, so the project never reads as part of the title.
    let chip = egui::TextFormat {
        background: visuals.selection.bg_fill.gamma_multiply(0.45),
        ..egui::TextFormat::simple(font.clone(), visuals.strong_text_color())
    };
    job.append(&format!(" {} ", meta.project), 6.0, chip);
    job.append(text, 6.0, egui::TextFormat::simple(font, normal));
    job
}

/// The views of the left panel: icon, name and key.
pub(super) const VIEWS: [(Tab, &str, &str, egui::Key); 5] = {
    use egui_phosphor::regular as ph;
    [
        (Tab::Notes, ph::NOTE, "Notes", egui::Key::Num1),
        (Tab::Bookmarks, ph::BOOKMARK_SIMPLE, "Bookmarks", egui::Key::Num2),
        (Tab::Templates, ph::STACK, "Templates", egui::Key::Num3),
        (Tab::Attachments, ph::PAPERCLIP, "Attachments", egui::Key::Num4),
        (Tab::Images, ph::IMAGE, "Images", egui::Key::Num5),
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

/// The repository dropdown: the folders of `syspad.conf`, and a way to add one.
fn repo_picker(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let current = crate::repos::position(&app.repos, app.store.dir());
    let name = current.map_or_else(|| crate::repos::name_of(app.store.dir()), |i| app.repos[i].name.clone());
    // The popup id of a ComboBox is its own id with "popup"; its own id comes from `IdSalt::new(salt)`.
    if std::mem::take(&mut app.sidebar.open_repos) {
        egui::Popup::open_id(&ctx, ui.make_persistent_id(egui::IdSalt::new("repository")).with("popup"));
    }
    let home = std::env::home_dir();
    let mut picked = None;
    let combo = egui::ComboBox::from_id_salt("repository")
        .width(ui.available_width())
        .selected_text(icon_text(ui, egui_phosphor::regular::FOLDER, &name))
        .show_ui(ui, |ui| {
            for (i, r) in app.repos.iter().enumerate() {
                let found = r.dir.is_dir();
                let side = if found { crate::repos::branch(&r.dir) } else { Some("not found".to_string()) };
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
            if ui.button("Add folder…").on_hover_text("Choose a notes folder and add it to the list").clicked() {
                picked = Some(RepoPick::Add);
            }
            if ui.button("Manage repositories…").on_hover_text("Rename, order or remove repositories").clicked() {
                picked = Some(RepoPick::Manage);
            }
        });
    combo.response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Repository");
        info.current_text_value = Some(name.clone());
        info
    });
    combo.response.on_hover_text("Notes repository (Ctrl+Shift+O)");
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

/// The view dropdown. Returns the view picked this frame.
fn view_picker(ui: &mut egui::Ui, current: Tab) -> Option<Tab> {
    let (_, icon, name, _) = VIEWS.iter().find(|v| v.0 == current).copied().unwrap_or(VIEWS[0]);
    let mut picked = None;
    let combo = egui::ComboBox::from_id_salt("view")
        .width(ui.available_width())
        .selected_text(icon_text(ui, icon, name))
        .show_ui(ui, |ui| {
            for (n, (tab, icon, name, _)) in VIEWS.into_iter().enumerate() {
                let key = format!("Ctrl+{}", n + 1);
                let row = full_row(ui, true, tab == current, icon_text(ui, icon, name), Some(&key));
                row.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, tab == current, name));
                if row.clicked() {
                    picked = Some(tab);
                }
            }
        });
    combo.response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "View");
        info.current_text_value = Some(name.to_string());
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
        Tab::Notes | Tab::Bookmarks => {}
    }
}

/// A small frameless icon button, to leave room for the row text.
pub(super) fn icon(ui: &mut egui::Ui, glyph: &str) -> egui::Response {
    ui.add(egui::Button::new(glyph).small().frame(false))
}

/// Everything that can be done with one note.
fn note_menu(ui: &mut egui::Ui, note: &NoteMeta, marked: bool, clicked: &mut Option<RowAction>) {
    let mut item = |label: &str, action: fn(NoteMeta) -> RowAction| {
        if ui.button(label).clicked() {
            *clicked = Some(action(note.clone()));
            ui.close();
        }
    };
    item("Open", RowAction::Open);
    item("Edit", RowAction::Edit);
    item("Duplicate", RowAction::Duplicate);
    item(bookmark_label(marked), RowAction::Bookmark);
    item("Export…", RowAction::Export);
    item("Move to trash", RowAction::Delete);
}

/// A row of the notes list: a day with its note count and whether it is open, or the note at this index.
enum Row {
    Day(NaiveDate, usize, bool),
    Note(usize),
}

/// One row per note with a menu. Notes open in tabs are tinted. With `days`, the notes sit under a row per day,
/// which opens and closes on a click; `days` also holds the search text. Updates the selection; returns any other action.
fn note_list(
    ui: &mut egui::Ui,
    list: &[(&NoteMeta, &str)],
    bookmarks: &Bookmarks,
    selection: &mut Selection,
    open: &OpenNotes,
    mut days: Option<(&mut Days, &str)>,
) -> Option<RowAction> {
    if list.is_empty() {
        selection.paths.clear();
        ui.weak("No notes");
        return None;
    }
    let newest = list[0].0.timestamp.date();
    let rows: Vec<Row> = match &mut days {
        None => (0..list.len()).map(Row::Note).collect(),
        Some((days, query)) => {
            // The list is newest first, so the notes of a day follow each other.
            let mut rows = Vec::new();
            let mut start = 0;
            while start < list.len() {
                let day = list[start].0.timestamp.date();
                let end = start + list[start..].iter().take_while(|(n, _)| n.timestamp.date() == day).count();
                let is_open = days.is_open(day, newest, query);
                rows.push(Row::Day(day, end - start, is_open));
                if is_open {
                    rows.extend((start..end).map(Row::Note));
                }
                start = end;
            }
            rows
        }
    };
    // Notes on screen: those of open days. Only they can be selected, so no action reaches a note the user can't see.
    let shown: Vec<(&NoteMeta, &str)> = rows.iter().filter_map(|r| if let Row::Note(i) = r { Some(list[*i]) } else { None }).collect();
    if !selection.paths.is_empty() {
        let paths: BTreeSet<&Path> = shown.iter().map(|(n, _)| n.path.as_path()).collect();
        selection.paths.retain(|p| paths.contains(p.as_path()));
    }
    let grouped = days.is_some();
    let time_format = if grouped { DAY_TIME_FORMAT } else { TIME_FORMAT };
    let mut clicked = None;
    let mut toggled = None;
    let row_height = ui.spacing().interact_size.y.max(ui.text_style_height(&egui::TextStyle::Body));
    // Only the rows in view are laid out, so long lists stay fast.
    egui::ScrollArea::vertical().id_salt("note-list").show_rows(ui, row_height, rows.len(), |ui, range| {
        for row in &rows[range] {
            let (n, text) = match *row {
                Row::Note(i) => list[i],
                Row::Day(day, count, is_open) => {
                    if day_row(ui, day, count, is_open, row_height) {
                        toggled = Some(day);
                    }
                    continue;
                }
            };
            let marked = bookmarks.contains(&n.path);
            let row = |ui: &mut egui::Ui| {
                if grouped {
                    ui.add_space(DAY_INDENT);
                }
                let dots = egui::Button::new("•••").small().frame(false);
                egui::containers::menu::MenuButton::from_button(dots).ui(ui, |ui| note_menu(ui, n, marked, &mut clicked));
                let selected = selection.paths.contains(&n.path);
                let label = row_text(ui, n, text, marked, selected, time_format);
                // Painted behind the row afterwards, so the hover effect still shows on top.
                let behind = ui.painter().add(egui::Shape::Noop);
                let resp = ui.add(egui::Button::selectable(selected, label).truncate());
                if !selected && open.paths.contains(&n.path) {
                    // A light tint for every open note, plus an outline for the one being edited.
                    let visuals = ui.visuals();
                    let radius = visuals.widgets.inactive.corner_radius;
                    let stroke = match open.active.as_ref() == Some(&n.path) {
                        true => visuals.selection.stroke,
                        false => egui::Stroke::NONE,
                    };
                    let fill = visuals.selection.bg_fill.gamma_multiply(0.3);
                    let shape = egui::epaint::RectShape::new(resp.rect, radius, fill, stroke, egui::StrokeKind::Inside);
                    ui.painter().set(behind, shape);
                }
                resp.context_menu(|ui| note_menu(ui, n, marked, &mut clicked));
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
            ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| ui.horizontal(row));
        }
    });
    if let (Some(day), Some((days, query))) = (toggled, days) {
        days.toggle(day, newest, query);
    }
    clicked
}

/// A day of the notes list: an arrow, the date and its number of notes, one row high and as wide as the list.
/// True on a click.
fn day_row(ui: &mut egui::Ui, day: NaiveDate, count: usize, is_open: bool, height: f32) -> bool {
    use egui_phosphor::regular as ph;
    let arrow = if is_open { ph::CARET_DOWN } else { ph::CARET_RIGHT };
    let text = format!("{arrow} {} ({count})", day.format("%Y-%m-%d"));
    // A fixed size, so the row is as high as a note row and never pushes the panel wider.
    let size = egui::vec2(ui.available_width(), height);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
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

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    #[test]
    fn only_the_newest_day_starts_open() {
        let mut days = Days::default();
        assert!(days.is_open(day(17), day(17), ""));
        assert!(!days.is_open(day(15), day(17), ""));
    }

    #[test]
    fn reveal_opens_a_closed_day() {
        let mut days = Days::default();
        days.toggle(day(17), day(17), "");
        days.reveal(day(17));
        days.reveal(day(15));
        assert!(days.is_open(day(17), day(17), ""));
        assert!(days.is_open(day(15), day(17), ""));
    }

    #[test]
    fn a_click_opens_and_closes_a_day() {
        let mut days = Days::default();
        days.toggle(day(15), day(17), "");
        assert!(days.is_open(day(15), day(17), ""));
        days.toggle(day(15), day(17), "");
        assert!(!days.is_open(day(15), day(17), ""));
        days.toggle(day(17), day(17), "");
        assert!(!days.is_open(day(17), day(17), ""));
    }

    #[test]
    fn days_hold_while_the_newest_day_changes() {
        let mut days = Days::default();
        days.toggle(day(17), day(17), "");
        // A filter leaves 2026-12-15 as the newest day, which opens; then the filter goes.
        assert!(days.is_open(day(15), day(15), ""));
        assert!(!days.is_open(day(17), day(17), ""));
        assert!(!days.is_open(day(15), day(17), ""));
    }

    #[test]
    fn a_search_opens_every_day_until_the_user_closes_one() {
        let mut days = Days::default();
        assert!(days.is_open(day(15), day(17), "disk"));
        days.toggle(day(15), day(17), "disk");
        assert!(!days.is_open(day(15), day(17), "disk"));
        assert!(days.is_open(day(15), day(17), "disk full"), "new text, every day opens again");
        days.toggle(day(15), day(17), "disk full");
        // Clearing the search brings back the days as they were.
        assert!(!days.is_open(day(15), day(17), ""));
        assert!(days.is_open(day(17), day(17), ""));
        assert!(days.is_open(day(15), day(17), "disk full"));
    }
}

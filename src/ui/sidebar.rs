//! Left panel: New and Help buttons, Calendar, Projects and Search tabs.

use chrono::{Datelike, Local, Months, NaiveDate};
use eframe::egui;

use super::SyspadApp;
use crate::query::{days_with_notes, month_grid, notes_for_project_in, notes_on_day, Period};
use crate::search::SearchCache;
use crate::session::Action;
use crate::store::NoteMeta;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tab {
    Calendar,
    Projects,
    Search,
}

pub(super) struct SidebarState {
    pub tab: Tab,
    pub month: (i32, u32),
    pub day: NaiveDate,
    pub day_filter: Option<String>,
    pub project: Option<String>,
    pub period: Period,
    pub search_query: String,
    pub search_project: Option<String>,
    pub search_period: Period,
    pub focus_search: bool,
    pub search_cache: SearchCache,
}

impl Default for SidebarState {
    fn default() -> Self {
        let today = Local::now().date_naive();
        Self {
            tab: Tab::Calendar,
            month: (today.year(), today.month()),
            day: today,
            day_filter: None,
            project: None,
            period: Period::All,
            search_query: String::new(),
            search_project: None,
            search_period: Period::All,
            focus_search: false,
            search_cache: SearchCache::default(),
        }
    }
}

/// What the user did on a row of the note list.
pub(super) enum RowAction {
    Open(NoteMeta),
    Edit(NoteMeta),
    Delete(NoteMeta),
}

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    // Wraps so a narrow panel never grows past its maximum width.
    ui.horizontal_wrapped(|ui| {
        if ui.button("➕").on_hover_text("New note").clicked() {
            app.request(Action::New, &ctx);
        }
        if ui.button("?").on_hover_text("Help").clicked() {
            app.show_help = true;
        }
        ui.selectable_value(&mut app.sidebar.tab, Tab::Calendar, "Calendar");
        ui.selectable_value(&mut app.sidebar.tab, Tab::Projects, "Projects");
        ui.selectable_value(&mut app.sidebar.tab, Tab::Search, "Search");
    });
    ui.separator();
    let action = match app.sidebar.tab {
        Tab::Calendar => calendar(app, ui),
        Tab::Projects => projects(app, ui),
        Tab::Search => search(app, ui),
    };
    match action {
        Some(RowAction::Open(meta)) => app.request(Action::Open(meta), &ctx),
        Some(RowAction::Edit(meta)) if app.is_open(&meta) => app.preview = false,
        Some(RowAction::Edit(meta)) => app.request(Action::Edit(meta), &ctx),
        Some(RowAction::Delete(meta)) => app.pending_delete = Some(meta),
        None => {}
    }
}

fn calendar(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let s = &mut app.sidebar;
    let (year, month) = s.month;
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    ui.horizontal(|ui| {
        if ui.button("<").clicked() {
            let prev = first - Months::new(1);
            s.month = (prev.year(), prev.month());
        }
        ui.label(first.format("%B %Y").to_string());
        if ui.button(">").clicked() {
            let next = first + Months::new(1);
            s.month = (next.year(), next.month());
        }
    });
    let marked = days_with_notes(&app.notes, year, month);
    let today = Local::now().date_naive();
    egui::Grid::new("month").num_columns(7).spacing([4.0, 2.0]).show(ui, |ui| {
        for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
            ui.weak(name);
        }
        ui.end_row();
        for week in month_grid(year, month) {
            for cell in week {
                let Some(d) = cell else {
                    ui.label("");
                    continue;
                };
                let date = NaiveDate::from_ymd_opt(year, month, d);
                let mut text = egui::RichText::new(d.to_string());
                if marked.contains(&d) {
                    text = text.strong().underline();
                }
                let mut button = egui::Button::selectable(date == Some(s.day), text);
                if date == Some(today) {
                    button = button.stroke(ui.visuals().selection.stroke);
                }
                if ui.add(button).clicked() {
                    s.day = date.unwrap_or(s.day);
                }
            }
            ui.end_row();
        }
    });
    let current = s.day_filter.clone().unwrap_or_else(|| "all".into());
    egui::ComboBox::from_label("project filter").selected_text(current).show_ui(ui, |ui| {
        ui.selectable_value(&mut s.day_filter, None, "all");
        for p in &app.projects {
            ui.selectable_value(&mut s.day_filter, Some(p.name.clone()), &p.name);
        }
    });
    ui.separator();
    let list = notes_on_day(&app.notes, s.day, s.day_filter.as_deref());
    note_list(ui, &titled(&list), "%H:%M")
}

fn projects(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let s = &mut app.sidebar;
    egui::ScrollArea::vertical().id_salt("project-names").max_height(200.0).show(ui, |ui| {
        for p in &app.projects {
            let selected = s.project.as_deref() == Some(p.name.as_str());
            let label = format!("{} ({})", p.name, p.count);
            if ui.add(egui::Button::selectable(selected, label).truncate()).clicked() {
                s.project = Some(p.name.clone());
            }
        }
    });
    ui.separator();
    period_picker(ui, &mut s.period);
    let list = s
        .project
        .as_deref()
        .map(|p| notes_for_project_in(&app.notes, p, s.period))
        .unwrap_or_default();
    note_count(ui, list.len());
    note_list(ui, &titled(&list), "%Y-%m-%d %H:%M")
}

fn period_kind(p: Period) -> &'static str {
    match p {
        Period::All => "All",
        Period::Year(..) => "Year",
        Period::Month(..) => "Month",
        Period::Week(..) => "Week",
    }
}

/// Kind of period (All, Year, Month, Week), then arrows to step through periods.
fn period_picker(ui: &mut egui::Ui, period: &mut Period) {
    let today = Local::now().date_naive();
    let kind = period_kind(*period);
    egui::ComboBox::from_label("period").selected_text(kind).show_ui(ui, |ui| {
        let choices = [
            Period::All,
            Period::year_of(today),
            Period::month_of(today),
            Period::week_of(today),
        ];
        for choice in choices {
            let name = period_kind(choice);
            if ui.selectable_label(kind == name, name).clicked() && kind != name {
                *period = choice;
            }
        }
    });
    if *period != Period::All {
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
}

/// Rows that show each note's title.
fn titled<'a>(list: &[&'a NoteMeta]) -> Vec<(&'a NoteMeta, &'a str)> {
    list.iter().map(|n| (*n, n.title.as_str())).collect()
}

fn note_count(ui: &mut egui::Ui, n: usize) {
    match n {
        0 => {}
        1 => _ = ui.weak("1 note"),
        n => _ = ui.weak(format!("{n} notes")),
    }
}

/// Search box, project and period filters, then the matching notes.
fn search(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let s = &mut app.sidebar;
    let resp = ui.add(
        egui::TextEdit::singleline(&mut s.search_query)
            .hint_text("Search notes")
            .desired_width(f32::INFINITY),
    );
    if std::mem::take(&mut s.focus_search) {
        resp.request_focus();
        // Select the old query so typing replaces it.
        let mut state = egui::TextEdit::load_state(ui.ctx(), resp.id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::select_all_str(&s.search_query)));
        state.store(ui.ctx(), resp.id);
    }
    let current = s.search_project.clone().unwrap_or_else(|| "all".into());
    ui.horizontal(|ui| {
        let label = ui.label("Project:");
        egui::ComboBox::from_id_salt("search-project")
            .selected_text(current)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.search_project, None, "all");
                for p in &app.projects {
                    ui.selectable_value(&mut s.search_project, Some(p.name.clone()), &p.name);
                }
            })
            .response
            .labelled_by(label.id);
    });
    period_picker(ui, &mut s.search_period);
    ui.separator();
    let found = s.search_cache.rows(&app.index, app.index_gen, &s.search_query, s.search_project.as_deref(), s.search_period);
    note_count(ui, found.len());
    let rows: Vec<_> = found.iter().map(|(m, line)| (m, line.as_str())).collect();
    note_list(ui, &rows, "%Y-%m-%d %H:%M")
}

/// One row per note with Edit and Delete icons; returns what the user clicked.
fn note_list(ui: &mut egui::Ui, list: &[(&NoteMeta, &str)], time_format: &str) -> Option<RowAction> {
    if list.is_empty() {
        ui.weak("No notes");
        return None;
    }
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("note-list").show(ui, |ui| {
        for (n, text) in list {
            let meta = (*n).clone();
            ui.horizontal(|ui| {
                if ui.small_button("✏").on_hover_text("Edit").clicked() {
                    clicked = Some(RowAction::Edit(meta.clone()));
                }
                if ui.small_button("🗑").on_hover_text("Move to trash").clicked() {
                    clicked = Some(RowAction::Delete(meta.clone()));
                }
                let label = format!("{}  {}  {}", n.timestamp.format(time_format), n.project, text);
                if ui.add(egui::Button::selectable(false, label).truncate()).clicked() {
                    clicked = Some(RowAction::Open(meta.clone()));
                }
            });
        }
    });
    clicked
}

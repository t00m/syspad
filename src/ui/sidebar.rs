//! Left panel: New button, the Notes view (search, project, period, calendar) and Bookmarks.

use chrono::{Datelike, Local, NaiveDate};
use eframe::egui;

use super::{files, templates, SyspadApp};
use crate::query::{month_grid, Period};
use crate::search::SearchCache;
use crate::session::Action;
use crate::store::NoteMeta;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tab {
    Notes,
    Bookmarks,
    Templates,
}

pub(super) struct SidebarState {
    pub tab: Tab,
    pub query: String,
    pub project: Option<String>,
    pub period: Period,
    pub focus_search: bool,
    pub cache: SearchCache,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            tab: Tab::Notes,
            query: String::new(),
            project: None,
            period: Period::All,
            focus_search: false,
            cache: SearchCache::default(),
        }
    }
}

/// What the user did on a row of the note list.
pub(super) enum RowAction {
    Open(NoteMeta),
    Edit(NoteMeta),
    Delete(NoteMeta),
    Bookmark(NoteMeta),
}

const TIME_FORMAT: &str = "%Y-%m-%d %H:%M";

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    // Wraps so a narrow panel never grows past its maximum width.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if ui.button("➕").on_hover_text("New note").clicked() {
            app.request(Action::New, &ctx);
        }
        ui.selectable_value(&mut app.sidebar.tab, Tab::Notes, "Notes");
        ui.selectable_value(&mut app.sidebar.tab, Tab::Bookmarks, "Bookmarks");
        if ui.selectable_value(&mut app.sidebar.tab, Tab::Templates, "Templates").clicked() {
            app.reload_templates();
        }
        ui.menu_button("☰", |ui| {
            for (label, kind) in
                [("Back up…", files::Kind::Backup), ("Restore…", files::Kind::Restore), ("Notes folder…", files::Kind::Folder)]
            {
                if ui.button(label).clicked() {
                    app.open_files(kind);
                    ui.close();
                }
            }
        })
        .response
        .on_hover_text("Backup, restore and notes folder");
    });
    ui.separator();
    let action = match app.sidebar.tab {
        Tab::Notes => notes(app, ui),
        Tab::Bookmarks => bookmarks(app, ui),
        Tab::Templates => {
            templates::list(app, ui);
            None
        }
    };
    // Only the Notes view has a search; its results open at the match.
    let query = if app.sidebar.tab == Tab::Notes { app.sidebar.query.clone() } else { String::new() };
    match action {
        Some(RowAction::Open(meta)) => app.request(Action::Open { meta, edit: false, query }, &ctx),
        Some(RowAction::Edit(meta)) if app.is_open(&meta) => {
            app.preview = false;
            app.show_match(&query, &ctx);
        }
        Some(RowAction::Edit(meta)) => app.request(Action::Open { meta, edit: true, query }, &ctx),
        Some(RowAction::Delete(meta)) => app.pending_delete = Some(meta),
        Some(RowAction::Bookmark(meta)) => app.toggle_bookmark(&meta),
        None => {}
    }
}

/// Search box, project and period filters, a calendar for short periods, then the notes.
fn notes(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let s = &mut app.sidebar;
    let resp = ui.add(egui::TextEdit::singleline(&mut s.query).hint_text("Search notes").desired_width(f32::INFINITY));
    if std::mem::take(&mut s.focus_search) {
        resp.request_focus();
        // Select the old query so typing replaces it.
        let mut state = egui::TextEdit::load_state(ui.ctx(), resp.id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::select_all_str(&s.query)));
        state.store(ui.ctx(), resp.id);
    }
    // Labels on the left, widgets on the right.
    egui::Grid::new("filters").num_columns(2).show(ui, |ui| {
        let label = ui.label("Project:");
        let current = s.project.clone().unwrap_or_else(|| "All".into());
        egui::ComboBox::from_id_salt("project-filter")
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
        ui.end_row();
        let label = ui.label("Period:");
        period_kind_picker(ui, &mut s.period).labelled_by(label.id);
        ui.end_row();
    });
    period_stepper(ui, &mut s.period);
    if matches!(s.period, Period::Month(..) | Period::Week(..) | Period::Day(_)) {
        calendar(ui, &app.notes, s.project.as_deref(), &mut s.period);
    }
    ui.separator();
    let found = s.cache.rows(&app.index, app.index_gen, &s.query, s.project.as_deref(), s.period);
    note_count(ui, found.len());
    let rows: Vec<_> = found.iter().map(|(m, line)| (m, line.as_str())).collect();
    note_list(ui, &rows, &app.bookmarks)
}

/// Bookmarked notes, newest first.
fn bookmarks(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<RowAction> {
    let mut list: Vec<&NoteMeta> = app.notes.iter().filter(|n| app.bookmarks.contains(&n.path)).collect();
    list.sort_by_key(|n| std::cmp::Reverse(n.timestamp));
    note_count(ui, list.len());
    let rows: Vec<_> = list.iter().map(|n| (*n, n.title.as_str())).collect();
    note_list(ui, &rows, &app.bookmarks)
}

fn period_kind(p: Period) -> &'static str {
    match p {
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
    let choices = [Period::All, Period::year_of(day), Period::month_of(day), Period::week_of(day), Period::day_of(day)];
    egui::ComboBox::from_id_salt("period")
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
    if *period == Period::All {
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

/// Row text: weak timestamp, the project as a tinted chip, then the title.
fn row_text(ui: &egui::Ui, meta: &NoteMeta, text: &str) -> egui::text::LayoutJob {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let visuals = ui.visuals();
    let mut job = egui::text::LayoutJob::default();
    let time = egui::TextFormat::simple(font.clone(), visuals.weak_text_color());
    job.append(&meta.timestamp.format(TIME_FORMAT).to_string(), 0.0, time);
    // A tinted chip in both themes, so the project never reads as part of the title.
    let chip = egui::TextFormat {
        background: visuals.selection.bg_fill.gamma_multiply(0.45),
        ..egui::TextFormat::simple(font.clone(), visuals.strong_text_color())
    };
    job.append(&format!(" {} ", meta.project), 6.0, chip);
    job.append(text, 6.0, egui::TextFormat::simple(font, visuals.text_color()));
    job
}

/// A small frameless icon button, to leave room for the row text.
pub(super) fn icon(ui: &mut egui::Ui, glyph: &str) -> egui::Response {
    ui.add(egui::Button::new(glyph).small().frame(false))
}

/// One row per note with Bookmark, Edit and Delete icons; returns what the user clicked.
fn note_list(
    ui: &mut egui::Ui,
    list: &[(&NoteMeta, &str)],
    bookmarks: &crate::bookmarks::Bookmarks,
) -> Option<RowAction> {
    if list.is_empty() {
        ui.weak("No notes");
        return None;
    }
    let mut clicked = None;
    let row_height = ui.spacing().interact_size.y.max(ui.text_style_height(&egui::TextStyle::Body));
    // Only the rows in view are laid out, so long lists stay fast.
    egui::ScrollArea::vertical().id_salt("note-list").show_rows(ui, row_height, list.len(), |ui, range| {
        for (n, text) in &list[range] {
            ui.horizontal(|ui| {
                let marked = bookmarks.contains(&n.path);
                let (star, hint) = if marked { ("★", "Remove bookmark") } else { ("☆", "Bookmark") };
                if icon(ui, star).on_hover_text(hint).clicked() {
                    clicked = Some(RowAction::Bookmark((*n).clone()));
                }
                if icon(ui, "✏").on_hover_text("Edit").clicked() {
                    clicked = Some(RowAction::Edit((*n).clone()));
                }
                if icon(ui, "🗑").on_hover_text("Move to trash").clicked() {
                    clicked = Some(RowAction::Delete((*n).clone()));
                }
                let label = row_text(ui, n, text);
                if ui.add(egui::Button::selectable(false, label).truncate()).clicked() {
                    clicked = Some(RowAction::Open((*n).clone()));
                }
            });
        }
    });
    clicked
}

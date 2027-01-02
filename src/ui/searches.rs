//! Saved searches: the Save search button of the Notes view, and the Searches view that lists them.

use eframe::egui;

use super::sidebar::{self, SidebarState, Tab};
use super::SyspadApp;
use crate::query::Period;
use crate::searches::{PeriodKind, Saved};

/// True when the Notes view shows a part of the notes: a search, a project, a filter, or a year, month, week or day.
fn narrowed(s: &SidebarState) -> bool {
    !s.query.trim().is_empty() || s.project.is_some() || !s.meta_filters.is_empty() || !matches!(s.period, Period::Recent(_) | Period::All)
}

/// Under the filters: Save search, which asks for a name, once the list is narrowed down.
pub(super) fn save_row(ui: &mut egui::Ui, s: &mut SidebarState) {
    if s.save_name.is_some() {
        name_row(ui, s);
    } else if narrowed(s) {
        let text = format!("{} {}", egui_phosphor::regular::FLOPPY_DISK, crate::tr!("searches-save"));
        if ui.small_button(text).on_hover_text(crate::tr!("searches-save-hover")).clicked() {
            s.save_name = Some(String::new());
            s.save_focus = true;
        }
    }
}

/// The name of the search to save, with Save and Cancel. Enter saves, Esc cancels.
fn name_row(ui: &mut egui::Ui, s: &mut SidebarState) {
    let Some(name) = &mut s.save_name else { return };
    let mut done = None;
    ui.horizontal(|ui| {
        let label = ui.label(crate::tr!("searches-name"));
        let field = egui::TextEdit::singleline(name).hint_text(crate::tr!("searches-name-hint")).desired_width(140.0);
        let resp = ui.add(field).labelled_by(label.id);
        if std::mem::take(&mut s.save_focus) {
            resp.request_focus();
        }
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let ok = !name.trim().is_empty();
        if (ui.add_enabled(ok, egui::Button::new(crate::tr!("searches-save-button"))).clicked() || enter) && ok {
            done = Some(true);
        }
        if ui.button(crate::tr!("cancel")).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            done = Some(false);
        }
    });
    match done {
        Some(true) => {
            let name = s.save_name.take().unwrap_or_default().trim().to_string();
            s.to_save = Some(Saved {
                name,
                // Spaces at the ends of a pattern can matter.
                query: if s.regex { s.query.clone() } else { s.query.trim().to_string() },
                regex: s.regex,
                project: s.project.clone(),
                period: PeriodKind::of(s.period),
                filters: s.meta_filters.clone(),
            });
        }
        Some(false) => s.save_name = None,
        None => {}
    }
}

/// Stores a search and commits it when the folder syncs.
pub(super) fn save(app: &mut SyspadApp, search: Saved) {
    let name = search.name.clone();
    match app.searches.save(search) {
        Ok(()) => {
            app.status = Some(crate::tr!("searches-saved", name = name));
            app.commit_searches();
        }
        Err(e) => app.status = Some(crate::tr!("searches-cant-save", error = e.to_string())),
    }
}

/// Puts a saved search back in the Notes view and shows that view. The period counts from today.
pub(super) fn apply(app: &mut SyspadApp, search: &Saved) {
    let s = &mut app.sidebar;
    s.query = search.query.clone();
    s.regex = search.regex;
    s.meaning = false;
    s.project = search.project.clone();
    s.period = search.period.on(chrono::Local::now().date_naive());
    s.meta_filters = search.filters.clone();
    s.meta_key = None;
    sidebar::show_view(app, Tab::Notes);
}

/// What a saved search holds, in a few words: the search, the project, the period and the filters.
fn summary(search: &Saved) -> String {
    let mut parts = Vec::new();
    if !search.query.is_empty() {
        parts.push(if search.regex { format!("/{}/", search.query) } else { search.query.clone() });
    }
    if let Some(p) = &search.project {
        parts.push(crate::tr!("searches-project", project = p.clone()));
    }
    if search.period != PeriodKind::Recent {
        parts.push(sidebar::period_kind(search.period.on(chrono::Local::now().date_naive())));
    }
    parts.extend(search.filters.iter().map(|(k, v)| format!("{k}: {v}")));
    parts.join(" · ")
}

/// The Searches view: one row per saved search. A click applies it; the bin removes it.
pub(super) fn list(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if app.searches.list.is_empty() {
        ui.weak(crate::tr!("searches-none"));
        return;
    }
    let mut picked = None;
    let mut remove = None;
    egui::ScrollArea::vertical().id_salt("searches").show(ui, |ui| {
        for (n, search) in app.searches.list.iter().enumerate() {
            ui.horizontal(|ui| {
                let bin = ui.small_button(egui_phosphor::regular::TRASH).on_hover_text(crate::tr!("searches-remove"));
                if bin.clicked() {
                    remove = Some(n);
                }
                let row = ui.add(egui::Button::new(egui::RichText::new(&search.name).strong()).frame(false).truncate());
                if row.on_hover_text(summary(search)).clicked() {
                    picked = Some(n);
                }
            });
            ui.indent(("search", n), |ui| ui.add(egui::Label::new(egui::RichText::new(summary(search)).weak()).truncate()));
        }
    });
    if let Some(n) = picked {
        let search = app.searches.list[n].clone();
        apply(app, &search);
    } else if let Some(n) = remove {
        match app.searches.remove(n) {
            Ok(()) => app.commit_searches(),
            Err(e) => app.status = Some(crate::tr!("searches-cant-save", error = e.to_string())),
        }
    }
}

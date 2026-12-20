//! The window that renames, orders and removes the repositories of `syspad.conf`. Changes are saved
//! at once; removing an entry never touches its files.

use eframe::egui;

use super::SyspadApp;
use crate::repos::{position, short_path, valid_name};

/// The open window: the names as typed, kept apart until they can be saved.
pub(super) struct Manager {
    names: Vec<String>,
}

/// What a click in the window asks for.
#[derive(Clone, Copy)]
enum Act {
    Up(usize),
    Down(usize),
    Remove(usize),
    OpenFolder(usize),
    Close,
}

pub(super) fn open(app: &mut SyspadApp) {
    app.repo_manager = Some(Manager { names: app.repos.iter().map(|r| r.name.clone()).collect() });
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(mut manager) = app.repo_manager.take() else { return };
    let file = app.folders.as_ref().and_then(crate::folder::FolderConfig::file).unwrap_or_default();
    let home = std::env::home_dir();
    let current = position(&app.repos, app.store.dir());
    let mut act = None;
    let modal = egui::Modal::new(egui::Id::unique("repositories")).show(ctx, |ui| {
        ui.set_width(520.0);
        ui.heading(crate::tr!("repos-title"));
        ui.weak(crate::tr!("repos-saved-in", path = file.display().to_string()));
        ui.separator();
        egui::Grid::new("repositories").num_columns(3).spacing([12.0, 6.0]).show(ui, |ui| {
            for (i, r) in app.repos.iter().enumerate() {
                // A grid cell only offers the width of the last frame, so the field asks for its own.
                let size = egui::vec2(160.0, ui.spacing().interact_size.y);
                let edit = ui.add_sized(size, egui::TextEdit::singleline(&mut manager.names[i]));
                let label = crate::tr!("repos-name-of", path = r.dir.display().to_string());
                edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &label));
                ui.label(short_path(&r.dir, home.as_deref(), 40)).on_hover_text(r.dir.display().to_string());
                ui.horizontal(|ui| {
                    let last = i + 1 == app.repos.len();
                    if arrow(ui, i > 0, egui_phosphor::regular::ARROW_UP, &crate::tr!("editor-move-up")).clicked() {
                        act = Some(Act::Up(i));
                    }
                    if arrow(ui, !last, egui_phosphor::regular::ARROW_DOWN, &crate::tr!("editor-move-down")).clicked() {
                        act = Some(Act::Down(i));
                    }
                    let there = r.dir.is_dir();
                    let open = arrow(ui, there, egui_phosphor::regular::FOLDER_OPEN, &crate::tr!("repos-open"));
                    if open.on_disabled_hover_text(crate::tr!("repos-missing")).clicked() {
                        act = Some(Act::OpenFolder(i));
                    }
                    let in_use = Some(i) == current;
                    let remove = ui.add_enabled(!in_use, egui::Button::new(crate::tr!("repos-remove")));
                    let remove = remove.on_hover_text(crate::tr!("repos-remove-hover"));
                    if remove.on_disabled_hover_text(crate::tr!("repos-in-use")).clicked() {
                        act = Some(Act::Remove(i));
                    }
                });
                ui.end_row();
            }
        });
        if manager.names.iter().any(|n| !valid_name(n.trim())) {
            ui.colored_label(ui.visuals().error_fg_color, crate::tr!("repos-bad-name"));
        }
        ui.separator();
        if ui.button(crate::tr!("close")).clicked() {
            act = Some(Act::Close);
        }
    });
    // A name is saved once it can be kept; until then the window says why not.
    let mut changed = false;
    for (repo, typed) in app.repos.iter_mut().zip(&manager.names) {
        let name = typed.trim();
        if valid_name(name) && name != repo.name {
            repo.name = name.to_string();
            changed = true;
        }
    }
    match act {
        Some(Act::Up(i)) => move_entry(app, &mut manager, i, i - 1),
        Some(Act::Down(i)) => move_entry(app, &mut manager, i, i + 1),
        Some(Act::Remove(i)) => {
            app.repos.remove(i);
            manager.names.remove(i);
        }
        Some(Act::OpenFolder(i)) => {
            // The file manager opens it; a failure shows in the status bar.
            let rx = (app.open_file)(&app.repos[i].dir);
            app.opening.push((app.repos[i].dir.display().to_string(), rx));
        }
        _ => {}
    }
    if changed || matches!(act, Some(Act::Up(_) | Act::Down(_) | Act::Remove(_))) {
        save(app);
    }
    if !matches!(act, Some(Act::Close)) && !modal.should_close() {
        app.repo_manager = Some(manager);
    }
}

/// An arrow button, named for screen readers by what it does.
fn arrow(ui: &mut egui::Ui, enabled: bool, icon: &str, name: &str) -> egui::Response {
    let button = ui.add_enabled(enabled, egui::Button::new(icon));
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    button.on_hover_text(name)
}

fn move_entry(app: &mut SyspadApp, manager: &mut Manager, from: usize, to: usize) {
    app.repos.swap(from, to);
    manager.names.swap(from, to);
}

fn save(app: &mut SyspadApp) {
    let Some(folders) = &app.folders else { return };
    if let Err(e) = folders.save_repos(&app.repos) {
        let file = folders.file().unwrap_or_default();
        app.status = Some(crate::tr!("repos-cant-save", path = file.display().to_string(), error = e.to_string()));
    }
}

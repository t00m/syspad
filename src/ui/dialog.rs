//! Modal dialogs: failed save, outside change, delete and about.

use eframe::egui;

use super::SyspadApp;
use crate::session::Choice;

/// Asks what to do with unsaved changes before the note is left.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.session.pending.is_none() || app.conflict {
        return;
    }
    let mut choice = None;
    egui::Modal::new(egui::Id::unique("unsaved")).show(ctx, |ui| {
        ui.heading("Unsaved changes");
        ui.label("This note has changes that are not saved.");
        if app.save_failed {
            ui.label(app.status.as_deref().unwrap_or(""));
        }
        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                choice = Some(Choice::Save);
            }
            if ui.button("Discard").clicked() {
                choice = Some(Choice::Discard);
            }
            if ui.button("Cancel").clicked() {
                choice = Some(Choice::Cancel);
            }
        });
    });
    let Some(choice) = choice else { return };
    app.sync_project();
    let old = app.session.meta.as_ref().map(|m| m.path.clone());
    match app.session.resolve(choice, &app.store) {
        Ok(Some(action)) => {
            match choice {
                Choice::Save => app.after_save(old),
                _ => app.picker = super::picker_for(&app.session.project),
            }
            app.run(action, ctx);
        }
        Ok(None) => {}
        Err(e) => app.save_error(e),
    }
}

/// Asks what to do when another program changed the file of the open note.
pub(super) fn show_conflict(app: &mut SyspadApp, ctx: &egui::Context) {
    if !app.conflict {
        return;
    }
    let Some(meta) = app.session.meta.clone() else {
        app.conflict = false;
        return;
    };
    let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (mut mine, mut load, mut both) = (false, false, false);
    egui::Modal::new(egui::Id::unique("conflict")).show(ctx, |ui| {
        ui.heading("The file was changed outside syspad");
        ui.label(format!("{name} is not the version you opened."));
        ui.horizontal(|ui| {
            both = ui.button("Keep both").on_hover_text("Save your text as a new note").clicked();
            mine = ui.button("Keep my text").on_hover_text("Overwrite the file").clicked();
            load = ui.button("Load the file").on_hover_text("Drop your unsaved changes").clicked();
        });
    });
    if load {
        let next = app.session.pending.take();
        match app.store.load(&meta.path) {
            Ok(text) => app.show_note(meta, text),
            Err(e) => {
                app.status = Some(format!("Can't open {name}: {e}"));
                app.session.pending = next;
                return;
            }
        }
        app.conflict = false;
        if let Some(action) = next {
            app.run(action, ctx);
        }
    } else if mine || both {
        app.conflict = false;
        if both {
            app.session.detach(super::now());
        }
        let old = app.session.meta.as_ref().map(|m| m.path.clone());
        match app.session.overwrite(&app.store) {
            Ok(()) => {
                app.after_save(old);
                app.rescan();
                app.focus_editor = true;
                if let Some(action) = app.session.pending.take() {
                    app.run(action, ctx);
                }
            }
            Err(e) => app.save_error(e),
        }
    }
}

/// Most file names the delete dialog lists.
const MAX_NAMES: usize = 10;

/// Confirms moving notes to the trash.
pub(super) fn show_delete(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.pending_delete.is_empty() {
        return;
    }
    let notes = &app.pending_delete;
    let names: Vec<_> = notes.iter().map(|n| n.path.file_name().unwrap_or_default().to_string_lossy()).collect();
    let unsaved = notes.iter().any(|n| app.tab_of(&n.path).is_some_and(|i| app.tab_session(i).is_dirty()));
    let mut confirmed = None;
    egui::Modal::new(egui::Id::unique("delete")).show(ctx, |ui| {
        if let [name] = names.as_slice() {
            ui.label(format!("Move {name} to the trash? You can restore it from .trash in the notes folder."));
        } else {
            ui.label(format!("Move {} notes to the trash? You can restore them from .trash in the notes folder.", names.len()));
            for name in names.iter().take(MAX_NAMES) {
                ui.weak(name.as_ref());
            }
            if names.len() > MAX_NAMES {
                ui.weak(format!("and {} more", names.len() - MAX_NAMES));
            }
        }
        if unsaved {
            ui.label(if names.len() == 1 { "Unsaved changes to this note will be lost." } else { "Unsaved changes to the open note will be lost." });
        }
        ui.horizontal(|ui| {
            if ui.button("Move to trash").clicked() {
                confirmed = Some(true);
            }
            if ui.button("Cancel").clicked() {
                confirmed = Some(false);
            }
        });
    });
    if let Some(yes) = confirmed {
        let notes = std::mem::take(&mut app.pending_delete);
        if yes {
            app.delete(notes);
        }
    }
}

const HOME: &str = "https://github.com/t00m/syspad";
const RELEASES: &str = "https://github.com/t00m/syspad/releases";
const LICENSE: &str = "https://github.com/t00m/syspad/blob/main/LICENSE";

/// What syspad is, where to get it, who makes it and its license.
pub(super) fn show_about(app: &mut SyspadApp, ctx: &egui::Context) {
    if !app.show_about {
        return;
    }
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("help")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("syspad").size(28.0).strong());
            ui.weak(format!("Version {}", env!("CARGO_PKG_VERSION")));
            ui.add_space(8.0);
            ui.label(egui::RichText::new("A Markdown notepad for system administrators.").strong());
        });
        ui.add_space(8.0);
        ui.label("Take fast notes: numbers, commands, long text and code. Each note is a plain .md file named after its timestamp and project.");
        ui.add_space(4.0);
        ui.label("One portable file for Windows and Linux. Nothing to install.");
        ui.add_space(10.0);
        egui::Grid::new("about").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
            ui.weak("Website");
            ui.hyperlink_to("github.com/t00m/syspad", HOME);
            ui.end_row();
            ui.weak("Downloads");
            ui.hyperlink_to("Releases", RELEASES);
            ui.end_row();
            ui.weak("Author");
            ui.label("Tomás Vírseda");
            ui.end_row();
            ui.weak("License");
            ui.hyperlink_to("GNU GPL-3.0", LICENSE);
            ui.end_row();
        });
        ui.add_space(10.0);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button("Close").clicked();
        });
    });
    if close || modal.should_close() {
        app.show_about = false;
    }
}

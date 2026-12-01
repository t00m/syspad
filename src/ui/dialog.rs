//! Save, Discard or Cancel prompt for unsaved changes.

use eframe::egui;

use super::SyspadApp;
use crate::session::Choice;

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.session.pending.is_none() {
        return;
    }
    let mut choice = None;
    egui::Modal::new(egui::Id::unique("unsaved")).show(ctx, |ui| {
        ui.heading("Unsaved changes");
        ui.label("Save this note before you go on?");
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
            if choice == Choice::Save {
                app.after_save(old);
            }
            app.run(action, ctx);
        }
        Ok(None) => {}
        Err(e) => app.save_error(e),
    }
}

/// Confirms moving a note to the trash.
pub(super) fn show_delete(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(meta) = app.pending_delete.clone() else { return };
    let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let unsaved = app.is_open(&meta) && app.session.is_dirty();
    let mut confirmed = None;
    egui::Modal::new(egui::Id::unique("delete")).show(ctx, |ui| {
        ui.label(format!("Move {name} to the trash? You can restore it from notes/.trash."));
        if unsaved {
            ui.label("Unsaved changes to this note will be lost.");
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
    match confirmed {
        Some(true) => {
            app.pending_delete = None;
            app.delete(meta);
        }
        Some(false) => app.pending_delete = None,
        None => {}
    }
}

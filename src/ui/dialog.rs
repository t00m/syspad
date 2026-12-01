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
    app.session.project = app.picker.input.clone();
    match app.session.resolve(choice, &app.store) {
        Ok(Some(action)) => {
            if choice == Choice::Save {
                app.picker.input = app.session.project.clone();
                app.rescan();
            }
            app.run(action, ctx);
        }
        Ok(None) => {}
        Err(e) => app.status = Some(format!("Can't save to {}: {e}", app.store.dir().display())),
    }
}

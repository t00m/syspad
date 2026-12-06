//! Files imported as notes: their tabs and the `Import` dialog.

use eframe::egui;

use super::SyspadApp;
use crate::import::{Outcome, Start};

impl SyspadApp {
    /// Applies how the window starts.
    pub fn start(mut self, start: Start) -> Self {
        if let Start::Imported(outcome) = start {
            // The only tab is empty, so nothing needs saving first.
            self.show_imported(outcome);
        }
        self
    }

    /// Opens each new note in its own tab, in order, and keeps the reports for the dialog.
    fn show_imported(&mut self, outcome: Outcome) {
        self.rescan();
        for meta in outcome.saved {
            self.open_note(meta);
        }
        self.import_reports.extend(outcome.reports.into_iter().map(|r| r.line));
    }
}

/// One line per file that was not imported cleanly.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.import_reports.is_empty() {
        return;
    }
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("import")).show(ctx, |ui| {
        ui.set_width(520.0);
        ui.heading("Import");
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for line in &app.import_reports {
                ui.label(line);
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button("OK").clicked();
        });
    });
    if close || modal.should_close() {
        app.import_reports.clear();
    }
}

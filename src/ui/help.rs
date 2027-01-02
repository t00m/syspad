//! The help window: the user guide in `docs/help.md`, built into the program and shown as Markdown.

use eframe::egui;

use super::SyspadApp;

pub(super) const HELP: &str = include_str!("../../docs/help.md");
/// Id of the help in the preview, apart from every tab.
const HELP_TAB: u64 = u64::MAX;

#[derive(Default)]
pub(super) struct HelpState {
    pub(super) open: bool,
    /// Byte of the section to scroll to.
    goto: Option<usize>,
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if !app.help.open {
        return;
    }
    let mut open = true;
    let mut about = false;
    let window = egui::Window::new(crate::tr!("help-title")).id(egui::Id::unique("help-window")).open(&mut open).default_size([780.0, 560.0]).collapsible(false).resizable(true);
    window.show(ctx, |ui| {
        egui::Panel::left("help-sections").resizable(true).default_size(180.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("help-sections").show(ui, |ui| {
                for (_, text, at) in crate::markdown::outline(HELP).into_iter().filter(|(level, ..)| *level == 2) {
                    if ui.add(egui::Button::new(&text).frame(false)).clicked() {
                        app.help.goto = Some(at);
                    }
                }
                ui.separator();
                about = ui.add(egui::Button::new(crate::tr!("help-about")).frame(false)).clicked();
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            let goto = app.help.goto.take();
            super::preview::show(ui, HELP, HELP_TAB, None, goto, None, &[], None);
        });
    });
    app.help.open = open;
    if about {
        app.show_about = true;
    }
}

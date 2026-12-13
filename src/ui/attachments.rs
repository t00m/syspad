//! Attachments view of the left panel: search, copy a link, open, rename, delete and add.

use eframe::egui;

use super::SyspadApp;
use crate::attachments;

/// Size as people read it: bytes, KB or MB.
pub(super) fn size_text(bytes: u64) -> String {
    const KB: u64 = 1024;
    match bytes {
        b if b < KB => format!("{b} B"),
        b if b < KB * KB => format!("{} KB", (b + KB / 2) / KB),
        b => format!("{:.1} MB", b as f64 / (KB * KB) as f64),
    }
}

impl SyspadApp {
    pub(super) fn reload_attachments(&mut self) {
        match attachments::list(self.store.dir()) {
            Ok(list) => self.attachments = list,
            Err(e) => self.status = Some(format!("Can't read the attachments: {e}")),
        }
    }

    /// Copies the Markdown link of an attachment, ready to paste into a note.
    fn copy_link(&mut self, name: &str, ctx: &egui::Context) {
        let link = attachments::link(name);
        ctx.copy_text(link.clone());
        self.status = Some(format!("Copied {link}"));
    }
}

/// The view: search box, then one row per attachment. A click on a name copies its link.
pub(super) fn list(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let resp = ui.add(egui::TextEdit::singleline(&mut app.sidebar.attach_query).hint_text("Search attachments").desired_width(f32::INFINITY));
    if std::mem::take(&mut app.sidebar.attach_focus) {
        resp.request_focus();
    }
    ui.separator();
    if app.attachments.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new("No attachments").weak()).wrap());
        return;
    }
    let query = app.sidebar.attach_query.clone();
    let shown: Vec<_> = app.attachments.iter().filter(|a| attachments::matches(&a.name, &query)).cloned().collect();
    if shown.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new("No attachment matches").weak()).wrap());
        return;
    }
    ui.add(egui::Label::new(egui::RichText::new("Click a file to copy its link.").weak()).wrap());
    let mut copy = None;
    egui::ScrollArea::vertical().id_salt("attachment-list").show(ui, |ui| {
        for a in &shown {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(size_text(a.size)).weak());
                    if ui.add(egui::Button::selectable(false, &a.name).truncate()).on_hover_text("Copy its link").clicked() {
                        copy = Some(a.name.clone());
                    }
                });
            });
        }
    });
    if let Some(name) = copy {
        app.copy_link(&name, &ctx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes() {
        assert_eq!(super::size_text(0), "0 B");
        assert_eq!(super::size_text(1023), "1023 B");
        assert_eq!(super::size_text(2048), "2 KB");
        assert_eq!(super::size_text(10 * 1024 * 1024), "10.0 MB");
    }
}

//! Project picker row and the note editor.

use eframe::egui;

use super::SyspadApp;

const PICKER_ID: &str = "project-picker";
const EDITOR_ID: &str = "note-editor";

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label("Project:");
        picker(app, ui);
        if ui.button("Save").clicked() {
            app.save();
        }
        ui.toggle_value(&mut app.preview, "Preview");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("?").on_hover_text("Help").clicked() {
                app.show_help = true;
            }
            font_family(app, ui);
            let ctx = ui.ctx().clone();
            if ui.button("A+").on_hover_text("Larger text").clicked() {
                app.change_font_size(1.0, &ctx);
            }
            if ui.button("A-").on_hover_text("Smaller text").clicked() {
                app.change_font_size(-1.0, &ctx);
            }
        });
    });
    ui.separator();
    if app.preview {
        super::preview::show(ui, &app.session.text);
        return;
    }
    let editor_id = egui::Id::unique(EDITOR_ID);
    egui::ScrollArea::vertical().show(ui, |ui| {
        let edit = egui::TextEdit::multiline(&mut app.session.text)
            .id(editor_id)
            .code_editor()
            .desired_width(f32::INFINITY)
            .hint_text("Type or paste here");
        if ui.add_sized(ui.available_size(), edit).changed() {
            app.session.mark_typing(super::now());
        }
    });
    if std::mem::take(&mut app.focus_editor) {
        ui.memory_mut(|m| m.request_focus(editor_id));
    }
}

fn picker(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let id = egui::Id::unique(PICKER_ID);
    let matches = app.picker.matches(&app.projects);
    if ui.memory(|m| m.has_focus(id)) {
        let (down, up) = ui.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
            )
        });
        if down {
            app.picker.move_highlight(1, matches.len());
        }
        if up {
            app.picker.move_highlight(-1, matches.len());
        }
    }
    let resp = ui.add(
        egui::TextEdit::singleline(&mut app.picker.input)
            .id(id)
            .desired_width(160.0)
            .hint_text("unknown"),
    );
    if resp.changed() {
        app.picker.highlight = None;
    }
    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        app.picker.input = app.picker.accept(&app.projects);
        app.picker.highlight = None;
        app.focus_editor = true;
    }
    if std::mem::take(&mut app.focus_picker) {
        resp.request_focus();
    }
    let open = resp.has_focus() && !matches.is_empty();
    let mut chosen = None;
    egui::Popup::from_response(&resp).open(open).width(160.0).show(|ui| {
        for (i, name) in matches.iter().enumerate() {
            // Picked on press: the press takes focus from the text box and closes this popup.
            let item = ui.selectable_label(app.picker.highlight == Some(i), name);
            if item.clicked() || (item.hovered() && ui.input(|inp| inp.pointer.primary_pressed())) {
                chosen = Some(name.clone());
            }
        }
    });
    if let Some(name) = chosen {
        app.picker.input = name;
        app.picker.highlight = None;
        app.focus_editor = true;
    }
}

const DEFAULT_FONT: &str = "Default font";

/// Font family list. System fonts are scanned when it first opens.
fn font_family(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let current = app.settings.font_family.clone();
    let mut chosen = None;
    egui::ComboBox::from_id_salt("font-family")
        .selected_text(current.as_deref().unwrap_or(DEFAULT_FONT))
        .height(400.0)
        .show_ui(ui, |ui| {
            if ui.selectable_label(current.is_none(), DEFAULT_FONT).clicked() {
                chosen = Some(None);
            }
            for name in app.font_families() {
                if ui.selectable_label(current.as_ref() == Some(name), name).clicked() {
                    chosen = Some(Some(name.clone()));
                }
            }
        })
        .response
        .on_hover_text("Font family");
    if let Some(family) = chosen.filter(|f| *f != current) {
        let ctx = ui.ctx().clone();
        app.set_font_family(family, &ctx);
    }
}

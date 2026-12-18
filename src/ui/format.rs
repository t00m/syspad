//! Markdown toolbar of the editor: styles, headings, lists, blocks and admonitions.

use eframe::egui;

use super::{editor, SyspadApp};
use crate::format::{Action, Prefix, ADMONITIONS, LANGUAGES};

/// Hover text of a choice: its name, and its key if it has one.
fn hint(action: Action) -> String {
    match action.key() {
        Some(key) => format!("{} ({key})", action.name()),
        None => action.name(),
    }
}

/// Runs a toolbar choice on the editor selection.
pub(super) fn run(app: &mut SyspadApp, ctx: &egui::Context, action: Action) {
    editor::line_edit(app, ctx, |t, s, e| action.apply(t, s, e));
}

/// A menu button with an icon, named for screen readers and tests.
fn menu(ui: &mut egui::Ui, icon: &str, name: &str, add: impl FnOnce(&mut egui::Ui)) {
    let text = super::sidebar::icon_text(ui, icon, "");
    let (resp, _) = egui::containers::menu::MenuButton::new(text).ui(ui, add);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    resp.on_hover_text(name);
}

/// The toolbar row under the top bar. It shows in edit mode only, and wraps in a narrow window.
pub(super) fn toolbar(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if app.preview {
        return;
    }
    use egui_phosphor::regular as ph;
    let ctx = ui.ctx().clone();
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        let mut button = |ui: &mut egui::Ui, icon: &str, action: Action| {
            // Table… opens a dialog; the button itself is plain "Table".
            let name = action.name().trim_end_matches('…').to_string();
            if editor::bar_button(ui, icon, &name, None, true).on_hover_text(hint(action)).clicked() {
                picked = Some(action);
            }
        };
        button(ui, ph::TEXT_B, Action::Bold);
        button(ui, ph::TEXT_ITALIC, Action::Italic);
        button(ui, ph::TEXT_STRIKETHROUGH, Action::Strike);
        button(ui, ph::CODE, Action::Code);
        editor::bar_separator(ui);
        let mut chosen = None;
        menu(ui, ph::TEXT_H, "Heading", |ui| {
            for level in 0..=5 {
                if ui.button(Action::Heading(level).name()).clicked() {
                    chosen = Some(Action::Heading(level));
                }
            }
        });
        editor::bar_separator(ui);
        button(ui, ph::LIST_BULLETS, Action::List(Prefix::Bullet));
        button(ui, ph::LIST_NUMBERS, Action::List(Prefix::Numbered));
        button(ui, ph::LIST_CHECKS, Action::List(Prefix::Task));
        button(ui, ph::QUOTES, Action::List(Prefix::Quote));
        editor::bar_separator(ui);
        menu(ui, ph::CODE_BLOCK, "Code block", |ui| {
            if ui.button("Plain").clicked() {
                chosen = Some(Action::CodeBlock(""));
            }
            for lang in LANGUAGES {
                if ui.button(lang).clicked() {
                    chosen = Some(Action::CodeBlock(lang));
                }
            }
        });
        button(ui, ph::TABLE, Action::Table);
        button(ui, ph::LINK, Action::Link);
        button(ui, ph::MINUS, Action::Rule);
        editor::bar_separator(ui);
        menu(ui, ph::INFO, "Admonition", |ui| {
            for kind in ADMONITIONS {
                if ui.button(kind).clicked() {
                    chosen = Some(Action::Admonition(kind));
                }
            }
        });
        picked = picked.or(chosen);
    });
    ui.separator();
    if let Some(action) = picked {
        run(app, &ctx, action);
    }
}

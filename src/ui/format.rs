//! Markdown toolbar of the editor: styles, headings, lists, blocks and admonitions.

use eframe::egui;

use super::{editor, SyspadApp};
use crate::format::{Action, Layout, Prefix, ADMONITIONS, LANGUAGES};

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
        choose(app, &ctx, action);
    }
}

/// The open Table dialog: layout and size as typed.
pub(super) struct TableDialog {
    layout: Layout,
    cols: String,
    rows: String,
}

impl Default for TableDialog {
    fn default() -> Self {
        Self { layout: Layout::Horizontal, cols: "3".into(), rows: "2".into() }
    }
}

/// A whole number in the range, or None.
fn size(typed: &str, max: usize) -> Option<usize> {
    typed.trim().parse().ok().filter(|n| (1..=max).contains(n))
}

/// Small window that asks for the layout and size of a new table.
pub(super) fn show_table(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(state) = &mut app.table else { return };
    let (mut insert, mut close) = (false, false);
    let window = egui::Window::new("Table").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_TOP, [0.0, 80.0]);
    window.show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.radio_value(&mut state.layout, Layout::Horizontal, "Horizontal").on_hover_text("Headers in the first row");
            ui.radio_value(&mut state.layout, Layout::Vertical, "Vertical").on_hover_text("Headers in the first column");
        });
        let field = |ui: &mut egui::Ui, name: &str, text: &mut String, max: usize| {
            ui.horizontal(|ui| {
                let label = ui.label(name);
                ui.add(egui::TextEdit::singleline(text).desired_width(60.0)).labelled_by(label.id);
            });
            if size(text, max).is_none() {
                ui.colored_label(ui.visuals().error_fg_color, format!("{name}: 1 to {max}"));
            }
        };
        field(ui, "Columns", &mut state.cols, 20);
        field(ui, "Rows", &mut state.rows, 100);
        let valid = size(&state.cols, 20).is_some() && size(&state.rows, 100).is_some();
        ui.horizontal(|ui| {
            insert = ui.add_enabled(valid, egui::Button::new("Insert")).clicked();
            close = ui.button("Cancel").clicked();
        });
        let (enter, escape) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
        insert |= enter && valid;
        close |= escape;
    });
    if close {
        app.table = None;
        app.focus_editor = true;
    } else if insert {
        let (layout, cols, rows) = (state.layout, size(&state.cols, 20).unwrap_or(1), size(&state.rows, 100).unwrap_or(1));
        app.table = None;
        editor::line_edit(app, ctx, |t, s, _| Some(crate::format::table(t, s, layout, cols, rows)));
    }
}

/// Ctrl+B, Ctrl+I and Ctrl+K, taken before the text box, which uses Ctrl+K itself.
pub(super) fn format_keys(app: &mut SyspadApp, ctx: &egui::Context) {
    use egui::{Key, Modifiers};
    let action = ctx.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND, Key::B) {
            Some(Action::Bold)
        } else if i.consume_key(Modifiers::COMMAND, Key::I) {
            Some(Action::Italic)
        } else if i.consume_key(Modifiers::COMMAND, Key::K) {
            Some(Action::Link)
        } else {
            None
        }
    });
    if let Some(action) = action {
        run(app, ctx, action);
    }
}

/// Every toolbar choice, as the palette lists them.
pub(super) fn all() -> Vec<Action> {
    let mut all = vec![Action::Bold, Action::Italic, Action::Strike, Action::Code];
    all.extend((0..=5).map(Action::Heading));
    all.extend([Prefix::Bullet, Prefix::Numbered, Prefix::Task, Prefix::Quote].map(Action::List));
    all.push(Action::CodeBlock(""));
    all.extend(LANGUAGES.map(Action::CodeBlock));
    all.extend([Action::Table, Action::Link, Action::Rule]);
    all.extend(ADMONITIONS.map(Action::Admonition));
    all
}

/// What a palette entry does: the edit, or the table dialog.
pub(super) fn choose(app: &mut SyspadApp, ctx: &egui::Context, action: Action) {
    match action {
        Action::Table => app.table = Some(TableDialog::default()),
        _ => run(app, ctx, action),
    }
}

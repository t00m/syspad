//! Read-only rendering of the note as Markdown.

use std::sync::Arc;

use eframe::egui;
use egui_extras::syntax_highlighting::{code_view_ui, CodeTheme};

use crate::markdown::{blocks, copy_source, Block, Span};

fn source_id() -> egui::Id {
    egui::Id::unique("preview-source")
}

fn selection_id() -> egui::Id {
    egui::Id::unique("preview-selection")
}

/// Text of the current label selection, or an empty string.
pub(super) fn selection(ctx: &egui::Context) -> String {
    ctx.data(|d| d.get_temp::<String>(selection_id())).unwrap_or_default()
}

/// Remembers the selected label text egui reports, and forgets it when nothing is selected.
fn track_selection(ctx: &egui::Context) {
    let selected = ctx.plugin::<egui::text_selection::LabelSelectionState>().lock().has_selection();
    if !selected {
        ctx.data_mut(|d| d.remove::<String>(selection_id()));
        return;
    }
    let settled = ctx.output(|o| {
        o.commands.iter().rev().find_map(|c| match c {
            egui::OutputCommand::TextSelectionSettled(t) => Some(t.clone()),
            _ => None,
        })
    });
    if let Some(text) = settled {
        ctx.data_mut(|d| d.insert_temp(selection_id(), text));
    }
}

/// Puts Markdown source on the clipboard when text is copied from the preview.
/// Added after egui's label selection plugin, so it sees the copy command.
pub(super) struct MarkdownCopy;

impl egui::Plugin for MarkdownCopy {
    fn debug_name(&self) -> &'static str {
        "syspad-markdown-copy"
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        track_selection(ctx);
        // A focused widget, such as the search box, copied its own text.
        if ctx.memory(|m| m.focused()).is_some() {
            ctx.data_mut(|d| d.remove_temp::<Arc<String>>(source_id()));
            return;
        }
        let Some(source) = ctx.data_mut(|d| d.remove_temp::<Arc<String>>(source_id())) else {
            return;
        };
        ctx.output_mut(|o| {
            for cmd in &mut o.commands {
                if let egui::OutputCommand::CopyText(text) = cmd {
                    *text = copy_source(&source, text);
                }
            }
        });
    }
}

/// Draws the note as Markdown. Returns the area it covers.
pub(super) fn show(ui: &mut egui::Ui, text: &str, tab: u64) -> egui::Rect {
    let copying = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy | egui::Event::Cut)));
    if copying {
        ui.ctx().data_mut(|d| d.insert_temp(source_id(), Arc::new(text.to_string())));
    }
    let theme = CodeTheme::from_memory(ui.ctx(), ui.style());
    let body = ui.text_style_height(&egui::TextStyle::Body);
    egui::ScrollArea::vertical().id_salt(("preview", tab)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for block in blocks(text) {
            match block {
                Block::Heading(level, spans) => {
                    // Relative to body text, so they follow the font size.
                    let size = body * match level {
                        1 => 1.9,
                        2 => 1.6,
                        3 => 1.35,
                        _ => 1.2,
                    };
                    ui.add_space(6.0);
                    inline(ui, &spans, Some(size));
                }
                Block::Paragraph(spans) => inline(ui, &spans, None),
                Block::Item { depth, marker, spans } => {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(16.0 * depth as f32);
                        // Later text of an item has no marker and lines up with its first line.
                        if marker.is_empty() {
                            ui.add_space(16.0);
                        } else {
                            ui.label(marker);
                        }
                        spans_ui(ui, &spans, None);
                    });
                }
                Block::Quote(spans) => {
                    egui::Frame::new()
                        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                        .inner_margin(6.0)
                        .show(ui, |ui| inline(ui, &spans, None));
                }
                Block::Code { lang, text } => {
                    egui::Frame::new()
                        .fill(ui.visuals().extreme_bg_color)
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            code_view_ui(ui, &theme, &text, &lang);
                        });
                }
                Block::Rule => {
                    ui.separator();
                }
            }
            ui.add_space(4.0);
        }
    })
    .inner_rect
}

fn inline(ui: &mut egui::Ui, spans: &[Span], size: Option<f32>) {
    ui.horizontal_wrapped(|ui| spans_ui(ui, spans, size));
}

fn spans_ui(ui: &mut egui::Ui, spans: &[Span], size: Option<f32>) {
    ui.spacing_mut().item_spacing.x = 0.0;
    for span in spans {
        if span.text == "\n" {
            ui.end_row();
            continue;
        }
        let mut t = egui::RichText::new(&span.text);
        if let Some(size) = size {
            t = t.size(size).strong();
        }
        if span.strong {
            t = t.strong();
        }
        if span.italic {
            t = t.italics();
        }
        if span.code {
            t = t.code();
        }
        match &span.link {
            Some(url) => {
                ui.hyperlink_to(t, url);
            }
            None => {
                ui.label(t);
            }
        }
    }
}

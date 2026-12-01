//! Read-only rendering of the note as Markdown.

use eframe::egui;
use egui_extras::syntax_highlighting::{code_view_ui, CodeTheme};

use crate::markdown::{blocks, Block, Span};

pub(super) fn show(ui: &mut egui::Ui, text: &str) {
    let theme = CodeTheme::from_memory(ui.ctx(), ui.style());
    egui::ScrollArea::vertical().id_salt("preview").show(ui, |ui| {
        ui.set_width(ui.available_width());
        for block in blocks(text) {
            match block {
                Block::Heading(level, spans) => {
                    let size = match level {
                        1 => 24.0,
                        2 => 20.0,
                        3 => 17.0,
                        _ => 15.0,
                    };
                    ui.add_space(6.0);
                    inline(ui, &spans, Some(size));
                }
                Block::Paragraph(spans) => inline(ui, &spans, None),
                Block::Item { depth, marker, spans } => {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(16.0 * depth as f32);
                        ui.label(marker);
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
    });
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

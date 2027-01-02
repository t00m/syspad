//! Read-only rendering of the note as Markdown.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui;
use egui_extras::syntax_highlighting::{code_view_ui, CodeTheme};

use crate::attachments::Kind;
use crate::markdown::{block_at, parse, Block, Span};

/// Widest column of text, in body text heights: about 90 characters.
const COLUMN: f32 = 46.0;
/// Space after each block, in body text heights.
const GAP: f32 = 0.6;
/// Space between two items of one list, in body text heights.
const ITEM_GAP: f32 = 0.15;
/// From the left edge of a quote to its text, bar included.
const QUOTE_INDENT: f32 = 15.0;
/// Width of a list marker, and of each level of indent, in body text heights.
const LIST_GUTTER: f32 = 2.0;
/// Width of the bar at the left of an admonition box.
const BAR: f32 = 4.0;
/// Space around the text of a table cell.
const CELL_PADDING: f32 = 6.0;

/// Between the Run and the Copy button of a code block.
const RUN_GAP: f32 = 20.0;

fn copy_id() -> egui::Id {
    egui::Id::unique("preview-copy")
}

fn selection_id() -> egui::Id {
    egui::Id::unique("preview-selection")
}

fn note_click_id() -> egui::Id {
    egui::Id::unique("preview-note-click")
}

/// File name of the note whose link was clicked in this frame, taken once.
pub(super) fn take_note_click(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|d| d.remove_temp::<String>(note_click_id()))
}

/// A link to another note: a click opens it.
fn note_link(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>, name: &str) {
    if ui.link(text).on_hover_text(crate::tr!("preview-open", name = name.to_string())).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(note_click_id(), name.to_string()));
    }
}

fn attachment_click_id() -> egui::Id {
    egui::Id::unique("preview-attachment-click")
}

/// Kind and name of the attachment or image whose link was clicked in this frame, taken once.
pub(super) fn take_attachment_click(ctx: &egui::Context) -> Option<(Kind, String)> {
    ctx.data_mut(|d| d.remove_temp::<(Kind, String)>(attachment_click_id()))
}

/// The attachment or image a link points to, by its folder.
fn linked_file(url: &str) -> Option<(Kind, String)> {
    [Kind::Attachment, Kind::Image]
        .into_iter()
        .find_map(|kind| url.strip_prefix(kind.dir()).and_then(|n| n.strip_prefix('/')).map(|name| (kind, name.to_string())))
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

/// Plain text of a preview copy: one line per shown line, trailing spaces trimmed,
/// no blank lines at the start or end. Blank lines between blocks stay.
pub(super) fn plain_text(copied: &str) -> String {
    let lines: Vec<&str> = copied.lines().map(str::trim_end).collect();
    let first = lines.iter().position(|l| !l.is_empty()).unwrap_or(lines.len());
    let last = lines.iter().rposition(|l| !l.is_empty()).map_or(first, |i| i + 1);
    lines[first..last].join("\n")
}

/// Tidies the text copied from the preview into plain lines.
/// Added after egui's label selection plugin, so it sees the copy command.
pub(super) struct PlainCopy;

impl egui::Plugin for PlainCopy {
    fn debug_name(&self) -> &'static str {
        "syspad-plain-copy"
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        track_selection(ctx);
        let from_preview = ctx.data_mut(|d| d.remove_temp::<bool>(copy_id())).unwrap_or(false);
        // A focused widget, such as the search box, copied its own text.
        if !from_preview || ctx.memory(|m| m.focused()).is_some() {
            return;
        }
        ctx.output_mut(|o| {
            for cmd in &mut o.commands {
                if let egui::OutputCommand::CopyText(text) = cmd {
                    *text = plain_text(text);
                }
            }
        });
    }
}

/// Draws the note as Markdown. Returns the area it covers, and the task box clicked, if any.
/// `mark` is the source byte of a match, and whether to scroll to it: its block gets a tint.
/// `goto` is the source byte of a block to scroll to the top, such as a heading.
/// `base` is the notes folder, against which images are found. Without it, images stay links.
/// `lists` show at the end: a heading, and notes as label and file name. An empty list leaves its heading out.
/// `ticket` is what the metadata says about the work: it shows under the title.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    ui: &mut egui::Ui,
    text: &str,
    tab: u64,
    mark: Option<(usize, bool)>,
    goto: Option<usize>,
    base: Option<&Path>,
    lists: &[(String, Vec<(String, String)>)],
    ticket: Option<&Ticket>,
) -> (egui::Rect, Option<Click>) {
    if base.is_some() {
        egui_extras::install_image_loaders(ui.ctx());
    }
    let mut clicked = None;
    let copying = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy | egui::Event::Cut)));
    if copying {
        ui.ctx().data_mut(|d| d.insert_temp(copy_id(), true));
    }
    let theme = CodeTheme::from_memory(ui.ctx(), ui.style());
    let body = ui.text_style_height(&egui::TextStyle::Body);
    let area = egui::ScrollArea::vertical().id_salt(("preview", tab)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // A centred column of readable width; a narrow preview uses all of it.
        let width = ui.available_width().min(COLUMN * body);
        let left = ui.max_rect().left() + (ui.available_width() - width) / 2.0;
        let column = egui::Rect::from_min_size(egui::pos2(left, ui.cursor().top()), egui::vec2(width, f32::INFINITY));
        ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
            ui.set_width(width);
            let blocks = parse(text);
            // Under the title, or first when the note does not start with one.
            let titled = blocks.iter().find(|(b, _)| !matches!(b, Block::Properties(_))).is_some_and(|(b, _)| matches!(b, Block::Heading(1, _)));
            if let Some(ticket) = ticket.filter(|_| !titled) {
                ticket_ui(ui, ticket, body);
            }
            let mut d = Draw {
                ticket: ticket.filter(|_| titled),
                theme: &theme,
                body,
                text,
                mark,
                marked: mark.and_then(|(byte, _)| block_at(&blocks, byte)),
                target: goto.and_then(|byte| block_at(&blocks, byte)),
                clicked: None,
                base,
            };
            blocks_ui(ui, blocks, &mut d);
            clicked = d.clicked.take();
            for (title, notes) in lists.iter().filter(|(_, notes)| !notes.is_empty()) {
                // A section of its own, drawn as a `##` heading of the note would be, in the window language.
                ui.add_space(body);
                let heading = parse(&format!("## {title}"));
                let mut h = Draw { mark: None, marked: None, target: None, clicked: None, ticket: None, theme: d.theme, body: d.body, text: d.text, base: d.base };
                blocks_ui(ui, heading, &mut h);
                ui.add_space(GAP * body);
                for (label, name) in notes {
                    ui.horizontal(|ui| {
                        ui.label("•");
                        note_link(ui, label, name);
                    });
                }
            }
        });
    });
    (area.inner_rect, clicked)
}

/// What drawing the blocks needs and gives back: the note, the find mark, the goto target and a ticked box.
struct Draw<'a> {
    theme: &'a CodeTheme,
    body: f32,
    text: &'a str,
    mark: Option<(usize, bool)>,
    /// Index of the block to tint and of the one to scroll to, among the blocks drawn.
    marked: Option<usize>,
    target: Option<usize>,
    clicked: Option<Click>,
    base: Option<&'a Path>,
    /// Shown under the first heading, then taken.
    ticket: Option<&'a Ticket>,
}

/// The state of the work a note is about, as at the top of a change ticket.
pub(super) struct Ticket {
    pub facts: crate::tasks::Facts,
    /// Ticked boxes of the note, and all of them.
    pub done: usize,
    pub total: usize,
}

impl Ticket {
    /// None for a note whose metadata names no kind.
    pub fn of(text: &str) -> Option<Self> {
        let facts = crate::tasks::Facts::of(&crate::metadata::properties(text));
        facts.kind.as_ref()?;
        let (done, total) = if facts.record { crate::markdown::task_count(text) } else { (0, 0) };
        Some(Self { facts, done, total })
    }
}

/// Kind and status, when it is due, priority, production and systems. Then how many steps are done.
/// A copy of the note leaves it out.
fn ticket_ui(ui: &mut egui::Ui, t: &Ticket, body: f32) {
    let (strong, weak, warn) = (ui.visuals().strong_text_color(), ui.visuals().weak_text_color(), ui.visuals().warn_fg_color);
    let loaded = has_bold(ui);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = body;
        // An item that does not fit goes to the next line as a whole.
        let show = |ui: &mut egui::Ui, text: egui::RichText| _ = ui.add(egui::Label::new(text).selectable(false).extend());
        if let Some(kind) = &t.facts.kind {
            show(ui, bold(egui::RichText::new(kind), loaded, false).color(strong));
        }
        if let Some(status) = &t.facts.status {
            show(ui, egui::RichText::new(status));
        }
        if let Some(due) = t.facts.due {
            let (when, color) = super::tasks::due_text(ui, due, super::now().date());
            let text = egui::RichText::new(when);
            let text = if let Some(color) = color { bold(text, loaded, false).color(color) } else { text };
            let day = due.format("%Y-%m-%d").to_string();
            ui.add(egui::Label::new(text).selectable(false).extend()).on_hover_text(crate::tr!("tasks-due-on", day = day));
        }
        // Normal is what every template says.
        if let Some(p) = t.facts.priority.as_deref().filter(|p| !p.eq_ignore_ascii_case("normal")) {
            show(ui, egui::RichText::new(crate::tr!("ticket-priority", value = p.to_string())));
        }
        if t.facts.production {
            let text = egui::RichText::new("Production").color(warn);
            let label = egui::Button::new(text).sense(egui::Sense::hover()).stroke(egui::Stroke::new(1.0, warn)).corner_radius(4.0);
            ui.add(label.fill(egui::Color32::TRANSPARENT).small().wrap_mode(egui::TextWrapMode::Extend));
        }
        if !t.facts.about.is_empty() {
            // The list of systems can be longer than the column.
            ui.add(egui::Label::new(egui::RichText::new(t.facts.about.join(", ")).color(weak)).selectable(false));
        }
    });
    if t.total > 0 {
        ui.horizontal_wrapped(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2((ui.available_width() * 0.4).min(14.0 * body), 6.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 3.0, ui.visuals().widgets.inactive.weak_bg_fill);
            let part = rect.width() * t.done as f32 / t.total as f32;
            ui.painter().rect_filled(rect.with_max_x(rect.left() + part), 3.0, ui.visuals().hyperlink_color);
            ui.add_space(body / 2.0);
            let text = crate::tr!("ticket-steps", done = t.done, n = t.total);
            ui.add(egui::Label::new(egui::RichText::new(text).color(weak)).selectable(false).extend());
        });
    }
    ui.add_space(GAP * body);
}

/// What a click in the preview asks the note for.
pub(super) enum Click {
    /// A task box, by the byte of its marker.
    Toggle(usize),
    /// Run these commands, and put their output after this byte: the end of their block.
    Run(String, usize),
}

/// Languages of the code blocks that the Run button runs, in the shell of this system.
fn runnable(lang: &str) -> bool {
    if cfg!(windows) {
        matches!(lang, "cmd" | "bat" | "batch")
    } else {
        matches!(lang, "bash" | "sh" | "shell" | "zsh" | "console" | "shell-session" | "terminal")
    }
}

/// Draws blocks one under the other, with the gaps between them.
fn blocks_ui(ui: &mut egui::Ui, blocks: Vec<(Block, std::ops::Range<usize>)>, d: &mut Draw<'_>) {
    let body = d.body;
    // Items of one list sit close; the gap of a block comes after the list.
    let item = |b: Option<&(Block, std::ops::Range<usize>)>| matches!(b, Some((Block::Item { .. }, _)));
    let in_list: Vec<bool> = (0..blocks.len()).map(|i| item(blocks.get(i)) && item(blocks.get(i + 1))).collect();
    let base = d.base;
    for (i, (block, range)) in blocks.into_iter().enumerate() {
        let top = ui.cursor().top();
        match block {
            Block::Heading(level, spans) => {
                if i > 0 {
                    // More room above a section than below it, so the heading belongs to its text.
                    ui.add_space((if level <= 2 { 1.6 } else { 1.0 } - GAP) * body);
                }
                inline(ui, &spans, Some(heading_size(level, body)), base);
                // Only the title has a line: size and room are enough for the others.
                if level == 1 {
                    let y = ui.min_rect().bottom() + 2.0;
                    ui.painter().hline(ui.max_rect().x_range(), y, ui.visuals().widgets.noninteractive.bg_stroke);
                    ui.add_space(4.0);
                }
                if let Some(ticket) = d.ticket.take() {
                    ui.add_space(GAP * body);
                    ticket_ui(ui, ticket, body);
                }
            }
            Block::Paragraph(spans) => inline(ui, &spans, None, base),
            Block::Item { depth, marker, task, spans } => {
                // The marker sits right-aligned in a gutter, so the text of every item starts at one x,
                // and wrapped lines go back to that x, not under the marker.
                let gutter = LIST_GUTTER * body;
                ui.horizontal_top(|ui| {
                    ui.add_space(gutter * depth as f32);
                    let size = egui::vec2(gutter, ui.spacing().interact_size.y);
                    ui.allocate_ui_with_layout(size, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.set_min_size(size);
                        // Later text of an item has no marker and lines up with its first line.
                        if let Some(task) = task {
                            let mut done = task.done;
                            let tip = if done { crate::tr!("preview-undone") } else { crate::tr!("preview-done") };
                            let check = egui::Checkbox::without_text(&mut done);
                            if ui.add(check).on_hover_text(tip).clicked() {
                                d.clicked = Some(Click::Toggle(task.at));
                            }
                        } else if !marker.is_empty() {
                            let mut job = egui::text::LayoutJob::default();
                            egui::RichText::new(marker).append_to(&mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
                            row_label(ui, job, 0.0);
                        }
                    });
                    ui.vertical(|ui| inline(ui, &spans, None, base));
                });
            }
            Block::Quote(spans) => {
                // A bar on the left, then the text 12 px right of it.
                let shown = ui.horizontal(|ui| {
                    ui.add_space(QUOTE_INDENT);
                    ui.vertical(|ui| inline(ui, &spans, None, base));
                });
                let r = shown.response.rect;
                let bar = egui::Rect::from_min_size(r.min, egui::vec2(3.0, r.height()));
                ui.painter().rect_filled(bar, 1.0, ui.visuals().weak_text_color());
            }
            Block::Code { lang, text } => {
                let diagram = lang.eq_ignore_ascii_case("mermaid").then(|| super::diagrams::shown(ui.ctx(), &text));
                if let Some(super::diagrams::Shown::Failed(reason)) = &diagram {
                    ui.colored_label(ui.visuals().error_fg_color, crate::tr!("preview-diagram-error", reason = reason.as_str()));
                }
                // A drawn diagram sits on white in both themes, as its colours are made for a light page.
                let ready = matches!(diagram, Some(super::diagrams::Shown::Ready(..)));
                let fill = if ready { egui::Color32::WHITE } else { ui.visuals().faint_bg_color };
                let font = egui::TextStyle::Button.resolve(ui.style());
                let width = |ui: &egui::Ui, text: &str| {
                    let galley = ui.painter().layout_no_wrap(text.to_string(), font.clone(), egui::Color32::PLACEHOLDER);
                    galley.size().x + 2.0 * ui.spacing().button_padding.x + 4.0
                };
                let run_text = format!("{} {}", egui_phosphor::regular::TERMINAL_WINDOW, crate::tr!("preview-run"));
                let runs = d.base.is_some() && runnable(&lang);
                // The buttons get a line of their own when the first line of the code would reach them.
                let code = ui.painter().layout_no_wrap(text.lines().next().unwrap_or_default().into(), egui::TextStyle::Monospace.resolve(ui.style()), egui::Color32::PLACEHOLDER);
                let buttons = width(ui, &crate::tr!("preview-copy")) + if runs { width(ui, &run_text) + RUN_GAP } else { 0.0 };
                let covered = !ready && code.size().x + buttons + 24.0 > ui.available_width();
                let frame = egui::Frame::new()
                    .fill(fill)
                    .corner_radius(6.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if covered {
                            ui.add_space(ui.spacing().interact_size.y);
                        }
                        match &diagram {
                            Some(super::diagrams::Shown::Ready(texture, size)) => diagram_ui(ui, texture, *size),
                            _ => {
                                code_view_ui(ui, d.theme, &text, &lang);
                            }
                        }
                    });
                // A button in the top right corner copies the code as it is, ready to paste in a shell.
                let (word, high) = (crate::tr!("preview-copy"), ui.spacing().interact_size.y + 2.0);
                let right = frame.response.rect.right_top() + egui::vec2(-4.0, 4.0);
                let at = egui::Rect::from_min_size(right - egui::vec2(width(ui, &word), 0.0), egui::vec2(width(ui, &word), high));
                let copy = crate::markdown::code_to_copy(&lang, &text);
                let tip = if copy == text { crate::tr!("preview-copy-block") } else { crate::tr!("preview-copy-commands") };
                if ui.place(at, egui::Button::new(word)).on_hover_text(tip).clicked() {
                    ui.ctx().copy_text(copy.clone());
                }
                // Notes, not the help, get a Run button for shell blocks. It has an icon and stands apart from Copy,
                // as a slip between the two would matter.
                if runs {
                    let word = crate::tr!("preview-run");
                    let size = egui::vec2(width(ui, &run_text), high);
                    let left = egui::Rect::from_min_size(at.min - egui::vec2(size.x + RUN_GAP, 0.0), size);
                    let run = ui.place(left, egui::Button::new(run_text));
                    run.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &word));
                    if run.on_hover_text(crate::tr!("preview-run-hover")).clicked() {
                        d.clicked = Some(Click::Run(copy, range.end));
                    }
                }
            }
            Block::Table(rows) => table(ui, &rows, i, base),
            Block::Rule => {
                ui.separator();
            }
            // A tinted box with a bar on the left, its title in upper case, then its own blocks.
            Block::Admonition { kind, title, depth, body: inner } => {
                let (bar, fill, title_color) = super::theme::admonition(&kind, ui.visuals().dark_mode);
                ui.horizontal_top(|ui| {
                    ui.add_space(LIST_GUTTER * body * depth as f32);
                    let margin = egui::Margin { left: (BAR + 10.0) as i8, right: 10, top: 8, bottom: 4 };
                    let frame = egui::Frame::new().fill(fill).corner_radius(3.0).inner_margin(margin).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.vertical(|ui| {
                            if let Some(title) = title {
                                ui.label(bold(egui::RichText::new(title.to_uppercase()), has_bold(ui), false).color(title_color));
                            }
                            let mut nested = Draw { theme: d.theme, body, text: d.text, mark: None, marked: None, target: None, clicked: None, base, ticket: None };
                            blocks_ui(ui, inner, &mut nested);
                            if d.clicked.is_none() {
                                d.clicked = nested.clicked;
                            }
                        });
                    });
                    let r = frame.response.rect;
                    ui.painter().rect_filled(egui::Rect::from_min_size(r.min, egui::vec2(BAR, r.height())), 0.0, bar);
                });
            }
            // The front matter shows in the metadata pane, not in the note.
            Block::Properties(_) => continue,
        }
        if d.target == Some(i) {
            let rect = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.min_rect().bottom());
            ui.scroll_to_rect(rect, Some(egui::Align::Min));
        }
        if d.marked == Some(i) {
            let rect = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.min_rect().bottom());
            ui.painter().rect_filled(rect, 2.0, super::find::mark_color(ui, false));
            if let Some((byte, true)) = d.mark {
                // Long blocks, such as logs, need the line too. Wrapped lines make it approximate.
                let before = d.text[range.start.min(byte)..byte].matches('\n').count() as f32;
                let lines = d.text[range].trim_end().matches('\n').count() as f32 + 1.0;
                let y = egui::lerp(rect.y_range(), (before + 0.5) / lines);
                let line = egui::Rect::from_x_y_ranges(rect.x_range(), y..=y);
                ui.scroll_to_rect(line.expand2(egui::vec2(0.0, body / 2.0)), Some(egui::Align::Center));
            }
        }
        ui.add_space(if in_list[i] { ITEM_GAP } else { GAP } * body);
    }
}

/// A grid with a bold header row. A wide table scrolls sideways instead of squeezing the note.
fn table(ui: &mut egui::Ui, rows: &[Vec<Vec<Span>>], n: usize, base: Option<&Path>) {
    let header = |cell: &Vec<Span>| cell.iter().map(|s| Span { strong: true, ..s.clone() }).collect::<Vec<_>>();
    egui::ScrollArea::horizontal().id_salt(("table", n)).show(ui, |ui| {
        let (head, stripe) = (ui.visuals().widgets.inactive.weak_bg_fill, ui.visuals().faint_bg_color);
        let color = move |row: usize, _: &egui::Style| match row {
            0 => Some(head),
            r if r % 2 == 0 => Some(stripe),
            _ => None,
        };
        let frame = egui::Frame::new().stroke(ui.visuals().widgets.noninteractive.bg_stroke).corner_radius(4.0).inner_margin(1.0);
        frame.show(ui, |ui| {
            egui::Grid::new(("table-grid", n)).spacing([0.0, 0.0]).with_row_color(color).show(ui, |ui| {
                for (r, row) in rows.iter().enumerate() {
                    for cell in row {
                        let spans = if r == 0 { header(cell) } else { cell.clone() };
                        // Vertical padding is inside the text row, so rows copy as consecutive lines; 1 px keeps them apart.
                        let margin = egui::Margin::symmetric(CELL_PADDING as i8, 1);
                        egui::Frame::new().inner_margin(margin).show(ui, |ui| ui.horizontal_top(|ui| spans_ui(ui, &spans, None, base, 2.0 * CELL_PADDING - 2.0)));
                    }
                    ui.end_row();
                }
            });
        });
    });
}

/// Size of a heading's text: relative to body text, so it follows the font size.
fn heading_size(level: u8, body: f32) -> f32 {
    body * match level {
        1 => 2.0,
        2 => 1.6,
        3 => 1.3,
        4 => 1.15,
        _ => 1.05,
    }
}

fn inline(ui: &mut egui::Ui, spans: &[Span], size: Option<f32>, base: Option<&Path>) {
    ui.horizontal_wrapped(|ui| spans_ui(ui, spans, size, base, 0.0));
}

/// True when syspad's bold families are loaded; egui panics on a family it does not have.
fn has_bold(ui: &egui::Ui) -> bool {
    ui.ctx().fonts(|f| f.families().contains(&crate::fonts::bold_family(false)))
}

/// Strong text: the strong colour, and the bold face when it is loaded.
fn bold(t: egui::RichText, loaded: bool, mono: bool) -> egui::RichText {
    let t = t.strong();
    if loaded { t.family(crate::fonts::bold_family(mono)) } else { t }
}

/// The local file an image link points to, if it is there. Web addresses are not loaded.
pub(super) fn image_file(base: &Path, url: &str) -> Option<PathBuf> {
    if url.contains("://") || url.starts_with("data:") {
        return None;
    }
    let path = Path::new(url);
    let file = if path.is_absolute() { path.to_path_buf() } else { base.join(path) };
    file.is_file().then_some(file)
}

/// URI of a file for egui's file loader.
fn file_uri(file: &Path) -> String {
    if cfg!(windows) { format!("file:///{}", file.display()) } else { format!("file://{}", file.display()) }
}

/// Drops a picture egui keeps when its file changed since it was read, so the new one shows.
fn forget_if_changed(ctx: &egui::Context, uri: &str, file: &Path) {
    let id = egui::Id::unique("preview-image-times");
    let modified = std::fs::metadata(file).and_then(|m| m.modified()).ok();
    let changed = ctx.data_mut(|d| {
        let times = d.get_temp_mut_or_default::<std::collections::HashMap<String, Option<std::time::SystemTime>>>(id);
        times.insert(uri.to_string(), modified).is_some_and(|old| old != modified)
    });
    if changed {
        ctx.forget_image(uri);
    }
}

/// Draws an image file, never wider than the column. A click opens it, like its link.
fn image_ui(ui: &mut egui::Ui, file: &Path, span: &Span) {
    let width = ui.max_rect().width();
    let alt = if span.text.is_empty() { file.file_name().unwrap_or_default().to_string_lossy().into_owned() } else { span.text.clone() };
    let uri = file_uri(file);
    forget_if_changed(ui.ctx(), &uri, file);
    let image = egui::Image::new(uri).fit_to_original_size(1.0).max_width(width).max_height(width * 1.5);
    // Sized here: in a wrapped row egui would squeeze it to the height of the row.
    let size = image.load_and_calc_size(ui, egui::vec2(width, width * 1.5)).unwrap_or(egui::Vec2::splat(24.0));
    // Its own row, so the text around it does not sit at its bottom.
    ui.end_row();
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    image.paint_at(ui, rect);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &alt));
    let resp = resp.on_hover_text(&alt);
    ui.end_row();
    if resp.clicked()
        && let Some(opened) = span.link.as_deref().and_then(linked_file)
    {
        ui.ctx().data_mut(|d| d.insert_temp(attachment_click_id(), opened));
    }
}

/// Draws a diagram picture, never wider than the column and never larger than drawn.
fn diagram_ui(ui: &mut egui::Ui, texture: &egui::TextureHandle, size: egui::Vec2) {
    let width = ui.available_width().min(size.x).max(1.0);
    let fitted = egui::vec2(width, size.y * width / size.x.max(1.0));
    let (rect, resp) = ui.allocate_exact_size(fitted, egui::Sense::hover());
    egui::Image::from_texture(texture).paint_at(ui, rect);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, crate::tr!("preview-diagram")));
}

/// Draws the spans of one block. Text between pictures is one selectable label,
/// so a copy gives exactly the selected characters, with no guessed spaces or line breaks.
/// `pad` is extra height for the first row, such as the padding of a table cell.
fn spans_ui(ui: &mut egui::Ui, spans: &[Span], size: Option<f32>, base: Option<&Path>, pad: f32) {
    ui.spacing_mut().item_spacing.x = 0.0;
    let loaded = has_bold(ui);
    let mut run: Vec<&Span> = Vec::new();
    for (i, span) in spans.iter().enumerate() {
        if span.image {
            // An alt text in several spans, such as one with a bold word, is one image.
            let same = i > 0 && spans[i - 1].image && spans[i - 1].link == span.link;
            let file = base.zip(span.link.as_deref()).and_then(|(b, url)| image_file(b, url));
            if let Some(file) = file {
                text_run(ui, &std::mem::take(&mut run), size, loaded, pad);
                if !same {
                    image_ui(ui, &file, span);
                }
                continue;
            }
        }
        run.push(span);
    }
    text_run(ui, &run, size, loaded, pad);
}

/// Styled text of one span.
fn rich(ui: &egui::Ui, span: &Span, size: Option<f32>, loaded: bool) -> egui::RichText {
    let mut t = egui::RichText::new(&span.text);
    if let Some(size) = size {
        t = t.size(size);
    }
    if size.is_some() || span.strong {
        t = bold(t, loaded, span.code);
    }
    if span.italic {
        t = t.italics();
    }
    if span.code {
        t = t.code();
    }
    if span.strike {
        t = t.strikethrough();
    }
    if span.link.is_some() {
        t = t.color(ui.visuals().hyperlink_color);
    }
    t
}

/// Draws spans as one selectable label. Links get click areas on top of their text.
fn text_run(ui: &mut egui::Ui, spans: &[&Span], size: Option<f32>, loaded: bool, pad: f32) {
    if spans.is_empty() {
        return;
    }
    let style = ui.style().clone();
    let mut job = egui::text::LayoutJob::default();
    let mut links = Vec::new();
    let mut at = 0;
    for span in spans {
        let n = span.text.chars().count();
        if let Some(url) = &span.link {
            links.push((at..at + n, span.text.as_str(), url.as_str()));
        }
        at += n;
        rich(ui, span, size, loaded).append_to(&mut job, &style, egui::FontSelection::Default, egui::Align::Center);
    }
    let (label, galley) = row_label(ui, job, pad);
    let origin = label.rect.min.to_vec2();
    for (n, (chars, text, url)) in links.into_iter().enumerate() {
        for (k, rect) in char_rects(&galley, chars).into_iter().enumerate() {
            let resp = ui.interact(rect.translate(origin), label.id.with((n, k)), egui::Sense::click());
            // Only the first piece of a wrapped link is announced, so it is one link.
            if k == 0 {
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, text));
            }
            link_clicked(ui, &resp, url);
            if resp.hovered() {
                let y = resp.rect.bottom() - 1.0;
                ui.painter().hline(resp.rect.x_range(), y, egui::Stroke::new(1.0, ui.visuals().hyperlink_color));
            }
        }
    }
}

/// A selectable label at least as tall as a row, plus `pad`. Returns it and its galley.
/// egui puts a blank line in a copy when labels are more than half a row apart,
/// so rows of one list or table, drawn this tall, copy as consecutive lines.
fn row_label(ui: &mut egui::Ui, mut job: egui::text::LayoutJob, pad: f32) -> (egui::Response, Arc<egui::Galley>) {
    job.first_row_min_height = ui.spacing().interact_size.y + pad;
    let galley = egui::WidgetText::from(job).into_galley(ui, None, ui.available_width(), egui::FontSelection::Default);
    (ui.add(egui::Label::new(galley.clone())), galley)
}

/// Rects of these characters in the galley, one per row they cover.
fn char_rects(galley: &egui::Galley, chars: std::ops::Range<usize>) -> Vec<egui::Rect> {
    let mut rects = Vec::new();
    let mut at = 0;
    for placed in &galley.rows {
        let mut rect = egui::Rect::NOTHING;
        for glyph in &placed.row.glyphs {
            if chars.contains(&at) {
                rect = rect.union(glyph.logical_rect().translate(placed.pos.to_vec2()));
            }
            at += 1;
        }
        // The newline that ends a row is a character with no glyph.
        if placed.ends_with_newline {
            at += 1;
        }
        if rect.is_positive() {
            rects.push(rect);
        }
    }
    rects
}

/// Hover text, pointer and click of a link: a file, another note or a web address.
fn link_clicked(ui: &egui::Ui, resp: &egui::Response, url: &str) {
    let resp = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    if let Some(file) = linked_file(url) {
        if resp.on_hover_text(url).clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(attachment_click_id(), file));
        }
    } else if let Some(name) = crate::links::note_target(url) {
        if resp.on_hover_text(crate::tr!("preview-open", name = name.to_string())).clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(note_click_id(), name.to_string()));
        }
    } else {
        let resp = resp.on_hover_text(url);
        if resp.clicked() || resp.middle_clicked() {
            let new_tab = resp.middle_clicked() || ui.input(|i| i.modifiers.any());
            ui.ctx().open_url(egui::OpenUrl { url: url.to_string(), new_tab });
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn labels(h: &egui_kittest::Harness<'_>) -> Vec<String> {
        h.query_all_by_role(egui::accesskit::Role::Label)
            .filter_map(|n| n.accesskit_node().value().or(n.accesskit_node().label()).map(|s| s.to_string()))
            .collect()
    }



    /// Rect of the first label that starts with `start`.
    fn label_rect(h: &egui_kittest::Harness<'_>, start: &str) -> egui::Rect {
        h.query_all_by_role(egui::accesskit::Role::Label)
            .find(|n| n.accesskit_node().value().or(n.accesskit_node().label()).is_some_and(|s| s.starts_with(start)))
            .unwrap_or_else(|| panic!("no label starting with {start:?}"))
            .rect()
    }

    /// Shows `text` in a preview of this width. Returns the harness, the body text height and the preview's rect.
    fn shown(text: &str, width: f32) -> (egui_kittest::Harness<'static>, f32, egui::Rect) {
        let text = text.to_string();
        let out = std::rc::Rc::new(std::cell::Cell::new((0.0, egui::Rect::NOTHING)));
        let keep = out.clone();
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(width, 900.0)).build_ui(move |ui| {
            let body = ui.text_style_height(&egui::TextStyle::Body);
            let (rect, _) = super::show(ui, &text, 1, None, None, None, &[], None);
            keep.set((body, rect));
        });
        h.run();
        let (body, rect) = out.get();
        (h, body, rect)
    }

    const LONG: &str = "Patch the web servers one at a time, drain each node from the load balancer first, check the health endpoint, then put it back and wait five minutes before the next one so the cache warms up again.";

    #[test]
    fn wide_preview_centres_a_column() {
        let (h, body, area) = shown(&format!("{LONG} {LONG}\n"), 1600.0);
        let p = label_rect(&h, "Patch the web");
        assert!(p.width() <= 46.0 * body + 1.0, "paragraph {} wide, column {}", p.width(), 46.0 * body);
        let (left, right) = (p.left() - area.left(), area.right() - p.right());
        assert!((left - right).abs() <= 16.0, "column not centred: {left} left, {right} right");
    }

    #[test]
    fn narrow_preview_uses_full_width() {
        let (h, _, area) = shown(&format!("{LONG} {LONG}\n"), 400.0);
        let p = label_rect(&h, "Patch the web");
        assert!(p.width() >= area.width() - 24.0, "paragraph {} wide in {}", p.width(), area.width());
    }

    #[test]
    fn blocks_have_room_between_them() {
        let (h, body, _) = shown("First paragraph.\n\nSecond paragraph.\n", 700.0);
        let (a, b) = (label_rect(&h, "First"), label_rect(&h, "Second"));
        assert!(b.top() - a.bottom() >= 0.6 * body, "gap {} for body {body}", b.top() - a.bottom());
    }

    /// Horizontal lines painted between these heights.
    fn lines_between(h: &egui_kittest::Harness<'_>, top: f32, bottom: f32) -> usize {
        h.output()
            .shapes
            .iter()
            .filter(|c| match &c.shape {
                egui::Shape::LineSegment { points, .. } => points[0].y == points[1].y && points[0].x != points[1].x && (top..=bottom).contains(&points[0].y),
                _ => false,
            })
            .count()
    }

    #[test]
    fn headings_step_down_in_size() {
        let (h, body, _) = shown("Intro.\n\n# Alpha\n\n## Bravo\n\n### Charlie\n\n#### Delta\n", 700.0);
        let rects: Vec<_> = ["Intro.", "Alpha", "Bravo", "Charlie", "Delta"].into_iter().map(|t| label_rect(&h, t)).collect();
        for pair in rects[1..].windows(2) {
            assert!(pair[0].height() > pair[1].height(), "{:?} is not taller than {:?}", pair[0], pair[1]);
        }
        for (level, want) in [(1, 20.0), (2, 16.0), (3, 13.0), (4, 11.5), (5, 10.5)] {
            assert_eq!(super::heading_size(level, 10.0), want, "H{level}");
        }
        // H5 is smaller than H4 and larger than body text; rows of 20 px hide this in the label sizes.
        assert!(super::heading_size(5, 10.0) < super::heading_size(4, 10.0) && super::heading_size(5, 10.0) > 10.0);
        for pair in rects.windows(2) {
            assert!(pair[1].top() - pair[0].bottom() >= body, "only {} above a heading", pair[1].top() - pair[0].bottom());
        }
    }

    #[test]
    fn rule_under_the_title_only() {
        let (h, _, _) = shown("# Alpha\n\n## Bravo\n\n### Charlie\n\nText.\n", 700.0);
        let r: Vec<_> = ["Alpha", "Bravo", "Charlie", "Text."].into_iter().map(|t| label_rect(&h, t)).collect();
        assert_eq!(lines_between(&h, r[0].bottom(), r[1].top()), 1, "no line under H1");
        assert_eq!(lines_between(&h, r[1].bottom(), r[2].top()), 0, "a line under H2");
        assert_eq!(lines_between(&h, r[2].bottom(), r[3].top()), 0, "a line under H3");
    }

    /// Filled rects that hold this rect, as (rect, fill, corner radius).
    fn boxes_around(h: &egui_kittest::Harness<'_>, inner: egui::Rect) -> Vec<(egui::Rect, egui::Color32, f32)> {
        h.output()
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.fill != egui::Color32::TRANSPARENT && r.rect.contains_rect(inner) => {
                    Some((r.rect, r.fill, r.corner_radius.nw as f32))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn code_block_keeps_its_copy_button() {
        let (h, _, _) = shown("```console\nline 1\nline 2\n```\n", 700.0);
        let code = label_rect(&h, "line 1");
        let faint = h.ctx.global_style().visuals.faint_bg_color;
        let frame = boxes_around(&h, code).into_iter().find(|b| b.1 == faint).expect("no code background");
        assert!(frame.2 >= 6.0, "corner radius {}", frame.2);
        assert!(code.left() - frame.0.left() >= 8.0, "padding {}", code.left() - frame.0.left());
        let copy = h.get_by_label("Copy").rect();
        assert!(frame.0.contains_rect(copy) && copy.right() > frame.0.center().x && copy.top() - frame.0.top() < 8.0, "Copy at {copy:?} in {:?}", frame.0);
    }

    #[test]
    fn quote_text_is_indented() {
        let (h, _, _) = shown("Text.\n\n> Quoted words.\n", 700.0);
        let (text, quote) = (label_rect(&h, "Text."), label_rect(&h, "Quoted"));
        assert!(quote.left() - text.left() >= 12.0, "quote at {}, text at {}", quote.left(), text.left());
        let bar = h.output().shapes.iter().any(|c| match &c.shape {
            egui::Shape::Rect(r) => r.rect.width() <= 3.5 && r.rect.right() <= quote.left() && r.rect.y_range().contains(quote.center().y),
            _ => false,
        });
        assert!(bar, "no bar left of the quote");
    }

    #[test]
    fn table_cells_have_padding() {
        let (h, _, _) = shown("| Host | Role |\n|---|---|\n| web01 | proxy |\n", 700.0);
        let (host, role, web) = (label_rect(&h, "Host"), label_rect(&h, "Role"), label_rect(&h, "web01"));
        assert!(role.left() - host.right() >= 12.0, "cells {} apart", role.left() - host.right());
        let fill = h.ctx.global_style().visuals.widgets.inactive.weak_bg_fill;
        let header = boxes_around(&h, host).into_iter().find(|b| b.1 == fill).expect("no header fill");
        assert!(host.left() - header.0.left() >= 6.0, "header padding {}", host.left() - header.0.left());
        assert!(!header.0.contains_rect(web), "the header fill covers a body row");
    }

    #[test]
    fn items_of_a_list_sit_close() {
        let (h, body, _) = shown("- one\n- two\n\nAfter.\n", 700.0);
        let (one, two, after) = (label_rect(&h, "one"), label_rect(&h, "two"), label_rect(&h, "After."));
        // Measured top to top: a label is as tall as its text, a list row may be taller.
        let (item, next) = (two.top() - one.top(), after.top() - two.top());
        assert!(item < 2.0 * body, "items {item} apart");
        assert!(next - item >= 0.3 * body, "only {next} after the list, {item} between items");
    }

    #[test]
    fn list_text_lines_up() {
        let (h, _, _) = shown("9. nine\n10. ten\n\n- bullet\n- [ ] task\n", 700.0);
        let x = |t: &str| label_rect(&h, t).left();
        assert_eq!(x("nine"), x("ten"), "numbered items");
        assert_eq!(x("bullet"), x("task"), "bullet and task");
        assert!(label_rect(&h, "10.").right() >= label_rect(&h, "9.").right() - 0.5, "numbers are not right-aligned");
    }

    #[test]
    fn wrapped_item_lines_up_with_its_text() {
        let (h, body, _) = shown(&format!("- short\n- {LONG}\n"), 700.0);
        let (short, long) = (label_rect(&h, "short"), label_rect(&h, "Patch the web"));
        assert!(long.height() > 2.0 * body, "the item did not wrap: {long:?}");
        assert_eq!(long.left(), short.left(), "wrapped lines start at {} instead of {}", long.left(), short.left());
    }

    #[test]
    fn front_matter_is_not_in_the_body() {
        let (h, _, _) = shown("---\nAuthor: Tomás\nStatus: Completed\n---\n# Title\n", 700.0);
        label_rect(&h, "Title");
        let all = labels(&h);
        assert!(!all.iter().any(|l| l.contains("Completed") || l.contains("Tomás") || l.contains("Note's metadata")), "{all:?}");
    }

    /// The copy button of a code block must not pull the next block up over the code.
    #[test]
    fn text_after_a_long_code_block_starts_below_it() {
        let lines: String = (1..=12).map(|n| format!("line {n}\n")).collect();
        let text = format!("```console\n{lines}```\n\nAfter the block.\n");
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(700.0, 900.0)).build_ui(move |ui| {
            super::show(ui, &text, 1, None, None, None, &[], None);
        });
        h.run();
        let rect = |start: &str| {
            h.query_all_by_role(egui::accesskit::Role::Label)
                .find(|n| n.accesskit_node().value().or(n.accesskit_node().label()).is_some_and(|s| s.starts_with(start)))
                .unwrap_or_else(|| panic!("no label starting with {start:?}"))
                .rect()
        };
        let code = rect("line 1");
        let after = rect("After the block.");
        assert!(after.min.y >= code.max.y, "paragraph at {after:?} overlaps code block at {code:?}");
    }

    #[test]
    fn admonition_box_has_bar_and_title() {
        let (h, _, _) = shown("Text.\n\n!!! warning\n    Back up first.\n", 700.0);
        let (title, body) = (label_rect(&h, "WARNING"), label_rect(&h, "Back up first."));
        assert!(title.bottom() <= body.top(), "title {title:?} not above body {body:?}");
        // A tinted box around the body, with a 4 px bar at its left edge.
        let dark = h.ctx.global_style().visuals.dark_mode;
        let (bar_color, tint, _) = crate::ui::theme::admonition("warning", dark);
        let boxes = boxes_around(&h, body);
        let frame = boxes.iter().find(|(_, fill, _)| *fill == tint).unwrap_or_else(|| panic!("no tinted box: {boxes:?}")).0;
        assert!(frame.contains_rect(title), "title outside the box");
        let bar = h.output().shapes.iter().any(|c| match &c.shape {
            egui::Shape::Rect(r) => (r.rect.width() - 4.0).abs() < 0.5 && (r.rect.left() - frame.left()).abs() < 0.5 && r.fill == bar_color,
            _ => false,
        });
        assert!(bar, "no 4 px bar at the left of {frame:?}");
    }

    #[test]
    fn preview_draws_admonition_body_inside() {
        let (h, _, _) = shown("!!! note\n    - one\n\n    ```sh\n    df -h\n    ```\n\nAfter.\n", 700.0);
        let tint = crate::ui::theme::admonition("note", h.ctx.global_style().visuals.dark_mode).1;
        let one = label_rect(&h, "one");
        let frame = boxes_around(&h, one).into_iter().find(|(_, fill, _)| *fill == tint).expect("no note box").0;
        assert!(frame.contains_rect(label_rect(&h, "df -h")), "code outside the box");
        assert!(label_rect(&h, "After.").top() >= frame.bottom(), "text after the box is inside it");
    }

    /// Like `shown`, with syspad's fonts loaded, as in the window.
    fn shown_with_fonts(text: &str) -> egui_kittest::Harness<'static> {
        let text = text.to_string();
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(700.0, 900.0)).build_ui(move |ui| {
            if ui.ctx().fonts(|f| f.families().contains(&crate::fonts::editor_family(false))) {
                crate::fonts::editor_style(ui.style_mut(), 14.0);
            }
            super::show(ui, &text, 1, None, None, None, &[], None);
        });
        h.ctx.set_fonts(crate::fonts::definitions(None, None));
        h.run();
        h
    }

    /// Font family of the drawn text section that is exactly `text`.
    fn family_of(h: &egui_kittest::Harness<'_>, text: &str) -> egui::FontFamily {
        h.output()
            .shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) => t.galley.job.sections.iter().find_map(|s| {
                    (t.galley.job.text[s.byte_range.start.0..s.byte_range.end.0] == *text).then(|| s.format.font_id.family.clone())
                }),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no text {text:?}"))
    }

    /// Shows `text` with images found in `base`, and runs until the image loaders are done.
    fn shown_in(text: &str, base: &std::path::Path) -> egui_kittest::Harness<'static> {
        let (text, base) = (text.to_string(), base.to_path_buf());
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(700.0, 900.0)).build_ui(move |ui| {
            super::show(ui, &text, 1, None, None, Some(&base), &[], None);
        });
        for _ in 0..20 {
            h.run();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        h
    }

    fn image_rects(h: &egui_kittest::Harness<'_>) -> Vec<egui::Rect> {
        h.query_all_by_role(egui::accesskit::Role::Image).map(|n| n.rect()).collect()
    }

    const FLOWCHART: &str = "Steps:\n\n```mermaid\nflowchart TD\n  A[Start] --> B{Ready?}\n  B -- Yes --> C[Go]\n```\n\nAfter.\n";

    /// Shows `text` in a preview `width` wide, and runs until its diagrams are drawn.
    fn shown_drawn(text: &str, width: f32) -> egui_kittest::Harness<'static> {
        let text = text.to_string();
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(width, 900.0)).build_ui(move |ui| {
            super::show(ui, &text, 1, None, None, None, &[], None);
        });
        for _ in 0..100 {
            h.run();
            if !image_rects(&h).is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        h
    }

    fn has_label(h: &egui_kittest::Harness<'_>, start: &str) -> bool {
        h.query_all_by_role(egui::accesskit::Role::Label)
            .any(|n| n.accesskit_node().value().or(n.accesskit_node().label()).is_some_and(|s| s.starts_with(start)))
    }

    /// Shows `text` and runs for a second, so every diagram worker is done.
    fn shown_settled(text: &str, width: f32, dark: bool) -> egui_kittest::Harness<'static> {
        let text = text.to_string();
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(width, 900.0)).build_ui(move |ui| {
            super::show(ui, &text, 1, None, None, None, &[], None);
        });
        if dark {
            h.ctx.set_theme(egui::Theme::Dark);
        }
        for _ in 0..50 {
            h.run();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        h
    }

    #[test]
    fn other_diagram_types_are_drawn() {
        let text = "```mermaid\nsequenceDiagram\n  Alice->>Bob: Hello\n```\n\n```mermaid\nclassDiagram\n  Animal <|-- Duck\n```\n\n\
            ```mermaid\nstateDiagram-v2\n  [*] --> Still\n```\n\n```mermaid\npie title Pets\n  \"Dogs\" : 3\n  \"Cats\" : 1\n```\n";
        assert_eq!(image_rects(&shown_settled(text, 700.0, false)).len(), 4);
    }

    #[test]
    fn wide_diagram_fits_the_column() {
        let text = "```mermaid\nflowchart LR\n  A[First step] --> B[Second step] --> C[Third step] --> D[Fourth step] --> E[Fifth step] --> F[Sixth step]\n```\n";
        let h = shown_settled(text, 400.0, false);
        let image = image_rects(&h)[0];
        assert!(image.width() <= 400.0 - 16.0 && image.width() >= 300.0, "{image:?}");
        let wide = shown_settled(text, 3000.0, false);
        let full = image_rects(&wide)[0];
        let (ratio, fitted) = (full.width() / full.height(), image.width() / image.height());
        assert!((ratio - fitted).abs() / ratio < 0.03, "proportions {ratio} {fitted}");
    }

    #[test]
    fn small_diagram_keeps_its_size() {
        let h = shown_settled("```mermaid\nflowchart TD\n  A[One]\n```\n", 1600.0, false);
        let image = image_rects(&h)[0];
        assert!(image.width() < 200.0, "{image:?}");
    }

    #[test]
    fn diagram_copy_gives_the_source() {
        let mut h = shown_settled(FLOWCHART, 700.0, false);
        assert_eq!(image_rects(&h).len(), 1);
        h.get_by_label("Copy").click();
        h.step();
        let copied: Vec<_> = h
            .output()
            .platform_output
            .commands
            .iter()
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(copied, ["flowchart TD\n  A[Start] --> B{Ready?}\n  B -- Yes --> C[Go]"]);
    }

    #[test]
    fn diagram_stays_light_in_dark_theme() {
        for dark in [false, true] {
            let h = shown_settled(FLOWCHART, 700.0, dark);
            let image = image_rects(&h)[0];
            let card = boxes_around(&h, image).into_iter().find(|b| b.1 == egui::Color32::WHITE);
            assert!(card.is_some(), "no white card, dark {dark}");
        }
    }

    #[test]
    fn broken_diagram_shows_its_source_and_why() {
        let h = shown_settled("```mermaid\nflowchart TD\n  A -->\n```\n\nAfter.\n", 700.0, false);
        assert!(image_rects(&h).is_empty());
        let (why, code) = (label_rect(&h, "Cannot draw this diagram: "), label_rect(&h, "flowchart TD"));
        assert!(why.bottom() <= code.top(), "{why:?} {code:?}");
        label_rect(&h, "After.");
    }

    #[test]
    fn unknown_diagram_type_falls_back() {
        let h = shown_settled("```mermaid\nnoSuchDiagram\n  A --> B\n```\n\nAfter.\n", 700.0, false);
        label_rect(&h, "Cannot draw this diagram: ");
        label_rect(&h, "noSuchDiagram");
        label_rect(&h, "After.");
    }

    #[test]
    fn spanish_broken_diagram() {
        crate::i18n::set_current(std::rc::Rc::new(crate::i18n::Texts::new(crate::i18n::Lang::Es).unwrap()));
        let h = shown_settled("```mermaid\nflowchart TD\n  B -->\n```\n", 700.0, false);
        label_rect(&h, "No se puede dibujar este diagrama: ");
    }

    #[test]
    fn mermaid_block_shows_a_diagram() {
        let h = shown_drawn(FLOWCHART, 700.0);
        assert_eq!(image_rects(&h).len(), 1, "no diagram");
        assert!(!has_label(&h, "flowchart TD"), "the source still shows");
        let (before, after, image) = (label_rect(&h, "Steps:"), label_rect(&h, "After."), image_rects(&h)[0]);
        assert!(before.bottom() <= image.top() && image.bottom() <= after.top(), "{before:?} {image:?} {after:?}");
    }

    #[test]
    fn mermaid_language_ignores_case_and_extra_words() {
        let h = shown_drawn("```Mermaid title\nflowchart LR\n  A --> B\n```\n", 700.0);
        assert_eq!(image_rects(&h).len(), 1, "no diagram");
    }

    #[test]
    fn diagram_shows_code_until_drawn() {
        let text = "```mermaid\nflowchart TD\n  Q[Only here] --> R[Once]\n```\n";
        super::super::diagrams::pause("flowchart TD\n  Q[Only here] --> R[Once]", true);
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(700.0, 900.0)).build_ui(move |ui| {
            super::show(ui, text, 1, None, None, None, &[], None);
        });
        h.run();
        assert!(has_label(&h, "flowchart TD"), "no source while drawing");
        assert!(image_rects(&h).is_empty());
        super::super::diagrams::pause("flowchart TD\n  Q[Only here] --> R[Once]", false);
        for _ in 0..100 {
            h.run();
            if !image_rects(&h).is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(image_rects(&h).len(), 1, "the diagram did not replace the source");
        assert!(!has_label(&h, "flowchart TD"));
    }


    #[test]
    fn images_show_in_the_column() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("resources/images");
        std::fs::create_dir_all(&dir).unwrap();
        image::RgbImage::new(2000, 100).save(dir.join("wide.png")).unwrap();
        std::fs::write(dir.join("box.svg"), r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><rect width="80" height="40"/></svg>"#).unwrap();
        let text = "Before.\n\n![wide](resources/images/wide.png)\n\n![](<resources/images/box.svg>)\n\n![gone](resources/images/gone.png)\n";
        let h = shown_in(text, tmp.path());
        let rects = image_rects(&h);
        assert_eq!(rects.len(), 2, "{rects:?}");
        // A wide picture is scaled down to the column, and keeps its shape.
        let column = label_rect(&h, "Before.").left();
        assert!(rects[0].width() <= 700.0 - column + 1.0 && rects[0].width() > 300.0, "{:?}", rects[0]);
        assert!((rects[0].width() / rects[0].height() - 20.0).abs() < 1.0, "{:?}", rects[0]);
        assert!((rects[1].width() - 80.0).abs() < 1.0 && (rects[1].height() - 40.0).abs() < 1.0, "{:?}", rects[1]);
        // A missing file stays a link with its alt text.
        h.get_by_role_and_label(egui::accesskit::Role::Link, "gone");
        assert!(rects[1].top() >= rects[0].bottom(), "the images overlap");
    }

    #[test]
    fn changed_image_file_shows_again() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.png");
        image::RgbImage::new(40, 20).save(&file).unwrap();
        let mut h = shown_in("![a](a.png)\n", tmp.path());
        assert_eq!(image_rects(&h)[0].size(), egui::vec2(40.0, 20.0));
        std::thread::sleep(std::time::Duration::from_millis(20));
        image::RgbImage::new(60, 30).save(&file).unwrap();
        for _ in 0..20 {
            h.run();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(image_rects(&h)[0].size(), egui::vec2(60.0, 30.0));
    }

    #[test]
    fn without_a_folder_images_stay_links() {
        let (h, _, _) = shown("![error](resources/images/error.png)\n", 700.0);
        assert!(image_rects(&h).is_empty());
        h.get_by_role_and_label(egui::accesskit::Role::Link, "error");
    }

    #[test]
    fn strong_text_uses_the_bold_face() {
        let h = shown_with_fonts("Some **bold** and plain.\n");
        assert_eq!(family_of(&h, "bold"), crate::fonts::bold_family(false));
        assert_eq!(family_of(&h, " and plain."), crate::fonts::editor_family(false));
    }

    #[test]
    fn headings_and_headers_are_bold() {
        let h = shown_with_fonts("# Title\n\n| Host | Disk |\n|---|---|\n| db01 | 80% |\n\n!!! note\n    Body.\n");
        for text in ["Title", "Host", "Disk", "NOTE"] {
            assert_eq!(family_of(&h, text), crate::fonts::bold_family(false), "{text}");
        }
        assert_eq!(family_of(&h, "db01"), crate::fonts::editor_family(false));
    }
}

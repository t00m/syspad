//! Project picker row and the note editor.

use eframe::egui;

use super::SyspadApp;
use crate::markdown::copy_source;

const PICKER_ID: &str = "project-picker";
const EDITOR_ID: &str = "note-editor";
pub(super) const STAMP_FORMAT: &str = "%Y%m%d %H:%M:%S";
/// The picker and its list keep this width whatever they hold.
const PICKER_WIDTH: f32 = 110.0;
// Toolbar icons. Each has a hover text with its name and shortcut.
/// Words of the top bar buttons, also their names for screen readers and tests.
pub(super) const SAVE: &str = "Save";
pub(super) const PREVIEW: &str = "Preview";
pub(super) const FIND: &str = "Find";
pub(super) const RUN: &str = "Run";
pub(super) const OUTLINE: &str = "Outline";
pub(super) const METADATA: &str = "Metadata";
pub(super) const TEXT: &str = "Aa";

/// Colours and font of the highlighted editor text.
#[derive(Clone, PartialEq, Hash)]
pub(super) struct Look {
    pub(super) font: egui::FontId,
    /// Font of strong text and headings; the regular font until syspad's fonts are loaded.
    pub(super) bold: egui::FontId,
    pub(super) text: egui::Color32,
    pub(super) strong: egui::Color32,
    pub(super) link: egui::Color32,
    pub(super) weak: egui::Color32,
    pub(super) code_bg: egui::Color32,
}

impl Look {
    pub(super) fn of(style: &egui::Style) -> Self {
        let v = &style.visuals;
        let font = egui::TextStyle::Monospace.resolve(style);
        // The editor family and the bold families are loaded together, so the bold one exists once the editor one is in use.
        let bold = if font.family == crate::fonts::editor_family(true) {
            egui::FontId::new(font.size, crate::fonts::bold_family(true))
        } else {
            font.clone()
        };
        Self {
            font,
            bold,
            text: v.text_color(),
            strong: v.strong_text_color(),
            link: v.hyperlink_color,
            weak: v.weak_text_color(),
            code_bg: v.faint_bg_color,
        }
    }
}

/// The note as styled text for the editor. Colours and weight change, never the text.
pub(super) fn highlight_job(text: &str, look: &Look) -> egui::text::LayoutJob {
    use crate::highlight::Style;
    let mut job = egui::text::LayoutJob::default();
    for (range, style) in crate::highlight::spans(text) {
        let mut format = egui::TextFormat::simple(look.font.clone(), look.text);
        match style {
            Style::Plain => {}
            Style::Heading | Style::Strong => {
                format.color = look.strong;
                format.font_id = look.bold.clone();
            }
            Style::Link => format.color = look.link,
            Style::Weak => format.color = look.weak,
            Style::Code => format.background = look.code_bg,
        }
        job.append(&text[range], 0.0, format);
    }
    job
}

#[derive(Default)]
struct Highlighter;

impl egui::cache::ComputerMut<(&str, &Look), egui::text::LayoutJob> for Highlighter {
    fn compute(&mut self, (text, look): (&str, &Look)) -> egui::text::LayoutJob {
        highlight_job(text, look)
    }
}

/// Styled text of the last frames, so an unchanged note is not styled again.
type HighlightCache = egui::cache::FrameCache<egui::text::LayoutJob, Highlighter>;

/// A top bar button: icon and word, or the icon alone when `compact`. `selected` makes it a toggle. Its name is the word.
pub(super) fn bar_button(ui: &mut egui::Ui, icon: &str, word: &str, selected: Option<bool>, compact: bool) -> egui::Response {
    let text = super::sidebar::icon_text(ui, icon, if compact { "" } else { word });
    let resp = match selected {
        Some(on) => ui.add(egui::Button::selectable(on, text)),
        None => ui.add(egui::Button::new(text)),
    };
    resp.widget_info(|| match selected {
        Some(on) => egui::WidgetInfo::selected(egui::Role::Button, true, on, word),
        None => egui::WidgetInfo::labeled(egui::Role::Button, true, word),
    });
    resp
}

/// A separator as high as one button, so the toolbar keeps its height.
pub(super) fn bar_separator(ui: &mut egui::Ui) -> egui::Response {
    let height = ui.spacing().interact_size.y;
    ui.add_sized([2.0, height], egui::Separator::default().vertical().spacing(2.0))
}

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    super::tabs::show(app, ui);
    ui.separator();
    // egui drops the selection when the editor loses focus, so keep it from the moment of a press.
    if ui.input(|i| i.pointer.primary_pressed()) {
        let focused = ui.memory(|m| m.has_focus(editor_id(app)));
        app.press_selection = focused.then(|| editor_selection(app, ui.ctx()));
    }
    // The left group wraps in the width the right group, measured last frame, leaves free.
    let right_id = egui::Id::unique("toolbar-right-width");
    let right_width = ui.data(|d| d.get_temp::<f32>(right_id)).unwrap_or(240.0);
    // Width the whole bar takes with its words, measured the last time it showed them.
    let full_id = egui::Id::unique("toolbar-full-width");
    let full = ui.data(|d| d.get_temp::<f32>(full_id));
    // Words hide, all at once, when the bar with words would not fit one row.
    let compact = full.is_some_and(|need| ui.available_width() < need);
    ui.horizontal_top(|ui| {
        let gap = ui.spacing().item_spacing.x;
        let left_width = (ui.available_width() - right_width - gap).max(0.0);
        let left = egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true);
        let mut need = PICKER_WIDTH + gap;
        ui.allocate_ui_with_layout(egui::vec2(left_width, 0.0), left, |ui| {
            use egui_phosphor::regular as ph;
            let mut count = |r: egui::Response| {
                need += r.rect.width() + gap;
                r
            };
            picker(app, ui);
            let save = count(bar_button(ui, ph::FLOPPY_DISK, SAVE, None, compact));
            if save.on_hover_text("Save (Ctrl+S)").clicked() {
                app.save();
            }
            let preview = count(bar_button(ui, ph::EYE, PREVIEW, Some(app.preview), compact));
            if preview.on_hover_text("Preview (Ctrl+P)").clicked() {
                app.preview = !app.preview;
            }
            count(bar_separator(ui));
            let find = count(bar_button(ui, ph::MAGNIFYING_GLASS, FIND, None, compact));
            if find.on_hover_text("Find in this note (Ctrl+G)").clicked() {
                app.open_find();
            }
            let run = count(bar_button(ui, ph::TERMINAL_WINDOW, RUN, None, compact));
            if run.on_hover_text("Run a command and insert its output (Ctrl+R)").clicked() {
                app.open_command();
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let start = ui.cursor().right();
            // Right to left: text looks, then the views of the note.
            // Stays open on A- and A+, so the size can change in several steps.
            let stay = egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
            let menu = egui::containers::menu::MenuButton::new(TEXT).config(stay);
            menu.ui(ui, |ui| text_menu(app, ui)).0.on_hover_text("Text size, theme and font");
            use egui_phosphor::regular as ph;
            bar_separator(ui);
            let outline = bar_button(ui, ph::LIST_BULLETS, OUTLINE, Some(app.settings.outline), compact);
            if outline.on_hover_text("Outline: headings of the note").clicked() {
                app.settings.outline = !app.settings.outline;
                app.save_settings();
            }
            let metadata = bar_button(ui, ph::TAG, METADATA, Some(app.settings.metadata), compact);
            if metadata.on_hover_text("Metadata (Ctrl+M)").clicked() {
                super::metadata::toggle(app);
            }
            let used = start - ui.cursor().right();
            ui.data_mut(|d| d.insert_temp(right_id, used));
            // The left group was laid out for another width: redo the frame before anyone sees it.
            if (used - right_width).abs() > 0.5 {
                ui.ctx().request_discard("top bar width");
            }
            if !compact {
                ui.data_mut(|d| d.insert_temp(full_id, need + gap + used));
            }
        });
    });
    ui.separator();
    super::format::toolbar(app, ui);
    super::find::show(app, ui);
    super::metadata::show(app, ui);
    outline(app, ui);
    // Font size and family apply to this area only.
    if ui.ctx().cumulative_pass_nr() > app.fonts_pass && app.style_ready {
        crate::fonts::editor_style(ui.style_mut(), app.settings.font_size);
    }
    if app.preview {
        let scroll = std::mem::take(&mut app.find.scroll);
        let mark = app.find.current.as_ref().map(|c| (byte_at(&app.session.text, c.start), scroll));
        let goto = app.goto.take();
        let base = app.store.dir().to_path_buf();
        let backlinks = app.backlinks().to_vec();
        let tab = app.tabs[app.active].editor;
        let (rect, toggled) = super::preview::show(ui, &app.session.text, tab, mark, goto, Some(&base), &backlinks);
        if let Some(at) = toggled
            && crate::markdown::toggle_task(&mut app.session.text, at)
        {
            app.session.mark_typing(super::now());
        }
        preview_menu(app, ui, rect);
        return;
    }
    app.preview_menu = None;
    let editor_id = editor_id(app);
    // egui keeps undo texts for each text box; drop those of closed notes.
    for id in app.dead_editors.drain(..) {
        egui::text_edit::TextEditState::default().store(ui.ctx(), text_box_id(id));
    }
    // A heading picked in the outline: the cursor goes to its start, and the view scrolls to it.
    let goto = app.goto.take().map(|at| app.session.text.get(..at).map_or(0, |t| t.chars().count()));
    if let Some(at) = goto {
        set_cursor(app, ui.ctx(), at);
        app.focus_editor = true;
    }
    // Before the text box, which would take these keys.
    if app.paste_code {
        code_paste(app, ui.ctx());
    }
    if ui.memory(|m| m.has_focus(editor_id)) {
        list_keys(app, ui.ctx());
        line_keys(app, ui.ctx());
        super::format::format_keys(app, ui.ctx());
    }
    let look = Look::of(ui.style());
    let gutter = gutter_width(app, ui);
    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
        let mut job = ui.ctx().memory_mut(|m| m.caches.cache::<HighlightCache>().get((buf.as_str(), &look)).clone());
        job.wrap.max_width = wrap;
        ui.fonts_mut(|f| f.layout_job(job))
    };
    egui::ScrollArea::vertical().id_salt(editor_id).show(ui, |ui| {
        let edit = egui::TextEdit::multiline(&mut app.session.text)
            .id(editor_id)
            .code_editor()
            .desired_width(f32::INFINITY)
            .hint_text("Type or paste here")
            .layouter(&mut layouter);
        // egui moves the cursor on any press and drag; a right click must keep the selection.
        let (right_press, right_down) = ui.input(|i| {
            let b = egui::PointerButton::Secondary;
            (i.pointer.button_pressed(b), i.pointer.button_down(b) || i.pointer.button_released(b))
        });
        if right_press {
            app.kept_cursor = egui::TextEdit::load_state(ui.ctx(), editor_id);
        }
        let mut output = None;
        let gutter_right = ui.cursor().left() + gutter;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(gutter);
            ui.add_sized(ui.available_size(), |ui: &mut egui::Ui| {
                let out = edit.show(ui);
                let resp = out.response.response.clone();
                output = Some(out);
                resp
            });
        });
        let Some(out) = output else { return };
        if gutter > 0.0 {
            paint_line_numbers(ui, &out, gutter_right);
        }
        let resp = out.response.response.clone();
        super::find::paint(&mut app.find, &app.session.text, ui, &out);
        if std::mem::take(&mut app.find.scroll)
            && let Some(m) = &app.find.current
        {
            let at = out.galley.pos_from_cursor(egui::text::CCursor::new(m.start));
            ui.scroll_to_rect(at.translate(out.galley_pos.to_vec2()), Some(egui::Align::Center));
        }
        if let Some(at) = goto {
            let pos = out.galley.pos_from_cursor(egui::text::CCursor::new(at));
            ui.scroll_to_rect(pos.translate(out.galley_pos.to_vec2()), Some(egui::Align::Min));
        }
        if let Some(state) = app.kept_cursor.clone() {
            state.store(ui.ctx(), editor_id);
        }
        if !right_down {
            app.kept_cursor = None;
        }
        if resp.changed() {
            app.session.mark_typing(super::now());
        }
        resp.context_menu(|ui| {
            let ctx = ui.ctx().clone();
            if ui.button("Copy").clicked() {
                copy(app, &ctx);
                ui.close();
            }
            if ui.button("Paste").clicked() {
                paste(app, &ctx);
                ui.close();
            }
            if ui.button("Paste as code block").on_hover_text("Paste in a code block, without terminal colours (Ctrl+Shift+V)").clicked() {
                paste_as_code(app, &ctx);
                ui.close();
            }
            ui.menu_button("Lines", |ui| lines_menu(app, ui));
            if ui.button("Insert timestamp").clicked() {
                insert(app, &ctx, &super::now().format(STAMP_FORMAT).to_string());
                ui.close();
            }
            if ui.button("Insert timeline line").on_hover_text("A `- HH:MM ` line (Ctrl+T)").clicked() {
                insert_timeline(app, &ctx);
                ui.close();
            }
            if ui.button("Run command…").clicked() {
                app.open_command();
                ui.close();
            }
            if ui.button("Link to note…").on_hover_text("Insert a link to another note").clicked() {
                super::palette::open_link_picker(app);
                ui.close();
            }
            if ui.button("Redact secrets").on_hover_text("Hide passwords, tokens and private keys in this note").clicked() {
                redact(app, &ctx);
                ui.close();
            }
            if ui.button("Select all").clicked() {
                select_all(app, &ctx);
                ui.close();
            }
        });
    });
    if std::mem::take(&mut app.focus_editor) {
        ui.memory_mut(|m| m.request_focus(editor_id));
    }
}

/// The open "Go to line" box: what is typed and why it was refused.
#[derive(Default)]
pub(super) struct GoToLine {
    input: String,
    error: Option<String>,
}

/// Opens the "Go to line" box over the editor.
pub(super) fn open_go_to_line(app: &mut SyspadApp) {
    app.preview = false;
    app.go_to_line = Some(GoToLine::default());
}

/// Small window that moves the cursor to a line, or a line and column.
pub(super) fn show_go_to_line(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(state) = &mut app.go_to_line else { return };
    let (mut go, mut close) = (false, false);
    let window = egui::Window::new("Go to line").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_TOP, [0.0, 80.0]);
    window.show(ctx, |ui| {
        let edit = egui::TextEdit::singleline(&mut state.input).hint_text("line or line:column").desired_width(160.0);
        let resp = ui.add(edit);
        resp.request_focus();
        let (enter, escape) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
        go = enter;
        close = escape;
        if resp.changed() {
            state.error = None;
        }
        if let Some(error) = &state.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    });
    if close {
        app.go_to_line = None;
        app.focus_editor = true;
    } else if go {
        match crate::edit::parse_goto(&state.input, &app.session.text) {
            Ok(at) => {
                app.goto = Some(byte_at(&app.session.text, at));
                app.go_to_line = None;
            }
            Err(e) => state.error = Some(e),
        }
    }
}

/// Width of the line number column, or 0 when it is off.
fn gutter_width(app: &SyspadApp, ui: &egui::Ui) -> f32 {
    if !app.settings.line_numbers {
        return 0.0;
    }
    let digits = (app.session.text.matches('\n').count() + 1).to_string().len() as f32;
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let width = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
    (digits + 1.5) * width
}

/// Numbers each text line at the first row it takes, right-aligned before `right`.
fn paint_line_numbers(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, right: f32) {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let color = ui.visuals().weak_text_color();
    let pad = ui.fonts_mut(|f| f.glyph_width(&font, '0')) / 2.0;
    let rows = &out.galley.rows;
    let numbers = crate::edit::numbered_rows(rows.iter().map(|r| r.ends_with_newline));
    for (row, number) in rows.iter().zip(numbers) {
        let Some(n) = number else { continue };
        let y = out.galley_pos.y + row.rect().top();
        ui.painter().text(egui::pos2(right - pad, y), egui::Align2::RIGHT_TOP, n.to_string(), font.clone(), color);
    }
}

/// Collapsible panel at the right with the headings of the note. A click goes to the heading.
fn outline(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let mut open = app.settings.outline;
    let panel = egui::Panel::right("outline").resizable(true).default_size(180.0).min_size(100.0);
    panel.show_collapsible(ui, &mut open, |ui| {
        let headings = crate::markdown::outline(&app.session.text);
        egui::ScrollArea::vertical().id_salt("outline").show(ui, |ui| {
            if headings.is_empty() {
                ui.weak("No headings");
            }
            for (level, text, at) in headings {
                ui.horizontal(|ui| {
                    ui.add_space(f32::from(level.saturating_sub(1)) * 12.0);
                    let label = if text.trim().is_empty() { "(empty)" } else { text.as_str() };
                    let button = egui::Button::new(label).frame(false).truncate();
                    if ui.add(button).on_hover_text(&text).clicked() {
                        app.goto = Some(at);
                    }
                });
            }
        });
    });
    // Dragging the edge can close or open it too.
    if open != app.settings.outline {
        app.settings.outline = open;
        app.save_settings();
    }
}

fn text_box_id(editor: u64) -> egui::Id {
    egui::Id::unique((EDITOR_ID, editor))
}

/// Text box of the active tab.
fn editor_id(app: &SyspadApp) -> egui::Id {
    text_box_id(app.tabs[app.active].editor)
}

pub(super) fn byte_at(text: &str, char_index: usize) -> usize {
    text.char_indices().nth(char_index).map_or(text.len(), |(i, _)| i)
}

/// Editor selection as char indexes, or the end of the text if there is no cursor yet.
fn selected_range(app: &SyspadApp, ctx: &egui::Context) -> std::ops::Range<usize> {
    let end = app.session.text.chars().count();
    let range = egui::TextEdit::load_state(ctx, editor_id(app)).and_then(|s| s.cursor.char_range());
    range.map_or(end..end, |r| {
        let r = r.as_sorted_char_range();
        r.start.0.min(end)..r.end.0.min(end)
    })
}

/// Char index of the text cursor: the end of the selection that moves.
pub(super) fn caret(app: &SyspadApp, ctx: &egui::Context) -> usize {
    let end = app.session.text.chars().count();
    let range = egui::TextEdit::load_state(ctx, editor_id(app)).and_then(|s| s.cursor.char_range());
    range.map_or(end, |r| r.primary.index.0.min(end))
}

/// Char index where the editor selection starts.
pub(super) fn cursor(app: &SyspadApp, ctx: &egui::Context) -> usize {
    selected_range(app, ctx).start
}

/// Puts the cursor at a char index, with nothing selected.
pub(super) fn set_cursor(app: &SyspadApp, ctx: &egui::Context, index: usize) {
    let id = editor_id(app);
    let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    let at = egui::text::CCursor::new(index);
    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(at)));
    state.store(ctx, id);
}

/// Selects the whole note in the editor.
pub(super) fn select_all(app: &mut SyspadApp, ctx: &egui::Context) {
    let end = app.session.text.chars().count();
    set_selection(app, ctx, 0, end);
    app.focus_editor = true;
}

/// Selects a char range in the editor.
fn set_selection(app: &SyspadApp, ctx: &egui::Context, start: usize, end: usize) {
    let id = editor_id(app);
    let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    let range = egui::text::CCursorRange::two(egui::text::CCursor::new(start), egui::text::CCursor::new(end));
    state.cursor.set_char_range(Some(range));
    state.store(ctx, id);
}

/// Puts an edit of `crate::edit` into the note.
fn apply(app: &mut SyspadApp, ctx: &egui::Context, edit: crate::edit::Edit) {
    app.session.text = edit.text;
    set_selection(app, ctx, edit.start, edit.end);
    app.session.mark_typing(super::now());
}

/// Enter continues a list; Tab and Shift+Tab indent the selected lines or a list item.
fn list_keys(app: &mut SyspadApp, ctx: &egui::Context) {
    use egui::{Key, Modifiers};
    let range = selected_range(app, ctx);
    let text = &app.session.text;
    let selected = range.start != range.end;
    let lines = selected || crate::edit::on_list_item(text, range.start);
    let next = if selected { None } else { crate::edit::enter(text, range.start) };
    // Shift first: Tab alone also matches Shift+Tab.
    let edit = ctx.input_mut(|i| {
        if lines && i.consume_key(Modifiers::SHIFT, Key::Tab) {
            Some(crate::edit::outdent(text, range.start, range.end))
        } else if lines && i.consume_key(Modifiers::NONE, Key::Tab) {
            Some(crate::edit::indent(text, range.start, range.end))
        } else if next.is_some() && i.consume_key(Modifiers::NONE, Key::Enter) {
            next
        } else {
            None
        }
    });
    if let Some(edit) = edit {
        apply(app, ctx, edit);
    }
}

/// Adds a `- HH:MM ` line for an incident timeline.
pub(super) fn insert_timeline(app: &mut SyspadApp, ctx: &egui::Context) {
    let at = cursor(app, ctx);
    let time = super::now().format("%H:%M").to_string();
    let edit = crate::edit::timeline(&app.session.text, at, &time);
    apply(app, ctx, edit);
    app.focus_editor = true;
}

/// Runs a line edit on the editor selection. None leaves the note as it is.
pub(super) fn line_edit(app: &mut SyspadApp, ctx: &egui::Context, f: impl FnOnce(&str, usize, usize) -> Option<crate::edit::Edit>) {
    let range = selected_range(app, ctx);
    if let Some(edit) = f(&app.session.text, range.start, range.end) {
        apply(app, ctx, edit);
    }
    app.focus_editor = true;
}

/// Duplicate, delete and move the touched lines.
fn line_keys(app: &mut SyspadApp, ctx: &egui::Context) {
    use egui::{Key, Modifiers};
    let ctrl_shift = Modifiers::COMMAND | Modifiers::SHIFT;
    let (dup, del, up, down) = ctx.input_mut(|i| {
        (
            i.consume_key(ctrl_shift, Key::D),
            i.consume_key(ctrl_shift, Key::K),
            i.consume_key(Modifiers::ALT, Key::ArrowUp),
            i.consume_key(Modifiers::ALT, Key::ArrowDown),
        )
    });
    if dup {
        line_edit(app, ctx, |t, s, e| Some(crate::edit::duplicate(t, s, e)));
    }
    if del {
        line_edit(app, ctx, |t, s, e| Some(crate::edit::delete(t, s, e)));
    }
    if up || down {
        line_edit(app, ctx, |t, s, e| crate::edit::move_lines(t, s, e, up));
    }
}

/// A line edit on text and a char range.
type LineFn = fn(&str, usize, usize) -> Option<crate::edit::Edit>;

/// Submenu of the editor menu with the line commands.
fn lines_menu(app: &mut SyspadApp, ui: &mut egui::Ui) {
    use crate::edit::Lines;
    let ctx = ui.ctx().clone();
    let hint = "On the selected lines, or on the whole note when nothing is selected";
    for (label, op) in [("Sort", Lines::Sort), ("Unique", Lines::Unique), ("Reverse", Lines::Reverse), ("Trim trailing spaces", Lines::Trim)] {
        if ui.button(label).on_hover_text(hint).clicked() {
            line_edit(app, &ctx, |t, s, e| Some(crate::edit::lines(t, s, e, op)));
            ui.close();
        }
    }
    ui.separator();
    let keys: [(&str, &str, LineFn); 4] = [
        ("Duplicate", "Ctrl+Shift+D", |t, s, e| Some(crate::edit::duplicate(t, s, e))),
        ("Delete", "Ctrl+Shift+K", |t, s, e| Some(crate::edit::delete(t, s, e))),
        ("Move up", "Alt+Up", |t, s, e| crate::edit::move_lines(t, s, e, true)),
        ("Move down", "Alt+Down", |t, s, e| crate::edit::move_lines(t, s, e, false)),
    ];
    for (label, key, f) in keys {
        if ui.add(egui::Button::new(label).shortcut_text(key)).clicked() {
            line_edit(app, &ctx, f);
            ui.close();
        }
    }
}

/// Types text at the cursor, in place of the selection.
pub(super) fn insert(app: &mut SyspadApp, ctx: &egui::Context, new: &str) {
    let range = selected_range(app, ctx);
    let text = &app.session.text;
    let bytes = byte_at(text, range.start)..byte_at(text, range.end);
    app.session.text.replace_range(bytes, new);
    set_cursor(app, ctx, range.start + new.chars().count());
    app.session.mark_typing(super::now());
    app.focus_editor = true;
}

/// Inserts a block of lines at the cursor, on lines of its own.
pub(super) fn insert_block(app: &mut SyspadApp, ctx: &egui::Context, block: &str) {
    // After the selection, which stays.
    let end = selected_range(app, ctx).end;
    set_cursor(app, ctx, end);
    let at = byte_at(&app.session.text, end);
    let before = &app.session.text[..at];
    let lead = if before.is_empty() || before.ends_with('\n') { "" } else { "\n" };
    let trail = if app.session.text[at..].is_empty() || block.ends_with('\n') { "" } else { "\n" };
    insert(app, ctx, &format!("{lead}{block}{trail}"));
}

/// Hides the secrets of the note in the editor. The user still saves it.
pub(super) fn redact(app: &mut SyspadApp, ctx: &egui::Context) {
    let (text, hidden) = crate::redact::redact(&app.session.text);
    if hidden == 0 {
        app.status = Some("No secrets found".into());
        return;
    }
    let at = cursor(app, ctx).min(text.chars().count());
    app.session.text = text;
    set_cursor(app, ctx, at);
    app.session.mark_typing(super::now());
    app.focus_editor = true;
    app.status = Some(format!("{}. Check the note, then Ctrl+S saves it", crate::import::hidden_line(hidden)));
}

/// Selected editor text, or an empty string.
pub(super) fn selection_text(app: &SyspadApp, ctx: &egui::Context) -> String {
    editor_selection(app, ctx)
}

/// Selected editor text, or an empty string.
fn editor_selection(app: &SyspadApp, ctx: &egui::Context) -> String {
    egui::TextEdit::load_state(ctx, editor_id(app))
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.slice_str(&app.session.text).to_string())
        .unwrap_or_default()
}

/// Copies the editor selection, or the whole note. The preview copies the whole note as Markdown.
pub(super) fn copy(app: &mut SyspadApp, ctx: &egui::Context) {
    let selected = if app.preview {
        String::new()
    } else if ctx.memory(|m| m.has_focus(editor_id(app))) {
        editor_selection(app, ctx)
    } else {
        app.press_selection.clone().unwrap_or_default()
    };
    let text = if selected.is_empty() { app.session.text.clone() } else { selected };
    ctx.copy_text(text);
}

/// Asks the platform for the clipboard; it arrives as a paste into the focused editor.
pub(super) fn paste(app: &mut SyspadApp, ctx: &egui::Context) {
    app.focus_editor = true;
    ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
}

/// Asks for the clipboard; the paste that answers goes in as a code block.
pub(super) fn paste_as_code(app: &mut SyspadApp, ctx: &egui::Context) {
    app.paste_code = true;
    paste(app, ctx);
}

/// Takes the paste asked by `paste_as_code` and inserts it as a code block. Typing first cancels it.
fn code_paste(app: &mut SyspadApp, ctx: &egui::Context) {
    let pasted = ctx.input_mut(|i| {
        let at = i.events.iter().position(|e| matches!(e, egui::Event::Paste(_)))?;
        match i.events.remove(at) {
            egui::Event::Paste(text) => Some(text),
            _ => None,
        }
    });
    let Some(text) = pasted else {
        let typed = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Key { pressed: true, .. })));
        if typed {
            app.paste_code = false;
        }
        return;
    };
    app.paste_code = false;
    match crate::edit::code_block(&text) {
        Some(block) => insert_block(app, ctx, &block),
        None => app.status = Some("Nothing to paste".into()),
    }
}

/// Right-click menu of the preview: copy the selection as Markdown, or the whole note.
fn preview_menu(app: &mut SyspadApp, ui: &mut egui::Ui, rect: egui::Rect) {
    let ctx = ui.ctx().clone();
    let secondary = egui::PointerButton::Secondary;
    let (right_press, right_click, pos) = ui.input(|i| {
        (i.pointer.button_pressed(secondary), i.pointer.secondary_clicked(), i.pointer.interact_pos())
    });
    let inside = pos.filter(|p| rect.contains(*p));
    // A press off the text clears egui's selection, so keep it from the press.
    if right_press && inside.is_some() {
        app.right_press_selection = super::preview::selection(&ctx);
    }
    if let Some(pos) = inside.filter(|_| right_click) {
        app.preview_menu = Some((pos, std::mem::take(&mut app.right_press_selection)));
    }
    let Some((pos, selected)) = app.preview_menu.clone() else { return };
    let mut close = false;
    let area = egui::Area::new(egui::Id::unique("preview-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(&ctx, |ui| {
            egui::Frame::menu(ui.style()).show(ui, |ui| {
                let copy_selection = egui::Button::new("Copy selection");
                if ui.add_enabled(!selected.is_empty(), copy_selection).clicked() {
                    ctx.copy_text(copy_source(&app.session.text, &selected));
                    close = true;
                }
                if ui.button("Copy note").clicked() {
                    ctx.copy_text(app.session.text.clone());
                    close = true;
                }
            });
        });
    let (pressed, escape, at) =
        ui.input(|i| (i.pointer.any_pressed(), i.key_pressed(egui::Key::Escape), i.pointer.interact_pos()));
    let outside = pressed && at.is_some_and(|p| !area.response.rect.contains(p));
    if close || escape || outside {
        app.preview_menu = None;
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
    let edit = egui::TextEdit::singleline(&mut app.picker.input)
        .id(id)
        .desired_width(PICKER_WIDTH)
        .hint_text("Project");
    // Exact size, so the wrapping top bar can never squeeze it.
    let resp = ui.add_sized([PICKER_WIDTH, ui.spacing().interact_size.y], edit).on_hover_text("Project of this note. Empty: unknown");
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
    egui::Popup::from_response(&resp).open(open).width(PICKER_WIDTH).show(|ui| {
        for (i, name) in matches.iter().enumerate() {
            // Picked on press: the press takes focus from the text box and closes this popup.
            let row = egui::Button::selectable(app.picker.highlight == Some(i), name).truncate();
            let item = ui.add_sized([PICKER_WIDTH, ui.spacing().interact_size.y], row);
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

pub(super) const DEFAULT_FONT: &str = "Default font";

/// Font family list. System fonts are scanned when it first opens.
/// Menu with the text size and the font of the editor and preview.
fn text_menu(app: &mut SyspadApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if ui.button("A-").on_hover_text("Smaller text").clicked() {
            app.change_font_size(-1.0);
        }
        ui.label(format!("{} pt", app.settings.font_size));
        if ui.button("A+").on_hover_text("Larger text").clicked() {
            app.change_font_size(1.0);
        }
    });
    if ui.checkbox(&mut app.settings.line_numbers, "Line numbers").on_hover_text("Number the lines at the left of the editor").changed() {
        app.save_settings();
    }
    ui.separator();
    ui.horizontal(|ui| {
        use crate::settings::Theme;
        let mut theme = app.settings.theme;
        ui.label("Theme");
        ui.selectable_value(&mut theme, Theme::System, "System").on_hover_text("Light or dark, as your system");
        ui.selectable_value(&mut theme, Theme::Light, "Light");
        ui.selectable_value(&mut theme, Theme::Dark, "Dark");
        if theme != app.settings.theme {
            let ctx = ui.ctx().clone();
            app.set_theme(theme, &ctx);
        }
    });
    ui.separator();
    let current = app.settings.font_family.clone();
    let mut chosen = None;
    egui::ScrollArea::vertical().id_salt("font-family").max_height(300.0).show(ui, |ui| {
        if ui.selectable_label(current.is_none(), DEFAULT_FONT).clicked() {
            chosen = Some(None);
        }
        for name in app.font_families() {
            if ui.selectable_label(current.as_ref() == Some(name), name).clicked() {
                chosen = Some(Some(name.clone()));
            }
        }
    });
    if let Some(family) = chosen {
        if family != current {
            let ctx = ui.ctx().clone();
            app.set_font_family(family, &ctx);
        }
        ui.close();
    }
}

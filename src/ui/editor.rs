//! Project picker row and the note editor.

use eframe::egui;

use super::SyspadApp;
use crate::asks::Task;

const PICKER_ID: &str = "project-picker";
const EDITOR_ID: &str = "note-editor";
pub(super) const STAMP_FORMAT: &str = "%Y%m%d %H:%M:%S";
/// The picker and its list keep this width whatever they hold.
const PICKER_WIDTH: f32 = 110.0;
// Toolbar icons. Each has a hover text with its name and shortcut.
/// English words of the top bar buttons, for tests. The window shows them in its language.
#[cfg(test)]
pub(super) const SAVE: &str = "Save";
#[cfg(test)]
pub(super) const PREVIEW: &str = "Preview";
#[cfg(test)]
pub(super) const FIND: &str = "Find";
#[cfg(test)]
pub(super) const RUN: &str = "Run";
#[cfg(test)]
pub(super) const OUTLINE: &str = "Outline";
#[cfg(test)]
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
    /// The text is not Markdown, so nothing in it is styled.
    pub(super) plain: bool,
    /// Bytes at the start that take no room: the folded metadata.
    pub(super) fold: usize,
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
            plain: false,
            fold: 0,
        }
    }
}

/// The note as styled text for the editor. Colours and weight change, never the text.
pub(super) fn highlight_job(text: &str, look: &Look) -> egui::text::LayoutJob {
    use crate::highlight::Style;
    let mut job = egui::text::LayoutJob::default();
    if look.plain {
        job.append(text, 0.0, egui::TextFormat::simple(look.font.clone(), look.text));
        return job;
    }
    if look.fold > 0 {
        // The text stays, so every position in it stays true. It only gets no height.
        let hidden = egui::TextFormat {
            line_height: Some(0.0),
            ..egui::TextFormat::simple(egui::FontId::new(1.0, look.font.family.clone()), egui::Color32::TRANSPARENT)
        };
        job.append(&text[..look.fold], 0.0, hidden);
    }
    for (range, style) in crate::highlight::spans(text) {
        let range = range.start.max(look.fold)..range.end;
        if range.is_empty() {
            continue;
        }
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
        // Without a frame until the pointer is on it, so the text of the note stands out, not its tools.
        None => ui.add(egui::Button::new(text).frame_when_inactive(false)),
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

/// Whether the project field gets a warning outline: the note has text, and would be saved under `unknown`.
pub(super) fn asks_for_project(input: &str, text: &str) -> bool {
    !project_known(input) && !text.trim().is_empty()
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
            let word = crate::tr!("editor-save");
            let mut count = |r: egui::Response| {
                need += r.rect.width() + gap;
                r
            };
            match app.session.outside().map(|p| p.display().to_string()) {
                // A file outside the notes folder has no project: its place shows instead.
                Some(path) => {
                    let size = egui::vec2(PICKER_WIDTH, ui.spacing().interact_size.y);
                    ui.add_sized(size, egui::Label::new(egui::RichText::new(crate::tr!("outside-file")).weak()).truncate()).on_hover_text(path);
                }
                None => picker(app, ui),
            }
            // The one button that asks for a click: filled while there is something to save.
            let save = count(
                ui.scope(|ui| {
                    if app.session.needs_save() {
                        let (fill, text) = (ui.visuals().selection.bg_fill, ui.visuals().selection.stroke);
                        ui.visuals_mut().widgets.inactive.weak_bg_fill = fill;
                        ui.visuals_mut().widgets.inactive.fg_stroke = text;
                        let label = super::sidebar::icon_text(ui, ph::FLOPPY_DISK, if compact { "" } else { &word });
                        let resp = ui.add(egui::Button::new(label));
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &word));
                        resp
                    } else {
                        bar_button(ui, ph::FLOPPY_DISK, &word, None, compact)
                    }
                })
                .inner,
            );
            if save.on_hover_text(crate::tr!("editor-save-hover")).clicked() {
                app.save();
            }
            let preview = count(bar_button(ui, ph::EYE, &crate::tr!("editor-preview"), Some(app.preview), compact));
            if preview.on_hover_text(crate::tr!("editor-preview-hover")).clicked() {
                app.preview = !app.preview;
            }
            count(bar_separator(ui));
            let find = count(bar_button(ui, ph::MAGNIFYING_GLASS, &crate::tr!("editor-find"), None, compact));
            if find.on_hover_text(crate::tr!("editor-find-hover")).clicked() {
                app.open_find();
            }
            let run = count(bar_button(ui, ph::TERMINAL_WINDOW, &crate::tr!("editor-run"), None, compact));
            if run.on_hover_text(crate::tr!("editor-run-hover")).clicked() {
                app.open_command();
            }
            if app.has_agent() {
                let ask = count(bar_button(ui, ph::SPARKLE, &crate::tr!("ask-bar"), None, compact));
                if ask.on_hover_text(crate::tr!("ask-bar-hover")).clicked() {
                    let task = if app.session.text.trim().is_empty() { Task::Incident } else { Task::Ask };
                    app.ask_ai(task, &ui.ctx().clone());
                }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let start = ui.cursor().right();
            // Right to left: text looks, then the views of the note.
            // Stays open on A- and A+, so the size can change in several steps.
            let stay = egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
            let menu = egui::containers::menu::MenuButton::new(TEXT).config(stay);
            menu.ui(ui, |ui| text_menu(app, ui)).0.on_hover_text(crate::tr!("editor-text-hover"));
            use egui_phosphor::regular as ph;
            bar_separator(ui);
            let outline = bar_button(ui, ph::LIST_BULLETS, &crate::tr!("editor-outline"), Some(app.settings.outline), compact);
            if outline.on_hover_text(crate::tr!("editor-outline-hover")).clicked() {
                app.settings.outline = !app.settings.outline;
                app.save_settings();
            }
            if super::metadata::applies(app) {
                let metadata = bar_button(ui, ph::TAG, &crate::tr!("editor-metadata"), Some(app.settings.metadata), compact);
                if metadata.on_hover_text(crate::tr!("editor-metadata-hover")).clicked() {
                    super::metadata::toggle(app);
                }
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
    super::answer::show(app, ui);
    // Font size and family apply to this area only.
    if ui.ctx().cumulative_pass_nr() > app.fonts_pass && app.style_ready {
        crate::fonts::editor_style(ui.style_mut(), app.settings.font_size);
    }
    if app.preview {
        let scroll = std::mem::take(&mut app.find.scroll);
        let mark = app.find.current.as_ref().map(|c| (byte_at(&app.session.text, c.start), scroll));
        let goto = app.goto.take();
        let base = app.session.outside().and_then(std::path::Path::parent).unwrap_or(app.store.dir()).to_path_buf();
        let lists = [(crate::tr!("preview-similar"), app.similar().to_vec()), (crate::tr!("preview-linked-from"), app.backlinks().to_vec())];
        let tab = app.tabs[app.active].editor;
        let ticket = super::metadata::applies(app).then(|| super::preview::Ticket::of(&app.session.text)).flatten();
        // The preview is a page of its own colour, with code on a tint that reads on it.
        let (page, code) = super::theme::preview(ui.visuals().dark_mode);
        ui.painter().rect_filled(ui.available_rect_before_wrap(), 0.0, page);
        let (rect, clicked) = ui
            .scope(|ui| {
                let v = ui.visuals_mut();
                v.faint_bg_color = code;
                v.code.bg_color = code;
                super::preview::show(ui, &app.session.text, tab, mark, goto, Some(&base), &lists, ticket.as_ref())
            })
            .inner;
        match clicked {
            Some(super::preview::Click::Toggle(at)) => {
                let toggled = if crate::runbook::is_record(&app.session.text) {
                    let stamp = super::now().format("%Y-%m-%d %H:%M").to_string();
                    crate::runbook::toggle_stamped(&mut app.session.text, at, &stamp)
                } else {
                    crate::markdown::toggle_task(&mut app.session.text, at)
                };
                if toggled {
                    app.session.mark_typing(super::now());
                }
            }
            Some(super::preview::Click::Run(command, after)) => app.open_command_for_block(command, after),
            None => {}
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
    let mut look = Look::of(ui.style());
    look.plain = app.session.outside().is_some_and(|p| !super::outside::is_markdown(p));
    look.fold = fold_row(app, ui);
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
            .hint_text(crate::tr!("editor-hint"))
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
        drag_scroll(ui, &out, editor_id);
        if ui.memory(|m| m.has_focus(editor_id)) {
            page_keys(ui, &out, editor_id);
        }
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
            if ui.button(crate::tr!("editor-copy")).clicked() {
                copy(app, &ctx);
                ui.close();
            }
            if ui.button(crate::tr!("editor-paste")).clicked() {
                paste(app, &ctx);
                ui.close();
            }
            if ui.button(crate::tr!("editor-paste-code")).on_hover_text(crate::tr!("editor-paste-code-hover")).clicked() {
                paste_as_code(app, &ctx);
                ui.close();
            }
            ui.menu_button(crate::tr!("editor-lines"), |ui| lines_menu(app, ui));
            if ui.button(crate::tr!("editor-timestamp")).clicked() {
                insert(app, &ctx, &super::now().format(STAMP_FORMAT).to_string());
                ui.close();
            }
            if ui.button(crate::tr!("editor-timeline")).on_hover_text(crate::tr!("editor-timeline-hover")).clicked() {
                insert_timeline(app, &ctx);
                ui.close();
            }
            if ui.button(crate::tr!("editor-run-command")).clicked() {
                app.open_command();
                ui.close();
            }
            if app.has_agent() && !editor_selection(app, &ctx).trim().is_empty() && ui.button(crate::tr!("ask-task-explain")).clicked() {
                app.ask_ai(Task::Explain, &ctx);
                ui.close();
            }
            if ui.button(crate::tr!("editor-link")).on_hover_text(crate::tr!("editor-link-hover")).clicked() {
                super::palette::open_link_picker(app);
                ui.close();
            }
            if ui.button(crate::tr!("editor-redact")).on_hover_text(crate::tr!("editor-redact-hover")).clicked() {
                redact(app, &ctx);
                ui.close();
            }
            if ui.button(crate::tr!("editor-select-all")).clicked() {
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
    let window = egui::Window::new(crate::tr!("editor-goto")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_TOP, [0.0, 80.0]);
    window.show(ctx, |ui| {
        let edit = egui::TextEdit::singleline(&mut state.input).hint_text(crate::tr!("editor-goto-hint")).desired_width(160.0);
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
            // Every error of `parse_goto` is about the range of lines.
            Err(_) => state.error = Some(crate::tr!("editor-goto-error", last = app.session.text.split('\n').count())),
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

/// The metadata block at the start of a note that has text after it: where it ends, and where the text starts.
fn foldable(text: &str) -> Option<(usize, usize)> {
    let end = crate::metadata::find(text)?.range.end;
    let rest = text[end..].trim_start_matches(['\n', '\r']);
    (!rest.trim().is_empty()).then_some((end, text.len() - rest.len()))
}

/// A row above the editor that folds and unfolds the metadata. Returns how many bytes of the text are folded.
/// The metadata unfolds by itself when the cursor or a match goes into it.
fn fold_row(app: &mut SyspadApp, ui: &mut egui::Ui) -> usize {
    use egui_phosphor::regular as ph;
    if !super::metadata::applies(app) {
        return 0;
    }
    let Some((end, start)) = foldable(&app.session.text) else { return 0 };
    let id = app.tabs[app.active].editor;
    let chars = app.session.text[..end].chars().count();
    let inside = ui.memory(|m| m.has_focus(editor_id(app))) && caret(app, ui.ctx()) <= chars;
    let matched = app.find.open && app.find.current.as_ref().is_some_and(|c| c.start <= chars);
    if inside || matched {
        app.unfolded.insert(id);
    }
    let open = app.unfolded.contains(&id);
    let lines = app.session.text[..end].lines().count();
    let caret_icon = if open { ph::CARET_DOWN } else { ph::CARET_RIGHT };
    let name = crate::tr!("editor-fold", n = lines);
    let text = egui::RichText::new(format!("{caret_icon} {name}")).color(ui.visuals().weak_text_color());
    let resp = ui.add(egui::Button::new(text).frame_when_inactive(false));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, &name));
    if resp.on_hover_text(crate::tr!("editor-fold-hover")).clicked() {
        if open {
            app.unfolded.remove(&id);
            // A cursor left inside would open it again.
            if caret(app, ui.ctx()) <= chars {
                let at = app.session.text[..start].chars().count();
                set_cursor(app, ui.ctx(), at);
            }
        } else {
            app.unfolded.insert(id);
        }
        // Typing goes on where it was.
        app.focus_editor = true;
    }
    if app.unfolded.contains(&id) { 0 } else { start }
}

/// Numbers each text line at the first row it takes, right-aligned before `right`.
fn paint_line_numbers(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, right: f32) {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let color = ui.visuals().weak_text_color();
    let pad = ui.fonts_mut(|f| f.glyph_width(&font, '0')) / 2.0;
    let rows = &out.galley.rows;
    let numbers = crate::edit::numbered_rows(rows.iter().map(|r| r.ends_with_newline));
    for (row, number) in rows.iter().zip(numbers) {
        // A folded line has no height, so no number.
        let Some(n) = number.filter(|_| row.rect().height() > 2.0) else { continue };
        let y = out.galley_pos.y + row.rect().top();
        ui.painter().text(egui::pos2(right - pad, y), egui::Align2::RIGHT_TOP, n.to_string(), font.clone(), color);
    }
}

/// Collapsible panel at the right with the headings of the note. A click goes to the heading.
fn outline(app: &mut SyspadApp, ui: &mut egui::Ui) {
    // One heading is the title, which needs no list.
    let headings = crate::markdown::outline(&app.session.text);
    let shows = app.settings.outline && headings.len() > 1;
    let mut open = shows;
    let panel = egui::Panel::right("outline").resizable(true).default_size(app.layout.outline.unwrap_or(240.0)).min_size(140.0);
    let shown = panel.show_collapsible(ui, &mut open, |ui| {
        // Fill the panel, or it shrinks to its shortest heading.
        ui.set_min_width(ui.available_width());
        egui::ScrollArea::vertical().id_salt("outline").show(ui, |ui| {
            for (level, text, at) in headings {
                ui.horizontal(|ui| {
                    ui.add_space(f32::from(level.saturating_sub(1)) * 12.0);
                    let label = if text.trim().is_empty() { crate::tr!("editor-empty-heading") } else { text.clone() };
                    let button = egui::Button::new(label).frame(false).truncate();
                    if ui.add(button).on_hover_text(&text).clicked() {
                        app.goto = Some(at);
                    }
                });
            }
        });
    });
    if let Some(shown) = shown.filter(|_| open) {
        app.layout.outline = Some(shown.response.rect.width());
    }
    // Dragging the edge can close it too.
    if open != shows {
        app.settings.outline = open;
        app.save_settings();
    }
}

/// A selection dragged past the top or bottom of the editor: the view scrolls on, faster the farther the pointer is,
/// and the selection follows to the edge, until the button is released or the text ends.
fn drag_scroll(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, editor_id: egui::Id) {
    if !ui.ctx().is_being_dragged(editor_id) {
        return;
    }
    let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) else { return };
    let view = ui.clip_rect();
    let past = if pointer.y > view.bottom() {
        pointer.y - view.bottom()
    } else if pointer.y < view.top() {
        pointer.y - view.top()
    } else {
        return;
    };
    // Points per second: a slow start just past the edge, up to about ten screens a second.
    let speed = (past.abs().min(DRAG_SCROLL_REACH) + 20.0) * 12.0 * past.signum();
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    ui.scroll_with_delta_animation(egui::vec2(0.0, -speed * dt), egui::style::ScrollAnimation::none());
    // The selection reaches the line at the edge, under the pointer's x.
    let edge = egui::pos2(pointer.x, pointer.y.clamp(view.top() + 1.0, view.bottom() - 1.0));
    let at = out.galley.cursor_from_pos(edge - out.galley_pos);
    let mut state = out.state.clone();
    if let Some(range) = state.cursor.char_range() {
        state.cursor.set_char_range(Some(egui::text::CCursorRange { primary: at, ..range }));
        state.store(ui.ctx(), editor_id);
    }
    ui.ctx().request_repaint();
}

/// Page Up and Page Down, which egui's text box ignores: the cursor and the view move one screen, the cursor keeping
/// its place on the screen and its column. With Shift the selection grows from where it started; without, it ends.
/// Ctrl with these keys switches tabs, so it is left alone.
fn page_keys(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, editor_id: egui::Id) {
    use egui::{Key, Modifiers};
    // Shift first: without it, Page Down also matches Shift+Page Down.
    let key = ui.ctx().input_mut(|i| {
        [(Modifiers::SHIFT, Key::PageDown, 1.0, true), (Modifiers::SHIFT, Key::PageUp, -1.0, true), (Modifiers::NONE, Key::PageDown, 1.0, false), (Modifiers::NONE, Key::PageUp, -1.0, false)]
            .into_iter()
            .find(|(mods, key, ..)| i.consume_key(*mods, *key))
            .map(|(_, _, dir, shift)| (dir, shift))
    });
    let Some((dir, shift)) = key else { return };
    let mut state = out.state.clone();
    let Some(range) = state.cursor.char_range() else { return };
    let page = ui.clip_rect().height() * dir;
    let now = out.galley.pos_from_cursor(range.primary);
    let x = range.h_pos.unwrap_or(now.left());
    let y = now.center().y + page;
    let at = if y < 0.0 {
        egui::text::CCursor::new(0)
    } else if y > out.galley.rect.bottom() {
        out.galley.end()
    } else {
        out.galley.cursor_from_pos(egui::vec2(x, y))
    };
    let secondary = if shift { range.secondary } else { at };
    state.cursor.set_char_range(Some(egui::text::CCursorRange { primary: at, secondary, h_pos: Some(x) }));
    state.store(ui.ctx(), editor_id);
    ui.scroll_with_delta_animation(egui::vec2(0.0, -page), egui::style::ScrollAnimation::none());
    ui.ctx().request_repaint();
}

/// How far past the edge, in points, the scrolling speeds up.
const DRAG_SCROLL_REACH: f32 = 200.0;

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
    let hint = crate::tr!("editor-lines-hint");
    let ops = [
        (crate::tr!("editor-sort"), Lines::Sort),
        (crate::tr!("editor-unique"), Lines::Unique),
        (crate::tr!("editor-reverse"), Lines::Reverse),
        (crate::tr!("editor-trim"), Lines::Trim),
    ];
    for (label, op) in ops {
        if ui.button(label).on_hover_text(&hint).clicked() {
            line_edit(app, &ctx, |t, s, e| Some(crate::edit::lines(t, s, e, op)));
            ui.close();
        }
    }
    ui.separator();
    let keys: [(String, &str, LineFn); 4] = [
        (crate::tr!("editor-duplicate"), "Ctrl+Shift+D", |t, s, e| Some(crate::edit::duplicate(t, s, e))),
        (crate::tr!("editor-delete"), "Ctrl+Shift+K", |t, s, e| Some(crate::edit::delete(t, s, e))),
        (crate::tr!("editor-move-up"), "Alt+Up", |t, s, e| crate::edit::move_lines(t, s, e, true)),
        (crate::tr!("editor-move-down"), "Alt+Down", |t, s, e| crate::edit::move_lines(t, s, e, false)),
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
        app.status = Some(crate::tr!("editor-no-secrets"));
        return;
    }
    let at = cursor(app, ctx).min(text.chars().count());
    app.session.text = text;
    set_cursor(app, ctx, at);
    app.session.mark_typing(super::now());
    app.focus_editor = true;
    app.status = Some(crate::tr!("editor-redacted", n = hidden));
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
        None => app.status = Some(crate::tr!("editor-nothing-to-paste")),
    }
}

/// Right-click menu of the preview: copy the selection as plain text, or the whole note.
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
                let copy_selection = egui::Button::new(crate::tr!("editor-copy-selection"));
                if ui.add_enabled(!selected.is_empty(), copy_selection).clicked() {
                    ctx.copy_text(super::preview::plain_text(&selected));
                    close = true;
                }
                if ui.button(crate::tr!("editor-copy-note")).clicked() {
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

/// Whether the typed project names one: empty, or `unknown` in any case, saves the note as `unknown`.
fn project_known(input: &str) -> bool {
    crate::naming::sanitize_project(input) != crate::naming::UNKNOWN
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
        .hint_text(crate::tr!("editor-project"));
    // Exact size, so the wrapping top bar can never squeeze it.
    let resp = ui.add_sized([PICKER_WIDTH, ui.spacing().interact_size.y], edit);
    // Only a note with text can land in `unknown` by accident.
    if asks_for_project(&app.picker.input, &app.session.text) && !resp.has_focus() {
        let stroke = egui::Stroke::new(1.0, ui.visuals().warn_fg_color);
        ui.painter().rect_stroke(resp.rect, ui.visuals().widgets.inactive.corner_radius, stroke, egui::StrokeKind::Inside);
    }
    let resp = resp
        .on_hover_text(crate::tr!("editor-project-hover"));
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


/// Font family list. System fonts are scanned when it first opens.
/// Menu with the text size and the font of the editor and preview.
fn text_menu(app: &mut SyspadApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if ui.button("A-").on_hover_text(crate::tr!("editor-smaller")).clicked() {
            app.change_font_size(-1.0);
        }
        ui.label(format!("{} {}", app.settings.font_size, crate::tr!("settings-points-unit")));
        if ui.button("A+").on_hover_text(crate::tr!("editor-larger")).clicked() {
            app.change_font_size(1.0);
        }
    });
    if ui.checkbox(&mut app.settings.line_numbers, crate::tr!("settings-line-numbers")).on_hover_text(crate::tr!("settings-line-numbers-check")).changed() {
        app.save_settings();
    }
    ui.separator();
    ui.horizontal(|ui| {
        use crate::settings::Theme;
        let mut theme = app.settings.theme;
        ui.label(crate::tr!("settings-theme"));
        ui.selectable_value(&mut theme, Theme::System, crate::tr!("settings-theme-system")).on_hover_text(crate::tr!("settings-theme-system-hover"));
        ui.selectable_value(&mut theme, Theme::Light, crate::tr!("settings-theme-light"));
        ui.selectable_value(&mut theme, Theme::Dark, crate::tr!("settings-theme-dark"));
        if theme != app.settings.theme {
            let ctx = ui.ctx().clone();
            app.set_theme(theme, &ctx);
        }
    });
    ui.separator();
    let current = app.settings.font_family.clone();
    let mut chosen = None;
    egui::ScrollArea::vertical().id_salt("font-family").max_height(300.0).show(ui, |ui| {
        if ui.selectable_label(current.is_none(), crate::tr!("settings-default-font")).clicked() {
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

#[cfg(test)]
mod tests {
    #[test]
    fn project_is_known_once_typed() {
        for unknown in ["", "  ", "unknown", "Unknown", " UNKNOWN ", "///"] {
            assert!(!super::project_known(unknown), "{unknown:?}");
        }
        for known in ["infra", "web 01", "unknown-db"] {
            assert!(super::project_known(known), "{known:?}");
        }
    }
}

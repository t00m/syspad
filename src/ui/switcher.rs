//! The list of open notes: every tab with its whole title, the last used first, found by typing a few letters.

use eframe::egui;

use super::{sidebar, SyspadApp};
use crate::session::Action;

const WIDTH: f32 = 440.0;

/// The open list: what is typed, which row is picked, and where its button is.
#[derive(Default)]
pub(super) struct Switcher {
    query: String,
    highlight: usize,
    /// Bring the picked row into view.
    follow: bool,
}

/// One open note in the list.
struct Row {
    id: u64,
    title: String,
    /// Under the title: the project and the time, or where the file is.
    about: String,
    unsaved: bool,
    active: bool,
}

pub(super) fn open(app: &mut SyspadApp) {
    // The note before this one is picked, so Ctrl+E and Enter go back and forth between two notes.
    app.switcher = Some(Switcher { highlight: 1, follow: true, ..Default::default() });
}

/// The open notes, the last used first.
fn rows(app: &SyspadApp) -> Vec<Row> {
    let mut order: Vec<usize> = (0..app.tabs.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((i == app.active, app.tabs[i].used)));
    let today = super::now().date();
    let row = |i: usize| {
        let s = app.tab_session(i);
        let about = match (&s.meta, s.outside()) {
            (Some(m), _) => format!("{} · {} {}", m.project, sidebar::day_label(m.timestamp.date(), today), m.timestamp.format("%H:%M")),
            (None, Some(path)) => path.display().to_string(),
            (None, None) => crate::tr!("tabs-not-saved-yet"),
        };
        Row { id: app.tabs[i].id, title: super::tabs::title(s), about, unsaved: s.is_dirty(), active: i == app.active }
    };
    order.into_iter().map(row).collect()
}

/// The button at the right end of the tabs: how many notes are open.
pub(super) fn button(ui: &mut egui::Ui, count: usize) -> egui::Response {
    let high = ui.spacing().interact_size.y + 2.0 * ui.spacing().button_padding.y;
    let label = crate::tr!("switcher-button", n = count);
    let text = format!("{count} {}", egui_phosphor::regular::CARET_DOWN);
    let resp = ui.add(egui::Button::new(text).min_size(egui::vec2(0.0, high)));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    resp.on_hover_text(format!("{label} (Ctrl+E)"))
}

/// Two lines: the title after a dot if it is not saved, then the project. A × closes it.
fn show_row(ui: &mut egui::Ui, row: &Row, picked: bool) -> (egui::Response, bool) {
    let (body, small) = (egui::TextStyle::Body.resolve(ui.style()), sidebar::second_font(ui));
    let (high, second) = ui.fonts_mut(|f| (f.row_height(&body), f.row_height(&small)));
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), high + second + 10.0), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, picked, &row.title));
    let v = ui.visuals().clone();
    let fill = match (picked, resp.hovered()) {
        (true, _) => v.selection.bg_fill,
        (_, true) => v.widgets.hovered.weak_bg_fill,
        _ => egui::Color32::TRANSPARENT,
    };
    let radius = v.widgets.inactive.corner_radius;
    // The note on screen has the outline it has in the notes list.
    let stroke = if row.active { v.selection.stroke } else { egui::Stroke::NONE };
    ui.painter().rect(rect, radius, fill, stroke, egui::StrokeKind::Inside);
    let on = |color: egui::Color32| if picked { v.selection.stroke.color } else { color };
    let inner = rect.shrink2(egui::vec2(8.0, 4.0));
    let close_at = egui::Rect::from_min_max(egui::pos2(inner.right() - 20.0, rect.top()), egui::pos2(inner.right(), rect.bottom()));
    let line = |ui: &egui::Ui, text: &str, font: egui::FontId, color: egui::Color32| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, on(color));
        job.wrap = egui::text::TextWrapping { max_width: inner.width() - 28.0, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let title = if row.unsaved { format!("• {}", row.title) } else { row.title.clone() };
    let title = line(ui, &title, body, v.text_color());
    let about = line(ui, &row.about, small, v.weak_text_color());
    ui.painter().galley(inner.min, title, v.text_color());
    ui.painter().galley(egui::pos2(inner.left(), inner.top() + high + 2.0), about, v.text_color());
    let close = egui::Button::new(egui::RichText::new("×").size(18.0).color(on(v.text_color()))).frame(false);
    let close = ui.place(close_at, close).on_hover_text(crate::tr!("tabs-close"));
    (resp, close.clicked())
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    // The question about unsaved text comes first.
    if app.session.pending.is_some() {
        return;
    }
    let Some(mut list) = app.switcher.take() else { return };
    let rows = rows(app);
    let found = crate::fuzzy::rank(&list.query, &rows, |r| format!("{} {}", r.title, r.about));
    let (up, down, enter, close) = ctx.input_mut(|i| {
        let down = i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::E);
        let close = i.consume_key(egui::Modifiers::COMMAND, egui::Key::W);
        (i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp), down, i.key_pressed(egui::Key::Enter), close)
    });
    let last = found.len().saturating_sub(1);
    list.highlight = list.highlight.min(last);
    if up {
        list.highlight = list.highlight.saturating_sub(1);
    }
    if down {
        list.highlight = (list.highlight + 1).min(last);
    }
    list.follow |= up || down;
    let mut go = None;
    let mut shut = None;
    let id = egui::Id::unique("switcher");
    // It hangs from its button, over a window that stays as it is.
    let place = app.switcher_at.unwrap_or(ctx.content_rect().right_top());
    let area = egui::Area::new(id).kind(egui::UiKind::Modal).sense(egui::Sense::hover()).order(egui::Order::Foreground);
    let area = area.pivot(egui::Align2::RIGHT_TOP).fixed_pos(place);
    let modal = egui::Modal::new(id).area(area).backdrop_color(egui::Color32::TRANSPARENT).show(ctx, |ui| {
        ui.set_width(WIDTH.min(ctx.content_rect().width() - 40.0));
        let edit = egui::TextEdit::singleline(&mut list.query).hint_text(crate::tr!("palette-note-hint")).desired_width(f32::INFINITY);
        let resp = ui.add(edit);
        resp.request_focus();
        if resp.changed() {
            list.highlight = 0;
            list.follow = true;
        }
        let room = (ctx.content_rect().bottom() - place.y - 70.0).max(80.0);
        egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            if found.is_empty() {
                ui.weak(crate::tr!("palette-no-note"));
            }
            for (n, &i) in found.iter().enumerate() {
                let (resp, closed) = show_row(ui, &rows[i], n == list.highlight);
                if n == list.highlight && list.follow {
                    resp.scroll_to_me(None);
                }
                if closed || resp.middle_clicked() || (close && n == list.highlight) {
                    shut = Some(rows[i].id);
                } else if resp.clicked() || (enter && n == list.highlight) {
                    go = Some(rows[i].id);
                }
            }
        });
    });
    list.follow = false;
    if let Some(id) = shut {
        app.request(Action::CloseTab(id), ctx);
        // It stays for the next one, unless nothing is left to choose from.
        if app.tabs.len() > 1 && !modal.should_close() {
            app.switcher = Some(list);
        }
    } else if let Some(id) = go {
        app.request(Action::Switch(id), ctx);
    } else if !modal.should_close() {
        app.switcher = Some(list);
    }
}

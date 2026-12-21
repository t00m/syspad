//! Find bar: looks for text inside the open note.

use std::ops::Range;

use eframe::egui;

use super::{editor, SyspadApp};
use crate::search::{escape, find_exact, locate, locate_regex, pattern, regex_all, regex_replacement, unescape};

const FIND_ID: &str = "find-in-note";

#[derive(Default)]
pub(super) struct Find {
    pub open: bool,
    pub query: String,
    focus: bool,
    /// Char range of the match the user is at.
    pub current: Option<Range<usize>>,
    /// Bring the current match into view.
    pub scroll: bool,
    /// The query is a regular expression.
    pub regex: bool,
    /// Why the query is not a valid pattern, in regex mode.
    pub error: Option<String>,
    /// Query, mode and text the matches belong to.
    key: (String, bool, String),
    matches: Vec<Range<usize>>,
    /// The replace row shows under the find row.
    pub replacing: bool,
    /// Text that takes the place of a match.
    pub with: String,
    focus_with: bool,
}

impl Find {
    /// Forgets the position, because another text is on screen.
    pub fn new_text(&mut self) {
        self.current = None;
        self.scroll = false;
    }

    /// Matches in the text. Searches again only if the text or the query changed.
    pub fn matches(&mut self, text: &str) -> &[Range<usize>] {
        if !self.open {
            return &[];
        }
        if self.key.0 != self.query || self.key.1 != self.regex || self.key.2 != text {
            self.error = None;
            self.matches = if self.regex {
                match pattern(&self.query) {
                    Ok(re) => regex_all(text, &re),
                    Err(e) => {
                        self.error = Some(e.to_string());
                        Vec::new()
                    }
                }
            } else {
                find_exact(text, &unescape(&self.query))
            };
            self.key = (self.query.clone(), self.regex, text.to_string());
            // Edits can move the match away.
            if self.current.as_ref().is_some_and(|c| !self.matches.contains(c)) {
                self.current = None;
            }
        }
        &self.matches
    }

    /// Gives the text that takes the place of a match, by its bytes. In regex mode, `$1` and `${name}` are its groups.
    fn replacer(&self) -> impl Fn(&str, Range<usize>) -> String + use<> {
        let with = unescape(&self.with);
        let re = self.regex.then(|| pattern(&self.query).ok()).flatten();
        move |text, bytes| match &re {
            Some(re) => regex_replacement(text, re, bytes, &with).unwrap_or_else(|| with.clone()),
            None => with.clone(),
        }
    }
}

impl SyspadApp {
    /// Opens the bar, or goes back to it with the old text selected.
    pub(super) fn open_find(&mut self) {
        self.find.open = true;
        self.find.focus = true;
    }

    /// Opens the bar with its replace row, and goes to the replace box.
    pub(super) fn open_replace(&mut self) {
        self.find.open = true;
        self.find.replacing = true;
        self.find.focus_with = !self.find.query.is_empty();
        self.find.focus = self.find.query.is_empty();
    }

    pub(super) fn close_find(&mut self) {
        self.find.open = false;
        self.find.replacing = false;
        self.find.new_text();
        self.focus_editor = true;
    }

    /// Goes to the match a search result row shows. With no match in the text, the bar closes.
    pub(super) fn show_match(&mut self, query: &str, ctx: &egui::Context) {
        let found = if self.sidebar.regex {
            pattern(query).ok().and_then(|re| locate_regex(&self.session.text, &re))
        } else {
            locate(&self.session.text, query)
        };
        let Some(range) = found else {
            self.find.open = false;
            self.find.new_text();
            return;
        };
        self.find.open = true;
        self.find.focus = false;
        // Escaped, so a line break, a backslash or a regex sign in the match finds it again.
        let found: String = self.session.text.chars().skip(range.start).take(range.len()).collect();
        self.find.query = if self.find.regex { regex::escape(&found) } else { escape(&found) };
        self.go_to(range, ctx);
    }

    fn go_to(&mut self, range: Range<usize>, ctx: &egui::Context) {
        // Nothing is selected, so typing never replaces the match.
        editor::set_cursor(self, ctx, range.start);
        self.find.current = Some(range);
        self.find.scroll = true;
    }

    /// Goes to the next or previous match, around the ends.
    pub(super) fn step_match(&mut self, forward: bool, ctx: &egui::Context) {
        let cursor = editor::cursor(self, ctx);
        let current = self.find.current.clone();
        let matches = self.find.matches(&self.session.text);
        // The current match itself is skipped; a match right at the cursor is not.
        let next = match (&current, forward) {
            (Some(c), true) => matches.iter().find(|m| m.start > c.start),
            (None, true) => matches.iter().find(|m| m.start >= cursor),
            (Some(c), false) => matches.iter().rfind(|m| m.start < c.start),
            (None, false) => matches.iter().rfind(|m| m.start < cursor),
        };
        let wrapped = if forward { matches.first() } else { matches.last() };
        if let Some(range) = next.or(wrapped).cloned() {
            self.go_to(range, ctx);
        }
    }

    /// Replaces the current match and goes to the next one. With no current match, goes to the next one first.
    pub(super) fn replace_one(&mut self, ctx: &egui::Context) {
        let Some(range) = self.find.current.clone().filter(|c| self.find.matches(&self.session.text).contains(c)) else {
            self.step_match(true, ctx);
            return;
        };
        let text = &self.session.text;
        let bytes = editor::byte_at(text, range.start)..editor::byte_at(text, range.end);
        let with = self.find.replacer()(text, bytes.clone());
        self.session.text.replace_range(bytes, &with);
        self.session.mark_typing(super::now());
        self.find.current = None;
        // The next match starts after the new text, so a replacement that holds the query is not found again.
        editor::set_cursor(self, ctx, range.start + with.chars().count());
        self.preview = false;
        let left = self.find.matches(&self.session.text).len();
        if left == 0 {
            self.status = Some(crate::tr!("find-replaced-last"));
        } else {
            self.step_match(true, ctx);
        }
    }

    /// Replaces every match of the note at once. Ctrl+Z takes it back in one step.
    pub(super) fn replace_all(&mut self, ctx: &egui::Context) {
        let matches = self.find.matches(&self.session.text).to_vec();
        if matches.is_empty() {
            self.status = Some(crate::tr!("find-nothing-to-replace"));
            return;
        }
        let at = editor::cursor(self, ctx);
        // Every new text is worked out on the note as it was, then put in from the end, so the ranges before stay right.
        let text = &self.session.text;
        let bytes: Vec<_> = matches.iter().map(|r| editor::byte_at(text, r.start)..editor::byte_at(text, r.end)).collect();
        let replace = self.find.replacer();
        let withs: Vec<_> = bytes.iter().map(|b| replace(text, b.clone())).collect();
        for (b, with) in bytes.into_iter().zip(withs).rev() {
            self.session.text.replace_range(b, &with);
        }
        self.session.mark_typing(super::now());
        self.find.new_text();
        editor::set_cursor(self, ctx, at.min(self.session.text.chars().count()));
        self.preview = false;
        self.focus_editor = true;
        let n = matches.len();
        self.status = Some(crate::tr!("find-replaced", n = n));
    }
}

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if !app.find.open {
        return;
    }
    let ctx = ui.ctx().clone();
    let mut step = None;
    let mut close = false;
    ui.horizontal(|ui| {
        let id = egui::Id::unique(FIND_ID);
        // Read before the text box takes the key.
        let (enter, shift) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.modifiers.shift));
        let edit = egui::TextEdit::singleline(&mut app.find.query).id(id).hint_text(crate::tr!("find-hint")).desired_width(200.0);
        let resp = ui.add(edit);
        if std::mem::take(&mut app.find.focus) {
            resp.request_focus();
            let mut state = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::select_all_str(&app.find.query)));
            state.store(&ctx, id);
        }
        if resp.changed() {
            // Stay at the first match from here on while the word grows.
            app.find.new_text();
            step = Some(true);
        }
        if resp.lost_focus() && enter {
            resp.request_focus();
            step = Some(!shift);
        }
        let current = app.find.current.clone();
        let matches = app.find.matches(&app.session.text);
        let at = current.and_then(|c| matches.iter().position(|m| *m == c));
        let count = match (at, matches.len()) {
            (_, 0) if app.find.query.is_empty() => String::new(),
            (_, 0) if app.find.error.is_some() => crate::tr!("find-invalid"),
            (_, 0) => crate::tr!("find-none"),
            (Some(i), n) => crate::tr!("find-position", at = i.saturating_add(1), n = n),
            (None, n) => crate::tr!("find-count", n = n),
        };
        if ui.button("<").on_hover_text(crate::tr!("find-previous")).clicked() {
            step = Some(false);
        }
        if ui.button(">").on_hover_text(crate::tr!("find-next")).clicked() {
            step = Some(true);
        }
        let label = ui.label(count);
        if let Some(error) = &app.find.error {
            label.on_hover_text(error);
        }
        let tip = if app.find.regex { crate::tr!("find-regex-off") } else { crate::tr!("find-regex-on") };
        if ui.selectable_label(app.find.regex, ".*").on_hover_text(tip).clicked() {
            app.find.regex = !app.find.regex;
            app.find.new_text();
            step = Some(true);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button(crate::tr!("close")).on_hover_text(crate::tr!("find-close-hover")).clicked();
            let tip = if app.find.replacing { crate::tr!("find-hide-replace") } else { crate::tr!("find-replace-hover") };
            if ui.selectable_label(app.find.replacing, crate::tr!("find-replace-toggle")).on_hover_text(tip).clicked() {
                app.find.replacing = !app.find.replacing;
                app.find.focus_with = app.find.replacing;
            }
        });
    });
    let (mut one, mut all) = (false, false);
    if app.find.replacing {
        ui.horizontal(|ui| {
            let id = egui::Id::unique("replace-in-note");
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            let edit = egui::TextEdit::singleline(&mut app.find.with).id(id).hint_text(crate::tr!("find-with")).desired_width(200.0);
            let resp = ui.add(edit);
            if std::mem::take(&mut app.find.focus_with) {
                resp.request_focus();
            }
            if resp.lost_focus() && enter {
                resp.request_focus();
                one = true;
            }
            let none = app.find.matches(&app.session.text).is_empty();
            one |= ui.add_enabled(!none, egui::Button::new(crate::tr!("find-replace"))).on_hover_text(crate::tr!("find-replace-one-hover")).clicked();
            all = ui.add_enabled(!none, egui::Button::new(crate::tr!("find-replace-all"))).on_hover_text(crate::tr!("find-replace-all-hover")).clicked();
        });
    }
    ui.separator();
    if let Some(forward) = step {
        app.step_match(forward, &ctx);
    }
    if one {
        app.replace_one(&ctx);
    }
    if all {
        app.replace_all(&ctx);
    }
    if close {
        app.close_find();
    }
}

/// Marks the matches in view over the text of the editor.
pub(super) fn paint(find: &mut Find, text: &str, ui: &egui::Ui, out: &egui::text_edit::TextEditOutput) {
    let current = find.current.clone();
    let matches = find.matches(text);
    if matches.is_empty() {
        return;
    }
    let view = ui.clip_rect();
    let mut start = 0;
    for row in &out.galley.rows {
        let chars = row.char_count_excluding_newline().0;
        let area = row.rect().translate(out.galley_pos.to_vec2());
        if area.top() > view.bottom() {
            break;
        }
        if area.bottom() >= view.top() {
            let first = matches.partition_point(|m| m.end <= start);
            for m in matches[first..].iter().take_while(|m| m.start < start + chars) {
                let x = |i: usize| area.left() + row.x_offset((i - start).into());
                let xs = x(m.start.max(start))..=x(m.end.min(start + chars));
                let rect = egui::Rect::from_x_y_ranges(xs, area.y_range());
                ui.painter().rect_filled(rect, 2.0, mark_color(ui, current.as_ref() == Some(m)));
            }
        }
        start += chars + usize::from(row.ends_with_newline);
    }
}

/// Translucent, because it is painted over the text.
pub(super) fn mark_color(ui: &egui::Ui, current: bool) -> egui::Color32 {
    ui.visuals().warn_fg_color.gamma_multiply(if current { 0.5 } else { 0.2 })
}

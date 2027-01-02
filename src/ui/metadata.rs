//! The Note's metadata editor: a panel at the right of the note that fills in its metadata,
//! suggests values used in other notes and checks the KB4IT rules.

use eframe::egui;

use super::SyspadApp;
use crate::metadata::{self as meta, Kind};
use crate::search::MetaFilter;

/// Width of the panel when it first opens.
const WIDTH: f32 = 380.0;
/// Most suggestions shown under a field.
const SUGGESTIONS: usize = 10;
#[cfg(test)]
pub(super) const TITLE: &str = "Note's metadata";

#[derive(Default)]
pub(super) struct Panel {
    /// The field being typed in, and its text as typed: spaces and commas stay until the next field.
    draft: Option<(String, String)>,
    /// Name typed for a new property.
    new_key: String,
    /// Kind of document for Add metadata.
    kind: Option<Kind>,
    /// Field to put the cursor in on the next frame.
    focus: Option<String>,
    /// In the preview, the pane shows the editor instead of the values to read.
    editing: bool,
    /// The field whose list has a highlighted entry, and which one.
    lit: Option<(String, usize)>,
    /// The fields in the order shown, for Tab and Shift+Tab.
    order: Vec<String>,
    /// The field whose suggestions stay hidden after a value was taken, until its text changes.
    hidden: Option<String>,
    /// The note the pane was asked for although it has no front matter, so Add metadata shows.
    forced: Option<NoteKey>,
}

impl Panel {
    /// Another note shows: its values are read first, and nothing typed in the old one carries over.
    pub(super) fn leave(&mut self) {
        self.editing = false;
        self.draft = None;
        self.lit = None;
        self.hidden = None;
        self.focus = None;
    }
}

/// Which note is open: its file, or none for a new one, and its timestamp.
type NoteKey = (Option<std::path::PathBuf>, chrono::NaiveDateTime);

fn note_key(app: &SyspadApp) -> NoteKey {
    (app.session.meta.as_ref().map(|m| m.path.clone()), app.session.timestamp)
}

/// Whether the note has front matter with at least one property, filled or not.
fn has_metadata(text: &str) -> bool {
    meta::find(text).is_some_and(|m| !m.fields.is_empty())
}

/// Whether the open text can have metadata: any note, and a Markdown file elsewhere.
pub(super) fn applies(app: &SyspadApp) -> bool {
    app.session.outside().is_none_or(super::outside::is_markdown)
}

/// Whether the pane shows: the setting is on, and the note has metadata or the pane was asked for on this note.
fn visible(app: &SyspadApp) -> bool {
    app.settings.metadata && applies(app) && (has_metadata(&app.session.text) || app.meta_panel.forced.as_ref() == Some(&note_key(app)))
}

/// The key that stands for the Add property box in `Panel::focus` and the Tab order.
const NEW_PROPERTY: &str = "";

/// Keeps Tab and the arrows for the metadata fields, which use them for their lists and the Tab order.
const KEYS: egui::EventFilter = egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: false };

impl Panel {
    /// The highlighted entry of the list of `key`.
    fn lit(&self, key: &str) -> Option<usize> {
        self.lit.as_ref().filter(|(k, _)| k == key).map(|(_, i)| *i)
    }
}

/// Tab and Shift+Tab in the focused field `key`: the next or previous field gets the focus, going round.
fn tab_keys(app: &mut SyspadApp, ui: &egui::Ui, key: &str) -> bool {
    // Shift+Tab first: a key asked for without Shift also matches it with Shift.
    let back = ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab));
    let next = !back && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab));
    if !next && !back {
        return false;
    }
    let mut ring = app.meta_panel.order.clone();
    ring.push(NEW_PROPERTY.to_string());
    let at = ring.iter().position(|k| k == key).unwrap_or(0);
    let to = if next { (at + 1) % ring.len() } else { (at + ring.len() - 1) % ring.len() };
    app.meta_panel.focus = Some(ring[to].clone());
    app.meta_panel.lit = None;
    true
}

/// Gives the cursor back to the text box of `key` at the end of `text` on the next frame, after Enter or a
/// click took it away: a press outside the box drops the focus at the end of this one.
fn cursor_to_end(app: &mut SyspadApp, ui: &egui::Ui, key: &str, id: egui::Id, text: &str) {
    let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
    let end = egui::text::CCursor::new(text.chars().count());
    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
    state.store(ui.ctx(), id);
    app.meta_panel.focus = Some(key.to_string());
}

/// Up and Down in the focused field `key` whose list has `len` entries: moves the highlight, no wrap.
fn arrow_keys(app: &mut SyspadApp, ui: &egui::Ui, key: &str, len: usize, start: Option<usize>) -> bool {
    let (down, up) = ui.input_mut(|i| {
        (i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown), i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp))
    });
    if (!down && !up) || len == 0 {
        return down || up;
    }
    let current = app.meta_panel.lit(key).or(start).map_or(-1, |i| i as i64);
    // Down from nothing reaches the first entry, as Up from nothing does.
    let next = if current < 0 { 0 } else { (current + if down { 1 } else { -1 }).clamp(0, len as i64 - 1) };
    app.meta_panel.lit = Some((key.to_string(), next as usize));
    true
}

/// The Metadata button and Ctrl+M. A shown pane closes, which turns the setting off. A hidden one shows for this note,
/// with Add metadata when the note has none, and the setting goes on.
pub(super) fn toggle(app: &mut SyspadApp) {
    if !applies(app) {
        return;
    }
    if visible(app) {
        app.settings.metadata = false;
        app.meta_panel.forced = None;
    } else {
        app.settings.metadata = true;
        app.meta_panel.forced = Some(note_key(app));
    }
    app.save_settings();
}

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    // A find match in the front matter shows the pane while it is current, whatever the setting.
    let hit = if app.preview { found_key(app) } else { None };
    let shows = visible(app) || hit.is_some();
    let mut open = shows;
    let panel = egui::Panel::right("metadata").resizable(true).default_size(app.layout.metadata.unwrap_or(WIDTH)).min_size(220.0);
    let preview = app.preview;
    if !preview {
        app.meta_panel.editing = false;
    }
    let mut picked = None;
    let mut start = false;
    let shown = panel.show_collapsible(ui, &mut open, |ui| {
        ui.horizontal(|ui| {
            ui.heading(crate::tr!("meta-title"));
            if preview {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    edit_button(ui, &mut app.meta_panel.editing);
                    if crate::runbook::is_procedure(&app.session.text) && change_button(ui) {
                        start = true;
                    }
                });
            }
        });
        egui::ScrollArea::vertical().id_salt("metadata").show(ui, |ui| {
            if preview && !app.meta_panel.editing {
                picked = read_only(ui, &app.session.text, hit.as_deref(), app.find.scroll, &app.sidebar.meta_filters);
            } else {
                body(app, ui);
            }
        });
    });
    if let Some(shown) = shown.filter(|_| open) {
        app.layout.metadata = Some(shown.response.rect.width());
    }
    if let Some((key, value)) = picked {
        filter_notes(app, &key, &value);
    }
    if start {
        app.start_change();
    }
    // Dragging the edge can close or open it too.
    if hit.is_none() && open != shows {
        app.settings.metadata = open;
        app.save_settings();
    }
}

/// Edit switches the pane to the editor while the note stays in the preview. Done switches back.
fn edit_button(ui: &mut egui::Ui, editing: &mut bool) {
    use egui_phosphor::regular as ph;
    let (icon, label, hover) = if *editing {
        (ph::CHECK, crate::tr!("meta-done"), crate::tr!("meta-done-hover"))
    } else {
        (ph::PENCIL_SIMPLE, crate::tr!("meta-edit"), crate::tr!("meta-edit-hover"))
    };
    if ui.button(format!("{icon} {label}")).on_hover_text(hover).clicked() {
        *editing = !*editing;
    }
}

/// A procedure offers to start a Change record that runs it.
fn change_button(ui: &mut egui::Ui) -> bool {
    use egui_phosphor::regular as ph;
    ui.button(format!("{} {}", ph::PLAY, crate::tr!("meta-start-change"))).on_hover_text(crate::tr!("meta-start-change-hover")).clicked()
}

impl SyspadApp {
    /// Opens a new Change record for the open procedure, in its project. It is saved like any new note.
    pub(super) fn start_change(&mut self) {
        let text = self.session.text.clone();
        if !crate::runbook::is_procedure(&text) {
            return;
        }
        let file = self.session.meta.as_ref().and_then(|m| m.path.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let project = self.session.project.clone();
        let record = crate::runbook::change_from(&text, &file, super::now());
        self.new_note();
        self.picker = super::picker_for(&project);
        self.session.project = project;
        self.session.text = record;
        self.session.mark_typing(super::now());
        self.preview = true;
        self.status = Some(crate::tr!("meta-change-started"));
    }
}

/// Key of the front matter line that holds the current find match.
fn found_key(app: &SyspadApp) -> Option<String> {
    let current = app.find.current.as_ref()?;
    let text = &app.session.text;
    let at = super::editor::byte_at(text, current.start);
    let (pairs, range) = crate::markdown::front_matter(text)?;
    if !range.contains(&at) {
        return None;
    }
    // A value on more than one line belongs to the key above it.
    let mut key = None;
    let mut start = range.start;
    for line in text[range].split_inclusive('\n') {
        if let Some((k, _)) = line.split_once(':')
            && pairs.iter().any(|(p, _)| p == k.trim())
        {
            key = Some(k.trim().to_string());
        }
        if at < start + line.len() {
            return key;
        }
        start += line.len();
    }
    None
}

/// The preview's pane: the front matter as the preview reads it, to read and copy, not to edit.
/// The row of `hit` gets the tint of a find match, and comes into view when `scroll` asks.
fn read_only(ui: &mut egui::Ui, text: &str, hit: Option<&str>, scroll: bool, filters: &[MetaFilter]) -> Option<MetaFilter> {
    let Some((pairs, _)) = crate::markdown::front_matter(text) else {
        ui.label(crate::tr!("meta-none"));
        ui.weak(crate::tr!("meta-preview-off"));
        return None;
    };
    let props = meta::properties(text);
    let weak = ui.visuals().weak_text_color();
    let mut picked = None;
    egui::Grid::new("metadata-read-only").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        for (key, value) in &pairs {
            let k = ui.label(egui::RichText::new(key).color(weak));
            let values = props.iter().find(|(p, _)| p == key).map(|(_, vs)| vs.as_slice()).unwrap_or_default();
            let v = if super::sidebar::unfiltered(key) || values.is_empty() {
                ui.add(egui::Label::new(value).wrap())
            } else {
                let (r, clicked) = value_links(ui, key, values, filters, k.rect.height());
                if picked.is_none() {
                    picked = clicked;
                }
                r
            };
            if hit == Some(key.as_str()) {
                let row = k.rect.union(v.rect).expand(2.0);
                ui.painter().rect_filled(row, 2.0, super::find::mark_color(ui, true));
                if scroll {
                    ui.scroll_to_rect(row, Some(egui::Align::Center));
                }
            }
            ui.end_row();
        }
    });
    picked
}

/// The values of a property as links. A click filters the notes by that value. A value in use is bold.
/// `height` is the height of a line of text, the row height that lines them up with the property name.
fn value_links(ui: &mut egui::Ui, key: &str, values: &[String], filters: &[MetaFilter], height: f32) -> (egui::Response, Option<MetaFilter>) {
    let mut picked = None;
    let r = ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = height;
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal_wrapped(|ui| {
            for (n, value) in values.iter().enumerate() {
                if n > 0 {
                    ui.label(", ");
                }
                let active = filters.iter().any(|(k, v)| k == key && v.to_lowercase() == value.to_lowercase());
                let link = ui.visuals().hyperlink_color;
                let text = if active { egui::RichText::new(value).strong().color(link) } else { egui::RichText::new(value) };
                let hover = crate::tr!("meta-filter-hover", key = key.to_string(), value = value.clone());
                if ui.link(text).on_hover_text(hover).clicked() {
                    picked = Some((key.to_string(), value.clone()));
                }
            }
        });
    });
    (r.response, picked)
}

/// Adds a filter on this value to the Notes view and shows that view.
fn filter_notes(app: &mut SyspadApp, key: &str, value: &str) {
    super::sidebar::show_view(app, super::sidebar::Tab::Notes);
    app.sidebar.add_filter(key, value);
}

/// Changes the note text, and counts it as typing.
fn change(app: &mut SyspadApp, edit: impl FnOnce(&mut String)) {
    let before = app.session.text.clone();
    edit(&mut app.session.text);
    if app.session.text != before {
        app.session.mark_typing(super::now());
    }
}

fn body(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let Some(block) = meta::find(&app.session.text) else {
        add_metadata(app, ui);
        return;
    };
    fields(app, ui, &block);
    ui.add_space(4.0);
    new_property(app, ui, &block);
    ui.separator();
    checks(app, ui);
}

fn add_metadata(app: &mut SyspadApp, ui: &mut egui::Ui) {
    ui.label(crate::tr!("meta-none"));
    ui.label(crate::tr!("meta-about"));
    ui.add_space(4.0);
    let kind = app.meta_panel.kind.unwrap_or(Kind::Procedure);
    let mut chosen = kind;
    ui.horizontal(|ui| {
        let label = ui.label(crate::tr!("meta-kind"));
        egui::ComboBox::from_id_salt("metadata-kind")
            .selected_text(kind.name())
            .show_ui(ui, |ui| {
                for k in Kind::ALL {
                    ui.selectable_value(&mut chosen, k, k.name()).on_hover_text(kind_hint(k));
                }
            })
            .response
            .labelled_by(label.id);
    });
    app.meta_panel.kind = Some(chosen);
    ui.weak(kind_hint(chosen));
    if ui.button(crate::tr!("meta-add")).on_hover_text(crate::tr!("meta-add-hover")).clicked() {
        let author = app.dictionary.most_used("Author").unwrap_or_default();
        change(app, |t| meta::add(t, chosen, &author, super::now()));
    }
}

fn kind_hint(k: Kind) -> String {
    match k {
        Kind::Procedure => crate::tr!("meta-kind-procedure"),
        Kind::Note => crate::tr!("meta-kind-note"),
        Kind::Post => crate::tr!("meta-kind-post"),
        Kind::Report => crate::tr!("meta-kind-report"),
        Kind::Change => crate::tr!("meta-kind-change"),
        Kind::Incident => crate::tr!("meta-kind-incident"),
        Kind::Task => crate::tr!("meta-kind-task"),
        Kind::Meeting => crate::tr!("meta-kind-meeting"),
    }
}

/// The properties, mandatory ones always shown, in alphabetical order.
fn fields(app: &mut SyspadApp, ui: &mut egui::Ui, block: &meta::Metadata) {
    let mut keys: Vec<String> = meta::MANDATORY.iter().map(|k| k.to_string()).collect();
    for f in &block.fields {
        if !keys.contains(&f.key) {
            keys.push(f.key.clone());
        }
    }
    keys.sort_by_key(|k| k.to_lowercase());
    app.meta_panel.order.clone_from(&keys);
    // Values take what the names and the buttons leave.
    let width = (ui.available_width() - 150.0).max(140.0);
    let mut removed = None;
    egui::Grid::new("metadata-fields").num_columns(3).spacing([8.0, 6.0]).min_col_width(0.0).show(ui, |ui| {
        for key in &keys {
            let field = block.get(key);
            let value = field.map(|f| f.values().join(", ")).unwrap_or_default();
            let mandatory = meta::MANDATORY.contains(&key.as_str());
            let label = egui::RichText::new(key.as_str());
            let label = if mandatory && value.is_empty() { label.color(ui.visuals().warn_fg_color) } else { label };
            let label = ui.label(label);
            let label = if mandatory { label.on_hover_text(crate::tr!("meta-required")) } else { label };
            match meta::closed(key) {
                Some(list) => choice(app, ui, key, &value, list, width, label.id),
                None => text_field(app, ui, key, &value, width, label.id),
            }
            if key == "Date" {
                if ui.small_button(crate::tr!("meta-now")).on_hover_text(crate::tr!("meta-now-hover")).clicked() {
                    let record = Kind::of(block.get("Category").map(|f| f.value.as_str()), block.get("WorkType").map(|f| f.value.as_str()))
                        .is_some_and(Kind::record);
                    let date = super::now().format(if record { "%Y-%m-%d %H:%M" } else { "%Y-%m-%d" }).to_string();
                    change(app, |t| {
                        meta::set(t, "Date", &date);
                    });
                }
            } else if !mandatory {
                let button = ui.small_button("✖");
                // Screen readers say what the cross does.
                let name = crate::tr!("meta-remove", key = key.clone());
                button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
                if button.on_hover_text(&name).clicked() {
                    removed = Some(key.clone());
                }
            } else {
                ui.label("");
            }
            ui.end_row();
        }
    });
    if let Some(key) = removed {
        change(app, |t| {
            meta::remove(t, &key);
        });
    }
}

/// A property with a closed list of values. Category and WorkType keep each other in step.
fn choice(app: &mut SyspadApp, ui: &mut egui::Ui, key: &str, value: &str, list: &[&str], width: f32, label: egui::Id) {
    let mut chosen = None;
    let shown = if value.is_empty() { crate::tr!("sidebar-choose") } else { value.to_string() };
    let salt = ("metadata-choice", key);
    // The id egui gives the dropdown, and its popup's, as in `sidebar::repo_picker`.
    let id = ui.make_persistent_id(egui::IdSalt::new(salt));
    let popup = id.with("popup");
    let ctx = ui.ctx().clone();
    let open = egui::Popup::is_id_open(&ctx, popup);
    let current = list.iter().position(|v| *v == value);
    if !open && app.meta_panel.lit(key).is_some() {
        app.meta_panel.lit = None;
    }
    if app.meta_panel.focus.as_deref() == Some(key) {
        app.meta_panel.focus = None;
        ui.memory_mut(|m| m.request_focus(id));
    }
    if ui.memory(|m| m.has_focus(id)) {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { escape: open, ..KEYS }));
        if tab_keys(app, ui, key) {
            egui::Popup::close_id(&ctx, popup);
        } else if open {
            arrow_keys(app, ui, key, list.len(), current);
            // Enter and Space also click the dropdown, which closes the list.
            if ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)) {
                chosen = app.meta_panel.lit(key).or(current).map(|i| list[i]);
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                egui::Popup::close_id(&ctx, popup);
            }
        } else if arrow_keys(app, ui, key, 0, None) {
            egui::Popup::open_id(&ctx, popup);
        }
    }
    let lit = app.meta_panel.lit(key).or(current);
    let combo = egui::ComboBox::from_id_salt(salt)
        .selected_text(shown)
        .width(width)
        .show_ui(ui, |ui| {
            for (i, v) in list.iter().enumerate() {
                if ui.selectable_label(Some(i) == lit, *v).clicked() {
                    chosen = Some(*v);
                }
            }
        })
        .response
        .labelled_by(label);
    // A click does not give a button the focus in egui; the list opened with the mouse takes the keys too.
    if combo.clicked() || chosen.is_some() {
        combo.request_focus();
    }
    if let Some(v) = chosen.filter(|v| *v != value) {
        change(app, |t| {
            meta::set_paired(t, key, v);
        });
    }
}

fn hint(key: &str) -> String {
    match key {
        key if meta::TEXT_KEYS.contains(&key) => String::new(),
        key if meta::is_date(key) => "YYYY-MM-DD HH:MM".to_string(),
        "Tag" => crate::tr!("meta-hint-tag"),
        _ => crate::tr!("meta-hint-list"),
    }
}

/// A free property, with the values other notes use as suggestions.
fn text_field(app: &mut SyspadApp, ui: &mut egui::Ui, key: &str, value: &str, width: f32, label: egui::Id) {
    let id = egui::Id::unique(("metadata-field", key));
    let mut text = match &app.meta_panel.draft {
        Some((k, t)) if k == key => t.clone(),
        _ => value.to_string(),
    };
    // The suggestions shown last frame, for the arrow keys, which must be taken before the text box moves its cursor.
    let suggests = !meta::TEXT_KEYS.contains(&key) && !meta::is_date(key);
    let mut listed = false;
    if ui.memory(|m| m.has_focus(id)) && !tab_keys(app, ui, key) && suggests {
        let shown = suggestions(app, key, &text).0;
        listed = !shown.is_empty() && app.meta_panel.hidden.as_deref() != Some(key);
        arrow_keys(app, ui, key, shown.len(), None);
        // Escape closes the list and the cursor stays; with no list, it leaves the field as before.
        if listed && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            app.meta_panel.hidden = Some(key.to_string());
            app.meta_panel.lit = None;
        }
    }
    let keys = egui::EventFilter { escape: listed, ..KEYS };
    let edit = egui::TextEdit::singleline(&mut text).id(id).hint_text(hint(key)).desired_width(width).event_filter(keys);
    let resp = ui.add(edit).labelled_by(label);
    if resp.gained_focus() || resp.changed() {
        app.meta_panel.lit = None;
    }
    if resp.changed() && app.meta_panel.hidden.as_deref() == Some(key) {
        app.meta_panel.hidden = None;
    }
    // Not while the mouse button is down or let go: a click outside the box drops the focus again.
    let mouse = ui.input(|i| i.pointer.any_down() || i.pointer.any_released());
    if app.meta_panel.focus.as_deref() == Some(key) && !mouse {
        app.meta_panel.focus = None;
        resp.request_focus();
    }
    if resp.changed() {
        app.meta_panel.draft = Some((key.to_string(), text.clone()));
        change(app, |t| {
            meta::set(t, key, &text);
        });
    } else if resp.has_focus() && app.meta_panel.draft.as_ref().is_none_or(|(k, _)| k != key) {
        app.meta_panel.draft = Some((key.to_string(), text.clone()));
    }
    if resp.lost_focus() && app.meta_panel.draft.as_ref().is_some_and(|(k, _)| k == key) {
        app.meta_panel.draft = None;
    }
    if !suggests {
        return;
    }
    let (options, done) = suggestions(app, key, &text);
    let lit = app.meta_panel.lit(key);
    let mut chosen = None;
    // Enter takes the highlighted suggestion; without one, the typed text stays. The cursor stays in the field.
    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        chosen = lit.and_then(|i| options.get(i).cloned());
        app.meta_panel.lit = None;
        app.meta_panel.hidden = Some(key.to_string());
        cursor_to_end(app, ui, key, id, &text);
    }
    let open = resp.has_focus() && !options.is_empty() && app.meta_panel.hidden.as_deref() != Some(key);
    egui::Popup::from_response(&resp).open(open).width(resp.rect.width()).show(|ui| {
        for (i, o) in options.iter().enumerate() {
            // Picked on press: the press takes focus from the text box and closes this popup.
            let item = ui.add(egui::Button::selectable(Some(i) == lit, o.as_str()).truncate());
            if item.clicked() || (item.hovered() && ui.input(|i| i.pointer.primary_pressed())) {
                chosen = Some(o.clone());
            }
        }
    });
    if let Some(o) = chosen {
        let new = if done.trim().is_empty() { o } else { format!("{}, {o}", done.trim_end()) };
        app.meta_panel.hidden = Some(key.to_string());
        cursor_to_end(app, ui, key, id, &new);
        app.meta_panel.draft = None;
        change(app, |t| {
            meta::set(t, key, &new);
        });
    }
}

/// The suggestions for the value being typed after the last comma, none once it is typed in full, and the values before it.
fn suggestions(app: &SyspadApp, key: &str, text: &str) -> (Vec<String>, String) {
    let (done, typed) = text.rsplit_once(',').map_or(("", text), |(d, t)| (d, t));
    let taken = meta::split_values(key, done);
    let options: Vec<String> = app.dictionary.suggest(key, typed, &taken).into_iter().take(SUGGESTIONS).collect();
    let exact = options.len() == 1 && options[0] == typed.trim();
    (if exact { Vec::new() } else { options }, done.to_string())
}

/// Adds a property that is not in the list yet.
fn new_property(app: &mut SyspadApp, ui: &mut egui::Ui, block: &meta::Metadata) {
    let taken: Vec<String> = block.fields.iter().map(|f| f.key.clone()).chain(meta::MANDATORY.iter().map(|k| k.to_string())).collect();
    let mut add = None;
    let options_for = |app: &SyspadApp| -> Vec<String> {
        let typed = app.meta_panel.new_key.trim();
        let options: Vec<String> = app.dictionary.suggest_keys(typed, &taken).into_iter().take(SUGGESTIONS).collect();
        if options.len() == 1 && options[0] == typed { Vec::new() } else { options }
    };
    let id = egui::Id::unique("metadata-new-property");
    ui.horizontal(|ui| {
        let label = ui.label(crate::tr!("meta-add-property"));
        let mut listed = false;
        if ui.memory(|m| m.has_focus(id)) && !tab_keys(app, ui, NEW_PROPERTY) {
            let len = options_for(app).len();
            listed = len > 0 && app.meta_panel.hidden.as_deref() != Some(NEW_PROPERTY);
            arrow_keys(app, ui, NEW_PROPERTY, len, None);
            if listed && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                app.meta_panel.hidden = Some(NEW_PROPERTY.to_string());
                app.meta_panel.lit = None;
            }
        }
        let edit = egui::TextEdit::singleline(&mut app.meta_panel.new_key)
            .id(id)
            .hint_text(crate::tr!("meta-property-hint"))
            .desired_width(140.0)
            .event_filter(egui::EventFilter { escape: listed, ..KEYS });
        let resp = ui.add(edit).labelled_by(label.id);
        if resp.gained_focus() || resp.changed() {
            app.meta_panel.lit = None;
        }
        if resp.changed() && app.meta_panel.hidden.as_deref() == Some(NEW_PROPERTY) {
            app.meta_panel.hidden = None;
        }
        if app.meta_panel.focus.as_deref() == Some(NEW_PROPERTY) {
            app.meta_panel.focus = None;
            resp.request_focus();
        }
        let typed = app.meta_panel.new_key.trim().to_string();
        let options = options_for(app);
        let lit = app.meta_panel.lit(NEW_PROPERTY);
        let open = resp.has_focus() && !options.is_empty() && app.meta_panel.hidden.as_deref() != Some(NEW_PROPERTY);
        egui::Popup::from_response(&resp).open(open).width(160.0).show(|ui| {
            for (i, o) in options.iter().enumerate() {
                let item = ui.add(egui::Button::selectable(Some(i) == lit, o.as_str()).truncate());
                if item.clicked() || (item.hovered() && ui.input(|i| i.pointer.primary_pressed())) {
                    add = Some(o.clone());
                }
            }
        });
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter && let Some(o) = lit.and_then(|i| options.get(i)) {
            add = Some(o.clone());
            app.meta_panel.lit = None;
        }
        let button = ui.add_enabled(!typed.is_empty() && !typed.contains(':'), egui::Button::new(crate::tr!("meta-add-button")));
        if add.is_none() && (button.clicked() || enter) && !typed.is_empty() && !typed.contains(':') {
            add = Some(typed);
        }
    });
    if let Some(key) = add {
        app.meta_panel.new_key.clear();
        change(app, |t| {
            if meta::find(t).is_some_and(|m| m.get(&key).is_none()) {
                meta::set(t, &key, "");
            }
        });
        app.meta_panel.draft = None;
        app.meta_panel.focus = Some(key);
    }
}

/// The rules the metadata breaks, each with its fix when a program can make it.
fn checks(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let products = app.dictionary.products();
    let ctx = meta::Context { now: super::now(), products: &products };
    let issues = meta::check(&app.session.text, &ctx);
    if issues.is_empty() {
        ui.label(crate::tr!("meta-ok"));
        return;
    }
    let rules = issues.iter().filter(|i| !i.advice).count();
    let fixable = issues.iter().filter(|i| i.fix.is_some()).count();
    let mut apply = None;
    let mut all = false;
    ui.horizontal(|ui| {
        ui.strong(crate::tr!("meta-checks", rules = rules, tips = issues.len().saturating_sub(rules)));
        if fixable > 0 && ui.button(crate::tr!("meta-fix-all")).on_hover_text(crate::tr!("meta-fix-all-hover")).clicked() {
            all = true;
        }
    });
    for (n, issue) in issues.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            if issue.advice {
                ui.weak(crate::tr!("meta-tip"));
            } else {
                ui.colored_label(ui.visuals().warn_fg_color, "⚠");
            }
            ui.label(&issue.text);
            if let Some(fix) = &issue.fix
                && ui.small_button(&fix.label).clicked()
            {
                apply = Some(n);
            }
        });
    }
    if all {
        change(app, |t| {
            meta::fix_all(t, &ctx);
        });
    } else if let Some(fix) = apply.and_then(|n| issues[n].fix.clone()) {
        change(app, |t| meta::apply(t, &fix));
    }
}

/// Forgets the sidebar filters on a property or value that no note uses anymore.
pub(super) fn forget_missing(app: &mut SyspadApp) {
    let d = &app.dictionary;
    let s = &mut app.sidebar;
    if s.meta_key.as_ref().is_some_and(|k| !d.properties.contains_key(k)) {
        s.meta_key = None;
    }
    // The filter ignores case, so a value counts as used in any case.
    let known = |(k, v): &MetaFilter| d.properties.get(k).is_some_and(|p| p.values.keys().any(|u| u.to_lowercase() == v.to_lowercase()));
    s.meta_filters.retain(known);
}

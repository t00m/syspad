//! The Note's metadata editor: a panel at the right of the note that fills in its metadata,
//! suggests values used in other notes and checks the KB4IT rules.

use eframe::egui;

use super::SyspadApp;
use crate::metadata::{self as meta, Kind};

/// Width of the panel when it first opens.
const WIDTH: f32 = 380.0;
/// Most suggestions shown under a field.
const SUGGESTIONS: usize = 10;
pub(super) const TITLE: &str = "Note's metadata";
const NO_METADATA: &str = "This note has no metadata.";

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
}

/// Opens or closes the editor, and remembers it.
pub(super) fn toggle(app: &mut SyspadApp) {
    app.settings.metadata = !app.settings.metadata;
    app.save_settings();
}

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    // A find match in the front matter shows the pane while it is current, whatever the setting.
    let hit = if app.preview { found_key(app) } else { None };
    let mut open = app.settings.metadata || hit.is_some();
    let panel = egui::Panel::right("metadata").resizable(true).default_size(WIDTH).min_size(220.0);
    let preview = app.preview;
    panel.show_collapsible(ui, &mut open, |ui| {
        ui.heading(TITLE);
        egui::ScrollArea::vertical().id_salt("metadata").show(ui, |ui| {
            if preview {
                read_only(ui, &app.session.text, hit.as_deref(), app.find.scroll);
            } else {
                body(app, ui);
            }
        });
    });
    // Dragging the edge can close or open it too.
    if hit.is_none() && open != app.settings.metadata {
        app.settings.metadata = open;
        app.save_settings();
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
fn read_only(ui: &mut egui::Ui, text: &str, hit: Option<&str>, scroll: bool) {
    let Some((pairs, _)) = crate::markdown::front_matter(text) else {
        ui.label(NO_METADATA);
        ui.weak("Switch off Preview to add it.");
        return;
    };
    let weak = ui.visuals().weak_text_color();
    egui::Grid::new("metadata-read-only").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        for (key, value) in &pairs {
            let k = ui.label(egui::RichText::new(key).color(weak));
            let v = ui.add(egui::Label::new(value).wrap());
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
    ui.label(NO_METADATA);
    ui.label("Metadata describes the note with properties such as Author, Category, Product and Tag. syspad follows the rules of KB4IT for them.");
    ui.add_space(4.0);
    let kind = app.meta_panel.kind.unwrap_or(Kind::Procedure);
    let mut chosen = kind;
    ui.horizontal(|ui| {
        let label = ui.label("Kind of note:");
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
    if ui.button("Add metadata").on_hover_text("Adds the properties KB4IT needs at the top of the note").clicked() {
        let author = app.dictionary.most_used("Author").unwrap_or_default();
        change(app, |t| meta::add(t, chosen, &author, super::now()));
    }
}

fn kind_hint(k: Kind) -> &'static str {
    match k {
        Kind::Procedure => "Operational procedure, runbook or recurring check",
        Kind::Note => "Concept, background, comparison or observation",
        Kind::Post => "Blog-style post, announcement or article",
        Kind::Report => "Status, analysis or capacity report with findings",
        Kind::Change => "Record of a planned or completed change",
        Kind::Incident => "Record of a disruption or degradation of a service",
        Kind::Task => "Record of a work item to track until done",
        Kind::Meeting => "Minutes of a meeting, review or discussion",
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
    // Values take what the names and the buttons leave.
    let width = (ui.available_width() - 150.0).max(140.0);
    let mut removed = None;
    egui::Grid::new("metadata-fields").num_columns(3).spacing([8.0, 6.0]).min_col_width(0.0).show(ui, |ui| {
        for key in &keys {
            let field = block.get(key);
            let value = field.map(|f| f.values().join(", ")).unwrap_or_default();
            let value = if key == "Summary" { field.map(|f| f.value.clone()).unwrap_or_default() } else { value };
            let mandatory = meta::MANDATORY.contains(&key.as_str());
            let label = egui::RichText::new(key.as_str());
            let label = if mandatory && value.is_empty() { label.color(ui.visuals().warn_fg_color) } else { label };
            let label = ui.label(label);
            let label = if mandatory { label.on_hover_text("Every KB4IT document needs it") } else { label };
            match meta::closed(key) {
                Some(list) => choice(app, ui, key, &value, list, width, label.id),
                None => text_field(app, ui, key, &value, width, label.id),
            }
            if key == "Date" {
                if ui.small_button("Now").on_hover_text("Today's date; a record gets the time too").clicked() {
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
                let name = format!("Remove {key}");
                button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
                if button.on_hover_text(format!("Remove {key}")).clicked() {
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
    let shown = if value.is_empty() { "(choose)" } else { value };
    egui::ComboBox::from_id_salt(("metadata-choice", key))
        .selected_text(shown)
        .width(width)
        .show_ui(ui, |ui| {
            for v in list {
                if ui.selectable_label(*v == value, *v).clicked() {
                    chosen = Some(*v);
                }
            }
        })
        .response
        .labelled_by(label);
    if let Some(v) = chosen.filter(|v| *v != value) {
        change(app, |t| {
            meta::set_paired(t, key, v);
        });
    }
}

fn hint(key: &str) -> &'static str {
    match key {
        "Summary" => "One sentence: what the note is for.",
        "Date" => "YYYY-MM-DD HH:MM",
        "Tag" => "lowercase, words",
        _ => "Comma-separated",
    }
}

/// A free property, with the values other notes use as suggestions.
fn text_field(app: &mut SyspadApp, ui: &mut egui::Ui, key: &str, value: &str, width: f32, label: egui::Id) {
    let id = egui::Id::unique(("metadata-field", key));
    let mut text = match &app.meta_panel.draft {
        Some((k, t)) if k == key => t.clone(),
        _ => value.to_string(),
    };
    let edit = egui::TextEdit::singleline(&mut text).id(id).hint_text(hint(key)).desired_width(width);
    let resp = ui.add(edit).labelled_by(label);
    if app.meta_panel.focus.as_deref() == Some(key) {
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
    if matches!(key, "Summary" | "Date") {
        return;
    }
    // The value being typed is the one after the last comma.
    let (done, typed) = text.rsplit_once(',').map_or(("", text.as_str()), |(d, t)| (d, t));
    let taken = meta::split_values(key, done);
    let options: Vec<String> = app.dictionary.suggest(key, typed, &taken).into_iter().take(SUGGESTIONS).collect();
    let exact = options.len() == 1 && options[0] == typed.trim();
    let open = resp.has_focus() && !options.is_empty() && !exact;
    let mut chosen = None;
    egui::Popup::from_response(&resp).open(open).width(resp.rect.width()).show(|ui| {
        for o in &options {
            // Picked on press: the press takes focus from the text box and closes this popup.
            let item = ui.add(egui::Button::selectable(false, o.as_str()).truncate());
            if item.clicked() || (item.hovered() && ui.input(|i| i.pointer.primary_pressed())) {
                chosen = Some(o.clone());
            }
        }
    });
    if let Some(o) = chosen {
        let new = if done.trim().is_empty() { o } else { format!("{}, {o}", done.trim_end()) };
        app.meta_panel.draft = None;
        change(app, |t| {
            meta::set(t, key, &new);
        });
    }
}

/// Adds a property that is not in the list yet.
fn new_property(app: &mut SyspadApp, ui: &mut egui::Ui, block: &meta::Metadata) {
    let taken: Vec<String> = block.fields.iter().map(|f| f.key.clone()).chain(meta::MANDATORY.iter().map(|k| k.to_string())).collect();
    let mut add = None;
    ui.horizontal(|ui| {
        let label = ui.label("Add property:");
        let edit = egui::TextEdit::singleline(&mut app.meta_panel.new_key).hint_text("Name, such as OS or SID").desired_width(140.0);
        let resp = ui.add(edit).labelled_by(label.id);
        let typed = app.meta_panel.new_key.trim().to_string();
        let options: Vec<String> = app.dictionary.suggest_keys(&typed, &taken).into_iter().take(SUGGESTIONS).collect();
        let open = resp.has_focus() && !options.is_empty() && !(options.len() == 1 && options[0] == typed);
        egui::Popup::from_response(&resp).open(open).width(160.0).show(|ui| {
            for o in &options {
                let item = ui.add(egui::Button::selectable(false, o.as_str()).truncate());
                if item.clicked() || (item.hovered() && ui.input(|i| i.pointer.primary_pressed())) {
                    add = Some(o.clone());
                }
            }
        });
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let button = ui.add_enabled(!typed.is_empty() && !typed.contains(':'), egui::Button::new("Add"));
        if (button.clicked() || enter) && !typed.is_empty() && !typed.contains(':') {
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
        ui.label("✔ The metadata follows the KB4IT rules");
        return;
    }
    let rules = issues.iter().filter(|i| !i.advice).count();
    let fixable = issues.iter().filter(|i| i.fix.is_some()).count();
    let mut apply = None;
    let mut all = false;
    ui.horizontal(|ui| {
        ui.strong(format!("Checks: {rules} to do, {} tips", issues.len() - rules));
        if fixable > 0 && ui.button("Fix all").on_hover_text("Applies every fix below. Ctrl+Z in the editor takes it back").clicked() {
            all = true;
        }
    });
    for (n, issue) in issues.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            if issue.advice {
                ui.weak("Tip:");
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

/// Forgets a sidebar filter on a property or value that no note uses anymore.
pub(super) fn forget_missing(app: &mut SyspadApp) {
    let d = &app.dictionary;
    let s = &mut app.sidebar;
    if s.meta_key.as_ref().is_some_and(|k| !d.properties.contains_key(k)) {
        s.meta_key = None;
        s.meta_value = None;
    }
    let known = |k: &String, v: &String| d.properties.get(k).is_some_and(|p| p.values.contains_key(v));
    if let (Some(k), Some(v)) = (&s.meta_key, &s.meta_value)
        && !known(k, v)
    {
        s.meta_value = None;
    }
}

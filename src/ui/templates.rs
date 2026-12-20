//! Templates view of the left panel, and the dialog that edits a template.

use eframe::egui;

use super::{sidebar, SyspadApp};
use crate::session::Action;
use crate::templates;

/// The template open in the dialog.
pub(super) struct TemplateDialog {
    /// Name and text it was opened with. None for a new template.
    old: Option<(String, String)>,
    pub name: String,
    pub text: String,
    pub error: Option<String>,
    focus: bool,
}

impl TemplateDialog {
    fn is_changed(&self) -> bool {
        match &self.old {
            Some((name, text)) => *name != self.name || *text != self.text,
            None => !self.name.trim().is_empty() || !self.text.trim().is_empty(),
        }
    }
}

/// The "Choose a template" window of a new note. Entry 0 is Free style, then the templates.
pub(super) struct NewNoteDialog {
    selected: usize,
}

impl SyspadApp {
    /// Starts a new note: asks for a template first, unless there are none.
    pub(super) fn ask_new_note(&mut self, ctx: &egui::Context) {
        if self.templates.is_empty() {
            self.request(Action::New, ctx);
        } else {
            self.new_dialog = Some(NewNoteDialog { selected: 0 });
        }
    }

    pub(super) fn reload_templates(&mut self) {
        match templates::list(self.store.dir()) {
            Ok(names) => self.templates = names,
            Err(e) => self.status = Some(crate::tr!("templates-cant-read", error = e.to_string())),
        }
    }

    /// Gives a notes folder without templates the default ones. With sync on they wait for the
    /// first pull, which may bring the templates of another computer, and are then committed.
    pub(super) fn add_default_templates(&mut self) {
        if self.settings.git_sync && !self.sync.pulled {
            return;
        }
        // Templates of an older folder move first, so they are not taken for missing.
        self.move_to_resources();
        match templates::add_defaults(self.store.dir()) {
            Ok(0) => {}
            Ok(_) => {
                self.reload_templates();
                let paths = templates::DEFAULTS.iter().map(|(name, _)| self.rel(&templates::path(self.store.dir(), name))).collect();
                self.commit_paths(paths, crate::git::templates_message());
            }
            Err(e) => self.status = Some(crate::tr!("templates-cant-add", error = e.to_string())),
        }
    }

    /// Moves the folders of syspad 1.5.0, `.template` and `.attachments`, into `resources`, without a word when it works.
    fn move_to_resources(&mut self) {
        let moved = crate::resources::migrate(self.store.dir());
        if let Some(e) = moved.errors.last() {
            self.status = Some(e.clone());
        }
        if moved.paths.is_empty() {
            return;
        }
        self.rescan();
        // The open note follows its new links, unless it has edits; then the user chooses, as after a pull.
        if let Some(meta) = self.session.meta.clone()
            && moved.notes.contains(&meta.path)
        {
            if self.session.is_dirty() {
                self.conflict = true;
            } else {
                self.reload_active();
            }
        }
        self.commit_paths(moved.paths, crate::git::resources_message());
    }

    /// Starts a new note with the text of a template.
    pub(super) fn new_from_template(&mut self, name: &str) {
        match self.store.load(&templates::path(self.store.dir(), name)) {
            Ok(text) => {
                self.new_note();
                self.session.start_from(templates::fill(&text, &templates::Vars::here(super::now())));
            }
            Err(e) => self.status = Some(crate::tr!("templates-cant-open", name = name.to_string(), error = e.to_string())),
        }
    }

    fn edit_template(&mut self, name: Option<String>) {
        let mut dialog = TemplateDialog { old: None, name: String::new(), text: String::new(), error: None, focus: true };
        if let Some(name) = name {
            match self.store.load(&templates::path(self.store.dir(), &name)) {
                Ok(text) => {
                    dialog.name = name.clone();
                    dialog.text = text.clone();
                    dialog.old = Some((name, text));
                }
                Err(e) => {
                    self.status = Some(crate::tr!("templates-cant-open", name = name.to_string(), error = e.to_string()));
                    return;
                }
            }
        }
        self.template = Some(dialog);
    }

    /// Closing the window must not drop a template that is being edited.
    pub(super) fn template_blocks_close(&mut self) -> bool {
        let Some(d) = self.template.as_mut().filter(|d| d.is_changed()) else { return false };
        d.error = Some(crate::tr!("templates-save-first"));
        true
    }
}

/// List of templates. A click starts a new note.
pub(super) fn list(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    if ui.button(crate::tr!("templates-new")).clicked() {
        app.edit_template(None);
    }
    ui.separator();
    if app.templates.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new(crate::tr!("templates-none")).weak()).wrap());
        return;
    }
    ui.add(egui::Label::new(egui::RichText::new(crate::tr!("templates-click")).weak()).wrap());
    let (mut start, mut edit, mut delete) = (None, None, None);
    egui::ScrollArea::vertical().id_salt("template-list").show(ui, |ui| {
        for name in &app.templates {
            ui.horizontal(|ui| {
                if sidebar::icon(ui, "✏").on_hover_text(crate::tr!("templates-edit")).clicked() {
                    edit = Some(name.clone());
                }
                if sidebar::icon(ui, "🗑").on_hover_text(crate::tr!("templates-trash-hover")).clicked() {
                    delete = Some(name.clone());
                }
                if ui.add(egui::Button::selectable(false, name).truncate()).clicked() {
                    start = Some(name.clone());
                }
            });
        }
    });
    if let Some(name) = start {
        app.request(Action::Template(name), &ctx);
    }
    if edit.is_some() {
        app.edit_template(edit);
    }
    if delete.is_some() {
        app.template_delete = delete;
    }
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    show_delete(app, ctx);
    show_new_note(app, ctx);
    let Some(d) = &mut app.template else { return };
    let (mut save, mut cancel) = (false, false);
    egui::Modal::new(egui::Id::unique("template")).show(ctx, |ui| {
        ui.set_width(560.0);
        ui.heading(if d.old.is_some() { crate::tr!("templates-edit") } else { crate::tr!("templates-new") });
        ui.horizontal(|ui| {
            let label = ui.label(crate::tr!("templates-name"));
            let resp = ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(f32::INFINITY)).labelled_by(label.id);
            if std::mem::take(&mut d.focus) {
                resp.request_focus();
            }
        });
        let height = (ctx.content_rect().height() - 260.0).clamp(80.0, 400.0);
        egui::ScrollArea::vertical().id_salt("template-text").max_height(height).show(ui, |ui| {
            let edit = egui::TextEdit::multiline(&mut d.text)
                .code_editor()
                .desired_rows(16)
                .desired_width(f32::INFINITY)
                .hint_text(crate::tr!("templates-hint"));
            ui.add(edit);
        });
        let names: Vec<_> = templates::PLACEHOLDERS.iter().map(|(n, _)| *n).collect();
        let help: Vec<_> = templates::PLACEHOLDERS.iter().map(|(n, what)| format!("{n}: {what}")).collect();
        ui.label(egui::RichText::new(crate::tr!("templates-fills", names = names.join(" "))).weak()).on_hover_text(help.join("\n"));
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.separator();
        // Only the buttons close this dialog, so a stray Esc or click never loses text.
        ui.horizontal(|ui| {
            save = ui.button(crate::tr!("templates-save")).clicked() || ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    if save {
        let old = d.old.as_ref().map(|(n, t)| (n.as_str(), t.as_str()));
        match templates::save(app.store.dir(), old, &d.name, &d.text) {
            Ok(name) => {
                let old = d.old.as_ref().map(|(n, _)| n.clone());
                app.status = Some(crate::tr!("templates-saved", name = name.clone()));
                app.commit_template(old.as_deref(), &name);
                app.template = None;
                app.reload_templates();
            }
            Err(e) => d.error = Some(e.to_string()),
        }
    } else if cancel {
        app.template = None;
    }
}

/// The "Choose a template" window: Free style or a template, by click, arrows and Enter; Esc or Cancel closes it.
fn show_new_note(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(d) = &mut app.new_dialog else { return };
    let count = app.templates.len() + 1;
    let (mut pick, mut cancel) = (None, false);
    ctx.input_mut(|i| {
        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
            d.selected = (d.selected + 1).min(count - 1);
        }
        if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
            d.selected = d.selected.saturating_sub(1);
        }
        if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
            pick = Some(d.selected);
        }
        cancel = i.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
    });
    egui::Modal::new(egui::Id::unique("new-note")).show(ctx, |ui| {
        ui.set_width(320.0);
        ui.heading(crate::tr!("templates-choose"));
        let free = crate::tr!("templates-free");
        let names = std::iter::once(free.as_str()).chain(app.templates.iter().map(String::as_str));
        egui::ScrollArea::vertical().id_salt("new-note-list").max_height(360.0).show(ui, |ui| {
            for (i, name) in names.enumerate() {
                let resp = ui.add(egui::Button::selectable(i == d.selected, name).min_size(egui::vec2(ui.available_width(), 0.0)));
                if i == d.selected {
                    resp.scroll_to_me(None);
                }
                if resp.clicked() {
                    pick = Some(i);
                }
            }
        });
        ui.separator();
        cancel |= ui.button(crate::tr!("cancel")).clicked();
    });
    if let Some(i) = pick {
        app.new_dialog = None;
        let action = match i {
            0 => Action::New,
            n => Action::Template(app.templates[n - 1].clone()),
        };
        app.request(action, ctx);
    } else if cancel {
        app.new_dialog = None;
    }
}

fn show_delete(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(name) = app.template_delete.clone() else { return };
    let (mut yes, mut no) = (false, false);
    egui::Modal::new(egui::Id::unique("template-delete")).show(ctx, |ui| {
        ui.label(crate::tr!("templates-trash-ask", name = name.clone()));
        ui.horizontal(|ui| {
            yes = ui.button(crate::tr!("note-trash")).clicked();
            no = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    if yes {
        app.status = Some(match app.store.trash(&templates::path(app.store.dir(), &name)) {
            Ok(_) => {
                app.commit_template_deleted(&name);
                crate::tr!("templates-trashed", name = name.clone())
            }
            Err(e) => crate::tr!("templates-cant-trash", name = name.clone(), error = e.to_string()),
        });
        app.reload_templates();
    }
    if yes || no {
        app.template_delete = None;
    }
}

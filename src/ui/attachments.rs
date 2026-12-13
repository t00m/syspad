//! Attachments view of the left panel: search, copy a link, open, rename, delete and add.

use eframe::egui;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};

use super::{sidebar, SyspadApp};
use crate::attachments;

/// Opens a file with the system's program. Tests put a fake in its place.
pub(super) type Opener = Box<dyn Fn(&Path) -> Receiver<Result<(), String>>>;

/// The attachment open in the rename dialog.
pub(super) struct RenameDialog {
    old: String,
    pub name: String,
    pub error: Option<String>,
    focus: bool,
}

/// Size as people read it: bytes, KB or MB.
pub(super) fn size_text(bytes: u64) -> String {
    const KB: u64 = 1024;
    match bytes {
        b if b < KB => format!("{b} B"),
        b if b < KB * KB => format!("{} KB", (b + KB / 2) / KB),
        b => format!("{:.1} MB", b as f64 / (KB * KB) as f64),
    }
}

impl SyspadApp {
    pub(super) fn reload_attachments(&mut self) {
        match attachments::list(self.store.dir()) {
            Ok(list) => self.attachments = list,
            Err(e) => self.status = Some(format!("Can't read the attachments: {e}")),
        }
    }

    /// Opens an attachment; a failure shows once the opener answers.
    pub(super) fn open_attachment(&mut self, name: &str) {
        let rx = (self.open_file)(&attachments::path(self.store.dir(), name));
        self.opening.push((name.to_string(), rx));
    }

    /// Opens the attachment a preview link points to, if it is a file in the attachments folder.
    pub(super) fn open_linked(&mut self, ctx: &egui::Context) {
        let Some(name) = super::preview::take_attachment_click(ctx) else { return };
        let plain = !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\']);
        if plain && attachments::path(self.store.dir(), &name).is_file() {
            self.open_attachment(&name);
        } else {
            self.status = Some(format!("Attachment not found: {name}"));
        }
    }

    /// Shows what the openers answered.
    pub(super) fn poll_opening(&mut self) {
        let mut errors = Vec::new();
        self.opening.retain(|(name, rx)| match rx.try_recv() {
            Err(TryRecvError::Empty) => true,
            Ok(Err(e)) => {
                errors.push(format!("Can't open {name}: {e}"));
                false
            }
            Ok(Ok(())) | Err(TryRecvError::Disconnected) => false,
        });
        if let Some(e) = errors.pop() {
            self.status = Some(e);
        }
    }

    /// Copies files into the attachments folder and commits each. Failures go to the Import dialog.
    pub(super) fn add_attachments(&mut self, files: &[PathBuf]) {
        let mut added = Vec::new();
        for file in files {
            let shown = file.file_name().unwrap_or(file.as_os_str()).to_string_lossy();
            match attachments::add(self.store.dir(), file) {
                Ok(name) => added.push(name),
                Err(e) => self.import_reports.push(format!("Can't add {shown}: {e}")),
            }
        }
        for name in &added {
            self.commit_attachment_added(name);
        }
        match added.as_slice() {
            [] => {}
            [one] => self.status = Some(format!("Added {one}")),
            more => self.status = Some(format!("Added {} attachments", more.len())),
        }
        self.reload_attachments();
    }

    /// Files dropped on the window: added at once on the Attachments view, asked about elsewhere.
    pub(super) fn take_dropped(&mut self, ctx: &egui::Context) {
        let files: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if files.is_empty() {
            return;
        }
        if self.sidebar.tab == sidebar::Tab::Attachments && self.drop_ask.is_none() {
            self.add_attachments(&files);
        } else {
            self.drop_ask.get_or_insert_with(Vec::new).extend(files);
        }
    }

    /// Adds what the picker of "+ Add attachment" returned, once it answers.
    pub(super) fn poll_attachment_pick(&mut self) {
        let Some(rx) = &self.attach_pick else { return };
        let files = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(files) => files,
            Err(TryRecvError::Disconnected) => None,
        };
        self.attach_pick = None;
        if let Some(files) = files {
            self.add_attachments(&files);
        }
    }

    /// Copies the Markdown link of an attachment, ready to paste into a note.
    fn copy_link(&mut self, name: &str, ctx: &egui::Context) {
        let link = attachments::link(name);
        ctx.copy_text(link.clone());
        self.status = Some(format!("Copied {link}"));
    }
}

/// The view: search box, then one row per attachment. A click on a name copies its link.
pub(super) fn list(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    if ui.button("+ Add attachment").on_hover_text("Copy files into the attachments folder, at most 10 MB each").clicked() && app.attach_pick.is_none() {
        app.attach_pick = Some((app.pick_attachments)(&ctx));
    }
    let resp = ui.add(egui::TextEdit::singleline(&mut app.sidebar.attach_query).hint_text("Search attachments").desired_width(f32::INFINITY));
    if std::mem::take(&mut app.sidebar.attach_focus) {
        resp.request_focus();
    }
    ui.separator();
    if app.attachments.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new("No attachments").weak()).wrap());
        return;
    }
    let query = app.sidebar.attach_query.clone();
    let shown: Vec<_> = app.attachments.iter().filter(|a| attachments::matches(&a.name, &query)).cloned().collect();
    if shown.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new("No attachment matches").weak()).wrap());
        return;
    }
    ui.add(egui::Label::new(egui::RichText::new("Click a file to copy its link.").weak()).wrap());
    let (mut copy, mut open, mut rename, mut delete) = (None, None, None, None);
    egui::ScrollArea::vertical().id_salt("attachment-list").show(ui, |ui| {
        for a in &shown {
            ui.horizontal(|ui| {
                if sidebar::icon(ui, "↗").on_hover_text("Open with its program").clicked() {
                    open = Some(a.name.clone());
                }
                if sidebar::icon(ui, "✏").on_hover_text("Rename attachment").clicked() {
                    rename = Some(a.name.clone());
                }
                if sidebar::icon(ui, "🗑").on_hover_text("Move attachment to trash").clicked() {
                    delete = Some(a.name.clone());
                }
                // Size on the right, the name in the rest of the row, starting after the icons.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(size_text(a.size)).weak());
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::selectable(false, &a.name).truncate()).on_hover_text("Copy its link").clicked() {
                            copy = Some(a.name.clone());
                        }
                    });
                });
            });
        }
    });
    if let Some(name) = copy {
        app.copy_link(&name, &ctx);
    }
    if let Some(name) = open {
        app.open_attachment(&name);
    }
    if let Some(old) = rename {
        app.attachment_dialog = Some(RenameDialog { name: old.clone(), old, error: None, focus: true });
    }
    if delete.is_some() {
        app.attachment_delete = delete;
    }
}

/// Asks whether dropped files are attachments or notes.
fn show_drop(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(files) = &app.drop_ask else { return };
    let what = match files.as_slice() {
        [one] => one.file_name().unwrap_or(one.as_os_str()).to_string_lossy().into_owned(),
        more => format!("{} files", more.len()),
    };
    let (mut attach, mut notes, mut cancel) = (false, false, false);
    egui::Modal::new(egui::Id::unique("attachment-drop")).show(ctx, |ui| {
        ui.label(format!("Add {what} as"));
        ui.horizontal(|ui| {
            attach = ui.button("As attachments").on_hover_text("Copy them into the attachments folder, as they are").clicked();
            notes = ui.button("As notes").on_hover_text("Import text files as new notes").clicked();
            cancel = ui.button("Cancel").clicked();
        });
    });
    if !(attach || notes || cancel) {
        return;
    }
    let files = app.drop_ask.take().unwrap_or_default();
    if attach {
        app.sidebar.tab = sidebar::Tab::Attachments;
        app.add_attachments(&files);
    } else if notes {
        let outcome = crate::import::run(&app.store, super::now(), crate::naming::UNKNOWN, &files);
        app.finish_import(outcome);
    }
}

/// The rename dialog, the delete question and the drop question.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    show_drop(app, ctx);
    show_delete(app, ctx);
    let Some(d) = &mut app.attachment_dialog else { return };
    let (mut rename, mut cancel) = (false, false);
    egui::Modal::new(egui::Id::unique("attachment-rename")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("Rename attachment");
        ui.horizontal(|ui| {
            let label = ui.label("Name:");
            let resp = ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(f32::INFINITY)).labelled_by(label.id);
            if std::mem::take(&mut d.focus) {
                resp.request_focus();
            }
            rename = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        });
        ui.label(egui::RichText::new("Links to the old name in notes are not changed.").weak());
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.horizontal(|ui| {
            rename |= ui.button("Rename").clicked();
            cancel = ui.button("Cancel").clicked();
        });
    });
    if rename {
        let old = d.old.clone();
        match attachments::rename(app.store.dir(), &old, &d.name) {
            Ok(new) => {
                app.attachment_dialog = None;
                if new != old {
                    app.status = Some(format!("Renamed {old} to {new}"));
                    app.commit_attachment_renamed(&old, &new);
                }
                app.reload_attachments();
            }
            Err(e) => {
                d.error = Some(e.to_string());
                // Back to the name, so it can be fixed at once.
                d.focus = true;
            }
        }
    } else if cancel {
        app.attachment_dialog = None;
    }
}

fn show_delete(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(name) = app.attachment_delete.clone() else { return };
    let (mut yes, mut no) = (false, false);
    egui::Modal::new(egui::Id::unique("attachment-delete")).show(ctx, |ui| {
        ui.label(format!("Move attachment {name} to the trash? You can restore it from .trash in the notes folder."));
        ui.horizontal(|ui| {
            yes = ui.button("Move to trash").clicked();
            no = ui.button("Cancel").clicked();
        });
    });
    if yes {
        app.status = Some(match app.store.trash(&attachments::path(app.store.dir(), &name)) {
            Ok(_) => {
                app.commit_attachment_deleted(&name);
                format!("Moved attachment {name} to the trash")
            }
            Err(e) => format!("Can't move attachment {name} to the trash: {e}"),
        });
        app.reload_attachments();
    }
    if yes || no {
        app.attachment_delete = None;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes() {
        assert_eq!(super::size_text(0), "0 B");
        assert_eq!(super::size_text(1023), "1023 B");
        assert_eq!(super::size_text(2048), "2 KB");
        assert_eq!(super::size_text(10 * 1024 * 1024), "10.0 MB");
    }
}

//! Attachments and Images views of the left panel: search, copy a link, open, rename, delete and add.

use eframe::egui;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};

use super::{sidebar, SyspadApp};
use crate::attachments::{self, Kind};

/// Opens a file with the system's program. Tests put a fake in its place.
pub(super) type Opener = Box<dyn Fn(&Path) -> Receiver<Result<(), String>>>;

/// The attachment or image open in the rename dialog.
pub(super) struct RenameDialog {
    kind: Kind,
    old: String,
    pub name: String,
    pub error: Option<String>,
    focus: bool,
}

/// A pasted picture that waits for its name and alternative text.
pub(super) struct PasteDialog {
    png: Vec<u8>,
    /// The file name, without `.png`.
    pub(super) name: String,
    alt: String,
    error: Option<String>,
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
        for kind in [Kind::Attachment, Kind::Image] {
            match attachments::list(self.store.dir(), kind) {
                Ok(list) => *self.files_of(kind) = list,
                Err(e) => self.status = Some(crate::tr!("attach-cant-read", kind = kind.noun(), error = e.to_string())),
            }
        }
    }

    /// The listed files of one kind.
    pub(super) fn files_of(&mut self, kind: Kind) -> &mut Vec<attachments::Attachment> {
        match kind {
            Kind::Attachment => &mut self.attachments,
            Kind::Image => &mut self.images,
        }
    }

    /// Opens a file; a failure shows once the opener answers.
    pub(super) fn open_attachment(&mut self, kind: Kind, name: &str) {
        let rx = (self.open_file)(&attachments::path(self.store.dir(), kind, name));
        self.opening.push((name.to_string(), rx));
    }

    /// Opens the file a preview link points to, if it is a file in the attachments or images folder.
    pub(super) fn open_linked(&mut self, ctx: &egui::Context) {
        let Some((kind, name)) = super::preview::take_attachment_click(ctx) else { return };
        let plain = !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\']);
        if plain && attachments::path(self.store.dir(), kind, &name).is_file() {
            self.open_attachment(kind, &name);
        } else {
            self.status = Some(crate::tr!("attach-not-found", kind = kind.noun(), name = name.clone()));
        }
    }

    /// Shows what the openers answered.
    pub(super) fn poll_opening(&mut self) {
        let mut errors = Vec::new();
        self.opening.retain(|(name, rx)| match rx.try_recv() {
            Err(TryRecvError::Empty) => true,
            Ok(Err(e)) => {
                errors.push(crate::tr!("cant-open", path = name.clone(), error = e.to_string()));
                false
            }
            Ok(Ok(())) | Err(TryRecvError::Disconnected) => false,
        });
        if let Some(e) = errors.pop() {
            self.status = Some(e);
        }
    }

    /// Copies files into the images or attachments folder, by extension, and commits each.
    /// Failures go to the Import dialog. Returns what was added.
    pub(super) fn add_attachments(&mut self, files: &[PathBuf]) -> Vec<(Kind, String)> {
        let mut added = Vec::new();
        for file in files {
            let shown = file.file_name().unwrap_or(file.as_os_str()).to_string_lossy();
            match attachments::add(self.store.dir(), file) {
                Ok(done) => added.push(done),
                Err(e) => self.import_reports.push(crate::tr!("attach-cant-add", name = shown.to_string(), error = e.to_string())),
            }
        }
        for (kind, name) in &added {
            self.commit_attachment_added(*kind, name);
        }
        match added.as_slice() {
            [] => {}
            [(_, one)] => self.status = Some(crate::tr!("attach-added", name = one.clone())),
            more => {
                let images = more.iter().filter(|(k, _)| *k == Kind::Image).count();
                let n = more.len();
                self.status = Some(match images {
                    0 => crate::tr!("attach-added-attachments", n = n),
                    i if i == n => crate::tr!("attach-added-images", n = n),
                    _ => crate::tr!("attach-added-files", n = n),
                });
            }
        }
        self.reload_attachments();
        added
    }

    /// Files dropped on the window: added at once on the Attachments and Images views, asked about elsewhere.
    pub(super) fn take_dropped(&mut self, ctx: &egui::Context) {
        let files: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        // An `.mdz` archive opens the Import MDZip window.
        let (archives, files): (Vec<PathBuf>, Vec<PathBuf>) = files.into_iter().partition(|f| super::mdzip::is_mdz(f));
        self.open_mdz(archives);
        if files.is_empty() {
            return;
        }
        if matches!(self.sidebar.tab, sidebar::Tab::Attachments | sidebar::Tab::Images) && self.drop_ask.is_none() {
            self.add_attachments(&files);
        } else {
            self.drop_ask.get_or_insert_with(Vec::new).extend(files);
        }
    }

    /// Adds what the picker of "+ Add attachment" or "+ Add image" returned, once it answers.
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

    /// Copies the Markdown link of a file, ready to paste into a note.
    fn copy_link(&mut self, kind: Kind, name: &str, ctx: &egui::Context) {
        let link = attachments::link(kind, name);
        ctx.copy_text(link.clone());
        self.status = Some(crate::tr!("attach-copied", link = link));
    }
}

/// The Attachments or Images view: search box, then one row per file. A click on a name copies its link.
pub(super) fn list(app: &mut SyspadApp, ui: &mut egui::Ui, kind: Kind) {
    let ctx = ui.ctx().clone();
    let noun = kind.noun();
    let hover = crate::tr!("attach-add-hover", kind = noun);
    if ui.button(crate::tr!("attach-add", kind = noun)).on_hover_text(hover).clicked() && app.attach_pick.is_none() {
        app.attach_pick = Some((app.pick_attachments)(&ctx));
    }
    let (query, focus) = match kind {
        Kind::Attachment => (&mut app.sidebar.attach_query, &mut app.sidebar.attach_focus),
        Kind::Image => (&mut app.sidebar.image_query, &mut app.sidebar.image_focus),
    };
    let resp = ui.add(egui::TextEdit::singleline(query).hint_text(crate::tr!("attach-search", kind = noun)).desired_width(f32::INFINITY));
    if std::mem::take(focus) {
        resp.request_focus();
    }
    let query = query.clone();
    ui.separator();
    let files = app.files_of(kind).clone();
    if files.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new(crate::tr!("attach-none", kind = noun)).weak()).wrap());
        return;
    }
    let shown: Vec<_> = files.iter().filter(|a| attachments::matches(&a.name, &query)).cloned().collect();
    if shown.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new(crate::tr!("attach-no-match", kind = noun)).weak()).wrap());
        return;
    }
    ui.add(egui::Label::new(egui::RichText::new(crate::tr!("attach-click")).weak()).wrap());
    let (mut copy, mut open, mut rename, mut delete) = (None, None, None, None);
    egui::ScrollArea::vertical().id_salt(format!("{noun}-list")).show(ui, |ui| {
        for a in &shown {
            ui.horizontal(|ui| {
                if sidebar::icon(ui, "↗").on_hover_text(crate::tr!("attach-open")).clicked() {
                    open = Some(a.name.clone());
                }
                if sidebar::icon(ui, "✏").on_hover_text(crate::tr!("attach-rename", kind = noun)).clicked() {
                    rename = Some(a.name.clone());
                }
                if sidebar::icon(ui, "🗑").on_hover_text(crate::tr!("attach-trash-hover", kind = noun)).clicked() {
                    delete = Some(a.name.clone());
                }
                // Size on the right, the name in the rest of the row, starting after the icons.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(size_text(a.size)).weak());
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::selectable(false, &a.name).truncate()).on_hover_text(crate::tr!("attach-copy-link")).clicked() {
                            copy = Some(a.name.clone());
                        }
                    });
                });
            });
        }
    });
    if let Some(name) = copy {
        app.copy_link(kind, &name, &ctx);
    }
    if let Some(name) = open {
        app.open_attachment(kind, &name);
    }
    if let Some(old) = rename {
        app.attachment_dialog = Some(RenameDialog { kind, name: old.clone(), old, error: None, focus: true });
    }
    if let Some(name) = delete {
        app.attachment_delete = Some((kind, name));
    }
}

/// Asks whether dropped files are attachments or notes.
fn show_drop(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(files) = &app.drop_ask else { return };
    let what = match files.as_slice() {
        [one] => one.file_name().unwrap_or(one.as_os_str()).to_string_lossy().into_owned(),
        more => crate::tr!("attach-files", n = more.len()),
    };
    let (mut attach, mut notes, mut cancel) = (false, false, false);
    egui::Modal::new(egui::Id::unique("attachment-drop")).show(ctx, |ui| {
        ui.label(crate::tr!("attach-add-as", what = what.clone()));
        ui.horizontal(|ui| {
            attach = ui.button(crate::tr!("attach-as-attachments")).on_hover_text(crate::tr!("attach-as-attachments-hover")).clicked();
            notes = ui.button(crate::tr!("attach-as-notes")).on_hover_text(crate::tr!("attach-as-notes-hover")).clicked();
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    if !(attach || notes || cancel) {
        return;
    }
    let files = app.drop_ask.take().unwrap_or_default();
    if attach {
        let added = app.add_attachments(&files);
        let only_images = !added.is_empty() && added.iter().all(|(k, _)| *k == Kind::Image);
        app.sidebar.tab = if only_images { sidebar::Tab::Images } else { sidebar::Tab::Attachments };
    } else if notes {
        let outcome = crate::import::run(&app.store, super::now(), crate::naming::UNKNOWN, &files);
        app.finish_import(outcome);
    }
}

/// The paste and rename dialogs, the delete question and the drop question.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    show_drop(app, ctx);
    show_delete(app, ctx);
    show_paste(app, ctx);
    let Some(d) = &mut app.attachment_dialog else { return };
    let (mut rename, mut cancel) = (false, false);
    egui::Modal::new(egui::Id::unique("attachment-rename")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading(crate::tr!("attach-rename-title", kind = d.kind.noun()));
        ui.horizontal(|ui| {
            let label = ui.label(crate::tr!("templates-name"));
            let resp = ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(f32::INFINITY)).labelled_by(label.id);
            if std::mem::take(&mut d.focus) {
                resp.request_focus();
            }
            rename = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        });
        ui.label(egui::RichText::new(crate::tr!("attach-links-stay")).weak());
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.horizontal(|ui| {
            rename |= ui.button(crate::tr!("attach-rename-button")).clicked();
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    if rename {
        let (kind, old) = (d.kind, d.old.clone());
        match attachments::rename(app.store.dir(), kind, &old, &d.name) {
            Ok(new) => {
                app.attachment_dialog = None;
                if new != old {
                    app.status = Some(crate::tr!("attach-renamed", old = old.clone(), new = new.clone()));
                    app.commit_attachment_renamed(kind, &old, &new);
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
    let Some((kind, name)) = app.attachment_delete.clone() else { return };
    let noun = kind.noun();
    let (mut yes, mut no) = (false, false);
    egui::Modal::new(egui::Id::unique("attachment-delete")).show(ctx, |ui| {
        ui.label(crate::tr!("attach-trash-ask", kind = noun, name = name.clone()));
        ui.horizontal(|ui| {
            yes = ui.button(crate::tr!("note-trash")).clicked();
            no = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    if yes {
        app.status = Some(match app.store.trash(&attachments::path(app.store.dir(), kind, &name)) {
            Ok(_) => {
                app.commit_attachment_deleted(kind, &name);
                crate::tr!("attach-trashed", kind = noun, name = name.clone())
            }
            Err(e) => crate::tr!("attach-cant-trash", kind = noun, name = name.clone(), error = e.to_string()),
        });
        app.reload_attachments();
    }
    if yes || no {
        app.attachment_delete = None;
    }
}

impl SyspadApp {
    /// Ctrl+V of a picture, such as a screenshot: asks for its name and alternative text before it is saved.
    pub(super) fn paste_image(&mut self, ctx: &egui::Context) {
        let image = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::PasteImage(img) = e { Some(img.clone()) } else { None }));
        let Some(image) = image else { return };
        // Pictures go in the notes folder, where a file elsewhere can't link to them.
        if self.session.outside().is_some() {
            self.status = Some(crate::tr!("outside-no-pictures"));
            return;
        }
        let [w, h] = image.resolution();
        let rgba: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
        let png = attachments::png(w as u32, h as u32, rgba).and_then(|png| match png.len() as u64 {
            n if n > attachments::LIMIT => Err(std::io::Error::other(crate::tr!("attach-too-big"))),
            _ => Ok(png),
        });
        match png {
            Ok(png) => {
                let images = attachments::folder(self.store.dir(), Kind::Image);
                let name = match &self.layout.last_picture {
                    Some(last) => next_name(last, |n| images.join(format!("{n}.png")).exists()),
                    None => format!("screenshot-{}", super::now().format("%Y%m%d_%H%M%S")),
                };
                self.paste_dialog = Some(PasteDialog { png, name, alt: String::new(), error: None, focus: true });
            }
            Err(e) => self.status = Some(crate::tr!("attach-cant-paste", error = e.to_string())),
        }
    }
}

/// The name after `last`: its trailing number plus one, with the same zero padding, or `-01` when it has no number.
/// Names for which `taken` holds are skipped.
fn next_name(last: &str, taken: impl Fn(&str) -> bool) -> String {
    let stem = last.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &last[stem.len()..];
    let (stem, width, mut n) = match digits.parse::<u64>() {
        Ok(n) => (stem.to_string(), digits.len(), n),
        // No number: the name itself counts as 00.
        Err(_) => (format!("{last}-"), 2, 0),
    };
    loop {
        n += 1;
        let name = format!("{stem}{n:0width$}");
        if !taken(&name) {
            return name;
        }
    }
}

/// The PNG file name for what the user typed, with or without the extension. None if nothing usable is left.
fn png_name(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let stem = match typed.len().checked_sub(4).and_then(|at| typed.split_at_checked(at)) {
        Some((stem, ext)) if ext.eq_ignore_ascii_case(".png") => stem,
        _ => typed,
    };
    crate::naming::sanitize_file_stem(stem).map(|s| format!("{s}.png"))
}

/// The window for a pasted picture: its file name and its alternative text.
fn show_paste(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(d) = &mut app.paste_dialog else { return };
    let (mut paste, mut cancel) = (false, false);
    let modal = egui::Modal::new(egui::Id::unique("paste-picture")).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.heading(crate::tr!("paste-title"));
        egui::Grid::new("paste-fields").num_columns(2).show(ui, |ui| {
            let label = ui.label(crate::tr!("templates-name"));
            let resp = ui
                .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(".png");
                    ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(f32::INFINITY))
                })
                .inner
                .labelled_by(label.id);
            if std::mem::take(&mut d.focus) {
                resp.request_focus();
                // The whole name is selected, so typing replaces it.
                let mut state = egui::TextEdit::load_state(ui.ctx(), resp.id).unwrap_or_default();
                state.cursor.set_char_range(Some(egui::text::CCursorRange::select_all_str(&d.name)));
                state.store(ui.ctx(), resp.id);
            }
            paste = resp.lost_focus();
            ui.end_row();
            let label = ui.label(crate::tr!("paste-alt"));
            let resp = ui.add(egui::TextEdit::singleline(&mut d.alt).desired_width(f32::INFINITY)).labelled_by(label.id);
            paste |= resp.lost_focus();
            ui.end_row();
        });
        // A field left with Enter pastes; one left with Tab or a click does not.
        paste &= ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.label(egui::RichText::new(crate::tr!("paste-alt-help")).weak());
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.horizontal(|ui| {
            paste |= ui.button(crate::tr!("paste-button")).clicked();
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    cancel |= modal.should_close();
    if paste {
        let saved = match png_name(&d.name) {
            None => Err(crate::tr!("paste-bad-name")),
            Some(name) => match attachments::add_image(app.store.dir(), &name, &d.png) {
                Ok(()) => Ok(name),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(crate::tr!("paste-taken", name = name)),
                Err(e) => Err(crate::tr!("attach-cant-paste", error = e.to_string())),
            },
        };
        match saved {
            Ok(name) => {
                app.layout.last_picture = Some(name.trim_end_matches(".png").to_string());
                let link = attachments::image_with_alt(&name, &d.alt);
                app.paste_dialog = None;
                super::editor::insert_block(app, ctx, &link);
                app.status = Some(crate::tr!("attach-pasted", name = name.clone()));
                // Kept at once, so the series goes on after a restart; the session keeps it anyway.
                if let Err(e) = app.write_layout() {
                    app.status = Some(format!("{}, {}", app.status.clone().unwrap_or_default(), crate::tr!("paste-name-not-kept", error = e.to_string())));
                }
                app.commit_attachment_added(Kind::Image, &name);
                app.reload_attachments();
            }
            Err(e) => {
                d.error = Some(e);
                // Back to the name, so it can be fixed at once.
                d.focus = true;
            }
        }
    } else if cancel {
        app.paste_dialog = None;
        app.focus_editor = true;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn png_names() {
        let name = |typed| super::png_name(typed);
        assert_eq!(name(" disk full "), Some("disk full.png".into()));
        assert_eq!(name("disk.PNG"), Some("disk.png".into()));
        assert_eq!(name("db01.example"), Some("db01.example.png".into()));
        assert_eq!(name("año"), Some("año.png".into()));
        assert_eq!(name("../a/b"), Some("ab.png".into()));
        for bad in ["", "  ", ".png", "???", "con"] {
            assert_eq!(name(bad), None, "{bad}");
        }
    }

    #[test]
    fn next_names() {
        let free = |_: &str| false;
        let next = |last| super::next_name(last, free);
        assert_eq!(next("db01-patch-1"), "db01-patch-2");
        assert_eq!(next("shot-09"), "shot-10");
        assert_eq!(next("a-007"), "a-008");
        assert_eq!(next("disk"), "disk-01");
        assert_eq!(next("v2-final"), "v2-final-01");
        assert_eq!(next("99"), "100");
        assert_eq!(next("año"), "año-01");
        // Taken names are skipped, from the first free number on.
        let taken = |n: &str| ["disk-01", "disk-02"].contains(&n);
        assert_eq!(super::next_name("disk", taken), "disk-03");
    }

    #[test]
    fn sizes() {
        assert_eq!(super::size_text(0), "0 B");
        assert_eq!(super::size_text(1023), "1023 B");
        assert_eq!(super::size_text(2048), "2 KB");
        assert_eq!(super::size_text(10 * 1024 * 1024), "10.0 MB");
    }
}

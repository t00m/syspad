//! Dialogs for backup, restore, export and the notes folder.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use eframe::egui;

use super::SyspadApp;
use crate::backup;
use crate::session::Action;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Backup,
    Restore,
    Folder,
    Export,
    Html,
    Mdzip,
}

pub(super) struct FilesDialog {
    pub kind: Kind,
    pub path: String,
    /// Notes to export.
    pub notes: Vec<PathBuf>,
    /// Title of an MDZip export.
    pub title: String,
    /// Secrets found in the notes to export, and in how many notes: the question is showing.
    secrets: Option<(usize, usize)>,
    /// The answer to it: true hides them in the archive.
    hide: Option<bool>,
    /// The path the system dialog returned. It already asked about replacing the file.
    picked: Option<String>,
    /// The typed path whose file exists, and was asked about: Replace overwrites it.
    confirm: Option<String>,
    error: Option<String>,
    /// Answer of an open system dialog.
    browse: Option<Receiver<Option<PathBuf>>>,
}

#[derive(Clone, Copy)]
enum Browse {
    SaveZip,
    SaveNote,
    SaveHtml,
    SaveMdz,
    OpenZip,
    Folder,
}

/// A typed path. `~` is the home folder.
fn typed_path(text: &str) -> Result<PathBuf, String> {
    let text = text.trim();
    let home = || std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let path = match text.strip_prefix('~') {
        Some("") => home(),
        Some(rest) if rest.starts_with(['/', '\\']) => home().map(|h| h.join(&rest[1..])),
        _ => None,
    };
    let path = path.unwrap_or_else(|| PathBuf::from(text));
    if path.is_absolute() { Ok(path) } else { Err(crate::tr!("files-full-path")) }
}

/// Opens a system dialog in a thread, so the window stays alive.
fn browse(what: Browse, start: &str, ctx: &egui::Context) -> Receiver<Option<PathBuf>> {
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    let start = typed_path(start).ok();
    // The picker runs on its own thread, which has no language: its texts are taken here.
    let (zip_name, web_name, md_name) = (crate::tr!("filter-zip"), crate::tr!("filter-web"), crate::tr!("filter-md"));
    let mdz_name = crate::tr!("filter-mdz");
    std::thread::spawn(move || {
        let mut dialog = rfd::FileDialog::new();
        let folder = start.as_ref().and_then(|p| p.ancestors().find(|a| a.is_dir()));
        if let Some(folder) = folder {
            dialog = dialog.set_directory(folder);
        }
        let zip = |d: rfd::FileDialog| d.add_filter(&zip_name, &["zip"]);
        let picked = match what {
            Browse::Folder => dialog.pick_folder(),
            Browse::OpenZip => zip(dialog).pick_file(),
            Browse::SaveZip | Browse::SaveNote | Browse::SaveHtml | Browse::SaveMdz => {
                let name = start.as_ref().and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy();
                let dialog = match what {
                    Browse::SaveZip => zip(dialog),
                    Browse::SaveHtml => dialog.add_filter(&web_name, &["html"]),
                    Browse::SaveMdz => dialog.add_filter(&mdz_name, &["mdz"]),
                    _ => dialog.add_filter(&md_name, &["md"]),
                };
                dialog.set_file_name(name).save_file()
            }
        };
        let _ = tx.send(picked);
        ctx.request_repaint();
    });
    rx
}

/// The file the dialog writes for a typed path, with its extension, and whether the path had it.
/// None for the dialogs that write no file.
fn target(kind: Kind, notes: usize, path: PathBuf) -> Option<(PathBuf, bool)> {
    let ext = match kind {
        Kind::Backup => "zip",
        Kind::Export if notes == 1 => "md",
        Kind::Export => "zip",
        Kind::Html => "html",
        Kind::Mdzip => "mdz",
        Kind::Restore | Kind::Folder => return None,
    };
    Some(with_extension(path, ext))
}

/// Adds the extension if it is missing. True if the path is as it was.
fn with_extension(path: PathBuf, ext: &str) -> (PathBuf, bool) {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) {
        return (path, true);
    }
    let mut name = path.into_os_string();
    name.push(".");
    name.push(ext);
    (PathBuf::from(name), false)
}

impl SyspadApp {
    pub(super) fn open_files(&mut self, kind: Kind) {
        let dir = self.store.dir();
        let path = match kind {
            Kind::Backup => dir.parent().unwrap_or(dir).join(backup::default_name(super::now())).display().to_string(),
            Kind::Restore => String::new(),
            Kind::Folder => dir.display().to_string(),
            Kind::Export | Kind::Html | Kind::Mdzip => String::new(),
        };
        self.files = Some(FilesDialog { kind, path, notes: Vec::new(), title: String::new(), secrets: None, hide: None, picked: None, confirm: None, error: None, browse: None });
    }

    /// Asks where to export notes to.
    pub(super) fn open_export(&mut self, notes: Vec<PathBuf>) {
        let name = match notes.as_slice() {
            [note] => note.file_name().unwrap_or_default().into(),
            _ => PathBuf::from(backup::export_name(super::now())),
        };
        let dir = self.store.dir();
        let path = dir.parent().unwrap_or(dir).join(name).display().to_string();
        self.files = Some(FilesDialog { kind: Kind::Export, path, notes, title: String::new(), secrets: None, hide: None, picked: None, confirm: None, error: None, browse: None });
    }

    /// Asks where to export notes as an MDZip archive, and its title.
    pub(super) fn open_export_mdzip(&mut self, notes: Vec<PathBuf>) {
        let dir = self.store.dir();
        let path = dir.parent().unwrap_or(dir).join(crate::mdzip::export::default_name(super::now())).display().to_string();
        let metas: Vec<_> = self.notes.iter().filter(|n| notes.contains(&n.path)).cloned().collect();
        let title = crate::mdzip::export::default_title(&metas);
        self.files = Some(FilesDialog { kind: Kind::Mdzip, path, notes, title, secrets: None, hide: None, picked: None, confirm: None, error: None, browse: None });
    }

    /// Asks where to save a note as a web page.
    pub(super) fn open_export_html(&mut self, note: PathBuf) {
        let name = note.with_extension("html").file_name().unwrap_or_default().to_owned();
        let dir = self.store.dir();
        let path = dir.parent().unwrap_or(dir).join(name).display().to_string();
        self.files = Some(FilesDialog { kind: Kind::Html, path, notes: vec![note], title: String::new(), secrets: None, hide: None, picked: None, confirm: None, error: None, browse: None });
    }

    /// Does what the dialog is for. The error is shown in the dialog.
    /// `replace`: the system dialog asked about the path. `confirmed`: Replace was clicked for the file it names.
    fn run_files(&mut self, kind: Kind, path: PathBuf, replace: bool, confirmed: bool, ctx: &egui::Context) -> Result<(), String> {
        let notes = self.files.as_ref().map_or(0, |f| f.notes.len());
        let replace = |path: &PathBuf| confirmed || (replace && target(kind, notes, path.clone()).is_some_and(|(_, same)| same));
        match kind {
            Kind::Backup => {
                let replace = replace(&path);
                let (path, _) = with_extension(path, "zip");
                let n = backup::backup(self.store.dir(), &path, replace).map_err(|e| crate::tr!("files-cant-back-up", error = e.to_string()))?;
                self.status = Some(crate::tr!("files-backed-up", n = n, path = path.display().to_string()));
            }
            Kind::Export => {
                // Copies the files as saved: unsaved changes are not in them.
                let notes = self.files.as_ref().map(|f| f.notes.clone()).unwrap_or_default();
                let replace = replace(&path);
                let (path, _) = with_extension(path, if notes.len() == 1 { "md" } else { "zip" });
                backup::export(&notes, &path, replace).map_err(|e| crate::tr!("files-cant-export", error = e.to_string()))?;
                self.status = Some(crate::tr!("files-exported", notes = super::count_notes(notes.len()), path = path.display().to_string()));
            }
            Kind::Mdzip => {
                // Copies the files as saved: unsaved changes are not in them.
                let (notes, title, hide) = self.files.as_ref().map(|f| (f.notes.clone(), f.title.trim().to_string(), f.hide == Some(true))).unwrap_or_default();
                let replace = replace(&path);
                let (path, _) = with_extension(path, "mdz");
                let title = if title.is_empty() {
                    let metas: Vec<_> = self.notes.iter().filter(|n| notes.contains(&n.path)).cloned().collect();
                    crate::mdzip::export::default_title(&metas)
                } else {
                    title
                };
                let opts = crate::mdzip::export::Options { title, hide_secrets: hide, now: chrono::Local::now() };
                let done = crate::mdzip::export::export(&notes, self.store.dir(), &opts, &path, replace)
                    .map_err(|e| crate::tr!("files-cant-export", error = e.to_string()))?;
                let files = crate::tr!("mdz-files-count", n = done.resources);
                let mut status = crate::tr!("files-mdzip-exported", notes = super::count_notes(done.notes), files = files, path = path.display().to_string());
                if done.links_out > 0 {
                    status.push(' ');
                    status.push_str(&crate::tr!("files-mdzip-links-out", n = done.links_out));
                }
                if !done.missing.is_empty() {
                    status.push(' ');
                    status.push_str(&crate::tr!("files-mdzip-missing", names = done.missing.join(", ")));
                }
                self.status = Some(status);
            }
            Kind::Html => {
                let note = self.files.as_ref().and_then(|f| f.notes.first().cloned()).ok_or_else(|| crate::tr!("files-no-note"))?;
                let replace = replace(&path);
                let (path, _) = with_extension(path, "html");
                let linked_from: Vec<String> = self.backlink_rows(&super::note_name(&note)).into_iter().map(|(label, _)| label).collect();
                backup::export_html(&note, self.store.dir(), &linked_from, &path, replace).map_err(|e| crate::tr!("files-cant-export", error = e.to_string()))?;
                // The web browser shows it at once, ready to read or print as PDF.
                let rx = (self.open_file)(&path);
                self.opening.push((path.display().to_string(), rx));
                self.status = Some(crate::tr!("files-exported-html", path = path.display().to_string()));
            }
            Kind::Restore => {
                let result = backup::restore(self.store.dir(), &path);
                self.rescan();
                self.status = Some(restored_text(&result.map_err(|e| crate::tr!("files-cant-restore", error = e.to_string()))?));
            }
            Kind::Folder => {
                std::fs::create_dir_all(&path)
                    .and_then(|()| std::fs::read_dir(&path).map(|_| ()))
                    .map_err(|e| crate::tr!("files-cant-use", path = path.display().to_string(), error = e.to_string()))?;
                self.request(Action::UseFolder(path), ctx);
            }
        }
        Ok(())
    }
}

/// What a restore did, in the window's language.
fn restored_text(r: &backup::Restored) -> String {
    let mut text = crate::tr!("files-restored", n = r.added.saturating_add(r.kept_both));
    if r.kept_both > 0 {
        text.push_str(&crate::tr!("files-restored-both", n = r.kept_both));
    }
    if r.same > 0 {
        text.push_str(&crate::tr!("files-restored-same", n = r.same));
    }
    text
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    // Questions about the open note come first.
    if app.conflict || app.session.pending.is_some() {
        return;
    }
    let default_dir = app.folders.as_ref().map(|f| f.default_dir());
    let Some(d) = &mut app.files else { return };
    match d.browse.as_ref().map(|b| b.try_recv()) {
        Some(Ok(picked)) => {
            d.browse = None;
            if let Some(path) = picked {
                d.path = path.display().to_string();
                d.picked = Some(d.path.clone());
                d.error = None;
            }
        }
        Some(Err(TryRecvError::Disconnected)) => {
            d.browse = None;
            d.error = Some(crate::tr!("files-no-dialog"));
        }
        _ => {}
    }
    let (title, text, button) = match d.kind {
        Kind::Backup => ("files-backup-title", "files-backup-text", "files-backup-button"),
        Kind::Restore => ("files-restore-title", "files-restore-text", "files-restore-button"),
        Kind::Folder => ("files-folder-title", "files-folder-text", "files-folder-button"),
        Kind::Export if d.notes.len() == 1 => ("files-export-note-title", "files-export-note-text", "files-export-button"),
        Kind::Export => ("files-export-notes-title", "files-export-notes-text", "files-export-button"),
        Kind::Html => ("files-html-title", "files-html-text", "files-export-button"),
        Kind::Mdzip => ("files-mdzip-title", "files-mdzip-text", "files-export-button"),
    };
    let text_of = |id: &str| crate::i18n::with(|loader| loader.get(id));
    let (title, text, button) = (text_of(title), text_of(text), text_of(button));
    let (mut go, mut cancel) = (false, false);
    let modal = egui::Modal::new(egui::Id::unique("files")).show(ctx, |ui| {
        ui.set_width(480.0);
        ui.heading(title);
        ui.label(text);
        ui.add_space(6.0);
        let hint = if d.kind == Kind::Restore { crate::tr!("files-hint-restore") } else { crate::tr!("files-hint-path") };
        let resp = ui.add(egui::TextEdit::singleline(&mut d.path).hint_text(hint).desired_width(f32::INFINITY));
        if resp.changed() {
            d.error = None;
            d.confirm = None;
        }
        go = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            let choices: &[(&str, Browse)] = match d.kind {
                Kind::Backup => &[("files-browse", Browse::SaveZip)],
                Kind::Restore => &[("files-choose-zip", Browse::OpenZip), ("files-choose-folder", Browse::Folder)],
                Kind::Folder => &[("files-browse", Browse::Folder)],
                Kind::Export if d.notes.len() == 1 => &[("files-browse", Browse::SaveNote)],
                Kind::Export => &[("files-browse", Browse::SaveZip)],
                Kind::Html => &[("files-browse", Browse::SaveHtml)],
                Kind::Mdzip => &[("files-browse", Browse::SaveMdz)],
            };
            for (id, what) in choices {
                if ui.add_enabled(d.browse.is_none(), egui::Button::new(text_of(id))).clicked() {
                    d.browse = Some(browse(*what, &d.path, ctx));
                }
            }
            if let Some(dir) = default_dir.filter(|_| d.kind == Kind::Folder)
                && ui.button(crate::tr!("files-default-folder")).on_hover_text(crate::tr!("files-default-folder-hover")).clicked()
            {
                d.path = dir.display().to_string();
                d.error = None;
            }
        });
        if d.kind == Kind::Mdzip {
            ui.horizontal(|ui| {
                let label = ui.label(crate::tr!("files-mdzip-name"));
                ui.add(egui::TextEdit::singleline(&mut d.title).desired_width(f32::INFINITY)).labelled_by(label.id);
            });
        }
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        let asking = d.confirm.as_ref() == Some(&d.path);
        if asking {
            let file = typed_path(&d.path).ok().and_then(|p| target(d.kind, d.notes.len(), p));
            let name = file.map(|(p, _)| p.display().to_string()).unwrap_or_default();
            ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("files-replace-ask", path = name));
        }
        if let Some((secrets, notes)) = d.secrets {
            ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("files-mdzip-secrets", secrets = secrets, notes = super::count_notes(notes)));
        }
        ui.separator();
        ui.horizontal(|ui| {
            if d.secrets.is_some() {
                for (key, hide) in [("files-mdzip-hide", true), ("files-mdzip-as-is", false)] {
                    if ui.button(text_of(key)).clicked() {
                        d.hide = Some(hide);
                        go = true;
                    }
                }
            } else {
                go |= ui.button(if asking { crate::tr!("files-replace") } else { button.clone() }).clicked();
            }
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    // Enter in the text box also counts as leaving it, so only Esc closes here.
    if cancel || (modal.is_top_modal && ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
        app.files = None;
        app.focus_editor = true;
    } else if go {
        let (kind, replace) = (d.kind, d.picked.as_ref() == Some(&d.path));
        let confirmed = d.confirm.as_ref() == Some(&d.path);
        // A file that is there, and that nobody was asked about yet, gets the question first.
        let exists = |path: &PathBuf| target(kind, d.notes.len(), path.clone()).is_some_and(|(p, same)| p.is_file() && !(replace && same));
        let result = match typed_path(&d.path) {
            Ok(path) if !confirmed && exists(&path) => {
                d.confirm = Some(d.path.clone());
                d.error = None;
                return;
            }
            // Secrets get a question before anything is written.
            Ok(_) if kind == Kind::Mdzip && d.hide.is_none() && crate::mdzip::export::secrets(&d.notes).0 > 0 => {
                d.secrets = Some(crate::mdzip::export::secrets(&d.notes));
                d.error = None;
                return;
            }
            Ok(path) => app.run_files(kind, path, replace, confirmed, ctx),
            Err(e) => Err(e),
        };
        match result {
            Ok(()) => {
                app.files = None;
                app.focus_editor = true;
            }
            Err(e) => {
                if let Some(d) = &mut app.files {
                    d.error = Some(e);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_paths_are_full_paths() {
        assert!(typed_path("notes").is_err());
        assert!(typed_path("").is_err());
        assert_eq!(typed_path(" /srv/notes "), Ok("/srv/notes".into()));
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        assert_eq!(typed_path("~/a/b"), Ok(home.join("a/b")));
        assert_eq!(typed_path("~"), Ok(home));
        assert!(typed_path("~bob/x").is_err());
    }
}

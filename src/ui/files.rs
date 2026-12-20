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
}

pub(super) struct FilesDialog {
    pub kind: Kind,
    pub path: String,
    /// Notes to export.
    pub notes: Vec<PathBuf>,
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
    if path.is_absolute() { Ok(path) } else { Err("Give a full path".into()) }
}

/// Opens a system dialog in a thread, so the window stays alive.
fn browse(what: Browse, start: &str, ctx: &egui::Context) -> Receiver<Option<PathBuf>> {
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    let start = typed_path(start).ok();
    std::thread::spawn(move || {
        let mut dialog = rfd::FileDialog::new();
        let folder = start.as_ref().and_then(|p| p.ancestors().find(|a| a.is_dir()));
        if let Some(folder) = folder {
            dialog = dialog.set_directory(folder);
        }
        let zip = |d: rfd::FileDialog| d.add_filter("Zip file", &["zip"]);
        let picked = match what {
            Browse::Folder => dialog.pick_folder(),
            Browse::OpenZip => zip(dialog).pick_file(),
            Browse::SaveZip | Browse::SaveNote | Browse::SaveHtml => {
                let name = start.as_ref().and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy();
                let dialog = match what {
                    Browse::SaveZip => zip(dialog),
                    Browse::SaveHtml => dialog.add_filter("Web page", &["html"]),
                    _ => dialog.add_filter("Markdown file", &["md"]),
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
            Kind::Export | Kind::Html => String::new(),
        };
        self.files = Some(FilesDialog { kind, path, notes: Vec::new(), picked: None, confirm: None, error: None, browse: None });
    }

    /// Asks where to export notes to.
    pub(super) fn open_export(&mut self, notes: Vec<PathBuf>) {
        let name = match notes.as_slice() {
            [note] => note.file_name().unwrap_or_default().into(),
            _ => PathBuf::from(backup::export_name(super::now())),
        };
        let dir = self.store.dir();
        let path = dir.parent().unwrap_or(dir).join(name).display().to_string();
        self.files = Some(FilesDialog { kind: Kind::Export, path, notes, picked: None, confirm: None, error: None, browse: None });
    }

    /// Asks where to save a note as a web page.
    pub(super) fn open_export_html(&mut self, note: PathBuf) {
        let name = note.with_extension("html").file_name().unwrap_or_default().to_owned();
        let dir = self.store.dir();
        let path = dir.parent().unwrap_or(dir).join(name).display().to_string();
        self.files = Some(FilesDialog { kind: Kind::Html, path, notes: vec![note], picked: None, confirm: None, error: None, browse: None });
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
                let n = backup::backup(self.store.dir(), &path, replace).map_err(|e| format!("Can't back up: {e}"))?;
                let files = if n == 1 { "file" } else { "files" };
                self.status = Some(format!("Backed up {n} {files} to {}", path.display()));
            }
            Kind::Export => {
                // Copies the files as saved: unsaved changes are not in them.
                let notes = self.files.as_ref().map(|f| f.notes.clone()).unwrap_or_default();
                let replace = replace(&path);
                let (path, _) = with_extension(path, if notes.len() == 1 { "md" } else { "zip" });
                backup::export(&notes, &path, replace).map_err(|e| format!("Can't export: {e}"))?;
                self.status = Some(format!("Exported {} to {}", super::count_notes(notes.len()), path.display()));
            }
            Kind::Html => {
                let note = self.files.as_ref().and_then(|f| f.notes.first().cloned()).ok_or("There is no note to export")?;
                let replace = replace(&path);
                let (path, _) = with_extension(path, "html");
                let linked_from: Vec<String> = self.backlink_rows(&super::note_name(&note)).into_iter().map(|(label, _)| label).collect();
                backup::export_html(&note, self.store.dir(), &linked_from, &path, replace).map_err(|e| format!("Can't export: {e}"))?;
                // The web browser shows it at once, ready to read or print as PDF.
                let rx = (self.open_file)(&path);
                self.opening.push((path.display().to_string(), rx));
                self.status = Some(format!("Exported {}. Print it from the web browser to get a PDF", path.display()));
            }
            Kind::Restore => {
                let result = backup::restore(self.store.dir(), &path);
                self.rescan();
                self.status = Some(result.map_err(|e| format!("Can't restore: {e}"))?.to_string());
            }
            Kind::Folder => {
                std::fs::create_dir_all(&path)
                    .and_then(|()| std::fs::read_dir(&path).map(|_| ()))
                    .map_err(|e| format!("Can't use {}: {e}", path.display()))?;
                self.request(Action::UseFolder(path), ctx);
            }
        }
        Ok(())
    }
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
            d.error = Some("The system file dialog is not available. Type the path".into());
        }
        _ => {}
    }
    let (title, text, button) = match d.kind {
        Kind::Backup => ("Back up notes", "Saves all notes, templates and bookmarks to a zip file. The trash is not included.", "Back up"),
        Kind::Restore => (
            "Restore notes",
            "Adds the notes of a backup to this notes folder. Nothing is deleted or overwritten: if a note differs, both versions are kept.",
            "Restore",
        ),
        Kind::Folder => (
            "Notes folder",
            "syspad reads and saves notes here, now and in future sessions. Your notes are not moved.",
            "Use this folder",
        ),
        Kind::Export if d.notes.len() == 1 => ("Export note", "Saves a copy of the note as a Markdown file.", "Export"),
        Kind::Export => ("Export notes", "Saves a copy of the selected notes to a zip file.", "Export"),
        Kind::Html => (
            "Export as HTML",
            "Saves the note as one web page, with its images inside. A web browser shows it, and prints it as PDF.",
            "Export",
        ),
    };
    let (mut go, mut cancel) = (false, false);
    let modal = egui::Modal::new(egui::Id::unique("files")).show(ctx, |ui| {
        ui.set_width(480.0);
        ui.heading(title);
        ui.label(text);
        ui.add_space(6.0);
        let hint = if d.kind == Kind::Restore { "A .zip backup or a folder" } else { "Full path" };
        let resp = ui.add(egui::TextEdit::singleline(&mut d.path).hint_text(hint).desired_width(f32::INFINITY));
        if resp.changed() {
            d.error = None;
            d.confirm = None;
        }
        go = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            let choices: &[(&str, Browse)] = match d.kind {
                Kind::Backup => &[("Browse…", Browse::SaveZip)],
                Kind::Restore => &[("Choose zip…", Browse::OpenZip), ("Choose folder…", Browse::Folder)],
                Kind::Folder => &[("Browse…", Browse::Folder)],
                Kind::Export if d.notes.len() == 1 => &[("Browse…", Browse::SaveNote)],
                Kind::Export => &[("Browse…", Browse::SaveZip)],
                Kind::Html => &[("Browse…", Browse::SaveHtml)],
            };
            for (label, what) in choices {
                if ui.add_enabled(d.browse.is_none(), egui::Button::new(*label)).clicked() {
                    d.browse = Some(browse(*what, &d.path, ctx));
                }
            }
            if let Some(dir) = default_dir.filter(|_| d.kind == Kind::Folder)
                && ui.button("Default folder").on_hover_text("Where syspad keeps notes if you choose nothing").clicked()
            {
                d.path = dir.display().to_string();
                d.error = None;
            }
        });
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        let asking = d.confirm.as_ref() == Some(&d.path);
        if asking {
            let file = typed_path(&d.path).ok().and_then(|p| target(d.kind, d.notes.len(), p));
            let name = file.map(|(p, _)| p.display().to_string()).unwrap_or_default();
            ui.colored_label(ui.visuals().warn_fg_color, format!("{name} already exists. Replace it?"));
        }
        ui.separator();
        ui.horizontal(|ui| {
            go |= ui.button(if asking { "Replace" } else { button }).clicked();
            cancel = ui.button("Cancel").clicked();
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

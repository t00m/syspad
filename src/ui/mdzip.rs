//! The Import MDZip window: what an `.mdz` archive holds and what importing it creates, before anything is saved.

use std::path::{Path, PathBuf};

use eframe::egui;

use super::SyspadApp;
use crate::mdzip::archive::{self, Archive};
use crate::mdzip::import::{self, NotePlan, Origin, Plan};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Notes,
    Support,
    Resources,
    Report,
}

pub(super) struct MdzipWindow {
    /// The archive file name, as shown.
    name: String,
    archive: Archive,
    pub plan: Plan,
    tab: Tab,
    /// The typed project; empty takes the archive name.
    project: String,
    /// The note or support file shown in full, by tab and index.
    showing: Option<(bool, usize)>,
}

/// True for a file that opens in the Import MDZip window.
pub(super) fn is_mdz(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("mdz"))
}

impl SyspadApp {
    /// Opens each archive in the Import MDZip window, one after the other. A refused archive is reported.
    pub(super) fn open_mdz(&mut self, paths: Vec<PathBuf>) {
        self.mdz_queue.extend(paths);
        while self.mdzip.is_none() && !self.mdz_queue.is_empty() {
            let path = self.mdz_queue.remove(0);
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            match archive::open(&path) {
                Ok(mut archive) => {
                    let plan = import::plan(&mut archive, "", self.store.dir(), super::now());
                    self.mdzip = Some(MdzipWindow { name, archive, plan, tab: Tab::Notes, project: String::new(), showing: None });
                }
                Err(e) => self.import_reports.push(format!("{name}: {e}")),
            }
        }
    }

    /// Saves what the window says, then opens the next archive waiting, if any.
    fn import_mdz(&mut self) {
        let Some(mut w) = self.mdzip.take() else { return };
        let (outcome, files) = import::save(&w.plan, &mut w.archive, self.store.dir());
        for (kind, name) in &files {
            self.commit_attachment_added(*kind, name);
        }
        let notes = super::count_notes(outcome.saved.len());
        let files = crate::tr!("mdz-files-count", n = files.len());
        self.status = Some(crate::tr!("mdz-imported", notes = notes, files = files, name = w.name));
        self.finish_import(outcome);
        self.open_mdz(Vec::new());
    }
}

/// The text of where a timestamp comes from.
fn origin_text(origin: Origin) -> String {
    let key = match origin {
        Origin::FileName => "mdz-from-file-name",
        Origin::FrontMatter => "mdz-from-front-matter",
        Origin::Manifest => "mdz-from-manifest",
        Origin::Entry => "mdz-from-entry",
        Origin::Now => "mdz-from-now",
        Origin::Notes => "mdz-from-notes",
    };
    crate::i18n::with(|loader| loader.get(key))
}

/// One row per note or support file: its tick, the file it becomes, where its date comes from, and Show.
/// True if a tick changed.
fn rows(ui: &mut egui::Ui, notes: &mut [NotePlan], support: bool, showing: &mut Option<(bool, usize)>) -> bool {
    let mut changed = false;
    for (i, n) in notes.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            changed |= ui.checkbox(&mut n.tick, &n.source).changed();
            ui.label(format!("{} {}", egui_phosphor::regular::ARROW_RIGHT, n.name));
            ui.weak(format!("· {}", origin_text(n.from)));
            let open = *showing == Some((support, i));
            let label = if open { crate::tr!("mdz-hide") } else { crate::tr!("mdz-view") };
            if ui.button(label).clicked() {
                *showing = if open { None } else { Some((support, i)) };
            }
        });
    }
    changed
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    // Questions about the open note come first.
    if app.conflict || app.session.pending.is_some() {
        return;
    }
    let dir = app.store.dir().to_path_buf();
    let Some(w) = &mut app.mdzip else { return };
    let (mut go, mut cancel) = (false, false);
    let modal = egui::Modal::new(egui::Id::unique("mdzip")).show(ctx, |ui| {
        ui.set_width(680.0);
        ui.heading(crate::tr!("mdz-import-title", name = w.name.clone()));
        ui.horizontal(|ui| {
            let label = ui.label(crate::tr!("mdz-project"));
            let edit = egui::TextEdit::singleline(&mut w.project).hint_text(w.plan.project.clone()).desired_width(240.0);
            if ui.add(edit).labelled_by(label.id).changed() {
                import::rename(&mut w.plan, &w.project, &dir);
            }
        });
        // Above the tabs, so it shows whichever tab is open.
        if let Some(warning) = &w.plan.entry_warning {
            ui.colored_label(ui.visuals().warn_fg_color, warning);
        }
        ui.horizontal(|ui| {
            let tabs = [
                (Tab::Notes, crate::tr!("mdz-tab-notes", n = w.plan.notes.len())),
                (Tab::Support, crate::tr!("mdz-tab-support", n = w.plan.support.len())),
                (Tab::Resources, crate::tr!("mdz-tab-resources", n = w.plan.resources.len())),
                (Tab::Report, crate::tr!("mdz-tab-report", n = w.plan.report.len())),
            ];
            for (tab, label) in tabs {
                if ui.selectable_label(w.tab == tab, label).clicked() {
                    w.tab = tab;
                }
            }
        });
        ui.separator();
        let list = egui::ScrollArea::vertical().id_salt("mdzip-list").max_height(220.0).show(ui, |ui| match w.tab {
            Tab::Notes => rows(ui, &mut w.plan.notes, false, &mut w.showing),
            Tab::Support => {
                ui.weak(crate::tr!("mdz-support-hint"));
                rows(ui, &mut w.plan.support, true, &mut w.showing)
            }
            Tab::Resources => {
                for r in &w.plan.resources {
                    let mut line = format!("{} {} {}", r.source, egui_phosphor::regular::ARROW_RIGHT, r.target());
                    if r.reuse {
                        line.push_str(&format!(" · {}", crate::tr!("mdz-reused")));
                    }
                    ui.label(line);
                }
                false
            }
            Tab::Report => {
                if w.plan.report.is_empty() {
                    ui.label(crate::tr!("mdz-nothing"));
                }
                for line in &w.plan.report {
                    ui.label(line);
                }
                false
            }
        });
        // Support files sort next to the notes that are ticked.
        if list.inner {
            import::rename(&mut w.plan, &w.project, &dir);
        }
        let shown = match (w.tab, w.showing) {
            (Tab::Notes, Some((false, i))) => w.plan.notes.get(i),
            (Tab::Support, Some((true, i))) => w.plan.support.get(i),
            _ => None,
        };
        if let Some(n) = shown {
            ui.separator();
            // Images stay links: they are in the archive, not in the notes folder yet.
            let text = n.text.clone();
            ui.allocate_ui(egui::vec2(ui.available_width(), 260.0), |ui| {
                super::preview::show(ui, &text, u64::MAX - 2, None, None, None, &[], None);
            });
        }
        ui.separator();
        ui.horizontal(|ui| {
            go = ui.button(crate::tr!("mdz-import")).clicked();
            cancel = ui.button(crate::tr!("cancel")).clicked();
        });
    });
    if go {
        app.import_mdz();
    } else if cancel || modal.should_close() {
        app.mdzip = None;
        app.open_mdz(Vec::new());
    }
}

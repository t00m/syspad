//! Search by meaning in the window: the download and its switch, and the notes closest to a search.

use std::path::PathBuf;

use eframe::egui;

use super::agent::problem_text;
use super::SyspadApp;
use crate::assistant::{Pending, Problem};
use crate::meaning::{self, files, Finder};
use crate::store::NoteMeta;

/// Most notes in the list: every note is close to a search in some way, and the far ones only get in the way.
const MOST: usize = 20;
/// The line in the file with the choices of this computer.
const KEY: &str = "meaning";

#[derive(Default)]
pub(super) struct Meaning {
    /// Folder of the model. None keeps the feature out of sight.
    dir: Option<PathBuf>,
    on: bool,
    /// The choice changed and is not saved yet.
    changed: bool,
    /// The notes folder the thread works on, and the thread.
    finder: Option<(PathBuf, Finder)>,
    /// The state of the notes it got last.
    sent: Option<u64>,
    fetching: Option<Pending<Result<(), Problem>>>,
    message: Option<String>,
    /// Stands for the model in tests.
    #[cfg(test)]
    pub(super) loader: Option<fn() -> meaning::Loader>,
}

impl Meaning {
    pub(super) fn of(folders: &crate::folder::FolderConfig) -> Self {
        let text = folders.text().unwrap_or_default();
        let on = text.lines().any(|l| l.split_once('=').is_some_and(|(k, v)| k.trim() == KEY && v.trim() == "on"));
        Self { dir: Some(folders.model_dir()), on, ..Self::default() }
    }

    fn is_here(&self) -> bool {
        #[cfg(test)]
        if self.loader.is_some() {
            return true;
        }
        self.dir.as_deref().is_some_and(files::present)
    }

    fn loader(&self, dir: PathBuf) -> meaning::Loader {
        #[cfg(test)]
        if let Some(loader) = self.loader {
            return loader();
        }
        meaning::loader(dir)
    }

    /// True if a search can use it.
    pub(super) fn is_on(&self) -> bool {
        self.finder.is_some()
    }

    /// How much of the notes is read, in percent, while it is not all.
    fn reading(&self) -> Option<usize> {
        let (read, all) = self.finder.as_ref()?.1.progress();
        (read < all).then(|| read * 100 / all)
    }

    /// Asks for the notes closest to the search, and gives those of the last answer that are in `found`.
    pub(super) fn closest(&self, query: &str, found: &[(NoteMeta, String)]) -> Vec<(NoteMeta, String)> {
        let Some((_, finder)) = &self.finder else { return Vec::new() };
        finder.ask(query);
        let Some(ranking) = finder.ranking() else { return Vec::new() };
        let metas: std::collections::HashMap<_, _> = found.iter().map(|(m, _)| (&m.path, m)).collect();
        ranking.notes.iter().filter_map(|(path, line)| Some(((*metas.get(path)?).clone(), line.clone()))).take(MOST).collect()
    }

    /// Above the list: that it is sorted by meaning, and what is still going on.
    pub(super) fn heading(&self, ui: &mut egui::Ui) {
        let Some((_, finder)) = &self.finder else { return };
        if let Some(e) = finder.error() {
            ui.colored_label(ui.visuals().error_fg_color, crate::tr!("meaning-failed", error = e));
            return;
        }
        ui.weak(crate::tr!("meaning-closest")).on_hover_text(crate::tr!("meaning-closest-hover"));
        if let Some(part) = self.reading() {
            ui.weak(crate::tr!("meaning-reading", part = part));
        }
    }

    /// The section of the "AI and agents" window.
    pub(super) fn settings(&mut self, ui: &mut egui::Ui) {
        let Some(dir) = self.dir.clone() else { return };
        ui.separator();
        ui.strong(crate::tr!("meaning-title"));
        ui.label(crate::tr!("meaning-about"));
        let mega = |bytes: u64| (bytes.div_ceil(1_000_000)).to_string();
        if self.fetching.is_some() {
            let arrived = files::arrived(&dir);
            ui.horizontal(|ui| {
                let text = crate::tr!("meaning-arrived", now = mega(arrived), all = mega(files::TOTAL));
                ui.add(egui::ProgressBar::new(arrived as f32 / files::TOTAL as f32).desired_width(300.0).text(text));
                if ui.button(crate::tr!("agent-stop")).clicked() {
                    self.fetching = None;
                }
            });
            ui.ctx().request_repaint_after_secs(0.3);
        } else if self.is_here() {
            self.changed |= ui.checkbox(&mut self.on, crate::tr!("meaning-use")).changed();
            if let Some(part) = self.reading() {
                ui.weak(crate::tr!("meaning-reading", part = part));
            }
            if ui.button(crate::tr!("meaning-remove")).on_hover_text(crate::tr!("meaning-remove-hover")).clicked() {
                self.changed |= self.on;
                self.on = false;
                self.finder = None;
                self.message = files::remove(&dir).err().map(|e| crate::tr!("meaning-failed", error = e.to_string()));
            }
        } else {
            ui.label(crate::tr!("meaning-needs", size = mega(files::TOTAL)));
            if ui.button(crate::tr!("meaning-download")).clicked() {
                let ctx = ui.ctx().clone();
                self.message = None;
                self.fetching = Some(Pending::start(move || ctx.request_repaint(), move |stop| files::fetch(&dir, stop)));
            }
        }
        if let Some(message) = &self.message {
            ui.colored_label(ui.visuals().error_fg_color, message);
        }
    }
}

impl SyspadApp {
    /// Keeps the thread of the search by meaning in step with the choice and the notes.
    pub(super) fn watch_meaning(&mut self, ctx: &egui::Context) {
        let m = &mut self.meaning;
        if let Some(result) = m.fetching.as_ref().and_then(Pending::poll) {
            m.fetching = None;
            match result.unwrap_or(Err(Problem::Empty)) {
                Ok(()) => (m.on, m.changed) = (true, true),
                Err(problem) => m.message = Some(problem_text(&problem)),
            }
        }
        if std::mem::take(&mut m.changed) {
            let line = format!("{KEY} = {}\n", if m.on { "on" } else { "off" });
            if let Some(Err(e)) = self.folders.as_ref().map(|f| f.write_keys(|k| k == KEY, &line)) {
                self.status = Some(crate::tr!("ai-cant-save", error = e.to_string()));
            }
        }
        let notes = self.store.dir();
        if !m.on || m.finder.as_ref().is_some_and(|(dir, _)| dir != notes) {
            m.finder = None;
        }
        if !m.on {
            return;
        }
        if m.finder.is_none() {
            // The files went away, such as in a cleanup: it can be downloaded again.
            let Some(dir) = m.dir.clone().filter(|_| m.is_here()) else {
                m.on = false;
                return;
            };
            let woke = ctx.clone();
            let finder = Finder::start(m.loader(dir.clone()), meaning::numbers_file(&dir, notes), move || woke.request_repaint());
            m.finder = Some((notes.to_path_buf(), finder));
            m.sent = None;
        }
        if m.sent != Some(self.index_gen)
            && let Some((_, finder)) = &m.finder
        {
            finder.read(self.index.texts());
            m.sent = Some(self.index_gen);
        }
    }
}

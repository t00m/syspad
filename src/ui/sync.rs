//! Git sync in the window: the switch in the ☰ menu, the turn-on dialog and the git events.

use std::time::Duration;

use eframe::egui;

use super::SyspadApp;
use crate::git::{Event, Git, GitError, Request, Worker};

/// Text of the turn-on dialog about where notes go.
pub(super) const PRIVATE: &str = "Notes are pushed to this server. Use a private repository: notes can hold passwords and host names.";

/// Why the worker was asked to inspect the repository.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Inspecting {
    /// The user turns sync on: the answer opens the dialog.
    TurnOn,
    /// syspad starts with sync on: the answer starts the first sync.
    Start,
}

/// State of git sync for the notes folder.
#[derive(Default)]
pub(super) struct SyncState {
    /// Runs git while sync is on, or while the turn-on dialog waits.
    pub(super) worker: Option<Worker>,
    pub(super) inspecting: Option<Inspecting>,
    /// Open turn-on dialog: the upstream URL, or why there is none.
    pub(super) confirm: Option<String>,
    /// The start-up check of this notes folder is done.
    pub(super) checked: bool,
    /// Commits held back because a note may hold a secret, first one asked about.
    pub(super) secrets: Vec<Held>,
    /// Commits the user kept local; they join the next commit of the same file.
    pub(super) kept: Vec<Held>,
    /// A sync is asked for or running.
    pub(super) running: bool,
    /// Time of the last good sync, and why the last one failed.
    pub(super) last: Option<chrono::NaiveDateTime>,
    pub(super) error: Option<String>,
    /// Window time of the next timed sync.
    pub(super) next_sync: f64,
    /// Syncs started, for the tests.
    pub(super) syncs: u32,
}

/// A commit held back for a possible secret in `file`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Held {
    pub(super) paths: Vec<String>,
    pub(super) message: String,
    /// Path of the file with the secret, relative to the notes folder.
    pub(super) file: String,
}

/// File name of a path relative to the notes folder.
fn file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

impl SyspadApp {
    /// True while saves are committed: sync is on and not waiting for the user's yes.
    pub(super) fn sync_on(&self) -> bool {
        self.settings.git_sync && self.sync.worker.is_some() && self.sync.confirm.is_none() && self.sync.inspecting != Some(Inspecting::TurnOn)
    }

    /// Path of a file in the notes folder as git takes it: relative, with `/`.
    pub(super) fn rel(&self, path: &std::path::Path) -> String {
        let rel = path.strip_prefix(self.store.dir()).unwrap_or(path);
        rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
    }

    /// Commits these files with sync on. A note or template that may hold a secret holds the
    /// commit back and asks the user first.
    pub(super) fn commit_paths(&mut self, paths: Vec<String>, message: String) {
        if !self.sync_on() {
            return;
        }
        let (mut paths, mut message) = (paths, message);
        // A rename kept local goes in with the next commit of the note, so the old name is not left behind.
        while let Some(i) = self.sync.kept.iter().position(|k| paths.contains(&k.file)) {
            let kept = self.sync.kept.remove(i);
            if paths.len() == 1 && kept.paths.len() > 1 {
                message = kept.message;
            }
            let new: Vec<String> = kept.paths.into_iter().filter(|p| !paths.contains(p)).collect();
            paths.splice(0..0, new);
        }
        let secret = paths.iter().find(|p| {
            p.ends_with(".md")
                && std::fs::read_to_string(self.store.dir().join(p)).is_ok_and(|text| !crate::redact::find(&text).is_empty())
        });
        if let Some(file) = secret.cloned() {
            self.sync.secrets.retain(|h| h.file != file);
            self.sync.secrets.push(Held { paths, message, file });
            return;
        }
        let file = paths.last().map(|p| file_name(p).to_string()).unwrap_or_default();
        self.send(Request::Commit { paths, message, file });
    }

    /// Commits a saved note, or its rename when the project changed.
    pub(super) fn commit_saved(&mut self, old: Option<&std::path::Path>, new: &std::path::Path) {
        let new = self.rel(new);
        match old.map(|o| self.rel(o)).filter(|o| *o != new) {
            Some(old) => {
                let message = crate::git::rename_message(file_name(&old), file_name(&new));
                self.commit_paths(vec![old, new], message);
                self.commit_bookmarks();
            }
            None => {
                let message = crate::git::save_message(file_name(&new));
                self.commit_paths(vec![new], message);
            }
        }
    }

    /// Commits notes moved to the trash.
    pub(super) fn commit_deleted(&mut self, paths: &[std::path::PathBuf]) {
        for path in paths {
            let rel = self.rel(path);
            let message = crate::git::delete_message(file_name(&rel));
            self.commit_paths(vec![rel], message);
        }
    }

    /// Commits a template saved under `name`, renamed from `old` if given.
    pub(super) fn commit_template(&mut self, old: Option<&str>, name: &str) {
        let path = |n: &str| self.rel(&crate::templates::path(self.store.dir(), n));
        let new = path(name);
        let mut paths: Vec<String> = old.filter(|o| *o != name).map(path).into_iter().collect();
        paths.push(new.clone());
        self.commit_paths(paths, crate::git::update_message(file_name(&new)));
    }

    /// Commits a template moved to the trash.
    pub(super) fn commit_template_deleted(&mut self, name: &str) {
        let rel = self.rel(&crate::templates::path(self.store.dir(), name));
        let message = crate::git::delete_message(file_name(&rel));
        self.commit_paths(vec![rel], message);
    }

    /// Commits notes saved by an import.
    pub(super) fn commit_imported(&mut self, notes: &[crate::store::NoteMeta]) {
        for meta in notes {
            self.commit_saved(None, &meta.path);
        }
    }

    /// Commits `.bookmarks`; nothing happens when it did not change.
    pub(super) fn commit_bookmarks(&mut self) {
        let name = crate::bookmarks::FILE_NAME;
        self.commit_paths(vec![name.to_string()], crate::git::update_message(name));
    }

    fn start_worker(&mut self, ctx: &egui::Context) {
        let timeout = Duration::from_secs(self.settings.git_timeout.into());
        let git = Git::new(self.store.dir().to_path_buf(), self.git_options.clone(), timeout);
        let ctx = ctx.clone();
        self.sync.worker = Some(Worker::start(git, move || ctx.request_repaint()));
    }

    fn send(&self, request: Request) {
        if let Some(worker) = &self.sync.worker {
            worker.send(request);
        }
    }

    /// The ☰ item: turns sync on after the dialog, or off at once.
    pub(super) fn toggle_sync(&mut self, ctx: &egui::Context) {
        if self.settings.git_sync {
            self.settings.git_sync = false;
            self.save_settings();
            self.sync = SyncState { checked: true, ..Default::default() };
            self.status = Some("Sync with git is off".into());
        } else if self.sync.inspecting.is_none() {
            self.start_worker(ctx);
            self.sync.inspecting = Some(Inspecting::TurnOn);
            self.send(Request::Inspect);
        }
    }

    /// Checks git once when syspad starts, or the notes folder changes, with sync on.
    fn check_at_start(&mut self, ctx: &egui::Context) {
        if std::mem::replace(&mut self.sync.checked, true) || !self.settings.git_sync {
            return;
        }
        self.start_worker(ctx);
        self.sync.inspecting = Some(Inspecting::Start);
        self.send(Request::Inspect);
    }

    /// Forgets the sync of the old notes folder; the new one is checked on the next frame.
    pub(super) fn reset_sync(&mut self) {
        self.sync = SyncState::default();
    }

    /// Handles what the git thread did, and starts the timed sync.
    pub(super) fn poll_sync(&mut self, ctx: &egui::Context) {
        self.check_at_start(ctx);
        let events = self.sync.worker.as_ref().map(Worker::events).unwrap_or_default();
        for event in events {
            self.on_sync_event(event);
        }
        if self.sync_on() && !self.sync.running {
            let now = ctx.input(|i| i.time);
            if now >= self.sync.next_sync {
                self.start_sync(now);
            }
            ctx.request_repaint_after_secs((self.sync.next_sync - now).max(0.0) as f32);
        }
    }

    /// Starts a sync unless one runs, and sets the time of the next one.
    pub(super) fn start_sync(&mut self, now: f64) {
        if !self.sync_on() || self.sync.running {
            return;
        }
        self.sync.running = true;
        self.sync.next_sync = now + f64::from(self.settings.git_sync_interval) * 60.0;
        self.send(Request::Sync);
    }

    /// After a pull: the lists, and the open note. Unsaved text is never overwritten.
    fn after_pull(&mut self, changed: &[String]) {
        self.rescan();
        let Some(meta) = self.session.meta.clone() else { return };
        if !self.session.is_dirty() {
            self.reload_active();
        } else if changed.contains(&self.rel(&meta.path)) {
            self.conflict = true;
        }
    }

    pub(super) fn on_sync_event(&mut self, event: Event) {
        match event {
            Event::Inspected(result) => self.inspected(result),
            Event::SetUp(Err(e)) => self.status = Some(e.to_string()),
            Event::Committed { file, result: Err(e) } => self.status = Some(format!("Not committed {file}: {e}")),
            Event::Committed { .. } | Event::SetUp(Ok(())) => {}
            Event::Syncing => {
                self.sync.running = true;
                self.sync.syncs += 1;
            }
            Event::Synced { at, synced } => {
                self.sync.running = false;
                self.sync.last = Some(at);
                self.sync.error = None;
                self.after_pull(&synced.changed);
                let kept: Vec<_> = synced
                    .conflicts
                    .iter()
                    .filter(|(_, copy)| !copy.is_empty())
                    .map(|(file, copy)| format!("Sync conflict: your version of {file} saved as {copy}"))
                    .collect();
                if !kept.is_empty() {
                    self.status = Some(kept.join(". "));
                }
            }
            Event::NotSynced(e) => {
                self.sync.running = false;
                self.sync.error = Some(e.to_string());
                self.after_pull(&[]);
            }
        }
    }

    fn inspected(&mut self, result: Result<crate::git::Repo, GitError>) {
        let Some(why) = self.sync.inspecting.take() else { return };
        match result {
            Err(e) => {
                // Off for this session; the setting stays as the user left it.
                self.sync.worker = None;
                self.status = Some(e.to_string());
            }
            Ok(repo) if why == Inspecting::TurnOn => {
                self.sync.confirm = Some(match repo.upstream {
                    Some(up) => up.url,
                    None => GitError::NoUpstream(repo.branch).to_string(),
                });
            }
            // The timer, due at once, does the first sync.
            Ok(_) => {}
        }
    }

    fn confirm_sync(&mut self, yes: bool) {
        self.sync.confirm = None;
        if !yes {
            self.sync.worker = None;
            return;
        }
        self.settings.git_sync = true;
        self.save_settings();
        self.send(Request::Setup);
        self.sync.next_sync = 0.0;
        self.status = Some("Sync with git is on".into());
    }
}

/// The turn-on dialog, with the server the notes go to.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(url) = app.sync.confirm.clone() else { return };
    let (mut yes, mut no) = (false, false);
    egui::Modal::new(egui::Id::unique("sync-on")).show(ctx, |ui| {
        ui.heading("Sync with git");
        ui.label(format!("Server: {url}"));
        ui.label(PRIVATE);
        ui.horizontal(|ui| {
            yes = ui.button("Turn on sync").clicked();
            no = ui.button("Cancel").clicked();
        });
    });
    if yes || no {
        app.confirm_sync(yes);
    }
}

/// What the user picked for a possible secret.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Secret {
    Redact,
    Commit,
    KeepLocal,
}

impl SyspadApp {
    fn resolve_secret(&mut self, choice: Secret) {
        if self.sync.secrets.is_empty() {
            return;
        }
        let held = self.sync.secrets.remove(0);
        let name = file_name(&held.file).to_string();
        match choice {
            Secret::KeepLocal => {
                self.sync.kept.push(held);
                self.status = Some(format!("{name} stays on this computer until its next save"));
                return;
            }
            Secret::Redact => {
                if let Err(e) = self.redact_file(&held.file) {
                    self.status = Some(format!("Can't redact {name}: {e}"));
                    return;
                }
            }
            Secret::Commit => {}
        }
        self.send(Request::Commit { paths: held.paths, message: held.message, file: name });
    }

    /// Replaces each secret in the file with `[REDACTED]`, and shows the new text if the note is open.
    fn redact_file(&mut self, rel: &str) -> Result<(), String> {
        let path = self.store.dir().join(rel);
        let text = self.store.load(&path).map_err(|e| e.to_string())?;
        let (redacted, _) = crate::redact::redact(&text);
        match self.notes.iter().find(|n| n.path == path).cloned() {
            Some(meta) => {
                self.store.save_existing(&meta, &meta.project, &redacted).map_err(|e| e.to_string())?;
            }
            None => std::fs::write(&path, redacted).map_err(|e| e.to_string())?,
        }
        if self.session.meta.as_ref().is_some_and(|m| m.path == path) {
            self.reload_active();
        }
        self.rescan();
        Ok(())
    }
}

/// Asks what to do with a note that may hold a secret.
pub(super) fn show_secret(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(held) = app.sync.secrets.first() else { return };
    let name = file_name(&held.file).to_string();
    let mut choice = None;
    egui::Modal::new(egui::Id::unique("sync-secret")).show(ctx, |ui| {
        ui.heading(format!("Possible secret in {name}: not committed"));
        ui.label("A pushed secret reaches the server and every copy of the repository.");
        ui.horizontal(|ui| {
            if ui.button("Redact and commit").on_hover_text("Replace each secret with [REDACTED], then commit").clicked() {
                choice = Some(Secret::Redact);
            }
            if ui.button("Commit anyway").clicked() {
                choice = Some(Secret::Commit);
            }
            if ui.button("Keep local").on_hover_text("Don't commit; ask again at the next save").clicked() {
                choice = Some(Secret::KeepLocal);
            }
        });
    });
    if let Some(choice) = choice {
        app.resolve_secret(choice);
    }
}

/// Sync state and the "Sync now" button, in the status bar (right to left).
pub(super) fn status(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if !app.sync_on() {
        return;
    }
    ui.separator();
    let now = ui.input(|i| i.time);
    if ui.add_enabled(!app.sync.running, egui::Button::new("Sync now")).on_hover_text("Pull and push the notes").clicked() {
        app.start_sync(now);
    }
    let state = if app.sync.running {
        "Syncing…".to_string()
    } else if let Some(e) = &app.sync.error {
        format!("Not synced: {e}")
    } else if let Some(at) = app.sync.last {
        format!("Synced {}", at.format("%H:%M"))
    } else {
        "Syncing…".to_string()
    };
    ui.label(state);
}

/// The ☰ menu item.
pub(super) fn menu_item(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let hover = if app.settings.git_sync { "Sync is on: click to turn it off" } else { "Commit, pull and push the notes with git" };
    if ui.button("Sync with git…").on_hover_text(hover).clicked() {
        let ctx = ui.ctx().clone();
        app.toggle_sync(&ctx);
        ui.close();
    }
}

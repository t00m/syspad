//! Git sync in the window: the sync window that guides the set-up, the state in the status bar and the
//! git events.

use std::time::Duration;

use eframe::egui;

use super::SyspadApp;
use crate::git::{Check, Event, Git, GitError, Request, Worker};

/// Warning of the sync window about where notes go.
#[cfg(test)]
pub(super) const PRIVATE: &str = "Notes are pushed to this server. Use a private repository: notes can hold passwords and host names.";

/// The sync window: what the last check found and what the user typed.
#[derive(Default)]
pub(super) struct SyncWindow {
    pub(super) open: bool,
    /// The last check; None while it runs.
    pub(super) check: Option<Result<Check, GitError>>,
    /// Address of the server repository, and the name and email for commits when git has none.
    pub(super) url: String,
    pub(super) name: String,
    pub(super) email: String,
    pub(super) connecting: bool,
    /// Notes left out of the first commit for a possible secret; they are asked about after connecting.
    skipped: Vec<String>,
    /// Why the last connect failed.
    pub(super) failed: Option<String>,
}

/// State of git sync for the notes folder.
#[derive(Default)]
pub(super) struct SyncState {
    /// Runs git while sync is on, or while the sync window is used.
    pub(super) worker: Option<Worker>,
    /// The start-up check runs.
    pub(super) starting: bool,
    pub(super) window: SyncWindow,
    /// The start-up check of this notes folder is done.
    pub(super) checked: bool,
    /// Commits held back because a note may hold a secret, first one asked about.
    pub(super) secrets: Vec<Held>,
    /// Commits the user kept local; they join the next commit of the same file.
    pub(super) kept: Vec<Held>,
    /// A sync is asked for or running.
    pub(super) running: bool,
    /// Time of the last good sync, and why the last sync or the start-up check failed.
    pub(super) last: Option<chrono::NaiveDateTime>,
    pub(super) error: Option<String>,
    /// Why the last git request failed and how to fix it.
    pub(super) report: Option<crate::problem::Report>,
    /// A fix waiting for the user's confirmation.
    pub(super) fix: Option<crate::problem::Fix>,
    /// Window time of the next timed sync.
    pub(super) next_sync: f64,
    /// Syncs started, for the tests.
    pub(super) syncs: u32,
    /// The first sync of this notes folder is done, with or without success.
    pub(super) pulled: bool,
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

/// True when the file at `rel` in `dir` holds a secret. Notes, templates and text attachments are checked; images and
/// other binary files are not.
pub(super) fn holds_secret(dir: &std::path::Path, rel: &str) -> bool {
    let folders = [crate::resources::ATTACHMENTS, crate::resources::IMAGES];
    let checked = rel.ends_with(".md") || folders.iter().any(|f| rel.strip_prefix(f).is_some_and(|n| n.starts_with('/')));
    checked
        && std::fs::read(dir.join(rel))
            .ok()
            .filter(|bytes| if rel.ends_with(".md") { std::str::from_utf8(bytes).is_ok() } else { crate::attachments::is_text(bytes) })
            .is_some_and(|bytes| !crate::redact::find(&String::from_utf8_lossy(&bytes)).is_empty())
}

impl SyspadApp {
    /// True while saves are committed: sync is on and git runs.
    pub(super) fn sync_on(&self) -> bool {
        self.settings.git_sync && self.sync.worker.is_some()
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
        let secret = paths.iter().find(|p| holds_secret(self.store.dir(), p));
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

    /// Commits an added attachment.
    pub(super) fn commit_attachment_added(&mut self, kind: crate::attachments::Kind, name: &str) {
        let rel = self.rel(&crate::attachments::path(self.store.dir(), kind, name));
        self.commit_paths(vec![rel], crate::git::add_message(name));
    }

    /// Commits an attachment renamed from `old` to `new`.
    pub(super) fn commit_attachment_renamed(&mut self, kind: crate::attachments::Kind, old: &str, new: &str) {
        let path = |n: &str| self.rel(&crate::attachments::path(self.store.dir(), kind, n));
        let message = crate::git::rename_message(old, new);
        self.commit_paths(vec![path(old), path(new)], message);
    }

    /// Commits an attachment moved to the trash.
    pub(super) fn commit_attachment_deleted(&mut self, kind: crate::attachments::Kind, name: &str) {
        let rel = self.rel(&crate::attachments::path(self.store.dir(), kind, name));
        self.commit_paths(vec![rel], crate::git::delete_message(name));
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

    /// Opens the sync window and checks git and the notes folder.
    pub(super) fn open_sync_window(&mut self, ctx: &egui::Context) {
        self.sync.window.open = true;
        self.sync.window.failed = None;
        self.check_sync(ctx);
    }

    fn check_sync(&mut self, ctx: &egui::Context) {
        if self.sync.worker.is_none() {
            self.start_worker(ctx);
        }
        self.sync.window.check = None;
        self.send(Request::Check);
    }

    /// Connects the notes folder to the address in the window. Notes with a possible secret are
    /// left out and asked about once connected.
    fn connect(&mut self) {
        let skip = self.secret_files();
        let w = &mut self.sync.window;
        let identity = match w.check.as_ref() {
            Some(Ok(check)) if !check.identity => Some((w.name.trim().to_string(), w.email.trim().to_string())),
            _ => None,
        };
        let url = w.url.trim().to_string();
        w.connecting = true;
        w.failed = None;
        w.skipped = skip.clone();
        self.send(Request::Connect { url, identity, skip });
    }

    /// Notes and templates of the folder that may hold a secret, relative to it.
    fn secret_files(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut dirs = vec![self.store.dir().to_path_buf()];
        while let Some(dir) = dirs.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|x| x == "md")
                    && std::fs::read_to_string(&path).is_ok_and(|text| !crate::redact::find(&text).is_empty())
                {
                    found.push(self.rel(&path));
                }
            }
        }
        found.sort();
        found
    }

    fn turn_on(&mut self, setup: bool) {
        self.settings.git_sync = true;
        self.save_settings();
        if setup {
            self.send(Request::Setup);
        }
        self.sync.checked = true;
        self.sync.error = None;
        self.sync.next_sync = 0.0;
        self.status = Some(crate::tr!("sync-on"));
    }

    fn turn_off(&mut self) {
        self.settings.git_sync = false;
        self.save_settings();
        let window = std::mem::take(&mut self.sync.window);
        let worker = self.sync.worker.take();
        self.sync = SyncState { checked: true, worker, window, ..Default::default() };
        self.status = Some(crate::tr!("sync-off"));
    }

    /// Checks git once when syspad starts, or the notes folder changes, with sync on.
    fn check_at_start(&mut self, ctx: &egui::Context) {
        if std::mem::replace(&mut self.sync.checked, true) || !self.settings.git_sync {
            return;
        }
        self.start_worker(ctx);
        self.sync.starting = true;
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
        // The first sync waits for the start-up check; the timer waits while only the user can fix a problem.
        let paused = self.sync.report.as_ref().is_some_and(|r| r.kind.needs_user());
        if self.sync_on() && !self.sync.running && !self.sync.starting && !paused {
            let now = ctx.input(|i| i.time);
            if now >= self.sync.next_sync {
                self.start_sync(now);
            }
            ctx.request_repaint_after_secs((self.sync.next_sync - now).max(0.0) as f32);
        }
    }

    /// Applies a new sync interval and git timeout to a running sync.
    pub(super) fn sync_timing_changed(&mut self, before: &crate::settings::Settings, now: f64) {
        if self.settings.git_timeout != before.git_timeout {
            self.send(Request::SetTimeout(Duration::from_secs(self.settings.git_timeout.into())));
        }
        if self.settings.git_sync_interval != before.git_sync_interval {
            let next = now + f64::from(self.settings.git_sync_interval) * 60.0;
            self.sync.next_sync = self.sync.next_sync.min(next);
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
            Event::Checked(result) => {
                let w = &mut self.sync.window;
                if let Ok(Check { remote: Some(url), .. }) = &result
                    && w.url.is_empty()
                {
                    w.url = url.clone();
                }
                w.check = Some(result);
            }
            Event::Connected(result) => self.connected(result),
            Event::SetUp(Err(e)) => self.status = Some(git_error(&e)),
            Event::Committed { file, result: Err(e) } => self.status = Some(crate::tr!("sync-not-committed", file = file.clone(), error = git_error(&e))),
            Event::Committed { .. } | Event::SetUp(Ok(())) => {}
            Event::Syncing => {
                self.sync.running = true;
                self.sync.syncs += 1;
            }
            Event::Synced { at, synced } => {
                self.sync.running = false;
                self.sync.last = Some(at);
                self.sync.error = None;
                self.sync.report = None;
                self.after_pull(&synced.changed);
                let kept: Vec<_> = synced
                    .conflicts
                    .iter()
                    .filter(|(_, copy)| !copy.is_empty())
                    .map(|(file, copy)| crate::tr!("sync-conflict-kept", file = file.clone(), copy = copy.clone()))
                    .collect();
                if !kept.is_empty() {
                    self.status = Some(kept.join(". "));
                }
                self.first_pull_done();
            }
            Event::Problem(report) => {
                // The status bar names the problem by its title.
                if self.sync.error.is_some() {
                    self.sync.error = Some(shown_report(&report).title);
                }
                self.log_problem(&report);
                self.sync.report = Some(*report);
            }
            Event::Fixed(Ok(())) => {
                // The fix worked: the timer syncs at once.
                self.sync.report = None;
                self.sync.next_sync = 0.0;
                self.status = Some(crate::tr!("sync-fix-done"));
            }
            Event::Fixed(Err(e)) => self.status = Some(crate::tr!("sync-fix-failed", error = git_error(&e))),
            Event::NotSynced(e) => {
                self.sync.running = false;
                self.sync.error = Some(git_error(&e));
                self.after_pull(&[]);
                self.first_pull_done();
            }
        }
    }

    /// Adds a report to `sync.log` next to `syspad.conf`.
    fn log_problem(&mut self, report: &crate::problem::Report) {
        let Some(path) = self.folders.as_ref().and_then(crate::folder::FolderConfig::log_file) else { return };
        let text = crate::problem::details(report, env!("CARGO_PKG_VERSION"), std::env::consts::OS);
        if let Err(e) = crate::problem::append_log(&path, &text) {
            self.status = Some(crate::tr!("cant-write", path = path.display().to_string(), error = e.to_string()));
        }
    }

    /// Adds the default templates the first sync left missing.
    fn first_pull_done(&mut self) {
        if !std::mem::replace(&mut self.sync.pulled, true) {
            self.add_default_templates();
        }
    }

    fn inspected(&mut self, result: Result<crate::git::Repo, GitError>) {
        if !std::mem::take(&mut self.sync.starting) {
            return;
        }
        // The timer, due at once, does the first sync. After an error sync stays off for this session;
        // the setting stays as the user left it, and the status bar leads to the sync window.
        if let Err(e) = result {
            self.sync.worker = None;
            self.sync.running = false;
            self.sync.error = Some(git_error(&e));
            self.status = Some(git_error(&e));
        }
    }

    fn connected(&mut self, result: Result<crate::git::Repo, GitError>) {
        let w = &mut self.sync.window;
        w.connecting = false;
        let skipped = std::mem::take(&mut w.skipped);
        if let Err(e) = result {
            w.failed = Some(git_error(&e));
            return;
        }
        self.rescan();
        self.turn_on(false);
        for file in skipped {
            let message = crate::git::save_message(file_name(&file));
            self.sync.secrets.push(Held { paths: vec![file.clone()], message, file });
        }
        self.sync.window.check = None;
        self.send(Request::Check);
    }
}

/// What a click in the sync window asks for.
#[derive(Clone, Debug, PartialEq)]
enum Act {
    Close,
    Check,
    Connect,
    On,
    Off,
    SyncNow,
    Retry,
    /// Ask to confirm this fix.
    Fix(crate::problem::Fix),
}

/// A hint for an error of git with the server, when one helps.
pub(super) fn hint(error: &str) -> Option<String> {
    let e = error.to_lowercase();
    if ["permission denied", "could not read username", "authentication failed", "host key verification failed", "terminal prompts disabled"]
        .iter()
        .any(|s| e.contains(s))
    {
        Some(crate::tr!("sync-login"))
    } else if ["not found", "does not appear to be a git repository", "does not exist", "could not resolve host"].iter().any(|s| e.contains(s)) {
        Some(crate::tr!("sync-hint-address"))
    } else {
        None
    }
}

/// How git logs in without syspad asking for a password.
#[cfg(test)]
pub(super) const LOGIN: &str = "syspad can't type a password for git. Use an SSH key with an address like git@github.com:you/notes.git, \
or a git credential helper for https addresses. With SSH, connect once in a terminal (ssh -T git@github.com) to accept the \
server's key. In a terminal, git ls-remote ADDRESS must work without questions.";

/// What to do when the notes folder is inside another repository.
#[cfg(test)]
pub(super) const INSIDE_REPO: &str = "Its commits would go to that repository. Choose another notes folder in ☰ > Notes folder…, \
or keep your notes in a folder that is not inside a git repository and connect it here.";

/// A line of the sync window: a mark for done or to do, and its text.
fn line(ui: &mut egui::Ui, done: bool, text: &str) {
    ui.horizontal(|ui| {
        if done {
            ui.colored_label(ui.visuals().widgets.active.fg_stroke.color, "✔");
        } else {
            ui.colored_label(ui.visuals().warn_fg_color, "⚠");
        }
        ui.label(text);
    });
}

fn error(ui: &mut egui::Ui, text: &str) {
    ui.colored_label(ui.visuals().error_fg_color, text);
    if let Some(hint) = hint(text) {
        ui.label(hint);
    }
}

/// The sync window: guides through git, the server and turning sync on, and runs a sync on demand.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if !app.sync.window.open {
        return;
    }
    let mut act = None;
    let modal = egui::Modal::new(egui::Id::unique("sync-window")).show(ctx, |ui| {
        ui.set_max_width(560.0);
        ui.heading(crate::tr!("sync-title"));
        ui.label(crate::tr!("sync-intro", minutes = app.settings.git_sync_interval));
        ui.label(crate::tr!("sync-notes-folder", path = app.store.dir().display().to_string()));
        ui.separator();
        act = steps(app, ui);
        ui.separator();
        if ui.add_enabled(!app.sync.window.connecting, egui::Button::new(crate::tr!("close"))).clicked() {
            act = Some(Act::Close);
        }
    });
    if modal.should_close() && act.is_none() && !app.sync.window.connecting {
        act = Some(Act::Close);
    }
    match act {
        Some(Act::Close) => app.sync.window.open = false,
        Some(Act::Check) => {
            app.sync.window.failed = None;
            app.check_sync(ctx);
        }
        Some(Act::Connect) => app.connect(),
        Some(Act::On) => app.turn_on(true),
        Some(Act::Off) => app.turn_off(),
        Some(Act::SyncNow | Act::Retry) => app.start_sync(ctx.input(|i| i.time)),
        Some(Act::Fix(fix)) => app.sync.fix = Some(fix),
        None => {}
    }
    show_fix(app, ctx);
}

/// What a fix runs, as the user would type it, and what it changes.
fn fix_text(fix: &crate::problem::Fix, name: &str, email: &str) -> (String, String) {
    use crate::problem::Fix;
    match fix {
        Fix::Quit(busy) => (
            format!("git {busy} --quit"),
            crate::tr!("sync-quit-text", busy = busy.to_string()),
        ),
        Fix::RemoveLock(file) => (crate::tr!("sync-delete-file", file = file.clone()), crate::tr!("sync-lock-text")),
        Fix::SetIdentity => (
            format!("git config user.name \"{}\" and git config user.email {}", name.trim(), email.trim()),
            crate::tr!("sync-identity-text"),
        ),
    }
}

/// Asks to confirm the fix the user picked, with the exact command; Cancel runs nothing.
fn show_fix(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(fix) = app.sync.fix.clone() else { return };
    let identity = fix == crate::problem::Fix::SetIdentity;
    let mut run = None;
    egui::Modal::new(egui::Id::unique("sync-fix")).show(ctx, |ui| {
        ui.set_max_width(480.0);
        let w = &mut app.sync.window;
        if identity {
            ui.heading(crate::tr!("sync-set-identity"));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut w.name).hint_text(crate::tr!("sync-name")));
                ui.add(egui::TextEdit::singleline(&mut w.email).hint_text(crate::tr!("sync-email")));
            });
        } else {
            ui.heading(crate::tr!("sync-run-fix-ask"));
        }
        let (command, changes) = fix_text(&fix, &w.name, &w.email);
        ui.monospace(command);
        ui.label(changes);
        let ready = !identity || (!w.name.trim().is_empty() && w.email.contains('@'));
        ui.horizontal(|ui| {
            if ui.add_enabled(ready, egui::Button::new(crate::tr!("sync-run-fix"))).clicked() {
                run = Some(true);
            }
            if ui.button(crate::tr!("cancel")).clicked() {
                run = Some(false);
            }
        });
    });
    match run {
        Some(true) => {
            let w = &app.sync.window;
            let identity = identity.then(|| (w.name.trim().to_string(), w.email.trim().to_string()));
            app.sync.fix = None;
            app.send(Request::Fix { fix, identity });
        }
        Some(false) => app.sync.fix = None,
        None => {}
    }
}

/// The steps of the sync window, as far as the check got.
fn steps(app: &mut SyspadApp, ui: &mut egui::Ui) -> Option<Act> {
    let Some(check) = app.sync.window.check.clone() else {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(crate::tr!("sync-checking"));
        });
        return None;
    };
    let check = match check {
        Ok(check) => check,
        Err(GitError::Missing) => {
            line(ui, false, &crate::tr!("sync-no-git"));
            ui.label(crate::tr!("sync-install-git"));
            ui.hyperlink("https://git-scm.com/downloads");
            return ui.button(crate::tr!("sync-check-again")).clicked().then_some(Act::Check);
        }
        Err(e @ GitError::InsideRepo { .. }) => {
            line(ui, false, &git_error(&e));
            ui.label(crate::tr!("sync-inside-repo"));
            return ui.button(crate::tr!("sync-check-again")).clicked().then_some(Act::Check);
        }
        Err(e) => {
            line(ui, false, &git_error(&e));
            let act = app.sync.report.as_ref().and_then(|r| report_view(ui, r, app.sync.running, app.settings.git_timeout.into()));
            return ui.button(crate::tr!("sync-check-again")).clicked().then_some(Act::Check).or(act);
        }
    };
    line(ui, true, &check.version);
    let Some(up) = check.repo.as_ref().and_then(|r| r.upstream.clone()) else {
        return connect_form(app, ui, &check);
    };
    line(ui, true, &crate::tr!("sync-server", url = up.url.clone(), branch = up.branch.clone()));
    let mut act = None;
    if !app.settings.git_sync {
        line(ui, false, &crate::tr!("sync-is-off"));
        ui.label(crate::tr!("sync-private"));
        if ui.button(crate::tr!("sync-turn-on")).clicked() {
            act = Some(Act::On);
        }
        return act;
    }
    line(ui, true, &crate::tr!("sync-is-on"));
    if app.sync.running {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(crate::tr!("sync-syncing"));
        });
    } else if let Some(report) = &app.sync.report {
        act = report_view(ui, report, app.sync.running, app.settings.git_timeout.into());
    } else if let Some(e) = app.sync.error.clone() {
        error(ui, &crate::tr!("sync-not-synced", error = e));
    } else if let Some(at) = app.sync.last {
        ui.label(crate::tr!("sync-last", at = at.format("%H:%M").to_string()));
    }
    ui.horizontal(|ui| {
        if ui.add_enabled(app.sync_on() && !app.sync.running, egui::Button::new(crate::tr!("sync-now"))).clicked() {
            act = Some(Act::SyncNow);
        }
        if ui.button(crate::tr!("sync-turn-off")).on_hover_text(crate::tr!("sync-turn-off-hover")).clicked() {
            act = Some(Act::Off);
        }
    });
    act
}

/// Why git failed and how to fix it: title, cause, steps, git's output and the buttons.
fn report_view(ui: &mut egui::Ui, report: &crate::problem::Report, running: bool, timeout: u64) -> Option<Act> {
    use crate::problem::{Fix, hide_credentials};
    let mut act = None;
    let shown = shown_report(report);
    ui.colored_label(ui.visuals().error_fg_color, &shown.title);
    ui.label(crate::tr!("sync-why", why = shown.why.clone()));
    ui.label(crate::tr!("sync-how"));
    for (i, step) in shown.steps.iter().enumerate() {
        ui.label(format!("{}. {step}", i + 1));
    }
    egui::CollapsingHeader::new(crate::tr!("sync-git-output")).default_open(false).show(ui, |ui| {
        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
            if let Some(check) = &report.state.check {
                ui.monospace(check);
            }
            for ran in &report.runs {
                let code = ran.code.map_or("none (stopped)".to_string(), |c| c.to_string());
                ui.monospace(hide_credentials(&format!("$ {}\nExit code: {code}\n{}{}", ran.command(), ran.stderr, ran.stdout)));
            }
        });
    });
    ui.horizontal(|ui| {
        if ui.button(crate::tr!("sync-copy-details")).on_hover_text(crate::tr!("sync-copy-details-hover")).clicked() {
            ui.ctx().copy_text(crate::problem::details(report, env!("CARGO_PKG_VERSION"), std::env::consts::OS));
        }
        if ui.button(crate::tr!("sync-retry")).clicked() {
            act = Some(Act::Retry);
        }
        for fix in &report.fixes {
            let label = match fix {
                Fix::Quit(busy) => crate::tr!("sync-quit", busy = busy.to_string()),
                Fix::SetIdentity => crate::tr!("sync-set-identity"),
                Fix::RemoveLock(file) => {
                    // Only a lock older than the git timeout, while syspad runs no git, may go.
                    let age = std::fs::metadata(file).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
                    match age {
                        Some(age) if age.as_secs() >= timeout && !running => crate::tr!("sync-remove-lock"),
                        Some(age) => {
                            ui.label(crate::tr!("sync-lock-recent", s = age.as_secs()));
                            continue;
                        }
                        None => continue,
                    }
                }
            };
            if ui.button(label).clicked() {
                act = Some(Act::Fix(fix.clone()));
            }
        }
    });
    act
}

/// The step that connects the notes folder to a server.
fn connect_form(app: &mut SyspadApp, ui: &mut egui::Ui, check: &Check) -> Option<Act> {
    let w = &mut app.sync.window;
    line(ui, false, &crate::tr!("sync-not-connected"));
    ui.label(crate::tr!("sync-step-1"));
    ui.label(crate::tr!("sync-step-2"));
    ui.label(crate::tr!("sync-login"));
    ui.label(crate::tr!("sync-step-3"));
    ui.add_enabled(
        !w.connecting,
        egui::TextEdit::singleline(&mut w.url).hint_text("git@github.com:you/notes.git").desired_width(f32::INFINITY),
    );
    if !check.identity {
        ui.label(crate::tr!("sync-step-4"));
        ui.horizontal(|ui| {
            ui.add_enabled(!w.connecting, egui::TextEdit::singleline(&mut w.name).hint_text(crate::tr!("sync-name")));
            ui.add_enabled(!w.connecting, egui::TextEdit::singleline(&mut w.email).hint_text(crate::tr!("sync-email")));
        });
    }
    ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("sync-private"));
    ui.label(crate::tr!("sync-connect-text"));
    let ready = !w.url.trim().is_empty() && (check.identity || (!w.name.trim().is_empty() && w.email.contains('@')));
    let mut act = None;
    ui.horizontal(|ui| {
        if ui.add_enabled(ready && !w.connecting, egui::Button::new(crate::tr!("sync-connect"))).clicked() {
            act = Some(Act::Connect);
        }
        if w.connecting {
            ui.spinner();
            ui.label(crate::tr!("sync-connecting"));
        }
    });
    if let Some(e) = &w.failed {
        error(ui, e);
    }
    act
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
                self.status = Some(crate::tr!("sync-kept-local", name = name.clone()));
                return;
            }
            Secret::Redact => {
                if let Err(e) = self.redact_file(&held.file) {
                    self.status = Some(crate::tr!("sync-cant-redact", name = name.clone(), error = e));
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
        ui.heading(crate::tr!("sync-secret-title", name = name.clone()));
        ui.label(crate::tr!("sync-secret-text"));
        ui.horizontal(|ui| {
            if ui.button(crate::tr!("sync-redact")).on_hover_text(crate::tr!("sync-redact-hover")).clicked() {
                choice = Some(Secret::Redact);
            }
            if ui.button(crate::tr!("sync-commit-anyway")).clicked() {
                choice = Some(Secret::Commit);
            }
            if ui.button(crate::tr!("sync-keep-local")).on_hover_text(crate::tr!("sync-keep-local-hover")).clicked() {
                choice = Some(Secret::KeepLocal);
            }
        });
    });
    if let Some(choice) = choice {
        app.resolve_secret(choice);
    }
}

/// The sync state in the status bar; a click opens the sync window.
pub(super) fn status(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if !app.settings.git_sync {
        return;
    }
    ui.separator();
    let now = ui.input(|i| i.time);
    let (text, hover) = if let Some(e) = app.sync.error.as_ref().filter(|_| !app.sync.running) {
        (crate::tr!("sync-status-error"), format!("{e}\n{}", crate::tr!("sync-click-fix")))
    } else if app.sync.running || app.sync.last.is_none() {
        (crate::tr!("sync-status-syncing"), crate::tr!("sync-status-syncing-hover"))
    } else {
        let at = app.sync.last.map(|t| t.format("%H:%M").to_string()).unwrap_or_default();
        let minutes = ((app.sync.next_sync - now) / 60.0).ceil().max(1.0);
        (crate::tr!("sync-status-synced", at = at.clone()), format!("{}\n{}", crate::tr!("sync-status-synced-hover", at = at.clone(), minutes = minutes.to_string()), crate::tr!("sync-click-change")))
    };
    let button = egui::Button::new(text).frame(false);
    if ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(hover).clicked() {
        let ctx = ui.ctx().clone();
        app.open_sync_window(&ctx);
    }
}

/// A git error in the window's language. git's own first line stays as git wrote it.
pub(super) fn git_error(e: &GitError) -> String {
    match e {
        GitError::Missing => crate::tr!("git-missing"),
        GitError::NotRepo(dir) => crate::tr!("git-not-repo", path = dir.display().to_string()),
        GitError::InsideRepo { dir, top } => crate::tr!("git-inside", dir = dir.display().to_string(), top = top.display().to_string()),
        GitError::NoUpstream(branch) => crate::tr!("git-no-upstream", branch = branch.clone()),
        GitError::Busy(state) => crate::tr!("git-busy", state = state.to_string()),
        GitError::Stopped(files) => crate::tr!("git-stopped", files = files.join(", ")),
        GitError::Detached => crate::tr!("git-detached"),
        GitError::Open(files) => crate::tr!("git-open", n = files.len(), file = files.first().map(|f| f.0.clone()).unwrap_or_default()),
        GitError::TimedOut(cmd) => crate::tr!("git-timed-out", cmd = cmd.clone()),
        GitError::Failed(line) => line.clone(),
    }
}

/// The report as the window shows it, in its language. The stored report stays English for Copy details and `sync.log`.
pub(super) fn shown_report(report: &crate::problem::Report) -> crate::problem::Report {
    report.error.as_ref().map_or_else(|| report.clone(), |e| crate::problem::classify(e, &report.runs, &report.state, cfg!(windows)))
}

/// The ☰ menu item.
pub(super) fn menu_item(app: &mut SyspadApp, ui: &mut egui::Ui) {
    if ui.button(crate::tr!("menu-sync")).on_hover_text(crate::tr!("menu-sync-hover")).clicked() {
        let ctx = ui.ctx().clone();
        app.open_sync_window(&ctx);
        ui.close();
    }
}

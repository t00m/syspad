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
}

impl SyspadApp {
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

    /// Handles what the git thread did.
    pub(super) fn poll_sync(&mut self, ctx: &egui::Context) {
        self.check_at_start(ctx);
        let events = self.sync.worker.as_ref().map(Worker::events).unwrap_or_default();
        for event in events {
            self.on_sync_event(event);
        }
    }

    pub(super) fn on_sync_event(&mut self, event: Event) {
        match event {
            Event::Inspected(result) => self.inspected(result),
            Event::SetUp(Err(e)) => self.status = Some(e.to_string()),
            _ => {}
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
            Ok(_) => self.send(Request::Sync),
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
        self.send(Request::Sync);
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

/// The ☰ menu item.
pub(super) fn menu_item(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let hover = if app.settings.git_sync { "Sync is on: click to turn it off" } else { "Commit, pull and push the notes with git" };
    if ui.button("Sync with git…").on_hover_text(hover).clicked() {
        let ctx = ui.ctx().clone();
        app.toggle_sync(&ctx);
        ui.close();
    }
}

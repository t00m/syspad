//! Moves notes from the notes folder in use to another repository of the list.

use std::path::Path;
use std::sync::mpsc::TryRecvError;

use eframe::egui;

use super::SyspadApp;
use crate::bookmarks::Bookmarks;
use crate::store::NoteMeta;
use crate::transfer::{move_note, MoveError};

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Repositories a note can move to: index and name of each other one whose folder is there.
pub(super) fn targets(app: &SyspadApp) -> Vec<(usize, String)> {
    app.repos.iter().enumerate().filter(|(i, _)| app.can_switch_to(*i)).map(|(i, r)| (i, r.name.clone())).collect()
}

/// Moves the notes one by one to repository `i`, and stops at the first error.
pub(super) fn move_notes(app: &mut SyspadApp, notes: Vec<NoteMeta>, i: usize) {
    let Some(repo) = app.repos.get(i).cloned() else { return };
    let from = app.store.dir().to_path_buf();
    let mut moved = Vec::new();
    let mut problem = None;
    let mut there = Bookmarks::load(&repo.dir);
    let source = app.repos.iter().find(|r| crate::repos::same_dir(&r.dir, &from)).map_or_else(|| crate::repos::name_of(&from), |r| r.name.clone());
    // What each move created in the target, with its commit message there.
    let mut commits: Vec<(Vec<String>, String)> = Vec::new();
    for meta in notes {
        let meta = super::retime::current(app, meta);
        let name = file_name(&meta.path);
        match move_note(&meta.path, &from, &repo.dir) {
            Ok(created) => {
                let message = crate::git::move_in_message(&name, &source);
                commits.push((created, message));
                if let Some(t) = app.tab_of(&meta.path) {
                    app.close_tab(t);
                }
                app.sidebar.selection.paths.remove(&meta.path);
                if app.bookmarks.contains(&meta.path) {
                    let result = app.bookmarks.set([meta.path.as_path()], false).and_then(|()| there.set([repo.dir.join(&name).as_path()], true));
                    if let Err(e) = result {
                        problem = Some(format!("Moved {name} to {}, but couldn't move its bookmark: {e}", repo.name));
                    }
                    app.commit_bookmarks();
                    if let Some((paths, _)) = commits.last_mut() {
                        paths.push(crate::bookmarks::FILE_NAME.to_string());
                    }
                }
                let rel = app.rel(&meta.path);
                app.commit_paths(vec![rel], crate::git::move_out_message(&name, &repo.name));
                moved.push(name);
            }
            Err(MoveError::Taken(path)) => {
                problem = Some(format!("{path} already exists in {}", repo.name));
                break;
            }
            Err(MoveError::Io(e)) => {
                problem = Some(format!("Can't move {name} to {}: {e}", repo.name));
                break;
            }
        }
    }
    if moved.is_empty() {
        app.status = problem;
        return;
    }
    app.rescan();
    let done = match moved.as_slice() {
        [one] => format!("Moved {one} to {}", repo.name),
        more => format!("Moved {} notes to {}", more.len(), repo.name),
    };
    app.status = Some(problem.clone().unwrap_or_else(|| done.clone()));
    commit_in_target(app, &repo.dir, commits, done, problem.is_none());
}

/// Commits the moves in the target folder when git sync is on there, on its own thread. `show` lets a secret show in
/// the status bar; after an error the error stays there instead.
fn commit_in_target(app: &mut SyspadApp, dir: &Path, commits: Vec<(Vec<String>, String)>, done: String, show: bool) {
    let settings = crate::settings::Settings::load(&crate::settings::path(dir));
    if !settings.git_sync {
        return;
    }
    if commits.iter().flat_map(|(paths, _)| paths).any(|p| super::sync::holds_secret(dir, p)) {
        if show {
            app.status = Some(format!("{done}, not committed there: it holds a secret"));
        }
        return;
    }
    let timeout = std::time::Duration::from_secs(settings.git_timeout.into());
    let git = crate::git::Git::new(dir.to_path_buf(), app.git_options.clone(), timeout);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = commits.iter().try_for_each(|(paths, message)| git.commit(paths, message).map(|_| ()));
        let _ = tx.send(result.map_err(|e| e.to_string()));
    });
    app.target_commits.push((done, rx));
}

/// Shows a failed commit in a target folder once its thread answers.
pub(super) fn poll(app: &mut SyspadApp, ctx: &egui::Context) {
    let mut errors = Vec::new();
    app.target_commits.retain(|(done, rx)| match rx.try_recv() {
        Err(TryRecvError::Empty) => true,
        Ok(Err(e)) => {
            errors.push(format!("{done}, not committed there: {e}"));
            false
        }
        Ok(Ok(())) | Err(TryRecvError::Disconnected) => false,
    });
    if let Some(e) = errors.pop() {
        app.status = Some(e);
    }
    if !app.target_commits.is_empty() {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

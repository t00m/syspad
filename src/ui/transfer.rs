//! Moves notes from the notes folder in use to another repository of the list.

use std::path::Path;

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
    for meta in notes {
        let meta = super::retime::current(app, meta);
        let name = file_name(&meta.path);
        match move_note(&meta.path, &from, &repo.dir) {
            Ok(_) => {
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
    if !moved.is_empty() {
        app.rescan();
    }
    app.status = problem.or(match moved.as_slice() {
        [] => None,
        [one] => Some(format!("Moved {one} to {}", repo.name)),
        more => Some(format!("Moved {} notes to {}", more.len(), repo.name)),
    });
}

//! Modal dialogs: failed save, outside change, delete and about.

use eframe::egui;

use super::SyspadApp;
use crate::session::Choice;

/// Asks what to do with unsaved changes before the note is left.
pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.session.pending.is_none() || app.conflict {
        return;
    }
    let mut choice = None;
    egui::Modal::new(egui::Id::unique("unsaved")).show(ctx, |ui| {
        ui.heading(crate::tr!("unsaved-title"));
        ui.label(crate::tr!("unsaved-text"));
        if app.save_failed {
            ui.label(app.status.as_deref().unwrap_or(""));
        }
        ui.horizontal(|ui| {
            if ui.button(crate::tr!("save")).clicked() {
                choice = Some(Choice::Save);
            }
            if ui.button(crate::tr!("discard")).clicked() {
                choice = Some(Choice::Discard);
            }
            if ui.button(crate::tr!("cancel")).clicked() {
                choice = Some(Choice::Cancel);
            }
        });
    });
    let Some(choice) = choice else { return };
    app.sync_project();
    let old = app.session.meta.as_ref().map(|m| m.path.clone());
    match app.session.resolve(choice, &app.store) {
        Ok(Some(action)) => {
            match choice {
                Choice::Save => app.after_save(old),
                _ => app.picker = super::picker_for(&app.session.project),
            }
            app.run(action, ctx);
        }
        Ok(None) => {}
        Err(e) => app.save_error(e),
    }
}

/// Asks what to do when another program changed the file of the open note.
pub(super) fn show_conflict(app: &mut SyspadApp, ctx: &egui::Context) {
    if !app.conflict {
        return;
    }
    let file = app.session.meta.as_ref().map(|m| m.path.clone()).or(app.session.outside().map(std::path::Path::to_path_buf));
    let Some(path) = file else {
        app.conflict = false;
        return;
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (mut mine, mut load, mut both) = (false, false, false);
    egui::Modal::new(egui::Id::unique("conflict")).show(ctx, |ui| {
        ui.heading(crate::tr!("conflict-title"));
        ui.label(crate::tr!("conflict-text", name = name.clone()));
        ui.horizontal(|ui| {
            both = ui.button(crate::tr!("conflict-both")).on_hover_text(crate::tr!("conflict-both-hover")).clicked();
            mine = ui.button(crate::tr!("conflict-mine")).on_hover_text(crate::tr!("conflict-mine-hover")).clicked();
            load = ui.button(crate::tr!("conflict-load")).on_hover_text(crate::tr!("conflict-load-hover")).clicked();
        });
    });
    if load {
        let next = app.session.pending.take();
        let loaded = match app.session.meta.clone() {
            Some(meta) => app.store.load(&meta.path).map(|text| app.show_note(meta, text)),
            None => app.load_outside(path),
        };
        match loaded {
            Ok(()) => {}
            Err(e) => {
                app.status = Some(crate::tr!("cant-open", path = name.clone(), error = e.to_string()));
                app.session.pending = next;
                return;
            }
        }
        app.conflict = false;
        if let Some(action) = next {
            app.run(action, ctx);
        }
    } else if mine || both {
        app.conflict = false;
        if both {
            app.session.detach(super::now());
        }
        let old = app.session.meta.as_ref().map(|m| m.path.clone());
        match app.session.overwrite(&app.store) {
            Ok(()) => {
                app.after_save(old);
                app.rescan();
                app.focus_editor = true;
                if let Some(action) = app.session.pending.take() {
                    app.run(action, ctx);
                }
            }
            Err(e) => app.save_error(e),
        }
    }
}

/// Most file names the delete dialog lists.
const MAX_NAMES: usize = 10;

/// Confirms moving notes to the trash.
pub(super) fn show_delete(app: &mut SyspadApp, ctx: &egui::Context) {
    if app.pending_delete.is_empty() {
        return;
    }
    let notes = &app.pending_delete;
    let names: Vec<_> = notes.iter().map(|n| n.path.file_name().unwrap_or_default().to_string_lossy()).collect();
    let unsaved = notes.iter().any(|n| app.tab_of(&n.path).is_some_and(|i| app.tab_session(i).is_dirty()));
    let mut confirmed = None;
    egui::Modal::new(egui::Id::unique("delete")).show(ctx, |ui| {
        if let [name] = names.as_slice() {
            ui.label(crate::tr!("trash-ask-one", name = name.to_string()));
        } else {
            ui.label(crate::tr!("trash-ask-many", n = names.len()));
            for name in names.iter().take(MAX_NAMES) {
                ui.weak(name.as_ref());
            }
            if names.len() > MAX_NAMES {
                ui.weak(crate::tr!("trash-and-more", n = names.len().saturating_sub(MAX_NAMES)));
            }
        }
        if unsaved {
            ui.label(if names.len() == 1 { crate::tr!("trash-unsaved-one") } else { crate::tr!("trash-unsaved-many") });
        }
        ui.horizontal(|ui| {
            if ui.button(crate::tr!("note-trash")).clicked() {
                confirmed = Some(true);
            }
            if ui.button(crate::tr!("cancel")).clicked() {
                confirmed = Some(false);
            }
        });
    });
    if let Some(yes) = confirmed {
        let notes = std::mem::take(&mut app.pending_delete);
        if yes {
            app.delete(notes);
        }
    }
}

const HOME: &str = "https://github.com/t00m/syspad";
const RELEASES: &str = "https://github.com/t00m/syspad/releases";
const LICENSE: &str = "https://github.com/t00m/syspad/blob/main/LICENSE";

/// What syspad is, where to get it, who makes it and its license.
pub(super) fn show_about(app: &mut SyspadApp, ctx: &egui::Context) {
    if !app.show_about {
        return;
    }
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("help")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("syspad").size(28.0).strong());
            ui.weak(crate::tr!("about-version", version = env!("CARGO_PKG_VERSION")));
            ui.add_space(8.0);
            ui.label(egui::RichText::new(crate::tr!("about-tagline")).strong());
        });
        ui.add_space(8.0);
        ui.label(crate::tr!("about-text"));
        ui.add_space(4.0);
        ui.label(crate::tr!("about-portable"));
        ui.add_space(10.0);
        egui::Grid::new("about").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
            ui.weak(crate::tr!("about-website"));
            ui.hyperlink_to("github.com/t00m/syspad", HOME);
            ui.end_row();
            ui.weak(crate::tr!("about-downloads"));
            ui.hyperlink_to(crate::tr!("about-releases"), RELEASES);
            ui.end_row();
            ui.weak(crate::tr!("about-author"));
            ui.label("Tomás Vírseda");
            ui.end_row();
            ui.weak(crate::tr!("about-license"));
            ui.hyperlink_to("GNU GPL-3.0", LICENSE);
            ui.end_row();
        });
        ui.add_space(10.0);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button(crate::tr!("close")).clicked();
        });
    });
    if close || modal.should_close() {
        app.show_about = false;
    }
}

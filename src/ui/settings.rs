//! The settings window: the look of `syspad.conf` and the sync of `.syspad.conf`, saved as soon as they change.

use eframe::egui;

use super::SyspadApp;
use crate::i18n::Lang;
use crate::settings::{GIT_TIMEOUT, Language, MAX_SIZE, MIN_SIZE, SYNC_MINUTES, Settings};

/// What a click in the settings window asks for, besides changing a value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Close,
    Defaults,
    SyncWindow,
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    if !app.show_settings {
        return;
    }
    let before = app.settings.clone();
    let file = crate::settings::path(app.store.dir());
    let machine = app.folders.as_ref().and_then(crate::folder::FolderConfig::file).unwrap_or_else(|| file.clone());
    let mut family = None;
    let mut act = None;
    let modal = egui::Modal::new(egui::Id::unique("settings")).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.heading(crate::tr!("settings-title"));
        ui.strong(crate::tr!("settings-this-computer"));
        ui.weak(crate::tr!("settings-saved-in", path = machine.display().to_string()));
        egui::Grid::new("settings-text").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            let label = ui.label(language_label(app));
            language_choice(app, ui, label.id);
            ui.end_row();
            ui.label(crate::tr!("settings-text-size"));
            let pt = format!(" {}", crate::tr!("settings-points-unit"));
            let size = egui::DragValue::new(&mut app.settings.font_size).range(MIN_SIZE..=MAX_SIZE).speed(0.2).fixed_decimals(0).suffix(pt);
            ui.add(size);
            ui.end_row();
            let label = ui.label(crate::tr!("settings-font"));
            family = font_choice(app, ui, label.id);
            ui.end_row();
            ui.label(crate::tr!("settings-theme"));
            ui.horizontal(|ui| {
                use crate::settings::Theme;
                ui.selectable_value(&mut app.settings.theme, Theme::System, crate::tr!("settings-theme-system"))
                    .on_hover_text(crate::tr!("settings-theme-system-hover"));
                ui.selectable_value(&mut app.settings.theme, Theme::Light, crate::tr!("settings-theme-light"));
                ui.selectable_value(&mut app.settings.theme, Theme::Dark, crate::tr!("settings-theme-dark"));
            });
            ui.end_row();
            ui.label(crate::tr!("settings-toc"));
            ui.checkbox(&mut app.settings.outline, crate::tr!("settings-toc-check"));
            ui.end_row();
            ui.label(crate::tr!("settings-line-numbers"));
            ui.checkbox(&mut app.settings.line_numbers, crate::tr!("settings-line-numbers-check"));
            ui.end_row();
        });
        ui.separator();
        ui.strong(crate::tr!("settings-this-folder"));
        ui.weak(crate::tr!("settings-saved-in", path = file.display().to_string()));
        egui::Grid::new("settings-git").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            ui.label(crate::tr!("settings-sync"));
            ui.horizontal(|ui| {
                ui.label(if app.settings.git_sync { crate::tr!("settings-sync-on") } else { crate::tr!("settings-sync-off") });
                if ui.button(crate::tr!("settings-sync-button")).on_hover_text(crate::tr!("settings-sync-button-hover")).clicked() {
                    act = Some(Act::SyncWindow);
                }
            });
            ui.end_row();
            ui.label(crate::tr!("settings-sync-every"));
            ui.add(egui::DragValue::new(&mut app.settings.git_sync_interval).range(SYNC_MINUTES).suffix(format!(" {}", crate::tr!("settings-minutes-unit"))))
                .on_hover_text(crate::tr!("settings-sync-every-hover"));
            ui.end_row();
            ui.label(crate::tr!("settings-git-timeout"));
            ui.add(egui::DragValue::new(&mut app.settings.git_timeout).range(GIT_TIMEOUT).suffix(format!(" {}", crate::tr!("settings-seconds-unit"))))
                .on_hover_text(crate::tr!("settings-git-timeout-hover"));
            ui.end_row();
        });
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(crate::tr!("settings-close")).clicked() {
                act = Some(Act::Close);
            }
            if ui.button(crate::tr!("settings-restore")).on_hover_text(crate::tr!("settings-restore-hover")).clicked() {
                act = Some(Act::Defaults);
            }
        });
    });
    if modal.should_close() && act.is_none() {
        act = Some(Act::Close);
    }
    if act == Some(Act::Defaults) {
        app.settings = Settings { git_sync: before.git_sync, font_family: before.font_family.clone(), ..Settings::default() };
        family = Some(None);
    }
    app.settings.font_size = app.settings.font_size.round();
    app.apply_settings(&before, family, ctx);
    match act {
        Some(Act::Close) => app.show_settings = false,
        Some(Act::SyncWindow) => {
            app.show_settings = false;
            app.open_sync_window(ctx);
        }
        Some(Act::Defaults) | None => {}
    }
}

/// "Language", with the English word added in other languages so anyone can find it.
fn language_label(app: &SyspadApp) -> String {
    let word = crate::tr!("settings-language");
    if app.texts.lang() == Lang::En { word } else { format!("{word} (Language)") }
}

/// The language list: the system's, then each language in its own name.
fn language_choice(app: &mut SyspadApp, ui: &mut egui::Ui, label: egui::Id) {
    let name = |l: Lang| if l.beta() { format!("{} (beta)", l.native()) } else { l.native().to_string() };
    let system = crate::tr!("settings-language-system");
    let current = match app.settings.language {
        Language::System => system.clone(),
        Language::Fixed(l) => name(l),
    };
    let combo = egui::ComboBox::from_id_salt("settings-language").selected_text(current).width(260.0).show_ui(ui, |ui| {
        ui.selectable_value(&mut app.settings.language, Language::System, system);
        for l in Lang::ALL {
            ui.selectable_value(&mut app.settings.language, Language::Fixed(l), name(l));
        }
    });
    combo.response.labelled_by(label);
}

/// The font list; returns the family picked, None for the built-in fonts.
fn font_choice(app: &mut SyspadApp, ui: &mut egui::Ui, label: egui::Id) -> Option<Option<String>> {
    let current = app.settings.font_family.clone();
    let mut chosen = None;
    let default = crate::tr!("settings-default-font");
    let text = current.clone().unwrap_or_else(|| default.clone());
    let combo = egui::ComboBox::from_id_salt("settings-font").selected_text(text).width(260.0).show_ui(ui, |ui| {
        if ui.selectable_label(current.is_none(), &default).clicked() {
            chosen = Some(None);
        }
        // The system fonts load the first time the list opens.
        for name in app.font_families().to_vec() {
            if ui.selectable_label(current.as_ref() == Some(&name), &name).clicked() {
                chosen = Some(Some(name));
            }
        }
    });
    combo.response.labelled_by(label);
    chosen.filter(|c| *c != current)
}

impl SyspadApp {
    /// Saves the settings if they changed, and applies a new font, theme and git timing.
    pub(super) fn apply_settings(&mut self, before: &Settings, family: Option<Option<String>>, ctx: &egui::Context) {
        if self.settings.theme != before.theme {
            ctx.set_theme(super::theme_preference(self.settings.theme));
        }
        if let Some(family) = family.filter(|f| *f != self.settings.font_family) {
            // Saves the settings too; on an unknown font it keeps the old one.
            self.set_font_family(family, ctx);
        }
        if self.settings.language != before.language {
            // The texts change on the next frame.
            ctx.request_repaint();
        }
        if self.settings != *before {
            self.save_settings();
            self.sync_timing_changed(before, ctx.input(|i| i.time));
        }
    }
}

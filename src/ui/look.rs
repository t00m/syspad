//! How the window follows the desktop: the theme of Omarchy, or the light or dark mode of another Linux desktop.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use eframe::egui;

use super::{theme, SyspadApp};
use crate::omarchy::{self, Theme as Colours};
use crate::settings::Theme;

/// What the desktop says about its look. Empty until `follow_desktop`, and in tests.
#[derive(Default)]
pub(super) struct Desktop {
    /// Where Omarchy keeps the colours of its theme.
    pub(super) files: Vec<PathBuf>,
    pub(super) colours: Option<Colours>,
    /// Light or dark mode as the desktop portal tells it, now and on each change.
    modes: Option<Receiver<Option<bool>>>,
    dark: Option<bool>,
    /// Starts a terminal with a command, if the desktop has a default one.
    pub(super) terminal: Option<PathBuf>,
    /// Starts the coding agent of Omarchy with a prompt, and the folder for the copies it reads.
    pub(super) agent: Option<PathBuf>,
    pub(super) agent_dir: Option<PathBuf>,
}

impl SyspadApp {
    /// Makes the System theme follow this desktop, and uses its password store.
    pub fn follow_desktop(mut self, ctx: &egui::Context) -> Self {
        // Tests never come here, so they can't reach the password store of the user.
        self.keys = crate::keys::Keys::of_system();
        if cfg!(target_os = "linux") {
            self.desktop.files = omarchy::theme_files(|k| std::env::var_os(k));
            self.desktop.colours = omarchy::load(&self.desktop.files);
            let env = |k: &str| std::env::var_os(k);
            self.desktop.terminal = omarchy::program("xdg-terminal-exec", env);
            // A folder of this user that goes away with the session.
            self.desktop.agent_dir = env("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).map(|d| d.join("syspad/agent"));
            self.desktop.agent = omarchy::program("omarchy-agent-prompt", env).filter(|_| self.desktop.agent_dir.is_some());
            let woke = ctx.clone();
            self.desktop.modes = Some(crate::appearance::watch(move || woke.request_repaint()));
        }
        self
    }

    /// Shows the theme of the settings. System takes the colours of Omarchy, or the mode of the desktop.
    pub(super) fn apply_theme(&self, ctx: &egui::Context) {
        let system = self.settings.theme == Theme::System;
        let colours = self.desktop.colours.as_ref().filter(|_| system);
        theme::set_omarchy(colours);
        ctx.set_visuals_of(egui::Theme::Dark, theme::visuals(true));
        ctx.set_visuals_of(egui::Theme::Light, theme::visuals(false));
        let dark = colours.map(|c| c.dark).or(self.desktop.dark);
        ctx.set_theme(match (self.settings.theme, dark) {
            (Theme::Light, _) | (Theme::System, Some(false)) => egui::ThemePreference::Light,
            (Theme::Dark, _) | (Theme::System, Some(true)) => egui::ThemePreference::Dark,
            // Windows tells egui its mode.
            (Theme::System, None) => egui::ThemePreference::System,
        });
    }

    /// Takes a new mode of the desktop, if it told one.
    pub(super) fn poll_mode(&mut self, ctx: &egui::Context) {
        let Some(mode) = self.desktop.modes.as_ref().and_then(|rx| rx.try_iter().last()) else { return };
        if mode != self.desktop.dark {
            self.desktop.dark = mode;
            self.apply_theme(ctx);
        }
    }

    /// Takes the colours of Omarchy again, if its theme changed.
    pub(super) fn reload_colours(&mut self, ctx: &egui::Context) {
        if self.desktop.files.is_empty() {
            return;
        }
        let now = omarchy::load(&self.desktop.files);
        // Omarchy removes the folder for a moment while it changes the theme.
        if now.is_some() && now != self.desktop.colours {
            self.desktop.colours = now;
            self.apply_theme(ctx);
            ctx.request_repaint();
        }
    }
}

//! Dialog that runs a shell command and inserts what it printed into the note.

use std::time::Instant;

use chrono::NaiveDateTime;
use eframe::egui;

use super::SyspadApp;
use crate::run::{self, Job, Ran};

/// Most lines the dialog shows while a command runs; the note gets all of them.
const SHOWN_LINES: usize = 400;

#[derive(Default)]
pub(super) struct CommandDialog {
    pub(super) command: String,
    /// The running command, what it is, and when it started.
    job: Option<(Job, String, NaiveDateTime, Instant)>,
    /// The command that ended, when it started, how long it took and its output.
    result: Option<(String, NaiveDateTime, f32, Ran)>,
    error: Option<String>,
    redact: bool,
    focus: bool,
    /// Byte after which the output goes, for a code block run from the preview. Else at the cursor.
    after: Option<usize>,
}

impl SyspadApp {
    /// Opens the dialog with the last command, ready to run or change.
    pub(super) fn open_command(&mut self) {
        let command = self.last_command.clone();
        self.command = Some(CommandDialog { command, focus: true, ..CommandDialog::default() });
    }

    /// Opens the dialog with the commands of a code block. Nothing runs until Run.
    pub(super) fn open_command_for_block(&mut self, command: String, after: usize) {
        self.command = Some(CommandDialog { command, focus: true, after: Some(after), ..CommandDialog::default() });
    }
}

/// Folder the commands run in: the home folder of the user, if there is one.
fn home() -> Option<std::path::PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(Into::into)
}

/// The shell, in words, for the dialog.
const SHELL: &str = if cfg!(windows) { "cmd" } else { "sh" };

fn start(d: &mut CommandDialog, ctx: &egui::Context) {
    let command = d.command.trim().to_string();
    if command.is_empty() {
        return;
    }
    let woke = ctx.clone();
    match Job::start(&command, home().as_deref(), move || woke.request_repaint()) {
        Ok(job) => {
            d.job = Some((job, command, super::now(), Instant::now()));
            d.result = None;
            d.error = None;
        }
        Err(e) => d.error = Some(crate::tr!("run-cant", shell = SHELL, error = e.to_string())),
    }
}

/// The command in the default terminal, which stays open until Enter so the output can be read.
fn in_terminal(terminal: &std::path::Path, text: &str) -> std::process::Command {
    const SCRIPT: &str = "sh -c \"$1\"; code=$?; printf '\\n[exit code %s] Enter: ' \"$code\"; read -r _";
    let mut command = std::process::Command::new(terminal);
    command.args(["sh", "-c", SCRIPT, "syspad", text]);
    if let Some(home) = home() {
        command.current_dir(home);
    }
    command
}

/// The last lines of the text, so a long output stays quick to draw.
fn tail(text: &str) -> &str {
    let at = text.rmatch_indices('\n').nth(SHOWN_LINES).map_or(0, |(i, _)| i + 1);
    &text[at..]
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(d) = &mut app.command else { return };
    if let Some((job, ..)) = &mut d.job
        && let Some(ran) = job.poll()
        && let Some((_, command, at, started)) = d.job.take()
    {
        d.result = Some((command, at, started.elapsed().as_secs_f32(), ran));
    }
    let running = d.job.is_some();
    let (mut close, mut insert, mut in_window) = (false, false, false);
    egui::Modal::new(egui::Id::unique("run-command")).show(ctx, |ui| {
        ui.set_width(640.0);
        ui.heading(crate::tr!("run-title"));
        let about = match home() {
            Some(home) => crate::tr!("run-about-home", shell = SHELL, home = home.display().to_string()),
            None => crate::tr!("run-about", shell = SHELL),
        };
        ui.label(egui::RichText::new(about).weak());
        // Several lines, as from a code block, get a box of several lines; Enter then starts a new line.
        let lines = d.command.lines().count();
        let field = if lines > 1 {
            egui::TextEdit::multiline(&mut d.command).desired_rows(lines.min(8))
        } else {
            egui::TextEdit::singleline(&mut d.command)
        };
        let field = field.code_editor().desired_width(f32::INFINITY).hint_text(crate::tr!("run-hint"));
        let resp = ui.add_enabled(!running, field);
        if std::mem::take(&mut d.focus) {
            resp.request_focus();
        }
        let enter = lines <= 1 && resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            if running {
                if ui.button(crate::tr!("run-stop")).clicked()
                    && let Some((job, ..)) = &mut d.job
                {
                    job.stop();
                }
            } else if ui.add_enabled(!d.command.trim().is_empty(), egui::Button::new(crate::tr!("run-run"))).clicked() || enter {
                start(d, ctx);
            }
            if !running
                && let Some(terminal) = &app.desktop.terminal
            {
                let button = egui::Button::new(crate::tr!("run-terminal"));
                let clicked = ui.add_enabled(!d.command.trim().is_empty(), button).on_hover_text(crate::tr!("run-terminal-hover")).clicked();
                if clicked {
                    match super::agent::launch(in_terminal(terminal, d.command.trim())) {
                        Ok(()) => in_window = true,
                        Err(e) => d.error = Some(crate::tr!("run-cant", shell = terminal.display().to_string(), error = e.to_string())),
                    }
                }
            }
            match (&d.job, &d.result) {
                (Some((.., started)), _) => {
                    ui.spinner();
                    ui.label(crate::tr!("run-running", secs = format!("{:.0}", started.elapsed().as_secs_f32().floor())));
                    // The clock needs a frame now and then, even without output.
                    ctx.request_repaint_after_secs(0.5);
                }
                (None, Some((.., secs, ran))) => {
                    let ending = match ran.code {
                        _ if ran.stopped => crate::tr!("run-ending-stopped"),
                        Some(code) => crate::tr!("run-ending-code", code = code),
                        None => crate::tr!("run-ending-signal"),
                    };
                    let text = crate::tr!("run-ended", secs = format!("{secs:.1}"), ending = ending);
                    if ran.code == Some(0) {
                        ui.label(text);
                    } else {
                        ui.colored_label(ui.visuals().warn_fg_color, text);
                    }
                }
                _ => {}
            }
        });
        if let Some(e) = &d.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        let output = match (&d.job, &d.result) {
            (Some((job, ..)), _) => Some(job.output()),
            (None, Some((.., ran))) => Some((ran.stdout.clone(), ran.stderr.clone())),
            _ => None,
        };
        if let Some((out, err)) = output {
            let height = (ctx.content_rect().height() - 320.0).clamp(80.0, 360.0);
            egui::Frame::new().fill(ui.visuals().extreme_bg_color).inner_margin(6.0).show(ui, |ui| {
                egui::ScrollArea::both().id_salt("command-output").max_height(height).stick_to_bottom(true).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(egui::RichText::new(tail(&out)).monospace()).extend());
                    if !err.trim().is_empty() {
                        let color = ui.visuals().warn_fg_color;
                        ui.add(egui::Label::new(egui::RichText::new(tail(&err)).monospace().color(color)).extend());
                    }
                });
            });
        }
        ui.separator();
        ui.horizontal(|ui| {
            if d.result.is_some() && !running {
                insert = ui.button(crate::tr!("run-insert")).on_hover_text(crate::tr!("run-insert-hover")).clicked();
                ui.checkbox(&mut d.redact, crate::tr!("run-hide-secrets"));
            }
            let label = if running { crate::tr!("run-stop-close") } else { crate::tr!("close") };
            close = ui.button(label).clicked();
        });
    });
    if in_window {
        app.last_command = d.command.trim().to_string();
        app.command = None;
    } else if insert && let Some((command, at, _, ran)) = d.result.take() {
        let host = crate::templates::Vars::here(at).host;
        let mut text = run::output_text(&command, &host, at, &ran);
        if d.redact {
            text = crate::redact::redact(&text).0;
        }
        let after = d.after;
        app.last_command = command;
        app.command = None;
        match after {
            Some(after) => insert_after(app, after, &text),
            None => super::editor::insert_block(app, ctx, &text),
        }
    } else if close {
        if let Some((_, command, ..)) = &d.job {
            app.last_command = command.clone();
        } else if let Some((command, ..)) = &d.result {
            app.last_command = command.clone();
        }
        // Dropping the job stops the command.
        app.command = None;
    }
}

/// Puts the output under the code block that ran, after a blank line. The preview stays as it is.
fn insert_after(app: &mut SyspadApp, after: usize, output: &str) {
    let text = &mut app.session.text;
    let mut at = after.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    // After the line break that ends the block, if it is not there yet.
    if text[at..].starts_with('\n') {
        at += 1;
    }
    let lead = if text[..at].ends_with('\n') { "\n" } else { "\n\n" };
    let trail = if text[at..].is_empty() || text[at..].starts_with('\n') { "" } else { "\n" };
    text.insert_str(at, &format!("{lead}{output}{trail}"));
    app.session.mark_typing(super::now());
}

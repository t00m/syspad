//! The "AI and agents" window: which projects an AI may read, how to connect an agent, and what agents read.

use eframe::egui;

use super::SyspadApp;
use crate::access::{Access, Level};

/// Lines of the log in the window.
const LOG_LINES: usize = 200;

pub(super) struct AiWindow {
    access: Access,
    /// Each project with its number of notes.
    projects: Vec<(String, usize)>,
    /// The connected agent uses a model on this computer.
    local: bool,
    log: Vec<String>,
    /// What the last button did, and whether it failed.
    message: Option<(String, bool)>,
}

/// An agent whose connect command is known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Agent {
    Claude,
    Codex,
    /// Any other, by its JSON settings.
    Json,
}

fn level_name(level: Level) -> String {
    match level {
        Level::Closed => crate::tr!("ai-closed"),
        Level::Local => crate::tr!("ai-local"),
        Level::Remote => crate::tr!("ai-remote"),
    }
}

/// One argument for the shell of this system.
fn quoted(arg: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./:+=@%,".contains(c) || (cfg!(windows) && c == '\\');
    if !arg.is_empty() && arg.chars().all(plain) {
        arg.to_string()
    } else if cfg!(windows) {
        format!("\"{arg}\"")
    } else {
        format!("'{}'", arg.replace('\'', r"'\''"))
    }
}

/// The text that connects an agent to the notes folder: a shell command, or JSON for its settings file.
pub(super) fn connect_text(agent: Agent, program: &str, notes: &str, local: bool) -> String {
    let mut args = vec!["--notes", notes, "--mcp"];
    if local {
        args.push("--local");
    }
    let start = match agent {
        Agent::Claude => "claude mcp add --scope user syspad --",
        Agent::Codex => "codex mcp add syspad --",
        Agent::Json => {
            let value = serde_json::json!({ "mcpServers": { "syspad": { "command": program, "args": args } } });
            return serde_json::to_string_pretty(&value).unwrap_or_default();
        }
    };
    std::iter::once(program).chain(args).fold(start.to_string(), |text, arg| format!("{text} {}", quoted(arg)))
}

pub(super) fn open(app: &mut SyspadApp) {
    let dir = app.store.dir();
    let access = Access::load(dir);
    let mut projects: Vec<(String, usize)> = crate::query::project_counts(&app.notes).into_iter().map(|p| (p.name, p.count)).collect();
    // A choice for a project without notes still shows, or it could not be taken back.
    for name in access.projects.keys() {
        if !projects.iter().any(|(p, _)| p == name) {
            projects.push((name.clone(), 0));
        }
    }
    projects.sort();
    app.ai_window = Some(AiWindow { access, projects, local: false, log: crate::access::read_log(dir, LOG_LINES), message: None });
}

/// A list of levels; `None` stands for "as above". Returns the choice made.
fn level_choice(ui: &mut egui::Ui, id: &str, current: Option<Level>, above: Option<Level>, label: egui::Id) -> Option<Option<Level>> {
    let text = |choice: Option<Level>| match (choice, above) {
        (Some(level), _) => level_name(level),
        (None, above) => crate::tr!("ai-as-above", level = level_name(above.unwrap_or_default())),
    };
    let mut chosen = None;
    let choices = above.map(|_| None).into_iter().chain(Level::ALL.map(Some));
    let combo = egui::ComboBox::from_id_salt(("ai-level", id)).selected_text(text(current)).width(250.0).show_ui(ui, |ui| {
        for choice in choices {
            if ui.selectable_label(current == choice, text(choice)).clicked() {
                chosen = Some(choice);
            }
        }
    });
    combo.response.labelled_by(label);
    chosen.filter(|c| *c != current)
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(w) = &mut app.ai_window else { return };
    let dir = app.store.dir();
    let (mut close, mut before) = (false, None);
    let modal = egui::Modal::new(egui::Id::unique("ai")).show(ctx, |ui| {
        ui.set_width(560.0);
        ui.heading(crate::tr!("ai-title"));
        ui.label(crate::tr!("ai-about"));
        ui.add_space(4.0);
        ui.strong(crate::tr!("ai-projects"));
        egui::ScrollArea::vertical().id_salt("ai-projects").max_height(220.0).auto_shrink([false, true]).show(ui, |ui| {
            egui::Grid::new("ai-projects").num_columns(2).spacing([16.0, 6.0]).striped(true).show(ui, |ui| {
                let label = ui.label(crate::tr!("ai-default")).on_hover_text(crate::tr!("ai-default-hover"));
                if let Some(Some(level)) = level_choice(ui, "", Some(w.access.default), None, label.id) {
                    before.get_or_insert_with(|| w.access.clone());
                    w.access.default = level;
                }
                ui.end_row();
                for (name, count) in &w.projects {
                    let count: usize = *count;
                    let label = ui.label(name).on_hover_text(crate::tr!("ai-notes", n = count));
                    let current = w.access.projects.get(name).copied();
                    if let Some(choice) = level_choice(ui, name, current, Some(w.access.default), label.id) {
                        before.get_or_insert_with(|| w.access.clone());
                        match choice {
                            Some(level) => w.access.set(name, level),
                            None => _ = w.access.projects.remove(name).is_some(),
                        }
                    }
                    ui.end_row();
                }
            });
        });
        ui.separator();
        ui.strong(crate::tr!("ai-connect"));
        ui.label(crate::tr!("ai-connect-about"));
        ui.checkbox(&mut w.local, crate::tr!("ai-connect-local")).on_hover_text(crate::tr!("ai-connect-local-hover"));
        ui.horizontal_wrapped(|ui| {
            let json = crate::tr!("ai-connect-other");
            for (agent, name) in [(Agent::Claude, "Claude Code"), (Agent::Codex, "Codex"), (Agent::Json, json.as_str())] {
                if ui.button(crate::tr!("ai-copy-for", name = name)).clicked() {
                    let program = crate::folder::program().unwrap_or_default();
                    ctx.copy_text(connect_text(agent, &program.to_string_lossy(), &dir.to_string_lossy(), w.local));
                    let done = if agent == Agent::Json { crate::tr!("ai-copied-json") } else { crate::tr!("ai-copied-command") };
                    w.message = Some((done, false));
                }
            }
        });
        if ui.button(crate::tr!("ai-guide")).on_hover_text(crate::tr!("ai-guide-hover")).clicked() {
            w.message = Some(match crate::guide::write(dir) {
                Ok(_) => (crate::tr!("ai-guide-done"), false),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (crate::tr!("ai-guide-yours"), true),
                Err(e) => (crate::tr!("ai-cant-save", error = e.to_string()), true),
            });
        }
        if let Some((text, failed)) = &w.message {
            let color = if *failed { ui.visuals().error_fg_color } else { ui.visuals().text_color() };
            ui.colored_label(color, text);
        }
        ui.weak(crate::tr!("ai-limits"));
        ui.separator();
        egui::CollapsingHeader::new(crate::tr!("ai-log")).id_salt("ai-log").show(ui, |ui| {
            if w.log.is_empty() {
                ui.weak(crate::tr!("ai-log-empty"));
            }
            egui::ScrollArea::both().id_salt("ai-log").max_height(140.0).auto_shrink([false, true]).show(ui, |ui| {
                for line in &w.log {
                    ui.add(egui::Label::new(line.replace('\t', "   ")).extend());
                }
            });
        });
        ui.add_space(4.0);
        close = ui.button(crate::tr!("settings-close")).clicked();
    });
    if let Some(old) = before {
        match w.access.save(dir) {
            Ok(()) => w.message = None,
            // The window shows what is in force.
            Err(e) => {
                w.access = old;
                w.message = Some((crate::tr!("ai-cant-save", error = e.to_string()), true));
            }
        }
    }
    if close || modal.should_close() {
        app.ai_window = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn commands_survive_the_shell() {
        let notes = "/tmp/my notes/it's $HOME";
        let text = connect_text(Agent::Codex, "/usr/bin/syspad", notes, true);
        assert_eq!(text, r"codex mcp add syspad -- /usr/bin/syspad --notes '/tmp/my notes/it'\''s $HOME' --mcp --local");
        let out = std::process::Command::new("sh").arg("-c").arg(format!("printf '%s|' {}", text.split_once("-- ").unwrap().1)).output().unwrap();
        assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("/usr/bin/syspad|--notes|{notes}|--mcp|--local|"));
    }

    #[test]
    fn json_holds_paths_as_they_are() {
        let text = connect_text(Agent::Json, r"C:\syspad.exe", r#"C:\my "notes""#, false);
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["mcpServers"]["syspad"]["command"], r"C:\syspad.exe");
        assert_eq!(v["mcpServers"]["syspad"]["args"], serde_json::json!(["--notes", r#"C:\my "notes""#, "--mcp"]));
    }
}

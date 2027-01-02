//! The "AI and agents" window: which projects an AI may read, how to connect an agent, and what agents read.

use eframe::egui;

use super::agent::{problem_text, service_name};
use super::SyspadApp;
use crate::access::{Access, Level};
use crate::assistant::{self, Choice, Pending, Problem, Service};
use crate::keys::Kept;

/// Lines of the log in the window.
const LOG_LINES: usize = 200;

pub(super) struct AiWindow {
    access: Access,
    /// Each project with its number of notes.
    projects: Vec<(String, usize)>,
    /// The connected agent uses a model on this computer.
    local: bool,
    log: Vec<String>,
    /// The AI that syspad asks, as the fields show it.
    pub(super) choice: Choice,
    /// A key that is typed and not kept yet.
    key: String,
    /// The user's own words to replace, or None if they can't be read.
    words: Option<String>,
    /// Something typed here is not saved yet.
    unsaved: bool,
    /// Models the service offers.
    models: Vec<String>,
    listing: Option<Pending<Result<Vec<String>, Problem>>>,
    keeping: Option<Pending<KeyWork>>,
    /// What the last button did, and whether it failed.
    message: Option<(String, bool)>,
}

/// What happened to a key.
#[derive(Clone, Copy)]
enum KeyWork {
    Kept(Kept),
    Forgotten(bool),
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
    // Words that can't be read must not be replaced by an empty list, so they can't be edited then.
    let (words, message) = match crate::names::load(dir) {
        Ok(words) => (Some(words), None),
        Err(e) => (None, Some((crate::tr!("agent-names-failed", error = e.to_string()), true))),
    };
    app.ai_window = Some(AiWindow {
        access,
        projects,
        local: false,
        log: crate::access::read_log(dir, LOG_LINES),
        choice: app.assistant.clone(),
        key: String::new(),
        words,
        unsaved: false,
        models: Vec::new(),
        listing: None,
        keeping: None,
        message,
    });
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

/// Takes what the background work found.
fn poll(w: &mut AiWindow) {
    if let Some(result) = w.listing.as_ref().and_then(Pending::poll) {
        w.listing = None;
        match result.unwrap_or(Err(Problem::Empty)) {
            Ok(models) => {
                w.message = Some((crate::tr!("ai-models-found", n = models.len()), false));
                w.models = models;
            }
            Err(problem) => w.message = Some((problem_text(&problem), true)),
        }
    }
    if let Some(result) = w.keeping.as_ref().and_then(Pending::poll) {
        w.keeping = None;
        w.message = Some(match result {
            Ok(KeyWork::Kept(Kept::Stored)) => (crate::tr!("ai-key-stored"), false),
            Ok(KeyWork::Kept(Kept::Session)) => (crate::tr!("ai-key-session"), true),
            Ok(KeyWork::Forgotten(true)) => (crate::tr!("ai-key-forgotten"), false),
            _ => (crate::tr!("ai-key-failed"), true),
        });
    }
}

/// A label with a one-line field after it.
fn field(ui: &mut egui::Ui, label: String, text: &mut String, hint: String, secret: bool) {
    let label = ui.label(label);
    let edit = egui::TextEdit::singleline(text).desired_width(300.0).hint_text(hint).password(secret);
    ui.add(edit).labelled_by(label.id);
}

/// The AI that syspad asks: which one, its model and its key, and the names to replace.
fn your_ai(ui: &mut egui::Ui, w: &mut AiWindow, keys: &crate::keys::Keys) {
    let before = w.choice.clone();
    let ctx = ui.ctx().clone();
    let woke = move || ctx.request_repaint();
    egui::Grid::new("ai-yours").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
        let label = ui.label(crate::tr!("ai-ask"));
        let combo = egui::ComboBox::from_id_salt("ai-service").selected_text(service_name(w.choice.service)).width(300.0);
        let combo = combo.show_ui(ui, |ui| {
            for service in Service::ALL {
                if ui.selectable_label(w.choice.service == service, service_name(service)).clicked() && w.choice.service != service {
                    w.choice = Choice { command: w.choice.command.clone(), ..Choice::of(service, w.choice.names) };
                    w.models.clear();
                    w.listing = None;
                    w.key.clear();
                }
            }
        });
        combo.response.labelled_by(label.id);
        ui.end_row();
        let service = w.choice.service;
        if service == Service::Command {
            field(ui, crate::tr!("ai-command"), &mut w.choice.command, crate::tr!("ai-command-hint"), false);
            ui.end_row();
        }
        if service.has_own_address() {
            field(ui, crate::tr!("ai-address"), &mut w.choice.address, service.address().into(), false);
            ui.end_row();
        }
        if service.is_http() {
            let hint = if service == Service::Local { crate::tr!("ai-key-hint-local") } else { crate::tr!("ai-key-hint") };
            field(ui, crate::tr!("ai-key"), &mut w.key, hint, true);
            ui.end_row();
            ui.label("");
            ui.horizontal(|ui| {
                let (account, free) = (w.choice.account(), w.keeping.is_none());
                let typed = crate::keys::is_valid(w.key.trim());
                if ui.add_enabled(typed && free, egui::Button::new(crate::tr!("ai-key-keep"))).on_hover_text(crate::tr!("ai-key-keep-hover")).clicked() {
                    let (keys, key, account) = (keys.clone(), std::mem::take(&mut w.key).trim().to_string(), account.clone());
                    w.keeping = Some(Pending::start(woke.clone(), move |_| KeyWork::Kept(keys.keep(&account, &key))));
                }
                if ui.add_enabled(free, egui::Button::new(crate::tr!("ai-key-forget"))).clicked() {
                    let keys = keys.clone();
                    w.keeping = Some(Pending::start(woke.clone(), move |_| KeyWork::Forgotten(keys.forget(&account))));
                }
            });
            ui.end_row();
        }
        if service.is_http() || service.agent().is_some() {
            let hint = if service.is_http() { crate::tr!("ai-model-hint") } else { crate::tr!("ai-model-hint-program") };
            field(ui, crate::tr!("ai-model"), &mut w.choice.model, hint, false);
            ui.end_row();
        }
        if service.is_http() {
            ui.label("");
            ui.horizontal(|ui| {
                if ui.add_enabled(w.listing.is_none(), egui::Button::new(crate::tr!("ai-models"))).on_hover_text(crate::tr!("ai-models-hover")).clicked() {
                    let (choice, keys) = (w.choice.clone(), keys.clone());
                    w.listing = Some(Pending::start(woke.clone(), move |stop| assistant::models(&choice, &keys, stop)));
                }
                if w.listing.is_some() {
                    ui.spinner();
                }
                if !w.models.is_empty() {
                    egui::ComboBox::from_id_salt("ai-models").selected_text(crate::tr!("ai-models-pick")).width(200.0).show_ui(ui, |ui| {
                        for model in &w.models {
                            if ui.selectable_label(w.choice.model == *model, model).clicked() {
                                w.choice.model.clone_from(model);
                            }
                        }
                    });
                }
            });
            ui.end_row();
        }
    });
    if w.choice.service != Service::Off {
        match w.choice.check() {
            Err(problem) => _ = ui.colored_label(ui.visuals().warn_fg_color, problem_text(&problem)),
            Ok(()) => _ = ui.weak(crate::tr!("ai-needs", level = level_name(w.choice.level()))),
        }
    }
    ui.checkbox(&mut w.choice.names, crate::tr!("ai-names")).on_hover_text(crate::tr!("ai-names-hover"));
    if w.choice.names && let Some(text) = &mut w.words {
        let label = ui.label(crate::tr!("ai-words"));
        let words = egui::TextEdit::multiline(text).desired_rows(2).desired_width(f32::INFINITY).hint_text(crate::tr!("ai-words-hint"));
        w.unsaved |= ui.add(words).labelled_by(label.id).changed();
    }
    w.unsaved |= w.choice != before;
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(w) = &mut app.ai_window else { return };
    poll(w);
    let keys = app.keys.clone();
    let dir = app.store.dir();
    let (mut close, mut before) = (false, None);
    let modal = egui::Modal::new(egui::Id::unique("ai")).show(ctx, |ui| {
        ui.set_width(560.0);
        ui.heading(crate::tr!("ai-title"));
        let room = (ctx.content_rect().height() - 150.0).max(200.0);
        egui::ScrollArea::vertical().id_salt("ai").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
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
        ui.strong(crate::tr!("ai-yours"));
        ui.label(crate::tr!("ai-yours-about"));
        your_ai(ui, w, &keys);
        app.meaning.settings(ui);
        ui.separator();
        egui::CollapsingHeader::new(crate::tr!("ai-connect")).id_salt("ai-connect").show(ui, |ui| {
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
        ui.weak(crate::tr!("ai-limits"));
        });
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
        });
        if let Some((text, failed)) = &w.message {
            let color = if *failed { ui.visuals().error_fg_color } else { ui.visuals().text_color() };
            ui.colored_label(color, text);
        }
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
    let close = close || modal.should_close();
    // Not at each key: every save waits for the disk.
    let choice = (w.unsaved && (close || !ctx.egui_wants_keyboard_input())).then(|| w.choice.clone());
    if choice.is_some() {
        w.unsaved = false;
        if let Some(Err(e)) = w.words.as_ref().map(|words| crate::names::save(dir, words)) {
            let text = crate::tr!("ai-cant-save", error = e.to_string());
            w.message = Some((text.clone(), true));
            app.status = Some(text);
        }
    }
    if close {
        app.ai_window = None;
    }
    if let Some(choice) = choice {
        app.choose_ai(choice);
    }
    if close {
        app.refresh_agent();
    }
}

impl SyspadApp {
    /// Uses another AI and remembers it for this computer.
    fn choose_ai(&mut self, choice: Choice) {
        let keys = assistant::KEYS;
        if let Some(Err(e)) = self.folders.as_ref().map(|f| f.write_keys(|k| keys.contains(&k), &choice.to_text())) {
            self.status = Some(crate::tr!("ai-cant-save", error = e.to_string()));
        }
        self.assistant = choice;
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

//! The "Send to AI" window: shows the exact text first, then asks the chosen AI or opens it in an agent.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use eframe::egui;

use super::SyspadApp;
use crate::access::{Access, Level};
use crate::assistant::{self, Answer, Choice, Pending, Problem, Service};
use crate::outgoing::{self, Outgoing, Part};
use crate::store::NoteMeta;

/// Requests older than this are removed: the agent has read them long ago.
const OLD: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

/// Where the text goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Target {
    /// The chosen AI answers in this window.
    Here,
    /// An agent opens with the request, and the user goes on there.
    Agent,
}

/// The open window.
pub(super) struct AgentDialog {
    notes: Vec<Part>,
    access: Access,
    pub(super) target: Target,
    pub(super) request: String,
    pub(super) replace: bool,
    /// The user's own words to replace, or why they can't be read.
    words: Result<String, String>,
    known: crate::names::Known,
    /// Pieces the user hid.
    hide: Vec<String>,
    /// The text that leaves, and what it was made from.
    built: Option<(Source, Result<Outgoing, String>)>,
    asking: Option<Pending<Result<Answer, Problem>>>,
    answer: Option<Answer>,
    error: Option<String>,
    focus: bool,
}

/// The request, whether names are replaced, the number of hidden pieces and the target.
type Source = (String, bool, usize, Target);

/// What the user pressed.
enum Press {
    Send,
    Close,
    Settings,
}

/// Starts a program and leaves it running.
pub(super) fn launch(mut command: Command) -> std::io::Result<()> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    // Waited for in a thread, so it leaves no dead process behind.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Writes the text where only this user can read it, and removes old ones.
fn write_request(dir: &Path, name: &str, text: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Fails if the folder belongs to another user.
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    for entry in std::fs::read_dir(dir)?.flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|age| age > OLD));
        if old && entry.file_name().to_string_lossy().starts_with("request-") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    assistant::write_private(&dir.join(name), text)
}

/// The prompt names the file, so nothing of a note has to survive a shell.
fn prompt(path: &Path) -> String {
    format!("Read the file {} and do what its first lines ask.", path.display())
}

/// Terminals with the arguments before the command, the one of the desktop first.
#[cfg(not(windows))]
const TERMINALS: [(&str, &[&str]); 10] = [
    ("xdg-terminal-exec", &[]),
    ("x-terminal-emulator", &["-e"]),
    ("gnome-terminal", &["--"]),
    ("kgx", &["--"]),
    ("konsole", &["-e"]),
    ("xfce4-terminal", &["-x"]),
    ("foot", &[]),
    ("kitty", &[]),
    ("alacritty", &["-e"]),
    ("xterm", &["-e"]),
];

/// The command that opens an agent in a terminal window, or None without a terminal.
#[cfg(not(windows))]
fn in_window(agent: &Path, path: &Path, find: impl Fn(&str) -> Option<PathBuf>) -> Option<Command> {
    let (terminal, args) = TERMINALS.iter().find_map(|(name, args)| Some((find(name)?, *args)))?;
    let mut command = Command::new(terminal);
    command.args(args).arg(agent).arg(prompt(path)).current_dir(path.parent()?);
    Some(command)
}

#[cfg(windows)]
fn in_window(agent: &Path, path: &Path, _find: impl Fn(&str) -> Option<PathBuf>) -> Option<Command> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    let mut command = Command::new("cmd");
    // cmd takes the quotes around the whole line away.
    command.raw_arg(format!("/K \"\"{}\" \"{}\"\"", agent.display(), prompt(path)));
    command.creation_flags(CREATE_NEW_CONSOLE).current_dir(path.parent()?);
    Some(command)
}

/// The name of a service for the user.
pub(super) fn service_name(service: Service) -> String {
    match service {
        Service::Off => crate::tr!("ai-service-off"),
        Service::ClaudeCode => "Claude Code".into(),
        Service::Codex => "Codex".into(),
        Service::Command => crate::tr!("ai-service-command"),
        Service::Claude => crate::tr!("ai-service-key", name = "Claude"),
        Service::Gemini => crate::tr!("ai-service-key", name = "Gemini"),
        Service::OpenAi => crate::tr!("ai-service-openai"),
        Service::Local => crate::tr!("ai-service-local"),
    }
}

/// Why there is no answer, and what to do.
pub(super) fn problem_text(problem: &Problem) -> String {
    match problem {
        Problem::Off => crate::tr!("ai-problem-off"),
        Problem::NoCommand => crate::tr!("ai-problem-command"),
        Problem::NoModel => crate::tr!("ai-problem-model"),
        Problem::BadAddress => crate::tr!("ai-problem-address"),
        Problem::NotEncrypted => crate::tr!("ai-problem-http"),
        Problem::NoProgram(name) => crate::tr!("ai-problem-program", name = name.clone()),
        Problem::Key(words) if words.is_empty() => crate::tr!("ai-problem-no-key"),
        Problem::Key(words) => crate::tr!("ai-problem-key", error = words.clone()),
        Problem::Service(status, words) => crate::tr!("ai-problem-service", status = status.to_string(), error = words.clone()),
        Problem::Refused => crate::tr!("ai-problem-refused"),
        Problem::Empty => crate::tr!("ai-problem-empty"),
        Problem::TimedOut => crate::tr!("ai-problem-time"),
        Problem::Stopped => crate::tr!("ai-problem-stopped"),
        Problem::Failed(words) => crate::tr!("ai-problem-failed", error = words.clone()),
    }
}

impl SyspadApp {
    /// True if there is an AI to send notes to.
    pub(super) fn has_agent(&self) -> bool {
        self.desktop.agent.is_some() || self.assistant.service != Service::Off
    }

    /// The agent that can open in a window of its own, by name.
    fn agent_name(&self) -> Option<String> {
        if self.desktop.agent.is_some() {
            return Some(crate::tr!("agent-yours"));
        }
        self.assistant.service.agent().map(|_| service_name(self.assistant.service))
    }

    /// Shows what would be sent of these notes. Unsaved text counts.
    pub(super) fn open_agent(&mut self, metas: &[NoteMeta]) {
        let mut notes = Vec::new();
        for meta in metas {
            let text = match self.tab_of(&meta.path) {
                Some(i) => Ok(self.tab_session(i).text.clone()),
                None => self.store.load(&meta.path),
            };
            let name = super::note_name(&meta.path);
            match text {
                Ok(text) => notes.push(Part { name, project: meta.project.clone(), text }),
                Err(e) => {
                    self.status = Some(crate::tr!("cant-open", path = name, error = e.to_string()));
                    return;
                }
            }
        }
        let dir = self.store.dir();
        self.agent_dialog = Some(AgentDialog {
            notes,
            access: Access::load(dir),
            target: if self.assistant.service == Service::Off { Target::Agent } else { Target::Here },
            request: String::new(),
            replace: self.assistant.names,
            words: crate::names::load(dir).map_err(|e| e.to_string()),
            known: crate::names::Known::of(&self.dictionary),
            hide: Vec::new(),
            built: None,
            asking: None,
            answer: None,
            error: None,
            focus: true,
        });
    }

    /// Takes what the "AI and agents" window changed into the window below it.
    pub(super) fn refresh_agent(&mut self) {
        let dir = self.store.dir();
        let Some(d) = &mut self.agent_dialog else { return };
        d.access = Access::load(dir);
        d.words = crate::names::load(dir).map_err(|e| e.to_string());
        d.replace = self.assistant.names;
        d.target = if self.assistant.service == Service::Off { Target::Agent } else { Target::Here };
        d.built = None;
    }
}

impl AgentDialog {
    fn level(&self, choice: &Choice) -> Level {
        if self.target == Target::Here { choice.level() } else { Level::Remote }
    }

    /// The notes this AI may read, and the projects of the others.
    fn allowed(&self, choice: &Choice) -> (Vec<&Part>, Vec<&str>) {
        let level = self.level(choice);
        let (open, closed): (Vec<&Part>, Vec<&Part>) = self.notes.iter().partition(|n| self.access.allows(&n.project, level));
        let mut closed: Vec<&str> = closed.iter().map(|n| n.project.as_str()).collect();
        closed.sort_unstable();
        closed.dedup();
        (open, closed)
    }

    /// Puts the text together again if something changed.
    fn build(&mut self, choice: &Choice) {
        let key = (self.request.clone(), self.replace, self.hide.len(), self.target);
        if self.built.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        let replace = match (&self.words, self.replace) {
            (Ok(words), true) => Ok(Some((words.as_str(), &self.known))),
            (Err(e), true) => Err(e.clone()),
            (_, false) => Ok(None),
        };
        let built = replace.and_then(|replace| outgoing::build(&self.request, &self.allowed(choice).0, &self.hide, replace));
        self.built = Some((key, built));
    }
}

/// Sends the text that the window shows. The log comes first: without it nothing leaves.
fn send(app: &mut SyspadApp, ctx: &egui::Context) -> Result<(), String> {
    let Some(d) = &mut app.agent_dialog else { return Ok(()) };
    d.build(&app.assistant);
    let Some((_, Ok(out))) = &d.built else { return Ok(()) };
    let files: Vec<String> = d.allowed(&app.assistant).0.iter().map(|n| n.name.clone()).collect();
    let log = |client: &str| crate::access::log(app.store.dir(), super::now(), client, "send", &files).map_err(|e| crate::tr!("ai-cant-save", error = e.to_string()));
    if d.target == Target::Here {
        app.assistant.check().map_err(|p| problem_text(&p))?;
        log(app.assistant.service.name())?;
        let (choice, keys, text, woke) = (app.assistant.clone(), app.keys.clone(), out.text.clone(), ctx.clone());
        d.asking = Some(Pending::start(move || woke.request_repaint(), move |stop| assistant::ask(&choice, &keys, &text, stop)));
        return Ok(());
    }
    let failed = |e: std::io::Error| crate::tr!("ai-problem-failed", error = e.to_string());
    let dir = app.desktop.agent_dir.clone().unwrap_or_else(|| std::env::temp_dir().join("syspad-agent"));
    let name = format!("request-{}.md", chrono::Local::now().format("%Y%m%d-%H%M%S%3f"));
    let agent = app.assistant.service.agent().unwrap_or("agent");
    log(agent)?;
    let path = write_request(&dir, &name, &out.text).map_err(failed)?;
    let command = match &app.desktop.agent {
        Some(program) => {
            let mut command = Command::new(program);
            command.arg(prompt(&path));
            command
        }
        None => {
            let program = assistant::program(agent).ok_or_else(|| problem_text(&Problem::NoProgram(agent.into())))?;
            in_window(&program, &path, assistant::program).ok_or_else(|| crate::tr!("agent-no-terminal"))?
        }
    };
    launch(command).map_err(failed)?;
    app.status = Some(crate::tr!("agent-sent", n = files.len()));
    app.agent_dialog = None;
    Ok(())
}

/// The text that leaves, with its hidden parts in another colour. Returns the selected bytes.
fn preview(ui: &mut egui::Ui, out: &Outgoing) -> Option<std::ops::Range<usize>> {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let (plain, hidden) = (ui.visuals().text_color(), ui.visuals().warn_fg_color);
    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
        let text = buf.as_str();
        let mut job = egui::text::LayoutJob::default();
        let mut at = 0;
        for mark in &out.marks {
            job.append(&text[at..mark.start], 0.0, egui::TextFormat::simple(font.clone(), plain));
            job.append(&text[mark.clone()], 0.0, egui::TextFormat::simple(font.clone(), hidden));
            at = mark.end;
        }
        job.append(&text[at..], 0.0, egui::TextFormat::simple(font.clone(), plain));
        job.wrap.max_width = wrap;
        ui.fonts_mut(|f| f.layout_job(job))
    };
    egui::ScrollArea::vertical()
        .id_salt("agent-text")
        .max_height(260.0)
        .show(ui, |ui| {
            let mut text = out.text.as_str();
            let shown = egui::TextEdit::multiline(&mut text).id_salt("agent-text").desired_width(f32::INFINITY).layouter(&mut layouter).show(ui);
            let range = shown.cursor_range.map(|c| c.as_sorted_char_range()).filter(|r| !r.is_empty())?;
            let byte = |n: usize| out.text.char_indices().nth(n).map_or(out.text.len(), |(i, _)| i);
            Some(byte(range.start.into())..byte(range.end.into()))
        })
        .inner
}

/// The request, where it goes and the text that leaves.
fn compose(ui: &mut egui::Ui, d: &mut AgentDialog, choice: &Choice, agent: Option<&str>, press: &mut Option<Press>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(crate::tr!("agent-to"));
        if choice.service != Service::Off {
            let model = choice.model.trim();
            let name = service_name(choice.service);
            let name = if model.is_empty() { name } else { format!("{name}, {model}") };
            ui.radio_value(&mut d.target, Target::Here, name).on_hover_text(crate::tr!("agent-here-hover"));
        }
        if let Some(name) = agent {
            ui.radio_value(&mut d.target, Target::Agent, crate::tr!("agent-open", name = name)).on_hover_text(crate::tr!("agent-open-hover"));
        }
        if ui.button(crate::tr!("menu-ai")).clicked() {
            *press = Some(Press::Settings);
        }
    });
    let local = d.level(choice) == Level::Local;
    ui.label(if local { crate::tr!("agent-stays") } else { crate::tr!("agent-leaves") });
    let (open, closed) = d.allowed(choice);
    let (count, closed) = (open.len(), closed.join(", "));
    if !closed.is_empty() {
        ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("agent-closed", projects = closed));
    }
    let hint = crate::tr!("agent-hint");
    let field = ui.add(egui::TextEdit::multiline(&mut d.request).desired_rows(3).desired_width(f32::INFINITY).hint_text(hint));
    if std::mem::take(&mut d.focus) {
        field.request_focus();
    }
    ui.checkbox(&mut d.replace, crate::tr!("ai-names")).on_hover_text(crate::tr!("ai-names-hover"));
    d.build(choice);
    let mut ready = count > 0 && !d.request.trim().is_empty();
    match &d.built {
        Some((_, Ok(out))) => {
            ui.label(crate::tr!("agent-exact"));
            let selected = preview(ui, out);
            let piece = selected.and_then(|r| out.piece(r));
            let size = out.text.chars().count();
            let too_long = out.text.len() > assistant::TEXT_MAX;
            ready &= !too_long;
            let (secrets, names) = (out.secrets, out.names.len());
            ui.horizontal_wrapped(|ui| {
                let hide = ui.add_enabled(piece.is_some(), egui::Button::new(crate::tr!("agent-hide"))).on_hover_text(crate::tr!("agent-hide-hover"));
                if let Some(piece) = piece.filter(|_| hide.clicked()) {
                    d.hide.push(piece);
                }
                if !d.hide.is_empty() && ui.button(crate::tr!("agent-unhide")).clicked() {
                    d.hide.clear();
                }
                ui.weak(crate::tr!("agent-count", secrets = secrets, names = names, size = size));
            });
            if too_long {
                ui.colored_label(ui.visuals().error_fg_color, crate::tr!("agent-too-long"));
            }
        }
        Some((_, Err(e))) => {
            ready = false;
            ui.colored_label(ui.visuals().error_fg_color, crate::tr!("agent-names-failed", error = e.clone()));
        }
        None => {}
    }
    if let Some(e) = &d.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    ui.horizontal(|ui| {
        if ui.add_enabled(ready && (agent.is_some() || choice.service != Service::Off), egui::Button::new(crate::tr!("agent-send"))).clicked() {
            *press = Some(Press::Send);
        }
        if ui.button(crate::tr!("cancel")).clicked() {
            *press = Some(Press::Close);
        }
    });
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let agent = app.agent_name();
    let choice = app.assistant.clone();
    let Some(d) = &mut app.agent_dialog else { return };
    if let Some(result) = d.asking.as_ref().and_then(Pending::poll) {
        d.asking = None;
        match result.unwrap_or(Err(Problem::Empty)) {
            Ok(answer) => {
                let text = match &d.built {
                    Some((_, Ok(out))) => out.names.restore(&answer.text),
                    _ => answer.text,
                };
                d.answer = Some(Answer { text, cut: answer.cut });
            }
            Err(problem) => d.error = Some(problem_text(&problem)),
        }
    }
    let mut press = None;
    egui::Modal::new(egui::Id::unique("agent")).show(ctx, |ui| {
        ui.set_width(720.0);
        ui.heading(crate::tr!("agent-title"));
        if let Some(asking) = &d.asking {
            let seconds = asking.since.elapsed().as_secs();
            let mut stop = false;
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(crate::tr!("agent-asking", secs = seconds.to_string()));
                stop = ui.button(crate::tr!("agent-stop")).clicked();
            });
            ctx.request_repaint_after_secs(0.5);
            if stop {
                d.asking = None;
            }
        } else if let Some(answer) = &d.answer {
            ui.label(crate::tr!("agent-answer"));
            egui::ScrollArea::vertical().id_salt("agent-answer").max_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut answer.text.as_str()).desired_width(f32::INFINITY));
            });
            if answer.cut {
                ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("agent-cut"));
            }
            let mut back = false;
            ui.horizontal(|ui| {
                if ui.button(crate::tr!("agent-copy")).clicked() {
                    ctx.copy_text(answer.text.clone());
                }
                back = ui.button(crate::tr!("agent-again")).clicked();
                if ui.button(crate::tr!("settings-close")).clicked() {
                    press = Some(Press::Close);
                }
            });
            if back {
                d.answer = None;
                d.focus = true;
            }
        } else {
            compose(ui, d, &choice, agent.as_deref(), &mut press);
        }
    });
    match press {
        Some(Press::Send) => {
            d.error = None;
            if let Err(e) = send(app, ctx)
                && let Some(d) = &mut app.agent_dialog
            {
                d.error = Some(e);
            }
        }
        Some(Press::Close) => app.agent_dialog = None,
        // It opens over this window, which keeps the request.
        Some(Press::Settings) => super::ai::open(app),
        None => {}
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_private_and_old_ones_go() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("agent");
        let old = write_request(&dir, "request-1.md", "old").unwrap();
        let long_ago = std::time::SystemTime::now() - OLD * 2;
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(long_ago).unwrap();
        let path = write_request(&dir, "request-2.md", "new").unwrap();
        assert!(!old.exists());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&path), mode(&dir)), (0o600, 0o700));
    }

    #[test]
    fn an_agent_opens_in_the_first_terminal_found() {
        let found = |name: &str| (name == "konsole").then(|| PathBuf::from("/usr/bin/konsole"));
        let command = in_window(Path::new("/bin/claude"), Path::new("/run/a b.md"), found).unwrap();
        let args: Vec<_> = command.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args, ["-e", "/bin/claude", "Read the file /run/a b.md and do what its first lines ask."]);
        assert!(in_window(Path::new("/bin/claude"), Path::new("/run/a.md"), |_| None).is_none());
    }
}

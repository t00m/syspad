//! The "Send to AI" window: shows the exact text first, then asks the chosen AI or opens it in an agent.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use eframe::egui;

use super::SyspadApp;
use crate::access::{Access, Level};
use crate::asks::{self, Task, Values};
use crate::assistant::{self, Choice, Pending, Problem, Service};
use crate::outgoing::{self, Outgoing, Part};
use crate::query::Period;
use crate::requests::Requests;
use crate::store::NoteMeta;

/// Requests older than this are removed: the agent has read them long ago.
const OLD: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

/// Where the text goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Target {
    /// The chosen AI answers next to the note.
    Here,
    /// An agent opens with the request, and the user goes on there.
    Agent,
}

/// Each property of a note with its values.
type Properties = Vec<(String, Vec<String>)>;

/// The open window.
pub(super) struct AgentDialog {
    pub(super) task: Task,
    /// The notes it was opened with.
    given: Vec<Part>,
    /// Text selected in the active note.
    selection: Option<Part>,
    /// Text to write a record from.
    pub(super) pasted: String,
    /// Project of a record written from pasted text.
    pub(super) project: String,
    /// All projects, for the choices.
    projects: Vec<String>,
    /// How many days a handover looks back, and the one project it is about.
    pub(super) days: i64,
    only: Option<String>,
    /// What is sent for this task.
    notes: Vec<Part>,
    /// The notes must be read again: the task, the days or the project changed.
    stale: bool,
    /// Metadata in use, by project.
    used: Vec<(String, Properties)>,
    saved: Requests,
    /// The name of the request to save, while it is typed.
    naming: Option<String>,
    access: Access,
    pub(super) target: Target,
    pub(super) request: String,
    pub(super) replace: bool,
    /// The user's own words to replace, or why they can't be read.
    words: Result<String, String>,
    known: crate::names::Known,
    /// Pieces the user hid.
    hide: Vec<String>,
    /// The text that leaves, and a hash of what it was made from.
    built: Option<(u64, Result<Outgoing, String>)>,
    error: Option<String>,
    focus: bool,
}

/// The name of a task in the list.
pub(super) fn task_name(task: Task) -> String {
    match task {
        Task::Ask => crate::tr!("ask-task-ask"),
        Task::Explain => crate::tr!("ask-task-explain"),
        Task::Review => crate::tr!("ask-task-review"),
        Task::Metadata => crate::tr!("ask-task-metadata"),
        Task::Incident => crate::tr!("ask-task-incident"),
        Task::Change => crate::tr!("ask-task-change"),
        Task::Procedure => crate::tr!("ask-task-procedure"),
        Task::Handover => crate::tr!("ask-task-handover"),
    }
}

/// What a task asks when the user types nothing else.
fn first_words(task: Task) -> String {
    match task {
        Task::Ask => String::new(),
        Task::Explain => crate::tr!("ask-first-explain"),
        Task::Review => crate::tr!("ask-first-review"),
        Task::Metadata => crate::tr!("ask-first-metadata"),
        Task::Incident => crate::tr!("ask-first-incident"),
        Task::Change => crate::tr!("ask-first-change"),
        Task::Procedure => crate::tr!("ask-first-procedure"),
        Task::Handover => crate::tr!("ask-first-handover"),
    }
}

/// What the user pressed.
enum Press {
    Send,
    Close,
    Settings,
    SaveRequest(String),
    RemoveRequest(String),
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
        self.open_dialog(Task::Ask, notes, None);
    }

    /// Asks the AI about the active note, as it is in the window.
    pub(super) fn ask_ai(&mut self, task: Task, ctx: &egui::Context) {
        self.sync_project();
        let selected = self.selected_text(ctx);
        let outside = self.session.outside().map(super::note_name);
        let project = if outside.is_some() { String::new() } else { self.session.project.clone() };
        let name = outside.or_else(|| self.session.meta.as_ref().map(|m| super::note_name(&m.path))).unwrap_or_else(|| "new note".into());
        let part = |name: String, text: String| Some(Part { name, project: project.clone(), text }).filter(|p| !p.text.trim().is_empty());
        let selection = part(format!("{name}, selected text"), selected);
        let given = part(name, self.session.text.clone()).into_iter().collect();
        self.open_dialog(task, given, selection);
    }

    /// The text selected in the editor or the preview.
    fn selected_text(&self, ctx: &egui::Context) -> String {
        if self.preview {
            return super::preview::plain_text(&super::preview::selection(ctx));
        }
        let now = super::editor::selection_text(self, ctx);
        if now.is_empty() { self.press_selection.clone().unwrap_or_default() } else { now }
    }

    fn open_dialog(&mut self, task: Task, given: Vec<Part>, selection: Option<Part>) {
        let dir = self.store.dir();
        let access = Access::load(dir);
        let level = self.assistant.level();
        let projects: Vec<String> = self.projects.iter().map(|p| p.name.clone()).collect();
        // A record goes to the project of the active note, or else to the first one open to the AI.
        let project = given.first().map(|p| p.project.clone()).filter(|p| access.allows(p, level) && !p.is_empty());
        let project = project.or_else(|| projects.iter().find(|p| access.allows(p, level)).cloned()).unwrap_or_default();
        let used = self.index.properties().map(|(meta, props)| {
            let props = props.iter().filter(|(k, _)| asks::SUGGESTED.contains(&k.as_str())).cloned().collect();
            (meta.project.clone(), props)
        });
        self.agent_dialog = Some(AgentDialog {
            task,
            given,
            selection,
            pasted: String::new(),
            project,
            projects,
            days: 7,
            only: None,
            notes: Vec::new(),
            stale: true,
            used: used.collect(),
            saved: Requests::load(dir),
            naming: None,
            access,
            target: if self.assistant.service == Service::Off { Target::Agent } else { Target::Here },
            request: first_words(task),
            replace: self.assistant.names,
            words: crate::names::load(dir).map_err(|e| e.to_string()),
            known: crate::names::Known::of(&self.dictionary),
            hide: Vec::new(),
            built: None,
            error: None,
            focus: true,
        });
        self.gather();
    }

    /// Reads the notes the task of the open window needs.
    fn gather(&mut self) {
        let Some(d) = &mut self.agent_dialog else { return };
        if !std::mem::take(&mut d.stale) {
            return;
        }
        d.built = None;
        d.notes = match d.task {
            Task::Explain => d.selection.clone().into_iter().collect(),
            // Put together from what is typed.
            Task::Incident | Task::Change => Vec::new(),
            Task::Handover => handover(&self.index, &self.notes, d.days, d.only.as_deref()),
            _ => d.given.clone(),
        };
    }

    /// Takes what the "AI and agents" window changed into the window below it.
    pub(super) fn refresh_agent(&mut self) {
        let dir = self.store.dir();
        let Some(d) = &mut self.agent_dialog else { return };
        d.stale = true;
        d.access = Access::load(dir);
        d.words = crate::names::load(dir).map_err(|e| e.to_string());
        d.replace = self.assistant.names;
        d.target = if self.assistant.service == Service::Off { Target::Agent } else { Target::Here };
        self.gather();
    }
}

/// The notes of the last days, and what is still open in older ones, by project.
fn handover(index: &crate::search::SearchIndex, notes: &[NoteMeta], days: i64, only: Option<&str>) -> Vec<Part> {
    let today = super::now().date();
    let from = today - chrono::Duration::days(days);
    let wanted = |m: &NoteMeta| only.is_none_or(|p| m.project == p);
    let recent = |m: &NoteMeta| Period::All.contains(m.timestamp) && m.timestamp.date() >= from;
    let mut parts = Vec::new();
    for meta in notes.iter().filter(|m| wanted(m) && recent(m)) {
        let name = super::note_name(&meta.path);
        if let Some((_, text)) = index.note(&name) {
            parts.push(Part { name, project: meta.project.clone(), text: text.to_string() });
        }
    }
    let mut older = std::collections::BTreeMap::<String, crate::tasks::OpenWork>::new();
    for record in index.open_work().records.into_iter().filter(|r| wanted(&r.meta) && !recent(&r.meta)) {
        older.entry(record.meta.project.clone()).or_default().records.push(record);
    }
    parts.extend(older.into_iter().map(|(project, work)| {
        let list = crate::listing::tasks(&work, today, false);
        Part { name: format!("list: older open records of {project} (due, kind, status, file, title)"), project, text: list }
    }));
    parts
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

    /// Metadata values of the projects this AI may read.
    pub(super) fn values(&self, choice: &Choice) -> Values {
        let level = self.level(choice);
        asks::values(self.used.iter().filter(|(p, _)| self.access.allows(p, level)).map(|(_, props)| props.as_slice()))
    }

    /// Notes a procedure must link to, as file name and title.
    pub(super) fn sources(&self) -> Vec<(String, String)> {
        let notes = self.given.iter().filter(|p| self.task == Task::Procedure && crate::naming::parse_filename(&p.name).is_some());
        notes.map(|p| (p.name.clone(), crate::links::plain_title(&crate::store::title_in(&p.text)).to_string())).collect()
    }

    /// Where a note the AI writes goes.
    pub(super) fn target_project(&self) -> String {
        let project = match self.task {
            Task::Handover => self.only.clone().unwrap_or_else(|| "handover".into()),
            Task::Procedure => self.given.first().map(|p| p.project.clone()).unwrap_or_default(),
            _ => self.project.clone(),
        };
        crate::naming::sanitize_project(&project)
    }

    /// The tasks that make sense for what the window was opened with.
    fn fits(&self, task: Task) -> bool {
        match task {
            Task::Explain => self.selection.is_some(),
            Task::Metadata | Task::Procedure => self.given.len() == 1 && task.fits(&self.given[0].text),
            // Several notes at once: what one of them fits.
            _ => task.fits("") || self.given.iter().any(|p| task.fits(&p.text)),
        }
    }

    fn choose(&mut self, task: Task) {
        // Words the user typed stay.
        if self.request.trim().is_empty() || self.request == first_words(self.task) {
            self.request = first_words(task);
        }
        self.task = task;
        self.stale = true;
    }

    /// Puts the text together again if something changed.
    fn build(&mut self, choice: &Choice) {
        use std::hash::{DefaultHasher, Hash, Hasher};
        if self.task.answers_here() {
            self.target = Target::Here;
        }
        let mut hasher = DefaultHasher::new();
        (&self.request, self.replace, &self.hide, self.target == Target::Here, &self.pasted, &self.project).hash(&mut hasher);
        let key = hasher.finish();
        if self.built.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        if self.task.pasted() {
            let text = self.pasted.clone();
            let part = Part { name: "pasted text".into(), project: self.project.clone(), text };
            self.notes = Some(part).filter(|p| !p.text.trim().is_empty()).into_iter().collect();
        }
        let replace = match (&self.words, self.replace) {
            (Ok(words), true) => Ok(Some((words.as_str(), &self.known))),
            (Err(e), true) => Err(e.clone()),
            (_, false) => Ok(None),
        };
        let request = format!("{}\n\n{}", self.request.trim(), self.task.rules(&self.values(choice)));
        let built = replace.and_then(|replace| outgoing::build(&request, &self.allowed(choice).0, &self.hide, replace));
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
        let asking = Pending::start(move || woke.request_repaint(), move |stop| assistant::ask(&choice, &keys, &text, stop));
        if let Some(mut d) = app.agent_dialog.take() {
            let names = d.built.take().and_then(|(_, out)| out.ok()).map(|out| out.names).unwrap_or_default();
            let about = d.given.first().map(|p| app.store.dir().join(&p.name)).filter(|p| p.exists());
            app.answer = Some(super::answer::AnswerPanel::new(d, names, asking, about));
        }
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

/// The task, and the user's own requests.
fn what(ui: &mut egui::Ui, d: &mut AgentDialog, press: &mut Option<Press>) {
    ui.horizontal_wrapped(|ui| {
        let label = ui.label(crate::tr!("ask-what"));
        let mut chosen = None;
        let combo = egui::ComboBox::from_id_salt("ask-task").selected_text(task_name(d.task)).width(260.0).show_ui(ui, |ui| {
            for task in Task::ALL.into_iter().filter(|t| d.fits(*t)) {
                if ui.selectable_label(d.task == task, task_name(task)).clicked() {
                    chosen = Some(task);
                }
            }
        });
        combo.response.labelled_by(label.id);
        if let Some(task) = chosen.filter(|t| *t != d.task) {
            d.choose(task);
        }
        let current = d.saved.list.iter().find(|r| r.text == d.request.trim()).map(|r| r.name.clone());
        if !d.saved.list.is_empty() {
            let mut picked = None;
            let label = ui.label(crate::tr!("ask-saved"));
            let combo = egui::ComboBox::from_id_salt("ask-saved").selected_text(current.clone().unwrap_or_else(|| crate::tr!("ask-choose"))).width(180.0).show_ui(ui, |ui| {
                for request in &d.saved.list {
                    if ui.selectable_label(current.as_ref() == Some(&request.name), &request.name).on_hover_text(&request.text).clicked() {
                        picked = Some(request.text.clone());
                    }
                }
            });
            combo.response.labelled_by(label.id);
            if let Some(text) = picked {
                d.request = text;
            }
        }
        if let Some(name) = current {
            if ui.button(crate::tr!("ask-remove")).clicked() {
                *press = Some(Press::RemoveRequest(name));
            }
        } else if d.naming.is_none() && ui.add_enabled(!d.request.trim().is_empty(), egui::Button::new(crate::tr!("ask-save"))).on_hover_text(crate::tr!("ask-save-hover")).clicked() {
            d.naming = Some(String::new());
        }
    });
    let Some(name) = &mut d.naming else { return };
    let mut cancel = false;
    ui.horizontal(|ui| {
        let label = ui.label(crate::tr!("searches-name"));
        ui.add(egui::TextEdit::singleline(name).desired_width(200.0)).labelled_by(label.id);
        if ui.add_enabled(!name.trim().is_empty(), egui::Button::new(crate::tr!("searches-save-button"))).clicked() {
            *press = Some(Press::SaveRequest(name.trim().to_string()));
        }
        cancel = ui.button(crate::tr!("ask-save-cancel")).clicked();
    });
    if cancel {
        d.naming = None;
    }
}

/// What a task needs besides the request: a text, a project or a number of days.
fn details(ui: &mut egui::Ui, d: &mut AgentDialog) {
    if d.task.pasted() {
        ui.horizontal(|ui| {
            let label = ui.label(crate::tr!("ask-project"));
            let combo = egui::ComboBox::from_id_salt("ask-project").selected_text(&d.project).width(200.0).show_ui(ui, |ui| {
                for project in &d.projects {
                    ui.selectable_value(&mut d.project, project.clone(), project);
                }
            });
            combo.response.labelled_by(label.id);
        });
        let label = ui.label(crate::tr!("ask-paste"));
        egui::ScrollArea::vertical().id_salt("ask-paste").max_height(110.0).show(ui, |ui| {
            let field = egui::TextEdit::multiline(&mut d.pasted).desired_rows(5).desired_width(f32::INFINITY).hint_text(crate::tr!("ask-paste-hint"));
            ui.add(field).labelled_by(label.id);
        });
    }
    if d.task == Task::Handover {
        let before = (d.days, d.only.clone());
        ui.horizontal(|ui| {
            let label = ui.label(crate::tr!("ask-days"));
            ui.add(egui::DragValue::new(&mut d.days).range(1..=366)).labelled_by(label.id);
            let label = ui.label(crate::tr!("ask-only"));
            let all = crate::tr!("ask-all");
            let combo = egui::ComboBox::from_id_salt("ask-only").selected_text(d.only.as_ref().unwrap_or(&all)).width(200.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut d.only, None, &all);
                for project in &d.projects {
                    ui.selectable_value(&mut d.only, Some(project.clone()), project);
                }
            });
            combo.response.labelled_by(label.id);
        });
        d.stale |= before != (d.days, d.only.clone());
    }
}

/// The request, where it goes and the text that leaves.
fn compose(ui: &mut egui::Ui, d: &mut AgentDialog, choice: &Choice, agent: Option<&str>, press: &mut Option<Press>) {
    what(ui, d, press);
    ui.horizontal_wrapped(|ui| {
        ui.label(crate::tr!("agent-to"));
        if choice.service != Service::Off {
            let model = choice.model.trim();
            let name = service_name(choice.service);
            let name = if model.is_empty() { name } else { format!("{name}, {model}") };
            ui.radio_value(&mut d.target, Target::Here, name).on_hover_text(crate::tr!("agent-here-hover"));
        }
        if let Some(name) = agent.filter(|_| !d.task.answers_here()) {
            ui.radio_value(&mut d.target, Target::Agent, crate::tr!("agent-open", name = name)).on_hover_text(crate::tr!("agent-open-hover"));
        }
        if ui.button(crate::tr!("menu-ai")).clicked() {
            *press = Some(Press::Settings);
        }
    });
    let local = d.level(choice) == Level::Local;
    ui.label(if local { crate::tr!("agent-stays") } else { crate::tr!("agent-leaves") });
    let (open, closed) = d.allowed(choice);
    let (none, closed) = (open.is_empty(), closed.join(", "));
    if !closed.is_empty() {
        ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("agent-closed", projects = closed));
    } else if none && !d.task.pasted() {
        ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("ask-nothing"));
    }
    if d.task.answers_here() && choice.service == Service::Off {
        ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("ask-needs-ai"));
    }
    details(ui, d);
    let hint = crate::tr!("agent-hint");
    let field = ui.add(egui::TextEdit::multiline(&mut d.request).desired_rows(3).desired_width(f32::INFINITY).hint_text(hint));
    if std::mem::take(&mut d.focus) {
        field.request_focus();
    }
    ui.checkbox(&mut d.replace, crate::tr!("ai-names")).on_hover_text(crate::tr!("ai-names-hover"));
    d.build(choice);
    // The text that is pasted in is known only now.
    let count = d.allowed(choice).0.len();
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
        if ui.add_enabled(ready && (choice.service != Service::Off || agent.is_some() && !d.task.answers_here()), egui::Button::new(crate::tr!("agent-send"))).clicked() {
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
    let mut press = None;
    egui::Modal::new(egui::Id::unique("agent")).show(ctx, |ui| {
        ui.set_width(720.0);
        ui.heading(crate::tr!("agent-title"));
        compose(ui, d, &choice, agent.as_deref(), &mut press);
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
        Some(Press::SaveRequest(name)) => {
            d.naming = None;
            let text = d.request.clone();
            keep_requests(app, |r| r.save(&name, &text));
        }
        Some(Press::RemoveRequest(name)) => keep_requests(app, |r| r.remove(&name)),
        // It opens over this window, which keeps the request.
        Some(Press::Settings) => super::ai::open(app),
        None => {}
    }
    app.gather();
}

/// Changes the list of requests on disk, as it is now, and shows the result.
fn keep_requests(app: &mut SyspadApp, change: impl FnOnce(&mut Requests) -> std::io::Result<()>) {
    let Some(d) = &mut app.agent_dialog else { return };
    let mut requests = Requests::load(app.store.dir());
    d.error = change(&mut requests).err().map(|e| crate::tr!("ai-cant-save", error = e.to_string()));
    if d.error.is_none() {
        d.saved = requests;
        app.commit_requests();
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

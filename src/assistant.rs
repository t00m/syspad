//! The AI the user chose, and one question to it: through its program, or directly with an API key.

use std::io::{self, Write};
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::access::Level;
use crate::keys::Keys;
use crate::run::{Job, Ran};

/// Longest wait for an answer. A hard question to a big model takes minutes.
const ANSWER_LIMIT: Duration = Duration::from_secs(900);
/// Longest wait for a list of models.
const LIST_LIMIT: Duration = Duration::from_secs(60);
/// Most text sent at once, in bytes.
pub const TEXT_MAX: usize = 1024 * 1024;
/// Most tokens of an answer of Claude, its thinking included.
const ANSWER_TOKENS: u32 = 16_000;

/// Keys of the choice in `syspad.conf`.
pub const KEYS: [&str; 5] = ["ai", "ai_model", "ai_address", "ai_command", "ai_names"];

/// Ways to reach an AI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Service {
    #[default]
    Off,
    /// Programs with a sign-in of their own.
    ClaudeCode,
    Codex,
    /// A command of the user that reads the question and prints the answer.
    Command,
    /// Services with an API key.
    Claude,
    Gemini,
    /// OpenAI, or any service that speaks like it.
    OpenAi,
    /// Ollama, llama.cpp and others on this computer.
    Local,
}

impl Service {
    pub const ALL: [Service; 8] =
        [Service::Off, Service::ClaudeCode, Service::Codex, Service::Command, Service::Claude, Service::Gemini, Service::OpenAi, Service::Local];

    /// The name in the settings and in the log.
    pub fn name(self) -> &'static str {
        match self {
            Service::Off => "off",
            Service::ClaudeCode => "claude-code",
            Service::Codex => "codex",
            Service::Command => "command",
            Service::Claude => "claude",
            Service::Gemini => "gemini",
            Service::OpenAi => "openai",
            Service::Local => "local",
        }
    }

    /// The program it starts, if it is an agent that can also open in a terminal.
    pub fn agent(self) -> Option<&'static str> {
        match self {
            Service::ClaudeCode => Some("claude"),
            Service::Codex => Some("codex"),
            _ => None,
        }
    }

    /// The address it starts with.
    pub fn address(self) -> &'static str {
        match self {
            Service::Claude => "https://api.anthropic.com/v1",
            Service::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai",
            Service::OpenAi => "https://api.openai.com/v1",
            Service::Local => "http://localhost:11434/v1",
            _ => "",
        }
    }

    /// True if the user can change the address.
    pub fn has_own_address(self) -> bool {
        matches!(self, Service::OpenAi | Service::Local)
    }

    /// True if it is asked over HTTP, so it has models to list and maybe a key.
    pub fn is_http(self) -> bool {
        !self.address().is_empty()
    }

    fn model(self) -> &'static str {
        if self == Service::Claude { "claude-opus-5-6" } else { "" }
    }
}

/// The choice of the user, kept for this computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub service: Service,
    /// Empty for the default one of a program.
    pub model: String,
    pub address: String,
    pub command: String,
    /// Names of hosts, addresses and customers are replaced before the text leaves.
    pub names: bool,
}

impl Default for Choice {
    fn default() -> Self {
        Self { service: Service::Off, model: String::new(), address: String::new(), command: String::new(), names: true }
    }
}

/// The host of an address, in lower case and without its port. None for anything curl could read in another way.
fn host(address: &str) -> Option<String> {
    let (scheme, rest) = address.split_once("://")?;
    let plain = |c: char| c.is_ascii_alphanumeric() || "-._~/:[]".contains(c);
    if !matches!(scheme, "http" | "https") || !rest.chars().all(plain) {
        return None;
    }
    let authority = rest.split('/').next()?;
    let (host, port) = match authority.strip_prefix('[') {
        Some(v6) => {
            let (host, port) = v6.split_once(']')?;
            host.parse::<std::net::Ipv6Addr>().ok()?;
            (host, port.strip_prefix(':').or(port.is_empty().then_some("80"))?)
        }
        None => authority.split_once(':').unwrap_or((authority, "80")),
    };
    (!host.is_empty() && !host.contains(['[', ']']) && port.parse::<u16>().is_ok()).then(|| host.to_ascii_lowercase())
}

fn is_this_computer(host: &str) -> bool {
    host == "localhost" || host.parse::<IpAddr>().is_ok_and(|a| a.is_loopback())
}

/// True for a host of the own network, where encryption is often missing.
fn is_near(host: &str) -> bool {
    let private = |a: Ipv4Addr| a.is_private() || a.is_link_local();
    is_this_computer(host)
        || host.parse::<Ipv4Addr>().is_ok_and(private)
        || (!host.contains(['.', ':']) && host.contains(|c: char| c.is_ascii_alphabetic()))
        || [".local", ".lan", ".internal", ".home.arpa"].iter().any(|end| host.ends_with(end))
}

impl Choice {
    /// The choice for a service, with its usual address and model.
    pub fn of(service: Service, names: bool) -> Self {
        Self { service, model: service.model().into(), address: service.address().into(), command: String::new(), names }
    }

    /// Reads `key = value` lines. Anything unknown is off.
    pub fn parse(text: &str) -> Self {
        let value = |key: &str| text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key)).map(|(_, v)| v.trim().to_string());
        let service = value("ai").and_then(|v| Service::ALL.into_iter().find(|s| s.name() == v)).unwrap_or_default();
        let mut choice = Self::of(service, value("ai_names").as_deref() != Some("false"));
        if let Some(model) = value("ai_model") {
            choice.model = model;
        }
        if let Some(address) = value("ai_address").filter(|a| service.has_own_address() && !a.is_empty()) {
            choice.address = address;
        }
        choice.command = value("ai_command").unwrap_or_default();
        choice
    }

    pub fn to_text(&self) -> String {
        let line = |text: &str| text.replace(['\n', '\r'], " ").trim().to_string();
        format!(
            "ai = {}\nai_model = {}\nai_address = {}\nai_command = {}\nai_names = {}\n",
            self.service.name(),
            line(&self.model),
            line(&self.address),
            line(&self.command),
            self.names
        )
    }

    fn base(&self) -> &str {
        self.address.trim().trim_end_matches('/')
    }

    /// How far the text goes, and so which projects it may come from.
    pub fn level(&self) -> Level {
        let here = self.service.is_http() && host(self.base()).is_some_and(|h| is_this_computer(&h));
        // Ollama passes its `cloud` models on to its own service.
        if here && !self.model.to_ascii_lowercase().contains("cloud") { Level::Local } else { Level::Remote }
    }

    /// The account of its key. It has the host, so a key never goes to another address.
    pub fn account(&self) -> String {
        match self.service {
            Service::OpenAi | Service::Local => {
                let authority = self.base().split_once("://").map_or("", |(_, rest)| rest.split('/').next().unwrap_or_default());
                format!("{} {}", self.service.name(), authority.to_ascii_lowercase())
            }
            service => service.name().to_string(),
        }
    }

    /// What is missing before it can be asked.
    pub fn check(&self) -> Result<(), Problem> {
        match self.service {
            Service::Off => Err(Problem::Off),
            Service::Command if self.command.trim().is_empty() => Err(Problem::NoCommand),
            s if s.is_http() => {
                self.check_address()?;
                if self.model.trim().is_empty() { Err(Problem::NoModel) } else { Ok(()) }
            }
            _ => Ok(()),
        }
    }

    fn check_address(&self) -> Result<(), Problem> {
        let host = host(self.base()).ok_or(Problem::BadAddress)?;
        if self.base().starts_with("http://") && !is_near(&host) {
            return Err(Problem::NotEncrypted);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub text: String,
    /// It ended at the longest size of an answer.
    pub cut: bool,
}

/// Why there is no answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    Off,
    NoCommand,
    NoModel,
    BadAddress,
    /// `http` to a host outside the own network.
    NotEncrypted,
    /// This program is not installed.
    NoProgram(String),
    /// The service refused the key, or got none.
    Key(String),
    /// The service answered with an error: its status and words.
    Service(u16, String),
    /// The AI did not want to answer.
    Refused,
    Empty,
    TimedOut,
    Stopped,
    /// Anything else, in the words of the program.
    Failed(String),
}

/// Work in a thread. It stops when this is dropped.
pub struct Pending<T> {
    result: Receiver<T>,
    stop: Arc<AtomicBool>,
    pub since: Instant,
}

impl<T: Send + 'static> Pending<T> {
    pub fn start(woke: impl Fn() + Send + 'static, work: impl FnOnce(&AtomicBool) -> T + Send + 'static) -> Self {
        let (tx, result) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work(&stopped));
            woke();
        });
        Self { result, stop, since: Instant::now() }
    }

    /// The result once it is there. `Err` if the thread died without one.
    pub fn poll(&self) -> Option<Result<T, ()>> {
        match self.result.try_recv() {
            Ok(result) => Some(Ok(result)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(())),
        }
    }
}

impl<T> Drop for Pending<T> {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Runs a program until it ends, the time is over or the user stops it.
pub(crate) fn finish(command: Command, input: Option<String>, stop: &AtomicBool, limit: Duration) -> Result<Ran, Problem> {
    let name = command.get_program().to_string_lossy().into_owned();
    let mut job = Job::feed(command, input, || {}).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => Problem::NoProgram(name),
        _ => Problem::Failed(e.to_string()),
    })?;
    let start = Instant::now();
    loop {
        if let Some(ran) = job.poll() {
            return Ok(ran);
        }
        if stop.load(Ordering::Relaxed) {
            return Err(Problem::Stopped);
        }
        if start.elapsed() > limit {
            return Err(Problem::TimedOut);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Finds a program in `PATH`, or where agents install themselves: a window often has a shorter `PATH` than a terminal.
pub fn program(name: &str) -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    let own = home.iter().flat_map(|h| [".local/bin", "bin", ".npm-global/bin"].map(|d| h.join(d)));
    let dirs: Vec<PathBuf> = std::env::var_os("PATH").iter().flat_map(std::env::split_paths).chain(own).collect();
    let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    dirs.iter().flat_map(|d| ends.iter().map(move |end| d.join(format!("{name}{end}")))).find(|p| p.is_absolute() && p.is_file())
}

/// Arguments for one question. The agent gets no tools, no settings of the user and keeps no session.
fn agent_args(service: Service, model: &str) -> Vec<String> {
    let mut args: Vec<&str> = match service {
        Service::ClaudeCode => {
            vec!["-p", "--safe-mode", "--strict-mcp-config", "--no-session-persistence", "--output-format", "text", "--system-prompt", "Answer the request.", "--tools", ""]
        }
        _ => vec![
            "exec", "--ephemeral", "--skip-git-repo-check", "--ignore-user-config", "--ignore-rules", "--sandbox", "read-only", "--color", "never", "-c",
            "features.shell_tool=false", "-c", "web_search=\"disabled\"",
        ],
    };
    if !model.is_empty() {
        args.extend(["--model", model]);
    }
    if service == Service::Codex {
        args.push("-");
    }
    args.into_iter().map(str::to_string).collect()
}

/// A folder of its own for one question, readable only by this user and removed after it.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> io::Result<Self> {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute() && p.is_dir()).unwrap_or_else(std::env::temp_dir);
        let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let dir = base.join(format!("syspad-ai-{}-{}-{time}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
        #[cfg_attr(not(unix), expect(unused_mut))]
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        // Fails if the folder is there, so nobody can prepare it.
        builder.create(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One line of a curl config file.
fn option(name: &str, value: &str) -> String {
    let value = value.replace('\\', r"\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t");
    format!("{name} = \"{value}\"\n")
}

/// The settings of one curl call. They hold the key, so they go in by the input, where other programs can't see them.
fn curl_config(choice: &Choice, path: &str, key: Option<&str>, body: Option<&Path>, limit: Duration) -> String {
    let mut text = String::from("silent\nshow-error\n");
    text += &option("url", &format!("{}{path}", choice.base()));
    text += &option("proto", "=http,https");
    text += &format!("connect-timeout = 20\nmax-time = {}\n", limit.as_secs());
    if host(choice.base()).is_some_and(|h| is_this_computer(&h)) {
        // A proxy would take the text off this computer.
        text += &option("noproxy", "*");
    }
    if let Some(body) = body {
        text += &option("header", "content-type: application/json");
        text += &option("data-binary", &format!("@{}", body.display()));
    }
    if choice.service == Service::Claude {
        text += &option("header", "anthropic-version: 2026-10-21");
        if body.is_some() && has_fallback(&choice.model) {
            text += &option("header", "anthropic-beta: server-side-fallback-2026-07-01");
        }
    }
    if let Some(key) = key {
        let header = if choice.service == Service::Claude { format!("x-api-key: {key}") } else { format!("authorization: Bearer {key}") };
        text += &option("header", &header);
    }
    text + &option("write-out", "\n%{http_code}")
}

/// Models of Claude that can pass a question they decline to another one.
fn has_fallback(model: &str) -> bool {
    ["claude-opus-5", "claude-sonnet-5-5", "claude-sonnet-5-6", "claude-fable-5-1", "claude-fable-5-2"].iter().any(|m| model.starts_with(m))
}

/// Calls the service and gives back its JSON.
fn call(choice: &Choice, keys: &Keys, path: &str, body: Option<Value>, stop: &AtomicBool, limit: Duration) -> Result<Value, Problem> {
    choice.check_address()?;
    let key = keys.get(&choice.account());
    if key.is_none() && matches!(choice.service, Service::Claude | Service::Gemini) {
        return Err(Problem::Key(String::new()));
    }
    let scratch = Scratch::new().map_err(|e| Problem::Failed(e.to_string()))?;
    let file = body.map(|body| write_private(&scratch.0.join("question.json"), &body.to_string())).transpose().map_err(|e| Problem::Failed(e.to_string()))?;
    let mut curl = Command::new("curl");
    // `-q` comes first: the curl settings of the user could log the key.
    curl.args(["-q", "--config", "-"]);
    let ran = finish(curl, Some(curl_config(choice, path, key.as_deref(), file.as_deref(), limit)), stop, limit + Duration::from_secs(5))?;
    if ran.code == Some(28) {
        return Err(Problem::TimedOut);
    }
    if ran.code != Some(0) {
        return Err(Problem::Failed(last_line(&ran.stderr)));
    }
    let (body, status) = ran.stdout.rsplit_once('\n').unwrap_or(("", &ran.stdout));
    let status: u16 = status.trim().parse().unwrap_or(0);
    let value: Option<Value> = serde_json::from_str(body).ok();
    if (200..300).contains(&status) {
        return value.ok_or(Problem::Empty);
    }
    let words = value.as_ref().map(error_words).unwrap_or_default();
    Err(if matches!(status, 401 | 403) { Problem::Key(words) } else { Problem::Service(status, words) })
}

/// The words of an error. Gemini puts it in a list.
fn error_words(value: &Value) -> String {
    let value = value.get(0).unwrap_or(value);
    let words = value.pointer("/error/message").or_else(|| value.get("error")).or_else(|| value.get("message"));
    words.and_then(Value::as_str).unwrap_or_default().chars().take(500).collect()
}

fn last_line(text: &str) -> String {
    text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or_default().trim().chars().take(500).collect()
}

/// Writes a new file that only this user can read.
pub fn write_private(path: &Path, text: &str) -> io::Result<PathBuf> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(text.as_bytes())?;
    Ok(path.to_path_buf())
}

fn question(choice: &Choice, text: &str) -> Value {
    let messages = json!([{ "role": "user", "content": text }]);
    let model = choice.model.trim();
    if choice.service != Service::Claude {
        return json!({ "model": model, "messages": messages, "stream": false });
    }
    let mut body = json!({ "model": model, "max_tokens": ANSWER_TOKENS, "messages": messages });
    if has_fallback(model) {
        body["fallbacks"] = json!("default");
    }
    body
}

/// Reads the answer of Claude.
fn read_claude(value: &Value) -> Result<Answer, Problem> {
    let reason = value["stop_reason"].as_str();
    if reason == Some("refusal") {
        return Err(Problem::Refused);
    }
    let blocks = value["content"].as_array().map(Vec::as_slice).unwrap_or_default();
    let text: String = blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect();
    answer(&text, matches!(reason, Some("max_tokens" | "model_context_window_exceeded")))
}

/// Reads the answer of OpenAI and all that speak like it.
fn read_openai(value: &Value) -> Result<Answer, Problem> {
    let choice = &value["choices"][0];
    let text = choice["message"]["content"].as_str().unwrap_or_default();
    let reason = choice["finish_reason"].as_str();
    if reason == Some("content_filter") || (text.is_empty() && choice["message"]["refusal"].is_string()) {
        return Err(Problem::Refused);
    }
    // Some local models print their thinking first.
    let text = text.trim_start().strip_prefix("<think>").and_then(|t| t.split_once("</think>")).map_or(text, |(_, rest)| rest);
    answer(text, reason == Some("length"))
}

fn answer(text: &str, cut: bool) -> Result<Answer, Problem> {
    let text = text.trim().replace("\r\n", "\n");
    if text.is_empty() { Err(Problem::Empty) } else { Ok(Answer { text, cut }) }
}

/// Asks the AI and waits for its answer. Run it in a thread.
pub fn ask(choice: &Choice, keys: &Keys, text: &str, stop: &AtomicBool) -> Result<Answer, Problem> {
    choice.check()?;
    if choice.service.is_http() {
        let path = if choice.service == Service::Claude { "/messages" } else { "/chat/completions" };
        let value = call(choice, keys, path, Some(question(choice, text)), stop, ANSWER_LIMIT)?;
        return if choice.service == Service::Claude { read_claude(&value) } else { read_openai(&value) };
    }
    // An empty folder: an agent reads the files of the one it starts in.
    let scratch = Scratch::new().map_err(|e| Problem::Failed(e.to_string()))?;
    let mut command = match choice.service.agent() {
        Some(name) => {
            let mut command = Command::new(program(name).ok_or_else(|| Problem::NoProgram(name.into()))?);
            command.args(agent_args(choice.service, choice.model.trim()));
            command
        }
        None => crate::run::shell(choice.command.trim()),
    };
    command.current_dir(&scratch.0).env("NO_COLOR", "1").env("TERM", "dumb");
    let ran = finish(command, Some(text.to_string()), stop, ANSWER_LIMIT)?;
    if ran.code != Some(0) {
        let words = [&ran.stderr, &ran.stdout].map(|t| last_line(t)).into_iter().find(|t| !t.is_empty());
        return Err(Problem::Failed(words.unwrap_or_else(|| crate::run::ending(&ran))));
    }
    answer(&ran.stdout, false)
}

/// The models the service offers, in order.
pub fn models(choice: &Choice, keys: &Keys, stop: &AtomicBool) -> Result<Vec<String>, Problem> {
    let path = if choice.service == Service::Claude { "/models?limit=1000" } else { "/models" };
    let value = call(choice, keys, path, None, stop, LIST_LIMIT)?;
    let list = value["data"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut names: Vec<String> = list.iter().filter_map(|m| m["id"].as_str()).map(|id| id.strip_prefix("models/").unwrap_or(id).to_string()).collect();
    names.sort();
    names.dedup();
    if names.is_empty() { Err(Problem::Empty) } else { Ok(names) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(address: &str, model: &str) -> Choice {
        Choice { address: address.into(), model: model.into(), ..Choice::of(Service::Local, true) }
    }

    fn go(choice: &Choice, keys: &Keys, text: &str) -> Result<Answer, Problem> {
        ask(choice, keys, text, &AtomicBool::new(false))
    }

    /// Answers one request with this body and gives the request back.
    fn server(status: &str, body: &str) -> (String, std::thread::JoinHandle<String>) {
        use std::io::Read;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1", listener.local_addr().unwrap());
        let reply = format!("HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let (mut seen, mut buf) = (Vec::new(), [0; 4096]);
            loop {
                let n = stream.read(&mut buf).unwrap();
                seen.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&seen).into_owned();
                if let Some((head, rest)) = text.split_once("\r\n\r\n") {
                    let size = head.to_lowercase().lines().find_map(|l| l.strip_prefix("content-length: ").map(|n| n.parse().unwrap())).unwrap_or(0);
                    if n == 0 || rest.len() >= size {
                        break;
                    }
                }
            }
            stream.write_all(reply.as_bytes()).unwrap();
            String::from_utf8(seen).unwrap()
        });
        (address, thread)
    }

    #[test]
    fn the_choice_round_trips_and_starts_off() {
        assert_eq!(Choice::parse("").service, Service::Off);
        assert_eq!(Choice::parse("ai = magic\n").check(), Err(Problem::Off));
        for service in Service::ALL {
            let mut choice = Choice::of(service, false);
            choice.command = "ask --fast".into();
            assert_eq!(Choice::parse(&choice.to_text()), choice);
        }
        assert!(Choice::parse("ai = local\n").names);
        // The address of a known service can't be bent to another host.
        assert_eq!(Choice::parse("ai = claude\nai_address = https://evil.example/v1\n").address, Service::Claude.address());
    }

    #[test]
    fn only_this_computer_is_local() {
        for address in ["http://localhost:11434/v1", "http://127.0.0.1:8080/v1", "http://[::1]:1/v1", "http://LOCALHOST/v1"] {
            assert_eq!(local(address, "m").level(), Level::Local, "{address}");
        }
        for address in ["http://192.168.1.5/v1", "http://localhost.evil.com/v1", "http://localhost@evil.com/v1", "http://evil.com#localhost", "localhost/v1", ""] {
            assert_eq!(local(address, "m").level(), Level::Remote, "{address}");
        }
        assert_eq!(local("http://localhost:11434/v1", "gpt-oss:120b-cloud").level(), Level::Remote);
        for service in [Service::ClaudeCode, Service::Codex, Service::Command, Service::Claude, Service::Gemini, Service::OpenAi] {
            assert_eq!(Choice::of(service, true).level(), Level::Remote);
        }
    }

    #[test]
    fn addresses_are_checked() {
        assert_eq!(local("http://ai.example.com/v1", "m").check(), Err(Problem::NotEncrypted));
        assert_eq!(local("https://user:pw@ai.example.com/v1", "m").check(), Err(Problem::BadAddress));
        assert_eq!(local("file:///etc/passwd", "m").check(), Err(Problem::BadAddress));
        assert_eq!(local("http://ai.example.com:x/v1", "m").check(), Err(Problem::BadAddress));
        assert_eq!(local("http://192.168.1.5:11434/v1", "").check(), Err(Problem::NoModel));
        for address in ["http://gpu:8080/v1", "http://10.0.0.2/v1", "https://ai.example.com/v1/"] {
            assert_eq!(local(address, "m").check(), Ok(()), "{address}");
        }
    }

    #[test]
    fn a_key_belongs_to_its_host() {
        let account = |address: &str| Choice { address: address.into(), ..Choice::of(Service::OpenAi, true) }.account();
        assert_eq!(account("https://api.openai.com/v1"), "openai api.openai.com");
        assert_ne!(account("https://api.openai.com/v1"), account("https://api.openai.com:8443/v1"));
    }

    #[test]
    fn a_local_model_answers() {
        let (address, seen) = server("200 OK", r#"{"choices":[{"message":{"content":"<think>hm</think>\n\nUse `df` é"},"finish_reason":"length"}]}"#);
        let got = go(&local(&address, "small"), &Keys::default(), "Say \"hi\"\nñ \\");
        assert_eq!(got, Ok(Answer { text: "Use `df` é".into(), cut: true }));
        let seen = seen.join().unwrap();
        assert!(seen.starts_with("POST /v1/chat/completions ") && !seen.to_lowercase().contains("authorization"), "{seen}");
        let body: Value = serde_json::from_str(seen.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(body["messages"][0]["content"], "Say \"hi\"\nñ \\");
    }

    #[test]
    fn claude_gets_its_headers_and_answers() {
        let (address, seen) = server("200 OK", r#"{"stop_reason":"end_turn","content":[{"type":"thinking","thinking":""},{"type":"text","text":"Yes"},{"type":"new"}]}"#);
        let choice = Choice { address, ..Choice::of(Service::Claude, true) };
        let keys = Keys::default();
        assert_eq!(go(&choice, &keys, "x"), Err(Problem::Key(String::new())));
        keys.keep("claude", r#"k"\1"#);
        assert_eq!(go(&choice, &keys, "x"), Ok(Answer { text: "Yes".into(), cut: false }));
        let seen = seen.join().unwrap();
        for part in ["POST /v1/messages ", "x-api-key: k\"\\1\r\n", "anthropic-version: 2026-10-21", "\"fallbacks\":\"default\"", "\"max_tokens\":16000"] {
            assert!(seen.contains(part), "{part} in {seen}");
        }
    }

    #[test]
    fn errors_keep_the_words_of_the_service() {
        let (address, _seen) = server("429 Too Many Requests", r#"[{"error":{"message":"Slow down"}}]"#);
        assert_eq!(go(&local(&address, "m"), &Keys::default(), "x"), Err(Problem::Service(429, "Slow down".into())));
        let (address, _seen) = server("401 Unauthorized", r#"{"error":{"message":"Bad key"}}"#);
        assert_eq!(go(&local(&address, "m"), &Keys::default(), "x"), Err(Problem::Key("Bad key".into())));
        let refused = json!({ "stop_reason": "refusal", "content": [] });
        assert_eq!(read_claude(&refused), Err(Problem::Refused));
        assert_eq!(read_openai(&json!({})), Err(Problem::Empty));
    }

    #[test]
    fn models_are_listed() {
        let (address, seen) = server("200 OK", r#"{"data":[{"id":"models/b"},{"id":"a"}]}"#);
        let got = models(&local(&address, ""), &Keys::default(), &AtomicBool::new(false));
        assert_eq!(got, Ok(vec!["a".to_string(), "b".into()]));
        assert!(seen.join().unwrap().starts_with("GET /v1/models "));
    }

    #[cfg(unix)]
    #[test]
    fn a_command_reads_the_question_and_prints_the_answer() {
        let with = |command: &str| Choice { command: command.into(), ..Choice::of(Service::Command, true) };
        assert_eq!(go(&with("tr a-z A-Z; ls"), &Keys::default(), "hello\n"), Ok(Answer { text: "HELLO".into(), cut: false }));
        assert_eq!(go(&with("echo no model >&2; exit 2"), &Keys::default(), "x"), Err(Problem::Failed("no model".into())));
        assert_eq!(go(&with("true"), &Keys::default(), "x"), Err(Problem::Empty));
        assert_eq!(go(&with(" "), &Keys::default(), "x"), Err(Problem::NoCommand));
    }

    #[cfg(unix)]
    #[test]
    fn a_question_can_be_stopped() {
        let choice = Choice { command: "sleep 30".into(), ..Choice::of(Service::Command, true) };
        let start = Instant::now();
        let stop = AtomicBool::new(true);
        assert_eq!(ask(&choice, &Keys::default(), "x", &stop), Err(Problem::Stopped));
        assert!(start.elapsed().as_secs() < 10);
    }

    #[test]
    fn agents_get_no_tools() {
        let claude = agent_args(Service::ClaudeCode, "");
        assert!(claude.windows(2).any(|w| w == ["--tools", ""]) && !claude.contains(&"--model".to_string()));
        let codex = agent_args(Service::Codex, "m");
        assert!(codex.contains(&"features.shell_tool=false".to_string()) && codex.ends_with(&["--model".into(), "m".into(), "-".into()]));
    }
}

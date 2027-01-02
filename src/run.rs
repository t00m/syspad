//! Runs a shell command and keeps what it printed as a note.

use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use chrono::NaiveDateTime;

use crate::import::{code_span, escape_heading, longest_run};

/// What a command printed, and how it ended.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ran {
    pub stdout: String,
    pub stderr: String,
    /// None when a signal ended it.
    pub code: Option<i32>,
    /// The user stopped it.
    pub stopped: bool,
}

/// Most bytes kept of each stream, so a chatty command can't fill the memory.
pub const KEEP: usize = 1024 * 1024;

/// Bytes a stream gave so far, and whether some were dropped.
#[derive(Default)]
struct Stream {
    bytes: Vec<u8>,
    cut: bool,
}

impl Stream {
    fn text(&self) -> String {
        let mut text = strip_ansi(&String::from_utf8_lossy(&self.bytes));
        if self.cut {
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str("[syspad: output cut at 1 MB]\n");
        }
        text
    }
}

/// Windows process flag: start without a console window.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A command running in the background. Its output can be read while it runs.
pub struct Job {
    child: Child,
    streams: [Arc<Mutex<Stream>>; 2],
    readers: Vec<JoinHandle<()>>,
    code: Option<Option<i32>>,
    stopped: bool,
}

impl Job {
    /// Starts the command in the shell of the system, with no input, in `dir` if given.
    /// `woke` is called each time new output arrives.
    pub fn start(command: &str, dir: Option<&Path>, woke: impl Fn() + Send + Sync + 'static) -> io::Result<Job> {
        let mut shell = shell(command);
        // There is no terminal: no pager, no colors, no prompts.
        shell.env("TERM", "dumb").env("NO_COLOR", "1").env("PAGER", "cat").env("GIT_PAGER", "cat");
        shell.env("SYSTEMD_PAGER", "").env("SYSTEMD_COLORS", "0");
        if let Some(dir) = dir {
            shell.current_dir(dir);
        }
        Job::spawn(shell, woke)
    }

    /// Starts a program with no input and no console window, its output read in the background.
    /// `woke` is called each time new output arrives.
    pub fn spawn(command: Command, woke: impl Fn() + Send + Sync + 'static) -> io::Result<Job> {
        Job::feed(command, None, woke)
    }

    /// Like `spawn`, with this text as the input of the program.
    pub fn feed(mut command: Command, input: Option<String>, woke: impl Fn() + Send + Sync + 'static) -> io::Result<Job> {
        command.stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            // Its own process group, so Stop also ends what the command started.
            command.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // syspad has no console of its own; this keeps the program from opening one.
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn()?;
        if let (Some(mut pipe), Some(input)) = (child.stdin.take(), input) {
            // In a thread: a program can print before it has read everything.
            std::thread::spawn(move || _ = pipe.write_all(input.as_bytes()));
        }
        let streams = [Arc::new(Mutex::new(Stream::default())), Arc::new(Mutex::new(Stream::default()))];
        let woke = Arc::new(woke);
        let pipes: [Option<Box<dyn Read + Send>>; 2] =
            [child.stdout.take().map(|p| Box::new(p) as _), child.stderr.take().map(|p| Box::new(p) as _)];
        let readers = pipes
            .into_iter()
            .zip(streams.iter().cloned())
            .filter_map(|(pipe, stream)| {
                let mut pipe = pipe?;
                let woke = woke.clone();
                Some(std::thread::spawn(move || {
                    let mut buf = [0u8; 8192];
                    while let Ok(n) = pipe.read(&mut buf) {
                        if n == 0 {
                            break;
                        }
                        let mut s = stream.lock().unwrap_or_else(|e| e.into_inner());
                        let room = KEEP.saturating_sub(s.bytes.len());
                        s.bytes.extend_from_slice(&buf[..n.min(room)]);
                        s.cut |= n > room;
                        drop(s);
                        woke();
                    }
                    woke();
                }))
            })
            .collect();
        Ok(Job { child, streams, readers, code: None, stopped: false })
    }

    /// Standard output and standard error so far.
    pub fn output(&self) -> (String, String) {
        let text = |s: &Arc<Mutex<Stream>>| s.lock().unwrap_or_else(|e| e.into_inner()).text();
        (text(&self.streams[0]), text(&self.streams[1]))
    }

    /// The result once the command ended and its output is all read; None while it runs.
    pub fn poll(&mut self) -> Option<Ran> {
        if self.code.is_none()
            && let Ok(Some(status)) = self.child.try_wait()
        {
            self.code = Some(status.code());
        }
        // Programs the command left behind can still write; the result waits for them.
        let code = self.code?;
        if !self.readers.iter().all(|r| r.is_finished()) {
            return None;
        }
        let (stdout, stderr) = self.output();
        Some(Ran { stdout, stderr, code, stopped: self.stopped })
    }

    /// Ends the command and everything it started.
    pub fn stop(&mut self) {
        self.stopped = true;
        let pid = self.child.id().to_string();
        #[cfg(unix)]
        let _ = Command::new("kill").args(["-KILL", "--", &format!("-{pid}")]).stderr(Stdio::null()).status();
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let mut kill = Command::new("taskkill");
            kill.args(["/T", "/F", "/PID", &pid]).creation_flags(CREATE_NO_WINDOW).stdout(Stdio::null()).stderr(Stdio::null());
            let _ = kill.status();
        }
        let _ = self.child.kill();
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        if self.code.is_none() && matches!(self.child.try_wait(), Ok(None)) {
            self.stop();
        }
        let _ = self.child.try_wait();
    }
}

/// The text without terminal escape codes, such as colors.
pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.next() {
            // CSI: parameters, then one final letter.
            Some('[') => {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            // OSC, such as a window title: ends with BEL or ESC \\.
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\u{7}' || (c == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Runs the command in the shell of the system, with no input, and waits for it.
pub fn execute(command: &str) -> io::Result<Ran> {
    let mut job = Job::start(command, None, || {})?;
    loop {
        if let Some(ran) = job.poll() {
            return Ok(ran);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[cfg(not(windows))]
pub(crate) fn shell(command: &str) -> Command {
    let mut c = Command::new("sh");
    c.arg("-c").arg(command);
    c
}

#[cfg(windows)]
pub(crate) fn shell(command: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new("cmd");
    c.arg("/C").raw_arg(command);
    c
}

/// How the command ended, in words.
pub fn ending(ran: &Ran) -> String {
    match ran.code {
        _ if ran.stopped => "stopped".into(),
        Some(code) => format!("exit code {code}"),
        None => "ended by a signal".into(),
    }
}

/// The note: the command as heading, where and when it ran, then its output.
pub fn note_text(command: &str, host: &str, now: NaiveDateTime, ran: &Ran) -> String {
    let title = command.lines().next().unwrap_or_default().trim();
    format!("# {}\n{}", escape_heading(title), output_text(command, host, now, ran))
}

/// Like `note_text`, with a title of its own and from a template, if they are given.
pub fn note_from(command: &str, vars: &crate::templates::Vars, now: NaiveDateTime, ran: &Ran, title: Option<&str>, template: Option<&str>) -> String {
    let output = output_text(command, &vars.host, now, ran);
    match (title, template) {
        (_, Some(template)) => crate::templates::with_input(template, vars, title, &output),
        (Some(title), None) => format!("{}\n{output}", heading(title)),
        (None, None) => note_text(command, &vars.host, now, ran),
    }
}

/// Where and when the command ran and how it ended, then its output: what the editor inserts.
pub fn output_text(command: &str, host: &str, now: NaiveDateTime, ran: &Ran) -> String {
    let place = if host.is_empty() { String::new() } else { format!(" on {}", code_span(host)) };
    let mut out = format!("Ran{place} at {}, {}.\n\n", now.format("%Y-%m-%d %H:%M:%S"), ending(ran));
    out.push_str(&block("console", &format!("$ {command}\n{}", ran.stdout)));
    if !ran.stderr.trim().is_empty() {
        out.push_str("\nStandard error:\n\n");
        out.push_str(&block("", &ran.stderr));
    }
    out
}

/// A note of text read from standard input: the title as heading, where and when, then the text.
pub fn captured_text(title: &str, host: &str, now: NaiveDateTime, text: &str) -> String {
    format!("{}\n{}", heading(title), captured_block(host, now, text))
}

/// A title as a level-1 heading.
pub fn heading(title: &str) -> String {
    format!("# {}", escape_heading(title.lines().next().unwrap_or_default().trim()))
}

/// Text from elsewhere in a code block, after a line that says where and when it came.
pub fn captured_block(host: &str, now: NaiveDateTime, text: &str) -> String {
    let place = if host.is_empty() { String::new() } else { format!(" on {}", code_span(host)) };
    format!("Captured{place} at {}.\n\n{}", now.format("%Y-%m-%d %H:%M:%S"), block("", text))
}

/// A fenced code block that the text can't close.
fn block(lang: &str, text: &str) -> String {
    let fence = "`".repeat(longest_run(text).max(2) + 1);
    let end = if text.ends_with('\n') { "" } else { "\n" };
    format!("{fence}{lang}\n{text}{end}{fence}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap().and_hms_opt(22, 15, 3).unwrap()
    }

    #[test]
    fn note_has_command_place_and_output() {
        let ran = Ran { stdout: "Filesystem Size\n/dev/sda1 20G\n".into(), code: Some(0), ..Ran::default() };
        let want = "# df -h\nRan on `web01` at 2026-12-08 22:15:03, exit code 0.\n\n```console\n$ df -h\nFilesystem Size\n/dev/sda1 20G\n```\n";
        assert_eq!(note_text("df -h", "web01", now(), &ran), want);
    }

    #[test]
    fn errors_and_signals_are_kept() {
        let ran = Ran { stdout: "x".into(), stderr: "boom\n".into(), ..Ran::default() };
        let text = note_text("a\nb", "", now(), &ran);
        assert!(text.starts_with("# a\nRan at 2026-12-08 22:15:03, ended by a signal.\n"), "{text}");
        assert!(text.contains("$ a\nb\nx\n```\n"), "{text}");
        assert!(text.ends_with("\nStandard error:\n\n```\nboom\n```\n"), "{text}");
    }

    #[test]
    fn output_with_fences_cannot_close_the_block() {
        let ran = Ran { stdout: "```\n".into(), ..Ran::default() };
        assert!(note_text("cat x.md", "h", now(), &ran).contains("````console\n$ cat x.md\n```\n````\n"));
    }

    #[cfg(not(windows))]
    #[test]
    fn execute_runs_in_the_shell() {
        let ran = execute("echo out; echo err >&2; exit 3").unwrap();
        assert_eq!(ran, Ran { stdout: "out\n".into(), stderr: "err\n".into(), code: Some(3), stopped: false });
    }

    #[cfg(unix)]
    fn wait(job: &mut Job) -> Ran {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some(ran) = job.poll() {
                return ran;
            }
            assert!(std::time::Instant::now() < end, "the job did not end");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    #[cfg(unix)]
    #[test]
    fn job_runs_in_the_background() {
        let tmp = tempfile::tempdir().unwrap();
        let mut job = Job::start("pwd; echo $TERM; printf '\\033[31mred\\033[0m\\n'; echo e >&2; exit 4", Some(tmp.path()), || {}).unwrap();
        let ran = wait(&mut job);
        let dir = tmp.path().canonicalize().unwrap();
        assert_eq!(ran.stdout, format!("{}\ndumb\nred\n", dir.display()));
        assert_eq!((ran.stderr.as_str(), ran.code, ran.stopped), ("e\n", Some(4), false));
    }

    #[cfg(unix)]
    #[test]
    fn stop_ends_the_command_and_its_children() {
        let mut job = Job::start("echo started; sleep 30 & sleep 30; echo never", None, || {}).unwrap();
        let start = std::time::Instant::now();
        while !job.output().0.contains("started") {
            assert!(start.elapsed().as_secs() < 5);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(job.poll().is_none());
        job.stop();
        let ran = wait(&mut job);
        assert!(start.elapsed().as_secs() < 5);
        assert_eq!(ran.stdout, "started\n");
        assert!(ran.stopped);
        assert_eq!(ending(&ran), "stopped");
    }

    #[cfg(unix)]
    #[test]
    fn huge_output_is_cut() {
        let mut job = Job::start("head -c 3000000 /dev/zero | tr '\\0' x", None, || {}).unwrap();
        let ran = wait(&mut job);
        assert_eq!(ran.code, Some(0));
        assert!(ran.stdout.starts_with("xxx"));
        assert!(ran.stdout.ends_with("x\n[syspad: output cut at 1 MB]\n"));
        assert_eq!(ran.stdout.len(), KEEP + 1 + "[syspad: output cut at 1 MB]\n".len());
    }

    #[cfg(unix)]
    #[test]
    fn spawn_runs_a_program_without_a_shell() {
        let mut c = Command::new("printf");
        c.arg("%s|").arg("a b").arg("$HOME");
        let ran = wait(&mut Job::spawn(c, || {}).unwrap());
        assert_eq!((ran.stdout.as_str(), ran.code), ("a b|$HOME|", Some(0)));
    }

    #[cfg(unix)]
    #[test]
    fn feed_gives_the_program_its_input() {
        let text = "é\n".repeat(200_000);
        let ran = wait(&mut Job::feed(Command::new("cat"), Some(text.clone()), || {}).unwrap());
        assert!(ran.stdout == text && ran.code == Some(0));
    }

    #[test]
    fn spawn_of_a_missing_program_is_not_found() {
        let err = Job::spawn(Command::new("syspad-no-such-program"), || {}).err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn ansi_codes_are_removed() {
        assert_eq!(strip_ansi("\u{1b}[1;32mok\u{1b}[0m \u{1b}]0;title\u{7}done \u{1b}]8;;x\u{1b}\\link"), "ok done link");
        assert_eq!(strip_ansi("plain ñ"), "plain ñ");
    }
}

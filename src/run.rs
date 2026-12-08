//! Runs a shell command and keeps what it printed as a note.

use std::io;
use std::process::{Command, Stdio};

use chrono::NaiveDateTime;

use crate::import::{code_span, escape_heading, longest_run};

/// What a command printed, and how it ended.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ran {
    pub stdout: String,
    pub stderr: String,
    /// None when a signal ended it.
    pub code: Option<i32>,
}

/// Runs the command in the shell of the system, with no input, and waits for it.
pub fn execute(command: &str) -> io::Result<Ran> {
    let mut shell = shell(command);
    shell.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let out = shell.output()?;
    Ok(Ran {
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        code: out.status.code(),
    })
}

#[cfg(not(windows))]
fn shell(command: &str) -> Command {
    let mut c = Command::new("sh");
    c.arg("-c").arg(command);
    c
}

#[cfg(windows)]
fn shell(command: &str) -> Command {
    use std::os::windows::process::CommandExt;
    // syspad has no console of its own; this keeps cmd from opening one.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut c = Command::new("cmd");
    c.arg("/C").raw_arg(command).creation_flags(CREATE_NO_WINDOW);
    c
}

/// How the command ended, in words.
pub fn ending(code: Option<i32>) -> String {
    match code {
        Some(code) => format!("exit code {code}"),
        None => "ended by a signal".into(),
    }
}

/// The note: the command as heading, where and when it ran, then its output.
pub fn note_text(command: &str, host: &str, now: NaiveDateTime, ran: &Ran) -> String {
    let title = command.lines().next().unwrap_or_default().trim();
    let mut out = format!("# {}\n", escape_heading(title));
    let place = if host.is_empty() { String::new() } else { format!(" on {}", code_span(host)) };
    out.push_str(&format!("Ran{place} at {}, {}.\n\n", now.format("%Y-%m-%d %H:%M:%S"), ending(ran.code)));
    out.push_str(&block("console", &format!("$ {command}\n{}", ran.stdout)));
    if !ran.stderr.trim().is_empty() {
        out.push_str("\nStandard error:\n\n");
        out.push_str(&block("", &ran.stderr));
    }
    out
}

/// A note of text read from standard input: the title as heading, where and when, then the text.
pub fn captured_text(title: &str, host: &str, now: NaiveDateTime, text: &str) -> String {
    let place = if host.is_empty() { String::new() } else { format!(" on {}", code_span(host)) };
    let heading = escape_heading(title.lines().next().unwrap_or_default().trim());
    format!("# {heading}\nCaptured{place} at {}.\n\n{}", now.format("%Y-%m-%d %H:%M:%S"), block("", text))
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
        let ran = Ran { stdout: "Filesystem Size\n/dev/sda1 20G\n".into(), stderr: String::new(), code: Some(0) };
        let want = "# df -h\nRan on `web01` at 2026-12-08 22:15:03, exit code 0.\n\n```console\n$ df -h\nFilesystem Size\n/dev/sda1 20G\n```\n";
        assert_eq!(note_text("df -h", "web01", now(), &ran), want);
    }

    #[test]
    fn errors_and_signals_are_kept() {
        let ran = Ran { stdout: "x".into(), stderr: "boom\n".into(), code: None };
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
        assert_eq!(ran, Ran { stdout: "out\n".into(), stderr: "err\n".into(), code: Some(3) });
    }
}

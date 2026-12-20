//! Why a git sync failed and how to fix it: a report built from git's error, the failed commands
//! and a read-only look at the repository. No git runs here.

use std::time::Duration;

use crate::git::{GitError, Upstream};

/// One git command that failed, with all it printed. A timeout has no exit code.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ran {
    pub args: Vec<String>,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Ran {
    /// The command line as the user would type it.
    pub fn command(&self) -> String {
        format!("git {}", self.args.join(" "))
    }

    /// The git command: the first argument that is not an option.
    fn name(&self) -> &str {
        self.args.iter().find(|a| !a.starts_with('-')).map(String::as_str).unwrap_or("")
    }
}

/// What a read-only look at the repository found after a failure.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// "rebase", "merge" or "cherry-pick" when one is unfinished.
    pub busy: Option<&'static str>,
    /// HEAD points to a branch; false when it is detached.
    pub on_branch: bool,
    pub branch: String,
    pub upstream: Option<Upstream>,
    /// Tracked files with changes not committed.
    pub changed: Vec<String>,
    /// Stash entries left by an autostash, such as "stash@{0}: autostash".
    pub autostash: Vec<String>,
    /// An unfinished rebase holds an autostash of its own.
    pub pending_autostash: bool,
    /// A lock file of git and how old it is.
    pub lock: Option<(String, Duration)>,
    pub git_version: String,
    /// What the check before the pull found, such as "Before the pull: rewrites a.xlsx; locked: none".
    pub check: Option<String>,
}

/// The kinds of problem syspad tells apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    LeftoverState,
    AbortFailed,
    ConflictFile,
    Auth,
    Network,
    Certificate,
    PushRejected,
    DetachedHead,
    Identity,
    Lock,
    Timeout,
    NoUpstream,
    FileOpen,
    Unknown,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::LeftoverState => "leftover-state",
            Kind::AbortFailed => "abort-failed",
            Kind::ConflictFile => "conflict-file",
            Kind::Auth => "auth",
            Kind::Network => "network",
            Kind::Certificate => "certificate",
            Kind::PushRejected => "push-rejected",
            Kind::DetachedHead => "detached-head",
            Kind::Identity => "identity",
            Kind::Lock => "lock",
            Kind::Timeout => "timeout",
            Kind::NoUpstream => "no-upstream",
            Kind::FileOpen => "file-open",
            Kind::Unknown => "unknown",
        }
    }

    /// True when only the user can fix it, so retrying on the timer is useless.
    pub fn needs_user(self) -> bool {
        matches!(self, Kind::LeftoverState | Kind::AbortFailed | Kind::ConflictFile | Kind::DetachedHead | Kind::Identity | Kind::Lock)
    }
}

/// A fix syspad can run for the user after a confirmation.
#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// `git <state> --quit`.
    Quit(&'static str),
    /// Deletes this lock file.
    RemoveLock(String),
    /// `git config user.name` and `user.email` for this repository.
    SetIdentity,
}

/// What went wrong, why, and how to fix it.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub kind: Kind,
    pub title: String,
    pub why: String,
    pub steps: Vec<String>,
    /// Files the problem is about.
    pub files: Vec<String>,
    pub runs: Vec<Ran>,
    pub state: State,
    pub fixes: Vec<Fix>,
    /// When it happened, and in which notes folder.
    pub at: Option<chrono::NaiveDateTime>,
    pub notes_dir: std::path::PathBuf,
    /// The error the report is about, so the window can build its texts again in its own language.
    pub error: Option<GitError>,
}

const AUTH: &[&str] = &[
    "authentication failed",
    "could not read username",
    "could not read password",
    "permission denied (publickey",
    "access denied",
    "returned error: 401",
    "returned error: 403",
    "terminal prompts disabled",
    "host key verification failed",
];
const NETWORK: &[&str] =
    &["could not resolve host", "connection timed out", "connection refused", "failed to connect", "network is unreachable", "no route to host"];
const CERTIFICATE: &[&str] = &[
    "ssl certificate problem",
    "unable to get local issuer certificate",
    "self signed certificate",
    "self-signed certificate",
    "server certificate verification failed",
    "certificate verify failed",
];
const REJECTED: &[&str] = &["[rejected]", "[remote rejected]", "non-fast-forward", "fetch first", "protected branch", "pre-receive hook declined"];
const PROTECTED: &[&str] = &["protected branch", "pre-receive hook declined", "not allowed to push"];
const IDENTITY: &[&str] = &["please tell me who you are", "author identity unknown", "unable to auto-detect email address", "empty ident name"];
const LOCK: &[&str] = &["index.lock", ".lock': file exists"];
/// What git prints when it can't write a file during an abort.
const UNWRITABLE: &[&str] = &["unable to unlink", "permission denied", "invalid argument", "device or resource busy"];

/// Builds the report for a git error, the commands that failed and the state of the repository.
pub fn classify(error: &GitError, runs: &[Ran], state: &State, windows: bool) -> Report {
    let mut r = Report {
        kind: Kind::Unknown,
        title: String::new(),
        why: String::new(),
        steps: Vec::new(),
        files: Vec::new(),
        runs: runs.to_vec(),
        state: state.clone(),
        fixes: Vec::new(),
        at: None,
        notes_dir: Default::default(),
        error: Some(error.clone()),
    };
    let output: String = runs.iter().map(|r| format!("{}\n{}\n", r.stderr, r.stdout)).collect();
    let text = output.to_lowercase();
    let has = |list: &[&str]| list.iter().any(|p| text.contains(p));
    let url = state.upstream.as_ref().map(|u| u.url.clone()).unwrap_or_default();
    if let GitError::Busy(busy) = error {
        leftover(&mut r, busy);
    } else if *error == GitError::Detached {
        r.kind = Kind::DetachedHead;
        r.title = crate::tr!("problem-detached-title");
        r.why = crate::tr!("problem-detached-why");
        back_up(&mut r);
        r.steps.push(crate::tr!("problem-detached-step-1"));
        r.steps.push(crate::tr!("problem-detached-step-2"));
        r.steps.push(crate::tr!("problem-detached-step-3"));
        r.steps.push(crate::tr!("problem-retry"));
    } else if let GitError::Open(open) = error {
        r.kind = Kind::FileOpen;
        r.title = error_text(error);
        r.why = crate::tr!("problem-open-why");
        for (file, _) in open {
            r.steps.push(crate::tr!("problem-open-close", file = file.clone()));
        }
        r.steps.push(crate::tr!("problem-sync-now"));
        for (file, owner) in open.iter().filter(|(_, o)| !o.is_empty()) {
            r.steps.push(crate::tr!("problem-open-owner", file = file.clone(), owner = owner.clone()));
        }
        r.files = open.iter().map(|(f, _)| f.clone()).collect();
    } else if let Some(abort) = runs.iter().find(|r| matches!(r.name(), "rebase" | "merge") && r.args.iter().any(|a| a == "--abort")) {
        abort_failed(&mut r, abort, windows);
    } else if let GitError::Stopped(files) = error {
        r.kind = Kind::ConflictFile;
        r.title = crate::tr!("problem-conflict-title", files = files.join(", "));
        r.why = crate::tr!("problem-conflict-why");
        r.steps.push(crate::tr!("problem-conflict-step-pull"));
        for f in files {
            r.steps.push(crate::tr!("problem-conflict-step-file", file = f.clone()));
        }
        r.steps.push(crate::tr!("problem-conflict-step-both"));
        r.steps.push(crate::tr!("problem-conflict-step-finish"));
        r.files = files.clone();
    } else if let GitError::NoUpstream(branch) = error {
        r.kind = Kind::NoUpstream;
        r.title = error_text(error);
        r.why = crate::tr!("problem-upstream-why", branch = branch.clone());
        r.steps.push(crate::tr!("problem-upstream-step-connect"));
        r.steps.push(crate::tr!("problem-upstream-step-push", branch = branch.clone()));
        r.steps.push(crate::tr!("problem-retry"));
    } else if let GitError::TimedOut(cmd) = error {
        r.kind = Kind::Timeout;
        r.title = error_text(error);
        r.why = crate::tr!("problem-timeout-why", cmd = cmd.clone());
        r.steps = vec![crate::tr!("problem-online"), crate::tr!("problem-timeout-step-raise"), crate::tr!("problem-retry")];
    } else if has(AUTH) {
        r.kind = Kind::Auth;
        r.title = crate::tr!("problem-auth-title");
        r.why = crate::tr!("problem-auth-why");
        r.steps = vec![
            crate::tr!("problem-auth-step-fetch"),
            crate::tr!("problem-auth-step-https"),
            crate::tr!("problem-auth-step-ssh", host = host(&output, &url)),
            crate::tr!("problem-auth-step-access"),
            crate::tr!("problem-retry"),
        ];
    } else if has(CERTIFICATE) {
        r.kind = Kind::Certificate;
        r.title = crate::tr!("problem-cert-title");
        r.why = crate::tr!("problem-cert-why");
        if windows {
            r.steps.push(crate::tr!("problem-cert-step-schannel"));
        }
        r.steps.push(crate::tr!("problem-cert-step-cainfo"));
        r.steps.push(crate::tr!("problem-cert-step-verify"));
        r.steps.push(crate::tr!("problem-retry"));
    } else if has(NETWORK) {
        let host = host(&output, &url);
        r.kind = Kind::Network;
        r.title = crate::tr!("problem-network-title", host = host.clone());
        r.why = crate::tr!("problem-network-why", host = host.clone());
        r.steps = vec![crate::tr!("problem-online"), crate::tr!("problem-network-step-ls", url = url.clone()), crate::tr!("problem-network-step-next")];
    } else if has(REJECTED) {
        r.kind = Kind::PushRejected;
        r.title = crate::tr!("problem-rejected-title");
        if has(PROTECTED) {
            r.why = crate::tr!("problem-protected-why", branch = state.branch.clone());
            r.steps = vec![crate::tr!("problem-protected-step-ask", branch = state.branch.clone()), crate::tr!("problem-protected-step-retry")];
        } else {
            r.why = crate::tr!("problem-newer-why");
            r.steps = vec![crate::tr!("problem-newer-step")];
        }
    } else if has(IDENTITY) {
        r.kind = Kind::Identity;
        r.title = crate::tr!("problem-identity-title");
        r.why = crate::tr!("problem-identity-why");
        r.steps = vec![crate::tr!("problem-identity-step-name"), crate::tr!("problem-identity-step-email"), crate::tr!("problem-identity-step-save")];
        r.fixes.push(Fix::SetIdentity);
    } else if has(LOCK) {
        let file = lock_file(&output).unwrap_or_else(|| ".git/index.lock".into());
        r.kind = Kind::Lock;
        r.title = crate::tr!("problem-lock-title");
        r.why = crate::tr!("problem-lock-why", file = file.clone());
        r.steps = vec![crate::tr!("problem-lock-step-close"), crate::tr!("problem-lock-step-delete", file = file.clone()), crate::tr!("problem-retry")];
        r.fixes.push(Fix::RemoveLock(file.clone()));
        r.files = vec![file];
    } else {
        // A failure of syspad itself, such as a file it could not delete, has no git command.
        r.title = runs.last().map_or_else(|| error_text(error), |ran| crate::tr!("problem-unknown-title", cmd = ran.name().to_string()));
        r.why = crate::tr!("problem-unknown-why", error = error_text(error));
        r.steps = vec![crate::tr!("problem-unknown-step-read"), crate::tr!("problem-unknown-step-copy")];
    }
    if let Some(entry) = state.autostash.first() {
        let id = entry.split(':').next().unwrap_or("stash@{0}");
        add_sentence(&mut r.why, &crate::tr!("problem-stash-why"));
        r.steps.push(crate::tr!("problem-stash-step", id = id.to_string()));
    }
    r
}

/// The report of an unfinished rebase, merge or cherry-pick.
fn leftover(r: &mut Report, busy: &'static str) {
    let st = r.state.clone();
    let branch = if st.branch.is_empty() { crate::tr!("problem-your-branch") } else { st.branch.clone() };
    r.kind = Kind::LeftoverState;
    r.title = crate::tr!("problem-leftover-title", busy = busy);
    r.why = crate::tr!("problem-leftover-why", busy = busy);
    if st.on_branch {
        add_sentence(&mut r.why, &crate::tr!("problem-leftover-on-branch", branch = branch.clone(), busy = busy));
    } else {
        add_sentence(&mut r.why, &crate::tr!("problem-leftover-detached", busy = busy, branch = branch.clone()));
    }
    if !st.changed.is_empty() {
        add_sentence(&mut r.why, &crate::tr!("problem-leftover-changed", files = st.changed.join(", ")));
    }
    if st.pending_autostash {
        add_sentence(&mut r.why, &crate::tr!("problem-leftover-autostash", busy = busy));
    }
    back_up(r);
    if st.on_branch {
        r.fixes.push(Fix::Quit(busy));
        // --abort resets tracked files, so it is never offered here.
        r.steps.push(crate::tr!("problem-leftover-step-quit", busy = busy));
    } else {
        r.steps.push(crate::tr!("problem-leftover-step-compare", branch = branch.clone()));
        r.steps.push(crate::tr!("problem-leftover-step-finish", busy = busy));
        r.steps.push(crate::tr!("problem-leftover-step-drop", busy = busy, branch = branch.clone()));
    }
    if st.pending_autostash {
        r.steps.push(crate::tr!("problem-leftover-step-pop"));
    }
    r.steps.push(crate::tr!("problem-retry"));
}

/// The report when syspad's abort after a failed pull failed too.
fn abort_failed(r: &mut Report, abort: &Ran, windows: bool) {
    let busy = r.state.busy.unwrap_or(if abort.name() == "merge" { "merge" } else { "rebase" });
    let files: Vec<String> = abort
        .stderr
        .lines()
        .filter(|l| UNWRITABLE.iter().any(|p| l.to_lowercase().contains(p)))
        .filter_map(|l| l.split('\'').nth(1))
        .map(str::to_string)
        .collect();
    let named = if files.is_empty() { crate::tr!("problem-some-files") } else { files.join(", ") };
    r.kind = Kind::AbortFailed;
    r.title = crate::tr!("problem-abort-title", busy = busy);
    r.why = crate::tr!("problem-abort-why", busy = busy, files = named.clone());
    if windows {
        for f in &files {
            r.steps.push(crate::tr!("problem-abort-step-close", file = f.clone()));
        }
    } else {
        r.steps.push(crate::tr!("problem-abort-step-check", files = named.clone()));
    }
    if r.state.on_branch {
        r.steps.push(crate::tr!("problem-abort-step-quit", busy = busy));
    } else {
        r.steps.push(crate::tr!("problem-abort-step-abort", busy = busy));
    }
    r.steps.push(crate::tr!("problem-sync-now"));
    r.files = files;
}

/// Adds a sentence to a text, with a space between them.
fn add_sentence(text: &mut String, sentence: &str) {
    text.push(' ');
    text.push_str(sentence);
}

/// A git error in the language of this thread: English unless the window set one. git's own first line stays as git wrote it.
pub fn error_text(e: &GitError) -> String {
    match e {
        GitError::Missing => crate::tr!("git-missing"),
        GitError::NotRepo(dir) => crate::tr!("git-not-repo", path = dir.display().to_string()),
        GitError::InsideRepo { dir, top } => crate::tr!("git-inside", dir = dir.display().to_string(), top = top.display().to_string()),
        GitError::NoUpstream(branch) => crate::tr!("git-no-upstream", branch = branch.clone()),
        GitError::Busy(state) => crate::tr!("git-busy", state = state.to_string()),
        GitError::Stopped(files) => crate::tr!("git-stopped", files = files.join(", ")),
        GitError::Detached => crate::tr!("git-detached"),
        GitError::Open(files) => crate::tr!("git-open", n = files.len(), file = files.first().map(|f| f.0.clone()).unwrap_or_default()),
        GitError::TimedOut(cmd) => crate::tr!("git-timed-out", cmd = cmd.clone()),
        GitError::Failed(line) => line.clone(),
    }
}

/// First step when tracked files have changes: save a copy of each.
fn back_up(r: &mut Report) {
    if !r.state.changed.is_empty() {
        r.steps.push(crate::tr!("problem-backup-step", files = r.state.changed.join(", ")));
    }
}

/// The host git could not reach, from its output, else from the upstream address.
fn host(output: &str, url: &str) -> String {
    let lower = output.to_lowercase();
    for key in ["could not resolve host: ", "could not resolve hostname ", "connect to host ", "failed to connect to "] {
        if let Some(i) = lower.find(key) {
            let rest = &output[i + key.len()..];
            let end = rest.find(|c: char| c.is_whitespace() || matches!(c, ':' | '\'' | ',')).unwrap_or(rest.len());
            if end > 0 {
                return rest[..end].to_string();
            }
        }
    }
    host_of(url)
}

/// The host of a git address: https://host/..., ssh://user@host:port/... or user@host:path.
pub fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let rest = rest.rsplit_once('@').map_or(rest, |(_, r)| r);
    rest.split(['/', ':']).next().unwrap_or("").to_string()
}

/// The lock file named in git's output: the quoted path that ends in `.lock`.
fn lock_file(output: &str) -> Option<String> {
    output.split('\'').find(|part| part.ends_with(".lock")).map(str::to_string)
}

/// First words of each report in the copied text and in `sync.log`.
pub const REPORT_HEADER: &str = "syspad sync report";
/// Largest size of `sync.log`.
pub const LOG_CAP: u64 = 1 << 20;

/// The report as plain text, for the clipboard and `sync.log`.
pub fn details(r: &Report, version: &str, os: &str) -> String {
    use std::fmt::Write;
    let st = &r.state;
    let mut t = String::new();
    let at = r.at.map(|a| a.format("%Y-%m-%d %H:%M:%S").to_string()).unwrap_or_default();
    let _ = writeln!(t, "{REPORT_HEADER} {at}");
    let _ = writeln!(t, "Problem: {}\n{}\n\nWhy: {}\n\nHow to fix:", r.kind.name(), r.title, r.why);
    for (i, step) in r.steps.iter().enumerate() {
        let _ = writeln!(t, "{}. {step}", i + 1);
    }
    let _ = writeln!(t, "\nNotes folder: {}", r.notes_dir.display());
    let head = if st.on_branch { "" } else { " (HEAD detached)" };
    let _ = writeln!(t, "Branch: {}{head}", st.branch);
    if let Some(up) = &st.upstream {
        let _ = writeln!(t, "Upstream: {}/{} at {}", up.remote, up.branch, up.url);
    }
    if let Some(check) = &st.check {
        let _ = writeln!(t, "{check}");
    }
    if let Some(busy) = st.busy {
        let _ = writeln!(t, "Unfinished: {busy}");
    }
    if !st.changed.is_empty() {
        let _ = writeln!(t, "Changed files: {}", st.changed.join(", "));
    }
    for entry in &st.autostash {
        let _ = writeln!(t, "Stash: {entry}");
    }
    if let Some((file, age)) = &st.lock {
        let _ = writeln!(t, "Lock file: {file}, {} s old", age.as_secs());
    }
    let _ = writeln!(t, "{}\nsyspad {version} on {os}", st.git_version);
    for ran in &r.runs {
        let code = ran.code.map_or("none (stopped)".to_string(), |c| c.to_string());
        let _ = writeln!(t, "\n$ {}\nExit code: {code}", ran.command());
        for out in [&ran.stderr, &ran.stdout] {
            if !out.trim().is_empty() {
                let _ = writeln!(t, "{}", out.trim_end());
            }
        }
    }
    hide_credentials(&t)
}

/// Replaces the user name and password of every `scheme://user:password@` address with `***`.
pub fn hide_credentials(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("://") {
        let (head, tail) = rest.split_at(i + 3);
        out.push_str(head);
        // The authority ends at the first `/`, space or quote.
        let end = tail.find(|c: char| c == '/' || c.is_whitespace() || matches!(c, '\'' | '"')).unwrap_or(tail.len());
        match tail[..end].rfind('@') {
            Some(at) => {
                out.push_str(if tail[..at].contains(':') { "***:***" } else { "***" });
                out.push_str(&tail[at..end]);
            }
            None => out.push_str(&tail[..end]),
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// Adds a report to the log file; past `LOG_CAP` only the newest half is kept, cut between reports.
pub fn append_log(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(text.as_bytes())?;
    if !text.ends_with('\n') {
        file.write_all(b"\n")?;
    }
    drop(file);
    if std::fs::metadata(path)?.len() <= LOG_CAP {
        return Ok(());
    }
    let all = std::fs::read(path)?;
    // A report bigger than half the cap is kept whole.
    let newest = all.len().saturating_sub(text.len() + usize::from(!text.ends_with('\n')));
    let half = all.len() - (LOG_CAP / 2) as usize;
    let marker = format!("\n{REPORT_HEADER}");
    let start = all[half..].windows(marker.len()).position(|w| w == marker.as_bytes()).map_or(newest, |p| half + p + 1);
    std::fs::write(path, &all[start..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ran(args: &str, code: i32, stderr: &str) -> Ran {
        Ran { args: args.split(' ').map(str::to_string).collect(), code: Some(code), stdout: String::new(), stderr: stderr.into() }
    }

    fn state() -> State {
        let upstream = Upstream { remote: "origin".into(), branch: "main".into(), url: "https://gitlab.example.com/notes.git".into() };
        State { on_branch: true, branch: "main".into(), upstream: Some(upstream), git_version: "git version 2.47.1".into(), ..Default::default() }
    }

    /// The report for one failed command, as `run()` turns it into an error.
    fn report(args: &str, stderr: &str) -> Report {
        let r = ran(args, 128, stderr);
        let error = GitError::Failed(stderr.lines().next().unwrap_or("").to_string());
        classify(&error, &[r], &state(), false)
    }

    fn all_text(r: &Report) -> String {
        format!("{}\n{}\n{}", r.title, r.why, r.steps.join("\n"))
    }

    #[test]
    fn file_open_report() {
        let file = "resources/attachments/Tracker.xlsx";
        let error = GitError::Open(vec![(file.into(), "resources/attachments/~$Tracker.xlsx".into())]);
        assert_eq!(error.to_string(), format!("{file} is open in another program"));
        let r = classify(&error, &[], &state(), true);
        assert_eq!((r.kind, r.kind.name(), r.kind.needs_user()), (Kind::FileOpen, "file-open", false));
        assert_eq!(r.title, format!("{file} is open in another program"));
        assert_eq!(r.why, "A program that has the file open, such as Excel, Word or LibreOffice, locks it. git cannot change a locked file, so syspad did not start the pull.");
        assert_eq!(r.files, vec![file.to_string()]);
        assert_eq!(
            r.steps,
            vec![
                format!("Save and close {file} in the program that has it open."),
                "Click Sync now.".to_string(),
                format!("If {file} is not open anywhere, delete resources/attachments/~$Tracker.xlsx: a program left it behind when it stopped."),
            ]
        );
        assert!(r.fixes.is_empty());
        // Two files: one close step each, sorted.
        let two = GitError::Open(vec![("a.docx".into(), "~$a.docx".into()), ("b/plan.ods".into(), "b/.~lock.plan.ods#".into())]);
        assert_eq!(two.to_string(), "2 files are open in other programs");
        let r = classify(&two, &[], &state(), false);
        assert_eq!(r.title, "2 files are open in other programs");
        assert_eq!(r.files, vec!["a.docx".to_string(), "b/plan.ods".to_string()]);
        assert_eq!(r.steps.iter().filter(|s| s.starts_with("Save and close")).count(), 2);
        assert_eq!(r.steps[2], "Click Sync now.");
        assert!(r.steps[4].contains("delete b/.~lock.plan.ods#"), "{:?}", r.steps);
    }

    #[test]
    fn check_is_in_details() {
        let mut st = state();
        st.check = Some("Before the pull: rewrites a.xlsx, b.md; locked: none".into());
        let error = GitError::Failed("x".into());
        let r = classify(&error, &[ran("pull -q --rebase --autostash origin main", 128, "error: unable to unlink old 'a.xlsx': Invalid argument")], &st, true);
        let text = details(&r, "1.7.0", "windows");
        assert!(text.contains("\nBefore the pull: rewrites a.xlsx, b.md; locked: none\n"), "{text}");
        assert!(!details(&report("pull", "x"), "1.7.0", "linux").contains("Before the pull"));
    }

    #[test]
    fn unknown_error_keeps_output() {
        let r = report("pull -q --rebase --autostash origin main", "fatal: something new went wrong\nmore detail");
        assert_eq!(r.kind, Kind::Unknown);
        assert_eq!(r.title, "git pull failed");
        assert_eq!(r.runs[0].stderr, "fatal: something new went wrong\nmore detail");
        assert!(all_text(&r).contains("Copy details"), "{}", all_text(&r));
    }

    #[test]
    fn auth_failure_is_classified() {
        for stderr in [
            "remote: HTTP Basic: Access denied\nfatal: Authentication failed for 'https://gitlab.example.com/notes.git/'",
            "fatal: could not read Username for 'https://gitlab.example.com': terminal prompts disabled",
            "git@gitlab.example.com: Permission denied (publickey).\nfatal: Could not read from remote repository.",
            "fatal: unable to access 'https://gitlab.example.com/notes.git/': The requested URL returned error: 403",
        ] {
            let r = report("pull -q --rebase --autostash origin main", stderr);
            assert_eq!(r.kind, Kind::Auth, "{stderr}");
            assert_eq!(r.title, "The server refused your login");
        }
    }

    #[test]
    fn network_failure_is_classified() {
        let r = report("pull -q --rebase --autostash origin main", "fatal: unable to access 'https://gitlab.example.com/notes.git/': Could not resolve host: gitlab.example.com");
        assert_eq!(r.kind, Kind::Network);
        assert_eq!(r.title, "Can't reach gitlab.example.com");
        let r = report("push -q origin HEAD:main", "ssh: connect to host gitlab.example.com port 22: Connection timed out\nfatal: Could not read from remote repository.");
        assert_eq!(r.kind, Kind::Network);
        assert_eq!(r.title, "Can't reach gitlab.example.com");
    }

    #[test]
    fn certificate_failure_is_classified() {
        let r = report("pull -q --rebase --autostash origin main", "fatal: unable to access 'https://gitlab.example.com/notes.git/': SSL certificate problem: unable to get local issuer certificate");
        assert_eq!(r.kind, Kind::Certificate);
        assert_eq!(r.title, "The server certificate is not trusted");
        assert!(all_text(&r).contains("http.sslCAInfo"), "{}", all_text(&r));
        let w = classify(&GitError::Failed("x".into()), &r.runs, &state(), true);
        assert!(all_text(&w).contains("http.sslBackend schannel"), "{}", all_text(&w));
    }

    #[test]
    fn rejected_push_is_classified() {
        let r = report(
            "push -q origin HEAD:main",
            "To gitlab.example.com:notes.git\n ! [rejected]        HEAD -> main (fetch first)\nerror: failed to push some refs to 'gitlab.example.com:notes.git'",
        );
        assert_eq!(r.kind, Kind::PushRejected);
        assert!(r.why.contains("newer commits"), "{}", r.why);
    }

    #[test]
    fn protected_branch_is_classified() {
        let r = report(
            "push -q origin HEAD:main",
            "remote: GitLab: You are not allowed to push code to protected branches on this project.\n ! [remote rejected] HEAD -> main (pre-receive hook declined)",
        );
        assert_eq!(r.kind, Kind::PushRejected);
        assert!(r.why.contains("protected"), "{}", r.why);
    }

    #[test]
    fn missing_identity_is_classified() {
        let r = report("commit -q -m syspad: save a.md -- a.md", "Author identity unknown\n\n*** Please tell me who you are.\n\nRun\n\n  git config --global user.email \"you@example.com\"");
        assert_eq!(r.kind, Kind::Identity);
        assert_eq!(r.title, "git does not know your name and email");
        let text = all_text(&r);
        assert!(text.contains("git config user.name") && text.contains("git config user.email"), "{text}");
    }

    #[test]
    fn index_lock_is_classified() {
        let r = report(
            "add -A -- a.md",
            "fatal: Unable to create '/home/u/notes/.git/index.lock': File exists.\n\nAnother git process seems to be running in this repository",
        );
        assert_eq!(r.kind, Kind::Lock);
        assert_eq!(r.title, "Another git program is using the repository");
        assert_eq!(r.files, vec!["/home/u/notes/.git/index.lock".to_string()]);
        assert!(all_text(&r).contains("/home/u/notes/.git/index.lock"));
    }

    #[test]
    fn timeout_names_the_setting() {
        let r = classify(&GitError::TimedOut("push".into()), &[], &state(), false);
        assert_eq!(r.kind, Kind::Timeout);
        assert_eq!(r.title, "git push timed out");
        assert!(all_text(&r).contains("git_timeout"), "{}", all_text(&r));
    }

    #[test]
    fn copy_details_hides_credentials() {
        let mut s = state();
        s.upstream.as_mut().unwrap().url = "https://jdoe:secret@gitlab.example.com/notes.git".into();
        let mut r = classify(&GitError::Failed("x".into()), &[ran("push -q origin HEAD:main", 128, "fatal: Authentication failed for 'https://jdoe:secret@gitlab.example.com/notes.git/'")], &s, false);
        r.notes_dir = "/home/u/notes".into();
        let text = details(&r, "1.7.0", "linux");
        assert!(!text.contains("secret") && !text.contains("jdoe"), "{text}");
        assert!(text.contains("https://***:***@gitlab.example.com/notes.git"), "{text}");
        for part in ["Problem: auth", "The server refused your login", "How to fix:", "1. ", "Branch: main", "git version 2.47.1", "syspad 1.7.0 on linux", "$ git push -q origin HEAD:main", "Exit code: 128", "/home/u/notes"] {
            assert!(text.contains(part), "{part} missing in:\n{text}");
        }
    }

    #[test]
    fn credentials_are_hidden() {
        assert_eq!(hide_credentials("https://tok@host/x and http://a:b@h:8080/y"), "https://***@host/x and http://***:***@h:8080/y");
        assert_eq!(hide_credentials("git@gitlab.example.com:notes.git"), "git@gitlab.example.com:notes.git");
        assert_eq!(hide_credentials("see https://host/a@b"), "see https://host/a@b");
    }

    #[test]
    fn report_goes_to_log() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("config/sync.log");
        let r = report("pull -q --rebase --autostash origin main", "fatal: unable to access 'https://jdoe:secret@host/notes.git/': Could not resolve host: host");
        append_log(&log, &details(&r, "1.7.0", "linux")).unwrap();
        append_log(&log, &details(&r, "1.7.0", "linux")).unwrap();
        let text = std::fs::read_to_string(&log).unwrap();
        assert_eq!(text.matches(REPORT_HEADER).count(), 2);
        assert!(!text.contains("secret"));
    }

    #[test]
    fn log_is_capped() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("sync.log");
        let old = format!("{REPORT_HEADER} old\n{}\n", "x".repeat(1000));
        std::fs::write(&log, old.repeat(1150)).unwrap();
        assert!(std::fs::metadata(&log).unwrap().len() > 1100 * 1024);
        let new = format!("{REPORT_HEADER} new\nlast one\n");
        append_log(&log, &new).unwrap();
        let text = std::fs::read_to_string(&log).unwrap();
        assert!(text.len() as u64 <= LOG_CAP, "{}", text.len());
        assert!(text.starts_with(REPORT_HEADER), "cut inside a report");
        assert!(text.ends_with("last one\n"));
    }

    #[test]
    fn failed_abort_windows_step() {
        let pull = ran("pull -q --rebase --autostash origin main", 1, "error: could not apply 1234abc... local");
        let abort = ran("rebase --abort", 128, "error: unable to unlink old 'resources/attachments/a.xlsx': Permission denied");
        let mut st = state();
        st.busy = Some("rebase");
        let error = GitError::Failed("error: unable to unlink old 'resources/attachments/a.xlsx': Permission denied".into());
        let w = classify(&error, &[pull.clone(), abort.clone()], &st, true);
        assert_eq!(w.kind, Kind::AbortFailed);
        assert!(all_text(&w).contains("Close the program that has resources/attachments/a.xlsx open"), "{}", all_text(&w));
        assert!(w.steps.last().unwrap().contains("Sync now"), "{}", all_text(&w));
        let l = classify(&error, &[pull, abort], &st, false);
        assert!(!all_text(&l).contains("Close the program"), "{}", all_text(&l));
    }

    #[test]
    fn fixes_are_offered() {
        let mut st = state();
        st.busy = Some("merge");
        assert_eq!(classify(&GitError::Busy("merge"), &[], &st, false).fixes, vec![Fix::Quit("merge")]);
        st.on_branch = false;
        assert!(classify(&GitError::Busy("merge"), &[], &st, false).fixes.is_empty());
        assert_eq!(report("commit -q -m x -- a.md", "*** Please tell me who you are.").fixes, vec![Fix::SetIdentity]);
        let lock = report("add -A -- a.md", "fatal: Unable to create '/n/.git/index.lock': File exists.");
        assert_eq!(lock.fixes, vec![Fix::RemoveLock("/n/.git/index.lock".into())]);
        assert!(report("pull -q origin main", "fatal: Could not resolve host: h").fixes.is_empty());
    }

    #[test]
    fn user_kinds_pause_the_timer() {
        assert!(Kind::LeftoverState.needs_user() && Kind::Lock.needs_user());
        assert!(!Kind::Network.needs_user() && !Kind::Unknown.needs_user());
    }
}

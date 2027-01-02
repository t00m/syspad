//! Syncs the notes folder with a git remote through the installed `git` program.

use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::run::Job;

/// What syspad sets so that git never waits for an answer: there is no terminal.
const BATCH_SSH: &str = "ssh -o BatchMode=yes";

/// How git is started: the program, and extra environment (tests isolate git with it).
#[derive(Clone, Debug)]
pub struct Options {
    pub program: OsString,
    pub env: Vec<(OsString, OsString)>,
}

impl Default for Options {
    fn default() -> Self {
        Options { program: "git".into(), env: Vec::new() }
    }
}

/// What a git command printed, and its exit code.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Out {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Out {
    pub fn ok(&self) -> bool {
        self.code == Some(0)
    }
}

/// Why git did not do what syspad asked. Each one reads as the message the window shows.
#[derive(Clone, Debug, PartialEq)]
pub enum GitError {
    Missing,
    NotRepo(PathBuf),
    /// The notes folder is a subfolder of the repository at `top`.
    InsideRepo { dir: PathBuf, top: PathBuf },
    NoUpstream(String),
    /// The repository is in a merge, rebase or cherry-pick.
    Busy(&'static str),
    /// Conflicts in files that are not notes.
    Stopped(Vec<String>),
    /// HEAD points to a commit, not to a branch.
    Detached,
    /// Tracked files the sync would change that another program has open: file and its owner or lock file.
    Open(Vec<(String, String)>),
    /// The git command (pull, push, ...) ran longer than the timeout.
    TimedOut(String),
    /// First line of git's error output.
    Failed(String),
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GitError::Missing => write!(f, "git not found: install git to sync notes"),
            GitError::NotRepo(dir) => write!(f, "Not a git repository: {}", dir.display()),
            GitError::InsideRepo { dir, top } => write!(
                f,
                "The notes folder {} is inside the git repository {}. syspad only syncs a folder that is a repository of its own",
                dir.display(),
                top.display()
            ),
            GitError::NoUpstream(branch) => write!(f, "No upstream for branch {branch}: run git push -u once"),
            GitError::Busy(state) => write!(f, "Repository needs attention: {state}"),
            GitError::Stopped(files) => write!(f, "Sync stopped: resolve the conflict in {} with git", files.join(", ")),
            GitError::Detached => write!(f, "No branch is checked out: HEAD is detached"),
            GitError::Open(files) if files.len() == 1 => write!(f, "{} is open in another program", files[0].0),
            GitError::Open(files) => write!(f, "{} files are open in other programs", files.len()),
            GitError::TimedOut(cmd) => write!(f, "git {cmd} timed out"),
            GitError::Failed(line) => write!(f, "{line}"),
        }
    }
}

/// First line with text of git's error output, else of its output.
fn first_line(out: &Out, args: &[&str]) -> String {
    let line = |s: &str| s.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_string);
    line(&out.stderr).or_else(|| line(&out.stdout)).unwrap_or_else(|| format!("git {} failed", name(args)))
}

/// The git command of an argument list: the first one that is not an option.
fn name(args: &[&str]) -> String {
    args.iter().find(|a| !a.starts_with('-')).unwrap_or(&"").to_string()
}

/// True when the user picked an SSH program: syspad then leaves SSH alone (plink users).
pub fn user_ssh(env: impl Fn(&str) -> Option<OsString>, ssh_config: Option<&str>) -> bool {
    ["GIT_SSH_COMMAND", "GIT_SSH"].iter().any(|k| env(k).is_some_and(|v| !v.is_empty()))
        || ssh_config.is_some_and(|c| !c.trim().is_empty())
}

/// Runs git commands in the notes folder.
pub struct Git {
    dir: PathBuf,
    options: Options,
    timeout: Duration,
    /// Whether to set `GIT_SSH_COMMAND`; found on the first command.
    batch_ssh: std::cell::OnceCell<bool>,
    /// Commands that failed since the last `report`, with all they printed.
    trail: std::cell::RefCell<Vec<crate::problem::Ran>>,
    /// An index file to use in place of the repository's (`GIT_INDEX_FILE`).
    index: std::cell::RefCell<Option<String>>,
    /// Tells whether another program holds this file, so git could not replace it.
    pub probe: fn(&Path) -> bool,
    /// What the check before the last pull found, for the report.
    check: std::cell::RefCell<Option<String>>,
    /// Every argument list run, for the tests.
    #[cfg(test)]
    log: std::cell::RefCell<Vec<Vec<String>>>,
}

impl Git {
    pub fn new(dir: PathBuf, options: Options, timeout: Duration) -> Self {
        Git {
            dir,
            options,
            timeout,
            batch_ssh: Default::default(),
            trail: Default::default(),
            index: Default::default(),
            probe: locked,
            check: Default::default(),
            #[cfg(test)]
            log: Default::default(),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The command for these arguments, with an environment in which nothing can prompt.
    fn command(&self, args: &[&str], batch_ssh: bool) -> Command {
        let mut c = Command::new(&self.options.program);
        c.args(args).current_dir(&self.dir);
        c.env("GIT_TERMINAL_PROMPT", "0").env("GIT_PAGER", "cat").env("GIT_MERGE_AUTOEDIT", "no");
        // Git's messages are read by syspad (first error line), so they stay in English.
        c.env("LC_ALL", "C").env("LANGUAGE", "C");
        if batch_ssh {
            c.env("GIT_SSH_COMMAND", BATCH_SSH);
        }
        if let Some(index) = &*self.index.borrow() {
            c.env("GIT_INDEX_FILE", index);
        }
        for (k, v) in &self.options.env {
            c.env(k, v);
        }
        c
    }

    fn batch_ssh(&self) -> Result<bool, GitError> {
        if let Some(b) = self.batch_ssh.get() {
            return Ok(*b);
        }
        let config = self.spawn(&["config", "--get", "core.sshCommand"], false)?;
        let env = |k: &str| self.options.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).or_else(|| std::env::var_os(k));
        let b = !user_ssh(env, config.ok().then_some(config.stdout.as_str()));
        Ok(*self.batch_ssh.get_or_init(|| b))
    }

    /// Runs git and waits, at most the timeout. A non-zero exit is not an error here.
    pub fn output(&self, args: &[&str]) -> Result<Out, GitError> {
        let batch = self.batch_ssh()?;
        self.spawn(args, batch)
    }

    fn spawn(&self, args: &[&str], batch_ssh: bool) -> Result<Out, GitError> {
        #[cfg(test)]
        self.log.borrow_mut().push(args.iter().map(|a| a.to_string()).collect());
        let mut job = Job::spawn(self.command(args, batch_ssh), || {}).map_err(|e| match e.kind() {
            // A missing working folder gives NotFound on Linux and "directory name is invalid" on Windows.
            _ if !self.dir.is_dir() => GitError::NotRepo(self.dir.clone()),
            io::ErrorKind::NotFound => GitError::Missing,
            _ => GitError::Failed(format!("Can't run git: {e}")),
        })?;
        let end = Instant::now() + self.timeout;
        loop {
            if let Some(ran) = job.poll() {
                return Ok(Out { code: ran.code, stdout: ran.stdout, stderr: ran.stderr });
            }
            if Instant::now() >= end {
                job.stop();
                let stopped = Out { code: None, stdout: String::new(), stderr: format!("timed out after {} s", self.timeout.as_secs()) };
                self.keep(args, &stopped);
                return Err(GitError::TimedOut(name(args)));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Runs git; a non-zero exit is an error with git's first error line.
    pub fn run(&self, args: &[&str]) -> Result<Out, GitError> {
        let out = self.output(args)?;
        if out.ok() {
            return Ok(out);
        }
        self.keep(args, &out);
        Err(GitError::Failed(first_line(&out, args)))
    }

    /// Keeps a failed command for the report.
    fn keep(&self, args: &[&str], out: &Out) {
        let args = args.iter().map(|a| a.to_string()).collect();
        self.trail.borrow_mut().push(crate::problem::Ran { args, code: out.code, stdout: out.stdout.clone(), stderr: out.stderr.clone() });
    }

    /// Forgets the failed commands of an earlier request.
    pub fn forget(&self) {
        self.trail.borrow_mut().clear();
        self.check.borrow_mut().take();
    }
}

/// True when another program holds the file so that git can't delete or replace it. Only Windows locks
/// files; opening with delete access fails there exactly when git's unlink would. The file is not changed.
#[cfg(windows)]
pub fn locked(path: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    const DELETE: u32 = 0x0001_0000;
    match std::fs::OpenOptions::new().access_mode(DELETE).open(path) {
        Ok(_) => false,
        Err(e) => sharing_violation(e.raw_os_error(), true),
    }
}

#[cfg(not(windows))]
pub fn locked(_path: &Path) -> bool {
    false
}

/// Windows errors 32 (sharing violation) and 33 (lock violation) mean another program holds the file.
pub fn sharing_violation(code: Option<i32>, windows: bool) -> bool {
    windows && matches!(code, Some(32 | 33))
}

/// The upstream of the current branch.
#[derive(Clone, Debug, PartialEq)]
pub struct Upstream {
    pub remote: String,
    pub branch: String,
    pub url: String,
}

/// What `inspect` found: the current branch and its upstream, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct Repo {
    pub branch: String,
    pub upstream: Option<Upstream>,
}

impl Git {
    /// Checks that git runs and the notes folder is a work tree, and finds the branch and its upstream.
    /// Only reads.
    pub fn inspect(&self) -> Result<Repo, GitError> {
        self.run(&["--version"])?;
        if !self.own_repo()? {
            return Err(self.outer_repo()?.map_or_else(|| GitError::NotRepo(self.dir.clone()), |top| self.inside(top)));
        }
        if !self.output(&["symbolic-ref", "-q", "HEAD"])?.ok() {
            return Err(GitError::Detached);
        }
        let branch = self.run(&["symbolic-ref", "--short", "HEAD"])?.stdout.trim().to_string();
        Ok(Repo { upstream: self.upstream(&branch)?, branch })
    }

    /// True when the notes folder is the top folder of a work tree. A folder inside the work tree
    /// of another repository is not: its commits would go to that repository.
    fn own_repo(&self) -> Result<bool, GitError> {
        let out = self.output(&["rev-parse", "--show-prefix"])?;
        Ok(out.ok() && out.stdout.trim().is_empty())
    }

    /// The top folder of the repository the notes folder is a subfolder of, if any.
    fn outer_repo(&self) -> Result<Option<PathBuf>, GitError> {
        let out = self.output(&["rev-parse", "--show-prefix"])?;
        if !out.ok() || out.stdout.trim().is_empty() {
            return Ok(None);
        }
        Ok(Some(PathBuf::from(self.run(&["rev-parse", "--show-toplevel"])?.stdout.trim())))
    }

    fn inside(&self, top: PathBuf) -> GitError {
        GitError::InsideRepo { dir: self.dir.clone(), top }
    }

    fn config(&self, key: &str) -> Result<Option<String>, GitError> {
        let out = self.output(&["config", "--get", key])?;
        Ok(out.ok().then(|| out.stdout.trim().to_string()).filter(|v| !v.is_empty()))
    }

    fn upstream(&self, branch: &str) -> Result<Option<Upstream>, GitError> {
        let remote = self.config(&format!("branch.{branch}.remote"))?;
        let merge = self.config(&format!("branch.{branch}.merge"))?;
        let (Some(remote), Some(merge)) = (remote, merge) else { return Ok(None) };
        // "." means a local branch, which is no server to sync with.
        if remote == "." {
            return Ok(None);
        }
        let url = self.run(&["remote", "get-url", &remote])?.stdout.trim().to_string();
        let branch = merge.strip_prefix("refs/heads/").unwrap_or(&merge).to_string();
        Ok(Some(Upstream { remote, branch, url }))
    }

    /// The unfinished operation the repository is in, if any: "rebase", "merge" or "cherry-pick".
    pub fn busy(&self) -> Result<Option<&'static str>, GitError> {
        for (path, state) in [("rebase-merge", "rebase"), ("rebase-apply", "rebase"), ("MERGE_HEAD", "merge"), ("CHERRY_PICK_HEAD", "cherry-pick")] {
            let found = self.run(&["rev-parse", "--git-path", path])?.stdout.trim().to_string();
            if self.dir.join(found).exists() {
                return Ok(Some(state));
            }
        }
        Ok(None)
    }
}

impl Git {
    /// Runs a fix the user confirmed.
    pub fn fix(&self, fix: &crate::problem::Fix, identity: Option<(&str, &str)>) -> Result<(), GitError> {
        use crate::problem::Fix;
        match fix {
            Fix::Quit(busy) => {
                self.run(&[busy, "--quit"])?;
            }
            Fix::RemoveLock(file) => {
                let path = Path::new(file);
                let age = std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).unwrap_or_default();
                // A young lock may belong to a git that still runs; this thread runs no git meanwhile.
                if age < self.timeout {
                    return Err(GitError::Failed(format!("The lock file {file} is only {} s old: a git program may still use it", age.as_secs())));
                }
                std::fs::remove_file(path).map_err(|e| GitError::Failed(format!("Can't delete {file}: {e}")))?;
            }
            Fix::SetIdentity => {
                let (name, email) = identity.map(|(n, e)| (n.trim(), e.trim())).unwrap_or_default();
                if name.is_empty() || !email.contains('@') {
                    return Err(GitError::Failed("Give a name and an email with @".into()));
                }
                self.run(&["config", "user.name", name])?;
                self.run(&["config", "user.email", email])?;
            }
        }
        Ok(())
    }

    /// The report of a failure: what failed since the last `forget`, and the state of the repository.
    pub fn report(&self, error: &GitError) -> crate::problem::Report {
        let runs = std::mem::take(&mut *self.trail.borrow_mut());
        let mut state = self.state();
        state.check = self.check.borrow().clone();
        // The look at the repository is not part of the problem.
        self.forget();
        let mut report = crate::problem::classify(error, &runs, &state, cfg!(windows));
        report.at = Some(local_now());
        report.notes_dir = self.dir.clone();
        report
    }

    /// A read-only look at the repository. What can't be found stays empty.
    pub fn state(&self) -> crate::problem::State {
        let mut st = crate::problem::State::default();
        let ok = |args: &[&str]| self.output(args).ok().filter(Out::ok).map(|o| o.stdout);
        st.git_version = ok(&["--version"]).unwrap_or_default().trim().to_string();
        st.busy = self.busy().ok().flatten();
        if let Some(head) = ok(&["symbolic-ref", "-q", "HEAD"]) {
            st.on_branch = true;
            st.branch = head.trim().trim_start_matches("refs/heads/").to_string();
            st.upstream = self.upstream(&st.branch).ok().flatten();
        } else {
            // An unfinished rebase knows the branch it started on.
            let name = ["rebase-merge/head-name", "rebase-apply/head-name"]
                .iter()
                .filter_map(|p| ok(&["rev-parse", "--git-path", p]))
                .find_map(|p| std::fs::read_to_string(self.dir.join(p.trim())).ok());
            st.branch = name.map(|n| n.trim().trim_start_matches("refs/heads/").to_string()).unwrap_or_default();
        }
        // Entries are "XY path"; a rename or copy adds its old path as the next entry.
        let status = ok(&["status", "--porcelain=v1", "-z", "--untracked-files=no"]).unwrap_or_default();
        let mut entries = status.split('\0').filter(|e| !e.is_empty());
        while let Some(e) = entries.next() {
            if e.len() > 3 {
                st.changed.push(e[3..].to_string());
            }
            if matches!(e.as_bytes()[0], b'R' | b'C') {
                entries.next();
            }
        }
        st.autostash = ok(&["stash", "list"]).unwrap_or_default().lines().filter(|l| l.to_lowercase().contains("autostash")).map(str::to_string).collect();
        let git_path = |p: &str| ok(&["rev-parse", "--git-path", p]).map(|o| self.dir.join(o.trim()));
        st.pending_autostash = ["rebase-merge/autostash", "rebase-apply/autostash"].iter().any(|p| git_path(p).is_some_and(|f| f.exists()));
        if let Some(lock) = git_path("index.lock").filter(|f| f.exists()) {
            let age = std::fs::metadata(&lock).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).unwrap_or_default();
            st.lock = Some((lock.display().to_string(), age));
        }
        st
    }
}

/// Commit message for a new or changed note.
pub fn save_message(name: &str) -> String {
    format!("syspad: save {name}")
}

/// Commit message for a note renamed by a project change.
pub fn rename_message(old: &str, new: &str) -> String {
    format!("syspad: rename {old} to {new}")
}

/// Commit message for notes whose links follow a renamed note.
pub fn links_message(name: &str) -> String {
    format!("syspad: update links to {name}")
}

/// Commit message, in the folder it leaves, for a note moved to another repository.
pub fn move_out_message(name: &str, repo: &str) -> String {
    format!("syspad: move {name} to {repo}")
}

/// Commit message, in the folder it enters, for a note moved from another repository.
pub fn move_in_message(name: &str, repo: &str) -> String {
    format!("syspad: move {name} from {repo}")
}

/// Commit message for a note or template moved to the trash.
pub fn delete_message(name: &str) -> String {
    format!("syspad: delete {name}")
}

/// Commit message for `.bookmarks` or a template.
pub fn update_message(name: &str) -> String {
    format!("syspad: update {name}")
}

/// Commit message for an added attachment.
pub fn add_message(name: &str) -> String {
    format!("syspad: add {name}")
}

/// Message of the commit that moves the folders of syspad 1.5.0 into `resources`.
pub fn resources_message() -> String {
    "syspad: move templates and attachments to resources".to_string()
}

/// Commit message for the default templates.
pub fn templates_message() -> String {
    "syspad: add the default templates".into()
}

/// Commit message for the merge that keeps both sides of a conflict.
pub fn keep_both_message(name: &str) -> String {
    format!("syspad: keep both {name}")
}

impl Git {
    /// Commits these files (relative to the notes folder) as they are on disk, removals included.
    /// Only these files go in: what else the user staged stays staged. False when nothing changed.
    pub fn commit(&self, paths: &[String], message: &str) -> Result<bool, GitError> {
        let mut keep = Vec::new();
        for path in paths {
            let tracked = || self.run(&["ls-files", "--", path]).map(|o| !o.stdout.trim().is_empty());
            if self.dir.join(path).exists() || tracked()? {
                keep.push(path.as_str());
            }
        }
        if keep.is_empty() {
            return Ok(false);
        }
        self.run(&[&["add", "-A", "--"], keep.as_slice()].concat())?;
        let staged = self.output(&[&["diff", "--cached", "--quiet", "--"], keep.as_slice()].concat())?;
        if staged.ok() {
            return Ok(false);
        }
        self.run(&[&["commit", "-q", "-m", message, "--"], keep.as_slice()].concat())?;
        Ok(true)
    }
}

/// Lines syspad needs in `.gitignore`: per-machine settings and layout, deleted notes, the metadata dictionary and what AI may read stay home,
/// then temporary files of office programs, systems, editors and syspad's own save (`\#` keeps `#` from starting a comment).
pub const IGNORE: &[&str] = &[
    ".syspad.conf", crate::layout::FILE_NAME, ".trash/", crate::dictionary::FILE_NAME,
    crate::access::FILE_NAME, crate::access::LOG_NAME, crate::names::FILE_NAME, ".syspad-proposals/",
    "~$*", "~*.tmp", ".~lock.*#", "Thumbs.db", "desktop.ini", ".DS_Store", "*~", ".*.swp", ".*.swo", ".*.kate-swp", "\\#*#", ".#*", ".directory", ".Trash-*", ".nfs*", ".fuse_hidden*", ".*.tmp",
];
/// The temporary file lines of `IGNORE`: a tracked file that matches one is untracked.
pub const TEMP: &[&str] = IGNORE.split_at(8).1;
/// Lines syspad needs in `.gitattributes`: bookmarks of two machines merge, notes keep LF.
pub const ATTRIBUTES: &[&str] = &[".bookmarks merge=union", "*.md text eol=lf"];

/// Adds the missing lines to a file, keeping what is in it. True when it changed.
fn complete(file: &Path, lines: &[&str]) -> io::Result<bool> {
    let mut text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let missing: Vec<&str> = lines.iter().copied().filter(|l| !text.lines().any(|t| t.trim() == *l)).collect();
    if missing.is_empty() {
        return Ok(false);
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for line in missing {
        text.push_str(line);
        text.push('\n');
    }
    std::fs::write(file, text)?;
    Ok(true)
}

impl Git {
    /// Adds syspad's missing lines to `.gitignore` and commits it alone.
    pub fn ignore(&self) -> Result<(), GitError> {
        let file = self.dir.join(".gitignore");
        if complete(&file, IGNORE).map_err(|e| GitError::Failed(format!("Can't write .gitignore: {e}")))? {
            self.commit(&[".gitignore".into()], "syspad: set up sync")?;
        }
        Ok(())
    }

    /// Untracks committed temporary files (`TEMP`) and commits that alone; the files stay on disk.
    /// The commit goes through a temporary index, so what the user staged stays staged.
    pub fn untrack_temp(&self) -> Result<bool, GitError> {
        let mut args = vec!["ls-files", "-z", "-c", "-i"];
        for pattern in TEMP {
            args.extend(["-x", pattern]);
        }
        let out = self.run(&args)?;
        let files: Vec<&str> = out.stdout.split('\0').filter(|f| !f.is_empty()).collect();
        if files.is_empty() || self.head()?.is_none() {
            return Ok(false);
        }
        let index = self.run(&["rev-parse", "--git-path", "syspad-index"])?.stdout.trim().to_string();
        *self.index.borrow_mut() = Some(index.clone());
        let done = (|| {
            self.run(&["read-tree", "HEAD"])?;
            for chunk in files.chunks(100) {
                self.run(&[&["rm", "-q", "--cached", "--"], chunk].concat())?;
            }
            self.run(&["commit", "-q", "-m", "syspad: stop tracking temporary files"])
        })();
        *self.index.borrow_mut() = None;
        let _ = std::fs::remove_file(self.dir.join(&index));
        done?;
        for chunk in files.chunks(100) {
            self.run(&[&["reset", "-q", "--"], chunk].concat())?;
        }
        Ok(true)
    }

    /// Tracked files that Excel, Word, PowerPoint or LibreOffice has open, found from the owner or lock
    /// file beside each: file and owner file, sorted by file.
    pub fn open_files(&self) -> Result<Vec<(String, String)>, GitError> {
        let out = self.run(&["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"])?;
        // Folder, the name the owner file gives, whether a longer name may end with it (Word), owner file.
        let mut owners = Vec::new();
        for owner in out.stdout.split('\0').filter(|f| !f.is_empty() && !f.ends_with('/')) {
            let (dir, name) = owner.rsplit_once('/').map_or(("", owner), |(d, n)| (d, n));
            if let Some(rest) = name.strip_prefix("~$").filter(|r| !r.is_empty()) {
                owners.push((dir, rest, true, owner));
            } else if let Some(rest) = name.strip_prefix(".~lock.").and_then(|r| r.strip_suffix('#')).filter(|r| !r.is_empty()) {
                owners.push((dir, rest, false, owner));
            }
        }
        if owners.is_empty() {
            return Ok(Vec::new());
        }
        let tracked = self.run(&["ls-files", "-z", "-c"])?;
        let mut open = Vec::new();
        for file in tracked.stdout.split('\0').filter(|f| !f.is_empty()) {
            let (dir, name) = file.rsplit_once('/').map_or(("", file), |(d, n)| (d, n));
            for &(odir, rest, word, owner) in &owners {
                // Word drops the first one or two characters of a long name.
                let shorter = word && name.ends_with(rest) && (1..=2).contains(&(name.chars().count() - rest.chars().count()));
                if odir == dir && (name == rest || shorter) {
                    open.push((file.to_string(), owner.to_string()));
                }
            }
        }
        open.sort();
        open.dedup();
        Ok(open)
    }

    /// Files a rebase onto `theirs` would rewrite: changed on the server, changed by the local commits it
    /// replays, or changed in the work tree, which the autostash resets.
    fn rewritten(&self, theirs: &str) -> Result<Vec<String>, GitError> {
        let base = self.run(&["merge-base", "HEAD", theirs])?.stdout.trim().to_string();
        let mut files = Vec::new();
        for args in [["diff", "-z", "--name-only", &base, theirs], ["diff", "-z", "--name-only", &base, "HEAD"], ["diff", "-z", "--name-only", "HEAD", "--"]] {
            let out = self.run(&args)?;
            files.extend(out.stdout.split('\0').filter(|f| !f.is_empty()).map(str::to_string));
        }
        files.sort();
        files.dedup();
        Ok(files)
    }

    /// The files a rebase onto `theirs` would rewrite that another program holds: file and owner file,
    /// the owner empty when the file is locked without one.
    fn held(&self, theirs: &str) -> Result<Vec<(String, String)>, GitError> {
        let files = self.rewritten(theirs)?;
        if files.is_empty() {
            *self.check.borrow_mut() = Some("Before the pull: rewrites nothing; locked: none".into());
            return Ok(Vec::new());
        }
        let open = self.open_files()?;
        let mut held = Vec::new();
        for f in &files {
            // An owner file that was committed counts too: the pull deletes it.
            if let Some(pair) = open.iter().find(|(file, owner)| file == f || owner == f) {
                held.push(pair.clone());
            } else if (self.probe)(&self.dir.join(f)) {
                held.push((f.clone(), String::new()));
            }
        }
        held.sort();
        held.dedup();
        let locked = if held.is_empty() { "none".to_string() } else { held.iter().map(|(f, _)| f.as_str()).collect::<Vec<_>>().join(", ") };
        // A long pull names the first files only.
        let mut rewrites = files.iter().take(20).cloned().collect::<Vec<_>>().join(", ");
        if files.len() > 20 {
            rewrites.push_str(&format!(" and {} more", files.len() - 20));
        }
        *self.check.borrow_mut() = Some(format!("Before the pull: rewrites {rewrites}; locked: {locked}"));
        Ok(held)
    }

    /// Makes sure `.gitignore` and `.gitattributes` hold syspad's lines, and commits them.
    pub fn setup(&self) -> Result<(), GitError> {
        for (name, lines) in [(".gitignore", IGNORE), (".gitattributes", ATTRIBUTES)] {
            complete(&self.dir.join(name), lines).map_err(|e| GitError::Failed(format!("Can't write {name}: {e}")))?;
        }
        self.commit(&[".gitignore".into(), ".gitattributes".into()], "syspad: set up sync")?;
        Ok(())
    }
}

/// What a sync did: notes it changed, conflicts it kept both sides of, notes it put in the trash.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Synced {
    /// Files (relative to the notes folder) the pull changed, added or removed.
    pub changed: Vec<String>,
    /// For each note with a conflict: its name, and the new note with the local text.
    pub conflicts: Vec<(String, String)>,
    /// Notes the pull removed, saved in `.trash/`.
    pub trashed: Vec<String>,
}

/// True for a note file right in the notes folder.
fn is_note(path: &str) -> bool {
    !path.contains('/') && crate::naming::parse_filename(path).is_some()
}

fn lines(out: Out) -> Vec<String> {
    out.stdout.lines().filter(|l| !l.is_empty()).map(str::to_string).collect()
}

impl Git {
    fn head(&self) -> Result<Option<String>, GitError> {
        let out = self.output(&["rev-parse", "-q", "--verify", "HEAD"])?;
        Ok(out.ok().then(|| out.stdout.trim().to_string()))
    }

    /// Files with a conflict.
    fn unmerged(&self) -> Result<Vec<String>, GitError> {
        self.run(&["diff", "--name-only", "--relative", "--diff-filter=U"]).map(lines)
    }

    /// Pulls with rebase from the upstream, then pushes the current branch to it.
    /// `now` names the notes made for conflicts.
    pub fn sync(&self, now: chrono::NaiveDateTime) -> Result<Synced, GitError> {
        if let Some(state) = self.busy()? {
            return Err(GitError::Busy(state));
        }
        if !self.output(&["symbolic-ref", "-q", "HEAD"])?.ok() {
            return Err(GitError::Detached);
        }
        let branch = self.run(&["symbolic-ref", "--short", "HEAD"])?.stdout.trim().to_string();
        let up = self.upstream(&branch)?.ok_or(GitError::NoUpstream(branch))?;
        self.ignore()?;
        self.untrack_temp()?;
        // A rebase resets every changed file for its autostash even with nothing to apply: pull only when needed.
        self.run(&["fetch", "-q", &up.remote, &up.branch])?;
        let theirs = format!("refs/remotes/{}/{}", up.remote, up.branch);
        let behind = self.run(&["rev-list", "--count", &format!("HEAD..{theirs}")])?.stdout.trim() != "0";
        if !behind {
            *self.check.borrow_mut() = Some("Before the pull: nothing new on the server, no pull".into());
        } else {
            let held = self.held(&theirs)?;
            if !held.is_empty() {
                return Err(GitError::Open(held));
            }
        }
        let before = self.head()?;
        let pull = ["pull", "-q", "--rebase", "--autostash", up.remote.as_str(), up.branch.as_str()];
        let out = if behind { self.output(&pull)? } else { Out { code: Some(0), stdout: String::new(), stderr: String::new() } };
        let mut synced = Synced::default();
        if !out.ok() {
            self.keep(&pull, &out);
            let unmerged = self.unmerged()?;
            if self.busy()? == Some("rebase") {
                self.run(&["rebase", "--abort"])?;
            }
            if unmerged.is_empty() {
                return Err(GitError::Failed(first_line(&out, &pull)));
            }
            synced.conflicts = self.keep_both(&up, now)?;
        }
        if let Some(before) = &before {
            synced.changed = self.run(&["diff", "--name-only", "--relative", before, "HEAD"]).map(lines)?;
            synced.trashed = self.trash_deleted(before)?;
        }
        self.run(&["push", "-q", &up.remote, &format!("HEAD:{}", up.branch)])?;
        Ok(synced)
    }

    /// After an aborted rebase: merges the upstream, keeps the local text of each note with a
    /// conflict as a new note, and takes the upstream text for the note itself. A conflict in any
    /// other file aborts the merge and stops the sync.
    fn keep_both(&self, up: &Upstream, now: chrono::NaiveDateTime) -> Result<Vec<(String, String)>, GitError> {
        let theirs = format!("refs/remotes/{}/{}", up.remote, up.branch);
        let merge = ["merge", "-q", "--no-edit", theirs.as_str()];
        let out = self.output(&merge)?;
        if out.ok() {
            return Ok(Vec::new());
        }
        self.keep(&merge, &out);
        let unmerged = self.unmerged()?;
        let abort = || -> Result<(), GitError> {
            if self.busy()? == Some("merge") {
                self.run(&["merge", "--abort"])?;
            }
            Ok(())
        };
        if unmerged.is_empty() {
            abort()?;
            return Err(GitError::Failed(first_line(&out, &merge)));
        }
        let others: Vec<String> = unmerged.iter().filter(|f| !is_note(f)).cloned().collect();
        if !others.is_empty() {
            abort()?;
            return Err(GitError::Stopped(others));
        }
        let store = crate::store::NoteStore::new(self.dir.clone());
        let mut kept = Vec::new();
        for name in &unmerged {
            let path = self.dir.join(name);
            // The local side, if this machine did not delete the note.
            let copy = if self.output(&["checkout", "--ours", "--", name])?.ok() {
                let text = String::from_utf8_lossy(&std::fs::read(&path).map_err(|e| GitError::Failed(format!("Can't read {name}: {e}")))?).into_owned();
                let project = crate::naming::parse_filename(name).map(|(_, _, p)| p).unwrap_or_default();
                let meta = store.save_new(now, &project, &text).map_err(|e| GitError::Failed(format!("Can't save the local text of {name}: {e}")))?;
                let copy = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.run(&["add", "--", &copy])?;
                copy
            } else {
                String::new()
            };
            // The upstream side, or its removal.
            if self.output(&["checkout", "--theirs", "--", name])?.ok() {
                self.run(&["add", "--", name])?;
            } else {
                self.run(&["rm", "-q", "--", name])?;
            }
            kept.push((name.clone(), copy));
        }
        let names: Vec<&str> = unmerged.iter().map(String::as_str).collect();
        self.run(&["commit", "-q", "--no-edit", "-m", &keep_both_message(&names.join(", "))])?;
        Ok(kept)
    }

    /// Copies notes the pull removed into `.trash/`, from their text before the pull.
    fn trash_deleted(&self, before: &str) -> Result<Vec<String>, GitError> {
        let deleted = self.run(&["diff", "--name-only", "--relative", "--diff-filter=D", before, "HEAD"]).map(lines)?;
        let store = crate::store::NoteStore::new(self.dir.clone());
        let mut trashed = Vec::new();
        for name in deleted.into_iter().filter(|n| is_note(n)) {
            // Back on disk byte for byte, then moved like a local delete.
            self.run(&["restore", "--source", before, "--worktree", "--", &name])?;
            store.trash(&self.dir.join(&name)).map_err(|e| GitError::Failed(format!("Can't put {name} in the trash: {e}")))?;
            trashed.push(name);
        }
        Ok(trashed)
    }
}

/// Work for the git thread.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Inspect,
    /// For the sync window.
    Check,
    Connect { url: String, identity: Option<(String, String)>, skip: Vec<String> },
    Setup,
    /// Commit these files; `file` names them in an error.
    Commit { paths: Vec<String>, message: String, file: String },
    Sync,
    /// The longest a git command may run from now on.
    SetTimeout(Duration),
    /// Run a fix the user confirmed; `identity` is the name and email for `SetIdentity`.
    Fix { fix: crate::problem::Fix, identity: Option<(String, String)> },
}

/// What the git thread did.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Inspected(Result<Repo, GitError>),
    Checked(Result<Check, GitError>),
    Connected(Result<Repo, GitError>),
    SetUp(Result<(), GitError>),
    Committed { file: String, result: Result<bool, GitError> },
    Syncing,
    Synced { at: chrono::NaiveDateTime, synced: Synced },
    NotSynced(GitError),
    /// Why the last request failed and how to fix it; follows the failure event.
    Problem(Box<crate::problem::Report>),
    Fixed(Result<(), GitError>),
}

/// How far sync is set up, for the sync window.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    /// What `git --version` printed.
    pub version: String,
    /// The repository of the notes folder; None while the folder is not one of its own.
    pub repo: Option<Repo>,
    /// URL of the remote to connect to, when the branch has no upstream yet.
    pub remote: Option<String>,
    /// git knows a name and an email for the commits.
    pub identity: bool,
}

/// Commit message for the notes a folder had when it was connected.
pub const CONNECT_MESSAGE: &str = "syspad: add the notes of this computer";

impl Git {
    /// Checks git and the notes folder for the sync window. Creates the folder if it is missing.
    pub fn check(&self) -> Result<Check, GitError> {
        // git runs in the folder, so it must exist first.
        std::fs::create_dir_all(&self.dir).map_err(|e| GitError::Failed(format!("Can't create {}: {e}", self.dir.display())))?;
        let version = self.run(&["--version"])?.stdout.trim().to_string();
        let identity = self.config("user.name")?.is_some() && self.config("user.email")?.is_some();
        // Connect would make a nested repository there, so the window stops here.
        if let Some(top) = self.outer_repo()? {
            return Err(self.inside(top));
        }
        if !self.own_repo()? {
            return Ok(Check { version, repo: None, remote: None, identity });
        }
        let repo = self.inspect()?;
        let remote = match repo.upstream {
            Some(_) => None,
            None => self.remote()?.map(|(_, url)| url),
        };
        Ok(Check { version, repo: Some(repo), remote, identity })
    }

    /// The remote to connect to, name and URL: origin, or else the first one.
    fn remote(&self) -> Result<Option<(String, String)>, GitError> {
        let names = lines(self.run(&["remote"])?);
        let Some(name) = names.iter().find(|n| *n == "origin").or(names.first()).cloned() else { return Ok(None) };
        let url = self.run(&["remote", "get-url", &name])?.stdout.trim().to_string();
        Ok(Some((name, url)))
    }

    /// The default branch of the server; None when the server has no commits yet.
    fn server_branch(&self, remote: &str) -> Result<Option<String>, GitError> {
        let out = self.run(&["ls-remote", "--symref", remote, "HEAD"])?;
        let branch = out.stdout.lines().find_map(|l| l.strip_prefix("ref: refs/heads/")).and_then(|l| l.split('\t').next());
        Ok(branch.map(str::to_string))
    }

    /// Connects the notes folder to the repository at `url`, or to its remote when `url` is empty, and makes
    /// the branch track the server. A folder that is no repository becomes one. Notes already on the server
    /// come in next to the local ones. The local notes are committed, except `skip`; a server without
    /// commits gets them pushed, a server with commits gets them at the first sync.
    pub fn connect(&self, url: &str, identity: Option<(&str, &str)>, skip: &[String]) -> Result<Repo, GitError> {
        let url = url.trim();
        self.check()?;
        if !self.own_repo()? {
            self.run(&["init", "-q"])?;
            self.run(&["symbolic-ref", "HEAD", "refs/heads/main"])?;
        }
        if let Some((name, email)) = identity {
            self.run(&["config", "user.name", name.trim()])?;
            self.run(&["config", "user.email", email.trim()])?;
        }
        let remote = match self.remote()? {
            Some((name, existing)) if url.is_empty() || existing == url => name,
            Some((name, existing)) => return Err(GitError::Failed(format!("The remote {name} of this repository is {existing}"))),
            None if url.is_empty() => return Err(GitError::Failed("Give the address of the repository".into())),
            None => {
                self.run(&["remote", "add", "origin", url])?;
                "origin".to_string()
            }
        };
        let target = self.server_branch(&remote)?;
        let branch = self.run(&["symbolic-ref", "--short", "HEAD"])?.stdout.trim().to_string();
        if let Some(target) = &target {
            self.run(&["fetch", "-q", &remote])?;
            let theirs = format!("refs/remotes/{remote}/{target}");
            if self.head()?.is_none() {
                // A folder without commits takes the server's history; its files stay as they are.
                self.run(&["reset", "-q", &theirs])?;
                let missing: Vec<String> = self.run(&["ls-files", "-z", "--deleted"])?.stdout.split('\0').filter(|p| !p.is_empty()).map(str::to_string).collect();
                for chunk in missing.chunks(100) {
                    let paths: Vec<&str> = chunk.iter().map(String::as_str).collect();
                    self.run(&[&["checkout", "-q", "--"], paths.as_slice()].concat())?;
                }
                if branch != *target {
                    self.run(&["branch", "-M", target])?;
                }
            }
            self.run(&["branch", "-q", "-u", &format!("{remote}/{target}")])?;
        }
        self.setup()?;
        self.commit_all(skip)?;
        if target.is_none() {
            self.run(&["push", "-q", "-u", &remote, &format!("HEAD:{branch}")])?;
        }
        self.inspect()
    }

    /// Commits every file of the folder but `skip`.
    fn commit_all(&self, skip: &[String]) -> Result<bool, GitError> {
        self.run(&["add", "-A"])?;
        let born = self.head()?.is_some();
        for chunk in skip.chunks(100) {
            let paths: Vec<&str> = chunk.iter().map(String::as_str).collect();
            let unstage: &[&str] = if born { &["reset", "-q", "--"] } else { &["rm", "-q", "--cached", "--ignore-unmatch", "--"] };
            self.run(&[unstage, paths.as_slice()].concat())?;
        }
        if self.output(&["diff", "--cached", "--quiet"])?.ok() {
            return Ok(false);
        }
        self.run(&["commit", "-q", "-m", CONNECT_MESSAGE])?;
        Ok(true)
    }
}

/// Runs git requests one after the other on its own thread, so the window never waits.
pub struct Worker {
    tx: std::sync::mpsc::Sender<Request>,
    rx: std::sync::mpsc::Receiver<Event>,
}

fn local_now() -> chrono::NaiveDateTime {
    use chrono::Timelike;
    let t = chrono::Local::now().naive_local();
    t.with_nanosecond(0).unwrap_or(t)
}

impl Worker {
    /// Starts the thread. `wake` is called after each event, to repaint the window.
    pub fn start(mut git: Git, wake: impl Fn() + Send + 'static) -> Worker {
        let (tx, requests) = std::sync::mpsc::channel::<Request>();
        let (events, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let send = |e: Event| {
                let _ = events.send(e);
                wake();
            };
            let mut queue = std::collections::VecDeque::new();
            loop {
                if queue.is_empty() {
                    match requests.recv() {
                        Ok(r) => queue.push_back(r),
                        Err(_) => return,
                    }
                }
                queue.extend(requests.try_iter());
                let Some(request) = queue.pop_front() else { continue };
                git.forget();
                // A failure event is followed by its report.
                let problem = |git: &Git, e: &GitError| send(Event::Problem(Box::new(git.report(e))));
                match request {
                    Request::Inspect => {
                        let result = git.inspect();
                        let failed = result.as_ref().err().cloned();
                        send(Event::Inspected(result));
                        if let Some(e) = failed {
                            problem(&git, &e);
                        }
                    }
                    Request::SetTimeout(timeout) => git.timeout = timeout,
                    Request::Fix { fix, identity } => {
                        let identity = identity.as_ref().map(|(n, e)| (n.as_str(), e.as_str()));
                        let result = git.fix(&fix, identity);
                        let failed = result.as_ref().err().cloned();
                        send(Event::Fixed(result));
                        if let Some(e) = failed {
                            problem(&git, &e);
                        }
                    }
                    Request::Check => {
                        let result = git.check();
                        let failed = result.as_ref().err().cloned();
                        send(Event::Checked(result));
                        if let Some(e) = failed {
                            problem(&git, &e);
                        }
                    }
                    Request::Connect { url, identity, skip } => {
                        let identity = identity.as_ref().map(|(n, e)| (n.as_str(), e.as_str()));
                        send(Event::Connected(git.connect(&url, identity, &skip)));
                    }
                    Request::Setup => send(Event::SetUp(git.setup())),
                    Request::Commit { paths, message, file } => {
                        let result = git.commit(&paths, &message);
                        let failed = result.as_ref().err().cloned();
                        send(Event::Committed { file, result });
                        if let Some(e) = failed {
                            problem(&git, &e);
                        }
                    }
                    Request::Sync => {
                        // Syncs waiting in the queue are the same sync.
                        queue.retain(|r| *r != Request::Sync);
                        send(Event::Syncing);
                        let at = local_now();
                        match git.sync(at) {
                            Ok(synced) => send(Event::Synced { at, synced }),
                            Err(e) => {
                                send(Event::NotSynced(e.clone()));
                                problem(&git, &e);
                            }
                        }
                        // A sync asked for while this one ran is done already.
                        queue.extend(requests.try_iter().filter(|r| *r != Request::Sync));
                    }
                }
            }
        });
        Worker { tx, rx }
    }

    pub fn send(&self, request: Request) {
        let _ = self.tx.send(request);
    }

    /// Events since the last call.
    pub fn events(&self) -> Vec<Event> {
        self.rx.try_iter().collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn move_messages_name_both_repositories() {
        assert_eq!(move_out_message("20261201_193400-infra.md", "home"), "syspad: move 20261201_193400-infra.md to home");
        assert_eq!(move_in_message("20261201_193400-infra.md", "work"), "syspad: move 20261201_193400-infra.md from work");
    }

    /// A notes folder that is a new git repository on branch main, isolated from the user's git config.
    pub(crate) struct TestRepo {
        pub tmp: tempfile::TempDir,
        pub notes: PathBuf,
    }

    impl TestRepo {
        pub fn options(&self) -> Options {
            let config = self.tmp.path().join("gitconfig");
            if !config.exists() {
                std::fs::write(&config, "").unwrap();
            }
            Options {
                program: "git".into(),
                env: vec![
                    ("GIT_CONFIG_GLOBAL".into(), config.into()),
                    ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                    ("GIT_CEILING_DIRECTORIES".into(), self.tmp.path().into()),
                    ("GIT_AUTHOR_DATE".into(), "2026-12-10T10:00:00".into()),
                ],
            }
        }

        pub fn git_in(&self, dir: &Path) -> Git {
            Git::new(dir.to_path_buf(), self.options(), Duration::from_secs(30))
        }

        pub fn git(&self) -> Git {
            self.git_in(&self.notes)
        }

        /// A new folder of the test with `git init -b main` and a test user.
        pub fn init(&self, name: &str) -> PathBuf {
            let dir = self.tmp.path().join(name);
            std::fs::create_dir_all(&dir).unwrap();
            let git = self.git_in(&dir);
            git.run(&["init", "-q", "-b", "main"]).unwrap();
            git.run(&["config", "user.name", "Test"]).unwrap();
            git.run(&["config", "user.email", "test@example.org"]).unwrap();
            dir
        }
    }

    pub(crate) fn repo() -> TestRepo {
        let tmp = tempfile::tempdir().unwrap();
        let mut r = TestRepo { notes: PathBuf::new(), tmp };
        r.notes = r.init("notes");
        // An empty template folder keeps the default templates out of the tests that don't want them.
        std::fs::create_dir_all(r.notes.join("resources/templates")).unwrap();
        r
    }

    /// A bare repository as the server of `notes`, with one note pushed and `main` tracking it.
    pub(crate) fn with_upstream(r: &TestRepo) -> PathBuf {
        let server = r.tmp.path().join("server.git");
        r.git_in(r.tmp.path()).run(&["init", "-q", "--bare", "-b", "main", server.to_str().unwrap()]).unwrap();
        let git = r.git();
        git.run(&["remote", "add", "origin", server.to_str().unwrap()]).unwrap();
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "first\n").unwrap();
        // A folder syspad set up already has its ignore lines.
        complete(&r.notes.join(".gitignore"), IGNORE).unwrap();
        git.run(&["add", "-A"]).unwrap();
        git.run(&["commit", "-q", "-m", "first"]).unwrap();
        git.run(&["push", "-q", "-u", "origin", "main"]).unwrap();
        server
    }

    #[test]
    fn inspect_finds_branch_and_upstream() {
        let r = repo();
        let server = with_upstream(&r);
        let repo = r.git().inspect().unwrap();
        assert_eq!(repo.branch, "main");
        let up = repo.upstream.unwrap();
        assert_eq!((up.remote.as_str(), up.branch.as_str(), up.url.as_str()), ("origin", "main", server.to_str().unwrap()));
    }

    #[test]
    fn inspect_without_upstream() {
        let r = repo();
        assert_eq!(r.git().inspect(), Ok(Repo { branch: "main".into(), upstream: None }));
        assert_eq!(GitError::NoUpstream("main".into()).to_string(), "No upstream for branch main: run git push -u once");
    }

    #[test]
    fn plain_folder_is_not_a_repo() {
        let r = repo();
        let plain = r.tmp.path().join("plain");
        std::fs::create_dir(&plain).unwrap();
        let git = r.git_in(&plain);
        // GIT_CEILING_DIRECTORIES keeps git from finding a repository above the temp folder.
        let err = git.inspect().unwrap_err();
        assert_eq!(err, GitError::NotRepo(plain.clone()));
        assert_eq!(err.to_string(), format!("Not a git repository: {}", plain.display()));
    }

    #[test]
    fn busy_repo_is_left_alone() {
        let r = repo();
        with_upstream(&r);
        let git = r.git();
        assert_eq!(git.busy(), Ok(None));
        let dir = git.run(&["rev-parse", "--git-path", "rebase-merge"]).unwrap().stdout.trim().to_string();
        std::fs::create_dir_all(r.notes.join(dir)).unwrap();
        assert_eq!(git.busy(), Ok(Some("rebase")));
        assert_eq!(GitError::Busy("rebase").to_string(), "Repository needs attention: rebase");
    }

    /// Subject of the last commit, and the files it changed.
    pub(crate) fn last_commit(git: &Git) -> (String, Vec<String>) {
        let subject = git.run(&["log", "-1", "--format=%s"]).unwrap().stdout.trim().to_string();
        let files = git.run(&["show", "--name-only", "--no-renames", "--format=", "HEAD"]).unwrap().stdout;
        (subject, files.lines().map(str::to_string).collect())
    }

    fn ts(s: &str) -> chrono::NaiveDateTime {
        chrono::NaiveDateTime::parse_from_str(s, "%Y%m%d_%H%M%S").unwrap()
    }

    fn file_name(p: &Path) -> String {
        p.file_name().unwrap().to_string_lossy().into_owned()
    }

    #[test]
    fn save_commits_the_note() {
        let r = repo();
        let git = r.git();
        std::fs::write(r.notes.join("other.txt"), "user work").unwrap();
        git.run(&["add", "other.txt"]).unwrap();
        let store = crate::store::NoteStore::new(r.notes.clone());
        let meta = store.save_new(ts("20261210_101500"), "infra", "df -h").unwrap();
        let name = file_name(&meta.path);
        assert_eq!(name, "20261210_101500-infra.md");
        assert_eq!(git.commit(std::slice::from_ref(&name), &save_message(&name)), Ok(true));
        assert_eq!(last_commit(&git), ("syspad: save 20261210_101500-infra.md".into(), vec![name.clone()]));
        // The user's staged file is still staged, and saving nothing new commits nothing.
        assert_eq!(git.run(&["diff", "--cached", "--name-only"]).unwrap().stdout, "other.txt\n");
        assert_eq!(git.commit(std::slice::from_ref(&name), &save_message(&name)), Ok(false));
    }

    #[test]
    fn project_change_commits_rename() {
        let r = repo();
        let git = r.git();
        let store = crate::store::NoteStore::new(r.notes.clone());
        let meta = store.save_new(ts("20261210_101500"), "infra", "df -h").unwrap();
        let old = file_name(&meta.path);
        git.commit(std::slice::from_ref(&old), &save_message(&old)).unwrap();
        let moved = store.save_existing(&meta, "web", "df -h").unwrap();
        let new = file_name(&moved.path);
        assert_eq!(git.commit(&[old.clone(), new.clone()], &rename_message(&old, &new)), Ok(true));
        let (subject, mut files) = last_commit(&git);
        files.sort();
        assert_eq!(subject, "syspad: rename 20261210_101500-infra.md to 20261210_101500-web.md");
        assert_eq!(files, vec![old, new]);
    }

    #[test]
    fn trash_commits_removal() {
        let r = repo();
        let git = r.git();
        let store = crate::store::NoteStore::new(r.notes.clone());
        let meta = store.save_new(ts("20261210_101500"), "infra", "df -h").unwrap();
        let name = file_name(&meta.path);
        git.commit(std::slice::from_ref(&name), &save_message(&name)).unwrap();
        store.trash(&meta.path).unwrap();
        assert_eq!(git.commit(std::slice::from_ref(&name), &delete_message(&name)), Ok(true));
        assert_eq!(last_commit(&git), (format!("syspad: delete {name}"), vec![name.clone()]));
        assert!(git.run(&["ls-files"]).unwrap().stdout.is_empty());
        // A note that never reached git leaves nothing to commit.
        let local = store.save_new(ts("20261210_111500"), "infra", "x").unwrap();
        store.trash(&local.path).unwrap();
        assert_eq!(git.commit(&[file_name(&local.path)], "syspad: delete x"), Ok(false));
    }

    #[test]
    fn bookmark_commits_bookmarks() {
        let r = repo();
        let git = r.git();
        let store = crate::store::NoteStore::new(r.notes.clone());
        let meta = store.save_new(ts("20261210_101500"), "infra", "df -h").unwrap();
        let mut marks = crate::bookmarks::Bookmarks::load(&r.notes);
        marks.toggle(&meta.path).unwrap();
        let file = crate::bookmarks::FILE_NAME.to_string();
        assert_eq!(git.commit(std::slice::from_ref(&file), &update_message(&file)), Ok(true));
        assert_eq!(last_commit(&git), ("syspad: update .bookmarks".into(), vec![file]));
    }

    #[test]
    fn repo_files_are_completed() {
        let r = repo();
        let git = r.git();
        std::fs::write(r.notes.join(".gitignore"), "*.bak").unwrap();
        std::fs::write(r.notes.join(".gitattributes"), "*.md text eol=lf\n").unwrap();
        git.setup().unwrap();
        let mut want = String::from("*.bak\n");
        for line in IGNORE {
            want.push_str(line);
            want.push('\n');
        }
        assert!(want.starts_with("*.bak\n.syspad.conf\n.syspad.layout\n.trash/\n.syspad-metadata.json\n.syspad.access\n.syspad-agents.log\n"), "{want}");
        for line in ["~$*", "~*.tmp", ".~lock.*#", "Thumbs.db", "desktop.ini", ".DS_Store", "*~", ".*.swp", ".*.swo", ".*.kate-swp", "\\#*#", ".#*", ".directory", ".Trash-*", ".nfs*", ".fuse_hidden*", ".*.tmp"] {
            assert!(IGNORE.contains(&line), "{line}");
        }
        assert_eq!(std::fs::read_to_string(r.notes.join(".gitignore")).unwrap(), want);
        assert_eq!(std::fs::read_to_string(r.notes.join(".gitattributes")).unwrap(), "*.md text eol=lf\n.bookmarks merge=union\n");
        let (subject, mut files) = last_commit(&git);
        files.sort();
        assert_eq!((subject.as_str(), files), ("syspad: set up sync", vec![".gitattributes".to_string(), ".gitignore".to_string()]));
        // A second time adds nothing and commits nothing.
        let head = git.run(&["rev-parse", "HEAD"]).unwrap().stdout;
        git.setup().unwrap();
        assert_eq!(git.run(&["rev-parse", "HEAD"]).unwrap().stdout, head);
        // Settings and the trash are ignored now.
        std::fs::write(r.notes.join(".syspad.conf"), "font_size = 14\n").unwrap();
        std::fs::create_dir(r.notes.join(".trash")).unwrap();
        std::fs::write(r.notes.join(".trash/x.md"), "x").unwrap();
        assert_eq!(git.run(&["status", "--porcelain"]).unwrap().stdout, "");
    }

    #[test]
    fn ignore_lines_spare_notes() {
        let r = repo();
        let git = r.git();
        git.setup().unwrap();
        let ignored = |name: &str| git.output(&["check-ignore", "-q", "--no-index", name]).unwrap().ok();
        for name in ["20261202_072721-basis.md", "20261202_072721_basis.md", "resources/attachments/Tracker.xlsx", "resources/attachments/Document.docx", ".bookmarks", ".gitignore", "resources/templates/Incident report.md"] {
            assert!(!ignored(name), "{name} is ignored");
        }
        for name in ["resources/attachments/~$Tracker.xlsx", "~WRL0001.tmp", ".~lock.plan.ods#", "Thumbs.db", "desktop.ini", ".DS_Store", "note.md~", ".note.md.swp", ".note.md.swo", ".note.md.kate-swp", "#note.md#", ".#note.md", ".directory", ".Trash-1000", ".nfs0001", ".fuse_hidden0001", ".20261202_072721-basis.md.tmp"] {
            assert!(ignored(name), "{name} is not ignored");
        }
    }

    #[test]
    fn sync_completes_ignore_lines() {
        let r = repo();
        let server = with_upstream(&r);
        let git = r.git();
        std::fs::write(r.notes.join(".gitignore"), "*.bak\n.syspad.conf\n").unwrap();
        commit_all(&git, "old ignore");
        git.run(&["push", "-q"]).unwrap();
        let other = clone(&r, &server, "other");
        std::fs::write(other.join("20261202_090000-web.md"), "from the other machine").unwrap();
        commit_all(&r.git_in(&other), "other");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        // Something the user staged stays out of syspad's commit.
        std::fs::write(r.notes.join("staged.txt"), "mine").unwrap();
        git.run(&["add", "staged.txt"]).unwrap();
        git.sync(now()).unwrap();
        let text = std::fs::read_to_string(r.notes.join(".gitignore")).unwrap();
        assert!(text.starts_with("*.bak\n.syspad.conf\n.syspad.layout\n.trash/\n"), "{text}");
        assert!(text.contains("~$*\n"), "{text}");
        let (subject, files) = last_commit(&git);
        assert_eq!((subject.as_str(), files), ("syspad: set up sync", vec![".gitignore".to_string()]));
        // The pull ran after it, and the commit reached the server.
        assert_eq!(std::fs::read_to_string(r.notes.join("20261202_090000-web.md")).unwrap(), "from the other machine");
        let server_log = r.git_in(&server).run(&["log", "--format=%s", "main"]).unwrap().stdout;
        assert!(server_log.starts_with("syspad: set up sync\nother\n"), "{server_log}");
        assert_eq!(git.run(&["diff", "--cached", "--name-only"]).unwrap().stdout, "staged.txt\n");
        // A second sync adds nothing.
        let head = git.run(&["rev-parse", "HEAD"]).unwrap().stdout;
        git.sync(now()).unwrap();
        assert_eq!(git.run(&["rev-parse", "HEAD"]).unwrap().stdout, head);
    }

    #[test]
    fn tracked_temp_files_are_untracked() {
        let r = repo();
        let server = with_upstream(&r);
        let git = r.git();
        let temp = ["resources/attachments/~$Tracker.xlsx", "Thumbs.db", "note.md~"];
        std::fs::create_dir_all(r.notes.join("resources/attachments")).unwrap();
        for f in temp.iter().chain(&["note.md", "keep.log"]) {
            std::fs::write(r.notes.join(f), "x").unwrap();
        }
        // The user's own ignore line never untracks a file the user added.
        let mut ignore = std::fs::read_to_string(r.notes.join(".gitignore")).unwrap();
        ignore.push_str("*.log\n");
        std::fs::write(r.notes.join(".gitignore"), ignore).unwrap();
        git.run(&[&["add", "-f", "--", ".gitignore", "note.md", "keep.log"][..], &temp[..]].concat()).unwrap();
        git.run(&["commit", "-q", "-m", "temp files"]).unwrap();
        git.run(&["push", "-q"]).unwrap();
        // Something the user staged stays staged.
        std::fs::write(r.notes.join("staged.txt"), "mine").unwrap();
        git.run(&["add", "staged.txt"]).unwrap();
        git.sync(now()).unwrap();
        let (subject, mut files) = last_commit(&git);
        files.sort();
        let mut want: Vec<String> = temp.iter().map(|f| f.to_string()).collect();
        want.sort();
        assert_eq!((subject.as_str(), files), ("syspad: stop tracking temporary files", want));
        for f in temp {
            assert!(r.notes.join(f).exists(), "{f} is gone");
            assert!(!server_files(&r, &server).contains(&f.to_string()), "{f} is still on the server");
        }
        assert_eq!(git.run(&["ls-files", "--", "note.md", "keep.log"]).unwrap().stdout, "keep.log\nnote.md\n");
        assert_eq!(git.run(&["diff", "--cached", "--name-only"]).unwrap().stdout, "staged.txt\n");
        assert_eq!(git.run(&["status", "--porcelain", "--", "Thumbs.db"]).unwrap().stdout, "");
        // A second sync has nothing to untrack.
        let head = git.run(&["rev-parse", "HEAD"]).unwrap().stdout;
        git.sync(now()).unwrap();
        assert_eq!(git.run(&["rev-parse", "HEAD"]).unwrap().stdout, head);
    }

    #[test]
    fn owner_files_mark_open() {
        let r = repo();
        with_upstream(&r);
        let git = r.git();
        assert_eq!(git.open_files(), Ok(vec![]));
        for f in ["resources/attachments/Tracker.xlsx", "Document.docx", "sub/plan.ods", "sub/report.txt"] {
            std::fs::create_dir_all(r.notes.join(f).parent().unwrap()).unwrap();
            std::fs::write(r.notes.join(f), "x").unwrap();
        }
        commit_all(&git, "attachments");
        // Excel, Word (name shortened by two characters) and LibreOffice, each beside its file.
        for owner in ["resources/attachments/~$Tracker.xlsx", "~$cument.docx", "sub/.~lock.plan.ods#"] {
            std::fs::write(r.notes.join(owner), "owner").unwrap();
        }
        // An owner file in another folder than its file marks nothing.
        std::fs::write(r.notes.join("~$Tracker.xlsx"), "owner").unwrap();
        // An open file that was never committed does not count.
        std::fs::write(r.notes.join("new.xlsx"), "x").unwrap();
        std::fs::write(r.notes.join("~$new.xlsx"), "owner").unwrap();
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            git.open_files(),
            Ok(vec![
                pair("Document.docx", "~$cument.docx"),
                pair("resources/attachments/Tracker.xlsx", "resources/attachments/~$Tracker.xlsx"),
                pair("sub/plan.ods", "sub/.~lock.plan.ods#"),
            ])
        );
    }

    #[test]
    fn untracked_open_file_syncs() {
        let r = repo();
        let server = with_upstream(&r);
        let other = clone(&r, &server, "other");
        std::fs::write(other.join("20261202_090000-web.md"), "from the other machine").unwrap();
        commit_all(&r.git_in(&other), "other");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        std::fs::write(r.notes.join("new.xlsx"), "x").unwrap();
        std::fs::write(r.notes.join("~$new.xlsx"), "owner").unwrap();
        let git = r.git();
        git.sync(now()).unwrap();
        assert!(r.notes.join("20261202_090000-web.md").exists());
        assert!(!server_files(&r, &server).contains(&"~$new.xlsx".to_string()));
    }

    /// `notes` with a tracked `Tracker.xlsx` open in Excel, and a second clone of the server.
    fn open_tracker(r: &TestRepo) -> (PathBuf, PathBuf) {
        let server = with_upstream(r);
        let git = r.git();
        std::fs::write(r.notes.join("Tracker.xlsx"), "v1").unwrap();
        commit_all(&git, "tracker");
        git.run(&["push", "-q"]).unwrap();
        std::fs::write(r.notes.join("~$Tracker.xlsx"), "owner").unwrap();
        let other = clone(r, &server, "other");
        (server, other)
    }

    fn push_from(r: &TestRepo, other: &Path, file: &str, text: &str) {
        std::fs::write(other.join(file), text).unwrap();
        commit_all(&r.git_in(other), &format!("other {file}"));
        r.git_in(other).run(&["push", "-q"]).unwrap();
    }

    /// True when git ran a command that changes HEAD, the index or the work tree.
    fn writes(git: &Git) -> bool {
        git.log.borrow().iter().any(|a| ["pull", "push", "commit", "rebase", "merge", "reset", "checkout", "stash", "add", "rm"].contains(&a[0].as_str()) && a.get(1).is_none_or(|x| x != "list"))
    }

    #[test]
    fn open_file_stops_before_pull() {
        let r = repo();
        let (_server, other) = open_tracker(&r);
        push_from(&r, &other, "Tracker.xlsx", "v2");
        let git = r.git();
        let head = git.run(&["rev-parse", "HEAD"]).unwrap().stdout;
        git.log.borrow_mut().clear();
        let err = git.sync(now()).unwrap_err();
        assert_eq!(err, GitError::Open(vec![("Tracker.xlsx".into(), "~$Tracker.xlsx".into())]));
        assert!(git.log.borrow().iter().any(|a| a[0] == "fetch"), "{:?}", git.log.borrow());
        assert!(!writes(&git), "{:?}", git.log.borrow());
        assert_eq!(git.run(&["rev-parse", "HEAD"]).unwrap().stdout, head);
        assert_eq!(git.busy(), Ok(None));
        assert_eq!(std::fs::read_to_string(r.notes.join("Tracker.xlsx")).unwrap(), "v1");
        assert_eq!(git.run(&["status", "--porcelain"]).unwrap().stdout, "");
        let report = git.report(&err);
        assert_eq!((report.kind, report.title.as_str()), (crate::problem::Kind::FileOpen, "Tracker.xlsx is open in another program"));
        // Uncommitted changes to the open file stop it too when the server has news, as the autostash would rewrite it.
        let r = repo();
        let (_server, other) = open_tracker(&r);
        push_from(&r, &other, "20261202_090000-web.md", "from the other machine");
        std::fs::write(r.notes.join("Tracker.xlsx"), "edited").unwrap();
        let git = r.git();
        git.log.borrow_mut().clear();
        assert!(matches!(git.sync(now()), Err(GitError::Open(_))));
        assert!(!writes(&git), "{:?}", git.log.borrow());
        assert_eq!(std::fs::read_to_string(r.notes.join("Tracker.xlsx")).unwrap(), "edited");
    }

    #[test]
    fn open_file_untouched_syncs() {
        // The server changed only a note: the sync goes on and the open file stays as it is.
        let r = repo();
        let (server, other) = open_tracker(&r);
        push_from(&r, &other, "20261202_090000-web.md", "from the other machine");
        let git = r.git();
        git.sync(now()).unwrap();
        assert!(r.notes.join("20261202_090000-web.md").exists());
        assert_eq!(std::fs::read_to_string(r.notes.join("Tracker.xlsx")).unwrap(), "v1");
        // Nothing new on the server: a local commit of the open file is pushed, and local edits wait.
        std::fs::write(r.notes.join("Tracker.xlsx"), "v2").unwrap();
        commit_all(&git, "tracker v2");
        std::fs::write(r.notes.join("Tracker.xlsx"), "v3").unwrap();
        git.sync(now()).unwrap();
        let server_log = r.git_in(&server).run(&["log", "-1", "--format=%s", "main"]).unwrap().stdout;
        assert_eq!(server_log, "tracker v2\n");
        assert_eq!(std::fs::read_to_string(r.notes.join("Tracker.xlsx")).unwrap(), "v3");
    }

    #[test]
    fn nothing_to_pull_pushes_only() {
        let r = repo();
        let server = with_upstream(&r);
        let git = r.git();
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "from here").unwrap();
        commit_all(&git, "here");
        // An uncommitted change the autostash of a rebase would reset.
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "edited\n").unwrap();
        git.log.borrow_mut().clear();
        git.sync(now()).unwrap();
        let ran: Vec<String> = git.log.borrow().iter().map(|a| a[0].clone()).collect();
        assert!(ran.contains(&"fetch".to_string()) && ran.contains(&"push".to_string()), "{ran:?}");
        assert!(!ran.iter().any(|c| ["pull", "rebase", "stash", "reset", "merge"].contains(&c.as_str())), "{ran:?}");
        assert_eq!(git.run(&["stash", "list"]).unwrap().stdout, "");
        assert_eq!(std::fs::read_to_string(r.notes.join("20261201_090000-infra.md")).unwrap(), "edited\n");
        let server_log = r.git_in(&server).run(&["log", "-1", "--format=%s", "main"]).unwrap().stdout;
        assert_eq!(server_log, "here\n");
        let report = git.report(&GitError::Failed("x".into()));
        assert_eq!(report.state.check.as_deref(), Some("Before the pull: nothing new on the server, no pull"));
        // Another request starts without it.
        git.forget();
        assert_eq!(git.report(&GitError::Failed("x".into())).state.check, None);
    }

    #[test]
    fn locked_file_stops_before_pull() {
        let r = repo();
        let (_server, other) = open_tracker(&r);
        // Excel is closed, but another program holds the changed file: no owner file.
        std::fs::remove_file(r.notes.join("~$Tracker.xlsx")).unwrap();
        push_from(&r, &other, "20261202_090000-web.md", "from the other machine");
        std::fs::write(r.notes.join("Tracker.xlsx"), "edited").unwrap();
        let mut git = r.git();
        git.probe = |p| p.ends_with("Tracker.xlsx");
        git.log.borrow_mut().clear();
        let err = git.sync(now()).unwrap_err();
        assert_eq!(err, GitError::Open(vec![("Tracker.xlsx".into(), String::new())]));
        assert!(!writes(&git), "{:?}", git.log.borrow());
        let report = git.report(&err);
        assert_eq!(report.title, "Tracker.xlsx is open in another program");
        assert!(!steps(&report).contains("delete"), "{}", steps(&report));
        assert_eq!(report.state.check.as_deref(), Some("Before the pull: rewrites 20261202_090000-web.md, Tracker.xlsx; locked: Tracker.xlsx"));
        // A file the rebase does not rewrite is never probed into a stop.
        let r = repo();
        let (_server, other) = open_tracker(&r);
        std::fs::remove_file(r.notes.join("~$Tracker.xlsx")).unwrap();
        push_from(&r, &other, "20261202_090000-web.md", "from the other machine");
        let mut git = r.git();
        git.probe = |p| p.ends_with("Tracker.xlsx");
        git.sync(now()).unwrap();
    }

    #[test]
    fn sharing_violation_is_a_lock() {
        assert!(sharing_violation(Some(32), true) && sharing_violation(Some(33), true));
        assert!(!sharing_violation(Some(5), true) && !sharing_violation(Some(2), true) && !sharing_violation(None, true));
        assert!(!sharing_violation(Some(32), false) && !sharing_violation(Some(33), false));
        // On Linux and macOS nothing is locked.
        #[cfg(not(windows))]
        assert!(!locked(&std::env::temp_dir()));
    }

    #[test]
    fn ignore_write_failure_stops() {
        let r = repo();
        let server = with_upstream(&r);
        let git = r.git();
        let other = clone(&r, &server, "other");
        std::fs::write(other.join("20261202_090000-web.md"), "from the other machine").unwrap();
        commit_all(&r.git_in(&other), "other");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        // A folder named .gitignore can't be read or written as a file.
        std::fs::remove_file(r.notes.join(".gitignore")).unwrap();
        std::fs::create_dir(r.notes.join(".gitignore")).unwrap();
        git.log.borrow_mut().clear();
        let err = git.sync(now()).unwrap_err();
        assert!(err.to_string().starts_with("Can't write .gitignore: "), "{err}");
        assert!(!changes_anything(&git), "{:?}", git.log.borrow());
        assert!(!r.notes.join("20261202_090000-web.md").exists());
        let report = git.report(&err);
        assert_eq!(report.kind, crate::problem::Kind::Unknown);
        assert_eq!(report.title, err.to_string());
    }

    /// A second clone of the server, with a test user.
    pub(crate) fn clone(r: &TestRepo, server: &Path, name: &str) -> PathBuf {
        let dir = r.tmp.path().join(name);
        r.git_in(r.tmp.path()).run(&["clone", "-q", server.to_str().unwrap(), dir.to_str().unwrap()]).unwrap();
        let git = r.git_in(&dir);
        git.run(&["config", "user.name", "Other"]).unwrap();
        git.run(&["config", "user.email", "other@example.org"]).unwrap();
        dir
    }

    fn commit_all(git: &Git, message: &str) {
        git.run(&["add", "-A"]).unwrap();
        git.run(&["commit", "-q", "-m", message]).unwrap();
    }

    pub(crate) fn now() -> chrono::NaiveDateTime {
        ts("20261211_120000")
    }

    #[test]
    fn no_upstream_no_push() {
        let r = repo();
        let server = r.tmp.path().join("server.git");
        r.git_in(r.tmp.path()).run(&["init", "-q", "--bare", "-b", "main", server.to_str().unwrap()]).unwrap();
        let git = r.git();
        git.run(&["remote", "add", "origin", server.to_str().unwrap()]).unwrap();
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "x").unwrap();
        commit_all(&git, "local");
        let err = git.sync(now()).unwrap_err();
        assert_eq!(err.to_string(), "No upstream for branch main: run git push -u once");
        let report = git.report(&err);
        assert_eq!(report.kind, crate::problem::Kind::NoUpstream);
        assert_eq!(report.title, "No upstream for branch main: run git push -u once");
        assert!(!r.git_in(&server).output(&["rev-parse", "-q", "--verify", "main"]).unwrap().ok());
    }

    #[test]
    fn pull_then_push_to_upstream() {
        let r = repo();
        let server = with_upstream(&r);
        let other = clone(&r, &server, "other");
        std::fs::write(other.join("20261202_090000-web.md"), "from the other machine").unwrap();
        commit_all(&r.git_in(&other), "other");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        let git = r.git();
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "from here").unwrap();
        commit_all(&git, "here");
        let synced = git.sync(now()).unwrap();
        assert_eq!(std::fs::read_to_string(r.notes.join("20261202_090000-web.md")).unwrap(), "from the other machine");
        assert!(synced.changed.contains(&"20261202_090000-web.md".to_string()), "{synced:?}");
        let server_log = r.git_in(&server).run(&["log", "--format=%s", "main"]).unwrap().stdout;
        assert_eq!(server_log, "here\nother\nfirst\n");
        // History stays a line: no merge commit.
        assert_eq!(git.run(&["rev-list", "--merges", "HEAD"]).unwrap().stdout, "");
    }

    #[test]
    fn offline_keeps_local_commits() {
        let r = repo();
        with_upstream(&r);
        let git = r.git();
        git.run(&["remote", "set-url", "origin", r.tmp.path().join("gone.git").to_str().unwrap()]).unwrap();
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "from here").unwrap();
        commit_all(&git, "here");
        let err = git.sync(now()).unwrap_err();
        let GitError::Failed(line) = &err else { panic!("{err:?}") };
        assert!(line.contains("gone.git"), "{line}");
        assert_eq!(last_commit(&git).0, "here");
        assert_eq!(git.busy(), Ok(None));
    }

    #[test]
    fn pull_delete_goes_to_trash() {
        let r = repo();
        let server = with_upstream(&r);
        let other = clone(&r, &server, "other");
        let og = r.git_in(&other);
        og.run(&["rm", "-q", "20261201_090000-infra.md"]).unwrap();
        og.run(&["commit", "-q", "-m", "delete"]).unwrap();
        og.run(&["push", "-q"]).unwrap();
        let synced = r.git().sync(now()).unwrap();
        assert!(!r.notes.join("20261201_090000-infra.md").exists());
        assert_eq!(std::fs::read_to_string(r.notes.join(".trash/20261201_090000-infra.md")).unwrap(), "first\n");
        assert_eq!(synced.trashed, vec!["20261201_090000-infra.md".to_string()]);
        assert!(!r.notes.join(".trash/.syspad-pulled").exists());
    }

    /// Argument lists syspad must never run.
    pub(crate) fn destructive(args: &[String]) -> bool {
        let has = |a: &str| args.iter().any(|x| x == a);
        let at = |i: usize, a: &str| args.get(i).is_some_and(|x| x == a);
        has("--force")
            || has("-f") && at(0, "push")
            || at(0, "reset") && has("--hard")
            || at(0, "remote") && ["add", "set-url", "remove", "rm", "rename"].iter().any(|s| at(1, s))
            || at(0, "branch") && (has("-D") || has("--delete"))
            || at(0, "push") && (has("--delete") || has("-d"))
    }

    #[test]
    fn no_destructive_commands() {
        let r = repo();
        let server = with_upstream(&r);
        let other = clone(&r, &server, "other");
        std::fs::write(other.join("20261202_090000-web.md"), "x").unwrap();
        commit_all(&r.git_in(&other), "other");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        let git = r.git();
        git.inspect().unwrap();
        git.setup().unwrap();
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "y").unwrap();
        git.commit(&["20261203_090000-ops.md".into()], "syspad: save x").unwrap();
        git.sync(now()).unwrap();
        let log = git.log.borrow();
        assert!(log.iter().any(|a| a[0] == "push"));
        assert!(log.iter().any(|a| a[0] == "pull"));
        let bad: Vec<_> = log.iter().filter(|a| destructive(a)).collect();
        assert!(bad.is_empty(), "{bad:?}");
        assert!(destructive(&["push".into(), "--force".into()]) && destructive(&["remote".into(), "add".into()]));
    }

    /// The same note changed on both clones; the other one pushed first.
    fn conflict(r: &TestRepo, file: &str) -> PathBuf {
        let server = with_upstream(r);
        let other = clone(r, &server, "other");
        std::fs::write(other.join(file), "remote text\n").unwrap();
        commit_all(&r.git_in(&other), "remote change");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        std::fs::write(r.notes.join(file), "local text\n").unwrap();
        commit_all(&r.git(), "local change");
        server
    }

    const NOTE: &str = "20261201_090000-infra.md";

    #[test]
    fn conflict_aborts_rebase() {
        let r = repo();
        conflict(&r, NOTE);
        let git = r.git();
        git.sync(now()).unwrap();
        assert_eq!(git.busy(), Ok(None));
        assert!(git.log.borrow().iter().any(|a| a[..2] == ["rebase".to_string(), "--abort".to_string()]));
        assert_eq!(git.run(&["status", "--porcelain"]).unwrap().stdout, "");
    }

    #[test]
    fn conflict_keeps_both() {
        let r = repo();
        let server = conflict(&r, NOTE);
        let git = r.git();
        let synced = git.sync(now()).unwrap();
        let copy = "20261211_120000-infra.md";
        assert_eq!(synced.conflicts, vec![(NOTE.to_string(), copy.to_string())]);
        assert_eq!(std::fs::read_to_string(r.notes.join(NOTE)).unwrap(), "remote text\n");
        assert_eq!(std::fs::read_to_string(r.notes.join(copy)).unwrap(), "local text\n");
        let server_files = r.git_in(&server).run(&["ls-tree", "--name-only", "main"]).unwrap().stdout;
        assert_eq!(server_files, format!(".gitignore\n{NOTE}\n{copy}\n"));
        let bad: Vec<_> = git.log.borrow().iter().filter(|a| destructive(a)).cloned().collect();
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn conflict_commit_message() {
        let r = repo();
        conflict(&r, NOTE);
        let git = r.git();
        git.sync(now()).unwrap();
        assert_eq!(last_commit(&git).0, format!("syspad: keep both {NOTE}"));
        assert_eq!(git.run(&["rev-list", "--count", "--merges", "HEAD"]).unwrap().stdout.trim(), "1");
    }

    #[test]
    fn deleted_here_changed_there_takes_their_text() {
        let r = repo();
        let server = with_upstream(&r);
        let other = clone(&r, &server, "other");
        std::fs::write(other.join(NOTE), "remote text\n").unwrap();
        commit_all(&r.git_in(&other), "remote change");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        let git = r.git();
        git.run(&["rm", "-q", NOTE]).unwrap();
        git.run(&["commit", "-q", "-m", "local delete"]).unwrap();
        let synced = git.sync(now()).unwrap();
        assert_eq!(synced.conflicts, vec![(NOTE.to_string(), String::new())]);
        assert_eq!(std::fs::read_to_string(r.notes.join(NOTE)).unwrap(), "remote text\n");
    }

    #[test]
    fn conflict_outside_notes_stops() {
        let r = repo();
        conflict(&r, "todo.txt");
        let git = r.git();
        let err = git.sync(now()).unwrap_err();
        assert_eq!(err.to_string(), "Sync stopped: resolve the conflict in todo.txt with git");
        assert_eq!(git.busy(), Ok(None));
        assert_eq!(last_commit(&git).0, "local change");
        assert_eq!(std::fs::read_to_string(r.notes.join("todo.txt")).unwrap(), "local text\n");
    }

    /// Events of the worker until `done` holds for one, at most 30 seconds.
    pub(crate) fn wait_for(worker: &Worker, done: impl Fn(&Event) -> bool) -> Vec<Event> {
        let end = Instant::now() + Duration::from_secs(30);
        let mut all = Vec::new();
        while !all.iter().any(&done) {
            assert!(Instant::now() < end, "no such event: {all:?}");
            all.extend(worker.events());
            std::thread::sleep(Duration::from_millis(10));
        }
        all
    }

    #[test]
    fn one_sync_at_a_time() {
        let r = repo();
        with_upstream(&r);
        let woke = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let w = woke.clone();
        let worker = Worker::start(r.git(), move || {
            w.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        });
        for _ in 0..3 {
            worker.send(Request::Sync);
        }
        let mut events = wait_for(&worker, |e| matches!(e, Event::Synced { .. }));
        std::thread::sleep(Duration::from_millis(300));
        events.extend(worker.events());
        assert_eq!(events.iter().filter(|e| **e == Event::Syncing).count(), 1, "{events:?}");
        assert!(woke.load(std::sync::atomic::Ordering::SeqCst) >= 2);
    }

    #[test]
    fn requests_run_in_order() {
        let r = repo();
        with_upstream(&r);
        let worker = Worker::start(r.git(), || {});
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "x").unwrap();
        worker.send(Request::Inspect);
        worker.send(Request::Commit { paths: vec!["20261203_090000-ops.md".into()], message: "syspad: save x".into(), file: "x".into() });
        worker.send(Request::Sync);
        let events = wait_for(&worker, |e| matches!(e, Event::Synced { .. } | Event::NotSynced(_)));
        assert!(matches!(&events[0], Event::Inspected(Ok(repo)) if repo.branch == "main"), "{events:?}");
        assert_eq!(events[1], Event::Committed { file: "x".into(), result: Ok(true) });
        assert_eq!(events[2], Event::Syncing);
        assert!(matches!(events[3], Event::Synced { .. }), "{events:?}");
    }

    #[test]
    fn new_timeout_applies_to_the_next_request() {
        let r = repo();
        with_upstream(&r);
        let worker = Worker::start(r.git(), || {});
        worker.send(Request::SetTimeout(Duration::ZERO));
        worker.send(Request::Sync);
        let events = wait_for(&worker, |e| matches!(e, Event::Synced { .. } | Event::NotSynced(_)));
        assert!(matches!(events.last(), Some(Event::NotSynced(GitError::TimedOut(_)))), "{events:?}");
    }

    #[test]
    fn commands_never_prompt() {
        let r = repo();
        let git = r.git();
        let c = git.command(&["pull"], true);
        let envs: Vec<_> = c.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned()))).collect();
        let get = |k: &str| envs.iter().find(|(n, _)| n == k).and_then(|(_, v)| v.clone());
        assert_eq!(get("GIT_TERMINAL_PROMPT").as_deref(), Some("0"));
        assert_eq!(get("GIT_SSH_COMMAND").as_deref(), Some("ssh -o BatchMode=yes"));
        assert!(git.command(&["pull"], false).get_envs().all(|(k, _)| k != "GIT_SSH_COMMAND"));
    }

    #[test]
    fn user_ssh_setting_is_kept() {
        let none = |_: &str| None;
        assert!(!user_ssh(none, None));
        assert!(user_ssh(|k: &str| (k == "GIT_SSH").then(|| "plink".into()), None));
        assert!(user_ssh(|k: &str| (k == "GIT_SSH_COMMAND").then(|| "ssh -i key".into()), None));
        assert!(user_ssh(none, Some("plink -batch\n")));
        assert!(!user_ssh(none, Some("")));
    }

    #[test]
    fn core_ssh_command_turns_off_batch_ssh() {
        let r = repo();
        assert_eq!(r.git().batch_ssh(), Ok(true));
        r.git().run(&["config", "core.sshCommand", "plink -batch"]).unwrap();
        assert_eq!(r.git().batch_ssh(), Ok(false));
    }

    #[test]
    fn missing_git_is_reported() {
        let r = repo();
        let git = Git::new(r.notes.clone(), Options { program: "syspad-no-such-git".into(), env: vec![] }, Duration::from_secs(5));
        assert_eq!(git.run(&["status"]), Err(GitError::Missing));
        assert_eq!(GitError::Missing.to_string(), "git not found: install git to sync notes");
    }

    #[test]
    fn missing_notes_folder_is_not_missing_git() {
        let r = repo();
        let dir = r.notes.join("not-created-yet");
        let git = Git::new(dir.clone(), r.options(), Duration::from_secs(5));
        assert_eq!(git.inspect(), Err(GitError::NotRepo(dir)));
    }

    /// An empty bare repository as a server.
    pub(crate) fn server(r: &TestRepo, name: &str) -> PathBuf {
        let server = r.tmp.path().join(name);
        r.git_in(r.tmp.path()).run(&["init", "-q", "--bare", "-b", "main", server.to_str().unwrap()]).unwrap();
        server
    }

    /// A folder with one note and no repository.
    pub(crate) fn plain(r: &TestRepo) -> PathBuf {
        let dir = r.tmp.path().join("plain");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("20261205_090000-db.md"), "local\n").unwrap();
        dir
    }

    const ME: Option<(&str, &str)> = Some(("Test", "test@example.org"));

    fn server_files(r: &TestRepo, server: &Path) -> Vec<String> {
        lines(r.git_in(server).run(&["ls-tree", "-r", "--name-only", "main"]).unwrap())
    }

    #[test]
    fn folder_inside_another_repo_is_refused() {
        let r = repo();
        let inner = r.notes.join("inner");
        std::fs::create_dir(&inner).unwrap();
        // git may spell the top folder another way, such as C:/ on Windows.
        let same = |a: &Path, b: &Path| a.canonicalize().unwrap() == b.canonicalize().unwrap();
        let refused = |result: Result<(), GitError>| match result {
            Err(GitError::InsideRepo { dir, top }) => dir == inner && same(&top, &r.notes),
            _ => false,
        };
        let git = r.git_in(&inner);
        assert!(refused(git.inspect().map(drop)));
        assert!(refused(git.check().map(drop)));
        assert!(refused(git.connect("git@example.org:me/notes.git", ME, &[]).map(drop)));
        // No nested repository was made.
        assert!(!inner.join(".git").exists());
        let text = GitError::InsideRepo { dir: inner.clone(), top: r.notes.clone() }.to_string();
        assert!(text.starts_with(&format!("The notes folder {} is inside the git repository {}", inner.display(), r.notes.display())), "{text}");
    }

    #[test]
    fn check_of_a_new_folder() {
        let r = repo();
        let dir = r.tmp.path().join("new");
        let check = r.git_in(&dir).check().unwrap();
        assert!(check.version.starts_with("git version"), "{}", check.version);
        assert_eq!((check.repo, check.remote, check.identity), (None, None, false));
        assert!(dir.is_dir());
    }

    #[test]
    fn check_offers_the_remote_without_upstream() {
        let r = repo();
        r.git().run(&["remote", "add", "origin", "git@example.org:me/notes.git"]).unwrap();
        let check = r.git().check().unwrap();
        assert_eq!(check.remote.as_deref(), Some("git@example.org:me/notes.git"));
        assert!(check.identity);
        r.git().run(&["remote", "remove", "origin"]).unwrap();
        with_upstream(&r);
        assert_eq!(r.git().check().unwrap().remote, None);
    }

    #[test]
    fn connect_plain_folder_to_empty_server() {
        let r = repo();
        let server = server(&r, "empty.git");
        let dir = plain(&r);
        std::fs::write(dir.join("20261205_100000-db.md"), "password=hunter2\n").unwrap();
        let skip = vec!["20261205_100000-db.md".to_string()];
        let repo = r.git_in(&dir).connect(server.to_str().unwrap(), ME, &skip).unwrap();
        assert_eq!(repo.branch, "main");
        assert_eq!(repo.upstream.unwrap().url, server.to_str().unwrap());
        assert_eq!(server_files(&r, &server), vec![".gitattributes", ".gitignore", "20261205_090000-db.md"]);
        assert_eq!(std::fs::read_to_string(dir.join("20261205_100000-db.md")).unwrap(), "password=hunter2\n");
    }

    #[test]
    fn connect_plain_folder_to_server_with_notes() {
        let r = repo();
        let server = with_upstream(&r);
        let dir = plain(&r);
        let git = r.git_in(&dir);
        git.connect(server.to_str().unwrap(), ME, &[]).unwrap();
        // The server's note came in, the local one stayed and is committed.
        assert_eq!(std::fs::read_to_string(dir.join("20261201_090000-infra.md")).unwrap(), "first\n");
        assert_eq!(std::fs::read_to_string(dir.join("20261205_090000-db.md")).unwrap(), "local\n");
        assert_eq!(git.run(&["status", "--porcelain"]).unwrap().stdout, "");
        assert_eq!(last_commit(&git).0, CONNECT_MESSAGE);
        git.sync(now()).unwrap();
        assert_eq!(server_files(&r, &server), vec![".gitattributes", ".gitignore", "20261201_090000-infra.md", "20261205_090000-db.md"]);
    }

    #[test]
    fn connect_publishes_a_branch_without_upstream() {
        let r = repo();
        let server = server(&r, "empty.git");
        let git = r.git();
        git.run(&["remote", "add", "origin", server.to_str().unwrap()]).unwrap();
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "first\n").unwrap();
        let repo = git.connect("", None, &[]).unwrap();
        assert_eq!(repo.upstream.unwrap().remote, "origin");
        assert!(server_files(&r, &server).contains(&"20261201_090000-infra.md".to_string()));
    }

    #[test]
    fn connect_keeps_the_remote_of_the_user() {
        let r = repo();
        r.git().run(&["remote", "add", "origin", "git@example.org:me/notes.git"]).unwrap();
        let err = r.git().connect("git@example.org:other.git", None, &[]).unwrap_err();
        assert_eq!(err.to_string(), "The remote origin of this repository is git@example.org:me/notes.git");
    }

    #[test]
    fn connect_to_a_wrong_address_fails() {
        let r = repo();
        let missing = r.tmp.path().join("missing.git");
        let err = r.git().connect(missing.to_str().unwrap(), None, &[]).unwrap_err();
        assert!(matches!(err, GitError::Failed(_)), "{err:?}");
        assert_eq!(r.git().inspect().unwrap().upstream, None);
    }

    #[test]
    fn failure_gives_the_first_error_line() {
        let r = repo();
        let err = r.git().run(&["checkout", "no-such-branch"]).unwrap_err();
        let GitError::Failed(line) = err else { panic!("{err:?}") };
        assert!(line.starts_with("error: pathspec 'no-such-branch'"), "{line}");
    }

    #[test]
    fn no_prompt_waits() {
        let r = repo();
        let git = r.git();
        git.run(&["remote", "add", "origin", "ssh://nobody@127.0.0.1:9/notes.git"]).unwrap();
        let start = Instant::now();
        let err = git.run(&["ls-remote", "origin"]).unwrap_err();
        assert!(matches!(err, GitError::Failed(_)), "{err:?}");
        assert!(start.elapsed() < Duration::from_secs(25));
    }

    #[cfg(unix)]
    #[test]
    fn slow_git_times_out() {
        use std::os::unix::fs::PermissionsExt;
        let r = repo();
        let fake = r.tmp.path().join("slow-git");
        std::fs::write(&fake, "#!/bin/sh\nsleep 30\n").unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let options = Options { program: fake.into(), env: vec![] };
        let git = Git::new(r.notes.clone(), options, Duration::from_millis(500));
        git.batch_ssh.set(true).unwrap();
        let start = Instant::now();
        let err = git.run(&["pull", "--rebase"]).unwrap_err();
        assert_eq!(err, GitError::TimedOut("pull".into()));
        assert_eq!(err.to_string(), "git pull timed out");
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    /// The notes folder with its remote gone, and a local commit to push.
    fn offline(r: &TestRepo) -> Git {
        with_upstream(r);
        let git = r.git();
        git.run(&["remote", "set-url", "origin", r.tmp.path().join("gone.git").to_str().unwrap()]).unwrap();
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "from here").unwrap();
        commit_all(&git, "here");
        git
    }

    #[test]
    fn report_keeps_full_output() {
        let r = repo();
        let git = offline(&r);
        let err = git.sync(now()).unwrap_err();
        let report = git.report(&err);
        // The fetch before the pull is the command that fails offline.
        let fetch = report.runs.iter().find(|ran| ran.args[0] == "fetch").expect("fetch is kept");
        assert!(matches!(fetch.code, Some(c) if c != 0), "{:?}", fetch.code);
        assert!(fetch.stderr.contains("gone.git") && fetch.stderr.lines().count() > 1, "{}", fetch.stderr);
        assert_eq!(report.state.branch, "main");
        assert!(report.state.on_branch);
        assert!(report.state.git_version.starts_with("git version"), "{}", report.state.git_version);
        assert_eq!(report.notes_dir, r.notes);
        assert!(report.at.is_some());
    }

    #[test]
    fn worker_sends_the_report() {
        let r = repo();
        offline(&r);
        let worker = Worker::start(r.git(), || {});
        worker.send(Request::Sync);
        let events = wait_for(&worker, |e| matches!(e, Event::Problem(_)));
        let i = events.iter().position(|e| matches!(e, Event::NotSynced(_))).expect("NotSynced first");
        assert!(matches!(events[i + 1], Event::Problem(_)), "{events:?}");
    }

    #[test]
    fn autostash_is_reported() {
        let r = repo();
        let git = offline(&r);
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "changed\n").unwrap();
        let sha = git.run(&["stash", "create"]).unwrap().stdout.trim().to_string();
        git.run(&["stash", "store", "-m", "autostash", &sha]).unwrap();
        let err = git.sync(now()).unwrap_err();
        let report = git.report(&err);
        assert_eq!(report.state.autostash, vec!["stash@{0}: autostash".to_string()]);
        let text = format!("{}\n{}", report.why, report.steps.join("\n"));
        assert!(text.contains("saved in the git stash") && text.contains("git stash show -p stash@{0}") && text.contains("git stash pop"), "{text}");
    }

    #[test]
    fn missing_identity_is_reported() {
        let r = repo();
        let git = r.git();
        git.run(&["config", "--unset", "user.name"]).unwrap();
        git.run(&["config", "--unset", "user.email"]).unwrap();
        git.run(&["config", "user.useConfigOnly", "true"]).unwrap();
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "x").unwrap();
        let err = git.commit(&["20261203_090000-ops.md".into()], "syspad: save x").unwrap_err();
        assert_eq!(git.report(&err).kind, crate::problem::Kind::Identity);
    }

    #[test]
    fn index_lock_is_reported() {
        let r = repo();
        let git = r.git();
        let lock = r.notes.join(".git/index.lock");
        std::fs::write(&lock, "").unwrap();
        std::fs::write(r.notes.join("20261203_090000-ops.md"), "x").unwrap();
        let err = git.commit(&["20261203_090000-ops.md".into()], "syspad: save x").unwrap_err();
        let report = git.report(&err);
        assert_eq!(report.kind, crate::problem::Kind::Lock);
        assert!(report.files[0].ends_with("index.lock"), "{:?}", report.files);
        assert!(report.state.lock.as_ref().is_some_and(|(f, _)| f.ends_with("index.lock")));
    }

    #[test]
    fn failure_leaves_repo_as_is() {
        let r = repo();
        let git = offline(&r);
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "changed\n").unwrap();
        let look = |git: &Git| {
            ["rev-parse HEAD", "symbolic-ref HEAD", "status --porcelain", "stash list", "diff --cached --name-only"]
                .map(|c| git.output(&c.split(' ').collect::<Vec<_>>()).unwrap().stdout)
        };
        let before = look(&git);
        let err = git.sync(now()).unwrap_err();
        git.report(&err);
        assert_eq!(look(&git), before);
    }

    #[test]
    fn commands_run_in_english() {
        let r = repo();
        let c = r.git().command(&["pull"], false);
        let get = |k: &str| c.get_envs().find(|(n, _)| *n == k).and_then(|(_, v)| v.map(|v| v.to_string_lossy().into_owned()));
        assert_eq!(get("LC_ALL").as_deref(), Some("C"));
        assert_eq!(get("LANGUAGE").as_deref(), Some("C"));
    }

    /// Leaves an unfinished rebase behind, as a sync that stopped half-way does.
    fn leftover_rebase(r: &TestRepo) -> Git {
        with_upstream(r);
        let git = r.git();
        let dir = git.run(&["rev-parse", "--git-path", "rebase-merge"]).unwrap().stdout.trim().to_string();
        std::fs::create_dir_all(r.notes.join(&dir)).unwrap();
        std::fs::write(r.notes.join(dir).join("head-name"), "refs/heads/main\n").unwrap();
        git
    }

    fn steps(report: &crate::problem::Report) -> String {
        report.steps.join("\n")
    }

    /// Commands that change the repository or talk to the server.
    fn changes_anything(git: &Git) -> bool {
        let read_only = |a: &[String]| a[0] == "stash" && a.get(1).is_some_and(|x| x == "list");
        git.log.borrow().iter().any(|a| !read_only(a) && ["pull", "push", "fetch", "commit", "rebase", "merge", "reset", "checkout", "stash", "add"].contains(&a[0].as_str()))
    }

    #[test]
    fn leftover_rebase_is_reported() {
        let r = repo();
        let git = leftover_rebase(&r);
        git.log.borrow_mut().clear();
        let err = git.sync(now()).unwrap_err();
        let report = git.report(&err);
        assert!(!changes_anything(&git), "{:?}", git.log.borrow());
        assert_eq!(report.kind, crate::problem::Kind::LeftoverState);
        assert_eq!(report.title, "An unfinished git rebase blocks sync");
    }

    #[test]
    fn leftover_on_branch_says_quit() {
        let r = repo();
        let git = leftover_rebase(&r);
        let report = git.report(&git.sync(now()).unwrap_err());
        assert!(report.why.contains("HEAD is on branch main"), "{}", report.why);
        assert!(steps(&report).contains("git rebase --quit"), "{}", steps(&report));
        assert!(!steps(&report).contains("--abort"), "{}", steps(&report));
    }

    #[test]
    fn leftover_detached_explains() {
        let r = repo();
        let git = leftover_rebase(&r);
        git.run(&["checkout", "-q", "--detach"]).unwrap();
        let report = git.report(&git.sync(now()).unwrap_err());
        assert_eq!(report.kind, crate::problem::Kind::LeftoverState);
        assert!(report.why.contains("HEAD is detached"), "{}", report.why);
        assert!(steps(&report).contains("git log --oneline -5 main"), "{}", steps(&report));
    }

    #[test]
    fn leftover_with_changes_backs_up_first() {
        let r = repo();
        let git = leftover_rebase(&r);
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "changed\n").unwrap();
        let report = git.report(&git.sync(now()).unwrap_err());
        assert!(report.steps[0].starts_with("Back up") && report.steps[0].contains("20261201_090000-infra.md"), "{}", steps(&report));
    }

    #[test]
    fn detached_head_is_reported() {
        let r = repo();
        with_upstream(&r);
        let git = r.git();
        git.run(&["checkout", "-q", "--detach"]).unwrap();
        git.log.borrow_mut().clear();
        let err = git.sync(now()).unwrap_err();
        assert!(!changes_anything(&git), "{:?}", git.log.borrow());
        assert_eq!(err, GitError::Detached);
        let report = git.report(&err);
        assert_eq!(report.kind, crate::problem::Kind::DetachedHead);
        assert_eq!(report.title, "No branch is checked out");
        assert!(steps(&report).contains("git switch"), "{}", steps(&report));
    }

    #[cfg(unix)]
    #[test]
    fn failed_abort_names_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let r = repo();
        let server = with_upstream(&r);
        // The server has news, so the sync pulls.
        let other = clone(&r, &server, "other");
        std::fs::write(other.join("20261202_090000-web.md"), "from the other machine").unwrap();
        commit_all(&r.git_in(&other), "other");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        // A git whose pull stops half-way and whose abort can't write a file, as with Excel on Windows.
        let fake = r.tmp.path().join("locked-git");
        let script = "#!/bin/sh\n\
case \"$1 $2\" in\n\
'pull -q') mkdir -p .git/rebase-merge; echo 'error: could not apply 1234abc... local' >&2; exit 1;;\n\
'rebase --abort') echo \"error: unable to unlink old 'resources/attachments/a.xlsx': Permission denied\" >&2; echo 'fatal: Could not reset index file to revision' >&2; exit 128;;\n\
esac\n\
exec git \"$@\"\n";
        std::fs::write(&fake, script).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut options = r.options();
        options.program = fake.into();
        let git = Git::new(r.notes.clone(), options, Duration::from_secs(30));
        let err = git.sync(now()).unwrap_err();
        let report = git.report(&err);
        assert_eq!(report.kind, crate::problem::Kind::AbortFailed);
        let commands: Vec<String> = report.runs.iter().map(|ran| ran.args[..2].join(" ")).collect();
        assert!(commands.contains(&"pull -q".to_string()) && commands.contains(&"rebase --abort".to_string()), "{commands:?}");
        assert_eq!(report.files, vec!["resources/attachments/a.xlsx".to_string()]);
    }

    #[test]
    fn conflict_outside_notes_explains() {
        let r = repo();
        let server = with_upstream(&r);
        let other = clone(&r, &server, "other");
        let files = [".gitignore", "resources/attachments/t.xlsx"];
        for f in files {
            std::fs::create_dir_all(other.join(f).parent().unwrap()).unwrap();
            std::fs::write(other.join(f), "remote\n").unwrap();
        }
        commit_all(&r.git_in(&other), "remote change");
        r.git_in(&other).run(&["push", "-q"]).unwrap();
        for f in files {
            std::fs::create_dir_all(r.notes.join(f).parent().unwrap()).unwrap();
            std::fs::write(r.notes.join(f), "local\n").unwrap();
        }
        commit_all(&r.git(), "local change");
        let git = r.git();
        let report = git.report(&git.sync(now()).unwrap_err());
        assert_eq!(report.kind, crate::problem::Kind::ConflictFile);
        assert_eq!(report.files, files.map(String::from).to_vec());
        let text = steps(&report);
        assert!(text.contains("git checkout --theirs -- resources/attachments/t.xlsx") && text.contains("git checkout --ours -- resources/attachments/t.xlsx"), "{text}");
        assert_eq!(git.busy(), Ok(None));
    }

    #[test]
    fn quit_keeps_files_and_syncs() {
        let r = repo();
        let git = leftover_rebase(&r);
        std::fs::write(r.notes.join("20261201_090000-infra.md"), "changed\n").unwrap();
        let report = git.report(&git.sync(now()).unwrap_err());
        assert_eq!(report.fixes, vec![crate::problem::Fix::Quit("rebase")]);
        git.fix(&report.fixes[0], None).unwrap();
        assert!(git.log.borrow().iter().any(|a| a[..] == ["rebase".to_string(), "--quit".to_string()]));
        assert_eq!(git.busy(), Ok(None));
        git.sync(now()).unwrap();
        assert_eq!(std::fs::read_to_string(r.notes.join("20261201_090000-infra.md")).unwrap(), "changed\n");
    }

    #[test]
    fn old_lock_is_removed() {
        let r = repo();
        let git = Git::new(r.notes.clone(), r.options(), Duration::from_secs(10));
        let lock = r.notes.join(".git/index.lock");
        std::fs::write(&lock, "").unwrap();
        let fix = crate::problem::Fix::RemoveLock(lock.display().to_string());
        // A recent lock may belong to a git that still runs.
        assert!(git.fix(&fix, None).is_err());
        assert!(lock.exists());
        let old = std::time::SystemTime::now() - Duration::from_secs(60);
        std::fs::File::options().write(true).open(&lock).unwrap().set_modified(old).unwrap();
        git.fix(&fix, None).unwrap();
        assert!(!lock.exists());
        assert!(r.notes.join(".git/HEAD").exists());
    }

    #[test]
    fn identity_is_set_locally() {
        let r = repo();
        let git = r.git();
        git.run(&["config", "--unset", "user.name"]).unwrap();
        git.run(&["config", "--unset", "user.email"]).unwrap();
        git.fix(&crate::problem::Fix::SetIdentity, Some(("Ana", "ana@example.com"))).unwrap();
        assert_eq!(git.config("user.name"), Ok(Some("Ana".into())));
        assert_eq!(git.run(&["config", "--local", "user.email"]).unwrap().stdout.trim(), "ana@example.com");
        assert!(git.log.borrow().iter().all(|a| !a.contains(&"--global".to_string())));
        assert!(git.fix(&crate::problem::Fix::SetIdentity, Some(("Ana", "ana"))).is_err());
        assert!(git.fix(&crate::problem::Fix::SetIdentity, Some((" ", "ana@example.com"))).is_err());
    }

    #[test]
    fn failed_fix_gets_report() {
        let r = repo();
        with_upstream(&r);
        let worker = Worker::start(r.git(), || {});
        worker.send(Request::Fix { fix: crate::problem::Fix::Quit("rebase"), identity: None });
        let events = wait_for(&worker, |e| matches!(e, Event::Problem(_)));
        assert!(events.iter().any(|e| matches!(e, Event::Fixed(Err(_)))), "{events:?}");
        let Some(Event::Problem(report)) = events.last() else { panic!("{events:?}") };
        assert_eq!(report.runs[0].args, vec!["rebase".to_string(), "--quit".to_string()]);
    }
}

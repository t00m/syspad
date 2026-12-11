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
    NoUpstream(String),
    /// The repository is in a merge, rebase or cherry-pick.
    Busy(&'static str),
    /// A conflict in a file that is not a note.
    Stopped(String),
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
            GitError::NoUpstream(branch) => write!(f, "No upstream for branch {branch}: run git push -u once"),
            GitError::Busy(state) => write!(f, "Repository needs attention: {state}"),
            GitError::Stopped(file) => write!(f, "Sync stopped: resolve the conflict in {file} with git"),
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
        c.env("LC_ALL", "C").env("LANGUAGE", "");
        if batch_ssh {
            c.env("GIT_SSH_COMMAND", BATCH_SSH);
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
                return Err(GitError::TimedOut(name(args)));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Runs git; a non-zero exit is an error with git's first error line.
    pub fn run(&self, args: &[&str]) -> Result<Out, GitError> {
        let out = self.output(args)?;
        if out.ok() { Ok(out) } else { Err(GitError::Failed(first_line(&out, args))) }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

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
        r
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
}

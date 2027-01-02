//! One window per notes folder. A second start hands its work to the window that is open.
//!
//! The open window listens on a local port. A lock file, named after the notes folder, holds
//! the port and a random token. The lock file lives in a folder of the user, not in the notes
//! folder, because the notes folder may be synced to other computers.

use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Longest message a window accepts.
const MAX_MESSAGE: u64 = 1024 * 1024;
/// How long a start waits for the open window to answer.
const ANSWER_WAIT: Duration = Duration::from_secs(3);
/// Longest wait to reach a window. The system answers for a live one at once; on Windows,
/// a port nobody listens on takes about two seconds to refuse, which would delay each start.
const CONNECT_WAIT: Duration = Duration::from_millis(500);
const HELLO: &str = "syspad 1";

/// Work for the window that is open.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// Come to the front.
    Show,
    /// Open these notes, saved by the new start, and show the reports in the `Import` dialog.
    Open { notes: Vec<String>, reports: Vec<String> },
    /// Open the file picker; the notes get this project.
    Pick(String),
    /// Start a new note with this project, from this template if there is one.
    New { project: String, template: Option<String> },
    /// Open the note with this file name.
    Note(String),
    /// Edit these files where they are. Full paths.
    Edit(Vec<String>),
}

/// Result of a start.
pub enum Claim {
    /// The open window took the message. The new start can end.
    Sent,
    /// No window is open for this folder: this start opens one and listens.
    First(Server),
}

/// The listening side, held by the open window.
pub struct Server {
    lock: Option<PathBuf>,
    locks: PathBuf,
    entry: String,
    messages: Option<Receiver<Message>>,
    wake: Waker,
}

/// Called after a message arrives, so the window draws a frame and reads it.
type Waker = Arc<Mutex<Option<Box<dyn Fn() + Send>>>>;

impl Server {
    /// The messages, for the window. Taken once.
    pub fn messages(&mut self) -> Option<Receiver<Message>> {
        self.messages.take()
    }

    /// Runs this after each message, from the listening thread.
    pub fn on_message(&self, wake: impl Fn() + Send + 'static) {
        if let Ok(mut w) = self.wake.lock() {
            *w = Some(Box::new(wake));
        }
    }

    /// Lock file of the folder this window shows, if it holds one.
    pub fn lock_file(&self) -> Option<&Path> {
        self.lock.as_deref()
    }

    /// Moves the lock to another notes folder. False if a window is already open there.
    pub fn move_to(&mut self, notes: &Path) -> bool {
        self.release();
        let lock = lock_path(&self.locks, notes);
        match create_lock(&lock, &self.entry) {
            Ok(()) => {
                self.lock = Some(lock);
                true
            }
            Err(_) => false,
        }
    }

    fn release(&mut self) {
        if let Some(lock) = self.lock.take()
            && fs::read_to_string(&lock).is_ok_and(|t| t == self.entry)
        {
            let _ = fs::remove_file(lock);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.release();
    }
}

/// Hands the message to the window open on `notes`, or makes this start the one that listens.
/// Locks go in `locks`. Any failure to listen gives a window without a lock, never no window.
pub fn claim(locks: &Path, notes: &Path, message: &Message) -> Claim {
    let lock = lock_path(locks, notes);
    for _ in 0..3 {
        if let Ok(text) = fs::read_to_string(&lock) {
            if send(&text, message).is_ok() {
                return Claim::Sent;
            }
            // Left behind by a window that ended without cleaning up.
            let _ = fs::remove_file(&lock);
        }
        match listen(locks, &lock) {
            Ok(server) => return Claim::First(server),
            // Another start made the lock first: hand the message to it.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) => break,
        }
    }
    let (_tx, rx) = channel();
    Claim::First(Server { lock: None, locks: locks.to_path_buf(), entry: String::new(), messages: Some(rx), wake: Waker::default() })
}

/// Folder for the lock files of this user.
pub fn lock_dir() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let dir = if cfg!(windows) {
        var("LOCALAPPDATA")
    } else {
        var("XDG_RUNTIME_DIR").or_else(|| var("XDG_CONFIG_HOME")).or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    dir.map(|d| d.join("syspad"))
}

/// The lock file of a notes folder. The same folder, written another way, gives the same file.
fn lock_path(locks: &Path, notes: &Path) -> PathBuf {
    let notes = fs::canonicalize(notes).unwrap_or_else(|_| std::path::absolute(notes).unwrap_or(notes.to_path_buf()));
    let text = notes.to_string_lossy();
    let key = if cfg!(windows) { text.to_lowercase() } else { text.into_owned() };
    locks.join(format!("instance-{:016x}.lock", fnv(key.as_bytes())))
}

/// A hash that stays the same between runs and Rust versions.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

/// A token nobody else can guess, from the random seed std gives each hasher.
fn token() -> String {
    let part = || {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
        h.write_u32(std::process::id());
        h.finish()
    };
    format!("{:016x}{:016x}", part(), part())
}

/// Creates the lock file only if there is none. Only this user can read it.
fn create_lock(lock: &Path, entry: &str) -> io::Result<()> {
    if let Some(dir) = lock.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(lock)?.write_all(entry.as_bytes())
}

fn listen(locks: &Path, lock: &Path) -> io::Result<Server> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let entry = format!("{} {}\n", listener.local_addr()?.port(), token());
    create_lock(lock, &entry)?;
    let (tx, rx) = channel();
    let wake = Waker::default();
    let token = entry.split_whitespace().nth(1).unwrap_or_default().to_string();
    let thread_wake = Arc::clone(&wake);
    std::thread::spawn(move || serve(&listener, &token, &tx, &thread_wake));
    Ok(Server { lock: Some(lock.to_path_buf()), locks: locks.to_path_buf(), entry, messages: Some(rx), wake })
}

fn serve(listener: &TcpListener, token: &str, tx: &Sender<Message>, wake: &Waker) {
    for stream in listener.incoming().flatten() {
        let Some(message) = receive(stream, token) else { continue };
        if tx.send(message).is_err() {
            return;
        }
        if let Ok(w) = wake.lock()
            && let Some(wake) = w.as_ref()
        {
            wake();
        }
    }
}

/// Reads one message and answers `ok`. A wrong token gets no answer.
fn receive(stream: TcpStream, token: &str) -> Option<Message> {
    stream.set_read_timeout(Some(ANSWER_WAIT)).ok()?;
    let mut text = String::new();
    BufReader::new(&stream).take(MAX_MESSAGE).read_to_string(&mut text).ok()?;
    let message = decode(&text, token)?;
    let _ = (&stream).write_all(b"ok\n");
    Some(message)
}

/// Sends the message to the window named in a lock file, and waits for its answer.
fn send(lock: &str, message: &Message) -> io::Result<()> {
    let bad = || io::Error::new(io::ErrorKind::InvalidData, "bad lock file");
    let mut parts = lock.split_whitespace();
    let port: u16 = parts.next().and_then(|p| p.parse().ok()).ok_or_else(bad)?;
    let token = parts.next().ok_or_else(bad)?;
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&addr, CONNECT_WAIT)?;
    stream.set_read_timeout(Some(ANSWER_WAIT))?;
    stream.write_all(encode(token, message).as_bytes())?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut answer = String::new();
    BufReader::new(&stream).read_line(&mut answer)?;
    if answer == "ok\n" { Ok(()) } else { Err(io::Error::new(io::ErrorKind::ConnectionRefused, "no answer")) }
}

/// Keeps a value on one line.
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => {}
            },
            (c, false) => out.push(c),
        }
    }
    out
}

fn encode(token: &str, message: &Message) -> String {
    let mut text = format!("{HELLO} {token}\n");
    match message {
        Message::Show => text.push_str("show\n"),
        Message::Pick(project) => text.push_str(&format!("pick {}\n", escape(project))),
        Message::New { project, template } => {
            text.push_str(&format!("new {}\n", escape(project)));
            template.iter().for_each(|t| text.push_str(&format!("template {}\n", escape(t))));
        }
        Message::Note(name) => text.push_str(&format!("note {}\n", escape(name))),
        Message::Edit(files) => {
            text.push_str("edit\n");
            files.iter().for_each(|f| text.push_str(&format!("file {}\n", escape(f))));
        }
        Message::Open { notes, reports } => {
            text.push_str("open\n");
            notes.iter().for_each(|n| text.push_str(&format!("note {}\n", escape(n))));
            reports.iter().for_each(|r| text.push_str(&format!("report {}\n", escape(r))));
        }
    }
    text
}

fn decode(text: &str, token: &str) -> Option<Message> {
    let mut lines = text.lines();
    if lines.next()? != format!("{HELLO} {token}") {
        return None;
    }
    let (kind, value) = lines.next().map(|l| l.split_once(' ').unwrap_or((l, "")))?;
    match kind {
        "show" => Some(Message::Show),
        "pick" => Some(Message::Pick(unescape(value))),
        "new" => {
            let template = lines.next().and_then(|l| l.strip_prefix("template ")).map(unescape);
            Some(Message::New { project: unescape(value), template })
        }
        "note" => Some(Message::Note(unescape(value))),
        "edit" => lines.map(|l| l.strip_prefix("file ").map(unescape)).collect::<Option<_>>().map(Message::Edit),
        "open" => {
            let (mut notes, mut reports) = (Vec::new(), Vec::new());
            for line in lines {
                match line.split_once(' ') {
                    Some(("note", n)) => notes.push(unescape(n)),
                    Some(("report", r)) => reports.push(unescape(r)),
                    _ => return None,
                }
            }
            Some(Message::Open { notes, reports })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(claim: Claim) -> Server {
        match claim {
            Claim::First(server) => server,
            Claim::Sent => panic!("expected the first window"),
        }
    }

    fn folders() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let (locks, notes) = (tmp.path().join("locks"), tmp.path().join("notes"));
        fs::create_dir(&notes).unwrap();
        (tmp, locks, notes)
    }

    #[test]
    fn messages_survive_the_trip() {
        let all = [
            Message::Show,
            Message::Pick("my infra".into()),
            Message::Open { notes: vec!["20261207_090000-a.md".into()], reports: vec!["/t/a\\b\nc: file not found".into()] },
            Message::Open { notes: vec![], reports: vec![] },
            Message::New { project: String::new(), template: None },
            Message::New { project: "web 01".into(), template: Some("In\\cident".into()) },
            Message::Note("20261207_090000-a.md".into()),
            Message::Edit(vec!["/etc/a b".into(), "/etc/new\nline".into()]),
        ];
        for m in all {
            assert_eq!(decode(&encode("t0k", &m), "t0k"), Some(m));
        }
    }

    #[test]
    fn wrong_token_is_refused() {
        assert_eq!(decode(&encode("right", &Message::Show), "wrong"), None);
        assert_eq!(decode("syspad 1 t\nrm -rf\n", "t"), None);
    }

    #[test]
    fn first_start_listens_and_second_hands_over() {
        let (_tmp, locks, notes) = folders();
        let mut server = first(claim(&locks, &notes, &Message::Show));
        let rx = server.messages().unwrap();
        let open = Message::Open { notes: vec!["n.md".into()], reports: vec!["x: file not found".into()] };
        assert!(matches!(claim(&locks, &notes, &open), Claim::Sent));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(open));
        assert!(matches!(claim(&locks, &notes.join("."), &Message::Pick("p".into())), Claim::Sent));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(Message::Pick("p".into())));
    }

    #[test]
    fn another_folder_gets_its_own_window() {
        let (tmp, locks, notes) = folders();
        let other = tmp.path().join("other");
        fs::create_dir(&other).unwrap();
        let _a = first(claim(&locks, &notes, &Message::Show));
        let b = first(claim(&locks, &other, &Message::Show));
        assert!(b.lock_file().is_some());
    }

    #[test]
    fn stale_lock_is_taken_over() {
        let (_tmp, locks, notes) = folders();
        let lock = lock_path(&locks, &notes);
        fs::create_dir_all(&locks).unwrap();
        // A port nothing listens on: bind one, then let it go.
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap().local_addr().unwrap().port();
        fs::write(&lock, format!("{port} dead\n")).unwrap();
        let server = first(claim(&locks, &notes, &Message::Show));
        assert_eq!(server.lock_file(), Some(lock.as_path()));
        assert_ne!(fs::read_to_string(&lock).unwrap(), format!("{port} dead\n"));
    }

    #[test]
    fn lock_goes_away_with_the_window() {
        let (_tmp, locks, notes) = folders();
        let server = first(claim(&locks, &notes, &Message::Show));
        let lock = server.lock_file().unwrap().to_path_buf();
        assert!(lock.exists());
        drop(server);
        assert!(!lock.exists());
        assert!(matches!(claim(&locks, &notes, &Message::Show), Claim::First(_)));
    }

    #[test]
    fn moving_to_another_folder_moves_the_lock() {
        let (tmp, locks, notes) = folders();
        let other = tmp.path().join("other");
        fs::create_dir(&other).unwrap();
        let mut server = first(claim(&locks, &notes, &Message::Show));
        let old = server.lock_file().unwrap().to_path_buf();
        assert!(server.move_to(&other));
        assert!(!old.exists());
        assert!(matches!(claim(&locks, &other, &Message::Show), Claim::Sent));
        assert!(matches!(claim(&locks, &notes, &Message::Show), Claim::First(_)));
    }

    #[test]
    fn moving_to_a_folder_with_a_window_keeps_none() {
        let (tmp, locks, notes) = folders();
        let other = tmp.path().join("other");
        fs::create_dir(&other).unwrap();
        let _there = first(claim(&locks, &other, &Message::Show));
        let mut server = first(claim(&locks, &notes, &Message::Show));
        assert!(!server.move_to(&other));
        assert_eq!(server.lock_file(), None);
    }

    #[cfg(unix)]
    #[test]
    fn only_the_user_can_read_the_lock() {
        use std::os::unix::fs::PermissionsExt;
        let (_tmp, locks, notes) = folders();
        let server = first(claim(&locks, &notes, &Message::Show));
        let mode = fs::metadata(server.lock_file().unwrap()).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn the_message_wakes_the_window() {
        let (_tmp, locks, notes) = folders();
        let mut server = first(claim(&locks, &notes, &Message::Show));
        let rx = server.messages().unwrap();
        let (woke_tx, woke) = channel();
        server.on_message(move || {
            let _ = woke_tx.send(());
        });
        assert!(matches!(claim(&locks, &notes, &Message::Show), Claim::Sent));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(Message::Show));
        assert_eq!(woke.recv_timeout(Duration::from_secs(5)), Ok(()));
    }
}

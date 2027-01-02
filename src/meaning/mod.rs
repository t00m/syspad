//! Search by meaning: a language model on this computer turns each part of a note, and the search, into numbers.
//! Notes whose numbers are closest to those of the search come first. Nothing leaves the computer.

pub mod files;
mod model;
mod words;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

/// Letters after which a long part is cut at the next line.
const PART: usize = 1000;
/// The model leaves the memory when it was not used for so long.
const REST: Duration = Duration::from_secs(120);
/// How often new numbers are saved, and a search is ranked again, while notes are read.
const SAVE: Duration = Duration::from_secs(60);
const RANK: Duration = Duration::from_secs(2);
/// Start of the file with the numbers. Another version or model needs another one.
const MARK: &[u8; 8] = b"SPMEAN01";

type Key = [u8; 16];
type Numbers = Box<[i8]>;
/// Turns a text into numbers. Each text says first what it is, as the model wants it.
pub type Meaning = Box<dyn Fn(&str) -> Vec<f32> + Sync>;
/// Gets the model ready. It runs in the thread of the search.
pub type Loader = Box<dyn Fn() -> Result<Meaning, String> + Send>;

/// One part of a note.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    /// What the model reads.
    text: String,
    /// The line that stands for it in the list.
    line: String,
}

/// Cuts a note at its headings, and long sections at a line. Each part starts with the title of the note.
fn parts(text: &str) -> Vec<Part> {
    let body = crate::metadata::find(text).map_or(text, |m| &text[m.range.end..]);
    let title = crate::links::plain_title(&crate::store::title_in(text)).to_string();
    let (mut found, mut part, mut code) = (Vec::new(), String::new(), false);
    let mut close = |part: &mut String| {
        let plain = |l: &&str| !l.is_empty() && !l.starts_with('#') && !l.starts_with("```") && !l.starts_with("|--");
        let line = part.lines().map(str::trim).find(plain).unwrap_or(&title);
        let line = ["- [ ] ", "- [x] ", "- ", "* "].iter().find_map(|m| line.strip_prefix(m)).unwrap_or(line).to_string();
        // A heading alone says nothing that the title doesn't.
        if part.lines().any(|l| plain(&l.trim())) || found.is_empty() && !title.is_empty() {
            let again = part.trim_start().starts_with("# ");
            let text = if again { part.trim().to_string() } else { format!("{title}\n{}", part.trim()) };
            found.push(Part { text, line });
        }
        part.clear();
    };
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            code = !code;
        }
        if !part.trim().is_empty() && (!code && line.starts_with("## ") || part.len() > PART) {
            close(&mut part);
        }
        part.push_str(line);
        part.push('\n');
    }
    if !part.trim().is_empty() {
        close(&mut part);
    }
    found
}

fn key(text: &str) -> Key {
    let mut key = Key::default();
    key.copy_from_slice(&Sha256::digest(text)[..16]);
    key
}

/// The numbers in one byte each, which changes the order of the notes very little.
fn small(numbers: &[f32]) -> Numbers {
    numbers.iter().map(|v| (v * 127.0).round() as i8).collect()
}

fn alike(a: &[i8], b: &[i8]) -> i32 {
    a.iter().zip(b).map(|(a, b)| i32::from(*a) * i32::from(*b)).sum()
}

/// The numbers of an earlier run. A damaged file is the same as none: they are made again.
fn load(file: &Path) -> HashMap<Key, Numbers> {
    let data = std::fs::read(file).unwrap_or_default();
    let Some(rest) = data.strip_prefix(MARK) else { return HashMap::new() };
    let rows = rest.as_chunks::<{ 16 + model::SIZE }>().0.iter();
    rows.filter_map(|r| r.split_first_chunk().map(|(key, rest)| (*key, rest.iter().map(|b| b.cast_signed()).collect()))).collect()
}

fn save(file: &Path, known: &HashMap<Key, Numbers>) -> std::io::Result<()> {
    let mut data = MARK.to_vec();
    for (key, numbers) in known.iter().filter(|(_, n)| n.len() == model::SIZE) {
        data.extend(key);
        data.extend(numbers.iter().map(|v| v.cast_unsigned()));
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = file.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&new, data).and_then(|()| std::fs::rename(&new, file)).inspect_err(|_| _ = std::fs::remove_file(&new))
}

/// The notes closest to a search, the closest first, each with its best line.
#[derive(Debug, PartialEq)]
pub struct Ranking {
    pub query: String,
    pub notes: Vec<(PathBuf, String)>,
}

#[derive(Default)]
struct State {
    /// Notes that changed, not looked at yet.
    notes: Option<Vec<(PathBuf, String)>>,
    /// The search, and whether it waits for its ranking.
    query: String,
    asked: bool,
    ranking: Option<Arc<Ranking>>,
    /// Parts that have their numbers, and all parts.
    read: (usize, usize),
    error: Option<String>,
    stop: bool,
}

type Shared = Arc<(Mutex<State>, Condvar)>;

fn lock(shared: &Shared) -> MutexGuard<'_, State> {
    shared.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The thread that reads the notes and ranks them. It ends when this is dropped.
pub struct Finder {
    shared: Shared,
}

impl Finder {
    /// `file` keeps the numbers between runs. `woke` is called when there is something new to show.
    pub fn start(loader: Loader, file: PathBuf, woke: impl Fn() + Send + 'static) -> Self {
        let shared = Shared::default();
        let worker = Worker { shared: shared.clone(), loader, file, woke: Box::new(woke) };
        std::thread::spawn(move || worker.run());
        Self { shared }
    }

    /// Tells it the notes as they are now.
    pub fn read(&self, notes: Vec<(PathBuf, String)>) {
        lock(&self.shared).notes = Some(notes);
        self.shared.1.notify_one();
    }

    /// Ranks the notes for a search, if it is a new one.
    pub fn ask(&self, query: &str) {
        let mut s = lock(&self.shared);
        if s.query != query {
            s.query = query.to_string();
            s.asked = true;
            self.shared.1.notify_one();
        }
    }

    /// The last ranking. It can be for an earlier search while the new one is on its way.
    pub fn ranking(&self) -> Option<Arc<Ranking>> {
        lock(&self.shared).ranking.clone()
    }

    /// Parts read, and all parts.
    pub fn progress(&self) -> (usize, usize) {
        lock(&self.shared).read
    }

    pub fn error(&self) -> Option<String> {
        lock(&self.shared).error.clone()
    }
}

impl Drop for Finder {
    fn drop(&mut self) {
        lock(&self.shared).stop = true;
        self.shared.1.notify_one();
    }
}

/// The loader for the files in this folder.
pub fn loader(dir: PathBuf) -> Loader {
    Box::new(move || {
        let model = model::Model::load(&dir.join(files::MODEL.name), &dir.join(files::WORDS.name)).map_err(|e| e.to_string())?;
        let model = model.ok_or_else(|| crate::tr!("meaning-damaged"))?;
        Ok(Box::new(move |text: &str| model.meaning(text)) as Meaning)
    })
}

/// The file with the numbers of the notes in a folder.
pub fn numbers_file(dir: &Path, notes: &Path) -> PathBuf {
    let name: String = key(&notes.to_string_lossy()).iter().map(|b| format!("{b:02x}")).collect();
    dir.join(format!("{name}.numbers"))
}

struct Worker {
    shared: Shared,
    loader: Loader,
    file: PathBuf,
    woke: Box<dyn Fn() + Send>,
}

/// What the thread does next.
enum Job {
    Notes(Vec<(PathBuf, String)>),
    Rank(String),
    Read,
    Rest,
    Stop,
}

impl Worker {
    /// Saves the numbers. Never after the end: the files may just have been removed.
    fn keep(&self, known: &HashMap<Key, Numbers>) {
        let s = lock(&self.shared);
        if !s.stop {
            // Without the file, the notes are only read again the next time.
            _ = save(&self.file, known);
        }
    }

    fn next(&self, more: bool) -> Job {
        let mut s = lock(&self.shared);
        let start = Instant::now();
        loop {
            if s.stop {
                return Job::Stop;
            }
            if let Some(notes) = s.notes.take() {
                return Job::Notes(notes);
            }
            if std::mem::take(&mut s.asked) {
                return Job::Rank(s.query.clone());
            }
            if more {
                return Job::Read;
            }
            if start.elapsed() >= REST {
                return Job::Rest;
            }
            s = self.shared.1.wait_timeout(s, REST).unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
    }

    fn run(self) {
        let mut known = load(&self.file);
        let mut notes: Vec<(PathBuf, Vec<(Key, String)>)> = Vec::new();
        let mut waiting: Vec<(Key, String)> = Vec::new();
        // Half of the processor stays free for other work.
        let at_once = std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 4));
        let (mut model, mut query): (Option<Meaning>, Option<(String, Numbers)>) = (None, None);
        let (mut saved, mut ranked, mut new) = (Instant::now(), Instant::now(), false);
        loop {
            let job = self.next(!waiting.is_empty());
            if matches!(job, Job::Rest) || saved.elapsed() > SAVE {
                if std::mem::take(&mut new) {
                    self.keep(&known);
                }
                saved = Instant::now();
            }
            let needs = matches!(&job, Job::Read) || matches!(&job, Job::Rank(q) if !q.trim().is_empty());
            if needs && model.is_none() {
                match (self.loader)() {
                    Ok(ready) => model = Some(ready),
                    Err(e) => {
                        waiting.clear();
                        lock(&self.shared).error = Some(e);
                        (self.woke)();
                        continue;
                    }
                }
            }
            match job {
                Job::Stop => return,
                Job::Rest => model = None,
                Job::Notes(texts) => {
                    waiting.clear();
                    let mut seen = HashSet::new();
                    let cut = texts.into_iter().rev().map(|(path, text)| {
                        let parts = parts(&text).into_iter().map(|p| {
                            let key = key(&p.text);
                            if seen.insert(key) && !known.contains_key(&key) {
                                waiting.push((key, p.text));
                            }
                            (key, p.line)
                        });
                        (path, parts.collect())
                    });
                    notes = cut.collect();
                    // The last ones are read first, so the newest notes go to the end.
                    waiting.reverse();
                    let old = known.len();
                    known.retain(|k, _| seen.contains(k));
                    new |= known.len() != old;
                    let mut s = lock(&self.shared);
                    s.read = (known.len(), seen.len());
                    s.asked = !s.query.trim().is_empty();
                    drop(s);
                    (self.woke)();
                }
                Job::Read => {
                    let some = waiting.split_off(waiting.len().saturating_sub(at_once));
                    if let Some(model) = &model {
                        let read = |(key, text): (Key, String)| (key, small(&model(&format!("passage: {text}"))));
                        std::thread::scope(|threads| {
                            let all: Vec<_> = some.into_iter().map(|part| threads.spawn(move || read(part))).collect();
                            known.extend(all.into_iter().filter_map(|t| t.join().ok()));
                        });
                        new = true;
                    }
                    let mut s = lock(&self.shared);
                    s.read.0 = known.len();
                    if waiting.is_empty() || ranked.elapsed() > RANK {
                        ranked = Instant::now();
                        s.asked = !s.query.trim().is_empty();
                        drop(s);
                        (self.woke)();
                    }
                    if waiting.is_empty() && std::mem::take(&mut new) {
                        self.keep(&known);
                    }
                }
                Job::Rank(text) => {
                    if !text.trim().is_empty() && query.as_ref().is_none_or(|(q, _)| *q != text) {
                        query = model.as_ref().map(|m| (text.clone(), small(&m(&format!("query: {}", text.trim())))));
                    }
                    let found = match &query {
                        Some((q, numbers)) if *q == text => rank(numbers, &notes, &known),
                        _ => Vec::new(),
                    };
                    lock(&self.shared).ranking = Some(Arc::new(Ranking { query: text, notes: found }));
                    (self.woke)();
                }
            }
        }
    }
}

/// Each note counts as its closest part. Notes that are not read yet are left out.
fn rank(query: &[i8], notes: &[(PathBuf, Vec<(Key, String)>)], known: &HashMap<Key, Numbers>) -> Vec<(PathBuf, String)> {
    let mut found: Vec<(i32, &PathBuf, &String)> = notes
        .iter()
        .filter_map(|(path, parts)| {
            let best = parts.iter().filter_map(|(k, line)| Some((alike(query, known.get(k)?), line))).max_by_key(|(score, _)| *score)?;
            Some((best.0, path, best.1))
        })
        .collect();
    found.sort_by_key(|(score, _, _)| std::cmp::Reverse(*score));
    found.into_iter().map(|(_, path, line)| (path.clone(), line.clone())).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Stands for the model: texts are alike when they share words.
    pub fn by_words() -> Loader {
        Box::new(|| {
            Ok(Box::new(|text: &str| {
                let mut sum = vec![0.0; model::SIZE];
                for word in text.split(|c: char| !c.is_alphanumeric()).skip(1).filter(|w| !w.is_empty()) {
                    let key = key(&word.to_lowercase());
                    sum[usize::from(key[0]) + usize::from(key[1]) % 128] += 1.0;
                }
                let length = sum.iter().map(|v: &f32| v * v).sum::<f32>().sqrt().max(1.0);
                sum.iter().map(|v| v / length).collect()
            }) as Meaning)
        })
    }

    #[test]
    fn nothing_is_saved_after_the_end() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.numbers");
        let shared = Shared::default();
        let worker = Worker { shared: shared.clone(), loader: by_words(), file: file.clone(), woke: Box::new(|| {}) };
        drop(Finder { shared });
        worker.keep(&HashMap::new());
        assert!(!file.exists());
    }

    fn until(what: &str, mut ready: impl FnMut() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !ready() {
            assert!(Instant::now() < end, "{what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn first(f: &Finder, query: &str) -> String {
        f.ask(query);
        until("no ranking", || f.ranking().is_some_and(|r| r.query == query && !r.notes.is_empty()));
        f.ranking().unwrap().notes[0].0.display().to_string()
    }

    fn notes(list: &[(&str, &str)]) -> Vec<(PathBuf, String)> {
        list.iter().map(|(p, t)| (PathBuf::from(p), t.to_string())).collect()
    }

    #[test]
    fn notes_are_cut_at_their_headings() {
        let text = "---\nTopic: Secret\n---\n# Disk full\n\nIt filled up.\n\n## Steps\n\n```bash\n## not a heading\ndf -h\n```\n\n## Left\n\n- [ ] Tell ops\n\n## Empty\n";
        let got = parts(text);
        let lines: Vec<&str> = got.iter().map(|p| p.line.as_str()).collect();
        assert_eq!(lines, ["It filled up.", "df -h", "Tell ops"]);
        assert!(got[1].text.starts_with("Disk full\n## Steps") && got.iter().all(|p| !p.text.contains("Secret")), "{got:?}");
        assert_eq!(parts("# Only a title\n")[0].line, "Only a title");
        assert!(parts("").is_empty());
        let long = format!("# Long\n\n{}", "some words in a line\n".repeat(200));
        assert!(parts(&long).len() > 3 && parts(&long).iter().all(|p| p.text.len() < PART + 100));
    }

    #[test]
    fn the_closest_note_comes_first_and_follows_changes() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("new/a.numbers");
        let f = Finder::start(by_words(), file.clone(), || {});
        f.read(notes(&[("a", "# Disk full\n\nNo space left"), ("b", "# Mail queue\n\nRelay is down")]));
        assert_eq!(first(&f, "relay mail"), "b");
        assert_eq!(first(&f, "space on disk"), "a");
        until("not read", || f.progress() == (2, 2));
        // A note that changed is read again, and one that went away is forgotten.
        f.read(notes(&[("b", "# Mail queue\n\nRelay is down"), ("c", "# Space on disk\n\nspace on disk")]));
        until("not new", || f.ranking().is_some_and(|r| r.notes.first().is_some_and(|(p, _)| p == Path::new("c")) && r.notes.len() == 2));
        until("not saved", || load(&file).len() == 2);
        f.ask("");
        until("not empty", || f.ranking().is_some_and(|r| r.query.is_empty() && r.notes.is_empty()));
    }

    #[test]
    fn numbers_are_kept_between_runs() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.numbers");
        let list = notes(&[("a", "# Disk full\n\nNo space left")]);
        let f = Finder::start(by_words(), file.clone(), || {});
        f.read(list.clone());
        until("not saved", || load(&file).len() == 1);
        drop(f);
        // This one would fail if it had to read a note.
        let f = Finder::start(Box::new(|| Err("no model".into())), file.clone(), || {});
        f.read(list);
        until("not read", || f.progress() == (1, 1));
        assert_eq!(f.error(), None);
        f.ask("disk");
        until("no error", || f.error().as_deref() == Some("no model"));
        std::fs::write(&file, "something else").unwrap();
        assert!(load(&file).is_empty());
    }

    /// Needs the real files in SYSPAD_MODEL, a folder of notes in SYSPAD_NOTES, and searches as `text|part of the title`
    /// in SYSPAD_SEARCHES.
    #[test]
    #[ignore]
    fn real_searches() {
        let var = |name| PathBuf::from(std::env::var_os(name).unwrap());
        let mut all = Vec::new();
        for file in std::fs::read_dir(var("SYSPAD_NOTES")).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "md")) {
            all.push((file.clone(), std::fs::read_to_string(file).unwrap()));
        }
        let titles: HashMap<PathBuf, String> = all.iter().map(|(p, t)| (p.clone(), crate::store::title_in(t))).collect();
        let tmp = tempfile::tempdir().unwrap();
        let start = Instant::now();
        let f = Finder::start(loader(var("SYSPAD_MODEL")), tmp.path().join("a.numbers"), || {});
        f.read(all);
        while f.progress().1 == 0 || f.progress().0 < f.progress().1 {
            assert!(f.error().is_none() && start.elapsed() < Duration::from_secs(300));
            std::thread::sleep(Duration::from_millis(5));
        }
        println!("{} parts of {} notes read in {:?}", f.progress().1, titles.len(), start.elapsed());
        let (mut first, mut three, mut count) = (0, 0, 0);
        for line in std::fs::read_to_string(var("SYSPAD_SEARCHES")).unwrap().lines() {
            let (query, want) = line.split_once('|').unwrap();
            let start = Instant::now();
            f.ask(query);
            while f.ranking().is_none_or(|r| r.query != query) {
                std::thread::sleep(Duration::from_millis(1));
            }
            let took = start.elapsed();
            let at = f.ranking().unwrap().notes.iter().position(|(p, _)| want.split(';').any(|w| titles[p].contains(w)));
            if want != "-" {
                count += 1;
                first += usize::from(at == Some(0));
                three += usize::from(at.is_some_and(|a| a < 3));
            }
            println!("{took:?} {query}: {:?}", at.map(|a| a + 1));
        }
        println!("first {first}, in the first three {three}, of {count}");
    }
}

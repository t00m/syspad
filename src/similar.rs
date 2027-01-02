//! Notes that look alike, by the words and the systems they share. Nothing leaves the computer.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::search::fold;

/// Shorter words say little about a note.
const MIN_WORD: usize = 3;
/// A note with fewer different words is never a near copy.
const MIN_COPY: usize = 20;
/// Part of the words two near copies share.
const COPY: f64 = 0.85;
/// Below this score, two notes have little in common.
const ALIKE: f64 = 0.08;
/// Words two notes must share.
const LEAST: usize = 3;
/// What a shared system adds to the score.
const SYSTEM: f64 = 0.15;
/// Properties that name a system.
const SYSTEMS: &[&str] = &["SID", "Server", "Product", "Database", "Component", "Transaction", "Job", "Program"];

/// The different words of one note, as sorted hashes, and the systems it is about.
#[derive(Clone, Debug, Default)]
pub struct Words {
    all: Vec<u64>,
    systems: Vec<String>,
}

fn hash(word: &str) -> u64 {
    let mut h = DefaultHasher::new();
    word.hash(&mut h);
    h.finish()
}

/// Numbers of errors and SAP Notes say a lot; years, counts and dates don't.
fn telling(word: &str) -> bool {
    !word.chars().all(|c| c.is_ascii_digit()) || (5..=7).contains(&word.len())
}

/// The words of the text without its metadata, lowercase and without accents.
fn words(text: &str) -> HashSet<String> {
    let body = crate::metadata::find(text).map_or(text, |m| &text[m.range.end..]);
    fold(body)
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.chars().count() >= MIN_WORD && telling(w))
        .map(str::to_string)
        .collect()
}

impl Words {
    pub fn new(text: &str, props: &[(String, Vec<String>)]) -> Self {
        let mut all: Vec<u64> = words(text).iter().map(|w| hash(w)).collect();
        all.sort_unstable();
        let named = props.iter().filter(|(k, _)| SYSTEMS.contains(&k.as_str()));
        let systems = named.flat_map(|(_, vs)| vs).map(|v| fold(v.trim())).filter(|v| !v.is_empty()).collect();
        Self { all, systems }
    }

    fn shared<'a>(&'a self, other: &'a Words) -> impl Iterator<Item = u64> + 'a {
        let mut at = 0;
        self.all.iter().copied().filter(move |w| {
            at += other.all[at..].partition_point(|o| o < w);
            other.all.get(at) == Some(w)
        })
    }
}

/// One note like another: its place in the list, how alike, and the rarest words both have.
#[derive(Clone, Debug, PartialEq)]
pub struct Like {
    pub at: usize,
    pub score: f64,
    pub shared: Vec<String>,
}

/// The notes most like `text`, best first. A rare shared word counts more than a common one.
pub fn like(text: &str, props: &[(String, Vec<String>)], notes: &[&Words], max: usize) -> Vec<Like> {
    let target = Words::new(text, props);
    let names: HashMap<u64, String> = words(text).into_iter().map(|w| (hash(&w), w)).collect();
    let mut seen: HashMap<u64, usize> = HashMap::new();
    for w in notes.iter().flat_map(|n| &n.all) {
        *seen.entry(*w).or_default() += 1;
    }
    let total = notes.len() as f64;
    // Squared weight of a word: small when every note has it, but not zero, so a single note can be found too.
    let weight = |w: u64| (1.0 + total / seen.get(&w).copied().unwrap_or(1) as f64).ln().powi(2);
    let norm = |n: &Words| n.all.iter().map(|w| weight(*w)).sum::<f64>().sqrt();
    let own = norm(&target);
    // One common word is not enough, unless the text has no more.
    let least = target.all.len().min(LEAST);
    let mut found: Vec<Like> = notes
        .iter()
        .enumerate()
        .filter_map(|(at, n)| {
            let mut shared: Vec<(f64, u64)> = target.shared(n).map(|w| (weight(w), w)).collect();
            let both: f64 = shared.iter().map(|(x, _)| x).sum();
            let size = own * norm(n);
            let systems = target.systems.iter().filter(|s| n.systems.contains(s)).count();
            let score = if size > 0.0 { both / size } else { 0.0 } + SYSTEM * systems.min(2) as f64;
            shared.sort_by(|a, b| b.0.total_cmp(&a.0));
            let enough = shared.len() >= least || systems > 0;
            let shared = shared.iter().filter_map(|(_, w)| names.get(w).cloned()).take(5).collect();
            (score >= ALIKE && enough).then_some(Like { at, score, shared })
        })
        .collect();
    found.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.at.cmp(&b.at)));
    found.truncate(max);
    found
}

/// Pairs of notes with nearly the same words, as places in the list.
pub fn copies(notes: &[&Words]) -> Vec<(usize, usize)> {
    let mut seen: HashMap<u64, usize> = HashMap::new();
    for w in notes.iter().flat_map(|n| &n.all) {
        *seen.entry(*w).or_default() += 1;
    }
    let mut lists: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut pairs = Vec::new();
    for (i, n) in notes.iter().enumerate().filter(|(_, n)| n.all.len() >= MIN_COPY) {
        let mut rare = n.all.clone();
        rare.sort_by_key(|w| (seen[w], *w));
        // Two notes that share this much have one of their rarest words in common, so only those are compared.
        let first = rare.len() - (COPY * rare.len() as f64).ceil() as usize + 1;
        let mut near: Vec<usize> = rare[..first].iter().filter_map(|w| lists.get(w)).flatten().copied().collect();
        near.sort_unstable();
        near.dedup();
        for j in near {
            // Too different in length to share enough.
            let (small, big) = (n.all.len().min(notes[j].all.len()), n.all.len().max(notes[j].all.len()));
            if (small as f64) < COPY * big as f64 {
                continue;
            }
            let both = n.shared(notes[j]).count();
            if both as f64 >= COPY * (n.all.len() + notes[j].all.len() - both) as f64 {
                pairs.push((j, i));
            }
        }
        for w in &rare[..first] {
            lists.entry(*w).or_default().push(i);
        }
    }
    pairs.sort_unstable();
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(text: &str) -> Words {
        Words::new(text, &crate::metadata::properties(text))
    }

    fn find(text: &str, notes: &[Words]) -> Vec<Like> {
        like(text, &crate::metadata::properties(text), &notes.iter().collect::<Vec<_>>(), 5)
    }

    #[test]
    fn the_note_about_the_same_problem_comes_first() {
        let notes = [
            note("# Renew certificate\n\nThe web server needs a new certificate from the authority."),
            note("# Archive area full\n\nOracle stopped, the archiver was stuck because oraarch had no space."),
            note("# Meeting\n\nThe team talked about holidays and the new office."),
        ];
        let found = find("# Database hangs\n\nArchiver stuck, oraarch is full and Oracle waits for space.", &notes);
        assert_eq!(found[0].at, 1);
        assert!(found[0].shared.contains(&"oraarch".to_string()), "{found:?}");
        assert!(found.iter().all(|l| l.at != 2), "{found:?}");
    }

    #[test]
    fn a_shared_system_counts() {
        let of = |sid: &str| format!("---\nSID: {sid}\n---\n\n# Dump\n\nShort dump in the night batch.\n");
        let notes = [note(&of("QAS")), note(&of("PRD"))];
        assert_eq!(find("---\nSID: PRD\n---\n\n# Dump\n\nAnother dump in the batch window.\n", &notes)[0].at, 1);
    }

    #[test]
    fn an_error_number_finds_its_note() {
        let notes = [note("# A\n\nORA-01555 in the report of 2026"), note("# B\n\nORA-00257 again, freed the area")];
        let found = find("ORA-00257", &notes);
        assert_eq!(found.iter().map(|l| l.at).collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn empty_notes_are_like_nothing() {
        assert!(find("", &[note(""), note("# Words here")]).is_empty());
        assert!(like("text", &[], &[], 5).is_empty());
    }

    #[test]
    fn near_copies_are_found_like_by_comparing_all() {
        // Small made-up notes from a simple number series: every pair is also compared the slow way.
        let mut x = 7u64;
        let mut next = |n: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) % n
        };
        let mut texts: Vec<String> = Vec::new();
        for i in 0..120 {
            if i % 3 == 2 {
                let mut words: Vec<String> = texts[i - 1].split(' ').map(str::to_string).collect();
                for _ in 0..next(9) {
                    let at = next(words.len() as u64) as usize;
                    words[at] = format!("new{}", next(1000));
                }
                texts.push(words.join(" "));
            } else {
                texts.push((0..25 + next(30)).map(|_| format!("word{}", next(90))).collect::<Vec<_>>().join(" "));
            }
        }
        let notes: Vec<Words> = texts.iter().map(|t| note(t)).collect();
        let all: Vec<&Words> = notes.iter().collect();
        let mut slow = Vec::new();
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                let both = all[i].shared(all[j]).count();
                let big = all[i].all.len() >= MIN_COPY && all[j].all.len() >= MIN_COPY;
                if big && both as f64 >= COPY * (all[i].all.len() + all[j].all.len() - both) as f64 {
                    slow.push((i, j));
                }
            }
        }
        assert!(slow.len() > 5, "{}", slow.len());
        assert_eq!(copies(&all), slow);
    }

    /// Run by hand in release mode: `cargo test --release many_notes -- --ignored --nocapture`.
    #[test]
    #[ignore = "measures time"]
    fn many_notes_stay_fast() {
// Few words are common and most are rare, as in real text.
        let mut x = 3u64;
        let mut next = || {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) as f64 / (1u64 << 31) as f64
        };
        let texts: Vec<String> = (0..3000).map(|_| (0..300).map(|_| format!("w{} ", 40_000f64.powf(next()) as u32)).collect()).collect();
        let start = std::time::Instant::now();
        let notes: Vec<Words> = texts.iter().map(|t| note(t)).collect();
        let all: Vec<&Words> = notes.iter().collect();
        let read = start.elapsed();
        let pairs = copies(&all).len();
        let copied = start.elapsed() - read;
        let found = like(&texts[7], &[], &all, 5).len();
        println!("words {read:?}, {pairs} copies {copied:?}, {found} alike {:?}", start.elapsed() - read - copied);
    }
}

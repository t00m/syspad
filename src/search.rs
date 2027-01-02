//! Full-text search over notes kept in memory.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use regex::Regex;

use crate::query::Period;
use crate::store::NoteMeta;

const LINE_MAX: usize = 80;
const LEAD: usize = 20;

/// Modification time and size, to spot files that changed on disk.
type Stamp = Option<(SystemTime, u64)>;

fn stamp(path: &Path) -> Stamp {
    stamp_of(&std::fs::metadata(path).ok()?)
}

fn stamp_of(m: &std::fs::Metadata) -> Stamp {
    Some((m.modified().ok()?, m.len()))
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lowercase text without accents or compatibility forms, so `Café` matches `cafe` and `ﬁle` matches `file`.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    // Plain ASCII needs no decomposition, and decomposition never reaches across an ASCII character.
    while !rest.is_empty() {
        let ascii = rest.bytes().position(|b| !b.is_ascii()).unwrap_or(rest.len());
        out.push_str(&rest[..ascii].to_ascii_lowercase());
        rest = &rest[ascii..];
        let other = rest.char_indices().find(|(_, c)| c.is_ascii()).map_or(rest.len(), |(i, _)| i);
        let base: String = rest[..other].nfkd().filter(|c| !is_combining_mark(*c)).collect();
        out.push_str(&base.to_lowercase());
        rest = &rest[other..];
    }
    if out.contains(['ß', 'ς']) { out.replace('ß', "ss").replace('ς', "σ") } else { out }
}

/// Splits a query into folded terms. Quoted text stays one term.
pub fn parse_query(q: &str) -> Vec<String> {
    let mut terms = Vec::new();
    for (i, part) in q.split('"').enumerate() {
        if i % 2 == 1 {
            let phrase = part.split_whitespace().collect::<Vec<_>>().join(" ");
            if !phrase.is_empty() {
                terms.push(fold(&phrase));
            }
        } else {
            terms.extend(part.split_whitespace().map(fold));
        }
    }
    // Accents alone fold to nothing or to a space; they are not terms.
    terms.retain(|t| !t.trim().is_empty());
    terms
}

struct Entry {
    meta: NoteMeta,
    text: String,
    folded: String,
    stamp: Stamp,
    /// The note's metadata: each property and its values.
    props: Vec<(String, Vec<String>)>,
    /// Its words, read the first time notes are compared.
    words: std::cell::OnceCell<std::sync::Arc<crate::similar::Words>>,
}

impl Entry {
    fn words(&self) -> &std::sync::Arc<crate::similar::Words> {
        self.words.get_or_init(|| crate::similar::Words::new(&self.text, &self.props).into())
    }

    fn new(meta: NoteMeta, text: String, stamp: Stamp) -> Self {
        let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // Whitespace is collapsed so phrases match across line breaks and double spaces.
        let folded = collapse(&fold(&format!("{} {} {}", meta.project, name, text)));
        let props = crate::metadata::properties(&text);
        Self { meta, text, folded, stamp, props, words: Default::default() }
    }
}

/// One search result: the note and the line to show for it.
pub struct Hit<'a> {
    pub meta: &'a NoteMeta,
    pub line: String,
}

#[derive(Default)]
pub struct SearchIndex {
    entries: Vec<Entry>,
}

impl SearchIndex {
    /// Builds the index from notes and their full text.
    pub fn build(notes: Vec<(NoteMeta, String)>) -> Self {
        let entries = notes.into_iter().map(|(meta, text)| Entry::new(meta, text, None)).collect();
        Self { entries }
    }

    /// Syncs the index with the notes. Reads only files that are new or changed on disk.
    pub fn update(&mut self, notes: &[NoteMeta], mut read: impl FnMut(&Path) -> String) {
        let mut old: HashMap<PathBuf, Entry> =
            std::mem::take(&mut self.entries).into_iter().map(|e| (e.meta.path.clone(), e)).collect();
        for meta in notes {
            let now = stamp(&meta.path);
            let entry = match old.remove(&meta.path) {
                Some(mut e) if e.stamp.is_some() && e.stamp == now => {
                    e.meta = meta.clone();
                    e
                }
                _ => Entry::new(meta.clone(), read(&meta.path), now),
            };
            self.entries.push(entry);
        }
    }

    /// Title of a note, if its file has not changed since it was read.
    pub fn known_title(&self) -> impl Fn(&Path, &std::fs::Metadata) -> Option<String> + '_ {
        let known: HashMap<&Path, &Entry> = self.entries.iter().map(|e| (e.meta.path.as_path(), e)).collect();
        move |path, m| {
            let e = known.get(path)?;
            (e.stamp.is_some() && e.stamp == stamp_of(m)).then(|| e.meta.title.clone())
        }
    }

    /// Replaces one note after a save, without looking at the other files.
    pub fn replace(&mut self, old: Option<&Path>, meta: &NoteMeta, text: &str) {
        self.entries.retain(|e| e.meta.path != meta.path && Some(e.meta.path.as_path()) != old);
        self.entries.push(Entry::new(meta.clone(), text.to_string(), stamp(&meta.path)));
    }

    /// Notes that link to the note with this file name, newest first.
    pub fn linking_to(&self, name: &str) -> Vec<&NoteMeta> {
        let mut found: Vec<&NoteMeta> = self
            .entries
            .iter()
            .filter(|e| e.meta.path.file_name().is_none_or(|n| n != name))
            .filter(|e| crate::links::links_to(&e.text, name))
            .map(|e| &e.meta)
            .collect();
        found.sort_by_key(|m| std::cmp::Reverse(m.timestamp));
        found
    }

    /// The text of the note with this file name.
    pub fn note(&self, name: &str) -> Option<(&NoteMeta, &str)> {
        self.entries.iter().find(|e| e.meta.path.file_name().is_some_and(|n| n == name)).map(|e| (&e.meta, e.text.as_str()))
    }

    /// The notes most like this text, best first, without the note `own`. With a kind, only notes of that `WorkType`.
    pub fn similar(&self, text: &str, own: Option<&str>, kind: Option<&str>, max: usize) -> Vec<(&NoteMeta, crate::similar::Like)> {
        let of_kind = |e: &&Entry| {
            kind.is_none_or(|kind| e.props.iter().any(|(k, vs)| k == "WorkType" && vs.iter().any(|v| v.trim().eq_ignore_ascii_case(kind))))
        };
        let other = |e: &&Entry| own.is_none_or(|own| e.meta.path.file_name().is_none_or(|n| n != own));
        let entries: Vec<&Entry> = self.entries.iter().filter(other).filter(of_kind).collect();
        let words: Vec<_> = entries.iter().map(|e| e.words().as_ref()).collect();
        let props = crate::metadata::properties(text);
        crate::similar::like(text, &props, &words, max).into_iter().map(|l| (&entries[l.at].meta, l)).collect()
    }

    /// The words of every note, for `care::copies` in another thread.
    pub fn words(&self) -> Vec<(PathBuf, std::sync::Arc<crate::similar::Words>)> {
        self.entries.iter().map(|e| (e.meta.path.clone(), e.words().clone())).collect()
    }

    /// Old drafts, records open for long, and these near copies.
    pub fn care(&self, now: chrono::NaiveDateTime, copies: &[(PathBuf, PathBuf)]) -> crate::care::Care {
        let metas: HashMap<&Path, &NoteMeta> = self.entries.iter().map(|e| (e.meta.path.as_path(), &e.meta)).collect();
        let meta = |p: &PathBuf| metas.get(p.as_path()).map(|m| (*m).clone());
        let copies = copies.iter().filter_map(|(a, b)| Some((meta(a)?, meta(b)?))).collect();
        crate::care::Care::of(self.entries.iter().map(|e| (&e.meta, crate::tasks::Facts::of(&e.props))), copies, now)
    }

    /// Open records and unticked task boxes of all notes.
    pub fn open_work(&self) -> crate::tasks::OpenWork {
        crate::tasks::collect(self.entries.iter().map(|e| (&e.meta, e.text.as_str(), e.props.as_slice())))
    }

    /// What the metadata of each note says about its work.
    pub fn facts(&self) -> HashMap<PathBuf, crate::tasks::Facts> {
        self.entries.iter().map(|e| (e.meta.path.clone(), crate::tasks::Facts::of(&e.props))).collect()
    }

    /// The path and the text of each note.
    pub fn texts(&self) -> Vec<(PathBuf, String)> {
        self.entries.iter().map(|e| (e.meta.path.clone(), e.text.clone())).collect()
    }

    /// The metadata of each note.
    pub fn properties(&self) -> impl Iterator<Item = (&NoteMeta, &[(String, Vec<String>)])> {
        self.entries.iter().map(|e| (&e.meta, e.props.as_slice()))
    }

    /// The values used in the metadata of the notes.
    pub fn dictionary(&self) -> crate::dictionary::Dictionary {
        crate::dictionary::Dictionary::build(self.entries.iter().map(|e| e.props.as_slice()))
    }

    /// Notes that contain every term and pass the filters, newest first.
    pub fn search(&self, query: &str, project: Option<&str>, period: Period) -> Vec<Hit<'_>> {
        self.search_with(query, project, period, &[])
    }

    /// Like `search`, and only notes whose metadata gives each value to its property, ignoring case.
    pub fn search_with(&self, query: &str, project: Option<&str>, period: Period, filters: &[MetaFilter]) -> Vec<Hit<'_>> {
        let terms = parse_query(query);
        self.hits(project, period, filters, |e| {
            terms.iter().all(|t| e.folded.contains(t.as_str())).then(|| matching_line(e, &terms))
        })
    }

    /// Like `search_with`, for notes whose text, project or file name the pattern matches.
    pub fn search_regex(&self, re: &Regex, project: Option<&str>, period: Period, filters: &[MetaFilter]) -> Vec<Hit<'_>> {
        self.hits(project, period, filters, |e| {
            let name = e.meta.path.file_name().unwrap_or_default().to_string_lossy();
            let found = re.is_match(&e.text) || re.is_match(&e.meta.project) || re.is_match(&name);
            found.then(|| regex_line(&e.text, re).unwrap_or_else(|| e.meta.title.clone()))
        })
    }

    /// Notes that pass the filters and that `line` finds, with the line it gives, newest first.
    fn hits(&self, project: Option<&str>, period: Period, filters: &[MetaFilter], line: impl Fn(&Entry) -> Option<String>) -> Vec<Hit<'_>> {
        let has = |e: &Entry, (key, value): &MetaFilter| {
            e.props.iter().any(|(k, vs)| k == key && vs.iter().any(|v| v.to_lowercase() == value.to_lowercase()))
        };
        let mut hits: Vec<_> = self
            .entries
            .iter()
            .filter(|e| project.is_none_or(|p| e.meta.project == p))
            .filter(|e| filters.iter().all(|f| has(e, f)))
            .filter(|e| period.contains(e.meta.timestamp))
            .filter_map(|e| line(e).map(|line| Hit { meta: &e.meta, line }))
            .collect();
        hits.sort_by_key(|h| std::cmp::Reverse(h.meta.timestamp));
        hits
    }
}

/// A metadata filter: a property and one of its values.
pub type MetaFilter = (String, String);

type CacheKey = (String, bool, Option<String>, Period, Vec<MetaFilter>, u64);

/// Keeps the last search result, so it is not recomputed on every frame.
#[derive(Default)]
pub struct SearchCache {
    key: Option<CacheKey>,
    rows: Vec<(NoteMeta, String)>,
    pub computed: usize,
}

impl SearchCache {
    /// Rows for this search: its text, and whether that is a regular expression. `generation` changes whenever the index is rebuilt.
    pub fn rows(
        &mut self,
        index: &SearchIndex,
        generation: u64,
        (query, regex): (&str, bool),
        project: Option<&str>,
        period: Period,
        filters: &[MetaFilter],
    ) -> &[(NoteMeta, String)] {
        let key = (query.to_string(), regex, project.map(str::to_string), period, filters.to_vec(), generation);
        if self.key.as_ref() != Some(&key) {
            let hits = match regex.then(|| pattern(query)) {
                None => index.search_with(query, project, period, filters),
                Some(Ok(re)) => index.search_regex(&re, project, period, filters),
                // A pattern that is not valid yet, while it is typed, finds nothing.
                Some(Err(_)) => Vec::new(),
            };
            self.rows = hits.into_iter().map(|h| (h.meta.clone(), h.line)).collect();
            self.key = Some(key);
            self.computed += 1;
        }
        &self.rows
    }
}

/// The first text line that holds a term, cut around the match, or the title.
fn matching_line(e: &Entry, terms: &[String]) -> String {
    if terms.is_empty() {
        return e.meta.title.clone();
    }
    e.text.lines().find_map(|line| window(line.trim(), terms)).unwrap_or_else(|| e.meta.title.clone())
}

/// Folds a line char by char, remembering where each folded char came from.
fn fold_map(line: &str) -> (String, Vec<usize>) {
    let mut folded = String::new();
    let mut origin = Vec::new();
    let mut space = true;
    for (i, ch) in line.chars().enumerate() {
        if ch.is_whitespace() {
            if !space {
                folded.push(' ');
                origin.push(i);
            }
            space = true;
            continue;
        }
        space = false;
        if ch.is_ascii() {
            folded.push(ch.to_ascii_lowercase());
            origin.push(i);
            continue;
        }
        for f in fold(&ch.to_string()).chars() {
            folded.push(f);
            origin.push(i);
        }
    }
    (folded, origin)
}

/// Where a folded term is in the text, as char ranges. Case, accents and kinds of space don't matter.
pub fn find_all(text: &str, term: &str) -> Vec<Range<usize>> {
    if term.trim().is_empty() {
        return Vec::new();
    }
    let (folded, origin) = fold_map(text);
    let (mut byte, mut pos) = (0, 0);
    let mut found: Vec<Range<usize>> = Vec::new();
    for (at, m) in folded.match_indices(term) {
        pos += folded[byte..at].chars().count();
        byte = at;
        let range = origin[pos]..origin[pos + m.chars().count() - 1] + 1;
        // A letter like `ß` folds to two chars and can match twice.
        if found.last().is_none_or(|last| last.end <= range.start) {
            found.push(range);
        }
    }
    found
}

/// Text typed in the find bar with `\t`, `\n` and `\r` turned into a tab, a line break and a carriage return.
/// `\\` is one backslash. Any other backslash stays as typed.
pub fn unescape(typed: &str) -> String {
    let mut out = String::with_capacity(typed.len());
    let mut chars = typed.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Note text as the find bar shows it: the reverse of `unescape`.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}

/// Folds text char by char, keeping every space, tab and line break, and remembers where each folded char came from.
fn fold_exact_map(text: &str) -> (String, Vec<usize>) {
    let mut folded = String::new();
    let mut origin = Vec::new();
    for (i, ch) in text.chars().enumerate() {
        if ch.is_ascii() {
            folded.push(ch.to_ascii_lowercase());
            origin.push(i);
            continue;
        }
        for f in fold(&ch.to_string()).chars() {
            folded.push(f);
            origin.push(i);
        }
    }
    (folded, origin)
}

/// Where the find bar term is in the text, as char ranges. Case and accents don't matter; whitespace must match exactly.
pub fn find_exact(text: &str, term: &str) -> Vec<Range<usize>> {
    let term = fold_exact_map(term).0;
    if term.is_empty() {
        return Vec::new();
    }
    let (folded, origin) = fold_exact_map(text);
    let (mut byte, mut pos) = (0, 0);
    let mut found: Vec<Range<usize>> = Vec::new();
    for (at, m) in folded.match_indices(term.as_str()) {
        pos += folded[byte..at].chars().count();
        byte = at;
        let range = origin[pos]..origin[pos + m.chars().count() - 1] + 1;
        // A letter like `ß` folds to two chars and can match twice.
        if found.last().is_none_or(|last| last.end <= range.start) {
            found.push(range);
        }
    }
    found
}

/// Char range of the match that the result row of this search shows.
/// None if only the project or the filename match.
pub fn locate(text: &str, query: &str) -> Option<Range<usize>> {
    let terms = parse_query(query);
    let first = |part: &str| {
        let hits = terms.iter().filter_map(|t| find_all(part, t).into_iter().next());
        hits.min_by_key(|r| r.start)
    };
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        if let Some(r) = first(line) {
            return Some(start + r.start..start + r.end);
        }
        start += line.chars().count();
    }
    // A phrase can run over a line break.
    first(text)
}

/// The line, or up to LINE_MAX chars of it around the first match, with … where cut.
fn window(line: &str, terms: &[String]) -> Option<String> {
    let (folded, origin) = fold_map(line);
    let byte = terms.iter().filter_map(|t| folded.find(t.as_str())).min()?;
    Some(cut(line, origin[folded[..byte].chars().count()]))
}

/// The line, or up to LINE_MAX chars of it around char `at`, with … where cut.
fn cut(line: &str, at: usize) -> String {
    let chars: Vec<char> = line.chars().collect();
    if chars.len() <= LINE_MAX {
        return line.to_string();
    }
    let start = at.saturating_sub(LEAD).min(chars.len() - LINE_MAX);
    let end = start + LINE_MAX;
    let mut out = String::new();
    if start > 0 {
        out.push('…');
    }
    out.extend(&chars[start..end]);
    if end < chars.len() {
        out.push('…');
    }
    out
}

/// A pattern typed in a find or search box. Case doesn't matter unless the pattern says `(?-i)`; `^` and `$` match at each line.
pub fn pattern(typed: &str) -> Result<Regex, regex::Error> {
    regex::RegexBuilder::new(typed).case_insensitive(true).multi_line(true).build()
}

/// First match of the pattern that is not empty: `a*` also matches nothing between every two chars.
fn first_match<'t>(text: &'t str, re: &Regex) -> Option<regex::Match<'t>> {
    re.find_iter(text).find(|m| !m.is_empty())
}

/// Where the pattern matches in the text, as char ranges. Empty matches are left out.
pub fn regex_all(text: &str, re: &Regex) -> Vec<Range<usize>> {
    let (mut byte, mut pos) = (0, 0);
    let mut found = Vec::new();
    for m in re.find_iter(text).filter(|m| !m.is_empty()) {
        pos += text[byte..m.start()].chars().count();
        byte = m.start();
        found.push(pos..pos + m.as_str().chars().count());
    }
    found
}

/// Char range of the first match of the pattern in the text.
pub fn locate_regex(text: &str, re: &Regex) -> Option<Range<usize>> {
    let m = first_match(text, re)?;
    let start = text[..m.start()].chars().count();
    Some(start..start + m.as_str().chars().count())
}

/// The line that holds the first match, cut around it like a search result line.
fn regex_line(text: &str, re: &Regex) -> Option<String> {
    let m = first_match(text, re)?;
    let start = text[..m.start()].rfind('\n').map_or(0, |i| i + 1);
    let end = text[m.start()..].find('\n').map_or(text.len(), |i| m.start() + i);
    let line = &text[start..end];
    let lead = line.len() - line.trim_start().len();
    let at = text.get(start + lead..m.start()).map_or(0, |s| s.chars().count());
    Some(cut(line.trim(), at))
}

/// The text that takes the place of the match at these bytes: `with`, where `$1` or `${name}` is that group of the match.
pub fn regex_replacement(text: &str, re: &Regex, bytes: Range<usize>, with: &str) -> Option<String> {
    let caps = re.captures_at(text, bytes.start).filter(|c| c.get(0).is_some_and(|m| m.range() == bytes))?;
    let mut out = String::new();
    caps.expand(with, &mut out);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use std::path::PathBuf;

    fn note(day: u32, h: u32, project: &str, name: &str) -> NoteMeta {
        let timestamp = NaiveDate::from_ymd_opt(2026, 12, day).unwrap().and_hms_opt(h, 0, 0).unwrap();
        NoteMeta { path: PathBuf::from(name), timestamp, sep: '-', project: project.into(), title: format!("title {name}") }
    }

    fn index() -> SearchIndex {
        SearchIndex::build(vec![
            (note(1, 9, "infra", "20261201_090000-infra.md"), "# Disk full on db01\ndf -h /var\nnginx reload done".into()),
            (note(2, 9, "ops", "20261202_090000-ops.md"), "Rotate logs\nThe disk is not full".into()),
            (note(3, 9, "infra", "20261203_090000-infra.md"), "Café con el equipo\nkernel update".into()),
            (note(4, 9, "erp_month_end", "20261204_090000_erp_month_end.md"), "checklist".into()),
        ])
    }

    fn found(q: &str, project: Option<&str>, period: Period) -> Vec<String> {
        index().search(q, project, period).iter().map(|h| h.meta.path.display().to_string()).collect()
    }

    #[test]
    fn metadata_filter_and_dictionary() {
        let idx = SearchIndex::build(vec![
            (note(1, 9, "infra", "a.md"), "---\nProduct: RHEL, SAP\nTag: kernel\n---\n# A".into()),
            (note(2, 9, "infra", "b.md"), "---\nProduct: rhel\n---\n# B".into()),
            (note(3, 9, "infra", "c.md"), "# C mentions RHEL in the text".into()),
        ]);
        let names = |f: &[(&str, &str)]| {
            let f: Vec<MetaFilter> = f.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            idx.search_with("", None, Period::All, &f).iter().map(|h| h.meta.path.display().to_string()).collect::<Vec<_>>()
        };
        assert_eq!(names(&[("Product", "RHEL")]), vec!["b.md", "a.md"]);
        assert_eq!(names(&[("Product", "SAP")]), vec!["a.md"]);
        assert_eq!(names(&[("Tag", "RHEL")]), Vec::<String>::new());
        assert_eq!(names(&[]).len(), 3);
        // Filters add up: a note must match all of them.
        assert_eq!(names(&[("Product", "RHEL"), ("Tag", "kernel")]), vec!["a.md"]);
        assert_eq!(names(&[("Product", "RHEL"), ("Product", "SAP")]), vec!["a.md"]);
        let d = idx.dictionary();
        assert_eq!((d.notes, d.properties["Product"].values["RHEL"], d.properties["Product"].values["rhel"]), (2, 1, 1));
    }

    #[test]
    fn fold_ignores_case_and_accents() {
        assert_eq!(fold("Café ÀÉÎÕÜ ñ"), "cafe aeiou n");
    }

    #[test]
    fn fold_gives_the_same_as_folding_the_whole_text_at_once() {
        let whole = |s: &str| {
            let base: String = s.nfkd().filter(|c| !is_combining_mark(*c)).collect();
            base.to_lowercase().replace('ß', "ss").replace('ς', "σ")
        };
        for s in [
            "",
            "Plain ASCII, Line 2\n\tTabs",
            "Café ÀÉÎÕÜ ñ",
            "e\u{301}x A\u{300}\u{327}B",
            "\u{301}starts with a mark",
            "ﬁle Ａｂｃ ½ ㎒",
            "Straße STRASSE ẞ",
            "ΟΔΟΣ οδος ΣΑΣ.",
            "İstanbul ǅ ﬃ",
            "日本語 mixed 한국어 text",
            "emoji 🙂 and ‽",
        ] {
            assert_eq!(fold(s), whole(s), "{s:?}");
        }
    }

    #[test]
    fn fold_handles_ligatures_and_full_width() {
        assert_eq!(fold("ﬁle Ａｂｃ"), "file abc");
    }

    #[test]
    fn fold_handles_sharp_s_and_final_sigma() {
        assert_eq!(fold("Straße STRASSE ẞ"), "strasse strasse ss");
        assert_eq!(fold("ΟΔΟΣ οδος"), "οδοσ οδοσ");
    }

    #[test]
    fn accent_only_query_does_not_panic() {
        let idx = SearchIndex::build(vec![(note(1, 9, "x", "a.md"), "\nsecond".into())]);
        assert_eq!(idx.search("\u{301}", None, Period::All).len(), 1);
    }

    #[test]
    fn snippet_found_through_ligature() {
        let idx = SearchIndex::build(vec![(note(1, 9, "x", "a.md"), "intro\nthe ﬁle is here".into())]);
        assert_eq!(idx.search("file", None, Period::All)[0].line, "the ﬁle is here");
        let idx = SearchIndex::build(vec![(note(1, 9, "x", "a.md"), "intro\nStraße 1".into())]);
        assert_eq!(idx.search("strasse", None, Period::All)[0].line, "Straße 1");
    }

    #[test]
    fn parses_words_and_phrases() {
        assert_eq!(parse_query(r#"nginx "Disk Full" Café"#), ["nginx", "disk full", "cafe"]);
        assert_eq!(parse_query(r#"a "open phrase"#), ["a", "open phrase"]);
        assert_eq!(parse_query("   "), Vec::<String>::new());
        assert_eq!(parse_query("\u{301} ´ x"), ["x"]);
    }

    #[test]
    fn all_words_anywhere() {
        assert_eq!(found("reload NGINX", None, Period::All), ["20261201_090000-infra.md"]);
        assert_eq!(found("disk full", None, Period::All), ["20261202_090000-ops.md", "20261201_090000-infra.md"]);
    }

    #[test]
    fn phrase_must_be_exact() {
        assert_eq!(found(r#""disk full""#, None, Period::All), ["20261201_090000-infra.md"]);
    }

    #[test]
    fn accents_do_not_matter() {
        assert_eq!(found("cafe", None, Period::All), ["20261203_090000-infra.md"]);
    }

    #[test]
    fn project_and_filename_are_searched() {
        assert_eq!(found("erp", None, Period::All), ["20261204_090000_erp_month_end.md"]);
        assert_eq!(found("20261202", None, Period::All), ["20261202_090000-ops.md"]);
    }

    #[test]
    fn filters_by_project_and_period() {
        assert_eq!(found("", Some("infra"), Period::All), ["20261203_090000-infra.md", "20261201_090000-infra.md"]);
        assert_eq!(found("", None, Period::Week(2026, 49)).len(), 4);
        assert_eq!(found("", None, Period::Month(2026, 11)), Vec::<String>::new());
    }

    #[test]
    fn snippet_is_first_matching_line() {
        let idx = index();
        let hits = idx.search("nginx", None, Period::All);
        assert_eq!(hits[0].line, "nginx reload done");
    }

    #[test]
    fn snippet_matches_collapsed_whitespace() {
        let idx = SearchIndex::build(vec![(note(1, 9, "x", "a.md"), "intro\ndisk\t  full here".into())]);
        assert_eq!(idx.search(r#""disk full""#, None, Period::All)[0].line, "disk\t  full here");
    }

    #[test]
    fn long_snippet_gets_ellipsis() {
        let long = format!("{} needle", "x".repeat(100));
        let idx = SearchIndex::build(vec![(note(1, 9, "x", "a.md"), long)]);
        let line = &idx.search("needle", None, Period::All)[0].line;
        assert!(line.contains('…'), "{line}");
        assert!(line.contains("needle"), "{line}");
        assert!(line.chars().count() <= 82);
    }

    fn write(dir: &std::path::Path, name: &str, text: &str) -> NoteMeta {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        let (timestamp, sep, project) = crate::naming::parse_filename(name).unwrap();
        NoteMeta { path, timestamp, sep, project, title: String::new() }
    }

    #[test]
    fn update_reads_only_new_or_changed_files() {
        let tmp = tempfile::tempdir().unwrap();
        let a = write(tmp.path(), "20261201_090000-a.md", "alpha");
        let b = write(tmp.path(), "20261201_100000-b.md", "beta");
        let reads = std::cell::Cell::new(0);
        let read = |p: &std::path::Path| {
            reads.set(reads.get() + 1);
            std::fs::read_to_string(p).unwrap()
        };
        let mut idx = SearchIndex::default();
        idx.update(&[a.clone(), b.clone()], read);
        assert_eq!(reads.get(), 2);
        let c = write(tmp.path(), "20261201_110000-c.md", "gamma");
        idx.update(&[a.clone(), b.clone(), c.clone()], read);
        assert_eq!(reads.get(), 3);
        write(tmp.path(), "20261201_090000-a.md", "alpha changed");
        idx.update(&[a.clone(), c.clone()], read);
        assert_eq!(reads.get(), 4);
        assert_eq!(idx.search("changed", None, Period::All).len(), 1);
        assert!(idx.search("beta", None, Period::All).is_empty());
    }

    fn found_regex(q: &str) -> Vec<(String, String)> {
        let re = pattern(q).unwrap();
        let idx = index();
        idx.search_regex(&re, None, Period::All, &[]).iter().map(|h| (h.meta.path.display().to_string(), h.line.clone())).collect()
    }

    #[test]
    fn regex_search_finds_text_project_and_file_name() {
        // Case doesn't matter, and the line shown holds the match.
        assert_eq!(found_regex(r"DB\d\d"), [("20261201_090000-infra.md".into(), "# Disk full on db01".into())]);
        assert_eq!(found_regex(r"(?-i)DB\d\d"), Vec::<(String, String)>::new());
        // `^` matches at each line.
        assert_eq!(found_regex(r"^df -h").len(), 1);
        // Project and file name count too; their notes show their title.
        assert_eq!(found_regex(r"erp_\w+_end").len(), 1);
        assert_eq!(found_regex(r"^ops$")[0].0, "20261202_090000-ops.md");
        // A pattern can run over a line break.
        assert_eq!(found_regex(r"db01\ndf").len(), 1);
        // Accents are not folded in a pattern.
        assert_eq!(found_regex("cafe").len(), 0);
        assert_eq!(found_regex("café").len(), 1);
    }

    #[test]
    fn cache_finds_nothing_for_a_pattern_that_is_not_valid() {
        let idx = index();
        let mut cache = SearchCache::default();
        assert!(cache.rows(&idx, 1, ("disk (", true), None, Period::All, &[]).is_empty());
        assert_eq!(cache.rows(&idx, 1, ("disk.+full", true), None, Period::All, &[]).len(), 2);
        // The same text without regex is two words.
        assert_eq!(cache.rows(&idx, 1, ("disk.+full", false), None, Period::All, &[]).len(), 0);
    }

    #[test]
    fn regex_matches_are_char_ranges_and_never_empty() {
        let re = pattern(r"é\w+").unwrap();
        // Char ranges, not bytes: the second `é` is char 5.
        assert_eq!(regex_all("Café équipe", &re), std::iter::once(5..11).collect::<Vec<_>>());
        assert_eq!(locate_regex("Café équipe", &re), Some(5..11));
        let re = pattern("x*").unwrap();
        assert_eq!(regex_all("axxbx", &re), [1..3, 4..5]);
        assert_eq!(locate_regex("abc", &re), None);
    }

    #[test]
    fn regex_replacement_fills_in_groups() {
        let re = pattern(r"(\w+)@(?<host>\w+)").unwrap();
        let text = "mail root@db01 now";
        assert_eq!(regex_replacement(text, &re, 5..14, "$1 on ${host}").as_deref(), Some("root on db01"));
        assert_eq!(regex_replacement(text, &re, 5..14, "$$1").as_deref(), Some("$1"));
        // Bytes that are not a match give nothing.
        assert_eq!(regex_replacement(text, &re, 0..4, "$1"), None);
    }

    #[test]
    fn long_regex_line_is_cut_around_the_match() {
        let text = format!("title\n   {}needle{}\n", "a ".repeat(60), " b".repeat(60));
        let line = regex_line(&text, &pattern("needle").unwrap()).unwrap();
        assert!(line.starts_with('…') && line.ends_with('…') && line.contains("needle"), "{line}");
        assert_eq!(line.chars().count(), LINE_MAX + 2);
    }

    #[test]
    fn cache_recomputes_only_when_key_changes() {
        let idx = index();
        let mut cache = SearchCache::default();
        cache.rows(&idx, 1, ("disk", false), None, Period::All, &[]);
        cache.rows(&idx, 1, ("disk", false), None, Period::All, &[]);
        assert_eq!(cache.computed, 1);
        assert_eq!(cache.rows(&idx, 1, ("disk", false), Some("ops"), Period::All, &[]).len(), 1);
        cache.rows(&idx, 2, ("disk", false), Some("ops"), Period::All, &[]);
        assert_eq!(cache.computed, 3);
    }

    #[test]
    fn snippet_falls_back_to_title() {
        let idx = index();
        let hits = idx.search("erp", None, Period::All);
        assert_eq!(hits[0].line, "title 20261204_090000_erp_month_end.md");
    }

    fn texts(text: &str, typed: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        find_all(text, &collapse(&fold(typed))).into_iter().map(|r| chars[r].iter().collect()).collect()
    }

    #[test]
    fn find_all_returns_source_text() {
        assert_eq!(texts("Café cafe\nCAFE\u{301}!", "café"), ["Café", "cafe", "CAFE"]);
        assert_eq!(texts("disk\n  full, disk full", "disk  full"), ["disk\n  full", "disk full"]);
        assert_eq!(texts("Straße", "ss"), ["ß"]);
        assert_eq!(texts("ß", "s"), ["ß"]);
        assert_eq!(texts("aaa", "aa"), ["aa"]);
        assert_eq!(texts("abc", "  "), Vec::<String>::new());
        assert_eq!(texts("", "a"), Vec::<String>::new());
    }

    fn exact(text: &str, typed: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        find_exact(text, &unescape(typed)).into_iter().map(|r| chars[r].iter().collect()).collect()
    }

    #[test]
    fn find_exact_matches_whitespace_as_typed() {
        assert_eq!(exact("a  b a b", "  "), ["  "]);
        assert_eq!(exact("a  b a b", " "), [" ", " ", " ", " "]);
        assert_eq!(exact("disk\n  full, disk full", "disk full"), ["disk full"]);
        assert_eq!(exact("a\tb", "\\t"), ["\t"]);
        assert_eq!(exact("x\n\n\ny", "\\n\\n"), ["\n\n"]);
        // Case and accents still don't matter.
        assert_eq!(exact("Café CAFE", "cafe"), ["Café", "CAFE"]);
        assert_eq!(exact("Straße", "ss"), ["ß"]);
        assert_eq!(exact("abc", ""), Vec::<String>::new());
    }

    #[test]
    fn unescape_and_escape() {
        assert_eq!(unescape(r"a\tb\nc\rd\\e"), "a\tb\nc\rd\\e");
        // Other backslashes stay as typed.
        assert_eq!(unescape(r"C:\Users\x\"), r"C:\Users\x\");
        for text in ["a\tb\nc\r\n", r"C:\temp\new", "plain"] {
            assert_eq!(unescape(&escape(text)), text);
        }
        assert_eq!(escape("a\tb\n\\"), r"a\tb\n\\");
    }

    #[test]
    fn locate_gives_the_match_of_the_shown_line() {
        let text = "é first\nthe Disk is\nfull disk";
        assert_eq!(locate(text, "disk full"), Some(12..16));
        // The phrase is only there over a line break.
        assert_eq!(locate(text, "\"is full\""), Some(17..24));
        assert_eq!(locate(text, "nginx"), None);
        assert_eq!(locate(text, ""), None);
    }
}

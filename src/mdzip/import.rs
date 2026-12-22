//! Bringing an `.mdz` archive into a notes folder: a plan the user reviews first, then the files it creates.
//! Nothing that is in the notes folder is ever changed or overwritten.

use std::path::Path;

use chrono::NaiveDateTime;

use std::collections::{HashMap, HashSet};

use super::archive::Archive;
use super::Link;
use crate::import::{Outcome, Report};
use crate::store::NoteMeta;

/// Where the timestamp of a note comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin {
    /// The note has a syspad name already.
    FileName,
    FrontMatter,
    /// `created.when` of the manifest, for an archive with one note.
    Manifest,
    /// The modified time of its ZIP entry.
    Entry,
    /// The time of the import.
    Now,
    /// A support file sorts next to the notes imported with it.
    Notes,
}

/// A Markdown file of the archive and the note it becomes.
#[derive(Clone, Debug, PartialEq)]
pub struct NotePlan {
    /// Its name in the archive.
    pub source: String,
    /// The file name it gets in the notes folder.
    pub name: String,
    pub ts: NaiveDateTime,
    pub from: Origin,
    /// Its text, with LF line endings and no byte order mark.
    pub text: String,
    /// It keeps the syspad name it has.
    pub keep_name: bool,
    /// Imported when ticked.
    pub tick: bool,
    /// The time before it was moved to a free second.
    base: NaiveDateTime,
    /// Its own time and origin, before a support file moved next to the notes.
    own: (NaiveDateTime, Origin),
    /// A note with this name and text is in the notes folder.
    same: bool,
}

/// A file of the archive that is not Markdown, and where it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct ResourcePlan {
    pub source: String,
    pub kind: crate::attachments::Kind,
    /// Its file name in the resources folder of its kind.
    pub name: String,
    /// A file with these bytes is there already, or comes from an earlier entry: nothing is written.
    pub reuse: bool,
}

impl ResourcePlan {
    /// Its path in the notes folder, relative and with `/`.
    pub fn target(&self) -> String {
        format!("{}/{}", self.kind.dir(), self.name)
    }
}

/// What an import will do.
#[derive(Debug, Default)]
pub struct Plan {
    pub notes: Vec<NotePlan>,
    /// README, AGENTS, LICENSE, CHANGELOG, CONTRIBUTING and, from syspad, index.md. Unticked at first.
    pub support: Vec<NotePlan>,
    pub resources: Vec<ResourcePlan>,
    /// One line per thing left out, and why.
    pub report: Vec<String>,
    /// The mode is `document`, also when the manifest has none: the parts of one publication become separate notes.
    pub document_mode: bool,
    /// Why the `entryPoint` of the manifest can't be used, with its code. Shown above the tabs.
    pub entry_warning: Option<String>,
    /// The project of renamed notes.
    pub project: String,
    /// The archive name, the project when none is typed.
    archive_name: String,
}

/// A Markdown file over this size is not imported, as in Import files.
pub const MAX_NOTE: u64 = 5 * 1024 * 1024;

/// Names of support files at the archive root, compared without ASCII case.
const SUPPORT: &[&str] = &["readme", "agents", "license", "changelog", "contributing"];

fn is_markdown(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

/// A support file of the archive: README and the others at the root, and index.md when syspad wrote the archive.
fn is_support(path: &str, from_syspad: bool) -> bool {
    if path.contains('/') {
        return false;
    }
    let stem = path.rsplit_once('.').map_or(path, |(s, _)| s);
    SUPPORT.iter().any(|s| stem.eq_ignore_ascii_case(s)) || (from_syspad && path == "index.md")
}

/// Why the declared `entryPoint` can't be used (MDZip 5.5 rule 1). None when it is fine or not declared.
fn entry_point_problem(manifest: &serde_json::Value, entries: &[super::archive::Entry]) -> Option<super::MdzError> {
    let declared = manifest.get("entryPoint")?.as_str()?;
    let path = declared.strip_prefix("./").unwrap_or(declared);
    if path.ends_with('/') || !is_markdown(path) || super::check_path(path).is_err() {
        return Some(super::MdzError::new("ERR_ENTRYPOINT_INVALID", crate::tr!("mdz-entry-point-invalid", path = declared.to_string())));
    }
    // Names match after NFC, never by case.
    let wanted = super::nfc(path);
    if entries.iter().any(|e| super::nfc(&e.path) == wanted) {
        return None;
    }
    Some(super::MdzError::new("ERR_ENTRYPOINT_MISSING", crate::tr!("mdz-entry-point-missing", path = declared.to_string())))
}

/// The file name without folders.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The project of renamed notes: the typed one, else the archive name.
fn project_of(typed: &str, archive_name: &str) -> String {
    let typed = typed.trim();
    crate::naming::sanitize_project(if typed.is_empty() { archive_name } else { typed })
}

/// Plans the import of `archive` into `notes_dir`. `project` is the typed project; empty takes the archive name.
pub fn plan(archive: &mut Archive, project: &str, notes_dir: &Path, now: NaiveDateTime) -> Plan {
    let manifest = archive.manifest.clone().unwrap_or_default();
    let from_syspad = super::archive::producer(&manifest) == Some("syspad");
    let mut plan = Plan {
        // No mode means document (MDZip 5.7.1); an unknown one was refused when the archive opened.
        document_mode: manifest.get("mode").and_then(|m| m.as_str()).unwrap_or("document") == "document",
        project: project_of(project, &archive.name),
        archive_name: archive.name.clone(),
        ..Plan::default()
    };
    for (path, why) in &archive.skipped {
        plan.report.push(crate::tr!("mdz-report-skipped", path = path.clone(), why = why.clone()));
    }
    plan.entry_warning = entry_point_problem(&manifest, &archive.entries).map(|e| e.to_string());
    let markdown: Vec<_> = archive.entries.iter().filter(|e| is_markdown(&e.path)).cloned().collect();
    let notes = markdown.iter().filter(|e| !is_support(&e.path, from_syspad)).count();
    let created = (notes == 1).then(|| super::archive::created(&manifest)).flatten().map(|t| t.with_timezone(&chrono::Local).naive_local());
    for entry in markdown {
        let text = match archive.read(&entry, MAX_NOTE) {
            Ok(bytes) => bytes,
            Err(e) if e.code == "ERR_LIMIT_EXCEEDED" => {
                plan.report.push(crate::tr!("mdz-report-too-big", path = entry.path.clone(), max = (MAX_NOTE / (1024 * 1024)).to_string()));
                continue;
            }
            Err(e) => {
                plan.report.push(crate::tr!("mdz-report-skipped", path = entry.path.clone(), why = e.to_string()));
                continue;
            }
        };
        let Ok(text) = String::from_utf8(text) else {
            plan.report.push(crate::tr!("mdz-report-not-text", path = entry.path.clone()));
            continue;
        };
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text).replace("\r\n", "\n");
        let support = is_support(&entry.path, from_syspad);
        let own = crate::naming::parse_filename(file_name(&entry.path)).filter(|_| !support);
        let (ts, from) = match (&own, front_matter_date(&text, entry.modified)) {
            (Some((ts, _, _)), _) => (*ts, Origin::FileName),
            (None, Some(ts)) => (ts, Origin::FrontMatter),
            _ => match (created, entry.modified) {
                (Some(ts), _) if !support => (ts, Origin::Manifest),
                (_, Some(ts)) => (ts, Origin::Entry),
                _ => (now, Origin::Now),
            },
        };
        let note = NotePlan { source: entry.path.clone(), name: String::new(), ts, from, text, keep_name: own.is_some(), tick: !support, base: ts, own: (ts, from), same: false };
        if support { plan.support.push(note) } else { plan.notes.push(note) }
    }
    plan_resources(archive, &mut plan, notes_dir);
    let entries: HashSet<String> = archive.entries.iter().map(|e| super::nfc(&e.path)).collect();
    let out = links_out(&plan, &|p| entries.contains(p));
    if out > 0 {
        plan.report.push(crate::tr!("mdz-report-links-out", count = out));
    }
    let project = plan.project.clone();
    rename(&mut plan, &project, notes_dir);
    for n in plan.notes.iter_mut().filter(|n| n.same) {
        n.tick = false;
        plan.report.push(crate::tr!("mdz-report-same", name = n.name.clone()));
    }
    // One file is not a document in parts.
    if plan.document_mode && plan.notes.len() > 1 {
        plan.report.push(crate::tr!("mdz-report-document"));
    }
    plan
}

/// Where each link and image of a note points: source range of the destination, the entry and the fragment.
fn archive_links(text: &str, source: &str, exists: &dyn Fn(&str) -> bool) -> Vec<(std::ops::Range<usize>, Link)> {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut found = Vec::new();
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        let dest = match event {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => dest_url.to_string(),
            _ => continue,
        };
        // The destination is after the last `](` of the source; reference links have none and stay as they are.
        let Some(open) = text[range.clone()].rfind("](") else { continue };
        let from = range.start + open + 2;
        let Some(at) = text[from..range.end].find(&dest) else { continue };
        if dest.is_empty() {
            continue;
        }
        found.push((from + at..from + at + dest.len(), super::resolve(source, &dest, exists)));
    }
    found
}

/// Links of the notes that leave the archive.
fn links_out(plan: &Plan, exists: &dyn Fn(&str) -> bool) -> usize {
    let all = plan.notes.iter().chain(&plan.support);
    all.map(|n| archive_links(&n.text, &n.source, exists).into_iter().filter(|(_, l)| *l == Link::Outside).count()).sum()
}

/// The text with each link to an imported file pointing to its new place. Other links stay as written.
fn rewrite(text: &str, source: &str, places: &HashMap<String, String>, exists: &dyn Fn(&str) -> bool) -> String {
    let mut out = text.to_string();
    let mut links = archive_links(text, source, exists);
    // From the end of the text, so earlier ranges stay right; a link around an image comes before the image.
    links.sort_by_key(|(range, _)| std::cmp::Reverse(range.start));
    for (range, link) in links {
        let Link::Inside { path, fragment } = link else { continue };
        let Some(place) = places.get(&path) else { continue };
        if *place == path {
            continue;
        }
        let mut dest = place.clone();
        if let Some(f) = fragment {
            dest = format!("{dest}#{f}");
        }
        let bracketed = text[..range.start].ends_with('<');
        if !bracketed && crate::attachments::needs_brackets(&dest) {
            dest = format!("<{dest}>");
        }
        out.replace_range(range, &dest);
    }
    out
}

/// Saves the ticked notes and support files, and the resources they need, as the plan says. A file that can't be
/// saved is reported; the others are still saved. Nothing in the notes folder is overwritten.
/// Returns the notes saved, the reports, and the images and attachments written, by kind and name.
pub fn save(plan: &Plan, archive: &mut Archive, notes_dir: &Path) -> (Outcome, Vec<(crate::attachments::Kind, String)>) {
    let entries: HashSet<String> = archive.entries.iter().map(|e| super::nfc(&e.path)).collect();
    let exists = |p: &str| entries.contains(p);
    let all: Vec<&NotePlan> = plan.notes.iter().chain(&plan.support).collect();
    // A resource comes in unless only unticked notes link it.
    let mut wanted: HashSet<String> = HashSet::new();
    let mut unwanted: HashSet<String> = HashSet::new();
    for n in &all {
        for (_, link) in archive_links(&n.text, &n.source, &exists) {
            if let Link::Inside { path, .. } = link {
                if n.tick { wanted.insert(path) } else { unwanted.insert(path) };
            }
        }
    }
    let keep = |r: &ResourcePlan| wanted.contains(&super::nfc(&r.source)) || !unwanted.contains(&super::nfc(&r.source));
    let resources: Vec<&ResourcePlan> = plan.resources.iter().filter(|r| keep(r)).collect();
    let mut places: HashMap<String, String> = HashMap::new();
    for n in all.iter().filter(|n| n.tick || n.same) {
        places.insert(super::nfc(&n.source), n.name.clone());
    }
    for r in &resources {
        places.insert(super::nfc(&r.source), r.target());
    }
    let mut out = Outcome::default();
    let fail = |out: &mut Outcome, what: &str, e: &dyn std::fmt::Display| {
        out.reports.push(Report { line: format!("{what}: {e}"), failed: true });
    };
    let mut written_files = Vec::new();
    for r in resources.iter().filter(|r| !r.reuse) {
        let path = crate::resources::dir(notes_dir, &r.target());
        let entry = archive.entries.iter().find(|e| e.path == r.source).cloned();
        let written = entry.ok_or_else(|| std::io::Error::other("missing")).and_then(|e| {
            let bytes = archive.read(&e, crate::attachments::LIMIT).map_err(std::io::Error::other)?;
            std::fs::create_dir_all(path.parent().unwrap_or(notes_dir))?;
            crate::store::create_file(&path, &bytes)
        });
        match written {
            Ok(()) => written_files.push((r.kind, r.name.clone())),
            Err(e) => fail(&mut out, &r.source, &e),
        }
    }
    for n in all.iter().filter(|n| n.tick) {
        let text = rewrite(&n.text, &n.source, &places, &exists);
        let path = notes_dir.join(&n.name);
        let written = std::fs::create_dir_all(notes_dir).and_then(|()| crate::store::create_file(&path, text.as_bytes()));
        match (written, crate::naming::parse_filename(&n.name)) {
            (Ok(()), Some((timestamp, sep, project))) => {
                out.saved.push(NoteMeta { path, timestamp, sep, project, title: crate::store::title_in(&text) });
            }
            (Ok(()), None) => {}
            (Err(e), _) => fail(&mut out, &n.source, &e),
        }
    }
    (out, written_files)
}

/// Plans every file that is not Markdown nor the manifest: flat, in the resources folder of its kind, under its own
/// name or the next free `name (n).ext`. A name taken by the same bytes is reused, so nothing is written twice.
fn plan_resources(archive: &mut Archive, plan: &mut Plan, notes_dir: &Path) {
    use crate::attachments::{numbered_name, Kind, LIMIT};
    let others: Vec<_> = archive.entries.iter().filter(|e| !is_markdown(&e.path) && e.path != "manifest.json").cloned().collect();
    // The files planned so far: target, entry and a hash of the bytes. Only a matching hash reads the entry again.
    let mut planned: Vec<(String, super::archive::Entry, u64)> = Vec::new();
    let hash = |bytes: &[u8]| {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut h);
        h.finish()
    };
    for entry in others {
        let name = file_name(&entry.path).to_string();
        if name.starts_with('.') {
            plan.report.push(crate::tr!("mdz-report-hidden", path = entry.path.clone()));
            continue;
        }
        let bytes = match archive.read(&entry, LIMIT) {
            Ok(bytes) => bytes,
            Err(e) if e.code == "ERR_LIMIT_EXCEEDED" => {
                plan.report.push(crate::tr!("mdz-report-too-big", path = entry.path.clone(), max = (LIMIT / (1024 * 1024)).to_string()));
                continue;
            }
            Err(e) => {
                plan.report.push(crate::tr!("mdz-report-skipped", path = entry.path.clone(), why = e.to_string()));
                continue;
            }
        };
        let kind = Kind::of(&name);
        let digest = hash(&bytes);
        let mut n = 1;
        let (name, reuse) = loop {
            let candidate = numbered_name(&name, n);
            let target = format!("{}/{candidate}", kind.dir());
            let earlier = planned.iter().find(|(t, _, _)| *t == target).cloned();
            let earlier = earlier.map(|(_, e, d)| d == digest && archive.read(&e, LIMIT).is_ok_and(|b| b == bytes));
            let path = crate::resources::dir(notes_dir, &target);
            let on_disk = path.exists().then(|| std::fs::read(&path).is_ok_and(|b| b == bytes));
            match (earlier, on_disk) {
                (Some(true), _) => break (candidate, true),
                (None, Some(true)) => break (candidate, true),
                (None, None) => break (candidate, false),
                _ => n += 1,
            }
        };
        let resource = ResourcePlan { source: entry.path.clone(), kind, name, reuse };
        if !planned.iter().any(|(t, _, _)| *t == resource.target()) {
            planned.push((resource.target(), entry, digest));
        }
        plan.resources.push(resource);
    }
}

/// The timestamp in the front matter: `Date`, then `date`, then `created`. A date alone takes the time of `entry`.
fn front_matter_date(text: &str, entry: Option<NaiveDateTime>) -> Option<NaiveDateTime> {
    let (pairs, _) = crate::markdown::front_matter(text)?;
    ["Date", "date", "created"].iter().find_map(|key| {
        let value = pairs.iter().rev().find(|(k, _)| k == key)?.1.trim().trim_matches(['"', '\'']);
        parse_date(value, entry)
    })
}

fn parse_date(value: &str, entry: Option<NaiveDateTime>) -> Option<NaiveDateTime> {
    if let Ok(t) = chrono::DateTime::parse_from_rfc3339(value) {
        return Some(t.with_timezone(&chrono::Local).naive_local());
    }
    for format in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"] {
        if let Ok(t) = NaiveDateTime::parse_from_str(value, format) {
            return Some(t);
        }
    }
    let day = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
    Some(day.and_time(entry.map_or(chrono::NaiveTime::MIN, |e| e.time())))
}

/// Gives every note and support file a free name: kept names first, then the renamed notes, then the support files
/// next to the latest ticked note. A name is free if no file and no earlier note of the plan has it.
/// Call it again when a tick changes.
pub fn rename(plan: &mut Plan, project: &str, notes_dir: &Path) {
    use crate::naming::{note_filename, parse_filename, NEW_SEP};
    use std::collections::HashSet;
    plan.project = project_of(project, &plan.archive_name);
    let mut taken: HashSet<String> = HashSet::new();
    let mut free = |ts: NaiveDateTime, sep: char, project: &str, text: Option<&str>| {
        let mut ts = ts;
        loop {
            let name = note_filename(ts, sep, project);
            let path = notes_dir.join(&name);
            let same = text.is_some_and(|t| std::fs::read_to_string(&path).is_ok_and(|old| old.replace("\r\n", "\n") == t));
            if !taken.contains(&name) && (same || !path.exists()) {
                taken.insert(name.clone());
                return (name, ts, same);
            }
            ts += chrono::Duration::seconds(1);
        }
    };
    for n in plan.notes.iter_mut().filter(|n| n.keep_name) {
        let (ts, sep, own) = parse_filename(file_name(&n.source)).unwrap_or((n.base, NEW_SEP, plan.project.clone()));
        (n.name, n.ts, n.same) = free(ts, sep, &own, Some(&n.text));
    }
    for n in plan.notes.iter_mut().filter(|n| !n.keep_name) {
        (n.name, n.ts, _) = free(n.base, NEW_SEP, &plan.project, None);
    }
    let latest = plan.notes.iter().filter(|n| n.tick).map(|n| n.ts).max();
    for n in &mut plan.support {
        (n.base, n.from) = latest.map_or(n.own, |ts| (ts, Origin::Notes));
        (n.name, n.ts, _) = free(n.base, NEW_SEP, &plan.project, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mdzip::archive::{self, tests::zip_of};
    use crate::mdzip::tests::fixture;
    use crate::attachments::Kind;

    fn now() -> NaiveDateTime {
        NaiveDateTime::parse_from_str("2026-12-22 08:00:00", "%Y-%m-%d %H:%M:%S").unwrap()
    }

    /// Plans an archive with these files into `notes`.
    fn plan_of(tmp: &Path, archive_name: &str, files: &[(&str, &[u8])], project: &str) -> Plan {
        let path = zip_of(tmp, archive_name, files);
        let mut a = archive::open(&path).unwrap();
        plan(&mut a, project, &tmp.join("notes"), now())
    }

    fn note<'a>(p: &'a Plan, source: &str) -> &'a NotePlan {
        p.notes.iter().chain(&p.support).find(|n| n.source == source).unwrap_or_else(|| panic!("{source}: {p:?}"))
    }

    fn resource<'a>(p: &'a Plan, source: &str) -> &'a ResourcePlan {
        p.resources.iter().find(|r| r.source == source).unwrap_or_else(|| panic!("{source}: {:?}", p.resources))
    }

    #[test]
    fn resources_are_flattened_without_overwrite() {
        let tmp = tempfile::tempdir().unwrap();
        let images = tmp.path().join("notes/resources/images");
        std::fs::create_dir_all(&images).unwrap();
        std::fs::write(images.join("logo.png"), b"LOGO").unwrap();
        let files: &[(&str, &[u8])] = &[
            ("a.md", b"# A\n"),
            ("images/logo.png", b"LOGO"),
            ("guide/images/logo.png", b"OTHER"),
            ("more/logo.png", b"OTHER"),
            ("data/table.csv", b"a,b"),
            ("manifest.json", b"{}"),
            (".DS_Store", b"x"),
        ];
        let p = plan_of(tmp.path(), "a.mdz", files, "x");
        let first = resource(&p, "images/logo.png");
        assert_eq!((first.kind, first.name.as_str(), first.reuse), (Kind::Image, "logo.png", true));
        let second = resource(&p, "guide/images/logo.png");
        assert_eq!((second.name.as_str(), second.reuse), ("logo (2).png", false));
        // The same bytes as an earlier file of the archive share its name.
        let third = resource(&p, "more/logo.png");
        assert_eq!((third.name.as_str(), third.reuse), ("logo (2).png", true));
        let csv = resource(&p, "data/table.csv");
        assert_eq!((csv.kind, csv.name.as_str()), (Kind::Attachment, "table.csv"));
        assert_eq!(csv.target(), "resources/attachments/table.csv");
        assert!(!p.resources.iter().any(|r| r.source == "manifest.json" || r.source == ".DS_Store"));
        assert!(p.report.iter().any(|l| l.contains(".DS_Store")), "{:?}", p.report);
    }

    #[test]
    fn big_resources_are_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let mut seed = 3u32;
        let big: Vec<u8> = (0..crate::attachments::LIMIT + 1).map(|_| { seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); (seed >> 24) as u8 }).collect();
        let p = plan_of(tmp.path(), "a.mdz", &[("a.md", b"# A\n"), ("big.bin", &big)], "x");
        assert!(p.resources.is_empty());
        assert!(p.report.iter().any(|l| l.contains("big.bin")), "{:?}", p.report);
    }

    fn saved_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".md")).collect();
        names.sort();
        names
    }

    /// Plans and saves an archive with these files into `notes`.
    fn import_of(tmp: &Path, files: &[(&str, &[u8])], edit: impl FnOnce(&mut Plan)) -> (Plan, crate::import::Outcome) {
        let path = zip_of(tmp, "a.mdz", files);
        let mut a = archive::open(&path).unwrap();
        let notes = tmp.join("notes");
        let mut p = plan(&mut a, "x", &notes, now());
        edit(&mut p);
        let (out, _) = save(&p, &mut a, &notes);
        (p, out)
    }

    #[test]
    fn links_are_rewritten() {
        let tmp = tempfile::tempdir().unwrap();
        let intro = "# Intro\n![m](../images/map.png#x) [n](next.md) [o](../../Notes.md) [w](https://example.com) `[c](next.md)`\n\n```\n[d](next.md)\n```\n[nested ![i](../images/map.png)](next.md \"Next\")\n";
        let files: &[(&str, &[u8])] = &[
            ("chapters/intro.md", intro.as_bytes()),
            ("chapters/next.md", b"---\nDate: 2026-03-09 10:00\n---\n# Next\n"),
            ("images/map.png", b"PNG"),
        ];
        let (p, out) = import_of(tmp.path(), files, |_| {});
        assert_eq!(out.saved.len(), 2, "{:?}", out.reports);
        let notes = tmp.path().join("notes");
        let intro_name = &note(&p, "chapters/intro.md").name;
        let text = std::fs::read_to_string(notes.join(intro_name)).unwrap();
        assert!(text.contains("![m](resources/images/map.png#x)"), "{text}");
        assert!(text.contains("[n](20260309_100000-x.md)"), "{text}");
        assert!(text.contains("[o](../../Notes.md)") && text.contains("[w](https://example.com)"), "{text}");
        assert!(text.contains("`[c](next.md)`") && text.contains("[d](next.md)\n```"), "{text}");
        assert!(text.contains("[nested ![i](resources/images/map.png)](20260309_100000-x.md \"Next\")"), "{text}");
        assert_eq!(std::fs::read(notes.join("resources/images/map.png")).unwrap(), b"PNG");
        assert!(p.report.iter().any(|l| l.contains('1') && l.contains("outside")), "{:?}", p.report);
    }

    #[test]
    fn names_with_spaces_get_brackets() {
        let tmp = tempfile::tempdir().unwrap();
        let files: &[(&str, &[u8])] = &[("a.md", b"# A\n[m](docs/My%20Manual.pdf)\n"), ("docs/My Manual.pdf", b"PDF")];
        let (p, _) = import_of(tmp.path(), files, |_| {});
        let text = std::fs::read_to_string(tmp.path().join("notes").join(&note(&p, "a.md").name)).unwrap();
        assert!(text.contains("[m](<resources/attachments/My Manual.pdf>)"), "{text}");
    }

    #[test]
    fn only_ticked_items_are_saved() {
        let tmp = tempfile::tempdir().unwrap();
        let files: &[(&str, &[u8])] = &[
            ("a.md", b"# A\n![p](a.png)\n"),
            ("b.md", b"# B\n![p](b.png)\n"),
            ("README.md", b"# Read me\n"),
            ("a.png", b"A"),
            ("b.png", b"B"),
            ("loose.txt", b"L"),
        ];
        let (p, out) = import_of(tmp.path(), files, |p| {
            p.notes.iter_mut().find(|n| n.source == "b.md").unwrap().tick = false;
            p.support[0].tick = true;
        });
        let notes = tmp.path().join("notes");
        let names = saved_names(&notes);
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(names.contains(&note(&p, "README.md").name));
        assert_eq!(out.saved.len(), 2);
        assert!(notes.join("resources/images/a.png").exists());
        assert!(!notes.join("resources/images/b.png").exists(), "only an unticked note links it");
        assert!(notes.join("resources/attachments/loose.txt").exists(), "no note links it: it comes in");
    }

    #[test]
    fn partial_save_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let files: &[(&str, &[u8])] = &[("a.md", b"---\nDate: 2026-03-01 10:00\n---\n# A\n"), ("b.md", b"---\nDate: 2026-03-02 10:00\n---\n# B\n")];
        let (_, out) = import_of(tmp.path(), files, |p| {
            // Another program takes the name after the plan was made.
            let notes = tmp.path().join("notes");
            std::fs::create_dir_all(&notes).unwrap();
            std::fs::write(notes.join(&p.notes[0].name), "theirs").unwrap();
        });
        assert_eq!(out.saved.len(), 1);
        assert_eq!(out.reports.iter().filter(|r| r.failed).count(), 1, "{:?}", out.reports);
        assert_eq!(std::fs::read_to_string(tmp.path().join("notes/20260301_100000-x.md")).unwrap(), "theirs");
    }

    #[test]
    fn round_trip() {
        use crate::mdzip::export::{export, tests::{opts, put}};
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        let a = put(&src, "20261210_090000-infra.md", b"---\nTag: dns\n---\n\n# A\n![r](resources/images/rack.png)\nSee [B](20261211_080000_old.md#steps).\n");
        let b = put(&src, "20261211_080000_old.md", b"# B\n[c](<resources/attachments/vendor manual.pdf>)\n");
        put(&src, "resources/images/rack.png", b"RACK");
        put(&src, "resources/attachments/vendor manual.pdf", b"PDF");
        let target = tmp.path().join("out.mdz");
        export(&[a, b], &src, &opts(), &target, false).unwrap();
        let dest = tmp.path().join("dest");
        let mut archive = archive::open(&target).unwrap();
        let p = plan(&mut archive, "", &dest, now());
        assert_eq!(p.support.len(), 3, "index, README and AGENTS");
        let (out, files) = save(&p, &mut archive, &dest);
        assert_eq!(files.len(), 2);
        assert!(out.reports.iter().all(|r| !r.failed), "{:?}", out.reports);
        assert_eq!(saved_names(&dest), saved_names(&src));
        for rel in ["20261210_090000-infra.md", "20261211_080000_old.md", "resources/images/rack.png", "resources/attachments/vendor manual.pdf"] {
            assert_eq!(std::fs::read(crate::resources::dir(&dest, rel)).unwrap(), std::fs::read(crate::resources::dir(&src, rel)).unwrap(), "{rel}");
        }
    }

    #[test]
    fn entry_point_cases() {
        let all: serde_json::Value = serde_json::from_slice(&std::fs::read(fixture("entrypoint-cases.json")).unwrap()).unwrap();
        let mut checked = 0;
        for (i, case) in all.as_array().unwrap().iter().enumerate() {
            let name = case["name"].as_str().unwrap();
            // Cases without a manifest test the choice of a main document, which syspad leaves to the user.
            let json = case["manifestJson"].as_str().map(str::to_string).or_else(|| case["manifest"].is_object().then(|| case["manifest"].to_string()));
            let Some(json) = json else { continue };
            let names: Vec<&str> = case["files"].as_array().unwrap().iter().filter_map(|f| f.as_str()).collect();
            let files: Vec<(&str, &[u8])> = names.iter().map(|f| (*f, if *f == "manifest.json" { json.as_bytes() } else { b"x".as_slice() })).collect();
            let tmp = tempfile::tempdir().unwrap();
            let path = zip_of(tmp.path(), &format!("{i}.mdz"), &files);
            let got = match archive::open(&path) {
                Ok(mut a) => plan(&mut a, "", &tmp.path().join("notes"), now()).entry_warning,
                Err(e) => Some(e.to_string()),
            };
            match case["expectedError"].as_str() {
                Some(code) => assert!(got.as_ref().is_some_and(|g| g.ends_with(&format!("({code})"))), "{name}: {got:?}"),
                None => assert_eq!(got, None, "{name}"),
            }
            checked += 1;
        }
        assert_eq!(checked, 15);
    }

    #[test]
    fn a_missing_mode_is_a_document() {
        let tmp = tempfile::tempdir().unwrap();
        let notice = crate::tr!("mdz-report-document");
        let two: &[(&str, &[u8])] = &[("index.md", b"# I\n"), ("b.md", b"# B\n")];
        let p = plan_of(tmp.path(), "none.mdz", two, "");
        assert!(p.document_mode && p.report.contains(&notice), "{:?}", p.report);
        // One file is not "in parts".
        let one = plan_of(tmp.path(), "one.mdz", &two[..1], "");
        assert!(one.document_mode && !one.report.contains(&notice), "{:?}", one.report);
        let project: &[(&str, &[u8])] = &[("manifest.json", br#"{"mode": "project"}"#), two[0], two[1]];
        let p = plan_of(tmp.path(), "project.mdz", project, "");
        assert!(!p.document_mode && !p.report.contains(&notice), "{:?}", p.report);
    }

    #[test]
    fn field_guide_imports() {
        let tmp = tempfile::tempdir().unwrap();
        let mut a = archive::open(&fixture("field-guide.mdz")).unwrap();
        let p = plan(&mut a, "", &tmp.path().join("notes"), now());
        let sources: Vec<&str> = p.notes.iter().map(|n| n.source.as_str()).collect();
        assert_eq!(sources.len(), 4, "{sources:?}");
        for s in ["index.md", "chapters/01-beans.md", "chapters/02 Grinding.md", "chapters/03-caf\u{e9}-au-lait.md"] {
            assert!(sources.contains(&s), "{s}");
        }
        assert!(p.document_mode);
        for n in &p.notes {
            assert!(crate::naming::parse_filename(&n.name).is_some_and(|(_, _, project)| project == "field-guide"), "{}", n.name);
            assert!(!n.name.contains('/'));
            assert!(n.tick);
        }
        let mut names: Vec<&str> = p.notes.iter().map(|n| n.name.as_str()).collect();
        names.dedup();
        assert_eq!(names.len(), 4, "names are unique");
    }

    #[test]
    fn byte_order_mark_and_crlf_are_dropped() {
        let tmp = tempfile::tempdir().unwrap();
        let p = plan_of(tmp.path(), "a.mdz", &[("a.md", b"\xEF\xBB\xBF---\r\nDate: 2026-03-08\r\n---\r\n# A\r\n")], "");
        let n = note(&p, "a.md");
        assert_eq!(n.text, "---\nDate: 2026-03-08\n---\n# A\n");
        // The front matter is still read after the mark.
        assert_eq!(n.from, Origin::FrontMatter);
    }

    #[test]
    fn syspad_names_are_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let notes = tmp.path().join("notes");
        std::fs::create_dir_all(&notes).unwrap();
        std::fs::write(notes.join("20261201_090000-infra.md"), "# Same\n").unwrap();
        let p = plan_of(tmp.path(), "a.mdz", &[("20261201_090000-infra.md", b"# Same\r\n")], "");
        let n = note(&p, "20261201_090000-infra.md");
        assert!(n.keep_name && !n.tick, "already here");
        assert!(p.report.iter().any(|l| l.contains("20261201_090000-infra.md")), "{:?}", p.report);
        let p = plan_of(tmp.path(), "b.mdz", &[("docs/20261201_090000-infra.md", b"# Other\n")], "");
        let n = note(&p, "docs/20261201_090000-infra.md");
        assert_eq!((n.name.as_str(), n.from, n.tick), ("20261201_090001-infra.md", Origin::FileName, true));
    }

    #[test]
    fn timestamp_from_front_matter() {
        let tmp = tempfile::tempdir().unwrap();
        let text = b"---\nDate: 2026-03-08 14:30\nTag: x\n---\n\n# Setup\n";
        let p = plan_of(tmp.path(), "a.mdz", &[("guide/setup.md", text), ("other.md", b"# O\n")], "docs");
        let n = note(&p, "guide/setup.md");
        assert_eq!((n.name.as_str(), n.from), ("20260308_143000-docs.md", Origin::FrontMatter));
        assert_eq!(n.text, String::from_utf8(text.to_vec()).unwrap());
    }

    #[test]
    fn timestamp_from_manifest_or_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let manifest: &[u8] = br#"{"created": {"when": "2026-01-15T09:00:00Z"}}"#;
        let p = plan_of(tmp.path(), "one.mdz", &[("manifest.json", manifest), ("a.md", b"# A\n"), ("README.md", b"# R\n")], "x");
        let local = chrono::DateTime::parse_from_rfc3339("2026-01-15T09:00:00Z").unwrap().with_timezone(&chrono::Local).naive_local();
        assert_eq!((note(&p, "a.md").ts, note(&p, "a.md").from), (local, Origin::Manifest));
        let p = plan_of(tmp.path(), "two.mdz", &[("manifest.json", manifest), ("a.md", b"# A\n"), ("b.md", b"# B\n")], "x");
        let (a, b) = (note(&p, "a.md"), note(&p, "b.md"));
        assert_eq!((a.from, b.from), (Origin::Entry, Origin::Entry));
        assert_eq!(a.ts.to_string(), "2026-03-08 11:20:00");
        assert_eq!(b.ts.to_string(), "2026-03-08 11:20:01", "the next free second");
    }

    #[test]
    fn date_without_time_and_other_keys() {
        let tmp = tempfile::tempdir().unwrap();
        let files: &[(&str, &[u8])] = &[
            ("day.md", b"---\nDate: 2026-03-08\n---\n# D\n"),
            ("rfc.md", b"---\ndate: \"2026-03-09T14:30:00Z\"\n---\n# R\n"),
            ("created.md", b"---\ncreated: 2026-03-10 07:05:09\n---\n# C\n"),
            ("both.md", b"---\ncreated: 2026-01-01\nDate: 2026-03-11 10:00\n---\n# B\n"),
            ("bad.md", b"---\nDate: someday\n---\n# X\n"),
        ];
        let p = plan_of(tmp.path(), "a.mdz", files, "x");
        assert_eq!(note(&p, "day.md").ts.to_string(), "2026-03-08 11:20:00");
        let rfc = chrono::DateTime::parse_from_rfc3339("2026-03-09T14:30:00Z").unwrap().with_timezone(&chrono::Local).naive_local();
        assert_eq!(note(&p, "rfc.md").ts, rfc);
        assert_eq!(note(&p, "created.md").ts.to_string(), "2026-03-10 07:05:09");
        assert_eq!(note(&p, "both.md").ts.to_string(), "2026-03-11 10:00:00");
        assert_eq!(note(&p, "bad.md").from, Origin::Entry);
    }

    #[test]
    fn project_from_archive_name() {
        let tmp = tempfile::tempdir().unwrap();
        let mut p = plan_of(tmp.path(), "Team Notes.mdz", &[("a.md", b"# A\n")], "");
        assert_eq!(p.project, "team-notes");
        assert_eq!(note(&p, "a.md").name, "20260308_112000-team-notes.md");
        rename(&mut p, "Ops", &tmp.path().join("notes"));
        assert_eq!(note(&p, "a.md").name, "20260308_112000-ops.md");
        // An emptied field goes back to the archive name.
        rename(&mut p, " ", &tmp.path().join("notes"));
        assert_eq!(note(&p, "a.md").name, "20260308_112000-team-notes.md");
    }

    #[test]
    fn support_files() {
        let tmp = tempfile::tempdir().unwrap();
        let manifest: &[u8] = br#"{"producer": {"application": {"name": "syspad"}}}"#;
        let files: &[(&str, &[u8])] = &[
            ("manifest.json", manifest),
            ("index.md", b"# Index\n"),
            ("README.md", b"# Read me\n"),
            ("agents.MARKDOWN", b"# Agents\n"),
            ("docs/README.md", b"# Not at the root\n"),
            ("20261201_090000-infra.md", b"# A\n"),
            ("20261205_090000-infra.md", b"# B\n"),
        ];
        let p = plan_of(tmp.path(), "a.mdz", files, "infra");
        let support: Vec<&str> = p.support.iter().map(|n| n.source.as_str()).collect();
        assert_eq!(support, ["index.md", "README.md", "agents.MARKDOWN"]);
        assert!(p.support.iter().all(|n| !n.tick && n.from == Origin::Notes));
        assert!(p.notes.iter().any(|n| n.source == "docs/README.md"));
        // Next to the latest note, each on its own second.
        let names: Vec<&str> = p.support.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["20261205_090001-infra.md", "20261205_090002-infra.md", "20261205_090003-infra.md"]);
        // Unticking the latest note moves them next to the one before.
        let mut p = p;
        p.notes.iter_mut().find(|n| n.source == "20261205_090000-infra.md").unwrap().tick = false;
        rename(&mut p, "infra", &tmp.path().join("notes"));
        assert_eq!(p.support[0].name, "20261201_090001-infra.md");
        // From another producer, index.md is a note.
        let p = plan_of(tmp.path(), "b.mdz", &[("index.md", b"# I\n"), ("README.md", b"# R\n")], "x");
        assert!(p.notes.iter().any(|n| n.source == "index.md"));
        assert_eq!(p.support.len(), 1);
    }

    #[test]
    fn big_and_binary_markdown_is_reported() {
        let tmp = tempfile::tempdir().unwrap();
        // Bytes that don't pack well, so the size limit and not the ratio limit stops it.
        let mut seed = 7u32;
        let big: Vec<u8> = (0..5 * 1024 * 1024 + 1).map(|_| { seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); b'a' + (seed >> 24) as u8 % 26 }).collect();
        let p = plan_of(tmp.path(), "a.mdz", &[("big.md", &big), ("bin.md", b"\xff\xfe\x00x"), ("ok.md", b"# ok")], "x");
        assert_eq!(p.notes.len(), 1);
        assert!(p.report.iter().any(|l| l.contains("big.md")), "{:?}", p.report);
        assert!(p.report.iter().any(|l| l.contains("bin.md")), "{:?}", p.report);
    }
}

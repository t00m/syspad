//! Notes and edits an AI proposes. They wait in the notes folder, out of sync, until the user accepts or discards them.

use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use serde_json::{json, Value};

use crate::metadata::{check, Context};
use crate::redact::{self, MARK};

pub const DIR_NAME: &str = ".syspad-proposals";

/// Most proposals that wait, the longest text of one, and most edits in one.
const WAITING_MAX: usize = 50;
const TEXT_MAX: usize = 200_000;
const EDITS_MAX: usize = 50;
const REASON_MAX: usize = 500;
/// A bigger file is not from syspad.
const FILE_MAX: u64 = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// A new note in this project.
    New { project: String, text: String },
    /// Pieces of a note, each with the text that replaces it. The pieces are as the agent saw them, with secrets hidden.
    Edit { file: String, edits: Vec<(String, String)> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    /// File name without extension.
    pub id: String,
    pub when: String,
    pub agent: String,
    pub reason: String,
    pub change: Change,
}

/// Why an edit can't be made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    Missing,
    Several,
    /// It touches a hidden secret, or would show one.
    Secret,
    Nothing,
}

fn folder(notes_dir: &Path) -> PathBuf {
    notes_dir.join(DIR_NAME)
}

/// Changes when a proposal comes or goes.
pub fn stamp(notes_dir: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(folder(notes_dir)).and_then(|m| m.modified()).ok()
}

/// The proposals that wait, oldest first. Files that make no sense are left out.
pub fn load(notes_dir: &Path) -> Vec<Proposal> {
    let Ok(entries) = std::fs::read_dir(folder(notes_dir)) else { return Vec::new() };
    let mut found: Vec<Proposal> = entries
        .filter_map(|e| {
            let path = e.ok()?.path();
            let id = path.file_name()?.to_str()?.strip_suffix(".json").filter(|n| !n.starts_with('.'))?.to_string();
            std::fs::metadata(&path).ok().filter(|m| m.is_file() && m.len() <= FILE_MAX)?;
            Proposal::parse(id, &std::fs::read_to_string(&path).ok()?)
        })
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// Removes a proposal. One that is already gone is fine.
pub fn remove(notes_dir: &Path, id: &str) -> io::Result<()> {
    match std::fs::remove_file(folder(notes_dir).join(format!("{id}.json"))) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Keeps a proposal until the user decides. The error is for the agent.
pub fn add(notes_dir: &Path, now: NaiveDateTime, agent: &str, reason: &str, change: Change) -> Result<Proposal, String> {
    let waiting = load(notes_dir);
    if waiting.iter().any(|p| p.change == change) {
        return Err("The same proposal already waits for the user".into());
    }
    if waiting.len() >= WAITING_MAX {
        return Err(format!("{WAITING_MAX} proposals already wait. Ask the user to look at them in Syspad first"));
    }
    let line = |text: &str, max: usize| text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect::<String>();
    let mut proposal = Proposal {
        id: String::new(),
        when: now.format("%Y-%m-%d %H:%M").to_string(),
        agent: Some(line(agent, 40)).filter(|a| !a.is_empty()).unwrap_or_else(|| "unknown".into()),
        reason: line(&redact::redact(reason).0, REASON_MAX),
        change,
    };
    let failed = |e: io::Error| format!("Syspad can't keep the proposal: {e}");
    let dir = folder(notes_dir);
    std::fs::create_dir_all(&dir).map_err(failed)?;
    // The process number keeps two agents apart.
    let (time, process) = (now.format("%Y%m%d_%H%M%S"), std::process::id());
    let free = (1..).map(|n| format!("{time}-{n:03}-{process}")).find(|id| !dir.join(format!("{id}.json")).exists());
    proposal.id = free.unwrap_or_default();
    crate::store::write_atomic(&dir.join(format!("{}.json", proposal.id)), &proposal.to_json()).map_err(failed)?;
    Ok(proposal)
}

impl Proposal {
    fn to_json(&self) -> String {
        let change = match &self.change {
            Change::New { project, text } => json!({ "project": project, "text": text }),
            Change::Edit { file, edits } => {
                let edits: Vec<Value> = edits.iter().map(|(old, new)| json!({ "old": old, "new": new })).collect();
                json!({ "file": file, "edits": edits })
            }
        };
        json!({ "when": self.when, "agent": self.agent, "reason": self.reason, "change": change }).to_string()
    }

    fn parse(id: String, text: &str) -> Option<Self> {
        let doc: Value = serde_json::from_str(text).ok()?;
        let of = |v: &Value, key: &str| v[key].as_str().map(str::to_string);
        let change = &doc["change"];
        let change = match of(change, "file") {
            Some(file) => {
                let edits = change["edits"].as_array()?.iter().map(|e| Some((of(e, "old")?, of(e, "new")?)));
                Change::Edit { file, edits: edits.collect::<Option<_>>()? }
            }
            // Cleaned again: the project becomes part of a file name.
            None => Change::New { project: crate::naming::sanitize_project(&of(change, "project")?), text: of(change, "text")? },
        };
        Some(Self { id, when: of(&doc, "when")?, agent: of(&doc, "agent")?, reason: of(&doc, "reason")?, change })
    }
}

/// Where a piece is in the text, when the piece was read with the secrets hidden.
fn place(text: &str, piece: &str) -> Result<Range<usize>, Trouble> {
    if piece.is_empty() {
        return Err(Trouble::Missing);
    }
    let secrets = redact::find(text);
    let shown = redact::redact(text).0;
    // Searched as the agent sees it, so an edit can't test what a secret holds.
    let mut found = shown.match_indices(piece).map(|(i, _)| i);
    let start = found.next().ok_or(Trouble::Missing)?;
    if found.next().is_some() {
        return Err(Trouble::Several);
    }
    let end = start + piece.len();
    // How much longer the real text is than the shown one, up to the piece.
    let (mut longer, mut shorter) = (0, 0);
    for secret in secrets {
        let mark = secret.start + shorter - longer;
        if mark >= end {
            break;
        }
        if mark + MARK.len() > start {
            return Err(Trouble::Secret);
        }
        longer += secret.len();
        shorter += MARK.len();
    }
    Ok(start + longer - shorter..end + longer - shorter)
}

/// The note with all edits made, one after the other.
pub fn apply(text: &str, edits: &[(String, String)]) -> Result<String, Trouble> {
    // Agents write plain line ends, whatever the note has.
    let windows = text.contains("\r\n");
    let ends = |t: &str| if windows { t.replace("\r\n", "\n").replace('\n', "\r\n") } else { t.to_string() };
    let mut out = text.to_string();
    for (old, new) in edits {
        let at = place(&out, &ends(old))?;
        out.replace_range(at, &ends(new));
    }
    if out == text {
        return Err(Trouble::Nothing);
    }
    // Without its label, a secret would no longer be found and hidden.
    let (before, after) = (redact::redact(text).0, redact::redact(&out).0);
    if redact::find(text).into_iter().any(|r| after.contains(&text[r.clone()]) && !before.contains(&text[r])) {
        return Err(Trouble::Secret);
    }
    Ok(out)
}

/// The rules of KB4IT that `new` breaks and `old` did not, one per line.
pub fn broken(old: &str, new: &str, ctx: &Context) -> Vec<String> {
    let known: Vec<String> = check(old, ctx).into_iter().filter(|i| !i.advice).map(|i| i.text).collect();
    check(new, ctx).into_iter().filter(|i| !i.advice && !known.contains(&i.text)).map(|i| i.text).collect()
}

fn refuse(problems: &[String]) -> Result<(), String> {
    if problems.is_empty() {
        return Ok(());
    }
    Err(format!("Not proposed. Put this right and propose it again:\n- {}", problems.join("\n- ")))
}

const SECRET: &str = "The text holds something that looks like a password, token or key. Write [REDACTED] instead";

/// Checks a new note. The error tells the agent what to put right.
pub fn check_new(text: &str, ctx: &Context) -> Result<(), String> {
    if text.len() > TEXT_MAX {
        return Err(format!("The note is too long. The most is {TEXT_MAX} bytes"));
    }
    let mut problems = broken("", text, ctx);
    match crate::metadata::find(text) {
        None => problems.push("The note must start with its metadata: YAML between two --- lines, with Author, Category, Date, DocType, Product, Scope, Status, Tag, Topic and WorkType".into()),
        Some(m) => {
            if !text[m.range.end..].lines().any(|l| l.starts_with("# ")) {
                problems.push("The note has no title: write it as a # heading after the metadata".into());
            }
        }
    }
    if redact::redact(text).1 > 0 {
        problems.push(SECRET.into());
    }
    problems.dedup();
    refuse(&problems)
}

/// Checks edits of a note. The error tells the agent what to put right.
pub fn check_edits(text: &str, edits: &[(String, String)], ctx: &Context) -> Result<(), String> {
    if edits.is_empty() || edits.len() > EDITS_MAX {
        return Err(format!("edits needs between 1 and {EDITS_MAX} items"));
    }
    if edits.iter().map(|(old, new)| old.len() + new.len()).sum::<usize>() > TEXT_MAX {
        return Err(format!("The edits are too long. The most is {TEXT_MAX} bytes"));
    }
    let result = apply(text, edits).map_err(|trouble| match trouble {
        Trouble::Missing => "An old_text is not in the note. Copy it exactly from read_note",
        Trouble::Several => "An old_text is in the note more than once. Add the text around it",
        Trouble::Secret => "An edit touches a hidden secret or the label before it. Leave [REDACTED] and its line as they are",
        Trouble::Nothing => "The edits change nothing",
    })?;
    let mut problems = broken(text, &result, ctx);
    if edits.iter().any(|(_, new)| redact::redact(new).1 > 0) {
        problems.push(SECRET.into());
    }
    if result.trim().is_empty() {
        problems.push("The note would be empty".into());
    }
    refuse(&problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "---\nAuthor: Ana\nCategory: Record\nDate: 2027-01-02 09:00\nDocType: Reference\nProduct: SAP S/4HANA\nScope: Database Administration\nStatus: Open\nTag: space\nTopic: Troubleshooting\nWorkType: Incident\n---\n\n# Archive area full\n\nIt stopped.\n";

    fn now() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(9, 0, 0).unwrap()
    }

    fn ctx() -> Context<'static> {
        Context { now: now(), products: &[] }
    }

    fn edits(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    fn apply(text: &str, list: &[(&str, &str)]) -> Result<String, Trouble> {
        super::apply(text, &edits(list))
    }

    #[test]
    fn edits_land_around_hidden_secrets() {
        let text = "a\npassword: hunter2hunter2hunter2\nb one\npassword: x1y2\nc one\n";
        let expected = text.replace("b one", "b two").replace("c one", "é");
        assert_eq!(apply(text, &[("b one", "b two"), ("c one", "é")]).unwrap(), expected);
        assert_eq!(apply(text, &[("password: [REDACTED]\nb one", "x")]), Err(Trouble::Secret));
        // Taking the label away would show the secret at the next reading.
        assert_eq!(apply(text, &[("a\npassword: ", "a\n")]), Err(Trouble::Secret));
        assert_eq!(apply("x\npassword: hunter2hunter2\n", &[("password: ", "")]), Err(Trouble::Secret));
    }

    #[test]
    fn an_edit_cant_test_a_secret() {
        let text = "password: hunter2hunter2\n";
        assert_eq!(apply(text, &[("hunter2", "x")]), Err(Trouble::Missing));
        assert_eq!(apply(text, &[("wrong", "x")]), Err(Trouble::Missing));
    }

    #[test]
    fn a_piece_must_be_there_once() {
        assert_eq!(apply("a a", &[("a", "b")]), Err(Trouble::Several));
        assert_eq!(apply("a", &[("", "b")]), Err(Trouble::Missing));
        assert_eq!(apply("a", &[("a", "a")]), Err(Trouble::Nothing));
        // The second edit sees what the first one did.
        assert_eq!(apply("a", &[("a", "b"), ("b", "c")]).unwrap(), "c");
        assert_eq!(apply("a\r\nb\r\n", &[("a\nb", "a\nc\nb")]).unwrap(), "a\r\nc\r\nb\r\n");
    }

    #[test]
    fn a_new_note_follows_the_rules() {
        assert_eq!(check_new(NOTE, &ctx()), Ok(()));
        let wrong = NOTE.replace("Status: Open", "Status: Busy").replace("Topic: Troubleshooting\n", "");
        let e = check_new(&wrong, &ctx()).unwrap_err();
        assert!(e.contains("Busy") && e.contains("Topic"), "{e}");
        assert!(check_new("# No metadata\n", &ctx()).unwrap_err().contains("YAML"));
        assert!(check_new(&NOTE.replace("# Archive area full", "text"), &ctx()).is_err());
        assert!(check_new(&format!("{NOTE}password: hunter2hunter2\n"), &ctx()).unwrap_err().contains("[REDACTED]"));
        assert_eq!(check_new(&format!("{NOTE}password: [REDACTED]\n"), &ctx()), Ok(()));
    }

    #[test]
    fn an_edit_answers_only_for_what_it_breaks() {
        let old = NOTE.replace("Status: Open", "Status: Busy");
        assert_eq!(check_edits(&old, &edits(&[("It stopped.", "It runs.")]), &ctx()), Ok(()));
        let e = check_edits(&old, &edits(&[("WorkType: Incident", "WorkType: Meeting")]), &ctx()).unwrap_err();
        assert!(!e.contains("Busy") && e.contains("Record"), "{e}");
        assert!(check_edits(NOTE, &edits(&[("It stopped.", "token=hunter2hunter2")]), &ctx()).is_err());
    }

    #[test]
    fn proposals_wait_until_they_are_removed() {
        let tmp = tempfile::tempdir().unwrap();
        let edit = Change::Edit { file: "20261201_090000-sap.md".into(), edits: edits(&[("a", "b\n\"c\"")]) };
        let first = add(tmp.path(), now(), " claude\ncode ", "Because\nit is wrong", edit.clone()).unwrap();
        assert_eq!((first.agent.as_str(), first.reason.as_str()), ("claude code", "Because it is wrong"));
        assert!(add(tmp.path(), now(), "x", "", edit).is_err());
        let second = add(tmp.path(), now(), "", "", Change::New { project: "sap".into(), text: NOTE.into() }).unwrap();
        std::fs::write(tmp.path().join(DIR_NAME).join("broken.json"), "{").unwrap();
        assert_eq!(load(tmp.path()), [first.clone(), second.clone()]);
        remove(tmp.path(), &first.id).unwrap();
        remove(tmp.path(), &first.id).unwrap();
        assert_eq!(load(tmp.path()), [second]);
    }

    #[test]
    fn a_project_cant_leave_the_notes_folder() {
        let json = r#"{"when":"","agent":"","reason":"","change":{"project":"../../x","text":"t"}}"#;
        let Change::New { project, .. } = Proposal::parse("1".into(), json).unwrap().change else { panic!() };
        assert!(!project.contains('/'), "{project}");
    }
}

//! Open work across the notes: records still open, and task boxes not ticked yet.

use chrono::NaiveDate;

use crate::markdown::{task_lines, TaskLine};
use crate::metadata::PRIORITIES;
use crate::store::NoteMeta;

/// Kinds of work a record is about.
pub const RECORD_WORK: &[&str] = &["Change", "Incident", "Task", "Meeting"];
/// Statuses of a record that is not done yet.
pub const OPEN_STATUSES: &[&str] = &["New", "Open", "Draft", "Planned"];

/// A record whose Status says it is still open.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub meta: NoteMeta,
    pub work: String,
    pub status: String,
    pub priority: Option<String>,
    /// The day it is due, from its DueDate property.
    pub due: Option<NaiveDate>,
}

impl Record {
    /// True when it is due today or was due before.
    pub fn is_due(&self, today: NaiveDate) -> bool {
        self.due.is_some_and(|d| d <= today)
    }
}

/// The day of a due date, with or without a time after it.
pub fn due_day(value: &str) -> Option<NaiveDate> {
    crate::metadata::parse_date(value).map(|d| d.date())
}

/// What the metadata of a note says about its work, for lists and for the top of the preview.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// The kind of note, such as Change or Procedure.
    pub kind: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    /// The note acts on production systems.
    pub production: bool,
    /// The systems it is about.
    pub about: Vec<String>,
    /// When it is due. Only an open record is.
    pub due: Option<NaiveDate>,
    /// A record of work: a change, an incident, a task or a meeting.
    pub record: bool,
}

impl Facts {
    pub fn of(props: &[(String, Vec<String>)]) -> Self {
        let text = |key: &str| value(props, key).map(str::trim).filter(|v| !v.is_empty()).map(str::to_string);
        let all = |key: &str| props.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_slice()).unwrap_or_default();
        let (category, work) = (text("Category"), text("WorkType"));
        let kind = crate::metadata::Kind::of(category.as_deref(), work.as_deref());
        let record = work.as_deref().and_then(|w| known(w, RECORD_WORK)).is_some();
        let status = text("Status");
        let open = status.as_deref().and_then(|s| known(s, OPEN_STATUSES)).is_some();
        Self {
            kind: kind.map(|k| k.name().to_string()).or(category),
            priority: text("Priority"),
            production: all("Environment").iter().any(|v| v.trim().eq_ignore_ascii_case("production")),
            about: ["Product", "SID", "Server"].into_iter().flat_map(all).filter(|v| !v.trim().is_empty()).cloned().collect(),
            due: value(props, "DueDate").or_else(|| value(props, "Due")).and_then(due_day).filter(|_| record && open),
            status,
            record,
        }
    }
}

/// True for the text of an incident that is not solved yet.
pub fn is_open_incident(text: &str) -> bool {
    let props = crate::metadata::properties(text);
    let is = |key: &str, list: &[&'static str]| value(&props, key).and_then(|v| known(v, list)).is_some();
    is("WorkType", &["Incident"]) && is("Status", OPEN_STATUSES)
}

/// All open work of the notes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenWork {
    /// Highest priority first, then newest first.
    pub records: Vec<Record>,
    /// Notes with boxes not ticked yet, newest first, each with those boxes in order.
    pub boxes: Vec<(NoteMeta, Vec<TaskLine>)>,
}

/// The one value of a property, as written, if the note has it.
fn value<'a>(props: &'a [(String, Vec<String>)], key: &str) -> Option<&'a str> {
    props.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.first()).map(String::as_str)
}

/// The known value this one stands for, ignoring case.
fn known(value: &str, list: &[&'static str]) -> Option<&'static str> {
    list.iter().find(|k| k.eq_ignore_ascii_case(value.trim())).copied()
}

/// Finds the open work in notes, given as note, text and metadata properties.
pub fn collect<'a>(notes: impl Iterator<Item = (&'a NoteMeta, &'a str, &'a [(String, Vec<String>)])>) -> OpenWork {
    let mut open = OpenWork::default();
    for (meta, text, props) in notes {
        let work = value(props, "WorkType").and_then(|w| known(w, RECORD_WORK));
        let status = value(props, "Status").and_then(|s| known(s, OPEN_STATUSES));
        if let (Some(work), Some(status)) = (work, status) {
            let priority = value(props, "Priority").and_then(|p| known(p, PRIORITIES)).map(str::to_string);
            // Notes of older versions have Due.
            let due = value(props, "DueDate").or_else(|| value(props, "Due")).and_then(due_day);
            open.records.push(Record { meta: meta.clone(), work: work.into(), status: status.into(), priority, due });
        }
        let boxes: Vec<TaskLine> = task_lines(text).into_iter().filter(|t| !t.done).collect();
        if !boxes.is_empty() {
            open.boxes.push((meta.clone(), boxes));
        }
    }
    // A record without a known priority comes after those with one.
    let rank = |r: &Record| r.priority.as_deref().and_then(|p| PRIORITIES.iter().position(|k| *k == p)).unwrap_or(PRIORITIES.len());
    open.records.sort_by(|a, b| rank(a).cmp(&rank(b)).then(b.meta.timestamp.cmp(&a.meta.timestamp)));
    open.boxes.sort_by_key(|b| std::cmp::Reverse(b.0.timestamp));
    open
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn note(name: &str) -> NoteMeta {
        let (timestamp, sep, project) = crate::naming::parse_filename(name).unwrap();
        NoteMeta { path: PathBuf::from(name), timestamp, sep, project, title: name.into() }
    }

    fn props(text: &str) -> Vec<(String, Vec<String>)> {
        crate::metadata::properties(text)
    }

    #[test]
    fn open_records_by_priority_then_date() {
        let notes = [
            ("20261201_090000-a.md", "---\nWorkType: Incident\nStatus: open\nPriority: Low\n---\n# A\n"),
            ("20261202_090000-b.md", "---\nWorkType: Change\nStatus: Planned\nPriority: Critical\n---\n# B\n"),
            ("20261203_090000-c.md", "---\nWorkType: Task\nStatus: Completed\nPriority: Critical\n---\n# C\n"),
            ("20261204_090000-d.md", "---\nWorkType: Knowledge\nStatus: Draft\n---\n# D\n"),
            ("20261205_090000-e.md", "---\nWorkType: Meeting\nStatus: New\n---\n# E\n"),
            ("20261206_090000-f.md", "---\nWorkType: Incident\nStatus: New\nPriority: Low\n---\n# F\n"),
        ];
        let metas: Vec<_> = notes.iter().map(|(n, _)| note(n)).collect();
        let all: Vec<_> = notes.iter().map(|(_, t)| props(t)).collect();
        let open = collect(metas.iter().zip(notes.iter()).zip(all.iter()).map(|((m, (_, t)), p)| (m, *t, p.as_slice())));
        let order: Vec<_> = open.records.iter().map(|r| r.meta.project.as_str()).collect();
        assert_eq!(order, ["b", "f", "a", "e"]);
        assert_eq!((open.records[2].work.as_str(), open.records[2].status.as_str()), ("Incident", "Open"));
        assert_eq!(open.records[3].priority, None);
    }

    #[test]
    fn facts_come_from_the_metadata() {
        let of = |text: &str| Facts::of(&crate::metadata::properties(text));
        let head = "---\nCategory: Record\nWorkType: Change\nPriority: High\nProduct: RHEL, nginx\nEnvironment: Production\nDueDate: 2026-12-27\n";
        let f = of(&format!("{head}Status: Planned\n---\n"));
        assert_eq!((f.kind.as_deref(), f.status.as_deref(), f.priority.as_deref()), (Some("Change"), Some("Planned"), Some("High")));
        assert!(f.record && f.production);
        assert_eq!(f.about, ["RHEL", "nginx"]);
        assert_eq!(f.due, NaiveDate::from_ymd_opt(2026, 12, 27));
        // Done work is not late.
        assert_eq!(of(&format!("{head}Status: Completed\n---\n")).due, None);
        assert_eq!(of("Just text"), Facts::default());
    }

    #[test]
    fn due_dates_are_read_from_the_due_property() {
        assert_eq!(due_day("2026-12-24"), NaiveDate::from_ymd_opt(2026, 12, 24));
        assert_eq!(due_day("2026-12-24 09:30"), NaiveDate::from_ymd_opt(2026, 12, 24));
        assert_eq!(due_day("24/12/2026"), NaiveDate::from_ymd_opt(2026, 12, 24), "KB4IT reads this form too");
        assert_eq!(due_day("12/24/2026"), None);
        assert_eq!(due_day("2026-12-245"), None);
        let a = note("20261201_090000-a.md");
        let p = props("---\nWorkType: Task\nStatus: Open\nDueDate: 2026-12-20\n---\n");
        let open = collect([(&a, "", p.as_slice())].into_iter());
        let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        assert!(open.records[0].is_due(today));
        assert!(!open.records[0].is_due(today.pred_opt().unwrap()));
        // The template has DueDate; Due is from older versions.
        let old = props("---\nWorkType: Task\nStatus: Open\nDue: 2026-12-20\nDueDate:\n---\n");
        assert_eq!(collect([(&a, "", old.as_slice())].into_iter()).records[0].due, Some(today));
    }

    #[test]
    fn open_boxes_per_note_newest_first() {
        let a = note("20261201_090000-a.md");
        let b = note("20261202_090000-b.md");
        let ta = "- [ ] one\n- [x] two\n";
        let tb = "- [x] done\n";
        let none: Vec<(String, Vec<String>)> = Vec::new();
        let open = collect([(&a, ta, none.as_slice()), (&b, tb, none.as_slice())].into_iter());
        assert_eq!(open.boxes.len(), 1);
        assert_eq!(open.boxes[0].1.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), ["one"]);
    }
}

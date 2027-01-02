//! Notes and open work as text or JSON, for scripts, menus and status bars.

use chrono::NaiveDate;
use serde_json::{json, Value};

use crate::store::{NoteMeta, NoteStore};
use crate::tasks::{collect, OpenWork};

fn name(meta: &NoteMeta) -> String {
    meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The title without its heading marks, or the file name of a note without one. Always one line.
fn title(meta: &NoteMeta) -> String {
    let title = crate::links::plain_title(&meta.title).replace(['\t', '\n', '\r'], " ");
    if title.trim().is_empty() { name(meta) } else { title.trim().to_string() }
}

fn note_json(meta: &NoteMeta) -> Value {
    json!({
        "file": name(meta),
        "path": meta.path.to_string_lossy(),
        "title": title(meta),
        "project": meta.project,
        "date": meta.timestamp.format("%Y-%m-%dT%H:%M:%S").to_string(),
    })
}

/// All notes, newest first: file name, project and title with tabs between them, or a JSON array.
pub fn notes(store: &NoteStore, as_json: bool) -> std::io::Result<String> {
    let mut notes = store.scan()?;
    notes.reverse();
    if as_json {
        return Ok(format!("{}\n", Value::Array(notes.iter().map(note_json).collect())));
    }
    Ok(notes.iter().map(|m| format!("{}\t{}\t{}\n", name(m), m.project, title(m))).collect())
}

/// Open records and boxes of all notes.
pub fn open_work(store: &NoteStore) -> std::io::Result<OpenWork> {
    let notes: Vec<_> = store.scan()?.into_iter().map(|m| (store.load_lossy(&m.path), m)).collect();
    let all: Vec<_> = notes.iter().map(|(text, _)| crate::metadata::properties(text)).collect();
    Ok(collect(notes.iter().zip(&all).map(|((text, meta), props)| (meta, text.as_str(), props.as_slice()))))
}

/// The open work as a JSON object, or as lines: due date or `-`, kind, status, file name and title.
pub fn tasks(work: &OpenWork, today: NaiveDate, as_json: bool) -> String {
    let mut records: Vec<_> = work.records.iter().collect();
    // Due work first, the soonest on top; the rest keeps its order by priority.
    records.sort_by_key(|r| (r.due.is_none(), r.due));
    let boxes: usize = work.boxes.iter().map(|(_, b)| b.len()).sum();
    if !as_json {
        let mut out = String::new();
        for r in records {
            let due = r.due.map_or_else(|| "-".to_string(), |d| d.to_string());
            out.push_str(&format!("{due}\t{}\t{}\t{}\t{}\n", r.work, r.status, name(&r.meta), title(&r.meta)));
        }
        for (meta, lines) in &work.boxes {
            for line in lines {
                out.push_str(&format!("-\tBox\tOpen\t{}\t{}\n", name(meta), line.text.replace('\t', " ")));
            }
        }
        return out;
    }
    let count = |f: &dyn Fn(NaiveDate) -> bool| work.records.iter().filter(|r| r.due.is_some_and(f)).count();
    let with = |meta: &NoteMeta, more: Value| {
        let mut note = note_json(meta);
        if let (Some(note), Value::Object(more)) = (note.as_object_mut(), more) {
            note.extend(more);
        }
        note
    };
    let value = json!({
        "overdue": count(&|d| d < today),
        "today": count(&|d| d == today),
        "open_boxes": boxes,
        "records": records.iter().map(|r| with(&r.meta, json!({
            "work": r.work, "status": r.status, "priority": r.priority, "due": r.due.map(|d| d.to_string()),
        }))).collect::<Vec<_>>(),
        "boxes": work.boxes.iter().map(|(m, lines)| with(m, json!({
            "open": lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(),
        }))).collect::<Vec<_>>(),
    });
    format!("{value}\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn store() -> (tempfile::TempDir, NoteStore) {
        let tmp = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| fs::write(tmp.path().join(name), text).unwrap();
        write("20261201_090000-infra.md", "---\nWorkType: Change\nStatus: Planned\nDueDate: 2026-12-10\nPriority: Low\n---\n\n# Kernel \"update\"\n\n- [ ] drain web01\n- [x] snapshot\n");
        write("20261202_090000-ops.md", "---\nWorkType: Incident\nStatus: Open\nPriority: Critical\n---\n\n# Disk full\n");
        write("20261203_090000-ops.md", "---\nWorkType: Task\nStatus: New\nDueDate: 2026-12-08\n---\n\n# Renew\tcertificate\n");
        write("20261204_090000-x.md", "");
        let store = NoteStore::new(tmp.path().to_path_buf());
        (tmp, store)
    }

    #[test]
    fn notes_newest_first_one_line_each() {
        let (_tmp, store) = store();
        let text = notes(&store, false).unwrap();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines[0], "20261204_090000-x.md\tx\t20261204_090000-x.md");
        assert_eq!(lines[1], "20261203_090000-ops.md\tops\tRenew certificate");
        assert_eq!(lines.len(), 4);
        let all: Value = serde_json::from_str(&notes(&store, true).unwrap()).unwrap();
        assert_eq!(all[3]["title"], "Kernel \"update\"");
        assert_eq!(all[3]["date"], "2026-12-01T09:00:00");
    }

    #[test]
    fn a_missing_folder_has_no_notes() {
        let store = NoteStore::new("/no/such/folder".into());
        assert_eq!(notes(&store, false).unwrap(), "");
        assert_eq!(notes(&store, true).unwrap(), "[]\n");
    }

    #[test]
    fn due_work_comes_first() {
        let (_tmp, store) = store();
        let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let work = open_work(&store).unwrap();
        let text = tasks(&work, today, false);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines[0], "2026-12-08\tTask\tNew\t20261203_090000-ops.md\tRenew certificate");
        assert!(lines[2].starts_with("-\tIncident\tOpen\t"));
        assert_eq!(lines[3], "-\tBox\tOpen\t20261201_090000-infra.md\tdrain web01");
        let v: Value = serde_json::from_str(&tasks(&work, today, true)).unwrap();
        assert_eq!((v["overdue"].as_u64(), v["today"].as_u64(), v["open_boxes"].as_u64()), (Some(1), Some(1), Some(1)));
        assert_eq!(v["records"][1]["due"], "2026-12-10");
        assert_eq!(v["records"][2]["due"], Value::Null);
        assert_eq!(v["boxes"][0]["open"][0], "drain web01");
    }
}

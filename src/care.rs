//! Notes that need care: old drafts, records open for a long time and near copies.

use std::path::PathBuf;
use std::sync::Arc;

use chrono::NaiveDateTime;

use crate::similar::Words;
use crate::store::NoteMeta;
use crate::tasks::{Facts, OPEN_STATUSES};

/// Days until a draft counts as old, and an open record as open for long.
pub const DRAFT_DAYS: i64 = 30;
pub const OPEN_DAYS: i64 = 60;

/// Near copies among all notes, as pairs of paths. With thousands of notes this takes seconds.
pub fn copies(notes: &[(PathBuf, Arc<Words>)]) -> Vec<(PathBuf, PathBuf)> {
    let words: Vec<&Words> = notes.iter().map(|(_, w)| w.as_ref()).collect();
    crate::similar::copies(&words).into_iter().map(|(a, b)| (notes[a].0.clone(), notes[b].0.clone())).collect()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Care {
    /// Each with its age in days, the oldest first.
    pub drafts: Vec<(NoteMeta, i64)>,
    pub records: Vec<(NoteMeta, i64)>,
    /// Two notes that say nearly the same, the older one first.
    pub copies: Vec<(NoteMeta, NoteMeta)>,
}

impl Care {
    pub fn count(&self) -> usize {
        self.drafts.len() + self.records.len() + self.copies.len()
    }

    /// Sorts the notes by what they need. A record is never also an old draft.
    pub fn of<'a>(notes: impl Iterator<Item = (&'a NoteMeta, Facts)>, copies: Vec<(NoteMeta, NoteMeta)>, now: NaiveDateTime) -> Self {
        let mut care = Self::default();
        for (meta, facts) in notes {
            let days = (now - meta.timestamp).num_days();
            let is = |s: &str| facts.status.as_deref().is_some_and(|v| v.trim().eq_ignore_ascii_case(s));
            // A record planned for later is not late.
            let planned = facts.due.is_some_and(|d| d >= now.date());
            if facts.record && !planned && days >= OPEN_DAYS && OPEN_STATUSES.iter().any(|s| is(s)) {
                care.records.push((meta.clone(), days));
            } else if !facts.record && days >= DRAFT_DAYS && is("Draft") {
                care.drafts.push((meta.clone(), days));
            }
        }
        for list in [&mut care.drafts, &mut care.records] {
            list.sort_by_key(|(_, days)| std::cmp::Reverse(*days));
        }
        care.copies = copies.into_iter().map(|(a, b)| if a.timestamp <= b.timestamp { (a, b) } else { (b, a) }).collect();
        care.copies.sort_by_key(|(_, newer)| std::cmp::Reverse(newer.timestamp));
        care
    }
}

#[cfg(test)]
mod tests {
    use crate::search::SearchIndex;
    use crate::store::NoteStore;

    #[test]
    fn old_drafts_long_open_records_and_copies() {
        let tmp = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| std::fs::write(tmp.path().join(name), text).unwrap();
        let long: String = (0..40).map(|i| format!("step{i} ")).collect();
        write("20260101_090000-a.md", "---\nStatus: Draft\nWorkType: Knowledge\n---\n\n# Old draft\n");
        write("20261230_090000-a.md", "---\nStatus: Draft\nWorkType: Knowledge\n---\n\n# New draft\n");
        write("20260301_090000-a.md", "---\nStatus: Open\nWorkType: Incident\n---\n\n# Forgotten\n");
        write("20260302_090000-a.md", "---\nStatus: Planned\nWorkType: Change\nDueDate: 2027-02-01\n---\n\n# Later\n");
        write("20260303_090000-a.md", "---\nStatus: Completed\nWorkType: Change\n---\n\n# Done\n");
        write("20261210_090000-b.md", &format!("# Copy\n\n{long}"));
        write("20261209_090000-b.md", &format!("# First\n\n{long}"));
        let store = NoteStore::new(tmp.path().to_path_buf());
        let mut index = SearchIndex::default();
        index.update(&store.scan().unwrap(), |p| store.load_lossy(p));
        let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(9, 0, 0).unwrap();
        let care = index.care(now, &super::copies(&index.words()));
        let titles = |list: &[(crate::store::NoteMeta, i64)]| list.iter().map(|(m, _)| m.title.clone()).collect::<Vec<_>>();
        assert_eq!(titles(&care.drafts), ["# Old draft"]);
        assert_eq!(titles(&care.records), ["# Forgotten"]);
        assert_eq!(care.copies.len(), 1);
        assert_eq!((care.copies[0].0.title.as_str(), care.copies[0].1.title.as_str()), ("# First", "# Copy"));
        assert_eq!(care.count(), 3);
    }
}

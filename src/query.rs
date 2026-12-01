//! Lists and calendar data built from scanned notes.

use std::collections::BTreeSet;

use chrono::NaiveDate;

use std::collections::BTreeMap;

use chrono::{Datelike, Months};

use crate::store::NoteMeta;

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectCount {
    pub name: String,
    pub count: usize,
}

pub fn project_counts(notes: &[NoteMeta]) -> Vec<ProjectCount> {
    let mut map: BTreeMap<&str, usize> = BTreeMap::new();
    for n in notes {
        *map.entry(n.project.as_str()).or_default() += 1;
    }
    map.into_iter().map(|(name, count)| ProjectCount { name: name.to_string(), count }).collect()
}

/// Projects whose name contains the query, ignoring case.
pub fn match_projects(projects: &[ProjectCount], query: &str) -> Vec<String> {
    let q = query.trim().to_lowercase();
    projects
        .iter()
        .filter(|p| p.name.to_lowercase().contains(&q))
        .map(|p| p.name.clone())
        .collect()
}

/// Weeks of the month, Monday first. Cells outside the month are None.
pub fn month_grid(year: i32, month: u32) -> Vec<[Option<u32>; 7]> {
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return Vec::new();
    };
    let days = (first + Months::new(1)).pred_opt().map_or(28, |d| d.day());
    let offset = first.weekday().num_days_from_monday() as usize;
    let mut weeks = Vec::new();
    let mut week = [None; 7];
    for day in 1..=days {
        let col = (offset + day as usize - 1) % 7;
        week[col] = Some(day);
        if col == 6 {
            weeks.push(week);
            week = [None; 7];
        }
    }
    if week.iter().any(Option::is_some) {
        weeks.push(week);
    }
    weeks
}

pub fn days_with_notes(notes: &[NoteMeta], year: i32, month: u32) -> BTreeSet<u32> {
    notes
        .iter()
        .filter(|n| n.timestamp.year() == year && n.timestamp.month() == month)
        .map(|n| n.timestamp.day())
        .collect()
}

/// Notes of one day, oldest first, optionally for one project.
pub fn notes_on_day<'a>(notes: &'a [NoteMeta], day: NaiveDate, project: Option<&str>) -> Vec<&'a NoteMeta> {
    let mut list: Vec<_> = notes
        .iter()
        .filter(|n| n.timestamp.date() == day && project.is_none_or(|p| n.project == p))
        .collect();
    list.sort_by_key(|n| n.timestamp);
    list
}

/// Notes of one project, newest first.
pub fn notes_for_project<'a>(notes: &'a [NoteMeta], project: &str) -> Vec<&'a NoteMeta> {
    let mut list: Vec<_> = notes.iter().filter(|n| n.project == project).collect();
    list.sort_by_key(|n| std::cmp::Reverse(n.timestamp));
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn note(y: i32, m: u32, d: u32, h: u32, project: &str) -> NoteMeta {
        let timestamp = NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, 0, 0).unwrap();
        NoteMeta { path: PathBuf::new(), timestamp, sep: '-', project: project.into(), title: String::new() }
    }

    fn counts(names: &[&str]) -> Vec<ProjectCount> {
        names.iter().map(|n| ProjectCount { name: n.to_string(), count: 1 }).collect()
    }

    #[test]
    fn counts_projects() {
        let notes = [note(2026, 12, 1, 9, "unknown"), note(2026, 12, 1, 10, "infra"), note(2026, 12, 2, 9, "infra")];
        let got: Vec<_> = project_counts(&notes).into_iter().map(|p| (p.name, p.count)).collect();
        assert_eq!(got, [("infra".to_string(), 2), ("unknown".to_string(), 1)]);
    }

    #[test]
    fn matches_case_insensitive() {
        let projects = counts(&["infra-backup", "infra-bastion", "ops"]);
        assert_eq!(match_projects(&projects, "BA"), ["infra-backup", "infra-bastion"]);
        assert_eq!(match_projects(&projects, "").len(), 3);
    }

    #[test]
    fn december_2026_grid() {
        let grid = month_grid(2026, 12);
        assert_eq!(grid[0], [None, Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)]);
        assert_eq!(grid.len(), 5);
        assert_eq!(grid[4][3], Some(31));
        assert_eq!(grid[4][4], None);
    }

    #[test]
    fn february_2027_grid() {
        let grid = month_grid(2027, 2);
        assert_eq!(grid[0], [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7)]);
        assert_eq!(grid.len(), 4);
        assert_eq!(grid[3][6], Some(28));
    }

    #[test]
    fn marks_days_with_notes() {
        let notes = [note(2026, 12, 1, 9, "a"), note(2026, 12, 4, 9, "a"), note(2026, 11, 30, 9, "a")];
        assert_eq!(days_with_notes(&notes, 2026, 12), BTreeSet::from([1, 4]));
    }

    #[test]
    fn day_list_oldest_first_and_filtered() {
        let notes = [note(2026, 12, 1, 15, "infra"), note(2026, 12, 1, 9, "infra"), note(2026, 12, 1, 10, "ops"), note(2026, 12, 2, 9, "infra")];
        let day = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let hours = |v: Vec<&NoteMeta>| v.iter().map(|n| n.timestamp.format("%H").to_string()).collect::<Vec<_>>();
        assert_eq!(hours(notes_on_day(&notes, day, None)), ["09", "10", "15"]);
        assert_eq!(hours(notes_on_day(&notes, day, Some("infra"))), ["09", "15"]);
    }

    #[test]
    fn project_list_newest_first() {
        let notes = [note(2026, 12, 1, 9, "infra"), note(2026, 12, 3, 9, "infra"), note(2026, 12, 2, 9, "ops")];
        let days: Vec<_> = notes_for_project(&notes, "infra").iter().map(|n| n.timestamp.format("%d").to_string()).collect();
        assert_eq!(days, ["03", "01"]);
    }
}

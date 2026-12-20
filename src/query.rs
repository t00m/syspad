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

/// A time range for listing a project's notes. Weeks are ISO weeks, Monday first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Period {
    /// Notes dated on or after this day: the first of last month, when it was made.
    Recent(NaiveDate),
    All,
    Year(i32),
    Month(i32, u32),
    Week(i32, u32),
    Day(NaiveDate),
}

impl Period {
    /// This month and last month, counted from `today`.
    pub fn recent(today: NaiveDate) -> Self {
        let first = today.with_day(1).unwrap_or(today);
        let last_month = first.pred_opt().and_then(|d| d.with_day(1)).unwrap_or(first);
        Period::Recent(last_month)
    }

    pub fn year_of(day: NaiveDate) -> Self {
        Period::Year(day.year())
    }

    pub fn month_of(day: NaiveDate) -> Self {
        Period::Month(day.year(), day.month())
    }

    pub fn day_of(day: NaiveDate) -> Self {
        Period::Day(day)
    }

    /// First day of the period, or None for All.
    pub fn anchor(&self) -> Option<NaiveDate> {
        match *self {
            Period::All | Period::Recent(_) => None,
            Period::Year(y) => NaiveDate::from_ymd_opt(y, 1, 1),
            Period::Month(y, m) => NaiveDate::from_ymd_opt(y, m, 1),
            Period::Week(..) => self.week_start(),
            Period::Day(d) => Some(d),
        }
    }

    /// Day that stands for the period: its first day, or a week's Thursday as in ISO weeks.
    pub fn reference_day(&self) -> Option<NaiveDate> {
        let first = self.anchor()?;
        Some(if let Period::Week(..) = self { first + chrono::Duration::days(3) } else { first })
    }

    /// Period after a calendar click: the week of that day in week view, otherwise that day.
    pub fn clicked(&self, day: NaiveDate) -> Self {
        match self {
            Period::Week(..) => Period::week_of(day),
            _ => Period::Day(day),
        }
    }

    pub fn week_of(day: NaiveDate) -> Self {
        let w = day.iso_week();
        Period::Week(w.year(), w.week())
    }

    pub fn contains(&self, ts: chrono::NaiveDateTime) -> bool {
        let day = ts.date();
        match *self {
            Period::All => true,
            Period::Recent(since) => day >= since,
            Period::Year(y) => day.year() == y,
            Period::Month(y, m) => day.year() == y && day.month() == m,
            Period::Week(..) => Period::week_of(day) == *self,
            Period::Day(d) => day == d,
        }
    }

    pub fn prev(self) -> Self {
        self.step(-1)
    }

    pub fn next(self) -> Self {
        self.step(1)
    }

    fn step(self, dir: i32) -> Self {
        match self {
            Period::All | Period::Recent(_) => self,
            Period::Year(y) => Period::Year(y + dir),
            Period::Month(y, m) => {
                let total = y * 12 + m as i32 - 1 + dir;
                Period::Month(total.div_euclid(12), total.rem_euclid(12) as u32 + 1)
            }
            Period::Week(..) => match self.week_start() {
                Some(monday) => Period::week_of(monday + chrono::Duration::days(7 * dir as i64)),
                None => self,
            },
            Period::Day(d) => Period::Day(d + chrono::Duration::days(dir as i64)),
        }
    }

    pub fn week_start(self) -> Option<NaiveDate> {
        match self {
            Period::Week(y, w) => NaiveDate::from_isoywd_opt(y, w, chrono::Weekday::Mon),
            _ => None,
        }
    }

    pub fn label(&self) -> String {
        match *self {
            Period::All => "All".to_string(),
            Period::Recent(_) => "Recent".to_string(),
            Period::Year(y) => y.to_string(),
            Period::Month(y, m) => NaiveDate::from_ymd_opt(y, m, 1)
                .map_or_else(|| format!("{m}/{y}"), |d| d.format("%B %Y").to_string()),
            Period::Week(y, w) => match self.week_start() {
                Some(mon) => {
                    let sun = mon + chrono::Duration::days(6);
                    // Show years only when the week spans two of them.
                    let fmt = if mon.year() == sun.year() { "%b %-d" } else { "%b %-d, %Y" };
                    format!("Week {w}, {y} ({} to {})", mon.format(fmt), sun.format(fmt))
                }
                None => format!("Week {w}, {y}"),
            },
            Period::Day(d) => d.format("%A, %b %-d, %Y").to_string(),
        }
    }
}

/// Notes of one project inside a period, newest first.
pub fn notes_for_project_in<'a>(notes: &'a [NoteMeta], project: &str, period: Period) -> Vec<&'a NoteMeta> {
    let mut list = notes_for_project(notes, project);
    list.retain(|n| period.contains(n.timestamp));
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
    fn recent_starts_on_the_first_of_last_month() {
        let at = |day: NaiveDate| day.and_hms_opt(9, 0, 0).unwrap();
        let p = Period::recent(d(2026, 12, 15));
        assert_eq!(p, Period::Recent(d(2026, 11, 1)));
        assert!(p.contains(at(d(2026, 11, 1))));
        assert!(p.contains(at(d(2026, 12, 15))));
        assert!(!p.contains(at(d(2026, 10, 31))));
        // A note dated after today is recent too.
        assert!(p.contains(at(d(2027, 2, 1))));
        assert_eq!(Period::recent(d(2027, 1, 2)), Period::Recent(d(2026, 12, 1)));
        assert_eq!(Period::recent(d(2026, 3, 31)), Period::Recent(d(2026, 2, 1)));
    }

    #[test]
    fn recent_acts_like_all_for_steps_and_calendar() {
        let p = Period::recent(d(2026, 12, 15));
        assert_eq!(p.label(), "Recent");
        assert_eq!(p.prev(), p);
        assert_eq!(p.next(), p);
        assert_eq!(p.anchor(), None);
        assert_eq!(p.reference_day(), None);
    }

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn period_contains() {
        let ts = d(2026, 12, 1).and_hms_opt(9, 0, 0).unwrap();
        assert!(Period::All.contains(ts));
        assert!(Period::Year(2026).contains(ts));
        assert!(!Period::Year(2025).contains(ts));
        assert!(Period::Month(2026, 12).contains(ts));
        assert!(!Period::Month(2026, 11).contains(ts));
        assert!(Period::Week(2026, 49).contains(ts));
        assert!(!Period::Week(2026, 48).contains(ts));
    }

    #[test]
    fn period_of_day() {
        let day = d(2026, 12, 1);
        assert_eq!(Period::year_of(day), Period::Year(2026));
        assert_eq!(Period::month_of(day), Period::Month(2026, 12));
        assert_eq!(Period::week_of(day), Period::Week(2026, 49));
        assert_eq!(Period::week_of(d(2027, 1, 1)), Period::Week(2026, 53));
    }

    #[test]
    fn period_steps_across_years() {
        assert_eq!(Period::Month(2027, 1).prev(), Period::Month(2026, 12));
        assert_eq!(Period::Month(2026, 12).next(), Period::Month(2027, 1));
        assert_eq!(Period::Week(2027, 1).prev(), Period::Week(2026, 53));
        assert_eq!(Period::Week(2026, 53).next(), Period::Week(2027, 1));
        assert_eq!(Period::Year(2026).next(), Period::Year(2027));
        assert_eq!(Period::All.next(), Period::All);
    }

    #[test]
    fn period_labels() {
        assert_eq!(Period::All.label(), "All");
        assert_eq!(Period::Year(2026).label(), "2026");
        assert_eq!(Period::Month(2026, 12).label(), "December 2026");
        assert_eq!(Period::Week(2026, 49).label(), "Week 49, 2026 (Nov 30 to Dec 6)");
        assert_eq!(Period::Week(2026, 1).label(), "Week 1, 2026 (Dec 29, 2025 to Jan 4, 2026)");
        assert_eq!(Period::Week(2026, 53).label(), "Week 53, 2026 (Dec 28, 2026 to Jan 3, 2027)");
    }

    #[test]
    fn day_period() {
        let day = d(2026, 12, 1);
        let p = Period::day_of(day);
        assert_eq!(p, Period::Day(day));
        assert!(p.contains(day.and_hms_opt(23, 59, 0).unwrap()));
        assert!(!p.contains(d(2026, 12, 2).and_hms_opt(0, 0, 0).unwrap()));
        assert_eq!(Period::Day(d(2026, 12, 31)).next(), Period::Day(d(2027, 1, 1)));
        assert_eq!(Period::Day(d(2027, 1, 1)).prev(), Period::Day(d(2026, 12, 31)));
        assert_eq!(p.label(), "Tuesday, Dec 1, 2026");
    }

    #[test]
    fn period_anchor_day() {
        assert_eq!(Period::Day(d(2026, 12, 9)).anchor(), Some(d(2026, 12, 9)));
        assert_eq!(Period::Week(2026, 49).anchor(), Some(d(2026, 11, 30)));
        assert_eq!(Period::Month(2026, 12).anchor(), Some(d(2026, 12, 1)));
        assert_eq!(Period::Year(2026).anchor(), Some(d(2026, 1, 1)));
        assert_eq!(Period::All.anchor(), None);
    }

    #[test]
    fn calendar_click_picks_week_or_day() {
        let day = d(2026, 12, 9);
        assert_eq!(Period::Week(2026, 1).clicked(day), Period::Week(2026, 50));
        assert_eq!(Period::Month(2025, 1).clicked(day), Period::Day(day));
        assert_eq!(Period::Day(d(2025, 1, 1)).clicked(day), Period::Day(day));
        assert_eq!(Period::All.clicked(day), Period::Day(day));
    }

    #[test]
    fn a_week_belongs_to_its_thursday() {
        assert_eq!(Period::Week(2026, 49).reference_day(), Some(d(2026, 12, 3)));
        assert_eq!(Period::Week(2026, 1).reference_day(), Some(d(2026, 1, 1)));
        assert_eq!(Period::Month(2026, 12).reference_day(), Some(d(2026, 12, 1)));
        assert_eq!(Period::All.reference_day(), None);
    }

    #[test]
    fn project_notes_in_period() {
        let notes = [note(2026, 11, 30, 9, "infra"), note(2026, 12, 7, 9, "infra"), note(2026, 12, 1, 9, "infra"), note(2026, 12, 1, 9, "ops"), note(2025, 12, 1, 9, "infra")];
        let days = |p| notes_for_project_in(&notes, "infra", p).iter().map(|n| n.timestamp.format("%Y-%m-%d").to_string()).collect::<Vec<_>>();
        assert_eq!(days(Period::Month(2026, 12)), ["2026-12-07", "2026-12-01"]);
        assert_eq!(days(Period::Week(2026, 49)), ["2026-12-01", "2026-11-30"]);
        assert_eq!(days(Period::Year(2025)), ["2025-12-01"]);
        assert_eq!(days(Period::All).len(), 4);
    }

    #[test]
    fn project_list_newest_first() {
        let notes = [note(2026, 12, 1, 9, "infra"), note(2026, 12, 3, 9, "infra"), note(2026, 12, 2, 9, "ops")];
        let days: Vec<_> = notes_for_project(&notes, "infra").iter().map(|n| n.timestamp.format("%d").to_string()).collect();
        assert_eq!(days, ["03", "01"]);
    }
}

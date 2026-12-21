//! Saved searches: a search, a project, a period and metadata filters under a name,
//! kept as JSON in a file next to the notes.

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use serde_json::{json, Value};

use crate::query::Period;

pub const FILE_NAME: &str = ".searches.json";

/// The period of a saved search, counted from the day it is used: this month, this week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodKind {
    Recent,
    All,
    Year,
    Month,
    Week,
    Day,
}

impl PeriodKind {
    pub fn of(p: Period) -> Self {
        match p {
            Period::Recent(_) => Self::Recent,
            Period::All => Self::All,
            Period::Year(..) => Self::Year,
            Period::Month(..) => Self::Month,
            Period::Week(..) => Self::Week,
            Period::Day(_) => Self::Day,
        }
    }

    /// The period of this kind that holds `today`.
    pub fn on(self, today: NaiveDate) -> Period {
        match self {
            Self::Recent => Period::recent(today),
            Self::All => Period::All,
            Self::Year => Period::year_of(today),
            Self::Month => Period::month_of(today),
            Self::Week => Period::week_of(today),
            Self::Day => Period::day_of(today),
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Recent => "recent",
            Self::All => "all",
            Self::Year => "year",
            Self::Month => "month",
            Self::Week => "week",
            Self::Day => "day",
        }
    }

    fn from_word(w: &str) -> Option<Self> {
        [Self::Recent, Self::All, Self::Year, Self::Month, Self::Week, Self::Day].into_iter().find(|k| k.word() == w)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub name: String,
    pub query: String,
    /// The query is a regular expression.
    pub regex: bool,
    pub project: Option<String>,
    pub period: PeriodKind,
    pub filters: Vec<(String, String)>,
}

impl Saved {
    fn to_json(&self) -> Value {
        let filters: Vec<Value> = self.filters.iter().map(|(k, v)| json!([k, v])).collect();
        json!({
            "name": self.name,
            "query": self.query,
            "regex": self.regex,
            "project": self.project,
            "period": self.period.word(),
            "filters": filters,
        })
    }

    fn from_json(v: &Value) -> Option<Self> {
        let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let name = text("name").filter(|n| !n.trim().is_empty())?;
        let filters = v
            .get("filters")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|f| Some((f.get(0)?.as_str()?.to_string(), f.get(1)?.as_str()?.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        let period = text("period").and_then(|w| PeriodKind::from_word(&w)).unwrap_or(PeriodKind::All);
        let regex = v.get("regex").and_then(Value::as_bool).unwrap_or(false);
        Some(Self { name, query: text("query").unwrap_or_default(), regex, project: text("project"), period, filters })
    }
}

#[derive(Debug, Default)]
pub struct Searches {
    file: PathBuf,
    pub list: Vec<Saved>,
}

pub fn parse(text: &str) -> Vec<Saved> {
    let value: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    value.as_array().map(|a| a.iter().filter_map(Saved::from_json).collect()).unwrap_or_default()
}

pub fn render(list: &[Saved]) -> String {
    let all: Vec<Value> = list.iter().map(Saved::to_json).collect();
    let mut text = serde_json::to_string_pretty(&Value::Array(all)).unwrap_or_default();
    text.push('\n');
    text
}

impl Searches {
    /// Reads the saved searches of a notes folder. A missing or broken file means none.
    pub fn load(notes_dir: &Path) -> Self {
        let file = notes_dir.join(FILE_NAME);
        let list = parse(&std::fs::read_to_string(&file).unwrap_or_default());
        Self { file, list }
    }

    /// Picks up changes made by another syspad, or by a sync.
    pub fn reload(&mut self) {
        self.list = parse(&std::fs::read_to_string(&self.file).unwrap_or_default());
    }

    /// Saves a search. One with the same name, ignoring case, is replaced in its place.
    pub fn save(&mut self, search: Saved) -> std::io::Result<()> {
        let same = |s: &Saved| s.name.to_lowercase() == search.name.to_lowercase();
        match self.list.iter().position(same) {
            Some(i) => self.list[i] = search,
            None => self.list.push(search),
        }
        self.write()
    }

    pub fn remove(&mut self, index: usize) -> std::io::Result<()> {
        if index < self.list.len() {
            self.list.remove(index);
        }
        self.write()
    }

    fn write(&self) -> std::io::Result<()> {
        if let Some(dir) = self.file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&self.file, render(&self.list))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(name: &str) -> Saved {
        Saved {
            name: name.into(),
            query: "\"disk full\"".into(),
            regex: false,
            project: Some("infra".into()),
            period: PeriodKind::Month,
            filters: vec![("Product".into(), "RHEL".into()), ("Status".into(), "Draft".into())],
        }
    }

    #[test]
    fn saved_searches_survive_a_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let mut s = Searches::load(tmp.path());
        assert!(s.list.is_empty());
        s.save(saved("Open RHEL")).unwrap();
        s.save(Saved { project: None, period: PeriodKind::All, ..saved("Other") }).unwrap();
        s.save(Saved { query: r"^db\d+ ".into(), regex: true, ..saved("Pattern") }).unwrap();
        assert_eq!(Searches::load(tmp.path()).list, s.list);
        s.remove(2).unwrap();
        // The same name replaces the old one in its place.
        s.save(Saved { query: "kernel".into(), ..saved("open rhel") }).unwrap();
        let again = Searches::load(tmp.path());
        assert_eq!(again.list.len(), 2);
        assert_eq!((again.list[0].name.as_str(), again.list[0].query.as_str()), ("open rhel", "kernel"));
        s.remove(0).unwrap();
        assert_eq!(Searches::load(tmp.path()).list[0].name, "Other");
    }

    #[test]
    fn broken_files_and_entries_are_skipped() {
        assert!(parse("not json").is_empty());
        let list = parse(r#"[{"name": ""}, {"name": "A", "period": "nonsense", "filters": [["Tag"], ["Tag", "x"]]}]"#);
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].period, list[0].filters.clone()), (PeriodKind::All, vec![("Tag".into(), "x".into())]));
    }

    #[test]
    fn period_kinds_follow_the_day_of_use() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        assert_eq!(PeriodKind::Month.on(day), Period::Month(2026, 12));
        assert_eq!(PeriodKind::of(Period::Week(2026, 3)), PeriodKind::Week);
        assert_eq!(PeriodKind::Recent.on(day), Period::recent(day));
    }
}

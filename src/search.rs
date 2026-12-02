//! Full-text search over notes kept in memory.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::query::Period;
use crate::store::NoteMeta;

const LINE_MAX: usize = 80;

/// Lowercase text without accents, so `Café` and `cafe` compare equal.
pub fn fold(s: &str) -> String {
    s.nfd().filter(|c| !is_combining_mark(*c)).collect::<String>().to_lowercase()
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
    terms
}

struct Entry {
    meta: NoteMeta,
    text: String,
    folded: String,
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
        let entries = notes
            .into_iter()
            .map(|(meta, text)| {
                let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                // Whitespace is collapsed so phrases match across line breaks and double spaces.
                let all = format!("{} {} {}", meta.project, name, text);
                let folded = fold(&all).split_whitespace().collect::<Vec<_>>().join(" ");
                Entry { meta, text, folded }
            })
            .collect();
        Self { entries }
    }

    /// Notes that contain every term and pass the filters, newest first.
    pub fn search(&self, query: &str, project: Option<&str>, period: Period) -> Vec<Hit<'_>> {
        let terms = parse_query(query);
        let mut hits: Vec<_> = self
            .entries
            .iter()
            .filter(|e| project.is_none_or(|p| e.meta.project == p))
            .filter(|e| period.contains(e.meta.timestamp))
            .filter(|e| terms.iter().all(|t| e.folded.contains(t.as_str())))
            .map(|e| Hit { meta: &e.meta, line: matching_line(e, &terms) })
            .collect();
        hits.sort_by_key(|h| std::cmp::Reverse(h.meta.timestamp));
        hits
    }
}

/// The first text line that holds a term, or the title when none does.
fn matching_line(e: &Entry, terms: &[String]) -> String {
    let line = e.text.lines().map(str::trim).find(|line| {
        let f = fold(line);
        !line.is_empty() && terms.iter().any(|t| f.contains(t.as_str()))
    });
    match line {
        Some(l) => l.chars().take(LINE_MAX).collect(),
        None => e.meta.title.clone(),
    }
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
    fn fold_ignores_case_and_accents() {
        assert_eq!(fold("Café ÀÉÎÕÜ ñ"), "cafe aeiou n");
    }

    #[test]
    fn parses_words_and_phrases() {
        assert_eq!(parse_query(r#"nginx "Disk Full" Café"#), ["nginx", "disk full", "cafe"]);
        assert_eq!(parse_query(r#"a "open phrase"#), ["a", "open phrase"]);
        assert_eq!(parse_query("   "), Vec::<String>::new());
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
    fn snippet_falls_back_to_title() {
        let idx = index();
        let hits = idx.search("erp", None, Period::All);
        assert_eq!(hits[0].line, "title 20261204_090000_erp_month_end.md");
    }
}

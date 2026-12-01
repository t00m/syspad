//! Note filenames: `{timestamp}-{project}.md`.

use chrono::NaiveDateTime;

pub const TS_FORMAT: &str = "%Y%m%d_%H%M%S";
pub const UNKNOWN: &str = "unknown";

const FORBIDDEN: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

pub fn format_timestamp(ts: NaiveDateTime) -> String {
    ts.format(TS_FORMAT).to_string()
}

/// Turns user input into a project name that is safe in a Windows filename.
pub fn sanitize_project(raw: &str) -> String {
    let kept: String = raw
        .chars()
        .filter(|c| !FORBIDDEN.contains(c) && !c.is_control())
        .collect();
    let joined = kept.split_whitespace().collect::<Vec<_>>().join("-");
    let name = joined.to_lowercase();
    let name = name.trim_end_matches(['.', '-']);
    if name.is_empty() {
        UNKNOWN.to_string()
    } else {
        name.to_string()
    }
}

pub fn note_filename(ts: NaiveDateTime, project: &str) -> String {
    format!("{}-{}.md", format_timestamp(ts), project)
}

/// Returns timestamp and project, or None for files that are not notes.
pub fn parse_filename(name: &str) -> Option<(NaiveDateTime, String)> {
    let stem = name.strip_suffix(".md")?;
    let (ts, project) = stem.split_once('-')?;
    if ts.len() != 15 || project.is_empty() {
        return None;
    }
    let ts = NaiveDateTime::parse_from_str(ts, TS_FORMAT).ok()?;
    Some((ts, project.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, mi, s).unwrap()
    }

    #[test]
    fn formats_timestamp() {
        assert_eq!(format_timestamp(dt(2026, 12, 1, 19, 34, 0)), "20261201_193400");
    }

    #[test]
    fn builds_filename() {
        assert_eq!(
            note_filename(dt(2026, 12, 1, 19, 34, 0), "infra-backup"),
            "20261201_193400-infra-backup.md"
        );
    }

    #[test]
    fn parses_filename_with_dash_in_project() {
        assert_eq!(
            parse_filename("20261201_193400-infra-backup.md"),
            Some((dt(2026, 12, 1, 19, 34, 0), "infra-backup".to_string()))
        );
    }

    #[test]
    fn rejects_foreign_files() {
        assert_eq!(parse_filename("readme.md"), None);
        assert_eq!(parse_filename("20261201_193400-x.txt"), None);
        assert_eq!(parse_filename("20261301_193400-x.md"), None);
        assert_eq!(parse_filename("20261201_193400-.md"), None);
    }

    #[test]
    fn sanitizes_project() {
        assert_eq!(sanitize_project("  My Project?. "), "my-project");
        assert_eq!(sanitize_project("a<b>c:d\"e/f\\g|h*i"), "abcdefghi");
        assert_eq!(sanitize_project("Ünïcode Tools"), "ünïcode-tools");
        assert_eq!(sanitize_project("///"), "unknown");
        assert_eq!(sanitize_project(""), "unknown");
    }
}

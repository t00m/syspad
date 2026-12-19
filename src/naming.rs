//! Note filenames: `{timestamp}-{project}.md`.

use chrono::NaiveDateTime;

pub const TS_FORMAT: &str = "%Y%m%d_%H%M%S";
pub const UNKNOWN: &str = "unknown";
pub const NEW_SEP: char = '-';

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

/// Turns user input into a filename without extension that is safe on Windows. None if nothing is left.
pub fn sanitize_file_stem(raw: &str) -> Option<String> {
    let kept: String = raw.chars().filter(|c| !FORBIDDEN.contains(c) && !c.is_control()).collect();
    let joined = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = joined.trim_matches(['.', ' ']);
    // Windows takes these names for devices, with any extension.
    let device = name.split('.').next().unwrap_or("").trim_end().to_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|d| device.strip_prefix(d).is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit()));
    let reserved = numbered || ["CON", "PRN", "AUX", "NUL"].contains(&device.as_str());
    (!name.is_empty() && !reserved).then(|| name.to_string())
}

/// Form of a timestamp the user types, as the status bar shows it.
pub const TYPED_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

/// Reads a timestamp typed as `YYYY-MM-DD HH:MM:SS`. None for anything else.
pub fn parse_typed(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text.trim(), TYPED_FORMAT).ok()
}

pub fn note_filename(ts: NaiveDateTime, sep: char, project: &str) -> String {
    format!("{}{sep}{project}.md", format_timestamp(ts))
}

/// Returns timestamp, separator (`-` or `_`) and project, or None for other files.
pub fn parse_filename(name: &str) -> Option<(NaiveDateTime, char, String)> {
    let stem = name.strip_suffix(".md")?;
    let ts = stem.get(..15)?;
    let sep = stem.get(15..16)?.chars().next()?;
    let project = stem.get(16..)?;
    if !matches!(sep, '-' | '_') || project.is_empty() {
        return None;
    }
    let ts = NaiveDateTime::parse_from_str(ts, TS_FORMAT).ok()?;
    Some((ts, sep, project.to_string()))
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
            note_filename(dt(2026, 12, 1, 19, 34, 0), '-', "infra-backup"),
            "20261201_193400-infra-backup.md"
        );
    }

    #[test]
    fn parses_filename_with_dash_in_project() {
        assert_eq!(
            parse_filename("20261201_193400-infra-backup.md"),
            Some((dt(2026, 12, 1, 19, 34, 0), '-', "infra-backup".to_string()))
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
    fn parses_underscore_separator() {
        assert_eq!(
            parse_filename("20261201_191608_project_setup.md"),
            Some((dt(2026, 12, 1, 19, 16, 8), '_', "project_setup".to_string()))
        );
    }

    #[test]
    fn rejects_missing_or_bad_separator() {
        assert_eq!(parse_filename("20261201_191608.md"), None);
        assert_eq!(parse_filename("20261201_191608x.md"), None);
        assert_eq!(parse_filename("20261201_191608_.md"), None);
    }

    #[test]
    fn builds_filename_with_separator() {
        assert_eq!(note_filename(dt(2026, 12, 1, 19, 16, 8), '_', "a"), "20261201_191608_a.md");
    }

    #[test]
    fn sanitizes_project() {
        assert_eq!(sanitize_project("  My Project?. "), "my-project");
        assert_eq!(sanitize_project("a<b>c:d\"e/f\\g|h*i"), "abcdefghi");
        assert_eq!(sanitize_project("Ünïcode Tools"), "ünïcode-tools");
        assert_eq!(sanitize_project("///"), "unknown");
        assert_eq!(sanitize_project(""), "unknown");
    }

    #[test]
    fn sanitizes_file_stems() {
        assert_eq!(sanitize_file_stem("  Incident:  DB/01. "), Some("Incident DB01".into()));
        assert_eq!(sanitize_file_stem("../../etc"), Some("etc".into()));
        assert_eq!(sanitize_file_stem("compact"), Some("compact".into()));
        for bad in ["", " . ", "///", "con", "Com1", "nul.x"] {
            assert_eq!(sanitize_file_stem(bad), None, "{bad}");
        }
    }

    #[test]
    fn parses_typed_timestamp() {
        assert_eq!(parse_typed(" 2026-11-30 08:00:00 "), Some(dt(2026, 11, 30, 8, 0, 0)));
        for bad in ["30/11/2026", "2026-11-30", "2026-13-01 00:00:00", "2026-11-30 08:00", ""] {
            assert_eq!(parse_typed(bad), None, "{bad}");
        }
    }
}

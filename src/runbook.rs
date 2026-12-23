//! A Change record started from a Procedure: its steps become task boxes, and a ticked box keeps the time it was ticked.

use chrono::NaiveDateTime;

use crate::metadata;

/// Properties the record takes from the procedure as they are.
const KEPT: &[&str] = &["Author", "Database", "Environment", "OS", "Product", "Scope", "Server", "SID", "Tag", "Topic"];

/// True when the note is a procedure: its Category is Procedure.
pub fn is_procedure(text: &str) -> bool {
    metadata::properties(text).iter().any(|(k, v)| k == "Category" && v.first().is_some_and(|c| c.eq_ignore_ascii_case("Procedure")))
}

/// True when the note is a record of work, whose ticked boxes keep their time.
pub fn is_record(text: &str) -> bool {
    let props = metadata::properties(text);
    props.iter().any(|(k, v)| k == "WorkType" && v.first().is_some_and(|w| crate::tasks::RECORD_WORK.iter().any(|r| r.eq_ignore_ascii_case(w))))
}

/// The text of a heading line, without its marks, if the line is a heading of this level.
fn heading(line: &str, level: usize) -> Option<&str> {
    let rest = line.strip_prefix(&"#".repeat(level))?;
    rest.starts_with(' ').then(|| rest.trim())
}

/// The note's title: its first `# ` heading.
fn title(text: &str) -> String {
    text.lines().find_map(|l| heading(l, 1)).unwrap_or("Procedure").to_string()
}

/// The lines of the `## Steps` section, or of the whole body when it has none.
fn steps_section(text: &str) -> Vec<&str> {
    let body = match metadata::find(text) {
        Some(m) => &text[m.range.end..],
        None => text,
    };
    let lines: Vec<&str> = body.lines().collect();
    match lines.iter().position(|l| heading(l, 2).is_some_and(|h| h.eq_ignore_ascii_case("steps"))) {
        Some(start) => lines[start + 1..].iter().take_while(|l| !l.starts_with("# ") && !l.starts_with("## ")).copied().collect(),
        None => lines.into_iter().filter(|l| heading(l, 1).is_none()).collect(),
    }
}

/// A top-level list item: the text after its `1.`, `1)` or `-` marker.
fn item(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return Some(rest);
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let rest = line.get(digits..)?;
    (digits > 0).then(|| rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))).flatten()
}

/// The steps of a procedure as task boxes. Lines under a step, such as its commands, stay under its box.
pub fn steps(text: &str) -> String {
    let mut out = Vec::new();
    let mut in_item = false;
    for line in steps_section(text) {
        if let Some(rest) = item(line) {
            let rest = rest.trim_start_matches("[ ] ").trim_start_matches("[x] ");
            out.push(format!("- [ ] {rest}"));
            in_item = true;
        } else if in_item && (line.is_empty() || line.starts_with(' ') || line.starts_with('\t')) {
            out.push(line.to_string());
        } else {
            in_item = false;
            out.push(line.to_string());
        }
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    while out.first().is_some_and(|l| l.trim().is_empty()) {
        out.remove(0);
    }
    out.join("\n")
}

/// A Change record to run a procedure: the procedure's properties, its steps as boxes and a link to it.
pub fn change_from(text: &str, file_name: &str, now: NaiveDateTime) -> String {
    let props = metadata::properties(text);
    let title = title(text);
    let one = |key: &str| props.iter().find(|(k, _)| k == key).map(|(_, v)| v.join(", "));
    let mut fields = vec![
        ("Category".to_string(), "Record".to_string()),
        ("Date".to_string(), now.format("%Y-%m-%d %H:%M").to_string()),
        ("DocType".to_string(), "Reference".to_string()),
        ("Priority".to_string(), one("Priority").unwrap_or_else(|| "Normal".into())),
        ("Status".to_string(), "Open".to_string()),
        ("Summary".to_string(), format!("Run the procedure {title}.")),
        ("WorkType".to_string(), "Change".to_string()),
    ];
    fields.extend(KEPT.iter().filter_map(|k| one(k).filter(|v| !v.is_empty()).map(|v| (k.to_string(), v))));
    fields.sort_by(|a, b| a.0.cmp(&b.0));
    let front: String = fields.iter().map(|(k, v)| format!("{k}: {}\n", metadata::quote(v))).collect();
    let link = format!("[{title}]({file_name})");
    let mut steps = steps(text);
    if !steps.contains("- [ ]") {
        steps = format!("- [ ] Follow {link}");
    }
    format!(
        "---\n{front}---\n\n# Change: {title}\n\n## Overview\n\nRun of {link}, started {}.\n\n## Impact\n\n## Rollback\n\n## Steps\n\n{steps}\n\n## References\n\n- {link}\n",
        now.format("%Y-%m-%d %H:%M")
    )
}

/// Ticks or clears the box at `at`, as `toggle_task` does. A ticked box gets ` (done <stamp>)` at the end of its
/// line; clearing it takes that away.
pub fn toggle_stamped(text: &mut String, at: usize, stamp: &str) -> bool {
    let was_done = matches!(text.get(at..at + 3), Some("[x]" | "[X]"));
    if !crate::markdown::toggle_task(text, at) {
        return false;
    }
    let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
    let line = &text[at..end];
    let old = line.rfind(" (done ").filter(|i| line.ends_with(')') && *i > 0).map(|i| at + i);
    if was_done {
        if let Some(start) = old {
            text.replace_range(start..end, "");
        }
    } else if old.is_none() {
        text.insert_str(end, &format!(" (done {stamp})"));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROC: &str = "---\nAuthor: Tomás\nCategory: Procedure\nDate: 2026-12-01\nDocType: How-to guide\nPriority: High\nProduct: RHEL\nScope: Unix Administration\nStatus: Released\nSummary: Update the kernel.\nTag: kernel\nTopic: Upgrade\nWorkType: Knowledge\n---\n\n# Update the kernel\n\n## Introduction\n\nWhy.\n\n## Steps\n\n1. Update the package:\n\n   ```bash\n   dnf update kernel\n   ```\n\n2. Reboot.\n3) Check `uname -r`.\n\n## Verification\n\nIt boots.\n";

    fn now() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap().and_hms_opt(14, 30, 0).unwrap()
    }

    #[test]
    fn steps_become_boxes_with_their_commands() {
        assert_eq!(steps(PROC), "- [ ] Update the package:\n\n   ```bash\n   dnf update kernel\n   ```\n\n- [ ] Reboot.\n- [ ] Check `uname -r`.");
        // Without a Steps section, the list items of the body.
        assert_eq!(steps("# T\n\n1. one\n2. two\n"), "- [ ] one\n- [ ] two");
    }

    #[test]
    fn a_change_is_made_from_a_procedure() {
        let change = change_from(PROC, "20261201_090000-infra.md", now());
        assert!(is_record(&change) && !is_procedure(&change) && is_procedure(PROC));
        assert!(change.starts_with("---\nAuthor: Tomás\nCategory: Record\nDate: 2026-12-20 14:30\nDocType: Reference\nPriority: High\nProduct: RHEL\nScope: Unix Administration\nStatus: Open\nSummary: Run the procedure Update the kernel.\nTag: kernel\nTopic: Upgrade\nWorkType: Change\n---\n\n# Change: Update the kernel\n"), "{change}");
        assert!(change.contains("Run of [Update the kernel](20261201_090000-infra.md), started 2026-12-20 14:30."));
        assert!(change.contains("## Steps\n\n- [ ] Update the package:"));
        assert!(change.ends_with("## References\n\n- [Update the kernel](20261201_090000-infra.md)\n"));
        // The metadata follows the rules the editor checks, apart from what only the user can write.
        let ctx = crate::metadata::Context { now: now(), products: &[] };
        let rules: Vec<_> = crate::metadata::check(&change, &ctx).into_iter().filter(|i| !i.advice).map(|i| i.text).collect();
        assert!(rules.is_empty(), "{rules:?}");
    }

    #[test]
    fn values_that_need_quotes_get_them() {
        let change = change_from(&PROC.replace("Product: RHEL", "Product: \"a: \\\"b\\\"\""), "a.md", now());
        assert_eq!(metadata::properties(&change).into_iter().find(|(k, _)| k == "Product").unwrap().1, vec!["a: \"b\""]);
    }

    #[test]
    fn a_procedure_without_steps_links_to_it() {
        let change = change_from("---\nCategory: Procedure\n---\n\n# Restart\n\nJust restart it.\n", "a.md", now());
        assert!(change.contains("## Steps\n\n- [ ] Follow [Restart](a.md)\n"), "{change}");
    }

    #[test]
    fn ticked_boxes_keep_their_time() {
        let mut text = "- [ ] Reboot.\n- [ ] Check.\n".to_string();
        assert!(toggle_stamped(&mut text, 2, "2026-12-20 14:31"));
        assert_eq!(text, "- [x] Reboot. (done 2026-12-20 14:31)\n- [ ] Check.\n");
        assert!(toggle_stamped(&mut text, 2, "2026-12-20 14:40"));
        assert_eq!(text, "- [ ] Reboot.\n- [ ] Check.\n");
        let at = text.rfind('[').unwrap();
        assert!(toggle_stamped(&mut text, at, "2026-12-20 14:41"));
        assert_eq!(text, "- [ ] Reboot.\n- [x] Check. (done 2026-12-20 14:41)\n");
        assert!(!toggle_stamped(&mut text, 0, "x"));
    }
}

//! What the user can ask an AI about the notes: the rules each request adds, and what becomes of the answer.

use std::collections::BTreeMap;

use crate::metadata::{self, Context, Kind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Task {
    /// A question or request in the user's words.
    #[default]
    Ask,
    /// Explains the selected text.
    Explain,
    /// Looks for what is missing in a change.
    Review,
    Metadata,
    /// A record from text that is pasted in.
    Incident,
    Change,
    /// A procedure from an incident.
    Procedure,
    /// A report of what happened in the last days.
    Handover,
}

/// Properties an AI suggests values for.
pub const SUGGESTED: [&str; 4] = ["Topic", "Scope", "Product", "Tag"];
/// Most known values of a property in a request, and most values and letters of a suggestion.
const KNOWN_MAX: usize = 40;
const VALUES_MAX: usize = 5;
const VALUE_MAX: usize = 60;

const PLAIN: &str = "Answer in the language of the text below. Be short. Write Markdown, without a title, and with headings of level 3 if you need any. \
Say what you don't know instead of guessing. Name the file of a note when you use it.";

/// Metadata values in use, most used first.
pub type Values = BTreeMap<&'static str, Vec<String>>;

/// Counts the values of the suggested properties in the metadata of some notes.
pub fn values<'a>(notes: impl Iterator<Item = &'a [(String, Vec<String>)]>) -> Values {
    let dictionary = crate::dictionary::Dictionary::build(notes);
    SUGGESTED.into_iter().map(|key| (key, dictionary.suggest(key, "", &[]).into_iter().take(KNOWN_MAX).collect())).collect()
}

impl Task {
    pub const ALL: [Task; 8] =
        [Task::Ask, Task::Explain, Task::Review, Task::Metadata, Task::Incident, Task::Change, Task::Procedure, Task::Handover];

    /// The kind of note the answer is, if it is a whole note.
    pub fn writes(self) -> Option<Kind> {
        match self {
            Task::Incident => Some(Kind::Incident),
            Task::Change => Some(Kind::Change),
            Task::Procedure => Some(Kind::Procedure),
            Task::Handover => Some(Kind::Report),
            _ => None,
        }
    }

    /// True if it works on text that is pasted in.
    pub fn pasted(self) -> bool {
        matches!(self, Task::Incident | Task::Change)
    }

    /// True if it makes sense for a note with this text.
    pub fn fits(self, text: &str) -> bool {
        let work = || {
            let kind = metadata::properties(text).into_iter().find(|(k, _)| k == "WorkType").and_then(|(_, v)| v.into_iter().next());
            kind.unwrap_or_default().to_lowercase()
        };
        match self {
            Task::Incident | Task::Change | Task::Handover => true,
            Task::Review => work() == "change" || crate::runbook::is_procedure(text),
            Task::Procedure => work() == "incident",
            _ => !text.trim().is_empty(),
        }
    }

    /// True if only the AI that answers in syspad can do it.
    pub fn answers_here(self) -> bool {
        self == Task::Metadata || self.writes().is_some()
    }

    /// What is added to the user's words, so that syspad can use the answer.
    pub fn rules(self, values: &Values) -> String {
        let known = || {
            let lines = SUGGESTED.iter().map(|k| format!("{k}: {}", values.get(k).map(|v| v.join(", ")).unwrap_or_default()));
            lines.collect::<Vec<_>>().join("\n")
        };
        if let Some(kind) = self.writes() {
            let more = match self {
                Task::Incident => "Put the events in the Timeline section, one list line each, as `- HH:MM text`, oldest first, with the times of the text. Leave the root cause open unless the text proves it.",
                Task::Change => "Put what was done in the Implementation Plan section, in order, with the commands exactly as in the text. List the times in the Result section.",
                Task::Procedure => "Turn what solved the incident into steps that work the next time. Keep commands exactly as in the note. Leave out what did not help. Say how to check each step. Link the incident in References by its file name, as [Title](file.md).",
                _ => "Write for the person who takes over. Say what was finished, what is still open with its due date, and what to watch. \
                      Link each note you use by its file name, such as [Title](20261201_193400-infra.md). Keep it under two pages.",
            };
            return format!(
                "Answer with one whole note in Markdown and nothing else, in the language of the text below. \
                 Start with metadata between two --- lines: Product, Scope, Tag and Topic. Then one # title and these sections, in order. Start the first section with one sentence that says what the note is for, or what happened. Leave out a section with nothing to say. Write actions to do as `- [ ]` lines.\n{}\n\n{more}\n\n\
                 Never invent a fact. Where something important is missing, write a line that starts with `**Missing:**` and says what.\n\n\
                 Values already in use. Prefer them, and never put one value in two properties. Tags are lowercase:\n{}",
                sections(kind),
                known(),
            );
        }
        match self {
            Task::Metadata => format!(
                "Answer with these four lines and nothing else:\nTopic: value\nScope: value\nProduct: value\nTag: value, value\n\n\
                 Use one value, or a few with commas. Never put one value in two lines. Tags are lowercase and general. Leave a line empty if nothing fits. \
                 Prefer values already in use:\n{}",
                known(),
            ),
            Task::Review => format!(
                "{PLAIN} Check these points, and quote the line each finding is about:\n\
                 1. Is there a rollback, and does it undo every step?\n2. Which commands are risky, and why?\n3. Which steps have no check that they worked?\n\
                 Worst finding first. Say so if a point is fine."
            ),
            _ => PLAIN.to_string(),
        }
    }
}

/// The section headings of a kind of note, from its template.
fn sections(kind: Kind) -> String {
    let text = crate::templates::default_text(kind.name()).unwrap_or_default();
    text.lines().filter(|l| l.starts_with("## ")).collect::<Vec<_>>().join("\n")
}

/// The text without the code fence or the words an AI puts around it.
fn bare(answer: &str) -> &str {
    let answer = answer.trim();
    let fence = |l: &str| l.starts_with("```") && matches!(l[3..].trim(), "" | "markdown" | "md" | "yaml" | "text");
    let mut at = 0;
    for line in answer.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let line = line.trim_end();
        if line == "---" || line.starts_with("# ") {
            return &answer[start..];
        }
        if fence(line) {
            let inner = &answer[at..];
            return inner.trim_end().strip_suffix("```").unwrap_or(inner).trim();
        }
    }
    answer
}

/// A note from the answer: metadata that is known here is set here, and what the rules can repair is repaired.
/// `sources` are file names the note must link to, with their titles.
pub fn note(answer: &str, kind: Kind, author: &str, ctx: &Context, sources: &[(String, String)]) -> String {
    let mut text = bare(answer).to_string();
    if metadata::find(&text).is_none() {
        metadata::add(&mut text, kind, author, ctx.now);
    }
    let date = ctx.now.format(if kind.record() { "%Y-%m-%d %H:%M" } else { "%Y-%m-%d" }).to_string();
    for (key, value) in [
        ("Author", author),
        ("Category", kind.category()),
        ("Date", date.as_str()),
        ("DocType", kind.doc_type()),
        ("Status", kind.status()),
        ("WorkType", kind.work_type()),
    ] {
        metadata::set(&mut text, key, value);
    }
    metadata::fix_all(&mut text, ctx);
    let missing: Vec<String> =
        sources.iter().filter(|(file, _)| !text.contains(&format!("]({file})"))).map(|(file, title)| format!("- [{title}]({file})\n")).collect();
    if !missing.is_empty() {
        text = text.trim_end().to_string();
        let references = "## References";
        let last = text.lines().rfind(|l| l.starts_with("## ")).is_some_and(|l| l.trim() == references);
        text.push_str(if last { "\n" } else { "\n\n## References\n\n" });
        text.push_str(&missing.concat());
    }
    let mut text = text.trim_end().to_string();
    text.push('\n');
    text
}

/// One suggested property, with whether each value is already in use.
#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub key: &'static str,
    pub values: Vec<(String, bool)>,
}

impl Suggestion {
    pub fn text(&self) -> String {
        self.values.iter().map(|(v, _)| v.as_str()).collect::<Vec<_>>().join(", ")
    }
}

/// The metadata an answer suggests. Lines that are something else are left out.
pub fn suggestions(answer: &str, used: &Values) -> Vec<Suggestion> {
    let mut taken: Vec<String> = Vec::new();
    let mut found = Vec::new();
    for key in SUGGESTED {
        let line = answer.lines().find_map(|l| {
            let (k, v) = l.trim_matches(|c: char| c.is_whitespace() || "*-`".contains(c)).split_once(':')?;
            k.trim_matches(['*', '`', ' ']).eq_ignore_ascii_case(key).then(|| v.to_string())
        });
        let known = used.get(key).map(Vec::as_slice).unwrap_or_default();
        let mut values = Vec::new();
        for value in line.unwrap_or_default().split(',') {
            let value = value.trim_matches(|c: char| c.is_whitespace() || c.is_control() || "*`\"'[]".contains(c));
            if value.is_empty() || value.chars().count() > VALUE_MAX || values.len() == VALUES_MAX {
                continue;
            }
            // The spelling in use wins.
            let old = known.iter().find(|k| k.to_lowercase() == value.to_lowercase());
            let value = old.cloned().unwrap_or_else(|| if key == "Tag" { value.to_lowercase() } else { value.to_string() });
            if !taken.contains(&value.to_lowercase()) {
                taken.push(value.to_lowercase());
                values.push((value, old.is_some()));
            }
        }
        if !values.is_empty() {
            found.push(Suggestion { key, values });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Context<'static> {
        let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(9, 0, 0).unwrap();
        Context { now, products: &[] }
    }

    fn used() -> Values {
        let props = [("Topic".to_string(), vec!["Backup".to_string()]), ("Tag".into(), vec!["space".into()])];
        values([props.as_slice()].into_iter())
    }

    #[test]
    fn an_answer_becomes_a_note_that_follows_the_rules() {
        let answer = "Here it is:\n```markdown\n---\nTopic: Backup\nProduct: RHEL\nTag: Space\nScope: Storage\nAuthor: Robot\nStatus: Finished off\n---\n\n# Disk full\n\nIt filled up.\n```\n";
        let text = note(answer, Kind::Incident, "Ana Ruiz", &ctx(), &[]);
        assert!(text.starts_with("---\nAuthor: Ana Ruiz\nCategory: Record\nDate: 2027-01-02 09:00\n"), "{text}");
        assert!(text.contains("Status: New\nTag: space\n") && text.ends_with("It filled up.\n"), "{text}");
        assert_eq!(crate::proposals::check_new(&text, &ctx()), Ok(()));
    }

    #[test]
    fn a_note_keeps_its_own_code_blocks() {
        let text = note("# Steps\n\n```bash\ndf -h\n```\n", Kind::Procedure, "Ana", &ctx(), &[]);
        assert!(text.contains("Category: Procedure") && text.ends_with("# Steps\n\n```bash\ndf -h\n```\n"), "{text}");
        let text = note("```\n---\nTopic: A\n---\n# T\n\n```bash\nls\n```\n```", Kind::Procedure, "Ana", &ctx(), &[]);
        assert!(text.ends_with("```bash\nls\n```\n"), "{text}");
    }

    #[test]
    fn a_procedure_links_its_incident() {
        let source = [("20261201_090000-sap.md".to_string(), "Full disk".to_string())];
        let link = "- [Full disk](20261201_090000-sap.md)\n";
        let text = note("# A\n\nText\n", Kind::Procedure, "Ana", &ctx(), &source);
        assert!(text.ends_with(&format!("Text\n\n## References\n\n{link}")), "{text}");
        let text = note("# A\n\n## References\n\n- x\n", Kind::Procedure, "Ana", &ctx(), &source);
        assert!(text.ends_with(&format!("## References\n\n- x\n{link}")), "{text}");
        let text = note("# A\n\nFrom [it](20261201_090000-sap.md).\n", Kind::Procedure, "Ana", &ctx(), &source);
        assert!(!text.contains("References"), "{text}");
    }

    #[test]
    fn suggestions_prefer_the_values_in_use() {
        let got = suggestions("Sure!\n- **Topic:** backup\nScope: \nProduct: RHEL, `Backup`\nTag: Space, New One\nOther: x\n", &used());
        let text: Vec<String> = got.iter().map(|s| format!("{}={}", s.key, s.text())).collect();
        assert_eq!(text, ["Topic=Backup", "Product=RHEL", "Tag=space, new one"]);
        assert_eq!(got[2].values, [("space".to_string(), true), ("new one".to_string(), false)]);
        assert!(suggestions("I can't say: sorry", &used()).is_empty());
    }

    #[test]
    fn tasks_fit_the_kind_of_note() {
        let fits = |text: &str| Task::ALL.into_iter().filter(|t| t.fits(text)).count();
        assert_eq!(fits(""), 3);
        assert_eq!(fits("# A"), 6);
        assert!(Task::Procedure.fits("---\nWorkType: Incident\n---\n") && !Task::Review.fits("---\nWorkType: Incident\n---\n"));
        assert!(Task::Review.fits("---\nWorkType: change\n---\n") && Task::Review.fits("---\nCategory: Procedure\n---\n"));
    }

    #[test]
    fn each_task_says_what_it_needs() {
        let rules = Task::Incident.rules(&used());
        assert!(rules.contains("## Timeline\n") && rules.contains("Topic: Backup") && rules.contains("**Missing:**"), "{rules}");
        assert!(Task::Procedure.rules(&used()).contains("## Steps"));
        assert!(Task::Review.rules(&used()).contains("rollback"));
        assert!(!Task::Ask.rules(&used()).contains("Backup"));
    }
}

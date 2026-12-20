//! Note's metadata: the YAML front matter of a note, and the KB4IT rules it should follow.
//!
//! Only `Key: value` lines are understood, as KB4IT writes them. Other lines are kept as they are.
//! The rules come from the kb4itdoc skill of KB4IT; syspad checks the ones a program can check.

use std::collections::BTreeMap;
use std::ops::Range;

use chrono::{NaiveDate, NaiveDateTime};

/// Properties every KB4IT document needs.
pub const MANDATORY: &[&str] =
    &["Author", "Category", "Date", "DocType", "Product", "Scope", "Status", "Summary", "Tag", "Topic", "WorkType"];
pub const CATEGORIES: &[&str] = &["Procedure", "Note", "Post", "Report", "Record", "Minutes"];
pub const WORK_TYPES: &[&str] = &["Knowledge", "Change", "Incident", "Task", "Meeting"];
pub const DOC_TYPES: &[&str] = &["Tutorial", "How-to guide", "Reference", "Explanation"];
pub const STATUSES: &[&str] = &[
    "New", "Open", "Draft", "Planned", "Completed", "Released", "Finished", "Successful", "Degraded", "Deprecated", "Obsolete",
    "Withdrawn", "Rejected",
];
pub const PRIORITIES: &[&str] = &["Critical", "Very high", "High", "Medium", "Normal", "Low"];
/// Other property names the techdoc theme of KB4IT groups on a document page.
pub const KNOWN_KEYS: &[&str] = &[
    "Command", "Company", "Component", "Database", "Due", "Environment", "Filename", "Filesystem", "Handover", "Job", "Kernel",
    "Milestone", "OS", "Periodicity", "Person", "Priority", "Program", "Project", "Protocol", "Public", "RFC", "Role", "Server",
    "SID", "Stack", "Table", "Team", "Transaction", "User",
];
/// Properties that take one value.
const SINGLE: &[&str] = &["Category", "Date", "DocType", "Due", "Priority", "Status", "Summary", "WorkType"];
const KNOWLEDGE_FORMS: &[&str] = &["Procedure", "Note", "Post", "Report"];
const DATABASES: &[&str] = &["DB2", "HANA", "MaxDB", "Oracle", "SQL Server"];
const OS_FAMILIES: &[&str] = &["Linux", "Windows", "Unix"];
const PLACEHOLDERS: &[&str] = &["unknown", "n/a", "na", "tbd", "todo", "none", "-", "?"];

/// Values the kb4itdoc skill lists for a property. Closed lists first: only their values are valid.
pub fn vocabulary(key: &str) -> &'static [&'static str] {
    match key {
        "Category" => CATEGORIES,
        "WorkType" => WORK_TYPES,
        "DocType" => DOC_TYPES,
        "Status" => STATUSES,
        "Priority" => PRIORITIES,
        "Database" => DATABASES,
        "OS" => OS_FAMILIES,
        "Environment" => &["Production", "Quality", "Development", "Sandbox"],
        "Periodicity" => &["Biannual", "Daily", "Monthly", "On demand", "Quarterly", "Weekly", "Yearly"],
        "Product" => &["Apache", "Putty", "Git", "Docker"],
        "Protocol" => &["HTTPS", "SSH", "SFTP"],
        "Scope" => &[
            "Application Management", "Architecture", "Change management", "Cloud Administration", "Controlling",
            "Database Administration", "Development", "Service Desk", "HR Administration", "Infrastructure",
            "Knowledge Management", "Oracle Administration", "SAP Basis", "Unix Administration", "Windows Administration",
        ],
        "Team" => &[
            "Application Management", "Audit", "Controlling", "CRM", "DB Administration", "Development", "ETL", "FI", "Helpdesk",
            "HR", "Infrastructure", "IT Architect", "IT Change Management", "Linux", "Network", "Payroll", "Permanence", "SAP",
            "Web", "Windows", "Unix",
        ],
        "Topic" => &[
            "Administration", "Analysis", "Architecture", "Archiving", "Audit", "Authoring", "Backup", "Cloud", "Configuration",
            "Connectivity", "Customizing", "Development", "Documentation", "ETL", "Finance", "Generic", "Housekeeping",
            "Infrastructure", "Installation", "Licensing", "Maintenance", "Middleware", "Migration", "Monitoring", "Network",
            "Operation", "Performance", "Printing", "Refresh", "Rename", "Reorganization", "Restore", "Security", "SSO",
            "System Copy", "Troubleshooting", "Uninstall", "Upgrade", "User", "Virtualization",
        ],
        "Filesystem" => &[
            "/app", "/bin", "/boot", "/dev", "/etc", "/home", "/lib", "/media", "/misc", "/mnt", "/net", "/nsr", "/opt", "/proc",
            "/root", "/run", "/sbin", "/srv", "/sys", "/tmp", "/usr", "/var",
        ],
        _ => &[],
    }
}

/// The values a property may take, when the list is closed.
pub fn closed(key: &str) -> Option<&'static [&'static str]> {
    matches!(key, "Category" | "WorkType" | "DocType" | "Status" | "Priority").then(|| vocabulary(key))
}

/// The kinds of KB4IT document, each with its own skeleton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Procedure,
    Note,
    Post,
    Report,
    Change,
    Incident,
    Task,
    Meeting,
}

impl Kind {
    pub const ALL: [Kind; 8] =
        [Kind::Procedure, Kind::Note, Kind::Post, Kind::Report, Kind::Change, Kind::Incident, Kind::Task, Kind::Meeting];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Procedure => "Procedure",
            Kind::Note => "Note",
            Kind::Post => "Post",
            Kind::Report => "Report",
            Kind::Change => "Change",
            Kind::Incident => "Incident",
            Kind::Task => "Task",
            Kind::Meeting => "Meeting",
        }
    }

    pub fn record(self) -> bool {
        matches!(self, Kind::Change | Kind::Incident | Kind::Task | Kind::Meeting)
    }

    pub fn category(self) -> &'static str {
        match self {
            Kind::Change | Kind::Incident | Kind::Task => "Record",
            Kind::Meeting => "Minutes",
            k => k.name(),
        }
    }

    pub fn work_type(self) -> &'static str {
        if self.record() { self.name() } else { "Knowledge" }
    }

    pub fn doc_type(self) -> &'static str {
        match self {
            Kind::Procedure => "How-to guide",
            Kind::Note | Kind::Post => "Explanation",
            _ => "Reference",
        }
    }

    pub fn status(self) -> &'static str {
        if self.record() { "New" } else { "Draft" }
    }

    /// The skeletons of Procedure, Change, Incident and Task have a Priority.
    fn priority(self) -> bool {
        matches!(self, Kind::Procedure | Kind::Change | Kind::Incident | Kind::Task)
    }

    /// The kind a Category and a WorkType point to. The WorkType of a record decides.
    pub fn of(category: Option<&str>, work_type: Option<&str>) -> Option<Kind> {
        let by_name = |name: &str| Kind::ALL.into_iter().find(|k| k.name() == name);
        match work_type {
            Some(w) if w != "Knowledge" => by_name(w),
            _ => category.filter(|c| KNOWLEDGE_FORMS.contains(c)).and_then(by_name),
        }
    }
}

/// One `Key: value` line, with the lines under it that are not a property.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub key: String,
    /// Without quotes.
    pub value: String,
    /// The line as written; None once the field changed.
    raw: Option<String>,
    extra: Vec<String>,
}

impl Field {
    fn new(key: &str, value: &str) -> Self {
        Field { key: key.to_string(), value: value.to_string(), raw: None, extra: Vec::new() }
    }

    /// Values of the property. A YAML list under the key counts too.
    pub fn values(&self) -> Vec<String> {
        if self.value.is_empty() && !self.extra.is_empty() {
            let items: Option<Vec<String>> =
                self.extra.iter().map(|l| l.trim().strip_prefix("- ").map(|v| unquote(v.trim()))).collect();
            if let Some(items) = items {
                return items.into_iter().filter(|v| !v.is_empty()).collect();
            }
        }
        split_values(&self.key, &self.value)
    }

    fn line(&self) -> String {
        self.raw.clone().unwrap_or_else(|| if self.value.is_empty() { format!("{}:", self.key) } else { format!("{}: {}", self.key, quote(&self.value)) })
    }
}

/// Comma-separated values. A Summary is one sentence, commas included.
pub fn split_values(key: &str, value: &str) -> Vec<String> {
    if key == "Summary" {
        return if value.trim().is_empty() { Vec::new() } else { vec![value.trim().to_string()] };
    }
    value.split(',').map(str::trim).filter(|v| !v.is_empty()).map(str::to_string).collect()
}

/// The metadata block at the top of a note.
#[derive(Clone, Debug, PartialEq)]
pub struct Metadata {
    /// Bytes of the whole block in the note, both `---` lines included.
    pub range: Range<usize>,
    pub fields: Vec<Field>,
    /// Lines before the first property.
    head: Vec<String>,
    open: String,
    close: String,
    newline: &'static str,
}

impl Metadata {
    /// The last field with this key: KB4IT keeps the last one.
    pub fn get(&self, key: &str) -> Option<&Field> {
        self.fields.iter().rev().find(|f| f.key == key)
    }

    pub fn values(&self, key: &str) -> Vec<String> {
        self.get(key).map(Field::values).unwrap_or_default()
    }

    /// The single value of a property, if it has exactly one.
    fn one(&self, key: &str) -> Option<String> {
        let mut v = self.values(key);
        (v.len() == 1).then(|| v.remove(0))
    }

    fn set(&mut self, key: &str, value: &str) {
        let value = value.trim();
        if let Some(f) = self.fields.iter_mut().rev().find(|f| f.key == key) {
            if f.value != value || !f.extra.is_empty() {
                *f = Field::new(key, value);
            }
            return;
        }
        let at = self.fields.iter().position(|f| order(&f.key) > order(key)).unwrap_or(self.fields.len());
        self.fields.insert(at, Field::new(key, value));
    }

    fn render(&self) -> String {
        let nl = self.newline;
        let mut out = self.open.clone();
        for line in &self.head {
            out.push_str(line);
            out.push_str(nl);
        }
        for f in &self.fields {
            out.push_str(&f.line());
            out.push_str(nl);
            for line in &f.extra {
                out.push_str(line);
                out.push_str(nl);
            }
        }
        out.push_str(&self.close);
        out
    }
}

/// Sort key of a property name: alphabetical, ignoring case.
fn order(key: &str) -> (String, String) {
    (key.to_lowercase(), key.to_string())
}

/// The metadata of a note: a first line of `---`, then lines up to `---` or `...`.
/// A blank line right after the first `---` makes it a rule, as in the preview and the title.
pub fn find(text: &str) -> Option<Metadata> {
    let mut lines = text.split_inclusive('\n');
    let open = lines.next()?;
    if open.trim_end() != "---" || !open.ends_with('\n') {
        return None;
    }
    let newline = if open.ends_with("\r\n") { "\r\n" } else { "\n" };
    let mut end = open.len();
    let mut content: Vec<&str> = Vec::new();
    for line in lines {
        let t = line.trim_end();
        if content.is_empty() && t.is_empty() {
            return None;
        }
        end += line.len();
        if !content.is_empty() && (t == "---" || t == "...") {
            return Some(build(0..end, open, line, content, newline));
        }
        content.push(line.trim_end_matches(['\n', '\r']));
    }
    None
}

fn build(range: Range<usize>, open: &str, close: &str, content: Vec<&str>, newline: &'static str) -> Metadata {
    let mut fields: Vec<Field> = Vec::new();
    let mut head = Vec::new();
    for line in content {
        match pair(line) {
            Some((key, value)) => fields.push(Field { key, value: unquote(&value), raw: Some(line.to_string()), extra: Vec::new() }),
            None => match fields.last_mut() {
                Some(f) => f.extra.push(line.to_string()),
                None => head.push(line.to_string()),
            },
        }
    }
    Metadata { range, fields, head, open: open.to_string(), close: close.to_string(), newline }
}

/// A `Key: value` line. Indented lines, list items and comments are not.
fn pair(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split_once(':')?;
    let simple = !key.trim().is_empty() && !key.starts_with([' ', '\t', '-', '#']) && !key.contains(['"', '\'']);
    simple.then(|| (key.trim().to_string(), value.trim().to_string()))
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
        let mut out = String::new();
        let mut chars = v[1..v.len() - 1].chars();
        while let Some(c) = chars.next() {
            match (c, c == '\\') {
                (_, true) => out.push(chars.next().unwrap_or('\\')),
                (c, false) => out.push(c),
            }
        }
        return out;
    }
    if v.len() >= 2 && v.starts_with('\'') && v.ends_with('\'') {
        return v[1..v.len() - 1].replace("''", "'");
    }
    // A YAML comment ends the value.
    v.split_once(" #").map_or(v, |(before, _)| before.trim_end()).to_string()
}

/// Double quotes when YAML needs them, as the kb4itdoc skill says.
pub fn quote(v: &str) -> String {
    let needs = v.contains(": ")
        || v.ends_with(':')
        || v.contains(" #")
        || v.starts_with(['[', '{', '#', '&', '*', '!', '|', '>', '%', '@', '"', '\'', '`']);
    if needs { format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\"")) } else { v.to_string() }
}

/// Each property of a note and its values. A key written twice counts once, with its last values.
pub fn properties(text: &str) -> Vec<(String, Vec<String>)> {
    let Some(m) = find(text) else { return Vec::new() };
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for f in &m.fields {
        out.retain(|(k, _)| *k != f.key);
        out.push((f.key.clone(), f.values()));
    }
    out
}

/// Changes the metadata block of a note. False when the note has none.
fn edit(text: &mut String, change: impl FnOnce(&mut Metadata)) -> bool {
    let Some(mut m) = find(text) else { return false };
    change(&mut m);
    let new = m.render();
    if text[m.range.clone()] != new {
        text.replace_range(m.range.clone(), &new);
    }
    true
}

/// Sets a property, adding it in alphabetical order if it is missing. An empty value leaves the key empty.
pub fn set(text: &mut String, key: &str, value: &str) -> bool {
    edit(text, |m| m.set(key, value))
}

pub fn remove(text: &mut String, key: &str) -> bool {
    edit(text, |m| m.fields.retain(|f| f.key != key))
}

/// Sets a property and keeps Category, WorkType and the DocType of records in step.
pub fn set_paired(text: &mut String, key: &str, value: &str) -> bool {
    edit(text, |m| {
        m.set(key, value);
        match (key, value) {
            ("Category", c) if KNOWLEDGE_FORMS.contains(&c) => m.set("WorkType", "Knowledge"),
            ("Category", "Minutes") => m.set("WorkType", "Meeting"),
            ("Category", "Record") if !matches!(m.one("WorkType").as_deref(), Some("Change" | "Incident" | "Task")) => {
                m.set("WorkType", "")
            }
            ("WorkType", "Change" | "Incident" | "Task") => m.set("Category", "Record"),
            ("WorkType", "Meeting") => m.set("Category", "Minutes"),
            ("WorkType", "Knowledge") if !KNOWLEDGE_FORMS.contains(&m.one("Category").as_deref().unwrap_or("")) => {
                m.set("Category", "")
            }
            _ => {}
        }
        let kind = Kind::of(m.one("Category").as_deref(), m.one("WorkType").as_deref());
        if kind.is_some_and(Kind::record) && m.get("DocType").is_some() {
            m.set("DocType", "Reference");
        }
    })
}

/// Adds metadata for a kind of document at the top of a note that has none.
pub fn add(text: &mut String, kind: Kind, author: &str, now: NaiveDateTime) {
    let date = now.format(if kind.record() { "%Y-%m-%d %H:%M" } else { "%Y-%m-%d" }).to_string();
    let mut fields = vec![
        Field::new("Author", author),
        Field::new("Category", kind.category()),
        Field::new("Date", &date),
        Field::new("DocType", kind.doc_type()),
        Field::new("Product", ""),
        Field::new("Scope", ""),
        Field::new("Status", kind.status()),
        Field::new("Summary", ""),
        Field::new("Tag", ""),
        Field::new("Topic", ""),
        Field::new("WorkType", kind.work_type()),
    ];
    if kind.priority() {
        fields.insert(4, Field::new("Priority", "Normal"));
    }
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let m = Metadata {
        range: 0..0,
        fields,
        head: Vec::new(),
        open: format!("---{newline}"),
        close: format!("---{newline}"),
        newline,
    };
    let body = text.trim_start_matches(['\n', '\r']);
    *text = format!("{}{newline}{body}", m.render());
}

/// What is needed to check metadata, besides the note.
pub struct Context<'a> {
    /// For a Date that is missing.
    pub now: NaiveDateTime,
    /// Product and database names used in other notes.
    pub products: &'a [String],
}

/// A broken rule, or advice when `advice` is set.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    /// The property it is about; empty for the note as a whole.
    pub key: String,
    pub text: String,
    pub advice: bool,
    pub fix: Option<Fix>,
}

/// A change that puts the rule right, and its button label.
#[derive(Clone, Debug, PartialEq)]
pub struct Fix {
    pub label: String,
    edits: Vec<Edit>,
}

#[derive(Clone, Debug, PartialEq)]
enum Edit {
    Set(String, String),
    Remove(String),
    Rename(String, String),
    KeepLast(String),
    Sort,
    /// Turn the first line of the body into a `#` heading.
    Heading,
    /// Insert a `#` heading with this text after the metadata.
    HeadingText(String),
    /// One blank line between the metadata and the title.
    OneBlankLine,
}

fn fix(label: impl Into<String>, edits: Vec<Edit>) -> Option<Fix> {
    Some(Fix { label: label.into(), edits })
}

fn set_edit(key: &str, value: impl Into<String>) -> Edit {
    Edit::Set(key.to_string(), value.into())
}

/// Applies a fix to the note.
pub fn apply(text: &mut String, fix: &Fix) {
    for e in &fix.edits {
        match e {
            Edit::Set(k, v) => {
                set(text, k, v);
            }
            Edit::Remove(k) => {
                remove(text, k);
            }
            Edit::Rename(old, new) => {
                edit(text, |m| {
                    for f in m.fields.iter_mut().filter(|f| f.key == *old) {
                        f.key = new.clone();
                        f.raw = None;
                    }
                });
            }
            Edit::KeepLast(k) => {
                edit(text, |m| {
                    let last = m.fields.iter().rposition(|f| f.key == *k);
                    let mut i = 0;
                    m.fields.retain(|f| {
                        i += 1;
                        f.key != *k || Some(i - 1) == last
                    });
                });
            }
            Edit::Sort => {
                edit(text, |m| m.fields.sort_by_key(|f| order(&f.key)));
            }
            Edit::Heading | Edit::HeadingText(_) | Edit::OneBlankLine => edit_body(text, e),
        }
    }
}

fn edit_body(text: &mut String, e: &Edit) {
    let Some(m) = find(text) else { return };
    let nl = m.newline;
    let mut head = text[..m.range.end].to_string();
    if !head.ends_with('\n') {
        head.push_str(nl);
    }
    let body = &text[m.range.end..];
    let rest = skip_blank_lines(body);
    let new_body = match e {
        Edit::OneBlankLine => format!("{nl}{rest}"),
        Edit::HeadingText(title) if rest.is_empty() => format!("{nl}# {title}{nl}"),
        Edit::HeadingText(title) => format!("{nl}# {title}{nl}{nl}{rest}"),
        _ => {
            let (line, after) = rest.split_once('\n').map_or((rest, ""), |(l, a)| (l, a));
            let line = line.trim_end_matches('\r');
            let title = line.trim_start_matches('#').trim();
            let after = if rest.contains('\n') { format!("{nl}{after}") } else { String::new() };
            format!("{nl}# {title}{after}")
        }
    };
    *text = head + &new_body;
}

/// The text after its leading blank lines.
fn skip_blank_lines(text: &str) -> &str {
    let mut rest = text;
    while let Some((line, after)) = rest.split_once('\n') {
        if !line.trim().is_empty() {
            break;
        }
        rest = after;
    }
    if rest.trim().is_empty() { "" } else { rest }
}

/// Applies every fix the checks offer, one after the other. Returns how many.
pub fn fix_all(text: &mut String, ctx: &Context) -> usize {
    let mut done = 0;
    // A bound in case two fixes undo each other.
    for _ in 0..100 {
        let Some(f) = check(text, ctx).into_iter().find_map(|i| i.fix) else { break };
        let before = text.clone();
        apply(text, &f);
        if *text == before {
            break;
        }
        done += 1;
    }
    done
}

/// The proper spelling of a property name written with another case or as a plural.
fn canonical(key: &str) -> Option<&'static str> {
    let names = || MANDATORY.iter().chain(KNOWN_KEYS);
    let singular = key.strip_suffix("es").into_iter().chain(key.strip_suffix('s'));
    names().find(|n| n.eq_ignore_ascii_case(key)).or_else(|| {
        let singular: Vec<&str> = singular.collect();
        names().find(|n| singular.iter().any(|s| n.eq_ignore_ascii_case(s)))
    }).copied()
}

fn valid_date(v: &str) -> bool {
    NaiveDate::parse_from_str(v, "%Y-%m-%d").is_ok()
        || NaiveDateTime::parse_from_str(v, "%Y-%m-%d %H:%M").is_ok()
        || NaiveDateTime::parse_from_str(v, "%Y-%m-%d %H:%M:%S").is_ok()
}

fn join(values: &[String]) -> String {
    values.join(", ")
}

/// Checks the metadata of a note against the kb4itdoc rules. No metadata, no issues.
pub fn check(text: &str, ctx: &Context) -> Vec<Issue> {
    let Some(m) = find(text) else { return Vec::new() };
    let mut out = Vec::new();
    let mut issue = |key: &str, text: String, advice: bool, fix: Option<Fix>| {
        out.push(Issue { key: key.to_string(), text, advice, fix });
    };

    // Property names.
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for f in &m.fields {
        *counts.entry(f.key.as_str()).or_default() += 1;
    }
    for (key, n) in &counts {
        if *n > 1 {
            issue(key, crate::tr!("check-repeated", key = (*key).to_string(), n = n.to_string()), false, fix(crate::tr!("fix-keep-last", key = key.to_string()), vec![Edit::KeepLast(key.to_string())]));
        }
        let lower = key.to_lowercase();
        if lower == "version" {
            issue(key, crate::tr!("check-unused", key = key.to_string()), false, fix(crate::tr!("fix-remove", key = key.to_string()), vec![Edit::Remove(key.to_string())]));
        } else if lower == "title" {
            let mut edits = vec![Edit::Remove(key.to_string())];
            if first_heading(text, &m).is_none() {
                edits.push(Edit::HeadingText(m.values(key).join(", ")));
            }
            issue(key, crate::tr!("check-title"), false, fix(crate::tr!("fix-to-heading"), edits));
        } else if let Some(name) = canonical(key).filter(|n| n != key) {
            issue(key, crate::tr!("check-write-name", name = name.to_string(), key = key.to_string()), false, fix(crate::tr!("fix-rename", name = name.to_string()), vec![Edit::Rename(key.to_string(), name.into())]));
        } else if key.contains(char::is_whitespace) {
            issue(key, crate::tr!("check-spaces", key = key.to_string()), false, None);
        } else if key.starts_with(|c: char| c.is_lowercase()) {
            let mut name = key.chars();
            let name: String = name.next().into_iter().flat_map(char::to_uppercase).chain(name).collect();
            issue(key, crate::tr!("check-capital", name = name.clone()), false, fix(crate::tr!("fix-rename", name = name.clone()), vec![Edit::Rename(key.to_string(), name)]));
        }
    }

    let category = m.one("Category").filter(|c| CATEGORIES.contains(&c.as_str()));
    let work_type = m.one("WorkType").filter(|w| WORK_TYPES.contains(&w.as_str()));
    let kind = Kind::of(category.as_deref(), work_type.as_deref());

    // Mandatory properties.
    for &key in MANDATORY {
        let empty = match m.get(key) {
            None => crate::tr!("check-missing", key = key.to_string()),
            Some(f) if f.values().is_empty() => crate::tr!("check-empty", key = key.to_string()),
            Some(_) => continue,
        };
        let default = match key {
            "Date" => Some(ctx.now.format(if kind.is_some_and(Kind::record) { "%Y-%m-%d %H:%M" } else { "%Y-%m-%d" }).to_string()),
            "WorkType" => match category.as_deref() {
                Some(c) if KNOWLEDGE_FORMS.contains(&c) => Some("Knowledge".into()),
                Some("Minutes") => Some("Meeting".into()),
                _ => None,
            },
            "Category" => match work_type.as_deref() {
                Some("Change" | "Incident" | "Task") => Some("Record".into()),
                Some("Meeting") => Some("Minutes".into()),
                _ => None,
            },
            "DocType" => kind.map(|k| k.doc_type().into()),
            "Status" => kind.map(|k| k.status().into()),
            _ => None,
        };
        let f = default.map(|v| Fix { label: crate::tr!("fix-set", key = key.to_string(), value = v.clone()), edits: vec![set_edit(key, v)] });
        issue(key, empty, false, f);
    }

    // One value, and a known one for the closed lists.
    for &key in SINGLE {
        if m.values(key).len() > 1 {
            issue(key, crate::tr!("check-one-value", key = key.to_string()), false, None);
        }
    }
    for key in ["Category", "WorkType", "DocType", "Status", "Priority"] {
        let Some(v) = m.one(key) else { continue };
        let list = vocabulary(key);
        if list.contains(&v.as_str()) {
            continue;
        }
        const NEAR: &[(&str, &str)] = &[("Done", "Completed"), ("Closed", "Completed"), ("WIP", "Open"), ("In progress", "Open")];
        if let Some(c) = list.iter().find(|c| c.eq_ignore_ascii_case(&v)) {
            issue(key, crate::tr!("check-write-value", key = key.to_string(), value = c.to_string()), false, fix(crate::tr!("fix-set", key = key.to_string(), value = c.to_string()), vec![set_edit(key, *c)]));
        } else if let (true, Some(w)) = (key == "Category", WORK_TYPES[1..].iter().find(|w| w.eq_ignore_ascii_case(&v))) {
            let c = if *w == "Meeting" { "Minutes" } else { "Record" };
            issue(key, crate::tr!("check-old-category", value = v.clone(), category = c.to_string(), worktype = w.to_string()), false, fix(crate::tr!("fix-set-pair", category = c.to_string(), worktype = w.to_string()), vec![set_edit("Category", c), set_edit("WorkType", *w)]));
        } else if let Some(s) = NEAR.iter().find(|(a, _)| key == "Status" && a.eq_ignore_ascii_case(&v)).map(|(_, b)| *b) {
            issue(key, crate::tr!("check-near-status", value = v.clone(), near = s.to_string()), false, fix(crate::tr!("fix-set", key = "Status", value = s.to_string()), vec![set_edit(key, s)]));
        } else if key == "Category" && v.eq_ignore_ascii_case("Template") {
            issue(key, crate::tr!("check-template"), true, None);
        } else {
            issue(key, crate::tr!("check-unknown", value = v.clone(), key = key.to_string(), list = list.join(", ")), false, None);
        }
    }

    // Category and WorkType go in pairs.
    if let (Some(c), Some(w)) = (category.as_deref(), work_type.as_deref()) {
        let paired = match w {
            "Knowledge" => KNOWLEDGE_FORMS.contains(&c),
            "Meeting" => c == "Minutes",
            _ => c == "Record",
        };
        if !paired {
            let f = match (c, w) {
                (_, "Change" | "Incident" | "Task") => fix(crate::tr!("fix-set", key = "Category", value = "Record"), vec![set_edit("Category", "Record")]),
                (_, "Meeting") => fix(crate::tr!("fix-set", key = "Category", value = "Minutes"), vec![set_edit("Category", "Minutes")]),
                ("Minutes", _) => fix(crate::tr!("fix-set", key = "WorkType", value = "Meeting"), vec![set_edit("WorkType", "Meeting")]),
                _ => None,
            };
            let text = match c {
                "Record" => crate::tr!("check-record-pair"),
                "Minutes" => crate::tr!("check-minutes-pair"),
                _ => crate::tr!("check-knowledge-pair", category = c.to_string()),
            };
            issue("WorkType", text, false, f);
        }
    }
    if let Some(k) = kind {
        if k.record() && m.one("DocType").is_some_and(|d| d != "Reference") {
            issue("DocType", crate::tr!("check-record-doctype"), false, fix(crate::tr!("fix-set", key = "DocType", value = "Reference"), vec![set_edit("DocType", "Reference")]));
        }
        if k.priority() && m.get("Priority").is_none() {
            issue("Priority", crate::tr!("check-priority", kind = k.name()), true, fix(crate::tr!("fix-set", key = "Priority", value = "Normal"), vec![set_edit("Priority", "Normal")]));
        }
    }

    if let Some(d) = m.one("Date").filter(|d| !valid_date(d)) {
        issue("Date", crate::tr!("check-date", value = d.clone()), false, None);
    }
    if let Some(d) = m.one("Due").filter(|d| !valid_date(d)) {
        issue("Due", crate::tr!("check-due", value = d.clone()), false, None);
    }

    // Summary: one line, one sentence, a period at the end.
    if let Some(f) = m.get("Summary").filter(|f| !f.value.is_empty()) {
        let v = &f.value;
        if !f.extra.is_empty() {
            let line = std::iter::once(v.as_str()).chain(f.extra.iter().map(|l| l.trim())).collect::<Vec<_>>().join(" ");
            issue("Summary", crate::tr!("check-summary-line"), false, fix(crate::tr!("fix-join"), vec![set_edit("Summary", line)]));
        } else if !v.ends_with('.') {
            issue("Summary", crate::tr!("check-summary-period"), false, fix(crate::tr!("fix-period"), vec![set_edit("Summary", format!("{}.", v.trim_end_matches(['!', '?', ';', ','])))]));
        }
        let words = v.split_whitespace().count();
        if !(10..=25).contains(&words) {
            issue("Summary", crate::tr!("check-summary-words", n = words), true, None);
        }
        let title = first_heading(text, &m).unwrap_or_default();
        if !title.is_empty() && title.eq_ignore_ascii_case(v.trim_end_matches('.')) {
            issue("Summary", crate::tr!("check-summary-title"), false, None);
        }
    }

    for f in &m.fields {
        if f.value.contains('\u{2014}') {
            let v = f.value.replace(" \u{2014} ", ", ").replace('\u{2014}', ", ");
            issue(&f.key, crate::tr!("check-dash", key = f.key.clone()), false, fix(crate::tr!("fix-comma"), vec![set_edit(&f.key, v)]));
        }
        if closed(&f.key).is_none()
            && let Some(p) = f.values().into_iter().find(|v| PLACEHOLDERS.contains(&v.to_lowercase().as_str()))
        {
            issue(&f.key, crate::tr!("check-placeholder", value = p.clone(), key = f.key.clone()), false, None);
        }
    }

    // Tags: lowercase, generic, and not the value of another property.
    let tags = m.values("Tag");
    if tags.iter().any(|t| *t != t.to_lowercase()) {
        let lower: Vec<String> = tags.iter().map(|t| t.to_lowercase()).collect();
        issue("Tag", crate::tr!("check-tags-lower"), false, fix(crate::tr!("fix-lower"), vec![set_edit("Tag", join(&lower))]));
    }
    let mut owner: BTreeMap<String, String> = BTreeMap::new();
    let latest: BTreeMap<&str, &Field> = m.fields.iter().map(|f| (f.key.as_str(), f)).collect();
    for (key, f) in &latest {
        if matches!(*key, "Tag" | "Summary") {
            continue;
        }
        for v in f.values() {
            match owner.get(&v.to_lowercase()) {
                Some(first) => issue(key, crate::tr!("check-both", value = v.clone(), first = first.clone(), key = key.to_string()), false, None),
                None => {
                    owner.insert(v.to_lowercase(), key.to_string());
                }
            }
        }
    }
    let product = |t: &str| {
        vocabulary("Product").iter().chain(DATABASES).any(|p| p.eq_ignore_ascii_case(t)) || ctx.products.iter().any(|p| p.eq_ignore_ascii_case(t))
    };
    for t in &tags {
        if let Some(key) = owner.get(&t.to_lowercase()) {
            let rest: Vec<String> = tags.iter().filter(|x| *x != t).cloned().collect();
            issue("Tag", crate::tr!("check-tag-taken", value = t.clone(), key = key.clone()), false, fix(crate::tr!("fix-remove-tag", value = t.clone()), vec![set_edit("Tag", join(&rest))]));
        } else if product(t) {
            issue("Tag", crate::tr!("check-tag-product", value = t.clone()), true, None);
        }
    }

    // Database engines go in Database, OS holds families only.
    let products = m.values("Product");
    if let Some(db) = products.iter().find(|p| DATABASES.iter().any(|d| d.eq_ignore_ascii_case(p))) {
        let rest: Vec<String> = products.iter().filter(|p| *p != db).cloned().collect();
        let mut dbs = m.values("Database");
        dbs.push(db.clone());
        issue("Product", crate::tr!("check-database", value = db.clone()), false, fix(crate::tr!("fix-move", value = db.clone(), key = "Database"), vec![set_edit("Product", join(&rest)), set_edit("Database", join(&dbs))]));
    }
    let os = m.values("OS");
    if let Some(o) = os.iter().find(|o| !OS_FAMILIES.iter().any(|f| f.eq_ignore_ascii_case(o))) {
        let rest: Vec<String> = os.iter().filter(|x| *x != o).cloned().collect();
        let mut products = products.clone();
        products.push(o.clone());
        issue("OS", crate::tr!("check-os", value = o.clone()), false, fix(crate::tr!("fix-move", value = o.clone(), key = "Product"), vec![set_edit("OS", join(&rest)), set_edit("Product", join(&products))]));
    }
    let paths = m.values("Filesystem");
    if paths.iter().any(|p| p.len() > 1 && p.ends_with('/')) {
        let clean: Vec<String> = paths.iter().map(|p| if p.len() > 1 { p.trim_end_matches('/').to_string() } else { p.clone() }).collect();
        issue("Filesystem", crate::tr!("check-slash"), false, fix(crate::tr!("fix-slashes"), vec![set_edit("Filesystem", join(&clean))]));
    }

    if m.fields.windows(2).any(|w| order(&w[0].key) > order(&w[1].key)) {
        issue("", crate::tr!("check-order"), false, fix(crate::tr!("fix-sort"), vec![Edit::Sort]));
    }

    // The title: a # heading, one blank line after the metadata.
    let body = &text[m.range.end..];
    let rest = skip_blank_lines(body);
    let first = rest.lines().next().unwrap_or("").trim_end();
    if first.is_empty() {
        if !counts.keys().any(|k| k.eq_ignore_ascii_case("title")) {
            issue("", crate::tr!("check-add-title"), false, None);
        }
    } else if first.starts_with("# ") {
        let blank = body.len() - rest.len();
        let one = body.starts_with(m.newline) && blank == m.newline.len();
        if !one {
            issue("", crate::tr!("check-blank-line"), false, fix(crate::tr!("fix-blank-line"), vec![Edit::OneBlankLine]));
        }
    } else {
        let can = !first.starts_with("```") && !first.starts_with("~~~") && !first.starts_with('|');
        let f = can.then(|| Fix { label: crate::tr!("fix-first-line"), edits: vec![Edit::Heading] });
        issue("", crate::tr!("check-start-title"), false, f);
    }
    out
}

/// Text of the `#` heading right after the metadata, if there is one.
fn first_heading(text: &str, m: &Metadata) -> Option<String> {
    let first = skip_blank_lines(&text[m.range.end..]).lines().next()?;
    first.strip_prefix("# ").map(|t| t.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 13).unwrap().and_hms_opt(9, 30, 0).unwrap()
    }

    fn ctx() -> Context<'static> {
        Context { now: now(), products: &[] }
    }

    const GOOD: &str = "---\nAuthor: Tomás Vírseda\nCategory: Procedure\nDate: 2026-12-13\nDocType: How-to guide\nPriority: Normal\n\
Product: RHEL\nScope: Unix Administration\nStatus: Draft\nSummary: \"Kernel update: how to patch a RHEL 9 host and check that it boots again.\"\n\
Tag: patching\nTopic: Upgrade\nWorkType: Knowledge\n---\n\n# Update the kernel\n\nText.\n";

    fn texts(text: &str) -> Vec<String> {
        check(text, &ctx()).into_iter().map(|i| i.text).collect()
    }

    #[test]
    fn finds_the_block_as_the_preview_does() {
        assert!(find(GOOD).is_some());
        assert_eq!(find(GOOD).unwrap().range, 0..GOOD.find("\n\n# ").unwrap() + 1);
        assert!(find("---\n\nNot metadata\n---\n").is_none(), "a blank line makes it a rule");
        assert!(find("---\nKey: v\n").is_none(), "never closed");
        assert!(find("text\n---\nKey: v\n---\n").is_none(), "not at the top");
        assert!(find("---\nKey: v\n...\nbody").is_some());
        assert!(find("---\r\nKey: v\r\n---\r\n").is_some());
    }

    #[test]
    fn reads_values_and_quotes() {
        let m = find(GOOD).unwrap();
        assert_eq!(m.get("Summary").unwrap().value, "Kernel update: how to patch a RHEL 9 host and check that it boots again.");
        assert_eq!(m.values("Tag"), vec!["patching"]);
        let m = find("---\nTag: a, b ,, c\nList:\n  - x\n  - 'y'\nNote: it's # comment\nQ: \"a \\\"b\\\"\"\n---\n").unwrap();
        assert_eq!(m.values("Tag"), vec!["a", "b", "c"]);
        assert_eq!(m.values("List"), vec!["x", "y"]);
        assert_eq!(m.get("Note").unwrap().value, "it's");
        assert_eq!(m.get("Q").unwrap().value, "a \"b\"");
    }

    #[test]
    fn an_edit_keeps_other_lines_as_written() {
        let mut text = "---\nb:   odd  spacing\n# comment\nTag: x\n---\nbody\n".to_string();
        assert!(set(&mut text, "Tag", "x, y"));
        assert_eq!(text, "---\nb:   odd  spacing\n# comment\nTag: x, y\n---\nbody\n");
        let mut same = text.clone();
        assert!(set(&mut same, "Tag", "x, y"));
        assert_eq!(same, text);
    }

    #[test]
    fn set_adds_in_alphabetical_order_and_quotes() {
        let mut text = "---\nAuthor: a\nTopic: t\n---\n".to_string();
        set(&mut text, "Summary", "Backups: how they run.");
        set(&mut text, "Category", "Note");
        assert_eq!(text, "---\nAuthor: a\nCategory: Note\nSummary: \"Backups: how they run.\"\nTopic: t\n---\n");
        assert_eq!(find(&text).unwrap().get("Summary").unwrap().value, "Backups: how they run.");
        remove(&mut text, "Topic");
        set(&mut text, "Product", "");
        assert_eq!(text, "---\nAuthor: a\nCategory: Note\nProduct:\nSummary: \"Backups: how they run.\"\n---\n");
        let mut none = "no metadata".to_string();
        assert!(!set(&mut none, "Tag", "x"));
    }

    #[test]
    fn paired_values_follow() {
        let mut text = "---\nCategory: Procedure\nDocType: How-to guide\nWorkType: Knowledge\n---\n".to_string();
        set_paired(&mut text, "WorkType", "Incident");
        let m = find(&text).unwrap();
        assert_eq!((m.one("Category"), m.one("DocType")), (Some("Record".into()), Some("Reference".into())));
        set_paired(&mut text, "Category", "Minutes");
        assert_eq!(find(&text).unwrap().one("WorkType").as_deref(), Some("Meeting"));
        set_paired(&mut text, "Category", "Note");
        assert_eq!(find(&text).unwrap().one("WorkType").as_deref(), Some("Knowledge"));
    }

    #[test]
    fn add_writes_the_skeleton_of_the_kind() {
        let mut text = "\n# Patch day\n\nSteps.\n".to_string();
        add(&mut text, Kind::Change, "Tomás", now());
        assert_eq!(
            text,
            "---\nAuthor: Tomás\nCategory: Record\nDate: 2026-12-13 09:30\nDocType: Reference\nPriority: Normal\nProduct:\nScope:\n\
Status: New\nSummary:\nTag:\nTopic:\nWorkType: Change\n---\n\n# Patch day\n\nSteps.\n"
        );
        assert_eq!(crate::store::title_in(&text), "# Patch day");
        let left = texts(&text);
        assert_eq!(left, vec!["Product is empty", "Scope is empty", "Summary is empty", "Tag is empty", "Topic is empty"]);
    }

    #[test]
    fn a_good_note_passes() {
        assert_eq!(texts(GOOD), Vec::<String>::new());
    }

    #[test]
    fn no_metadata_no_issues() {
        assert!(check("# Just a note\n", &ctx()).is_empty());
    }

    #[test]
    fn fix_all_puts_the_mechanical_rules_right() {
        let mut text = "---\nversion: 3\ntags: Linux, Backup\ncategory: change\nTitle: Disk full\nsummary: Disk full on web01 \u{2014} logs grew\n\
OS: Linux, RHEL\nProduct: HANA\nFilesystem: /var/log/\nStatus: done\nAuthor: T\nScope: Infrastructure\nTopic: Backup\nDate: 2026-12-01\n---\nThe disk filled up.\n"
            .to_string();
        let n = fix_all(&mut text, &ctx());
        assert!(n > 5, "{n}");
        assert_eq!(
            text,
            "---\nAuthor: T\nCategory: Record\nDatabase: HANA\nDate: 2026-12-01\nDocType: Reference\nFilesystem: /var/log\nOS: Linux\n\
Priority: Normal\nProduct: RHEL\nScope: Infrastructure\nStatus: Completed\nSummary: Disk full on web01, logs grew.\nTag:\nTopic: Backup\n\
WorkType: Change\n---\n\n# Disk full\n\nThe disk filled up.\n"
        );
        // Both tags were values of other properties. What a program can't decide is left to the user.
        assert_eq!(texts(&text), vec!["Tag is empty", "The Summary has 6 words. Aim for 10 to 25"]);
    }

    #[test]
    fn tags_that_belong_elsewhere() {
        let text = GOOD.replace("Tag: patching", "Tag: Patching, upgrade, docker");
        let t = texts(&text);
        assert!(t.contains(&"Tags are lowercase".to_string()), "{t:?}");
        assert!(t.contains(&"upgrade is already in Topic. A value goes in one property only".to_string()), "{t:?}");
        assert!(t.contains(&"docker looks like a product. Put it in Product or Database".to_string()), "{t:?}");
        let mut fixed = text.clone();
        fix_all(&mut fixed, &ctx());
        assert!(fixed.contains("\nTag: patching, docker\n"), "{fixed}");
    }

    #[test]
    fn closed_lists_and_pairs() {
        let t = texts(&GOOD.replace("Status: Draft", "Status: Ready").replace("WorkType: Knowledge", "WorkType: Task"));
        assert!(t.iter().any(|s| s.starts_with("Ready is not a known Status. Use one of: New, Open")), "{t:?}");
        assert!(t.contains(&"Category Procedure goes with WorkType Knowledge".to_string()), "{t:?}");
        let t = texts(&GOOD.replace("Date: 2026-12-13", "Date: 13/12/2026"));
        assert_eq!(t, vec!["Date 13/12/2026 is not YYYY-MM-DD, YYYY-MM-DD HH:MM or YYYY-MM-DD HH:MM:SS"]);
        let t = texts(&GOOD.replace("Tag: patching", "Tag: patching\nTag: kernel"));
        assert!(t.contains(&"Tag is there 2 times. KB4IT keeps the last one".to_string()), "{t:?}");
    }

    #[test]
    fn title_rules() {
        let t = texts(&GOOD.replace("---\n\n# Update", "---\n# Update"));
        assert_eq!(t, vec!["Leave one blank line between the metadata and the title"]);
        let mut text = GOOD.replace("# Update the kernel", "Update the kernel");
        assert_eq!(texts(&text), vec!["Start the note with a # Title heading after the metadata"]);
        fix_all(&mut text, &ctx());
        assert_eq!(text, GOOD);
    }

    #[test]
    fn known_products_from_other_notes() {
        let products = vec!["SAP S/4HANA".to_string()];
        let c = Context { now: now(), products: &products };
        let text = GOOD.replace("Tag: patching", "Tag: patching, sap s/4hana");
        assert!(check(&text, &c).iter().any(|i| i.text == "sap s/4hana looks like a product. Put it in Product or Database"));
    }
}

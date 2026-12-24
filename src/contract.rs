//! Compares syspad with the contract KB4IT publishes for editors of techdoc notes: `tests/fixtures/kb4it/contract.json`.
//! A failing test here means that KB4IT and syspad read or write notes differently.

use std::path::Path;

use serde_json::Value;

use crate::metadata::{self, Kind};

fn contract() -> Value {
    let c: Value = serde_json::from_str(include_str!("../tests/fixtures/kb4it/contract.json")).unwrap();
    assert_eq!(c["format"], 1, "the contract has a new format: update these tests");
    c
}

fn strings(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect()
}

/// Every difference at once, so one run shows them all.
fn none(differences: Vec<String>) {
    assert!(differences.is_empty(), "\n{}", differences.join("\n"));
}

#[test]
fn properties_are_the_same() {
    let c = contract();
    assert_eq!(metadata::MANDATORY, strings(&c["properties"]["mandatory"]));
    let unknown = strings(&c["properties"]["other"]).into_iter().filter(|k| !metadata::KNOWN_KEYS.contains(k));
    none(unknown.map(String::from).collect());
    assert_eq!(metadata::TEXT_KEYS, strings(&c["properties"]["text"]));
}

#[test]
fn values_are_the_same() {
    let c = contract();
    let mut out = Vec::new();
    for (key, values) in c["values"]["closed"].as_object().unwrap() {
        // syspad gives its own advice for Category: Template.
        let values: Vec<&str> = strings(values).into_iter().filter(|v| *v != "Template").collect();
        if metadata::closed(key) != Some(&values) {
            out.push(format!("{key}: {values:?}"));
        }
    }
    for (key, values) in c["values"]["suggested"].as_object().unwrap() {
        if metadata::vocabulary(key) != strings(values) {
            out.push(format!("{key}: {values}"));
        }
    }
    none(out);
}

#[test]
fn kinds_pair_category_and_worktype_as_kb4it_does() {
    let c = contract();
    for kind in Kind::ALL {
        let categories = strings(&c["work_categories"][kind.work_type()]);
        assert!(categories.contains(&kind.category()), "{kind:?}: {categories:?}");
    }
}

#[test]
fn dates_are_the_same() {
    let c = contract();
    let mut keys: Vec<&str> = c["dates"]["keys"].as_object().unwrap().keys().map(String::as_str).collect();
    let mut ours = metadata::DATE_KEYS.to_vec();
    keys.sort();
    ours.sort();
    assert_eq!(ours, keys);
    let mut out = Vec::new();
    for (value, moment) in c["dates"]["values"].as_object().unwrap() {
        let ours = metadata::parse_date(value).map(|d| d.format("%Y-%m-%dT%H:%M:%S").to_string());
        if ours.as_deref() != moment.as_str() {
            out.push(format!("{value}: KB4IT {moment}, syspad {ours:?}"));
        }
    }
    none(out);
}

#[test]
fn templates_are_the_skeletons() {
    let c = contract();
    let skeletons = c["skeletons"].as_object().unwrap();
    assert_eq!(skeletons.len(), crate::templates::DEFAULTS.len());
    for (name, text) in crate::templates::DEFAULTS {
        let skeleton = skeletons[*name].as_str().unwrap();
        let expected = skeleton.replacen("Author:\n", "Author: {{user}}\n", 1).replacen("Date: YYYY-MM-DD\n", "Date: {{date}}\n", 1);
        assert_eq!(*text, expected, "{name}");
    }
}

#[test]
fn frontmatter_is_read_the_same_way() {
    // Notes that syspad does not take as notes with metadata, while KB4IT does.
    const STRICTER: &[&str] = &["blank line after the opening"];
    let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 23).unwrap().and_hms_opt(9, 30, 0).unwrap();
    let mut out = Vec::new();
    for (name, case) in contract()["frontmatter"].as_object().unwrap() {
        if STRICTER.contains(&name.as_str()) {
            continue;
        }
        let text = case["text"].as_str().unwrap();
        let ours = metadata::properties(text);
        let blocks = metadata::check(text, &metadata::Context { now, products: &[] })
            .into_iter()
            .any(|i| ["KB4IT", "End the metadata", "# Title"].iter().any(|t| i.text.contains(t)));
        let valid = case["valid"].as_bool().unwrap();
        if !valid {
            // Without properties, the note shows as one that has no metadata.
            if !blocks && !ours.is_empty() {
                out.push(format!("{name}: KB4IT rejects it ({}), syspad says nothing", case["reason"]));
            }
            continue;
        }
        let theirs = case["properties"].as_object().unwrap();
        for (key, values) in theirs {
            let values: Vec<&str> = strings(values).into_iter().filter(|v| !v.is_empty()).collect();
            let found = ours.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()).unwrap_or_default();
            if found != values && !blocks {
                out.push(format!("{name}: KB4IT reads {values:?}, syspad {found:?}"));
            }
        }
    }
    none(out);
}

/// Tags and text of an HTML fragment, without what depends on the renderer. The same as `outline` in KB4IT's contract.py.
fn outline(html: &str) -> Vec<String> {
    const SKIPPED: &[&str] = &["thead", "tbody", "span", "label", "colgroup", "col", "sup"];
    const VOID: &[&str] = &["img", "input", "br", "hr"];
    let mut out = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        if let Some(tag) = rest.strip_prefix('<') {
            let end = tag.find('>').unwrap();
            let inner = tag[..end].trim_end_matches('/').trim();
            rest = &tag[end + 1..];
            let close = inner.starts_with('/');
            let name = inner.trim_start_matches('/').split_whitespace().next().unwrap().to_string();
            if close {
                while stack.pop().is_some_and(|t| t != name) {}
            }
            let within = |t: &str| stack.iter().any(|s| s == t);
            let hidden = SKIPPED.contains(&name.as_str()) || (name == "p" && within("li")) || (name == "code" && within("pre"));
            if !hidden {
                let start = inner.split_once("start=\"").and_then(|(_, r)| r.split('"').next());
                out.push(match (close, name.as_str()) {
                    (true, _) => format!("</{name}>"),
                    (_, "ol") if start.is_some_and(|s| s != "1") => format!("<ol {}>", start.unwrap()),
                    (_, "input") if inner.contains("checked") => "<input checked>".into(),
                    _ => format!("<{name}>"),
                });
            }
            if !close && !VOID.contains(&name.as_str()) {
                stack.push(name);
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let text = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
            let text = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&");
            if !text.is_empty() {
                out.push(text);
            }
            rest = &rest[end..];
        }
    }
    out
}

#[test]
fn markdown_looks_the_same() {
    let mut out = Vec::new();
    for (name, case) in contract()["markdown"]["cases"].as_object().unwrap() {
        let page = crate::html::page(case["text"].as_str().unwrap(), Path::new("/none"), "T", &[]);
        let body = page.split_once("<body>").unwrap().1.split_once("</body>").unwrap().0;
        let (ours, theirs) = (outline(body), strings(&case["outline"]));
        if ours != theirs {
            out.push(format!("{name}\n  KB4IT  {}\n  syspad {}", theirs.join(" "), ours.join(" ")));
        }
    }
    none(out);
}

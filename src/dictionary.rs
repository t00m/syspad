//! Values used in the metadata of the notes, for suggestions and filters.
//!
//! Built from the notes and kept in `.syspad-metadata.json` in the notes folder. It can always be
//! built again, so git sync leaves it out.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::metadata;
use crate::search::fold;

pub const FILE_NAME: &str = ".syspad-metadata.json";

/// A property: how many notes have it, and how many use each value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Property {
    pub notes: usize,
    pub values: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dictionary {
    /// Notes that have metadata.
    pub notes: usize,
    pub properties: BTreeMap<String, Property>,
}

pub fn path(notes_dir: &Path) -> PathBuf {
    notes_dir.join(FILE_NAME)
}

impl Dictionary {
    /// Counts the properties of each note, as `metadata::properties` gives them.
    pub fn build<'a>(notes: impl IntoIterator<Item = &'a [(String, Vec<String>)]>) -> Self {
        let mut d = Dictionary::default();
        for props in notes.into_iter().filter(|p| !p.is_empty()) {
            d.notes += 1;
            for (key, values) in props {
                let p = d.properties.entry(key.clone()).or_default();
                p.notes += 1;
                for v in values {
                    *p.values.entry(v.clone()).or_default() += 1;
                }
            }
        }
        d
    }

    pub fn to_json(&self) -> String {
        let properties: Map<String, Value> =
            self.properties.iter().map(|(k, p)| (k.clone(), json!({ "notes": p.notes, "values": p.values }))).collect();
        let doc = json!({ "notes": self.notes, "properties": properties });
        let mut text = serde_json::to_string_pretty(&doc).unwrap_or_default();
        text.push('\n');
        text
    }

    pub fn from_json(text: &str) -> Option<Self> {
        let doc: Value = serde_json::from_str(text).ok()?;
        let count = |v: &Value| v.as_u64().unwrap_or(0) as usize;
        let mut d = Dictionary { notes: count(&doc["notes"]), properties: BTreeMap::new() };
        for (key, p) in doc["properties"].as_object()? {
            let values = p["values"].as_object().map(|m| m.iter().map(|(v, n)| (v.clone(), count(n))).collect()).unwrap_or_default();
            d.properties.insert(key.clone(), Property { notes: count(&p["notes"]), values });
        }
        Some(d)
    }

    /// The dictionary kept in the notes folder; empty if there is none or it can't be read.
    pub fn load(notes_dir: &Path) -> Self {
        std::fs::read_to_string(path(notes_dir)).ok().and_then(|t| Self::from_json(&t)).unwrap_or_default()
    }

    /// Writes the dictionary if it changed. A folder without metadata gets no file. True when it wrote.
    pub fn save(&self, notes_dir: &Path) -> io::Result<bool> {
        let file = path(notes_dir);
        let old = std::fs::read_to_string(&file).ok();
        if (old.is_none() && self.notes == 0) || !notes_dir.is_dir() {
            return Ok(false);
        }
        let text = self.to_json();
        if old.as_deref() == Some(text.as_str()) {
            return Ok(false);
        }
        crate::store::write_atomic(&file, &text)?;
        Ok(true)
    }

    /// Values to offer for a property: the most used first, then those the kb4itdoc rules list.
    /// Only values that contain `typed`, ignoring case and accents, and not in `taken`.
    pub fn suggest(&self, key: &str, typed: &str, taken: &[String]) -> Vec<String> {
        let mut used: Vec<(&String, &usize)> = self.properties.get(key).map(|p| p.values.iter().collect()).unwrap_or_default();
        used.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        let known = metadata::vocabulary(key).iter().map(|v| v.to_string());
        let all = used.into_iter().map(|(v, _)| v.clone()).chain(known);
        pick(all, typed, taken)
    }

    /// Property names to offer: the most used first, then those KB4IT knows.
    pub fn suggest_keys(&self, typed: &str, taken: &[String]) -> Vec<String> {
        let mut used: Vec<(&String, &Property)> = self.properties.iter().collect();
        used.sort_by(|a, b| b.1.notes.cmp(&a.1.notes).then(a.0.cmp(b.0)));
        let known = metadata::MANDATORY.iter().chain(metadata::KNOWN_KEYS).map(|k| k.to_string());
        used.retain(|(k, _)| !metadata::TEXT_KEYS.contains(&k.as_str()));
        pick(used.into_iter().map(|(k, _)| k.clone()).chain(known), typed, taken)
    }

    /// The value most notes use for a property.
    pub fn most_used(&self, key: &str) -> Option<String> {
        let p = self.properties.get(key)?;
        p.values.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|(v, _)| v.clone())
    }

    /// Product and database names used in the notes.
    pub fn products(&self) -> Vec<String> {
        ["Product", "Database"].iter().filter_map(|k| self.properties.get(*k)).flat_map(|p| p.values.keys().cloned()).collect()
    }
}

/// Each value once, in order, that holds `typed` and is not taken.
fn pick(all: impl Iterator<Item = String>, typed: &str, taken: &[String]) -> Vec<String> {
    let typed = fold(typed.trim());
    let mut seen: Vec<String> = taken.iter().map(|t| t.to_lowercase()).collect();
    let mut out = Vec::new();
    for v in all {
        let lower = v.to_lowercase();
        if seen.contains(&lower) || !fold(&v).contains(&typed) {
            continue;
        }
        seen.push(lower);
        out.push(v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(text: &str) -> Vec<(String, Vec<String>)> {
        metadata::properties(text)
    }

    fn sample() -> Dictionary {
        let a = props("---\nProduct: RHEL\nTag: kernel, boot\n---\n");
        let b = props("---\nProduct: RHEL, SAP S/4HANA\nTag: kernel\nSummary: One, two.\n---\n");
        let none = props("# No metadata\n");
        Dictionary::build([a.as_slice(), b.as_slice(), none.as_slice()])
    }

    #[test]
    fn counts_notes_and_values() {
        let d = sample();
        assert_eq!(d.notes, 2);
        assert_eq!(d.properties["Product"].notes, 2);
        assert_eq!(d.properties["Product"].values["RHEL"], 2);
        assert_eq!(d.properties["Tag"].values["boot"], 1);
        assert_eq!(d.properties["Summary"].values["One, two."], 1);
        assert_eq!(d.most_used("Tag").as_deref(), Some("kernel"));
    }

    #[test]
    fn json_round_trips() {
        let d = sample();
        let text = d.to_json();
        assert!(text.contains("\"RHEL\": 2"), "{text}");
        assert_eq!(Dictionary::from_json(&text), Some(d));
        assert_eq!(Dictionary::from_json("not json"), None);
    }

    #[test]
    fn suggestions_put_used_values_first() {
        let d = sample();
        let s = d.suggest("Product", "", &[]);
        assert_eq!(&s[..4], ["RHEL", "SAP S/4HANA", "Apache", "Putty"]);
        assert_eq!(d.suggest("Product", "sap", &[]), vec!["SAP S/4HANA"]);
        assert_eq!(d.suggest("Product", "", &["rhel".into()])[0], "SAP S/4HANA");
        assert_eq!(d.suggest("Status", "re", &[]), vec!["Released", "Deprecated", "Rejected"]);
        let keys = d.suggest_keys("", &["Tag".into()]);
        assert_eq!(keys[0], "Product");
        assert!(!keys.contains(&"Summary".to_string()), "KB4IT no longer uses it");
        assert!(keys.contains(&"Author".to_string()) && !keys.contains(&"Tag".to_string()));
    }

    #[test]
    fn saves_only_changes_and_only_with_metadata() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(!Dictionary::default().save(tmp.path()).unwrap());
        assert!(!path(tmp.path()).exists());
        let d = sample();
        assert!(d.save(tmp.path()).unwrap());
        assert!(!d.save(tmp.path()).unwrap());
        assert_eq!(Dictionary::load(tmp.path()), d);
        // The last note with metadata lost it: the file says so.
        assert!(Dictionary::default().save(tmp.path()).unwrap());
        assert_eq!(Dictionary::load(tmp.path()).notes, 0);
        assert!(!Dictionary::default().save(&tmp.path().join("missing")).unwrap());
    }
}

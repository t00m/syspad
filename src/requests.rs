//! The user's own requests to an AI, each under a name, as JSON in a file next to the notes. They sync with the notes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub const FILE_NAME: &str = ".requests.json";

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Requests {
    file: PathBuf,
    pub list: Vec<Request>,
    /// The file is there but can't be read, so it must not be written over.
    broken: bool,
}

impl Requests {
    pub fn load(notes_dir: &Path) -> Self {
        let file = notes_dir.join(FILE_NAME);
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) => return Self { file, list: Vec::new(), broken: e.kind() != std::io::ErrorKind::NotFound },
        };
        let doc: Option<Value> = serde_json::from_str(&text).ok();
        let all = doc.as_ref().and_then(Value::as_array);
        let text = |v: &Value, key: &str| v[key].as_str().map(str::trim).filter(|t| !t.is_empty()).map(str::to_string);
        let list = all.into_iter().flatten().filter_map(|v| Some(Request { name: text(v, "name")?, text: text(v, "text")? })).collect();
        Self { file, list, broken: all.is_none() }
    }

    /// Keeps a request. One with the same name, ignoring case, is replaced in its place.
    pub fn save(&mut self, name: &str, text: &str) -> std::io::Result<()> {
        let request = Request { name: name.trim().to_string(), text: text.trim().to_string() };
        match self.list.iter().position(|r| r.name.to_lowercase() == request.name.to_lowercase()) {
            Some(i) => self.list[i] = request,
            None => self.list.push(request),
        }
        self.write()
    }

    pub fn remove(&mut self, name: &str) -> std::io::Result<()> {
        self.list.retain(|r| r.name != name);
        self.write()
    }

    fn write(&self) -> std::io::Result<()> {
        if self.broken {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{} can't be read", self.file.display())));
        }
        let all: Vec<Value> = self.list.iter().map(|r| json!({ "name": r.name, "text": r.text })).collect();
        let text = serde_json::to_string_pretty(&Value::Array(all)).unwrap_or_default();
        crate::store::write_atomic(&self.file, &format!("{text}\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_survive_a_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let mut r = Requests::load(tmp.path());
        r.save("Short", " In one\nsentence ").unwrap();
        r.save("Other", "x").unwrap();
        r.save("short", "In two").unwrap();
        assert_eq!(Requests::load(tmp.path()).list, [Request { name: "short".into(), text: "In two".into() }, Request { name: "Other".into(), text: "x".into() }]);
        r.remove("Other").unwrap();
        assert_eq!(Requests::load(tmp.path()).list.len(), 1);
    }

    #[test]
    fn a_broken_file_is_not_written_over() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join(FILE_NAME);
        std::fs::write(&file, "<<<<<<< mine").unwrap();
        assert!(Requests::load(tmp.path()).save("a", "b").is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "<<<<<<< mine");
    }
}

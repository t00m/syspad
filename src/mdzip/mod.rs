//! MDZip (`.mdz`) archives: Markdown files and their resources in one ZIP, with a `manifest.json`.
//! The rules follow the MDZip specification 1.2.2, https://github.com/mdzip-project/mdzip-spec.

pub mod archive;
pub mod export;
pub mod import;

use std::collections::HashSet;
use std::fmt;

use unicode_normalization::UnicodeNormalization;

/// Why an archive can't be used: an error code of the specification and a line for the user.
#[derive(Clone, Debug, PartialEq)]
pub struct MdzError {
    pub code: &'static str,
    pub detail: String,
}

impl MdzError {
    pub fn new(code: &'static str, detail: String) -> Self {
        Self { code, detail }
    }
}

impl fmt::Display for MdzError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({})", self.detail, self.code)
    }
}

impl std::error::Error for MdzError {}

/// Checks one entry name. A directory entry may end with one `/`.
pub fn check_path(name: &str) -> Result<(), MdzError> {
    let bad = |code| Err(MdzError::new(code, crate::tr!("mdz-bad-path", path = name.to_string())));
    if name.starts_with('/') {
        return bad("ERR_PATH_LEADING_SLASH");
    }
    if name.chars().any(|c| c.is_control()) {
        return bad("ERR_PATH_CONTROL_CHAR");
    }
    if name.chars().any(|c| matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return bad("ERR_PATH_RESERVED_CHAR");
    }
    let file = name.strip_suffix('/').unwrap_or(name);
    let segments: Vec<&str> = file.split('/').collect();
    if segments.contains(&"..") {
        return bad("ERR_PATH_TRAVERSAL");
    }
    if segments.iter().any(|s| s.is_empty() || *s == ".") {
        return bad("ERR_PATH_INVALID");
    }
    Ok(())
}

/// Checks the names of all entries: each one, then duplicates after NFC and files that are also folders.
/// Names that differ only in case are allowed, as the specification allows them.
pub fn check_names(names: &[String]) -> Result<(), MdzError> {
    let mut files = HashSet::new();
    let mut folders = HashSet::new();
    for name in names {
        check_path(name)?;
        let key = nfc(name.strip_suffix('/').unwrap_or(name));
        if name.ends_with('/') {
            folders.insert(key.clone());
        } else if !files.insert(key.clone()) {
            return Err(MdzError::new("ERR_DUPLICATE_PATH", crate::tr!("mdz-duplicate-path", path = name.clone())));
        }
        let mut at = key.as_str();
        while let Some((parent, _)) = at.rsplit_once('/') {
            folders.insert(parent.to_string());
            at = parent;
        }
    }
    match names.iter().find(|n| !n.ends_with('/') && folders.contains(&nfc(n))) {
        Some(name) => Err(MdzError::new("ERR_PATH_CONFLICT", crate::tr!("mdz-path-conflict", path = name.clone()))),
        None => Ok(()),
    }
}

/// Where a link of an archive document points.
#[derive(Clone, Debug, PartialEq)]
pub enum Link {
    /// An entry of the archive, NFC-normalized, with the fragment as written.
    Inside { path: String, fragment: Option<String> },
    /// Above the archive root: a file next to the archive, or in another archive.
    Outside,
    /// A URL with a scheme, such as `https:` or `mailto:`.
    External,
    /// A malformed link, or one to no entry.
    Unresolved,
}

/// Resolves link `dest` of the document at entry `from`, as MDZip 9.3 says. `exists` tells whether an entry is there.
/// The query is dropped, each segment is percent-decoded once, and `..` is never clamped at the root.
pub fn resolve(from: &str, dest: &str, exists: impl Fn(&str) -> bool) -> Link {
    if has_scheme(dest) {
        return Link::External;
    }
    let (rest, fragment) = match dest.split_once('#') {
        Some((rest, f)) => (rest, (!f.is_empty()).then(|| f.to_string())),
        None => (dest, None),
    };
    let path = rest.split_once('?').map_or(rest, |(p, _)| p);
    if path.starts_with('/') || path.contains('\\') {
        return Link::Unresolved;
    }
    if path.is_empty() {
        return Link::Inside { path: nfc(from), fragment };
    }
    let mut parts: Vec<String> = from.split('/').map(str::to_string).collect();
    parts.pop();
    for segment in path.split('/') {
        let Some(segment) = percent_decode(segment) else { return Link::Unresolved };
        if segment.contains(['/', '\\']) {
            return Link::Unresolved;
        }
        match segment.as_str() {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Link::Outside;
                }
            }
            _ => parts.push(segment),
        }
    }
    let path = nfc(&parts.join("/"));
    if exists(&path) { Link::Inside { path, fragment } } else { Link::Unresolved }
}

/// True if the link starts with a URL scheme, such as `https:`.
fn has_scheme(link: &str) -> bool {
    let Some((scheme, _)) = link.split_once(':') else { return false };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// A segment with each `%XX` decoded once. None if an escape is malformed or the result is not UTF-8.
fn percent_decode(segment: &str) -> Option<String> {
    let bytes = segment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = segment.get(i + 1..i + 3).filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The NFC form of a name.
pub fn nfc(name: &str) -> String {
    name.nfc().collect()
}

#[cfg(test)]
mod tests;

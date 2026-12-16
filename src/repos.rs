//! The list of notes repositories, kept in `syspad.conf` as `repository = <name> | <folder> | <url>`.

use std::io;
use std::path::{Path, PathBuf};

pub const KEY: &str = "repository";

/// A notes folder of the list. The URL is the git upstream, kept for a later clone.
#[derive(Clone, Debug, PartialEq)]
pub struct Repo {
    pub name: String,
    pub dir: PathBuf,
    pub url: Option<String>,
}

/// Reads the `repository =` lines. A relative folder starts at `base`. Lines without a name or folder are skipped.
pub fn parse(text: &str, base: &Path) -> Vec<Repo> {
    let entry = |value: &str| {
        let mut parts = value.split('|').map(str::trim);
        let (name, dir) = (parts.next()?, parts.next()?);
        let url = parts.next().filter(|u| !u.is_empty()).map(String::from);
        (!name.is_empty() && !dir.is_empty()).then(|| Repo { name: name.into(), dir: base.join(dir), url })
    };
    text.lines().filter_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == KEY)).filter_map(|(_, v)| entry(v)).collect()
}

/// The lines of the list. Fails on a name, folder or URL that the file can't hold.
pub fn lines(repos: &[Repo]) -> io::Result<String> {
    let mut text = String::new();
    for r in repos {
        let dir = r.dir.to_str().filter(|d| storable(d)).ok_or_else(|| refused("folder", &r.dir.display().to_string()))?;
        if !valid_name(&r.name) {
            return Err(refused("name", &r.name));
        }
        text += &format!("{KEY} = {} | {dir}", r.name);
        if let Some(url) = &r.url {
            if !storable(url) {
                return Err(refused("address", url));
            }
            text += &format!(" | {url}");
        }
        text.push('\n');
    }
    Ok(text)
}

fn refused(what: &str, value: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("the {what} {value:?} has characters that can't be stored"))
}

/// Text the line can hold: no `|`, no line break, no space at either end, not empty.
fn storable(text: &str) -> bool {
    !text.is_empty() && !text.contains(['|', '\n', '\r']) && text.trim() == text
}

/// A name the list can hold: not empty, without `|` or a line break, and no space at either end.
pub fn valid_name(name: &str) -> bool {
    storable(name)
}

/// The name of a new entry: the last part of its folder.
pub fn name_of(dir: &Path) -> String {
    dir.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| valid_name(n)).unwrap_or_else(|| "notes".into())
}

/// The name, or the name with the first free number after it.
pub fn unique_name(repos: &[Repo], name: &str) -> String {
    let taken = |n: &str| repos.iter().any(|r| r.name == n);
    (1..).map(|i| if i == 1 { name.to_string() } else { format!("{name} {i}") }).find(|n| !taken(n)).unwrap_or_default()
}

/// True if the address holds a password, or any user name in a web or ftp address: a token is often the user name.
pub fn secret_in(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else { return false };
    let host = rest.split('/').next().unwrap_or_default();
    let Some((user, _)) = host.rsplit_once('@') else { return false };
    matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https" | "ftp" | "ftps") || user.contains(':')
}

/// Whether two paths name the same folder, also through a link or a trailing slash.
pub fn same_dir(a: &Path, b: &Path) -> bool {
    let canonical = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.components().collect());
    a == b || canonical(a) == canonical(b)
}

/// The entry of the folder in use. The same path is looked for first: resolving every folder, which
/// may be on a slow or missing drive, is only needed when the folder was reached another way.
pub fn position(repos: &[Repo], dir: &Path) -> Option<usize> {
    repos.iter().position(|r| r.dir == dir).or_else(|| repos.iter().position(|r| same_dir(&r.dir, dir)))
}

/// The branch checked out in a git folder, or the start of the commit when none is. Read from
/// `.git/HEAD`, so it costs no git command.
pub fn branch(dir: &Path) -> Option<String> {
    let dot = dir.join(".git");
    let git_dir = if dot.is_file() {
        let text = std::fs::read_to_string(&dot).ok()?;
        dir.join(text.trim().strip_prefix("gitdir:")?.trim())
    } else {
        dot
    };
    let head = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
    let head = head.trim();
    Some(match head.strip_prefix("ref: refs/heads/") {
        Some(name) => name.to_string(),
        None => head.chars().take(7).collect(),
    })
}

/// The folder for a narrow row: `~` for the home folder, and the end of it when it is long.
pub fn short_path(dir: &Path, home: Option<&Path>, max: usize) -> String {
    let text = match home.and_then(|h| dir.strip_prefix(h).ok()) {
        Some(rest) => Path::new("~").join(rest).display().to_string(),
        None => dir.display().to_string(),
    };
    let count = text.chars().count();
    if count <= max {
        return text;
    }
    let tail: String = text.chars().skip(count - (max - 1)).collect();
    format!("…{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(name: &str, dir: &str, url: Option<&str>) -> Repo {
        Repo { name: name.into(), dir: dir.into(), url: url.map(String::from) }
    }

    #[test]
    fn the_list_round_trips_and_bad_lines_are_skipped() {
        let list = vec![repo("Work", "/srv/work", None), repo("Infra docs", "/srv/infra", Some("git@example.com:t/infra.git"))];
        let text = lines(&list).unwrap();
        assert_eq!(text, "repository = Work | /srv/work\nrepository = Infra docs | /srv/infra | git@example.com:t/infra.git\n");
        let junk = "notes = /srv/work\nrepository = |\nrepository = only a name\nrepository =  | /srv/x\ntheme = dark\n";
        assert_eq!(parse(&format!("{junk}{text}"), Path::new("/base")), list);
        assert_eq!(parse("repository = Rel | notes\n", Path::new("/base")), vec![repo("Rel", "/base/notes", None)]);
    }

    #[test]
    fn names_and_folders_that_cant_be_stored_are_refused() {
        for bad in [repo("a|b", "/srv", None), repo("", "/srv", None), repo("a", "/srv/a|b", None), repo("a", "/srv/a\nb", None)] {
            assert!(lines(std::slice::from_ref(&bad)).is_err(), "{bad:?}");
        }
        assert!(valid_name("Work notes") && !valid_name(" Work") && !valid_name("a|b") && !valid_name(""));
    }

    #[test]
    fn addresses_with_a_secret_are_found() {
        for url in ["https://user:secret@example.com/n.git", "https://ghp_token@github.com/t/n.git", "ftp://u@h/x", "ssh://git:pw@host/x"] {
            assert!(secret_in(url), "{url}");
        }
        for url in ["https://github.com/t/n.git", "ssh://git@host/x", "git@github.com:t/n.git", "/srv/server.git"] {
            assert!(!secret_in(url), "{url}");
        }
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        let list = vec![repo("notes", "/a", None), repo("notes 2", "/b", None)];
        assert_eq!(unique_name(&list, "notes"), "notes 3");
        assert_eq!(unique_name(&list, "work"), "work");
        assert_eq!(name_of(Path::new("/srv/work/")), "work");
        assert_eq!(name_of(Path::new("/")), "notes");
    }

    #[test]
    fn the_branch_is_read_from_git_head() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        assert_eq!(branch(dir), None);
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        assert_eq!(branch(dir).as_deref(), Some("main"));
        std::fs::write(dir.join(".git/HEAD"), "0123456789abcdef\n").unwrap();
        assert_eq!(branch(dir).as_deref(), Some("0123456"));
        // A worktree has a .git file that names its folder.
        let wt = tmp.path().join("wt");
        std::fs::create_dir_all(wt.join("meta")).unwrap();
        std::fs::write(wt.join(".git"), "gitdir: meta\n").unwrap();
        std::fs::write(wt.join("meta/HEAD"), "ref: refs/heads/feat/x\n").unwrap();
        assert_eq!(branch(&wt).as_deref(), Some("feat/x"));
    }

    #[test]
    fn the_folder_in_use_is_found_by_its_path_or_through_a_link() {
        let tmp = tempfile::tempdir().unwrap();
        let (a, b) = (tmp.path().join("a"), tmp.path().join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let list = vec![repo("a", a.to_str().unwrap(), None), repo("b", b.to_str().unwrap(), None)];
        assert_eq!(position(&list, &b), Some(1));
        assert_eq!(position(&list, &tmp.path().join("b/")), Some(1));
        assert_eq!(position(&list, &tmp.path().join("a/../b")), Some(1));
        assert_eq!(position(&list, &tmp.path().join("c")), None);
    }

    #[test]
    fn long_paths_are_shortened_from_the_left() {
        assert_eq!(short_path(Path::new("/srv/a"), None, 30), "/srv/a");
        assert_eq!(short_path(Path::new("/home/t/notes/work"), Some(Path::new("/home/t")), 30), "~/notes/work");
        assert_eq!(short_path(Path::new("/srv/very/long/folder/of/notes"), None, 12), "…er/of/notes");
    }
}

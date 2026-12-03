//! Which notes folder to use, remembered between sessions.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "syspad.conf";

/// Where the choice is kept: next to the program, or in the user's config folder if that is read-only.
#[derive(Clone, Debug)]
pub struct FolderConfig {
    program_dir: PathBuf,
    user_dir: Option<PathBuf>,
}

impl FolderConfig {
    pub fn new(program_dir: PathBuf, user_dir: Option<PathBuf>) -> Self {
        Self { program_dir, user_dir }
    }

    /// Places for the running program.
    pub fn of_program() -> Self {
        let exe = std::env::current_exe().ok();
        let program_dir = exe.and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."));
        let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let config = if cfg!(windows) {
            var("APPDATA")
        } else {
            var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
        };
        Self::new(program_dir, config.map(|c| c.join("syspad")))
    }

    /// The `notes` folder next to the program.
    pub fn default_dir(&self) -> PathBuf {
        self.program_dir.join("notes")
    }

    /// The remembered folder, or None for the default one.
    pub fn load(&self) -> Option<PathBuf> {
        let near = self.program_dir.join(FILE_NAME);
        let user = self.user_dir.as_ref().map(|d| d.join(FILE_NAME));
        let text = fs::read_to_string(near).ok().or_else(|| fs::read_to_string(user?).ok())?;
        let value = text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == "notes"))?.1.trim();
        (!value.is_empty()).then(|| self.program_dir.join(value))
    }

    /// Remembers a folder, or the default one. Returns the file that holds the choice.
    pub fn save(&self, dir: &Path) -> io::Result<PathBuf> {
        let value = if dir == self.default_dir() { "" } else { text_of(dir)? };
        let text = format!("notes = {value}\n");
        let near = self.program_dir.join(FILE_NAME);
        let result = crate::store::write_atomic(&near, &text);
        match (result, &self.user_dir) {
            (Ok(()), _) => Ok(near),
            // The file next to the program wins on load, so a choice elsewhere would be ignored.
            (Err(e), _) if near.exists() => Err(e),
            (Err(_), Some(user)) => {
                fs::create_dir_all(user)?;
                let file = user.join(FILE_NAME);
                crate::store::write_atomic(&file, &text)?;
                Ok(file)
            }
            (Err(e), None) => Err(e),
        }
    }
}

/// The path as text that survives the config file.
fn text_of(dir: &Path) -> io::Result<&str> {
    dir.to_str()
        .filter(|s| !s.contains(['\n', '\r']) && s.trim() == *s)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the folder name has characters that can't be stored"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(root: &Path) -> FolderConfig {
        fs::create_dir_all(root.join("bin")).unwrap();
        FolderConfig::new(root.join("bin"), Some(root.join("home/syspad")))
    }

    #[test]
    fn nothing_remembered_means_default() {
        let tmp = tempfile::tempdir().unwrap();
        let c = config(tmp.path());
        assert_eq!(c.load(), None);
        assert_eq!(c.default_dir(), tmp.path().join("bin/notes"));
    }

    #[test]
    fn choice_is_kept_next_to_the_program() {
        let tmp = tempfile::tempdir().unwrap();
        let c = config(tmp.path());
        let dir = tmp.path().join("my = notes");
        assert_eq!(c.save(&dir).unwrap(), tmp.path().join("bin/syspad.conf"));
        assert_eq!(c.load(), Some(dir));
        c.save(&c.default_dir()).unwrap();
        assert_eq!(c.load(), None);
    }

    #[cfg(unix)]
    #[test]
    fn read_only_program_folder_uses_the_user_folder() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let c = config(tmp.path());
        let bin = tmp.path().join("bin");
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o555)).unwrap();
        let saved = c.save(Path::new("/srv/notes"));
        let loaded = c.load();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(saved.unwrap(), tmp.path().join("home/syspad/syspad.conf"));
        assert_eq!(loaded, Some("/srv/notes".into()));
    }

    #[test]
    fn unstorable_names_are_refused() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(config(tmp.path()).save(Path::new("/srv/a\nb")).is_err());
    }
}

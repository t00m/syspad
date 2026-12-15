//! Which notes folder to use, remembered between sessions.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "syspad.conf";

/// A portable program keeps everything next to it. An installed one uses the user's own folders.
#[derive(Clone, Debug)]
pub struct FolderConfig {
    /// Holds the default `notes` folder. Relative choices start here too.
    base: PathBuf,
    /// Places for the choice. The first that exists is read, the first that is writable is written.
    files: Vec<PathBuf>,
}

impl FolderConfig {
    /// The choice is kept next to the program, or in the user's config folder if that is read-only.
    pub fn portable(program_dir: PathBuf, config_dir: Option<PathBuf>) -> Self {
        let files = [Some(program_dir.clone()), config_dir].into_iter().flatten().map(|d| d.join(FILE_NAME)).collect();
        Self { base: program_dir, files }
    }

    /// Notes go to the user's data folder, the choice to the config folder.
    pub fn installed(data_dir: PathBuf, config_dir: PathBuf) -> Self {
        Self { base: data_dir, files: vec![config_dir.join(FILE_NAME)] }
    }

    /// Places for the running program.
    pub fn of_program() -> Self {
        let exe = std::env::current_exe().ok();
        let program_dir = exe.and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."));
        let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let home = |name, sub| var(name).or_else(|| var("HOME").map(|h| h.join(sub))).map(|d| d.join("syspad"));
        if cfg!(windows) {
            return Self::portable(program_dir, var("APPDATA").map(|c| c.join("syspad")));
        }
        match (home("XDG_DATA_HOME", ".local/share"), home("XDG_CONFIG_HOME", ".config")) {
            (Some(data), Some(config)) if is_installed(&program_dir) => Self::installed(data, config),
            (_, config) => Self::portable(program_dir, config),
        }
    }

    /// The `notes` folder next to the program, or in the user's data folder.
    pub fn default_dir(&self) -> PathBuf {
        self.base.join("notes")
    }

    /// Drafts of unsaved text, next to the default `notes` folder.
    pub fn drafts_dir(&self) -> PathBuf {
        self.base.join("drafts")
    }

    /// The remembered folder, or None for the default one.
    pub fn load(&self) -> Option<PathBuf> {
        let text = self.files.iter().find_map(|f| fs::read_to_string(f).ok())?;
        let value = text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == "notes"))?.1.trim();
        (!value.is_empty()).then(|| self.base.join(value))
    }

    /// Remembers a folder, or the default one. Returns the file that holds the choice.
    pub fn save(&self, dir: &Path) -> io::Result<PathBuf> {
        let value = if dir == self.default_dir() { "" } else { text_of(dir)? };
        let text = format!("notes = {value}\n");
        let mut result = Err(io::Error::other("there is no place to keep the choice"));
        for file in &self.files {
            let folder = file.parent().map_or(Ok(()), fs::create_dir_all);
            result = folder.and_then(|()| crate::store::write_atomic(file, &text)).map(|()| file.clone());
            // A file that exists wins on load, so a choice in a later place would be ignored.
            if result.is_ok() || file.exists() {
                break;
            }
        }
        result
    }
}

/// True if `scripts/install.sh` or a package put the program there. They leave this file in `share`, next to `bin`.
fn is_installed(program_dir: &Path) -> bool {
    program_dir.parent().is_some_and(|prefix| prefix.join("share/syspad/installed").is_file())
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
        FolderConfig::portable(root.join("bin"), Some(root.join("home/syspad")))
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
    fn installed_program_uses_only_the_users_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let (bin, share) = (tmp.path().join("bin"), tmp.path().join("share/syspad"));
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&share).unwrap();
        assert!(!is_installed(&bin));
        fs::write(share.join("installed"), "").unwrap();
        assert!(is_installed(&bin));
        let c = FolderConfig::installed(tmp.path().join("data"), tmp.path().join("config"));
        assert_eq!(c.default_dir(), tmp.path().join("data/notes"));
        assert_eq!(c.load(), None);
        let dir = tmp.path().join("other");
        assert_eq!(c.save(&dir).unwrap(), tmp.path().join("config/syspad.conf"));
        assert_eq!(c.load(), Some(dir));
        c.save(&c.default_dir()).unwrap();
        assert_eq!(c.load(), None);
    }

    #[test]
    fn unstorable_names_are_refused() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(config(tmp.path()).save(Path::new("/srv/a\nb")).is_err());
    }
}

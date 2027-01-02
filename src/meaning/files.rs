//! Downloads the files of the language model, once, when the user asks for it.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::assistant::Problem;

/// One version of the model for good: the address holds its revision.
const BASE: &str = "https://huggingface.co/intfloat/multilingual-e5-small/resolve/614241f622f53c4eeff9890bdc4f31cfecc418b3";
const LIMIT: Duration = Duration::from_secs(3 * 3600);

pub struct File {
    pub name: &'static str,
    path: &'static str,
    size: u64,
    sha256: &'static str,
}

pub const MODEL: File = File {
    name: "multilingual-e5-small.onnx",
    path: "onnx/model_qint8_avx512_vnni.onnx",
    size: 118_346_824,
    sha256: "dd476dd0c2514e9b9be83aeb3853fac0763e0bdf4a71645407587d77c48a2d88",
};
pub const WORDS: File = File {
    name: "multilingual-e5-small.words",
    path: "sentencepiece.bpe.model",
    size: 5_069_051,
    sha256: "cfc8146abe2a0488e9e2a0c56de7952f7c11ab059eca145a0a727afce0db2865",
};
const ALL: [&File; 2] = [&WORDS, &MODEL];

/// Bytes of the whole download.
pub const TOTAL: u64 = MODEL.size + WORDS.size;

fn size(path: &Path) -> u64 {
    path.metadata().map_or(0, |m| m.len())
}

fn part(dir: &Path, file: &File) -> PathBuf {
    dir.join(format!("{}.part", file.name))
}

/// True if the files are there. They were checked when they arrived.
pub fn present(dir: &Path) -> bool {
    ALL.iter().all(|f| size(&dir.join(f.name)) == f.size)
}

/// Bytes that are here so far.
pub fn arrived(dir: &Path) -> u64 {
    ALL.iter().map(|f| size(&dir.join(f.name)).max(size(&part(dir, f))).min(f.size)).sum()
}

/// Removes the files of the model, parts of them, and the numbers it made.
pub fn remove(dir: &Path) -> std::io::Result<()> {
    let numbers = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "numbers"));
    for path in ALL.iter().flat_map(|f| [dir.join(f.name), part(dir, f)]).chain(numbers) {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

fn is_right(path: &Path, file: &File) -> std::io::Result<bool> {
    let (mut from, mut hash, mut some) = (std::fs::File::open(path)?, Sha256::new(), vec![0; 1 << 16]);
    loop {
        match from.read(&mut some)? {
            0 => break,
            n => hash.update(&some[..n]),
        }
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>() == file.sha256)
}

/// Downloads what is missing. A download that was stopped goes on where it was.
pub fn fetch(dir: &Path, stop: &AtomicBool) -> Result<(), Problem> {
    fetch_from(BASE, &ALL, dir, stop)
}

fn fetch_from(base: &str, files: &[&File], dir: &Path, stop: &AtomicBool) -> Result<(), Problem> {
    let failed = |e: std::io::Error| Problem::Failed(e.to_string());
    std::fs::create_dir_all(dir).map_err(failed)?;
    for file in files {
        let (done, part) = (dir.join(file.name), part(dir, file));
        if size(&done) == file.size {
            continue;
        }
        if size(&part) > file.size {
            std::fs::remove_file(&part).map_err(failed)?;
        }
        if size(&part) < file.size {
            let proto = base.split_once("://").map_or("https", |(p, _)| p);
            let mut curl = Command::new("curl");
            // A connection that stands still for a minute is given up.
            curl.args(["-q", "--silent", "--show-error", "--fail", "--location", "--connect-timeout", "20", "--speed-limit", "1000", "--speed-time", "60"]);
            curl.args(["--proto", &format!("={proto}"), "--proto-redir", "=https", "--continue-at", "-", "--output"]).arg(&part);
            curl.arg(format!("{base}/{}", file.path));
            let ran = crate::assistant::finish(curl, None, stop, LIMIT)?;
            if ran.code != Some(0) {
                return Err(Problem::Failed(ran.stderr.trim().to_string()));
            }
        }
        if !is_right(&part, file).map_err(failed)? {
            std::fs::remove_file(&part).map_err(failed)?;
            return Err(Problem::Failed(crate::tr!("meaning-damaged")));
        }
        std::fs::rename(&part, &done).map_err(failed)?;
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const HELLO: File = File { name: "hello", path: "a/hello.txt", size: 6, sha256: "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03" };

    #[test]
    fn only_the_right_file_is_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let (from, to) = (tmp.path().join("from/a"), tmp.path().join("to"));
        std::fs::create_dir_all(&from).unwrap();
        let base = format!("file://{}", tmp.path().join("from").display());
        let get = || fetch_from(&base, &[&HELLO], &to, &AtomicBool::new(false));
        assert!(matches!(get(), Err(Problem::Failed(_))));
        std::fs::write(from.join("hello.txt"), "hallo\n").unwrap();
        assert!(matches!(get(), Err(Problem::Failed(_))));
        assert!(!to.join("hello").exists() && !to.join("hello.part").exists());
        // The rest of a download that was stopped.
        std::fs::write(from.join("hello.txt"), "hello\n").unwrap();
        std::fs::write(to.join("hello.part"), "hel").unwrap();
        get().unwrap();
        assert_eq!(std::fs::read_to_string(to.join("hello")).unwrap(), "hello\n");
    }

    #[test]
    fn nothing_is_there_at_first() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(!present(tmp.path()) && arrived(tmp.path()) == 0);
        std::fs::write(part(tmp.path(), &WORDS), "abc").unwrap();
        assert_eq!(arrived(tmp.path()), 3);
        remove(tmp.path()).unwrap();
        assert_eq!(arrived(tmp.path()), 0);
    }
}

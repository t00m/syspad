//! Opens a file with the program the system uses for it.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

/// Opens the file in the background. The answer comes once the opener is done.
pub fn open(path: &Path) -> Receiver<Result<(), String>> {
    #[cfg(windows)]
    {
        // explorer exit codes mean nothing, so only a failed start is an error.
        run(Command::new("explorer"), path, false)
    }
    #[cfg(not(windows))]
    {
        run(Command::new("xdg-open"), path, true)
    }
}

/// Runs the program with the path, in a thread. With `check`, a non-zero exit is an error.
fn run(mut command: Command, path: &Path, check: bool) -> Receiver<Result<(), String>> {
    command.arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Same flag as in run.rs: no console window.
        command.creation_flags(0x0800_0000);
    }
    let (tx, rx) = channel();
    let program = command.get_program().to_string_lossy().into_owned();
    std::thread::spawn(move || {
        let result = match command.status() {
            Err(e) => Err(format!("{program}: {e}")),
            Ok(status) if check && !status.success() => Err(format!("{program} found no program for it ({status})")),
            Ok(_) => Ok(()),
        };
        let _ = tx.send(result);
    });
    rx
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn answer(program: &str, check: bool) -> Result<(), String> {
        run(Command::new(program), Path::new("/tmp/x"), check).recv().unwrap()
    }

    #[test]
    fn missing_program_is_an_error() {
        let err = answer("syspad-no-such-opener", true).unwrap_err();
        assert!(err.starts_with("syspad-no-such-opener: "), "{err}");
    }

    #[test]
    fn failed_exit_is_an_error_only_when_checked() {
        assert!(answer("false", true).unwrap_err().contains("found no program"));
        assert_eq!(answer("false", false), Ok(()));
        assert_eq!(answer("true", true), Ok(()));
    }
}

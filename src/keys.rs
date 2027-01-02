//! Keeps API keys in the password store of the system, never in a file.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// The name syspad has in the password store.
const SERVICE: &str = "syspad";

/// Where a key went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// In the password store.
    Stored,
    /// Only in memory: there is no password store here.
    Session,
}

/// The keys by account, such as `claude`. Clones share the keys in memory.
#[derive(Clone, Default)]
pub struct Keys {
    /// Uses the password store. Off in tests, so they never touch the one of the user.
    system: bool,
    session: Arc<Mutex<BTreeMap<String, String>>>,
}

/// A key as it goes in a header: one word of plain characters.
pub fn is_valid(key: &str) -> bool {
    !key.is_empty() && key.len() <= 2048 && key.chars().all(|c| c.is_ascii_graphic())
}

impl Keys {
    pub fn of_system() -> Self {
        Self { system: true, ..Self::default() }
    }

    fn session(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, String>> {
        self.session.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Keeps a key. The password store can ask the user to unlock it, so this can take long.
    pub fn keep(&self, account: &str, key: &str) -> Kept {
        if self.system && store::write(account, key) {
            self.session().remove(account);
            return Kept::Stored;
        }
        self.session().insert(account.to_string(), key.to_string());
        Kept::Session
    }

    /// The key of an account. It can take long, like `keep`.
    pub fn get(&self, account: &str) -> Option<String> {
        if let Some(key) = self.session().get(account) {
            return Some(key.clone());
        }
        self.system.then(|| store::read(account)).flatten().filter(|k| is_valid(k))
    }

    /// Removes a key. False if the password store still has it.
    pub fn forget(&self, account: &str) -> bool {
        self.session().remove(account);
        !self.system || store::remove(account)
    }
}

#[cfg(not(windows))]
mod store {
    use std::io::Write;
    use std::process::{Command, Stdio};

    use super::SERVICE;

    fn tool(action: &str, account: &str) -> Command {
        let mut command = Command::new("secret-tool");
        command.arg(action);
        if action == "store" {
            command.arg(format!("--label=syspad: {account}"));
        }
        command.args(["service", SERVICE, "account", account]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        command
    }

    /// The key goes in by the input, where other programs can't see it.
    pub fn write(account: &str, key: &str) -> bool {
        let Ok(mut child) = tool("store", account).stdin(Stdio::piped()).spawn() else { return false };
        let sent = child.stdin.take().is_some_and(|mut pipe| pipe.write_all(key.as_bytes()).is_ok());
        child.wait().is_ok_and(|s| s.success()) && sent
    }

    pub fn read(account: &str) -> Option<String> {
        let out = tool("lookup", account).stdout(Stdio::piped()).output().ok().filter(|o| o.status.success())?;
        String::from_utf8(out.stdout).ok().map(|k| k.trim_end_matches('\n').to_string())
    }

    /// `secret-tool clear` also fails when there was nothing to remove, so the store is asked again.
    pub fn remove(account: &str) -> bool {
        let _ = tool("clear", account).status();
        read(account).is_none()
    }
}

#[cfg(windows)]
mod store {
    //! The Credential Manager of Windows.

    use std::ptr::{null, null_mut};

    use super::SERVICE;

    const GENERIC: u32 = 1;
    const LOCAL_MACHINE: u32 = 2;

    /// `CREDENTIALW` of wincred.h.
    #[repr(C)]
    struct Credential {
        flags: u32,
        kind: u32,
        target: *const u16,
        comment: *const u16,
        written: [u32; 2],
        size: u32,
        blob: *const u8,
        persist: u32,
        attributes: u32,
        attribute_list: *const u8,
        alias: *const u16,
        user: *const u16,
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn CredWriteW(credential: *const Credential, flags: u32) -> i32;
        fn CredReadW(target: *const u16, kind: u32, flags: u32, credential: *mut *mut Credential) -> i32;
        fn CredDeleteW(target: *const u16, kind: u32, flags: u32) -> i32;
        fn CredFree(buffer: *const Credential);
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    fn target(account: &str) -> Vec<u16> {
        wide(&format!("{SERVICE}:{account}"))
    }

    pub fn write(account: &str, key: &str) -> bool {
        let (target, user) = (target(account), wide(account));
        let credential = Credential {
            flags: 0,
            kind: GENERIC,
            target: target.as_ptr(),
            comment: null(),
            written: [0; 2],
            size: key.len() as u32,
            blob: key.as_ptr(),
            persist: LOCAL_MACHINE,
            attributes: 0,
            attribute_list: null(),
            alias: null(),
            user: user.as_ptr(),
        };
        // SAFETY: every pointer is null or to a buffer that lives until the call ends.
        unsafe { CredWriteW(&credential, 0) != 0 }
    }

    pub fn read(account: &str) -> Option<String> {
        let target = target(account);
        let mut found: *mut Credential = null_mut();
        // SAFETY: Windows fills `found` only on success; its blob has `size` bytes and is freed once.
        unsafe {
            if CredReadW(target.as_ptr(), GENERIC, 0, &mut found) == 0 || found.is_null() {
                return None;
            }
            let c = &*found;
            let bytes = if c.blob.is_null() { Vec::new() } else { std::slice::from_raw_parts(c.blob, c.size as usize).to_vec() };
            CredFree(found);
            String::from_utf8(bytes).ok()
        }
    }

    pub fn remove(account: &str) -> bool {
        // SAFETY: the name is a text that ends with zero.
        unsafe { CredDeleteW(target(account).as_ptr(), GENERIC, 0) };
        read(account).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_store_keys_stay_in_memory() {
        let keys = Keys::default();
        assert_eq!(keys.keep("claude", "k-1"), Kept::Session);
        assert_eq!(keys.clone().get("claude").as_deref(), Some("k-1"));
        assert_eq!(keys.get("gemini"), None);
        assert!(keys.forget("claude"));
        assert_eq!(keys.get("claude"), None);
    }

    #[test]
    fn a_key_is_one_plain_word() {
        assert!(is_valid("sk-ant-api03_x.y"));
        for bad in ["", "a b", "a\nx-evil: 1", "ñ"] {
            assert!(!is_valid(bad), "{bad:?}");
        }
    }
}

//! Windows "Open with" registration for syspad.exe under the current user.

use std::ffi::{c_void, OsStr};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

/// The key Explorer reads for "Open with", under `HKEY_CURRENT_USER`.
pub const KEY: &str = r"Software\Classes\Applications\syspad.exe";
/// Extensions offered in "Open with".
pub const TYPES: [&str; 4] = [".txt", ".md", ".markdown", ".log"];

type Hkey = *mut c_void;
const CURRENT_USER: Hkey = 0x8000_0001_u32 as i32 as isize as Hkey;
const KEY_READ: u32 = 0x2_0019;
const KEY_WRITE: u32 = 0x2_0006;
const REG_SZ: u32 = 1;
const NOT_FOUND: i32 = 2;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegCreateKeyExW(
        key: Hkey, sub: *const u16, reserved: u32, class: *const u16, options: u32, access: u32,
        security: *const c_void, result: *mut Hkey, disposition: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(key: Hkey, sub: *const u16, options: u32, access: u32, result: *mut Hkey) -> i32;
    fn RegSetValueExW(key: Hkey, name: *const u16, reserved: u32, kind: u32, data: *const u8, size: u32) -> i32;
    #[cfg(test)]
    fn RegQueryValueExW(key: Hkey, name: *const u16, reserved: *mut u32, kind: *mut u32, data: *mut u8, size: *mut u32) -> i32;
    fn RegDeleteTreeW(key: Hkey, sub: *const u16) -> i32;
    fn RegDeleteKeyW(key: Hkey, sub: *const u16) -> i32;
    fn RegCloseKey(key: Hkey) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
}

/// Adds syspad to "Open with". Ok holds the line for stdout, Err the line for stderr.
pub fn register(exe: &Path) -> Result<String, String> {
    let result = register_at(CURRENT_USER, KEY, exe);
    changed();
    result
}

/// Removes syspad from "Open with". Ok holds the line for stdout, Err the line for stderr.
pub fn unregister() -> Result<String, String> {
    let result = unregister_at(CURRENT_USER, KEY);
    changed();
    result
}

/// True if syspad is in "Open with".
pub fn registered() -> bool {
    registered_at(CURRENT_USER, KEY)
}

fn register_at(root: Hkey, key: &str, exe: &Path) -> Result<String, String> {
    let command = format!("\"{}\" \"%1\"", exe.display());
    let fail = |e: io::Error| format!("syspad: can't register: {e}");
    set(root, key, "FriendlyAppName", "syspad").map_err(fail)?;
    set(root, &format!(r"{key}\shell\open\command"), "", &command).map_err(fail)?;
    for ext in TYPES {
        set(root, &format!(r"{key}\SupportedTypes"), ext, "").map_err(fail)?;
    }
    Ok(format!("registered {}", exe.display()))
}

fn unregister_at(root: Hkey, key: &str) -> Result<String, String> {
    let fail = |e: io::Error| format!("syspad: can't unregister: {e}");
    let mut open = null_mut();
    // SAFETY: the strings end in NUL and `open` is a valid out pointer.
    match unsafe { RegOpenKeyExW(root, wide(key).as_ptr(), 0, KEY_READ, &mut open) } {
        NOT_FOUND => return Ok("not registered".into()),
        0 => unsafe { RegCloseKey(open) },
        e => return Err(fail(io::Error::from_raw_os_error(e))),
    };
    // SAFETY: as above. RegDeleteTreeW empties the key, RegDeleteKeyW removes it if still there.
    check(unsafe { RegDeleteTreeW(root, wide(key).as_ptr()) }).map_err(fail)?;
    match unsafe { RegDeleteKeyW(root, wide(key).as_ptr()) } {
        0 | NOT_FOUND => Ok("unregistered".into()),
        e => Err(fail(io::Error::from_raw_os_error(e))),
    }
}

fn registered_at(root: Hkey, key: &str) -> bool {
    let mut open = null_mut();
    // SAFETY: the string ends in NUL and `open` is a valid out pointer.
    let found = unsafe { RegOpenKeyExW(root, wide(key).as_ptr(), 0, KEY_READ, &mut open) } == 0;
    if found {
        unsafe { RegCloseKey(open) };
    }
    found
}

/// Creates the key if needed and sets one text value; an empty name is the default value.
fn set(root: Hkey, key: &str, name: &str, value: &str) -> io::Result<()> {
    let mut open = null_mut();
    // SAFETY: the strings end in NUL and the out pointers are valid.
    check(unsafe {
        RegCreateKeyExW(root, wide(key).as_ptr(), 0, null(), 0, KEY_WRITE, null(), &mut open, null_mut())
    })?;
    let data = wide(value);
    // SAFETY: `data` lives until the call ends; the size counts its bytes with the NUL.
    let result = check(unsafe {
        RegSetValueExW(open, wide(name).as_ptr(), 0, REG_SZ, data.as_ptr().cast(), (data.len() * 2) as u32)
    });
    unsafe { RegCloseKey(open) };
    result
}

/// Reads one text value, or None if the key or value is missing.
#[cfg(test)]
fn value(root: Hkey, key: &str, name: &str) -> Option<String> {
    let mut open = null_mut();
    // SAFETY: the strings end in NUL and the out pointers are valid.
    if unsafe { RegOpenKeyExW(root, wide(key).as_ptr(), 0, KEY_READ, &mut open) } != 0 {
        return None;
    }
    let mut buf = [0u16; 512];
    let mut size = (buf.len() * 2) as u32;
    let name = wide(name);
    // SAFETY: `size` is the byte length of `buf`.
    let found = unsafe { RegQueryValueExW(open, name.as_ptr(), null_mut(), null_mut(), buf.as_mut_ptr().cast(), &mut size) };
    unsafe { RegCloseKey(open) };
    let text = &buf[..size as usize / 2];
    (found == 0).then(|| String::from_utf16_lossy(text.strip_suffix(&[0]).unwrap_or(text)))
}

/// Tells Explorer that file associations changed.
fn changed() {
    const ASSOC_CHANGED: i32 = 0x0800_0000;
    // SAFETY: this event takes no items.
    unsafe { SHChangeNotify(ASSOC_CHANGED, 0, null(), null()) };
}

fn check(code: i32) -> io::Result<()> {
    if code == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(code)) }
}

fn wide(text: &str) -> Vec<u16> {
    OsStr::new(text).encode_wide().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A throwaway key, deleted when the test ends.
    struct TestKey(String);

    impl TestKey {
        fn new(name: &str) -> Self {
            let key = TestKey(format!(r"Software\syspad-test-{}-{name}", std::process::id()));
            let _ = unregister_at(CURRENT_USER, &key.0);
            key
        }
    }

    impl Drop for TestKey {
        fn drop(&mut self) {
            let _ = unregister_at(CURRENT_USER, &self.0);
        }
    }

    const EXE: &str = r"C:\tools\syspad.exe";

    #[test]
    fn register_writes_keys() {
        let key = TestKey::new("writes");
        register_at(CURRENT_USER, &key.0, Path::new(EXE)).unwrap();
        assert_eq!(value(CURRENT_USER, &key.0, "FriendlyAppName").as_deref(), Some("syspad"));
        let command = format!(r"{}\shell\open\command", key.0);
        assert_eq!(value(CURRENT_USER, &command, "").as_deref(), Some(r#""C:\tools\syspad.exe" "%1""#));
        let types = format!(r"{}\SupportedTypes", key.0);
        for ext in [".txt", ".md", ".markdown", ".log"] {
            assert_eq!(value(CURRENT_USER, &types, ext).as_deref(), Some(""), "{ext}");
        }
        assert!(registered_at(CURRENT_USER, &key.0));
    }

    #[test]
    fn register_reports_path() {
        let key = TestKey::new("reports");
        assert_eq!(register_at(CURRENT_USER, &key.0, Path::new(EXE)), Ok(format!("registered {EXE}")));
    }

    #[test]
    fn unregister_removes_key() {
        let key = TestKey::new("removes");
        register_at(CURRENT_USER, &key.0, Path::new(EXE)).unwrap();
        assert_eq!(unregister_at(CURRENT_USER, &key.0), Ok("unregistered".to_string()));
        assert!(!registered_at(CURRENT_USER, &key.0));
        assert_eq!(value(CURRENT_USER, &key.0, "FriendlyAppName"), None);
    }

    #[test]
    fn unregister_without_key() {
        let key = TestKey::new("absent");
        assert!(!registered_at(CURRENT_USER, &key.0));
        assert_eq!(unregister_at(CURRENT_USER, &key.0), Ok("not registered".to_string()));
    }

    #[test]
    fn register_error_exits_1() {
        // A handle that is not an open key makes every call fail.
        let bad = 0x1234 as Hkey;
        let err = register_at(bad, r"Software\syspad-test", Path::new(EXE)).unwrap_err();
        assert!(err.starts_with("syspad: can't register: "), "{err}");
        let err = unregister_at(bad, r"Software\syspad-test").unwrap_err();
        assert!(err.starts_with("syspad: can't unregister: "), "{err}");
    }
}

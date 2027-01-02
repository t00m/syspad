//! Light or dark mode of a Linux desktop, from the XDG desktop portal. The window library does not report it there.

use std::sync::mpsc::{channel, Receiver};

#[cfg(target_os = "linux")]
const NAMESPACE: &str = "org.freedesktop.appearance";
#[cfg(target_os = "linux")]
const KEY: &str = "color-scheme";

/// True for dark and false for light; None when the desktop has no preference.
pub fn is_dark(scheme: u32) -> Option<bool> {
    match scheme {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// Sends the mode now and after each change, from a thread. Nothing comes without a portal.
#[cfg(target_os = "linux")]
pub fn watch(wake: impl Fn() + Send + 'static) -> Receiver<Option<bool>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        // A desktop without a portal keeps the default look.
        let _ = listen(|mode| {
            let sent = tx.send(mode).is_ok();
            wake();
            sent
        });
    });
    rx
}

#[cfg(not(target_os = "linux"))]
pub fn watch(_wake: impl Fn() + Send + 'static) -> Receiver<Option<bool>> {
    channel().1
}

/// Calls `tell` with each mode until it returns false.
#[cfg(target_os = "linux")]
fn listen(tell: impl Fn(Option<bool>) -> bool) -> zbus::Result<()> {
    use zbus::zvariant::{OwnedValue, Value};
    let bus = zbus::blocking::Connection::session()?;
    let portal = zbus::blocking::Proxy::new(&bus, "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Settings")?;
    // Listens first, so a change during the read is not lost.
    let changes = portal.receive_signal("SettingChanged")?;
    // `Read` wraps its answer in one more variant than `ReadOne`, and every portal has it.
    fn number(v: &Value<'_>) -> Option<u32> {
        match v {
            Value::U32(n) => Some(*n),
            Value::Value(inner) => number(inner),
            _ => None,
        }
    }
    let now: OwnedValue = portal.call("Read", &(NAMESPACE, KEY))?;
    if !tell(number(&now).and_then(is_dark)) {
        return Ok(());
    }
    for change in changes {
        let body = change.body();
        let Ok((namespace, key, value)) = body.deserialize::<(String, String, Value<'_>)>() else { continue };
        if namespace == NAMESPACE && key == KEY && !tell(number(&value).and_then(is_dark)) {
            return Ok(());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schemes_of_the_portal() {
        assert_eq!([0, 1, 2, 9].map(is_dark), [None, Some(true), Some(false), None]);
    }
}

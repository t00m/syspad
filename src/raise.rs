//! Brings the window to the front on Wayland, where a program can't do it by itself.
//! A window on a hidden workspace draws no frames either, so the thread that hears a later start asks the compositor.

use std::process::{Command, Stdio};

/// Commands that show the window of this process, for the compositor in use. Each is tried until one works.
fn commands(pid: u32, has: impl Fn(&str) -> bool) -> Vec<Vec<String>> {
    let own = |parts: &[&str]| parts.iter().map(|p| p.to_string()).collect();
    if has("HYPRLAND_INSTANCE_SIGNATURE") {
        // Hyprland reads Lua with a Lua configuration, and its older form otherwise.
        return vec![
            own(&["hyprctl", "dispatch", &format!("hl.dsp.focus({{ window = \"pid:{pid}\" }})")]),
            own(&["hyprctl", "dispatch", "focuswindow", &format!("pid:{pid}")]),
        ];
    }
    if has("SWAYSOCK") {
        return vec![own(&["swaymsg", &format!("[pid={pid}] focus")])];
    }
    Vec::new()
}

/// Shows the window of this process. Does nothing under other compositors, which get a request for attention instead.
pub fn show() {
    for command in commands(std::process::id(), |k| std::env::var_os(k).is_some()) {
        let done = Command::new(&command[0]).args(&command[1..]).stdin(Stdio::null()).stderr(Stdio::null()).output();
        // hyprctl may exit with 0 on an error, so its answer counts.
        if done.is_ok_and(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("rror")) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_of_each_compositor() {
        let first = |var: &str| commands(42, |k| k == var).into_iter().map(|c| c.join(" ")).collect::<Vec<_>>();
        assert_eq!(first("HYPRLAND_INSTANCE_SIGNATURE"), ["hyprctl dispatch hl.dsp.focus({ window = \"pid:42\" })", "hyprctl dispatch focuswindow pid:42"]);
        assert_eq!(first("SWAYSOCK"), ["swaymsg [pid=42] focus"]);
        assert!(first("GNOME").is_empty());
    }
}

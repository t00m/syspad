//! Takes a note to another program: its path or name through the clipboard, or its file by dragging it out.

use std::path::{Path, PathBuf};

use eframe::egui;

use super::SyspadApp;

/// How far the pointer pulls a row before its file comes along.
const PULL: f32 = 8.0;

/// Files on their way out of the window.
#[derive(Default)]
pub(super) struct Carry {
    #[cfg(target_os = "linux")]
    out: Option<crate::dragout::DragOut>,
    /// The window was asked once whether it can drag files out.
    #[cfg(target_os = "linux")]
    asked: bool,
    /// Rows and tabs can be dragged out of this window.
    pub able: bool,
    /// Files to drag from the next frame on, when the pointer has its new shape.
    pub wanted: Vec<PathBuf>,
    /// The drag took the pointer, so its release never arrives here.
    release: bool,
}

/// The path with its folder, also when the notes folder was given as a relative path.
pub(super) fn full(path: &Path) -> String {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()).display().to_string()
}

impl SyspadApp {
    /// Puts a text on the clipboard and says so in the status bar.
    pub(super) fn copy_to_clipboard(&mut self, ctx: &egui::Context, text: String) {
        // Several paths are one per line; the status bar has room for one.
        let first = text.lines().next().unwrap_or_default();
        let shown = if text.contains('\n') { format!("{first} …") } else { first.to_string() };
        self.status = Some(crate::tr!("copied-text", text = shown));
        ctx.copy_text(text);
    }

    /// File of the active tab, a note or an outside file. None before its first save.
    pub(super) fn active_file(&self) -> Option<PathBuf> {
        self.session.meta.as_ref().map(|m| m.path.as_path()).or(self.session.outside()).map(Path::to_path_buf)
    }

    /// Copies the path of the active tab, or its name alone.
    pub(super) fn copy_active_file(&mut self, ctx: &egui::Context, name_only: bool) {
        match self.active_file() {
            Some(path) => self.copy_to_clipboard(ctx, if name_only { super::note_name(&path) } else { full(&path) }),
            None => self.status = Some(crate::tr!("save-first")),
        }
    }

    /// Takes these files along with the pointer, out of the window.
    pub(super) fn drag_out(&mut self, ctx: &egui::Context, paths: &[PathBuf]) {
        self.carry.wanted = paths.iter().map(|p| PathBuf::from(full(p))).collect();
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        ctx.request_repaint();
    }

    /// Starts the drag asked for in the last frame.
    #[cfg(target_os = "linux")]
    pub(super) fn carry_tick(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
        if !std::mem::replace(&mut self.carry.asked, true)
            && let Ok(RawDisplayHandle::Wayland(d)) = frame.display_handle().map(|h| h.as_raw())
        {
            // SAFETY: the display of this window, which outlives `on_exit`, where this is dropped.
            self.carry.out = unsafe { crate::dragout::DragOut::new(d.display.as_ptr()) };
            self.carry.able = self.carry.out.is_some();
        }
        if self.carry.wanted.is_empty() {
            return;
        }
        if let Some(out) = &self.carry.out
            && let Ok(RawWindowHandle::Wayland(w)) = frame.window_handle().map(|h| h.as_raw())
        {
            // SAFETY: the surface of this window, open while it draws.
            self.carry.release = unsafe { out.start(w.surface.as_ptr(), std::mem::take(&mut self.carry.wanted)) };
            ctx.request_repaint();
        }
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn carry_tick(&mut self, _: &egui::Context, _: &eframe::Frame) {}

    /// Tells egui that the button is up after a drag took the pointer away.
    pub(super) fn carry_release(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if std::mem::take(&mut self.carry.release) {
            let pos = ctx.input(|i| i.pointer.latest_pos()).unwrap_or_default();
            let up = egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE };
            input.events.extend([up, egui::Event::PointerGone]);
        }
    }

    /// Ends the thread of the drags while the window is still there.
    pub(super) fn carry_stop(&mut self) {
        self.carry = Carry::default();
    }
}

/// What a row or tab listens to: a drag too, where files can leave the window.
pub(super) fn sense(ui: &egui::Ui, able: bool) -> egui::Sense {
    // A finger that moves scrolls the list.
    if able && !ui.input(|i| i.any_touches()) { egui::Sense::click_and_drag() } else { egui::Sense::click() }
}

/// Whether the left button pulls this row or tab away. Holding it still for long is not enough.
pub(super) fn pulled(ui: &egui::Ui, resp: &egui::Response) -> bool {
    let far = |i: &egui::InputState| i.pointer.press_origin().zip(i.pointer.latest_pos()).is_some_and(|(from, to)| from.distance(to) > PULL);
    resp.dragged_by(egui::PointerButton::Primary) && ui.input(far)
}

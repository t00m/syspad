//! Drags files out of the window into other programs on Wayland, which the window library can't do.
//! It shares the connection of the window and reads its own events there, on its own thread.

use std::ffi::c_void;
use std::io::{PipeWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use rustix::event::{poll, PollFd, PollFlags};
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{
    wl_data_device::{self, WlDataDevice},
    wl_data_device_manager::{DndAction, WlDataDeviceManager},
    wl_data_offer::WlDataOffer,
    wl_data_source::{self, WlDataSource},
    wl_pointer::{self, ButtonState, WlPointer},
    wl_registry::{self, WlRegistry},
    wl_seat::{self, Capability, WlSeat},
    wl_surface::WlSurface,
};
use wayland_client::{event_created_child, Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum};

const URIS: &str = "text/uri-list";
const TEXTS: [&str; 3] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain"];
/// Code of the left button in the events of the pointer.
const LEFT: u32 = 0x110;

/// The files as a list of addresses, for file managers, browsers and mail programs.
fn uri_list(paths: &[PathBuf]) -> String {
    paths.iter().map(|p| format!("file://{}\r\n", encoded(p))).collect()
}

/// The path with every byte that is not plain in an address as `%XX`.
fn encoded(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"/-._~".contains(&b);
    path.as_os_str().as_bytes().iter().map(|&b| if plain(b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The paths as text, for programs that take no files.
fn text(paths: &[PathBuf]) -> String {
    paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")
}

/// What the thread of the events keeps.
#[derive(Default)]
struct State {
    pointer: Option<WlPointer>,
    /// Number of the press of the left button, while it is down. The compositor asks for it.
    press: Arc<Mutex<Option<u32>>>,
    /// The files of a drag while they are over this window.
    offer: Option<WlDataOffer>,
}

/// A drag under way: its files, and the device to let go when it ends.
struct Drag {
    paths: Vec<PathBuf>,
    device: WlDataDevice,
}

/// Starts drags on the Wayland connection of the window.
pub struct DragOut {
    connection: Connection,
    queue: QueueHandle<State>,
    manager: WlDataDeviceManager,
    seat: WlSeat,
    press: Arc<Mutex<Option<u32>>>,
    /// Closing it ends the thread.
    stop: Option<PipeWriter>,
    thread: Option<JoinHandle<()>>,
}

impl DragOut {
    /// None when the compositor can't drag files.
    ///
    /// # Safety
    /// `display` is the open `wl_display` of the window, and stays open until this is dropped.
    pub unsafe fn new(display: *mut c_void) -> Option<Self> {
        let connection = Connection::from_backend(unsafe { Backend::from_foreign_display(display.cast()) });
        let (globals, events) = registry_queue_init::<State>(&connection).ok()?;
        let queue = events.handle();
        let seat: WlSeat = globals.bind(&queue, 1..=5, ()).ok()?;
        // Version 3 has the copy action.
        let manager = globals.bind(&queue, 3..=3, ()).ok()?;
        let state = State::default();
        let press = state.press.clone();
        let (wake, stop) = std::io::pipe().ok()?;
        let thread = std::thread::Builder::new().name("drag-out".into()).spawn(move || listen(events, state, &wake)).ok()?;
        Some(Self { connection, queue, manager, seat, press, stop: Some(stop), thread: Some(thread) })
    }

    /// Starts to drag a copy of these files from the window. False if the left button is not down anymore.
    ///
    /// # Safety
    /// `surface` is the open `wl_surface` of the window.
    pub unsafe fn start(&self, surface: *mut c_void, paths: Vec<PathBuf>) -> bool {
        let Some(serial) = self.press.lock().ok().and_then(|mut p| p.take()) else { return false };
        let Ok(id) = (unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.cast()) }) else { return false };
        let Ok(surface) = WlSurface::from_id(&self.connection, id) else { return false };
        let device = self.manager.get_data_device(&self.seat, &self.queue, ());
        let source = self.manager.create_data_source(&self.queue, Drag { paths, device: device.clone() });
        source.offer(URIS.into());
        TEXTS.iter().for_each(|t| source.offer(t.to_string()));
        // Only a copy, so no file manager moves a note out of the notes folder.
        source.set_actions(DndAction::Copy);
        device.start_drag(Some(&source), &surface, None, serial);
        self.connection.flush().is_ok()
    }
}

impl Drop for DragOut {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Handles the events until the other end of `wake` closes or the connection ends.
fn listen(mut events: EventQueue<State>, mut state: State, wake: &std::io::PipeReader) {
    loop {
        if events.dispatch_pending(&mut state).is_err() || events.flush().is_err() {
            return;
        }
        // None: events came in meanwhile.
        let Some(reading) = events.prepare_read() else { continue };
        let fd = reading.connection_fd();
        let mut fds = [PollFd::new(&fd, PollFlags::IN), PollFd::new(wake, PollFlags::IN)];
        match poll(&mut fds, None) {
            Ok(_) => {}
            Err(rustix::io::Errno::INTR) => continue,
            Err(_) => return,
        }
        let (ready, stopped) = (!fds[0].revents().is_empty(), !fds[1].revents().is_empty());
        if stopped {
            return;
        }
        // The window may have read the events first; then there is nothing left to read here.
        if ready && let Err(wayland_client::backend::WaylandError::Protocol(_)) = reading.read() {
            return;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlSeat, ()> for State {
    fn event(state: &mut Self, seat: &WlSeat, event: wl_seat::Event, _: &(), _: &Connection, queue: &QueueHandle<Self>) {
        let wl_seat::Event::Capabilities { capabilities: WEnum::Value(has) } = event else { return };
        if !has.contains(Capability::Pointer) {
            if let Some(pointer) = state.pointer.take().filter(|p| p.version() >= 3) {
                pointer.release();
            }
        } else if state.pointer.is_none() {
            state.pointer = Some(seat.get_pointer(queue, ()));
        }
    }
}

impl Dispatch<WlPointer, ()> for State {
    fn event(state: &mut Self, _: &WlPointer, event: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let press = match event {
            wl_pointer::Event::Button { serial, button: LEFT, state: WEnum::Value(ButtonState::Pressed), .. } => Some(serial),
            wl_pointer::Event::Button { button: LEFT, .. } | wl_pointer::Event::Leave { .. } => None,
            _ => return,
        };
        if let Ok(mut p) = state.press.lock() {
            *p = press;
        }
    }
}

impl Dispatch<WlDataDeviceManager, ()> for State {
    fn event(_: &mut Self, _: &WlDataDeviceManager, _: <WlDataDeviceManager as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlDataDevice, ()> for State {
    fn event(state: &mut Self, _: &WlDataDevice, event: wl_data_device::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        // Nothing is taken in here; the clipboard has its own device.
        let done = match event {
            // Kept while the files are over this window: without its offer the compositor cancels the drag.
            wl_data_device::Event::Enter { id, .. } => std::mem::replace(&mut state.offer, id),
            wl_data_device::Event::Leave | wl_data_device::Event::Drop => state.offer.take(),
            wl_data_device::Event::Selection { id } => id,
            _ => None,
        };
        if let Some(offer) = done {
            offer.destroy();
        }
    }

    event_created_child!(State, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for State {
    fn event(_: &mut Self, _: &WlDataOffer, _: <WlDataOffer as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlDataSource, Drag> for State {
    fn event(_: &mut Self, source: &WlDataSource, event: wl_data_source::Event, drag: &Drag, _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_data_source::Event::Send { mime_type, fd } => {
                let data = if mime_type == URIS { uri_list(&drag.paths) } else { text(&drag.paths) };
                // On its own thread: a program that reads slowly must not hold up the events.
                std::thread::spawn(move || {
                    let _ = std::fs::File::from(fd).write_all(data.as_bytes());
                });
            }
            // Some compositors send both.
            wl_data_source::Event::DndFinished | wl_data_source::Event::Cancelled if source.is_alive() => {
                source.destroy();
                drag.device.release();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_offered_as_addresses_and_as_text() {
        let paths = [PathBuf::from("/notes/20261201_090000-db.md"), PathBuf::from("/my notes/100% añil#1.md")];
        assert_eq!(uri_list(&paths), "file:///notes/20261201_090000-db.md\r\nfile:///my%20notes/100%25%20a%C3%B1il%231.md\r\n");
        assert_eq!(text(&paths), "/notes/20261201_090000-db.md\n/my notes/100% añil#1.md");
    }
}

//! Open notes as tabs. Only the active tab can hold unsaved text: the user saves or discards it before another one takes over.

use std::io::ErrorKind;
use std::path::Path;

use eframe::egui;

use super::{now, picker_for, SyspadApp};
use crate::picker::PickerState;
use crate::session::{Action, Session};
use crate::store::NoteMeta;

const TAB_WIDTH: f32 = 150.0;
/// Width of the close icon at the right end of a tab.
const CLOSE_WIDTH: f32 = 16.0;
/// Title of a tab with no text yet.
pub(super) const BLANK: &str = "New note";

pub(super) struct Tab {
    pub id: u64,
    /// Id of the text box. A new one means a new undo history, cursor and scroll position.
    pub editor: u64,
    /// State of an inactive tab. The active tab lives in `SyspadApp`, so this is unused then.
    parked: Parked,
}

struct Parked {
    session: Session,
    picker: PickerState,
    preview: bool,
}

impl Tab {
    pub fn new(id: u64) -> Self {
        let parked = Parked { session: Session::new(now()), picker: PickerState::default(), preview: false };
        Self { id, editor: id, parked }
    }
}

fn holds(s: &Session, path: &Path) -> bool {
    s.meta.as_ref().is_some_and(|m| m.path == path)
}

impl SyspadApp {
    fn tab_session(&self, i: usize) -> &Session {
        if i == self.active { &self.session } else { &self.tabs[i].parked.session }
    }

    fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    pub(super) fn tab_index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    /// Notes open in tabs, and the one in the active tab.
    pub(super) fn open_notes(&self) -> super::sidebar::OpenNotes {
        let path = |i: usize| self.tab_session(i).meta.as_ref().map(|m| m.path.clone());
        super::sidebar::OpenNotes { paths: (0..self.tabs.len()).filter_map(path).collect(), active: path(self.active) }
    }

    /// Tab that shows the note at this path.
    pub(super) fn tab_of(&self, path: &Path) -> Option<usize> {
        (0..self.tabs.len()).find(|&i| holds(self.tab_session(i), path))
    }

    /// Exchanges the live state with the one parked in the active tab.
    fn swap_active(&mut self) {
        let p = &mut self.tabs[self.active].parked;
        std::mem::swap(&mut p.session, &mut self.session);
        std::mem::swap(&mut p.picker, &mut self.picker);
        std::mem::swap(&mut p.preview, &mut self.preview);
    }

    /// Drops what belongs to the text that was on screen.
    fn entered(&mut self) {
        self.save_failed = false;
        self.preview_menu = None;
        self.kept_cursor = None;
        self.press_selection = None;
        self.right_press_selection.clear();
        self.find.new_text();
        self.goto = None;
        self.focus_editor = true;
        self.show_active_tab = true;
    }

    /// Gives the active tab a new text box, so nothing of its old text can come back.
    fn renew_editor(&mut self) {
        let id = self.next_id();
        let old = std::mem::replace(&mut self.tabs[self.active].editor, id);
        self.dead_editors.push(old);
    }

    pub(super) fn activate(&mut self, i: usize) {
        if i != self.active {
            self.swap_active();
            self.active = i;
            self.swap_active();
        }
        self.entered();
        self.reload_active();
    }

    /// Loads the note again if another program changed it while it had no unsaved text.
    pub(super) fn reload_active(&mut self) {
        let Some(meta) = self.session.meta.clone().filter(|_| !self.session.is_dirty()) else { return };
        match self.store.load(&meta.path) {
            Ok(text) if text != self.session.text => self.show_note(meta, text),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {
                self.status = Some(format!("{} is gone. Ctrl+S writes it again", meta.path.display()));
            }
            Err(e) => self.status = Some(format!("Can't read {}: {e}", meta.path.display())),
        }
    }

    /// Puts a loaded note in the active tab.
    pub(super) fn show_note(&mut self, meta: NoteMeta, text: String) {
        self.picker = picker_for(&meta.project);
        self.session.open(meta, text);
        self.renew_editor();
        self.entered();
    }

    fn clear_active(&mut self) {
        self.session.reset(now());
        self.picker = PickerState::default();
        self.preview = false;
        self.renew_editor();
        self.entered();
    }

    pub(super) fn add_tab(&mut self) {
        self.swap_active();
        let id = self.next_id();
        self.tabs.push(Tab::new(id));
        self.active = self.tabs.len() - 1;
        self.clear_active();
    }

    /// Shows an empty note, in a tab that is still empty if there is one.
    pub(super) fn new_note(&mut self) {
        if !self.session.is_blank() {
            match (0..self.tabs.len()).find(|&i| self.tab_session(i).is_blank()) {
                Some(i) => self.activate(i),
                None => self.add_tab(),
            }
        }
        self.clear_active();
    }

    /// Shows a note in its tab. A note that is not open gets a new tab, or the active one if empty.
    pub(super) fn open_note(&mut self, meta: NoteMeta) {
        if let Some(i) = self.tab_of(&meta.path) {
            self.activate(i);
            return;
        }
        match self.store.load(&meta.path) {
            Ok(text) => {
                if !self.session.is_blank() {
                    // A new tab keeps showing the preview if that is how notes are being read.
                    let preview = self.preview;
                    self.add_tab();
                    self.preview = preview;
                }
                self.show_note(meta, text);
            }
            Err(e) => self.status = Some(format!("Can't open {}: {e}", meta.path.display())),
        }
    }

    /// Closes a tab without saving. The last one becomes an empty note.
    pub(super) fn close_tab(&mut self, i: usize) {
        if self.tabs.len() == 1 {
            self.clear_active();
            return;
        }
        let tab = self.tabs.remove(i);
        self.dead_editors.push(tab.editor);
        if i == self.active {
            self.active = i.min(self.tabs.len() - 1);
            self.swap_active();
            self.entered();
            self.reload_active();
        } else if i < self.active {
            self.active -= 1;
        }
    }

    /// Closes all tabs and leaves one empty note.
    pub(super) fn close_all_tabs(&mut self) {
        self.activate(0);
        self.dead_editors.extend(self.tabs.drain(1..).map(|t| t.editor));
        self.clear_active();
    }

    #[cfg(test)]
    pub(super) fn tab_titles(&self) -> Vec<String> {
        (0..self.tabs.len()).map(|i| title(self.tab_session(i))).collect()
    }

    /// Goes to the next or previous tab, around the ends.
    pub(super) fn step_tab(&mut self, dir: isize, ctx: &egui::Context) {
        let i = (self.active as isize + dir).rem_euclid(self.tabs.len() as isize) as usize;
        self.request(Action::Switch(self.tabs[i].id), ctx);
    }
}

fn title(s: &Session) -> String {
    let line = crate::store::title_in(&s.text);
    let line = line.trim_start_matches('#').trim();
    if line.is_empty() { BLANK.into() } else { line.into() }
}

/// New note icon, then one button per open note, each with a close icon. Middle click closes too.
pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let mut action = None;
    let scroll_to_active = std::mem::take(&mut app.show_active_tab);
    ui.horizontal(|ui| {
        if ui.button("➕").on_hover_text("New note (Ctrl+N)").clicked() {
            action = Some(Action::New);
        }
        egui::ScrollArea::horizontal().id_salt("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, tab) in app.tabs.iter().enumerate() {
                    let session = app.tab_session(i);
                    let name = session.meta.as_ref().and_then(|m| m.path.file_name());
                    let hint = name.map_or_else(|| "Not saved yet".into(), |n| n.to_string_lossy().into_owned());
                    ui.push_id(tab.id, |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        // The close icon goes in a slot at the right end of the tab, inside its highlight.
                        let slot = egui::IdSalt::new("close");
                        let size = egui::vec2(TAB_WIDTH, ui.spacing().interact_size.y);
                        let button = egui::Button::selectable(i == app.active, title(session))
                            .truncate()
                            .right_text(egui::Atom::custom(slot, egui::vec2(CLOSE_WIDTH, size.y)))
                            .min_size(size);
                        let tab_ui = |ui: &mut egui::Ui| {
                            ui.set_max_width(TAB_WIDTH);
                            button.atom_ui(ui)
                        };
                        let shown = ui.scope(tab_ui).inner;
                        let resp = shown.response.clone().on_hover_text(hint);
                        if resp.clicked() {
                            action = Some(Action::Switch(tab.id));
                        }
                        let icon = egui::Button::new(egui::RichText::new("×").size(18.0)).frame(false);
                        let place = shown.rect(slot).unwrap_or(resp.rect);
                        let close = ui.place(place, icon).on_hover_text("Close tab");
                        if i == app.active && scroll_to_active {
                            ui.scroll_to_rect(resp.rect.union(close.rect), None);
                        }
                        if close.clicked() || resp.middle_clicked() {
                            action = Some(Action::CloseTab(tab.id));
                        }
                    });
                }
            });
        });
    });
    if let Some(action) = action {
        let ctx = ui.ctx().clone();
        app.request(action, &ctx);
    }
}

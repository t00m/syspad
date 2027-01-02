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
pub(super) struct Tab {
    pub id: u64,
    /// Id of the text box. A new one means a new undo history, cursor and scroll position.
    pub editor: u64,
    /// Higher for a tab used later, for the list of open notes.
    pub used: u64,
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
        Self { id, editor: id, used: 0, parked }
    }
}

fn holds(s: &Session, path: &Path) -> bool {
    s.meta.as_ref().is_some_and(|m| m.path == path)
}

impl SyspadApp {
    pub(super) fn tab_session(&self, i: usize) -> &Session {
        if i == self.active { &self.session } else { &self.tabs[i].parked.session }
    }

    /// Points every tab that shows the note at `old` to its new file.
    pub(super) fn renamed_in_tabs(&mut self, old: &Path, new: &NoteMeta) {
        for i in 0..self.tabs.len() {
            let active = i == self.active;
            let (s, picker) = if active { (&mut self.session, &mut self.picker) } else { let p = &mut self.tabs[i].parked; (&mut p.session, &mut p.picker) };
            if holds(s, old) {
                s.timestamp = new.timestamp;
                // A new project by a rename is saved already.
                if s.meta.as_ref().is_some_and(|m| m.project != new.project) {
                    s.renamed_project(&new.project);
                    *picker = picker_for(&new.project);
                }
                s.meta = Some(new.clone());
            }
        }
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
        let targets = super::transfer::targets(self);
        super::sidebar::OpenNotes { paths: (0..self.tabs.len()).filter_map(path).collect(), active: path(self.active), targets, agent: self.desktop.agent.is_some(), drag: self.carry.able }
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
    pub(super) fn entered(&mut self) {
        self.save_failed = false;
        self.preview_menu = None;
        self.kept_cursor = None;
        self.press_selection = None;
        self.right_press_selection.clear();
        self.find.new_text();
        self.goto = None;
        self.meta_panel.leave();
        self.focus_editor = true;
        self.show_active_tab = true;
        let last = self.tabs.iter().map(|t| t.used).max().unwrap_or(0);
        self.tabs[self.active].used = last + 1;
    }

    /// Gives the active tab a new text box, so nothing of its old text can come back.
    pub(super) fn renew_editor(&mut self) {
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
        if let Some(path) = self.session.outside().map(Path::to_path_buf) {
            return self.reload_outside(path);
        }
        let Some(meta) = self.session.meta.clone().filter(|_| !self.session.is_dirty()) else { return };
        match self.store.load(&meta.path) {
            Ok(text) if text != self.session.text => self.show_note(meta, text),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {
                self.status = Some(crate::tr!("note-gone", path = meta.path.display().to_string()));
            }
            Err(e) => self.status = Some(crate::tr!("cant-read", path = meta.path.display().to_string(), error = e.to_string())),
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

    /// Shows an empty note in the editor, in a tab that is still empty if there is one.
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
        // Its row shows in the list, also when it was opened from elsewhere.
        self.sidebar.days.reveal(meta.timestamp.date());
        if let Some(i) = self.tab_of(&meta.path) {
            self.activate(i);
            return;
        }
        match self.store.load(&meta.path) {
            Ok(text) => {
                if !self.session.is_blank() {
                    self.add_tab();
                }
                // A note is opened to be read, unless there is nothing to read yet.
                self.preview = crate::markdown::has_body(&text);
                self.show_note(meta, text);
            }
            Err(e) => self.status = Some(crate::tr!("cant-open", path = meta.path.display().to_string(), error = e.to_string())),
        }
    }

    /// Opens each note in its tab, in this order, then shows the first one that opened.
    /// The notes that can't be read are named in the status bar.
    pub(super) fn open_notes_all(&mut self, notes: &[NoteMeta]) {
        let mut problems = Vec::new();
        let mut first = None;
        for meta in notes {
            self.status = None;
            self.open_note(meta.clone());
            match self.status.take() {
                Some(e) if self.tab_of(&meta.path).is_none() => problems.push(e),
                _ => first = first.or_else(|| self.tab_of(&meta.path)),
            }
        }
        if let Some(i) = first {
            self.activate(i);
        }
        self.status = (!problems.is_empty()).then(|| problems.join(". "));
    }

    /// Shows the first tab with text worth saving and holds `action` until the user answers.
    /// False when no tab has such text.
    pub(super) fn ask_next(&mut self, action: Action) -> bool {
        self.sync_project();
        let Some(i) = (0..self.tabs.len()).find(|&i| self.tab_session(i).needs_save()) else { return false };
        if i != self.active {
            self.activate(i);
        }
        self.session.pending = Some(action);
        true
    }

    /// Like `ask_next`, only for the tabs that show one of these notes.
    pub(super) fn ask_for(&mut self, paths: &[std::path::PathBuf], action: Action) -> bool {
        self.sync_project();
        let unsaved = |i: usize| paths.iter().any(|p| holds(self.tab_session(i), p)) && self.tab_session(i).needs_save();
        let Some(i) = (0..self.tabs.len()).find(|&i| unsaved(i)) else { return false };
        if i != self.active {
            self.activate(i);
        }
        self.session.pending = Some(action);
        true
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

    /// Like `ask_next`, only for the tabs with these ids.
    pub(super) fn ask_tabs(&mut self, ids: &[u64], action: Action) -> bool {
        self.sync_project();
        let Some(i) = (0..self.tabs.len()).find(|&i| ids.contains(&self.tabs[i].id) && self.tab_session(i).needs_save()) else { return false };
        if i != self.active {
            self.activate(i);
        }
        self.session.pending = Some(action);
        true
    }

    /// Closes the tabs with these ids without saving, from the right so the indexes stay valid.
    pub(super) fn close_tabs(&mut self, ids: &[u64]) {
        if self.tabs.iter().all(|t| ids.contains(&t.id)) {
            self.close_all_tabs();
            return;
        }
        for i in (0..self.tabs.len()).rev() {
            if ids.contains(&self.tabs[i].id) {
                self.close_tab(i);
            }
        }
    }

    /// Closes all tabs and leaves one empty note.
    pub(super) fn close_all_tabs(&mut self) {
        self.activate(0);
        self.dead_editors.extend(self.tabs.drain(1..).map(|t| t.editor));
        self.clear_active();
    }

    #[cfg(test)]
    pub(super) fn unsaved_tabs(&self) -> Vec<bool> {
        (0..self.tabs.len()).map(|i| self.tab_session(i).is_dirty()).collect()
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

/// Close all tabs, or those left or right of tab `i`. Returns the ids of the tabs to close.
fn close_menu(ui: &mut egui::Ui, ids: &[u64], i: usize) -> Option<Vec<u64>> {
    let entries = [
        (crate::tr!("tabs-close-all"), ids.to_vec()),
        (crate::tr!("tabs-close-left"), ids[..i].to_vec()),
        (crate::tr!("tabs-close-right"), ids[i + 1..].to_vec()),
    ];
    let mut picked = None;
    for (label, close) in entries {
        if ui.add_enabled(!close.is_empty(), egui::Button::new(label)).clicked() {
            picked = Some(close);
            ui.close();
        }
    }
    picked
}

pub(super) fn title(s: &Session) -> String {
    if let Some(name) = s.outside().and_then(Path::file_name) {
        return name.to_string_lossy().into_owned();
    }
    let line = crate::store::title_in(&s.text);
    let line = line.trim_start_matches('#').trim();
    if line.is_empty() { crate::tr!("tabs-new-note") } else { line.into() }
}

/// The title of a tab, after a dot if its note is not saved.
fn tab_text(ui: &egui::Ui, title: &str, unsaved: bool) -> egui::text::LayoutJob {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    if unsaved {
        let big = egui::FontId::new(font.size * 1.5, font.family.clone());
        let dot = egui::TextFormat { valign: egui::Align::Center, ..egui::TextFormat::simple(big, ui.visuals().hyperlink_color) };
        job.append("•", 0.0, dot);
    }
    let text = egui::TextFormat { valign: egui::Align::Center, ..egui::TextFormat::simple(font, egui::Color32::PLACEHOLDER) };
    job.append(title, if unsaved { 4.0 } else { 0.0 }, text);
    job
}

/// New note icon, then one button per open note, each with a close icon. Middle click closes too.
pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let mut action = None;
    let mut menu_action = None;
    let mut copy = None;
    let targets = super::transfer::targets(app);
    let all_ids: Vec<u64> = app.tabs.iter().map(|t| t.id).collect();
    let mut new = false;
    let scroll_to_active = std::mem::take(&mut app.show_active_tab);
    let count = all_ids.len();
    ui.horizontal_top(|ui| {
        // Blue like the active tab, and as high as a tab.
        let high = ui.spacing().interact_size.y + 2.0 * ui.spacing().button_padding.y;
        let fill = new_button_fill(ui.visuals());
        let plus = egui::Button::new(egui::RichText::new("➕").color(egui::Color32::WHITE)).fill(fill).min_size(egui::vec2(0.0, high));
        if ui.add(plus).on_hover_text(crate::tr!("tabs-new-hover")).clicked() {
            new = true;
        }
        // The list of open notes keeps its place at the right end, whatever the tabs scroll to.
        let list_id = egui::Id::unique("switcher-width");
        let list_width = if count > 1 { ui.data(|d| d.get_temp::<f32>(list_id)).unwrap_or(44.0) + ui.spacing().item_spacing.x } else { 0.0 };
        let bar = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), high));
        if count > 1 {
            let place = egui::Rect::from_min_max(egui::pos2(bar.right() - list_width, bar.top()), bar.right_bottom());
            let builder = egui::UiBuilder::new().max_rect(place).layout(egui::Layout::right_to_left(egui::Align::Min));
            let list = ui.new_child(builder);
            let resp = super::switcher::button(&mut { list }, count);
            ui.data_mut(|d| d.insert_temp(list_id, resp.rect.width()));
            app.switcher_at = Some(resp.rect.right_bottom() + egui::vec2(0.0, 4.0));
            if resp.clicked() {
                super::switcher::open(app);
            }
        }
        // The wheel moves the tabs sideways.
        ui.style_mut().always_scroll_the_only_direction = true;
        egui::ScrollArea::horizontal().id_salt("tabs").max_width(bar.width() - list_width).show(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, tab) in app.tabs.iter().enumerate() {
                    let session = app.tab_session(i);
                    let name = session.meta.as_ref().and_then(|m| m.path.file_name()).or(session.outside().map(Path::as_os_str));
                    let dirty = session.is_dirty();
                    let hint = match name {
                        None => crate::tr!("tabs-not-saved-yet"),
                        Some(n) if dirty => crate::tr!("tabs-not-saved", name = n.to_string_lossy().into_owned()),
                        Some(n) => n.to_string_lossy().into_owned(),
                    };
                    let file = session.meta.as_ref().map(|m| m.path.as_path()).or(session.outside());
                    ui.push_id(tab.id, |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        // The close icon goes in a slot at the right end of the tab, inside its highlight.
                        let slot = egui::IdSalt::new("close");
                        let size = egui::vec2(TAB_WIDTH, ui.spacing().interact_size.y);
                        let name = title(session);
                        let button = egui::Button::selectable(i == app.active, tab_text(ui, &name, dirty))
                            .frame_when_inactive(i == app.active)
                            .truncate()
                            .right_text(egui::Atom::custom(slot, egui::vec2(CLOSE_WIDTH, size.y)))
                            .sense(super::carry::sense(ui, file.is_some() && app.carry.able))
                            .min_size(size);
                        let tab_ui = |ui: &mut egui::Ui| {
                            ui.set_max_width(TAB_WIDTH);
                            button.atom_ui(ui)
                        };
                        let shown = ui.scope(tab_ui).inner;
                        // The title in full, then the file name.
                        let resp = shown.response.clone().on_hover_text(format!("{name}\n{hint}"));
                        // Its name is the title alone; the hover text says that it is not saved.
                        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, i == app.active, &name));
                        // Closing several tabs, then, for a saved note, the actions of its row in the Notes view.
                        resp.context_menu(|ui| {
                            if let Some(ids) = close_menu(ui, &all_ids, i) {
                                action = Some(Action::CloseTabs(ids));
                            }
                            if let Some(meta) = &session.meta {
                                ui.separator();
                                let marked = app.bookmarks.contains(&meta.path);
                                super::sidebar::note_menu(ui, meta, marked, &targets, false, app.desktop.agent.is_some(), &mut menu_action);
                            } else if let Some(path) = file {
                                // A file from outside the notes folder.
                                ui.separator();
                                let texts = [(crate::tr!("note-copy-path"), super::carry::full(path)), (crate::tr!("note-copy-name"), super::note_name(path))];
                                for (label, text) in texts {
                                    if ui.button(label).clicked() {
                                        copy = Some(text);
                                        ui.close();
                                    }
                                }
                            }
                        });
                        if super::carry::pulled(ui, &resp) {
                            menu_action = file.map(|f| super::sidebar::RowAction::Drag(vec![f.to_path_buf()]));
                        }
                        if resp.clicked() {
                            action = Some(Action::Switch(tab.id));
                        }
                        let icon = egui::Button::new(egui::RichText::new("×").size(18.0)).frame(false);
                        let place = shown.rect(slot).unwrap_or(resp.rect);
                        let close = ui.place(place, icon).on_hover_text(crate::tr!("tabs-close"));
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
    if let Some(text) = copy {
        app.copy_to_clipboard(&ui.ctx().clone(), text);
    }
    if new {
        app.ask_new_note(&ui.ctx().clone());
    }
    if let Some(action) = action {
        let ctx = ui.ctx().clone();
        app.request(action, &ctx);
    }
    if let Some(action) = menu_action {
        super::sidebar::run_row_action(app, action, &ui.ctx().clone());
    }
}

/// Fill of the new note button.
pub(super) fn new_button_fill(v: &egui::Visuals) -> egui::Color32 {
    v.selection.bg_fill
}

impl SyspadApp {
    /// Writes the window size, panel widths and the notes open in tabs, for the next run.
    pub(super) fn save_layout(&mut self) {
        // A layout that can't be written only costs the next run its sizes.
        let _ = self.write_layout();
    }

    /// Writes the window as it is now to `.syspad.layout` of the notes folder.
    pub(super) fn write_layout(&mut self) -> std::io::Result<()> {
        let mut tabs = Vec::new();
        let mut active = 0;
        for i in 0..self.tabs.len() {
            let name = self.tab_session(i).meta.as_ref().and_then(|m| m.path.file_name()).map(|n| n.to_string_lossy().into_owned());
            if let Some(name) = name {
                if i == self.active {
                    active = tabs.len();
                }
                tabs.push(name);
            }
        }
        self.layout.tabs = tabs;
        self.layout.active = active;
        self.layout.find_regex = self.find.regex;
        self.layout.search_regex = self.sidebar.regex;
        self.layout.browse_tree = self.sidebar.browse_tree;
        self.layout.search_tree = self.sidebar.search_tree;
        self.layout.save(self.store.dir())
    }

    /// Opens the notes that were open in tabs when syspad last closed, if they still exist, and sets the regex toggles and the layout of the notes as they were.
    pub(super) fn restore_tabs(&mut self) {
        self.find.regex = self.layout.find_regex;
        self.sidebar.regex = self.layout.search_regex;
        self.sidebar.browse_tree = self.layout.browse_tree;
        self.sidebar.search_tree = self.layout.search_tree;
        let names = std::mem::take(&mut self.layout.tabs);
        let mut opened = Vec::new();
        for (i, name) in names.iter().enumerate() {
            let path = self.store.dir().join(name);
            if let Some(meta) = self.notes.iter().find(|n| n.path == path).cloned() {
                self.open_note(meta);
                opened.push((i, self.active));
            }
        }
        let want = self.layout.active;
        if let Some(&(_, tab)) = opened.iter().find(|(i, _)| *i == want).or(opened.last()) {
            self.activate(tab);
        }
        self.layout.tabs = names;
    }
}

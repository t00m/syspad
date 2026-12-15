//! Command palette: every action by name, found by typing a few of its letters.

use eframe::egui;

use super::{editor, files, SyspadApp};
use crate::session::Action;

/// An action the palette can run. Each calls the same code as its menu item or key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Save,
    NewNote,
    CloseTab,
    NextTab,
    PreviousTab,
    Preview,
    FindInNote,
    SearchNotes,
    GoToProject,
    GoToLine,
    RunShell,
    Metadata,
    Outline,
    Copy,
    Paste,
    PasteAsCode,
    InsertTimestamp,
    InsertTimeline,
    RedactSecrets,
    SelectAll,
    Sort,
    Unique,
    Reverse,
    Trim,
    Duplicate,
    DeleteLines,
    MoveUp,
    MoveDown,
    BackUp,
    Restore,
    NotesFolder,
    ImportFiles,
    FileTypes,
    SyncWithGit,
    Settings,
    Help,
    About,
    Rescan,
}

use Command::*;

impl Command {
    pub(super) const ALL: [Command; 38] = [
        Save, NewNote, CloseTab, NextTab, PreviousTab, Preview, FindInNote, SearchNotes, GoToProject, GoToLine, RunShell,
        Metadata, Outline, Copy, Paste, PasteAsCode, InsertTimestamp, InsertTimeline, RedactSecrets, SelectAll, Sort, Unique,
        Reverse, Trim, Duplicate, DeleteLines, MoveUp, MoveDown, BackUp, Restore, NotesFolder, ImportFiles, FileTypes,
        SyncWithGit, Settings, Help, About, Rescan,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Save => "Save",
            NewNote => "New note",
            CloseTab => "Close tab",
            NextTab => "Next tab",
            PreviousTab => "Previous tab",
            Preview => "Preview",
            FindInNote => "Find in this note",
            SearchNotes => "Search notes",
            GoToProject => "Go to the project field",
            GoToLine => "Go to line",
            RunShell => "Run command…",
            Metadata => "Note's metadata",
            Outline => "Outline (TOC)",
            Copy => "Copy",
            Paste => "Paste",
            PasteAsCode => "Paste as code block",
            InsertTimestamp => "Insert timestamp",
            InsertTimeline => "Insert timeline line",
            RedactSecrets => "Redact secrets",
            SelectAll => "Select all",
            Sort => "Lines: Sort",
            Unique => "Lines: Unique",
            Reverse => "Lines: Reverse",
            Trim => "Lines: Trim trailing spaces",
            Duplicate => "Lines: Duplicate",
            DeleteLines => "Lines: Delete",
            MoveUp => "Lines: Move up",
            MoveDown => "Lines: Move down",
            BackUp => "Back up…",
            Restore => "Restore…",
            NotesFolder => "Notes folder…",
            ImportFiles => "Import files…",
            FileTypes => "Register or unregister file types",
            SyncWithGit => "Sync with git…",
            Settings => "Settings…",
            Help => "Help…",
            About => "About syspad…",
            Rescan => "Rescan the notes folder",
        }
    }

    pub(super) fn key(self) -> Option<&'static str> {
        Some(match self {
            Save => "Ctrl+S",
            NewNote => "Ctrl+N",
            CloseTab => "Ctrl+W",
            NextTab => "Ctrl+Tab",
            PreviousTab => "Ctrl+Shift+Tab",
            Preview => "Ctrl+P",
            FindInNote => "Ctrl+G",
            SearchNotes => "Ctrl+F",
            GoToProject => "Ctrl+L",
            GoToLine => "Ctrl+J",
            RunShell => "Ctrl+R",
            Metadata => "Ctrl+M",
            Copy => "Ctrl+C",
            Paste => "Ctrl+V",
            PasteAsCode => "Ctrl+Shift+V",
            InsertTimeline => "Ctrl+T",
            SelectAll => "Ctrl+A",
            Duplicate => "Ctrl+Shift+D",
            DeleteLines => "Ctrl+Shift+K",
            MoveUp => "Alt+Up",
            MoveDown => "Alt+Down",
            Help => "F1",
            Rescan => "F5",
            _ => return None,
        })
    }

    /// Commands this system has at all.
    fn exists(self, app: &SyspadApp) -> bool {
        self != FileTypes || app.file_types.is_some()
    }

    /// Whether the command can run now. Edits of the text need the editor, not the preview.
    fn enabled(self, app: &SyspadApp) -> bool {
        let edits = matches!(
            self,
            Paste | PasteAsCode | InsertTimestamp | InsertTimeline | RedactSecrets | SelectAll | Sort | Unique | Reverse | Trim
                | Duplicate | DeleteLines | MoveUp | MoveDown
        );
        !edits || !app.preview
    }

    fn run(self, app: &mut SyspadApp, ctx: &egui::Context) {
        use crate::edit::{self, Lines};
        match self {
            Save => app.save(),
            NewNote => app.request(Action::New, ctx),
            CloseTab => app.request(Action::CloseTab(app.tabs[app.active].id), ctx),
            NextTab => app.step_tab(1, ctx),
            PreviousTab => app.step_tab(-1, ctx),
            Preview => app.preview = !app.preview,
            FindInNote => app.open_find(),
            SearchNotes => {
                app.sidebar.tab = super::sidebar::Tab::Notes;
                app.sidebar.focus_search = true;
            }
            GoToProject => app.focus_picker = true,
            GoToLine => editor::open_go_to_line(app),
            RunShell => app.open_command(),
            Metadata => super::metadata::toggle(app),
            Outline => {
                app.settings.outline = !app.settings.outline;
                app.save_settings();
            }
            Copy => editor::copy(app, ctx),
            Paste => editor::paste(app, ctx),
            PasteAsCode => editor::paste_as_code(app, ctx),
            InsertTimestamp => editor::insert(app, ctx, &super::now().format(editor::STAMP_FORMAT).to_string()),
            InsertTimeline => editor::insert_timeline(app, ctx),
            RedactSecrets => editor::redact(app, ctx),
            SelectAll => editor::select_all(app, ctx),
            Sort | Unique | Reverse | Trim => {
                let op = match self {
                    Sort => Lines::Sort,
                    Unique => Lines::Unique,
                    Reverse => Lines::Reverse,
                    _ => Lines::Trim,
                };
                editor::line_edit(app, ctx, |t, s, e| Some(edit::lines(t, s, e, op)));
            }
            Duplicate => editor::line_edit(app, ctx, |t, s, e| Some(edit::duplicate(t, s, e))),
            DeleteLines => editor::line_edit(app, ctx, |t, s, e| Some(edit::delete(t, s, e))),
            MoveUp => editor::line_edit(app, ctx, |t, s, e| edit::move_lines(t, s, e, true)),
            MoveDown => editor::line_edit(app, ctx, |t, s, e| edit::move_lines(t, s, e, false)),
            BackUp => app.open_files(files::Kind::Backup),
            Restore => app.open_files(files::Kind::Restore),
            NotesFolder => app.open_files(files::Kind::Folder),
            ImportFiles => app.pick_import(String::new(), ctx),
            FileTypes => {
                if let Some(types) = &app.file_types {
                    let registered = (types.registered)();
                    app.file_types_result = Some((types.toggle)(!registered).unwrap_or_else(|e| e));
                }
            }
            SyncWithGit => app.open_sync_window(ctx),
            Settings => app.show_settings = true,
            Help => app.help.open = true,
            About => app.show_about = true,
            Rescan => app.rescan(),
        }
    }
}

/// The open palette: what is typed and which row is picked.
#[derive(Default)]
pub(super) struct Palette {
    query: String,
    highlight: usize,
}

pub(super) fn open(app: &mut SyspadApp) {
    app.palette = Some(Palette::default());
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(mut palette) = app.palette.take() else { return };
    let commands: Vec<Command> = Command::ALL.into_iter().filter(|c| c.exists(app)).collect();
    let enabled: Vec<bool> = commands.iter().map(|c| c.enabled(app)).collect();
    let order = crate::fuzzy::rank(&palette.query, &commands, |c| c.name().to_string());
    let (up, down, enter) = ctx.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
            i.key_pressed(egui::Key::Enter),
        )
    });
    let last = order.len().saturating_sub(1);
    palette.highlight = palette.highlight.min(last);
    if up {
        palette.highlight = palette.highlight.saturating_sub(1);
    }
    if down {
        palette.highlight = (palette.highlight + 1).min(last);
    }
    let mut chosen = None;
    let modal = egui::Modal::new(egui::Id::unique("palette")).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.strong("Command palette");
        let edit = egui::TextEdit::singleline(&mut palette.query).hint_text("Type a few letters of an action").desired_width(f32::INFINITY);
        let resp = ui.add(edit);
        resp.request_focus();
        if resp.changed() {
            palette.highlight = 0;
        }
        ui.separator();
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            if order.is_empty() {
                ui.weak("No matching action");
            }
            for (row, &i) in order.iter().enumerate() {
                let command = commands[i];
                ui.horizontal(|ui| {
                    let button = egui::Button::selectable(row == palette.highlight, command.name());
                    if ui.add_enabled(enabled[i], button).clicked() {
                        chosen = Some(command);
                    }
                    if let Some(key) = command.key() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.weak(key));
                    }
                });
            }
        });
    });
    if enter && let Some(&i) = order.get(palette.highlight) && enabled[i] {
        chosen = Some(commands[i]);
    }
    if let Some(command) = chosen {
        command.run(app, ctx);
    } else if !modal.should_close() {
        app.palette = Some(palette);
    }
}

//! Command palette and quick open: every action, or every note, found by typing a few of its letters.

use eframe::egui;

use super::{editor, files, SyspadApp};
use crate::session::Action;
use crate::store::NoteMeta;
use super::sidebar::{self, Tab};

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
    ReplaceInNote,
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
    LinkToNote,
    SelectAll,
    Sort,
    Unique,
    Reverse,
    Trim,
    Duplicate,
    DeleteLines,
    ChangeTimestamp,
    ExportHtml,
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
    QuickOpen,
    ViewNotes,
    ViewBookmarks,
    ViewTemplates,
    ViewAttachments,
    ViewImages,
    ViewTasks,
    /// A choice of the Markdown toolbar.
    Format(crate::format::Action),
}

use Command::*;

impl Command {
    pub(super) const ALL: [Command; 49] = [
        Save, NewNote, CloseTab, NextTab, PreviousTab, Preview, FindInNote, ReplaceInNote, SearchNotes, GoToProject, GoToLine, RunShell,
        Metadata, Outline, Copy, Paste, PasteAsCode, InsertTimestamp, InsertTimeline, RedactSecrets, LinkToNote, SelectAll, Sort, Unique,
        Reverse, Trim, Duplicate, DeleteLines, MoveUp, MoveDown, BackUp, Restore, NotesFolder, ImportFiles, FileTypes,
        SyncWithGit, Settings, Help, About, Rescan, QuickOpen, ViewNotes, ViewBookmarks, ViewTemplates, ViewAttachments, ViewImages, ViewTasks,
        ChangeTimestamp, ExportHtml,
    ];

    /// The fixed commands, then every choice of the Markdown toolbar.
    pub(super) fn all() -> Vec<Command> {
        Command::ALL.into_iter().chain(super::format::all().into_iter().map(Format)).collect()
    }

    pub(super) fn name(self) -> std::borrow::Cow<'static, str> {
        if let Format(action) = self {
            return format!("Format: {}", action.name()).into();
        }
        match self {
            Save => "Save",
            NewNote => "New note",
            ChangeTimestamp => "Change timestamp…",
            ExportHtml => "Export as HTML…",
            CloseTab => "Close tab",
            NextTab => "Next tab",
            PreviousTab => "Previous tab",
            Preview => "Preview",
            FindInNote => "Find in this note",
            ReplaceInNote => "Replace in this note",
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
            LinkToNote => "Link to note…",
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
            QuickOpen => "Quick open a note",
            ViewNotes => "View: Notes",
            ViewBookmarks => "View: Bookmarks",
            ViewTemplates => "View: Templates",
            ViewAttachments => "View: Attachments",
            ViewImages => "View: Images",
            ViewTasks => "View: Tasks",
            Format(_) => unreachable!("named above"),
        }
        .into()
    }

    pub(super) fn key(self) -> Option<&'static str> {
        if let Format(action) = self {
            return action.key();
        }
        Some(match self {
            Save => "Ctrl+S",
            NewNote => "Ctrl+N",
            CloseTab => "Ctrl+W",
            NextTab => "Ctrl+Tab",
            PreviousTab => "Ctrl+Shift+Tab",
            Preview => "Ctrl+P",
            FindInNote => "Ctrl+G",
            ReplaceInNote => "Ctrl+H",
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
            QuickOpen => "Ctrl+O",
            ViewNotes => "Ctrl+1",
            ViewBookmarks => "Ctrl+2",
            ViewTemplates => "Ctrl+3",
            ViewAttachments => "Ctrl+4",
            ViewImages => "Ctrl+5",
            ViewTasks => "Ctrl+6",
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
            Paste | PasteAsCode | InsertTimestamp | InsertTimeline | RedactSecrets | LinkToNote | SelectAll | Sort | Unique | Reverse | Trim
                | Duplicate | DeleteLines | MoveUp | MoveDown | Format(_)
        );
        !edits || !app.preview
    }

    fn run(self, app: &mut SyspadApp, ctx: &egui::Context) {
        use crate::edit::{self, Lines};
        match self {
            Save => app.save(),
            NewNote => app.ask_new_note(ctx),
            ChangeTimestamp => match app.session.meta.clone() {
                Some(meta) => app.request(Action::Retime(meta), ctx),
                None => app.status = Some("Save the note first".into()),
            },
            ExportHtml => match app.session.meta.clone() {
                // The saved text is exported, as with Export…
                Some(meta) => app.open_export_html(meta.path),
                None => app.status = Some("Save the note first".into()),
            },
            CloseTab => app.request(Action::CloseTab(app.tabs[app.active].id), ctx),
            NextTab => app.step_tab(1, ctx),
            PreviousTab => app.step_tab(-1, ctx),
            Preview => app.preview = !app.preview,
            FindInNote => app.open_find(),
            ReplaceInNote => app.open_replace(),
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
            LinkToNote => open_link_picker(app),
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
            QuickOpen => open_notes(app),
            ViewNotes => sidebar::show_view(app, Tab::Notes),
            ViewBookmarks => sidebar::show_view(app, Tab::Bookmarks),
            ViewTemplates => sidebar::show_view(app, Tab::Templates),
            ViewAttachments => sidebar::show_view(app, Tab::Attachments),
            ViewImages => sidebar::show_view(app, Tab::Images),
            ViewTasks => sidebar::show_view(app, Tab::Tasks),
            Format(action) => super::format::choose(app, ctx, action),
        }
    }
}

/// The open palette: what is typed, which row is picked, and the notes in quick open.
#[derive(Default)]
pub(super) struct Palette {
    query: String,
    highlight: usize,
    /// None lists the commands; Some lists these notes, last changed first.
    notes: Option<Vec<NoteMeta>>,
    /// The picked note gets a link at the cursor, instead of being opened.
    link: bool,
}

pub(super) fn open(app: &mut SyspadApp) {
    app.palette = Some(Palette::default());
}

/// Quick open: the notes of the folder, last changed first.
pub(super) fn open_notes(app: &mut SyspadApp) {
    let changed = |m: &NoteMeta| std::fs::metadata(&m.path).and_then(|d| d.modified()).ok();
    let mut notes: Vec<_> = app.notes.iter().map(|m| (changed(m), m.clone())).collect();
    notes.sort_by_key(|(time, _)| std::cmp::Reverse(*time));
    app.palette = Some(Palette { notes: Some(notes.into_iter().map(|(_, m)| m).collect()), ..Default::default() });
}

/// Lists the other notes; the one picked gets a link at the cursor of the editor.
pub(super) fn open_link_picker(app: &mut SyspadApp) {
    open_notes(app);
    let open = app.session.meta.as_ref().map(|m| m.path.clone());
    if let Some(p) = &mut app.palette {
        p.link = true;
        p.notes.get_or_insert_default().retain(|m| Some(&m.path) != open.as_ref());
    }
}

/// How a note shows in quick open: its title, or file name, and its project.
fn note_label(meta: &NoteMeta) -> String {
    let title = if meta.title.trim().is_empty() {
        meta.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    } else {
        meta.title.clone()
    };
    format!("{title} · {}", meta.project)
}

/// A row of the list: its name, its key, and whether it can be picked now.
struct Row {
    label: String,
    key: Option<&'static str>,
    enabled: bool,
}

/// Repositories the note in the active tab can move to; none for a note never saved.
fn palette_moves(app: &SyspadApp) -> Vec<(usize, String)> {
    if app.session.meta.is_none() { Vec::new() } else { super::transfer::targets(app) }
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(mut palette) = app.palette.take() else { return };
    let commands: Vec<Command> = Command::all().into_iter().filter(|c| c.exists(app)).collect();
    let rows: Vec<Row> = match &palette.notes {
        Some(notes) => notes.iter().map(|m| Row { label: note_label(m), key: None, enabled: true }).collect(),
        None => {
            let actions = commands.iter().map(|c| Row { label: c.name().to_string(), key: c.key(), enabled: c.enabled(app) });
            // Then the repositories, after the commands so their indexes stay apart.
            let repos = app.repos.iter().enumerate().map(|(i, r)| Row {
                label: format!("Repository: {}", r.name),
                key: None,
                enabled: app.can_switch_to(i),
            });
            // Then the moves of the open note, after the repositories.
            let moves = palette_moves(app).into_iter().map(|(_, name)| Row { label: format!("Move to repository: {name}"), key: None, enabled: true });
            actions.chain(repos).chain(moves).collect()
        }
    };
    let (title, hint, empty) = match palette.notes {
        Some(_) if palette.link => ("Link to note", "Type a few letters of a title or project", "No matching note"),
        Some(_) => ("Quick open", "Type a few letters of a title or project", "No matching note"),
        None => ("Command palette", "Type a few letters of an action", "No matching action"),
    };
    let order = crate::fuzzy::rank(&palette.query, &rows, |r| r.label.clone());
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
        ui.strong(title);
        let edit = egui::TextEdit::singleline(&mut palette.query).hint_text(hint).desired_width(f32::INFINITY);
        let resp = ui.add(edit);
        resp.request_focus();
        if resp.changed() {
            palette.highlight = 0;
        }
        ui.separator();
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            if order.is_empty() {
                ui.weak(empty);
            }
            for (n, &i) in order.iter().enumerate() {
                let row = &rows[i];
                ui.horizontal(|ui| {
                    let button = egui::Button::selectable(n == palette.highlight, &row.label).truncate();
                    if ui.add_enabled(row.enabled, button).clicked() {
                        chosen = Some(i);
                    }
                    if let Some(key) = row.key {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.weak(key));
                    }
                });
            }
        });
    });
    if enter && let Some(&i) = order.get(palette.highlight) && rows[i].enabled {
        chosen = Some(i);
    }
    match (chosen, palette.notes.take()) {
        (Some(i), Some(notes)) if palette.link => {
            let meta = &notes[i];
            let name = meta.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            // A selection becomes the text of the link.
            let selected = editor::selection_text(app, ctx);
            let title = if selected.trim().is_empty() || selected.contains('\n') { meta.title.clone() } else { selected };
            editor::insert(app, ctx, &crate::links::link(&title, &name));
        }
        (Some(i), Some(mut notes)) => {
            let meta = notes.swap_remove(i);
            app.request(Action::Open { meta, edit: false, query: String::new() }, ctx);
        }
        (Some(i), None) if i < commands.len() => commands[i].run(app, ctx),
        (Some(i), None) if i < commands.len() + app.repos.len() => app.switch_repo(i - commands.len(), ctx),
        (Some(i), None) => {
            let target = palette_moves(app).get(i - commands.len() - app.repos.len()).map(|(r, _)| *r);
            if let (Some(r), Some(meta)) = (target, app.session.meta.clone()) {
                app.request(Action::MoveTo(vec![meta], r), ctx);
            }
        }
        (None, notes) if !modal.should_close() => {
            palette.notes = notes;
            app.palette = Some(palette);
        }
        _ => {}
    }
}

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
    CloseAllTabs,
    NextTab,
    PreviousTab,
    OpenNotes,
    CopyPath,
    CopyName,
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
    Ai,
    SendToAi,
    Proposals,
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
    ViewSearches,
    StartChange,
    /// Something to ask the AI.
    Ask(crate::asks::Task),
    /// A choice of the Markdown toolbar.
    Format(crate::format::Action),
}

use Command::*;

impl Command {
    pub(super) const ALL: [Command; 58] = [
        Save, NewNote, CloseTab, CloseAllTabs, NextTab, PreviousTab, OpenNotes, Preview, FindInNote, ReplaceInNote, SearchNotes, GoToProject, GoToLine, RunShell,
        Metadata, Outline, Copy, CopyPath, CopyName, Paste, PasteAsCode, InsertTimestamp, InsertTimeline, RedactSecrets, LinkToNote, SelectAll, Sort, Unique,
        Reverse, Trim, Duplicate, DeleteLines, MoveUp, MoveDown, BackUp, Restore, NotesFolder, ImportFiles, FileTypes,
        SyncWithGit, Settings, Ai, SendToAi, Proposals, Help, About, Rescan, QuickOpen, ViewNotes, ViewBookmarks, ViewTemplates, ViewAttachments, ViewImages, ViewTasks, ViewSearches,
        ChangeTimestamp, ExportHtml, StartChange,
    ];

    /// The fixed commands, then every choice of the Markdown toolbar.
    pub(super) fn all() -> Vec<Command> {
        Command::ALL.into_iter().chain(crate::asks::Task::ALL.into_iter().map(Ask)).chain(super::format::all().into_iter().map(Format)).collect()
    }

    /// The name in the window's language. The palette finds a command by the words of this name.
    pub(super) fn name(self) -> String {
        let lines = |id: &str| crate::tr!("palette-lines", name = crate::i18n::with(|loader| loader.get(id)));
        let view = |tab: Tab| crate::tr!("palette-view", name = sidebar::view_label(tab));
        match self {
            Ask(task) => crate::tr!("palette-ask", name = super::agent::task_name(task)),
            Format(action) => crate::tr!("palette-format", name = super::format::label(action)),
            Save => crate::tr!("palette-save"),
            NewNote => crate::tr!("palette-new-note"),
            ChangeTimestamp => crate::tr!("palette-retime"),
            ExportHtml => crate::tr!("palette-export-html"),
            CloseTab => crate::tr!("palette-close-tab"),
            CloseAllTabs => crate::tr!("tabs-close-all"),
            NextTab => crate::tr!("palette-next-tab"),
            PreviousTab => crate::tr!("palette-previous-tab"),
            OpenNotes => crate::tr!("palette-open-notes"),
            CopyPath => crate::tr!("note-copy-path"),
            CopyName => crate::tr!("note-copy-name"),
            Preview => crate::tr!("palette-preview"),
            FindInNote => crate::tr!("palette-find"),
            ReplaceInNote => crate::tr!("palette-replace"),
            SearchNotes => crate::tr!("palette-search"),
            GoToProject => crate::tr!("palette-project"),
            GoToLine => crate::tr!("palette-goto-line"),
            RunShell => crate::tr!("palette-run"),
            Metadata => crate::tr!("palette-metadata"),
            Outline => crate::tr!("palette-outline"),
            Copy => crate::tr!("palette-copy"),
            Paste => crate::tr!("palette-paste"),
            PasteAsCode => crate::tr!("palette-paste-code"),
            InsertTimestamp => crate::tr!("palette-timestamp"),
            InsertTimeline => crate::tr!("palette-timeline"),
            RedactSecrets => crate::tr!("palette-redact"),
            LinkToNote => crate::tr!("palette-link"),
            SelectAll => crate::tr!("palette-select-all"),
            Sort => lines("editor-sort"),
            Unique => lines("editor-unique"),
            Reverse => lines("editor-reverse"),
            Trim => lines("editor-trim"),
            Duplicate => lines("editor-duplicate"),
            DeleteLines => lines("editor-delete"),
            MoveUp => lines("editor-move-up"),
            MoveDown => lines("editor-move-down"),
            BackUp => crate::tr!("palette-back-up"),
            Restore => crate::tr!("palette-restore"),
            NotesFolder => crate::tr!("palette-folder"),
            ImportFiles => crate::tr!("palette-import"),
            FileTypes => crate::tr!("palette-file-types"),
            SyncWithGit => crate::tr!("palette-sync"),
            Settings => crate::tr!("palette-settings"),
            Ai => crate::tr!("ai-title"),
            SendToAi => crate::tr!("note-agent"),
            Proposals => crate::tr!("proposals-title"),
            Help => crate::tr!("palette-help"),
            About => crate::tr!("palette-about"),
            Rescan => crate::tr!("palette-rescan"),
            QuickOpen => crate::tr!("palette-quick-open"),
            ViewNotes => view(Tab::Notes),
            ViewBookmarks => view(Tab::Bookmarks),
            ViewTemplates => view(Tab::Templates),
            ViewAttachments => view(Tab::Attachments),
            ViewImages => view(Tab::Images),
            ViewTasks => view(Tab::Tasks),
            ViewSearches => view(Tab::Searches),
            StartChange => crate::tr!("palette-start-change"),
        }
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
            OpenNotes => "Ctrl+E",
            CopyPath => "Ctrl+Shift+C",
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
            ViewSearches => "Ctrl+7",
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
        if let Ask(task) = self {
            return app.has_agent() && task.fits(&app.session.text);
        }
        if self == StartChange {
            return crate::runbook::is_procedure(&app.session.text);
        }
        !edits || !app.preview
    }

    fn run(self, app: &mut SyspadApp, ctx: &egui::Context) {
        use crate::edit::{self, Lines};
        match self {
            Save => app.save(),
            NewNote => app.ask_new_note(ctx),
            ChangeTimestamp => match app.session.meta.clone() {
                Some(meta) => app.request(Action::Retime(meta), ctx),
                None => app.status = Some(crate::tr!("save-first")),
            },
            ExportHtml => match app.session.meta.clone() {
                // The saved text is exported, as with Export…
                Some(meta) => app.open_export_html(meta.path),
                None => app.status = Some(crate::tr!("save-first")),
            },
            CloseTab => app.request(Action::CloseTab(app.tabs[app.active].id), ctx),
            CloseAllTabs => app.request(Action::CloseTabs(app.tabs.iter().map(|t| t.id).collect()), ctx),
            NextTab => app.step_tab(1, ctx),
            PreviousTab => app.step_tab(-1, ctx),
            OpenNotes => super::switcher::open(app),
            CopyPath => app.copy_active_file(ctx, false),
            CopyName => app.copy_active_file(ctx, true),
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
            Ai => super::ai::open(app),
            Proposals => super::proposals::open(app),
            SendToAi => {
                if let Some(meta) = app.session.meta.clone() {
                    app.open_agent(&[meta]);
                }
            }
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
            ViewSearches => sidebar::show_view(app, Tab::Searches),
            StartChange => app.start_change(),
            Ask(task) => app.ask_ai(task, ctx),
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
            let actions = commands.iter().map(|c| Row { label: c.name(), key: c.key(), enabled: c.enabled(app) });
            // Then the repositories, after the commands so their indexes stay apart.
            let repos = app.repos.iter().enumerate().map(|(i, r)| Row {
                label: crate::tr!("palette-repository", name = r.name.clone()),
                key: None,
                enabled: app.can_switch_to(i),
            });
            // Then the moves of the open note, after the repositories.
            let moves = palette_moves(app).into_iter().map(|(_, name)| Row { label: crate::tr!("palette-move", name = name), key: None, enabled: true });
            actions.chain(repos).chain(moves).collect()
        }
    };
    let (title, hint, empty) = match palette.notes {
        Some(_) if palette.link => (crate::tr!("palette-link-title"), crate::tr!("palette-note-hint"), crate::tr!("palette-no-note")),
        Some(_) => (crate::tr!("palette-quick-title"), crate::tr!("palette-note-hint"), crate::tr!("palette-no-note")),
        None => (crate::tr!("palette-title"), crate::tr!("palette-hint"), crate::tr!("palette-empty")),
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

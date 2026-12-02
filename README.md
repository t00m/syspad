# syspad

A Markdown notepad for system administrators. It is built to take notes fast: numbers, commands, long texts and source code.

syspad is one portable file. There is nothing to install on Windows or Linux.

## Run it

Download the binary for your system from the [Releases](https://github.com/t00m/syspad/releases) page.

- Windows: copy `syspad-windows-x86_64.exe` to any folder and run it.
- Linux: copy `syspad-linux-x86_64` to any folder, `chmod +x syspad-linux-x86_64`, and run it. It needs glibc 2.28 or newer.

## Where notes live

Notes are saved in a `notes` folder next to the program. Copy the folder and you keep your notes. They are plain `.md` files, readable with any editor.

Each note is named `{timestamp}-{project}.md`, for example `20261201_193400-infra-backup.md`. Files that use `_` after the timestamp, such as `20261201_191608_project_setup.md`, are notes too: the text after the separator is the project. syspad reads the project only from the filename, never from the file content.

- The timestamp is set when you create the note and never changes.
- Pick a project from the list, which filters as you type. A name that matches no project creates a new one.
- With no project, the note goes under `unknown`.
- Project names are lowercased, spaces become `-`, and characters Windows forbids are removed.
- New notes use `-`. A note keeps its own separator when you save it.

## Saving

syspad saves by itself:

- Two seconds after you stop typing, and at least every ten seconds while you type.
- As soon as you choose another project. The file is renamed. A half-typed project name is not used until you press Enter, pick one from the list or leave the box.
- Before you open another note, start a new one or close the window.

Ctrl+S saves at once. An empty note is never saved: if you delete all the text of a note, its file keeps the last text until you type again.

If another program changed the file of the open note, syspad does not overwrite it. It asks whether to keep both, keep your text or load the file. If a save fails, your text stays in the editor and syspad tries again every five seconds.

## Browse

The left panel has two views.

**Notes** lists every note, newest first. Narrow it down with:

- **Search**: words or a phrase. Ctrl+F jumps here and selects the old search.
  - Case and accents don't matter: `cafe` finds `Café`. Ligatures and full-width letters match their plain forms, `ss` finds `ß`, and Greek final `ς` matches `σ`.
  - Several words find notes that contain all of them, anywhere. Put a phrase in quotes to match it exactly: `"disk full"`.
  - The note text, its project and its filename are searched. Each result shows the first line that matches.
- **Project**: all, or one project. The list shows how many notes each project has.
- **Period**: All, Year, Month, Week (Monday to Sunday) or Day. Use `<` and `>` to step to the previous or next period. For Month, Week and Day a calendar shows; days with notes are underlined, and a click shows that day (or its week, in week view).

**Bookmarks** lists the notes you bookmarked, newest first.

Each row shows the time, the project in blue, then the title. Click a row to open the note in a tab. Change its project to rename the file.

- ➕ starts a new note.
- ☆ bookmarks a note; ★ removes the bookmark. Bookmarks are kept in `notes/.bookmarks`.
- ✏ opens a note for editing and leaves the preview.
- 🗑 moves a note to `notes/.trash` after you confirm. Restore it with your file manager.

The left panel takes at most a third of the window.

## Tabs

Each note you open gets its own tab above the editor. A note is open only once: click its row again to go to its tab.

- Every tab keeps its own undo history and its own preview setting.
- Close a tab with ×, a middle click or Ctrl+W. The note is saved first.
- ➕ and Ctrl+N use a tab that is still empty, if there is one.
- When you go to a tab whose file was changed by another program, syspad loads the new text.
- Tabs are not remembered: syspad always starts with one empty note.

## Editor top bar

- **Project**, **Save** and **Preview**.
- **Copy** copies the selected text, or the whole note when nothing is selected. In the preview it copies the whole note as Markdown.
- **Paste** pastes the clipboard at the cursor.
- **A-** and **A+** make the editor and preview text smaller or larger.
- The font list picks any font installed on your computer for the editor and preview. **Default font** goes back to the built-in fonts.
- **?** shows what syspad is, where to get it, who makes it and its license.

Text size and font are saved in `notes/.syspad.conf` and used the next time syspad starts.

Right click in the editor for Copy, Paste and Select all. Right click in the preview for Copy selection and Copy note.

## Preview

Ctrl+P shows the note as Markdown. Text you copy from the preview goes to the clipboard as Markdown source, so links and formatting are kept:

- Plain words inside one paragraph are copied as they are.
- Otherwise, every block your selection touches is copied whole, from its source.

## Shortcuts

| Key | Action |
|---|---|
| Ctrl+N | New note |
| Ctrl+W | Close the tab |
| Ctrl+Tab, Ctrl+PageDown | Next tab |
| Ctrl+Shift+Tab, Ctrl+PageUp | Previous tab |
| Ctrl+S | Save now |
| Ctrl+P | Toggle Markdown preview |
| Ctrl+L | Go to the project picker |
| Ctrl+F | Search notes, with the old query selected |
| F5 | Rescan the notes folder |

## Build from source

You need Rust (https://rustup.rs). For the Windows build from Linux you also need the MinGW cross compiler (`mingw64-gcc` on Fedora) and the target `rustup target add x86_64-pc-windows-gnu`.

```bash
cargo test
./build.sh   # writes dist/syspad and dist/syspad.exe
```

## Releases

Pushing a tag such as `v0.1.0` runs `.github/workflows/release.yml`. It tests, builds both binaries and attaches them to a new GitHub release.

## License

GPL-3.0. See `LICENSE`.

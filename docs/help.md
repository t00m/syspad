# syspad help

syspad is a Markdown editor for system administrators. It is made to write notes fast: numbers, commands, long text and code. Each note is a plain `.md` file in the notes folder, so any editor can read it.

Open this help with **☰ > Help…** or F1.

## Quick start

1. Type in the editor. The note is new until you save it.
2. Pick a project in the **Project** field above the editor, or leave it empty for `unknown`.
3. Press Ctrl+S to save. The note shows up in the list on the left.
4. Click a note in the list to open it in a tab.

## Notes and projects

Each note is a file named `{timestamp}-{project}.md`, for example `20261201_193400-infra-backup.md`.

- The timestamp is set when you create the note. It changes only when you use **Change timestamp…** in the note's menu.
- The project comes from the filename only, never from the text.
- The **Project** field filters the known projects as you type. A name that matches none creates a new project. An orange outline shows that the note has text but no project: it would be saved under `unknown`.
- Project names are lowercased, spaces become `-`, and characters Windows forbids are removed.
- Choosing another project renames the file when you save.

## Saving

syspad saves a note only when you ask: Ctrl+S or **Save**.

- **Save** is filled, and the status bar shows **Not saved**, while the note has unsaved changes.
- Opening another note, starting a new one or going to another tab never asks: the unsaved note stays in its tab, with a dot before its title.
- Closing a tab with unsaved changes asks whether to save, discard or stay. A tab you don't see is shown first.
- Closing syspad or choosing another notes folder asks the same, for each tab with unsaved changes in turn. **Cancel** stops there.
- An empty note is never saved.
- If another program changed the file of the open note, syspad asks whether to keep both, keep your text or load the file. It never overwrites the other change silently.
- If a save fails, your text stays in the editor and the status bar shows why.

### Drafts

While a tab has unsaved changes, syspad keeps a copy of its text as a draft every 30 seconds, one draft per tab. Drafts never go into the notes folder or git: they live in a `drafts` folder next to the default `notes` folder, which only you can read. A save, a discard or closing the tab deletes the draft.

If syspad stops before you save, for example after a crash or a power cut, the next start shows **Unsaved text found**:

- **Restore** opens the text as an unsaved note, in its note if the file still exists, else as a new note in the same project. Check it, then Ctrl+S saves it. The other drafts stay in the list, so you can restore them too.
- **Discard** deletes one draft, **Discard all** deletes them all.
- **Later** keeps them for the next start.

Drafts are plain text and keep secrets as they are typed.

## Tabs

Each note you open gets its own tab above the editor.

- A note opens only once: clicking its row again goes to its tab.
- The blue ➕ left of the tabs and Ctrl+N start a new note. First they ask for a template: see [Templates](#templates).
- Close a tab with its ×, a middle click or Ctrl+W.
- Right-click a tab for **Close all tabs**, **Close tabs to the left** and **Close tabs to the right**. Each tab with unsaved text is asked about first, and Cancel closes none of them. The command palette has **Close all tabs** too.
- A right click on the tab of a saved note opens its note menu, with **Show in Notes**.
- Ctrl+Tab and Ctrl+Shift+Tab go to the next and previous tab. The mouse wheel over the tabs moves them sideways.
- With two or more tabs, the button with their number at the right end, or Ctrl+E, lists the open notes with their whole titles, the last used first. Type a few letters of a title or a project, or use Up and Down, and press Enter. Ctrl+E and Enter alone go back to the note you used before this one. A × or a middle click closes a note, and Ctrl+W closes the picked one; the list stays open for the next.
- A note you open shows in the preview, unless it has nothing after its metadata. New notes, notes from a template and duplicates open in the editor.
- Every tab keeps its own undo history and preview setting.
- The tab of a note with unsaved changes has a dot before its title. Hover a tab to see its whole title, the file name and `not saved`.
- syspad remembers the notes open in tabs, the window size, the widths of the side panels and whether the notes show as a tree or a list, and restores them at the next start. They are kept for this computer in `.syspad.layout` in the notes folder. A new note that was never saved is not remembered.

## Editor top bar

Each button shows an icon and its name; hover it to see its shortcut. In a narrow window only the icons stay. The box at the left is the project of the note; empty means `unknown`.

| Button | Does |
|---|---|
| Save | Save (Ctrl+S) |
| Preview | Preview the Markdown (Ctrl+P); pressed while on |
| Find | Find in this note (Ctrl+G) |
| Run | Run a command and insert its output (Ctrl+R) |
| Ask AI | Ask an AI about this note, or let it write a draft; shown when an AI is chosen or an agent is installed |
| Metadata | The Note's metadata editor (Ctrl+M) |
| Outline | Show or hide the headings of the note at the right; a note with fewer than two headings shows none |
| Aa | Text size, theme and font |

Copy and Paste are in the right-click menu of the editor, on Ctrl+C and Ctrl+V, and in the command palette.

Right click in the editor for Copy, Paste, Paste as code block, Lines, Insert timestamp, Insert timeline line, Run command…, Redact secrets and Select all.

## Formatting toolbar

In the editor, a row of icons under the top bar writes Markdown for you. Hover an icon to see its name. The row hides in the preview, and wraps in a narrow window.

- **Bold**, **Italic**, **Strikethrough** and **Inline code** put `**`, `*`, `~~` or a backtick around the selection, or around the cursor when nothing is selected. Click again on marked text to take the marks away. A selection over several lines gets marks on each line.
- **Heading** lists **Normal text** and **Heading 1** to **Heading 5**. It sets the level of the selected lines; the level a line already has, or **Normal text**, takes it away.
- **Bullet list**, **Numbered list**, **Task list** and **Quote** put `- `, `1. `, `- [ ] ` or `> ` in front of the selected lines, in place of another list mark. Click again to take it away.
- **Code block** lists **Plain** and languages such as `bash`, `sql`, `python` or `yaml`, and puts the selected lines in a code block for that language.
- **Table** asks **Horizontal** (headers in the first row) or **Vertical** (headers in the first column), and the number of columns and rows: 3 and 2 at first, at most 20 and 100. Enter inserts it, Esc closes the window.
- **Link** makes the selection the text of a link and selects `url`, ready to type over.
- **Horizontal rule** adds a `---` line.
- **Admonition** lists the KB4IT boxes: note, info, tip, success, question, warning, failure, danger, bug, example, quote and important.

| Key | Does |
|---|---|
| Ctrl+B | Bold |
| Ctrl+I | Italic |
| Ctrl+K | Link |

Every choice is also in the command palette, as `Format: <name>`, such as `Format: Code block bash`.

An admonition is a KB4IT box: a `!!!` line with the type and a title in quotes, then its text indented by four spaces:

```
!!! note "Backups"
    Run the backup before the upgrade.
```

Without a title, the type is the title. With `""`, the box has none. The preview draws it as a tinted box with a bar on the left and the title in capitals, in the colours of the KB4IT techdoc theme: note blue, tip green, warning orange, important red, and grey for the other types.

## Editing

- **Highlighting**: the editor colours the Markdown as you type. Headings and `**strong**` text use the strong text colour of the theme, links and URLs the link colour, and the metadata block and `[REDACTED]` marks a faded colour. Code blocks and `inline code` get a tinted background. Every character stays as you typed it. A note longer than 200,000 characters is shown without colours, to keep typing smooth.
- **Folded metadata**: the metadata block at the start of a note is folded to one row, such as `11 lines of metadata`, so the editor starts with your text. Click the row to show or hide the block. It also opens when the cursor or a search match goes into it. The text of the note does not change.
- **Lists**: Enter at the end of a list item starts the next one, with the same indent and marker. Numbers go up by one, and a task item starts unticked: `- [x] drain web01` gives `- [ ] `. Enter on an item that holds only its marker ends the list.
- **Timeline**: Ctrl+T, or **Insert timeline line** in the editor menu, adds `- HH:MM ` with the current time, for the timeline of an incident. On a blank line it goes there; on a line with text it goes below it.
- **Paste as code block**: Ctrl+Shift+V, or **Paste as code block** in the editor menu, pastes the clipboard inside a code fence of three backticks, on lines of its own. Terminal colour codes and carriage returns are removed. When the first line starts with `$ `, the fence is marked `console`. Ctrl+V still pastes plain text.
- **Lines**: Ctrl+Shift+D duplicates the lines the cursor or selection touches, Ctrl+Shift+K deletes them, and Alt+Up and Alt+Down move them. The **Lines** submenu of the editor menu has the same commands, plus **Sort**, **Unique**, **Reverse** and **Trim trailing spaces**. These four work on the selected lines, or on the whole note when nothing is selected. Sort compares characters, so `web10` comes before `web2`. Unique keeps the first copy of each line, in place.
- **Line numbers**: **Aa > Line numbers** numbers each line at the left of the editor. A line that wraps gets one number. The choice is kept as `line_numbers` in `syspad.conf`, for this computer; it is off at first.
- **Go to line**: Ctrl+J opens **Go to line**. Type a line number, or a line and a column such as `412:7`, and press Enter. A number outside the note shows `Line 1 to <count>`. Esc closes it. In the preview, Ctrl+J goes back to the editor first. The status bar shows where the cursor is, as `Ln 12, Col 5`.
- **Selecting and paging**: drag a selection past the bottom or the top of the editor and the view scrolls on, faster the farther the pointer goes, until you release the button or the text ends. Page Up and Page Down move the cursor and the view one screen; with Shift they select, going on from a selection made with the mouse or with Shift and the arrows. Ctrl+Page Up and Ctrl+Page Down still switch tabs.
- **Indent**: Tab and Shift+Tab add or remove two spaces at the start of the selected lines, which stay selected. With nothing selected, they do the same on a list item. Elsewhere, Tab inserts a tab.

## Status bar

The bottom bar sums up the note: its kind, its lines, and the line and column of the cursor. Hover over the lines to see the words and characters. The kind comes from the Note's metadata, such as Procedure or Change. A note without it shows **Note not classified yet**. Messages from syspad follow. On the right are the sync state and **Saved** or **Not saved**; hover over it to see the time of the note. When records are due today or overdue, the right side shows an orange ⏰ with their number; a click shows the Tasks view.

## Preview

Ctrl+P switches between the editor and the preview. The preview is a page of its own: white in the light theme, a grey lighter than the window in the dark theme. The note shows in a centred column, with a line under the title, larger headings, a bar left of quotes and a grey background for code.

- Task lists such as `- [ ] drain web01` show a check box. A click ticks it and writes `[x]` in the note; Ctrl+S saves it. The status bar then shows how many are ticked, such as `3/7 done`.
- A note with a kind shows it under the title, with its status. A record also shows how late it is or when it is due, its priority, an orange **Production** label when it acts on production systems, its systems, and how many of its boxes are ticked, such as `1 of 3 steps done`. Copies of the note leave this out.
- Each code block has a **Copy** button, and a shell block a **Run** button apart from it. In a `console` block it copies only the commands, without the prompt and the output.
- A shell block (`bash`, `sh`, `shell`, `zsh` or `console`; `cmd` or `bat` on Windows) also has a **Run** button. It opens the command dialog with the commands of the block, which run only when you click **Run**. **Insert into note** puts the output right after the block.
- Text copied from the preview goes to the clipboard as plain text, exactly as shown: one line per line, with a blank line between paragraphs and blocks. Links give their text, not their address. **Copy note** in the right-click menu, and **Copy** in the command palette, copy the whole note as saved, Markdown included.
- Tables show as a grid with a grey header row. A wide table scrolls sideways.
- `~~text~~` shows struck through, and a `!!!` admonition as a box (see [Formatting toolbar](#formatting-toolbar)).
- Images show in the note: png, jpg, gif, webp, bmp and svg. A wide picture is scaled down to the column. A click opens the file. A picture that can't be found, or one on the web, stays a link.
- A code block whose language is `mermaid` shows as a diagram: flowcharts, sequence, class and state diagrams, pie charts and the other kinds syspad can draw. It sits on white in both themes and is scaled down to the column. **Copy** copies the diagram's text. While it is being drawn, and when it can't be drawn, the text shows as code; in the second case, a red line above it says why, such as `Cannot draw this diagram: ...`. `<b>`, `<i>`, `<strong>` and `<em>` in labels are left out, and `<br>` breaks a line. The editor shows the text as you wrote it.
- A link to another note opens it in a tab. See [Links between notes](#links-between-notes).

## Links between notes

A note links to another one with its file name: `[Kernel update](20261201_193400-infra.md)`. KB4IT reads the same links.

- **Link to note…**, in the editor menu or the command palette, lists the other notes. Type a few letters of a title or project and press Enter: the link goes in at the cursor, with the note's title as its text. Selected text becomes the link text instead.
- In the preview, a click on the link opens the note. A link to a note that is gone says `Note not found` in the status bar.
- **Linked from**, a section of its own at the end of the preview, lists the notes that link to this one. Click one to open it.
- When a note gets another name, because its project or timestamp changed, the links to it in other notes follow. syspad saves those notes, and with git sync on commits them as `syspad: update links to <note>`. A note with unsaved text in a tab is left as it is, and the status bar says so.

## Note's metadata

A note can start with metadata: lines such as `Author: Tomás Vírseda` between two `---` lines, at the very top. syspad follows the rules of KB4IT for them, so the notes can be published as a KB4IT site. KB4IT leaves out a note without metadata or without a `# Title`.

**Metadata** in the top bar, or Ctrl+M, opens the **Note's metadata editor** at the right of the note. While **Metadata** is on, the editor shows for every note that has metadata, even with empty values, and stays out of the way for the others. Click **Metadata** again to close it, which turns it off.

- For a note without metadata, click **Metadata** or press Ctrl+M: the editor shows for that note until you open another one. Choose the kind of note and click **Add metadata**. The kinds are Procedure, Note, Post, Report, Change, Incident, Task and Meeting. syspad adds the properties KB4IT needs, with the defaults of that kind and the author your other notes have.
- Each property has a field. The ones every note needs are always there. An empty one has an orange name.
- Category, WorkType, DocType, Status and Priority take a value from a list. A new Category sets the WorkType that goes with it, and the other way round.
- The other fields suggest values while you type: first the ones your other notes use, then the ones KB4IT lists. Separate several values with commas.
- **Now** puts today's date in Date. **Add property** adds another one, such as OS, SID or Environment. ✖ removes it.
- The fields work with the keyboard too. Tab moves to the next field and Shift+Tab to the previous one, with **Add property** after the last field. In a list of suggestions or of values, Down and Up highlight an entry and Enter takes it. Without a highlighted entry, Enter keeps what you typed. In a list field, Down, Up, Enter or Space opens the list, Enter or Space takes the highlighted value, and Escape closes the list without a change. Escape closes a list of suggestions too. After a value is taken, or a list is closed with Escape, the cursor stays in the field.
- A change in the editor changes the text of the note. Ctrl+S saves it, and Ctrl+Z in the text takes it back.

**Checks** lists the rules the metadata breaks. The button next to a rule fixes it, and **Fix all** applies every fix. syspad has no AI: it fixes what a program can decide, such as the order of the properties, a misspelled name, a tag that repeats another property or an old `Category: Change`. It also finds values that KB4IT can't read, such as `Topic: a: b` without quotes: KB4IT would leave the whole note out of the site. A missing Product, Scope or Topic is up to you. A **Tip** is advice, not a rule.

A note has no `Summary` property any more, as in KB4IT: a property holds a word or two, and the first paragraph says what the note is for. Start each note with a sentence that tells its purpose. An older note keeps its Summary and has no warning about it. You can move its text to the first paragraph and remove the property.

The templates of a notes folder are yours, so syspad doesn't change them. If they still have a `Summary:` line, remove it by hand.

syspad keeps the values your notes use in `.syspad-metadata.json` in the notes folder, and updates it each time it reads or saves notes. It is made from the notes, so git sync leaves it out.

In the preview, the metadata is not part of the note. With **Metadata** on, it shows at the right to read and copy. To change it, click **Edit** at the top of the pane: the pane becomes the metadata editor and the note stays in the preview. **Done** shows the values to read again, and so does going to another tab or note. Nothing is saved until Ctrl+S. A note without metadata gets it the same way. Each value is a link: a click adds it as a filter of the Notes view and shows that view. Click more values to add up filters, such as Product is RHEL and Status is Draft. A value in use as a filter is bold. Dates are plain text, and so is the Summary of an older note. When Find matches a metadata value, it shows there with its row marked.

A record can have a due date, such as `DueDate: 2026-12-24`. The Tasks view and the status bar then remind you of it. Notes of older versions have `Due`: it still works, and **Checks** renames it to `DueDate`, the name KB4IT knows.

### Start a change from a procedure

A note whose Category is Procedure shows **Start a change** at the top of the metadata pane in the preview; the command palette has it too. It opens a new Change record in the same project, titled `Change: ` and the title of the procedure. It has Category Record, WorkType Change, Status Open, the Priority, Server, SID, Product and other properties of the procedure, a link to it, and its steps as task boxes, with the commands under each step. The record opens in the preview, unsaved. Ctrl+S saves it.

In the preview of a record (a Change, Incident, Task or Meeting), ticking a box adds the time, such as `(done 2026-12-20 14:32)`, so the note shows when each step was done. Clearing the box takes the time away.

## Find in a note

Ctrl+G or **Find** opens the find bar.

- All matches are marked. Enter or F3 goes to the next one, Shift+Enter or Shift+F3 to the previous one.
- Case and accents don't matter. Spaces, tabs and line breaks must match exactly, so a run of spaces can be found and replaced.
- To type a tab or a line break, write `\t` or `\n`. `\r` is a carriage return and `\\` is one backslash. Any other backslash stays as it is, but write `C:\\temp` for a path such as `C:\temp`, or `\t` turns into a tab.
- **.\*** at the right of the match count turns on regular expressions, for example `^\s+$` for blank lines or `db\d{2}` for db01 to db99. See [Regular expressions](#regular-expressions).
- Esc closes the bar.

Ctrl+H, or **Replace…** in the find bar, opens a second row to replace matches. Type the new text, then:

- **Replace**, or Enter in that box, replaces the current match and goes to the next one.
- **Replace all** replaces every match of the note at once.

The new text goes in as you typed it, with the same `\t`, `\n`, `\r` and `\\` escapes. For example, find `\n\n\n` and replace with `\n\n` to shorten runs of blank lines. With **.\*** on, `$1` and `${name}` in the new text are the groups of the match, and `$$` is a `$`: find `(\w+)@(\w+)` and replace with `$2: $1` to turn `root@db01` into `db01: root`. The note changes in the editor only: Ctrl+S saves it, and Ctrl+Z takes the change back.

## Regular expressions

The **.\*** toggles of the find bar and of the notes search turn the text you type into a regular expression. syspad remembers both toggles, and a saved search keeps its own.

- Case doesn't matter. Start with `(?-i)` to match case exactly.
- `^` and `$` match at the start and end of each line. `.` does not match a line break; `\n` does.
- Accents count: `cafe` does not find `café`.
- A pattern that is not valid yet shows **Invalid pattern**. Point at it for the reason.
- Look-around and back-references, such as `(?=...)` and `\1`, are not supported. In exchange, no pattern can freeze syspad.
- The `\t` and `\n` escapes of the find bar are regular expression syntax already. In the new text of Replace they still work, next to `$1`.

Some patterns:

| Pattern | Finds |
|---|---|
| `\s+$` | Spaces at the end of a line |
| `^\s*$\n` | A blank line |
| `\b\d{1,3}(\.\d{1,3}){3}\b` | An IPv4 address |
| `ORA-\d{5}` | An Oracle error code |
| `^#+ ` | A Markdown heading |

## Browse notes

The left panel has seven views. Pick one in the dropdown next to the ☰ menu, or press its key: **Notes** (Ctrl+1), **Bookmarks** (Ctrl+2), **Templates** (Ctrl+3), **Attachments** (Ctrl+4), **Images** (Ctrl+5), **Tasks** (Ctrl+6) and **Searches** (Ctrl+7).

**Notes** starts with the notes of this month and last month: the **Recent** period. The last row says how many older notes are hidden; click **Show all** to see them all.

A folder without notes offers **Write a note**, **Import files…** and **Choose another folder…**.

In **Notes**, the notes show as a list under their day, newest first: **Today**, **Yesterday**, then the date. Each note has two lines: its title and time, then its project, its kind and its status. An open record with a due date also shows when it is due, such as `2 days late` in red or `Due today` in orange. In a search, the second line shows the text that was found.

**Show as tree** puts the notes in a tree instead: year (`2026 (42)`), month (`12 December (17)`), day (`17 Thu (3)`), then the notes, newest first. Click a row to show or hide what is under it; each note shows the same two lines as in the list. The newest year, month and day start open. A note you open from elsewhere, such as quick open, opens its year, month and day.

The icons at the right of the note count change how the notes show:

- **Expand all** opens every year, month and day of the tree. **Collapse all** closes them, so only the years stay.
- **Show as tree** shows the tree. **Show as list** goes back to the list by day.

You can switch to the tree during a search too: it starts with every row open. syspad remembers one choice for browsing and one for searching.

Narrow the list down with:

- **Search** finds notes that contain all the words, in the text, the project or the filename. Put a phrase in quotes to match it exactly. Case and accents don't matter. Ctrl+F jumps to the search field. **.\*** at the right of the field makes the search one regular expression, matched against the text, the project and the file name of each note.
- **Project** shows one project, with its number of notes.
- **Metadata** shows the notes whose metadata gives a value to a property, such as Product is RHEL. Pick the property, then the value, to add a filter. Filters add up: a note must match all of them. Each filter shows below as a chip; click it to remove it, or click **Clear filters**. It is there once a note has metadata.
- **Period** shows the recent notes, all of them, or a year, month, week or day. A search or a metadata filter looks in every note while the period is Recent. `<` and `>` step to the previous or next one; a calendar shows for month, week and day.

### Saved searches

When the list is narrowed down by a search, a project, metadata filters or a year, month, week or day, **💾 Save search** shows below the filters. Give the search a name and press Enter or **Save**. A name in use replaces that search. The **Searches** view (Ctrl+7) lists them with what each one looks for: click one to show the Notes view with that search again, 🗑 removes it. A month, week or day is kept as the current one, so "This week" always shows this week. Searches are kept in `.searches.json` in the notes folder and synced with git.

The ••• button or a right click on a note opens its actions: **Open**, **Edit**, **Duplicate**, **Change timestamp…**, **Bookmark**, **Copy file path**, **Copy file name**, **Export…**, **Export as MDZip…**, **Export as HTML…**, **Move to trash** and, with more than one repository, **Move to repository**.

The same menu opens with a right click on a tab, on a note in **Bookmarks** and on a record, a note or a box in **Tasks**. There it starts with **Show in Notes**: it goes to the Notes view, clears the filters that hide the note (period, project, search or the metadata filters it doesn't match), opens its day and scrolls to it. The note opens in a tab, if it is not the active one.

- **Copy file path** and **Copy file name** put the full path of the note, or its file name alone, on the clipboard. Ctrl+Shift+C copies the path of the open note. The command palette has both. With several notes selected, **Copy file paths** below the list copies one path per line.

- **Drag a note to another program**: drag its row, or its tab, to a file manager, a mail, a browser or a terminal. The program gets a copy of the file as it was last saved; the note stays where it is. Drag one of several selected notes to take them all. This works on Wayland, such as in Omarchy. On X11 and Windows, copy the file path instead.

- **Export as HTML…** saves the note as one web page, with its images and Mermaid diagrams inside it. After the note come **Linked from**, with the notes that link to it, and **Metadata**, with its properties as a table; printed, the metadata starts on a new page. Your web browser shows it once it is saved; print it there and choose **Save as PDF** to get a PDF. As with **Export…**, the saved text is exported. The command palette runs it for the open note.

- **Export…** saves a copy of the note as a Markdown file. **Export as MDZip…** is explained in [MDZip](#mdzip).

- **Export…**, **Export as MDZip…**, **Export as HTML…** and **Back up…** ask before they replace a file that is there: the button becomes **Replace**.

- **Change timestamp…** gives the note another date and time. Type it as `YYYY-MM-DD HH:MM:SS` and click **Change**: the file is renamed, its text, project and bookmark stay, and the note moves to its new day. If another note already has that name, syspad says the name already exists and changes nothing. Unsaved changes are asked about first. The command palette runs it for the open note.

- **Move to trash** moves the file to the `.trash` folder of the notes folder after you confirm. Restore it with your file manager.
- Bookmarked notes have a ★ and are listed in **Bookmarks**, one row per note with its date and time.

Select several notes with Ctrl+click and Shift+click. Only notes you can see are selected; closing a row drops the notes under it from the selection. The buttons below the list then export them as MDZip, copy their paths, bookmark, trash or move them all. Esc clears the selection.

**Open** opens every selected note in a tab, newest first, the way a click on its row does: a note that is open already keeps its tab. The newest of them is then the active tab. A note that can't be read is named in the status bar.

**Set project…** gives the selected notes one project. Type it, or pick one of the known projects below the field with a click or Up, Down and Enter, then press Enter or **Set**. Each file is renamed to the new project; the text and the timestamp stay. Open tabs, bookmarks and links from other notes follow the new names, and git sync commits them. A note with unsaved text is asked about first. If a new name is taken by another note, syspad stops at that note and says so in the status bar; the notes before it keep their new project.

The list follows the notes folder: a note another program adds, renames or removes shows up within two seconds. F5 reads the folder at once.

## Tasks

**Tasks** (Ctrl+6) gathers the open work of all notes as a tree, with a box on top to filter it. Click a node to expand or collapse it; while the filter has text, every node is open.

- **Due**: open records with a DueDate, the soonest first. Each says how late it is, or when it is due: late work is red, today is orange. Hover over a row to see the date.
- **Open records**: notes whose metadata makes them a Change, Incident, Task or Meeting with a Status of New, Open, Draft or Planned, in one node per kind. The highest Priority comes first, then the newest. Each row shows the kind, the status, the priority, the project and the date. A record with a DueDate shows under **Due** only.
- **Open boxes**: every `- [ ]` box not ticked yet, in one node per note, newest note first. Boxes in code blocks don't count.

Click a row to open its note; a box opens the note at that box. A right click gives the note menu, with **Show in Notes**. Tick a box in the preview and save the note: it leaves the list.

## Templates

A template is the text a new note can start with. Templates are `.md` files in the `resources/templates` folder of the notes folder.

- A new note from the blue ➕, Ctrl+N or the command palette opens **Choose a template**. **Free style**, at the top and selected, is an empty note; below it are the templates. Click one, or use Up, Down and Enter. Esc or **Cancel** starts nothing. With no templates, the note starts empty at once.
- In **Templates**, click a template to start a new note with its text.
- **New template** creates one, ✏ edits it, 🗑 moves it to the trash.

A notes folder without a `resources/templates` folder gets the KB4IT templates: Change, Incident, Meeting, Note, Post, Procedure, Report and Task. Each starts with its Note's metadata. Change them or delete them as you like: syspad adds them only once. A folder that does not exist yet gets them with its first note. With sync on, syspad waits for the first sync: if the server already has templates, those are used. Otherwise it adds the defaults and commits them, and the next sync pushes them.

A template can hold placeholders that the new note gets values for:

| Placeholder | Becomes |
|---|---|
| `{{date}}` | the date, such as `2026-12-08` |
| `{{time}}` | the time, such as `22:10` |
| `{{datetime}}` | both |
| `{{hostname}}` | the name of this computer |
| `{{user}}` | your user name |
| `{{os}}` | `linux` or `windows` |
| `{{input}}` | the text captured with `--template`; nothing in a note started in the window |

## Run a command

Ctrl+R or **Run** opens the command dialog. Type a command and press Enter or **Run**.

- It runs in `sh` on Linux and `cmd` on Windows, in your home folder. The output shows as it comes.
- **Stop** ends the command and every program it started.
- **Insert into note** puts the command, where and when it ran, its exit code and its output at the cursor. Tick **Hide secrets** first to redact them.
- There is no terminal: a command that asks for a password or needs a terminal, such as `top`, ends with an error.
- **Run in terminal** opens the command in your terminal window instead, for `sudo`, `top` and the like. The window stays until you press Enter. Its output does not reach the note. The button shows on Linux desktops that have `xdg-terminal-exec`.

## Hide secrets

syspad can replace passwords, tokens and private keys with `[REDACTED]`:

- In the editor: right click and choose **Redact secrets**. Ctrl+Z takes it back.
- In the command dialog: tick **Hide secrets** before you insert the output.
- On the command line: `--redact`.

It finds values after keys such as `password`, `secret`, `token` or `api_key`, `Authorization` headers, passwords in URLs, well-known token formats and the body of PEM private keys. It is a help, not a guarantee: read the note before you share it.

## Import files

syspad can copy files into new notes. The files themselves are never changed.

- **☰ > Import files…** picks one or more files.
- On the command line: `syspad -p infra /etc/nginx/nginx.conf`.
- From the file manager with **Open with**. On Windows, turn this on with **☰ > Register file types**.

Each note starts with the file name and its full path, then its text. Code files go in a code block with their language. Binary files and files larger than 5 MB are not imported.

## MDZip

MDZip (`.mdz`) is an open format for Markdown documents with their pictures and files, in one ZIP archive with a `manifest.json`. Its specification is at https://github.com/mdzip-project/mdzip-spec and its website at https://mdzip.org. syspad writes and reads version 1.

### Export as MDZip

**Export as MDZip…** is in the note menu and below the list when notes are selected. Give the file a name and a **Title**. The title starts as the note title, or for several notes as `syspad notes, <first date> to <last date>`. The `.mdz` extension is added when missing. The saved text is exported, not unsaved changes.

The archive holds:

- each note at the top, under its own file name, with its metadata;
- the images and attachments the notes link to, in `resources/images` and `resources/attachments`, and no others;
- `index.md`, the start page: the title and a link to each note, newest first;
- `README.md`, which says what the file is and how to open it;
- `AGENTS.md`, in English, which explains the syspad conventions to AI agents and tools: file names, metadata, folders and links;
- `manifest.json`, with the title, `mode` `project` and `index.md` as the entry point.

`index.md` and `README.md` are written in the window language. Links to notes that are not exported stay as they are; the status line counts them and names any linked file that is missing.

If the notes hold passwords, tokens or keys, as **Hide secrets** finds them, syspad asks first: **Export with secrets hidden** writes `[REDACTED]` in the archive only, **Export as is** keeps them, **Cancel** writes nothing. Your notes never change.

Any unzip tool opens an `.mdz` file, as it is a ZIP file.

### Import MDZip

Pick an `.mdz` file with **☰ > Import files…** or drop it on the window. The **Import MDZip** window shows what it holds before anything is saved:

- **Notes**: each Markdown file, at any depth, with the note it becomes and where its date comes from. Untick the ones you don't want. **Show** displays the text.
- **Support files**: `README`, `AGENTS`, `LICENSE`, `CHANGELOG` and `CONTRIBUTING` at the top of the archive, and the `index.md` of a syspad export. They are not notes and start unticked; read them with **Show** and tick one to import it next to the latest note.
- **Resources**: the other files and where they go: pictures to `resources/images`, other files to `resources/attachments`.
- **Report**: what is left out and why, and links that point outside the archive. When the archive holds several notes and its `manifest.json` has no `mode`, or `mode` `document`, it also says that each part of the document becomes its own note.

If the `manifest.json` names a start page (`entryPoint`) that is not a valid Markdown file path or is not in the archive, a warning above the tabs says so, with the code `ERR_ENTRYPOINT_INVALID` or `ERR_ENTRYPOINT_MISSING`. You can still import: check the notes first, as the archive may not be what its maker meant.

Each note goes to the notes folder itself. A file named like a syspad note keeps its name. Any other file gets a new name with the **Project** you type, or the archive name. Its date comes from the first of these that it has: a `Date`, `date` or `created` property in its metadata (`2026-03-08`, `2026-03-08 14:30` or `2026-03-08T14:30:00+01:00`), the archive's creation time when it holds one note, the file time in the archive, or the time of the import. A date without a time takes the file time.

Links between the files of the archive follow them to their new names. Links outside the archive and web links stay as they are. Nothing is ever overwritten: a taken name gets the next free second, or ` (2)` for a picture or attachment. A note that is already here with the same text, and a file with the same bytes, are not copied again.

syspad refuses an archive that is damaged, encrypted, has unsafe file names, is too big (10 000 files, 512 MB) or needs a newer MDZip version. The message ends with the error code of the specification, such as `ERR_PATH_TRAVERSAL`. Markdown files over 5 MB and other files over 10 MB are left out and reported.

## Attachments and images

An attachment is any file you keep with your notes, such as a config file or a PDF. Images are pictures: png, jpg, jpeg, gif, svg, webp and bmp. They live in the KB4IT folders of the notes folder: `resources/attachments` and `resources/images`. Templates are in `resources/templates`. A note links to them.

- **Attachments** lists `resources/attachments`, **Images** lists `resources/images`. The search box filters by file name.
- Click a file to copy its link, then paste it into a note.
- ↗ opens the file with its program, ✏ renames it, 🗑 moves it to the trash.
- **+ Add attachment** and **+ Add image** copy files in. The extension decides the folder: images to `resources/images`, other files to `resources/attachments`.
- You can also drop files on the window; outside the Attachments and Images views syspad asks whether they are attachments or notes. Drops don't work in a native Wayland session.
- A file can be at most 10 MB. A taken name gets ` (2)`.
- In the preview, a click on a link to an attachment or an image opens the file.
- Ctrl+V of a picture, such as a screenshot, in the editor asks for a file name and an alternative text, then saves it as PNG in `resources/images` and links it at the cursor. The first suggested name is `screenshot-YYYYmmdd_HHMMSS`. After that, syspad suggests the next name in the series of the last picture you pasted: `db01-patch-1` gives `db01-patch-2`, `disk` gives `disk-01`, and names already in use are skipped. syspad keeps the last name for each notes folder, in `.syspad.layout`, so the series goes on after a restart. Press Enter to keep the suggestion, or type to replace it. The alternative text says what the picture shows; without one, the link uses the file name.

A folder from syspad 1.5.0 or older, with `.template` and `.attachments`, moves to the new folders when syspad opens it. Links in notes follow. With sync on, this waits for the first sync and goes into one commit.

## Backup and restore

- **☰ > Back up…** saves all notes, templates, attachments, images and bookmarks to a zip file. A backup made by 1.5.0 restores into the new folders.
- **☰ > Restore…** adds the notes of a backup zip or a folder. It never deletes or overwrites: a note with the same text is skipped, a note with other text is kept next to yours.

## Notes folder

**☰ > Notes folder…** chooses another folder for your notes. It can have any name. syspad remembers it. Your notes are not moved: copy them yourself, or use a backup.

Notes repositories: the dropdown at the left end of the status bar, at the bottom of the window, shows the notes folder in use and switches to another one. A long name is cut with …; hover over it to see the whole name and the folder. Ctrl+Shift+O opens it. Each row shows the name, the folder and, for a git folder, its branch. A folder that can't be found, such as an unplugged disk, is greyed with **not found**. Switching asks first what to do with the unsaved text of each tab.

- Every folder you use is added to the list, named after its last part: at the first start, with **☰ > Notes folder…** or with **Add folder…** at the end of the dropdown.
- **Manage repositories…** renames, orders and removes them. Removing one never deletes its files; the folder in use stays in the list. The folder button of a row opens that folder in your file manager.
- In the command palette, **Repository: <name>** switches too.
- **Move to repository** moves a note to another repository of the list. Pick it in the note's ••• menu, in the selection bar for several notes, or as **Move to repository: <name>** in the command palette for the open note. The note keeps its file name and leaves the folder in use; its tab closes. The attachments and images it links are copied to the same folders there, and stay here too, because other notes may link them. Its bookmark moves with it. If a note of that name, or another file of a linked name, is already there, nothing moves. Several notes move one by one and stop at the first problem. With git sync on, the move is committed here, and also there when that folder syncs too; a note that holds a secret is not committed there, and the status bar says `not committed there` with the reason.

The list is kept in `syspad.conf`, one line each: `repository = Work | /home/me/notes/work | git@example.com:me/work-notes.git`. For a git folder the address of its upstream is kept, for a later clone on another computer. An address with a user name or password, such as `https://user:token@example.com/notes.git`, is not kept: syspad says so in the status bar.

To use a folder for one run only, start syspad with `--notes DIR`.

## Sync with git

syspad can keep the notes folder in step with a git repository on a server, such as GitHub, GitLab, Gitea or any SSH host. Then the same notes are on your laptop, a jump host and a Windows desktop. It runs the `git` program of your computer.

### Set it up

Choose **☰ > Sync with git…**. The window checks each step and shows what is missing.

1. **git**: if git is not installed, the window links to its download page. Install it and click **Check again**.
2. **Server**: create an empty **private** repository on your server. On GitHub: New repository, Private, without a README. Paste its address in the window and click **Connect**.
3. **Sync**: once connected, sync is on. For a folder that was already a clone, click **Turn on sync**.

A repository that already holds the notes of another computer works too: Connect brings those notes into the folder.

The notes folder and the repository on the server can have any name. A notes folder inside another git repository is refused, because its commits would go to that repository. Choose another notes folder with **☰ > Notes folder…**.

### Logging in

syspad runs git without a terminal, so git can't ask for a password. Set up one of these first:

- An SSH key, with an address like `git@github.com:you/notes.git`. Connect once in a terminal (`ssh -T git@github.com`) to accept the server's key.
- A git credential helper for `https://` addresses, such as Git Credential Manager on Windows.

In a terminal, `git ls-remote ADDRESS` must work without questions. If Connect fails, the window shows git's error and a hint.

### What happens

- Each save, rename, duplicate, import, move to the trash, bookmark change, template change and attachment change is committed at once. Commits stay on this computer until the next sync.
- A sync fetches the changes of the server, pulls them only when there are new ones, then pushes yours. It runs when syspad starts, every few minutes (5 by default), and when you click **Sync now** in the sync window.
- Before each commit, syspad looks for secrets in notes, templates and text attachments. If a file may hold one, it asks: **Redact and commit**, **Commit anyway** or **Keep local**.
- syspad never force-pushes, deletes branches or changes a remote you set up.
- Per-computer files stay out of git: `.syspad.conf`, `.syspad.layout`, `.syspad-metadata.json` and the `.trash` folder.
- Temporary files stay out of git too: Office owner files (`~$Tracker.xlsx`), LibreOffice lock files, `Thumbs.db`, `.DS_Store`, editor backups and swap files (`note.md~`, `.note.md.swp`). One that was committed before is taken out of git and stays on disk.

### The status bar

With sync on, the right of the status bar shows:

| Shows | Means |
|---|---|
| ✔ Synced 10:42 | The last sync worked at 10:42 |
| 🔄 Syncing… | A sync runs |
| ⚠ Not synced | The last sync failed |

Hover it to see what went wrong, or the time of the next sync. Click it to open the sync window.

### When a sync fails

The sync window explains the problem:

- a title, such as **Can't reach gitlab.example.com** or **An unfinished git rebase blocks sync**,
- **Why** it happened,
- **How to fix** it, step by step, with the commands to type,
- **Git output**, folded: each git command that failed, its exit code and everything it printed.

syspad knows these problems: a file open in another program; an unfinished rebase, merge or cherry-pick; an abort that could not write a file (on Windows, often a file open in Excel); a conflict in a file that is not a note; a refused login; a server it can't reach; a certificate git does not trust; a refused push; no branch checked out; no name and email for commits; a lock file; a timeout; no upstream. Anything else shows git's full output.

Buttons under the report:

- **Copy details** copies the whole report as text, to paste when you ask for help. User names and passwords in addresses become `***`.
- **Retry sync** syncs again at once.
- **Quit the unfinished rebase** (or merge, cherry-pick) runs `git rebase --quit`. It shows only when your branch is checked out. Your files, your commits and any autostash stay.
- **Remove lock file** deletes a lock file older than the git timeout.
- **Set name and email** sets them for this notes folder only.

Each fix shows its exact command and runs only after you click **Run fix**.

**Tracker.xlsx is open in another program** means the pull would change a file that a program, such as Excel, Word or LibreOffice, has open, and Windows locks it. That includes a file you changed and did not commit: the pull puts it aside and back. syspad stopped before the pull, so nothing is half done. Close the file and click **Sync now**. If the steps name an owner file (`~$Tracker.xlsx`) and the file is not open anywhere, delete it; a program left it behind. The timed syncs keep trying, so the sync goes on by itself once the file is closed. The **Git output** section shows what the check found, such as `Before the pull: rewrites Tracker.xlsx; locked: Tracker.xlsx`.

For a problem only you can fix, such as an unfinished rebase, the timed syncs pause until you click **Sync now**, **Retry sync** or a fix. Network and login problems keep retrying.

Each report is also added to `sync.log`, next to `syspad.conf`, never in the notes folder. It keeps the newest reports, up to 1 MiB.

### Conflicts

- A note changed on two computers is never merged line by line. Your version is saved as a new note in the same project, and the note takes the server's version. The status bar names the new note.
- A conflict in any other file, a template or an attachment for example, stops the sync. The sync window lists the files and shows how to keep your version or the server's.
- If a sync changes the open note while it has unsaved text, syspad asks what to do.

### Turn it off

Open **☰ > Sync with git…** and click **Turn off sync**. The repository stays as it is.

## Theme

syspad has a light and a dark theme, both with high-contrast text: near black on light grey and white, near white on dark grey, with blue for selections and links. **System** follows the light or dark mode of your computer, and is the default. On [Omarchy](https://omarchy.org), **System** also takes the colours of the Omarchy theme and changes with it; **Light** and **Dark** keep the colours of syspad. Choose **Light** or **Dark** in the **Aa** menu or in **☰ > Settings…**. The theme is saved with the other settings of the notes folder.

## Settings

**☰ > Settings…** shows the options in two groups. A change is saved and used at once.

**This computer** is the look of the window, the same for every notes folder. It is kept in `syspad.conf`, next to the program or in your user config folder (`~/.config/syspad` on Linux, `%APPDATA%\syspad` on Windows):

- **Language** of the window: **System default**, which follows your computer, or English, Español, Deutsch, Français, Português (Brasil) or Italiano. Everything but this help, the command line and **Copy details** of a sync report follows it; KB4IT property names and values stay as they are. Languages marked **(beta)** are not reviewed yet. In other languages the row also says **(Language)**, so you can find your way back. This help stays in English.
- **Text size** and **Font** of the editor and the preview. The **Aa** button changes them too. Bold text and headings use the bold face of the font. A font with no bold face uses the bold fonts built into syspad.
- **Theme**: **System**, **Light** or **Dark**. The **Aa** button changes it too.
- **TOC**: the list of headings at the right of the note, shown by **Outline** in the top bar for a note that has headings.
- **Line numbers**: numbers at the left of the editor. **Aa > Line numbers** changes it too.

**This notes folder** is git sync, kept in `.syspad.conf` in the notes folder:

- **Sync every**: minutes between two git syncs, 1 to 1440.
- **git timeout**: seconds a git command may run before syspad stops it, 10 to 600.

**Restore defaults** resets them all, the language back to **System default**, but leaves sync on or off. Before 1.6.0 the look was kept in each notes folder; the first start of 1.6.0 moves it to `syspad.conf`, so nothing changes on screen.

## Command line

```
syspad [--notes DIR]                                       open the window
syspad [--notes DIR] [-p PROJECT] [--redact] [-t TITLE] -  save standard input as a note
syspad [--notes DIR] [-p PROJECT] [--redact] FILE...       copy files into new notes
syspad [--notes DIR] [-p PROJECT] [--redact] [-t TITLE] --run CMD  run a command and save its output
syspad [--notes DIR] [-p PROJECT] --import                 open the window and pick files
syspad [--notes DIR] [-p PROJECT] [--template NAME] --new  open the window with a new note
syspad [--notes DIR] --open NOTE                           open the window on a note, by file name
syspad [--notes DIR] --edit FILE...                        edit files where they are
syspad [--notes DIR] --list [--json]                       list the notes, newest first
syspad [--notes DIR] --tasks [--json]                      list open records and open boxes
syspad [--notes DIR] [-p PROJECT] --search TEXT [--json]   list the notes that hold every word
syspad [--notes DIR] [--redact] --show NOTE [--json]       print the text of a note
syspad [--notes DIR] --mcp [--local]                       let an agent read the notes, see **AI and agents**
```

Examples:

```bash
journalctl -u nginx -p err | syspad -p web01 -t "nginx errors" -
syspad -p web01 --run "df -h; free -m"
syspad -p web01 --template Incident -t "nginx is down" --run "systemctl status nginx"
```

- `--template NAME` also works with `-` and `--run`: the note starts from that template, and the captured text goes where the template has `{{input}}`. Without that mark it goes in a section of its own before **References**.
- `--list` prints the file name, project and title of each note, with a tab between them. `--tasks` prints the due date, type, status, file name and title. `--search` prints the file name, project, title and the line that matches. `--json` gives the same to other programs, with more fields.

### Edit files where they are

`syspad --edit /etc/hosts` opens the file itself, not a copy. Ctrl+S writes back to it and keeps its permissions and line ends. A file that does not exist yet is made by the first save.

- The tab shows the file name and **Outside file** replaces the project field. Such a file has no metadata of its own in the lists, no sync and no place in the Notes view.
- A note of the notes folder opens as the note it is.
- syspad warns before it writes over a file that another program changed.
- Only UTF-8 text up to 5 MB opens. Pictures can't be pasted.
- **Edit with syspad** in the file manager does the same. `syspad FILE`, without `--edit`, still copies the file into a new note.

If a window is already open on the same notes folder, a new start hands its work to that window instead of opening a second one.

## AI and agents

An AI reads nothing until you open a project to it. **☰ > AI and agents…** is where you choose, for each project:

- **Closed**: no AI gets its notes from syspad. This is how every project starts.
- **AI on this computer**: only an AI that runs here, such as a local model.
- **Online AI too**: also an AI on a remote service, such as Claude or Gemini. What it reads goes to that service.

**Projects without a choice** sets the rest, new projects included. Set it to **Online AI too** to open everything but the projects you close.

Known passwords, tokens and keys are always hidden. An agent that reads the notes itself sees the names of hosts and customers, so keep a project closed when its notes must not leave. The choices are in `.syspad.access` in the notes folder. They stay on this computer: sync leaves them out.

### Your AI

**Your AI** in the same window is the one syspad asks. It starts at **No AI**. Choose one of these:

- **Claude Code** or **Codex**: the program you have installed, with its own sign-in. For a question from syspad it gets no tools, so it can't read files or run commands.
- **Another program**: a command that reads the question from its input and prints the answer.
- **Claude**, **Gemini**, or **OpenAI or compatible**: the service itself, with an API key. The service charges for its use. **List models** shows the models of your key.
- **Model on this computer**: Ollama, llama.cpp or another server that speaks like OpenAI, at its address. It counts as an AI on this computer only if the address is `localhost`, and not for the `cloud` models of Ollama, which run online.

**Save key** puts an API key in the password store of your system: the keyring on Linux, which needs `secret-tool`, or the Credential Manager of Windows. It never goes to a file. Without a password store, syspad keeps the key until it closes. Services are reached with `curl`.

### Send notes to an AI

**Send to AI…** is in the menu of a note, in the command palette, and below the list when several notes are selected. Notes of projects that are closed to the AI are left out.

1. Write what the AI should do.
2. Read the text below it. It is exactly what is sent, and its coloured parts are hidden. To hide more, select it and press **Hide selection**. Your notes don't change.
3. Choose where it goes: the answer can show next to the note, or the text opens in your agent, where you go on.
4. Press **Send**.

With **Replace names before sending**, names get a stand-in such as `HOST-1`, `ADDRESS-1`, `MAIL-1` or `NAME-1`. An answer in syspad has the real names again. An agent that opens in its own window keeps the stand-ins.

- syspad finds addresses, hosts with a domain, hosts such as `db01`, and the values of `Server`, `Host`, `Customer`, `Company` and `Author` in any note.
- **Your own words** adds others, such as customers, one per line. They are in `.syspad.names` in the notes folder and are not synced.
- It can't know every name. Read the text before you send it.

Claude can pass a question that it declines to another Claude model, which then answers.

### Ask about a note

**Ask AI** in the top bar opens the same window for the open note, with the text as it is now, saved or not. **What** is the task:

| Task | What you get |
|---|---|
| Ask about the note | An answer to your question |
| Explain the selection | What the selected text means. Only the selection is sent. It is also in the right-click menu of the editor |
| Review the change | What is missing: a rollback, a check for each step, and which commands are risky |
| Suggest metadata | Values for Topic, Scope, Product and Tag |
| Write an incident from text | A draft from logs, a chat or an e-mail that you paste, with its timeline |
| Write a change from text | The same, as a change |
| Write a procedure from the incident | A draft of the steps that solved it, with a link to the incident |
| Write a handover report | What happened in the last days and what is still open, with links to the notes |

The list shows the tasks that fit the note: a review needs a change or a procedure, and a procedure needs an incident. Each task is also in the command palette, where its name starts with **AI:**. syspad adds rules for the answer to your request; you see them in the text before you send it.

- An answer shows at the right of the note. **Insert in the note** puts it at the cursor, or at the end when the cursor is in the metadata or the preview is on. **Ask again** brings back your question.
- Code in an answer has no Run button. Read a command before you copy it.
- Suggested metadata shows with a tick for each property, next to the value the note has. Values no note uses yet are marked. **Apply** writes the ticked ones, and you save the note.
- A draft opens in **Proposals**. What its metadata still lacks is listed there. **Accept** saves it, **Discard** drops it. A fact that the text does not give is marked **Missing**.
- A handover takes the notes of the last 7 days, or as many as you choose, and the older records that are still open. It can be about one project.
- **Save request…** keeps your own words under a name, and **My requests** brings them back. They are in `.requests.json` in the notes folder and are synced with git.

### Connect an agent

An agent such as Claude Code can use your notes as a source. Ask it "how did we fix the full archive area last time?" and it answers with the names of the notes.

1. Open at least one project in **☰ > AI and agents…**.
2. Under **Connect an agent**, press **Copy for Claude Code**, **Copy for Codex**, or the one for another agent, which gives JSON for its MCP settings.
3. Run the command once in a terminal, and start the agent again.

The agent can search, read a note, follow its links, find similar notes and list open work. It can't change a note, only propose a change. It also gets ready questions, such as a handover of the last days; Claude Code lists them when you type `/`.

- Tick **The agent's AI runs on this computer** before you copy when the agent uses a local model.
- **What AI has read** lists each time an agent used the notes or you sent some, and which ones. The text of the notes is not kept there.
- **Write AGENTS.md** puts a guide in the notes folder, for agents that read its files themselves. It never replaces a file of your own.
- An agent that may read files or run commands on your computer can also read the notes without syspad. Your choices here don't stop that.

### Proposals

The drafts of **Ask AI** wait here. A connected agent can also propose a new note, or changes to a note of a project open to it. Ask it, for example, "propose a note about what we just did". Nothing is written until you accept it.

1. **1 proposal** shows in the status bar. Click it, or choose **Proposals** in the command palette.
2. Read the reason and the differences: lines with `-` go, lines with `+` come.
3. Press **Accept** to save the note and open it, or **Discard** to drop the proposal.

- syspad checks the metadata with the KB4IT rules first. A proposal with wrong metadata goes back to the agent with the reason, and you don't see it.
- A proposal can't touch a hidden secret, and one that holds a password, token or key goes back too.
- If the note changed since and the proposal no longer fits, discard it and ask again. Text that is not saved is never written over: save the note first.
- Proposals are in `.syspad-proposals` in the notes folder. They stay on this computer: sync leaves them out.

### Search by meaning

Finds notes by what they say: "no space left" finds "Disk full". It uses a language model on this computer. Your notes and searches don't leave it, and it has nothing to do with the projects you open to an AI.

1. Press **Download** under **Search by meaning** in **☰ > AI and agents…**. The model is 124 MB and comes once from huggingface.co, which needs `curl`.
2. syspad reads the notes in the background, about a minute for every 70 notes. Later it reads only what changed.
3. Press the brain next to the search box in the Notes view, and type a few words or a question.

- The closest notes come first, at most 20, each with the line that fits best. The project, period and metadata filters still count.
- It finds notes in another language too, but less well: the right one is often not the first.
- There is always a closest note, even if none fits. To find an exact word, a host or an error code, press the brain again and search by words.
- The model takes about 200 MB of memory while it works. After two minutes without use most of it is free again.
- **Remove the model** deletes it and what it noted about your notes. Both are in the `model` folder next to the default notes folder, and are never synced.
- The model is multilingual-e5-small by intfloat, under the MIT licence.

### Without any AI

- **Similar incidents**: the preview of an incident that is still open lists past incidents that share its rare words or its systems.
- **Needs care**, at the end of the Tasks view: drafts older than 30 days, records open for more than 60 days, and notes that say nearly the same.

## Omarchy

On [Omarchy](https://omarchy.org) syspad follows the theme (see **Theme**), and a second start brings its window to the front from any workspace.

- **Send to AI…** can open your coding agent with the text, without any choice in **Your AI**. See **AI and agents**.
- The package has a bar widget with the due records, a menu to find notes, and ways to save the clipboard, a crash or an update as a note. Nothing of it runs until you set it up: see `/usr/share/syspad/omarchy/README.md`.

## Command palette and quick open

- **Command palette**: Ctrl+Shift+P lists every action of syspad with its key, such as **Save**, **Redact secrets** or **Lines: Sort**. Type a few of its letters in order, such as `rdsc` for **Redact secrets**, and press Enter. Up and Down pick another row, Esc closes the list. An action that can't run now, such as an edit while the preview shows, stays in the list, greyed. After the actions come the notes repositories, as **Repository: <name>**, then **Move to repository: <name>** for the open note.
- **Quick open**: Ctrl+O lists the notes of the folder by title and project, the last changed first. Type a few letters of a title or a project and press Enter to open the note, or to go to its tab when it is open already.

## Shortcuts

| Key | Action |
|---|---|
| Ctrl+N | New note |
| Ctrl+W | Close the tab |
| Ctrl+Tab, Ctrl+PageDown | Next tab |
| Ctrl+Shift+Tab, Ctrl+PageUp | Previous tab |
| Ctrl+E | List of open notes |
| Ctrl+Shift+C | Copy the file path of the note |
| Ctrl+S | Save the note |
| Ctrl+P | Toggle the preview |
| Ctrl+L | Go to the project field |
| Ctrl+F | Search notes |
| Ctrl+G | Find in this note |
| Ctrl+H | Replace in this note |
| Ctrl+R | Run a command |
| Ctrl+M | Note's metadata editor |
| Enter | Continue a list, or end it on an empty item |
| Ctrl+Shift+V | Paste as a code block |
| Ctrl+B, Ctrl+I | Bold or italic |
| Ctrl+K | Link |
| Ctrl+T | Insert a `- HH:MM ` timeline line |
| Ctrl+Shift+D, Ctrl+Shift+K | Duplicate or delete the lines |
| Alt+Up, Alt+Down | Move the lines up or down |
| Ctrl+Shift+P | Command palette |
| Ctrl+O | Quick open a note |
| Ctrl+Shift+O | Notes repositories |
| Ctrl+1 to Ctrl+7 | Notes, Bookmarks, Templates, Attachments, Images, Tasks or Searches view |
| Ctrl+J | Go to a line |
| Tab, Shift+Tab | Indent or outdent the selected lines or the list item |
| F3, Shift+F3 | Next or previous match |
| Esc | Close the find bar, or clear the selection |
| F5 | Rescan the notes folder |
| F1 | This help |

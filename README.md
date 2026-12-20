# syspad

A Markdown notepad for system administrators. It is built to take notes fast: numbers, commands, long texts and source code.

syspad is one portable file. There is nothing to install on Windows or Linux.

## Run it

Download the binary for your system from the [Releases](https://github.com/t00m/syspad/releases) page.

- Windows: copy `syspad-windows-x86_64.exe` to any folder and run it.
- Linux and Raspberry Pi: install a package, or copy the portable program `syspad-linux-*` to any folder, make it executable with `chmod +x` and run it.

| Computer | Debian, Ubuntu, Raspberry Pi OS | Fedora, RHEL, openSUSE | Any distro | Portable |
|---|---|---|---|---|
| PC, 64-bit | `amd64.deb` | `x86_64.rpm` | `x86_64.AppImage` | `syspad-linux-x86_64` |
| Raspberry Pi and other ARM, 64-bit system | `arm64.deb` | `aarch64.rpm` | `aarch64.AppImage` | `syspad-linux-aarch64` |
| Raspberry Pi 2 or newer, 32-bit system | `armhf.deb` | none | `armhf.AppImage` | `syspad-linux-armv7` |

```bash
sudo apt install ./syspad_*_arm64.deb      # Debian, Ubuntu, Raspberry Pi OS
sudo dnf install ./syspad-*.x86_64.rpm     # Fedora, RHEL
chmod +x syspad-*.AppImage && ./syspad-*.AppImage
```

- `uname -m` shows your system: `x86_64`, `aarch64` or `armv7l`. The Raspberry Pi 1 and the first Pi Zero are not supported.
- PCs need glibc 2.28 or newer, ARM systems 2.31 or newer, such as Raspberry Pi OS 11.
- The AppImage and the portable program use the graphics libraries of your desktop. In an X11 session they also need `libxkbcommon-x11`.
- The packages and the AppImage keep notes in `~/.local/share/syspad/notes`. The portable program keeps them next to itself.
- On Wayland, a desktop shows the icon of a program's desktop entry, not the icon of its window. So when the AppImage or the portable program finds no `syspad.desktop`, it writes one with its icons to `~/.local/share`. This also adds syspad to the menu. If you move the program, the entry follows it at the next start. To remove it, delete `~/.local/share/applications/syspad.desktop` and the `syspad` icons in `~/.local/share/icons/hicolor`. An entry from a package or `scripts/install.sh` is never changed.

## Install from the sources on Linux

syspad runs without being installed. Install it to get a menu entry, its icon and the `syspad` command. You need a copy of this repository:

```bash
scripts/install.sh            # for you, in ~/.local
scripts/install.sh --system   # for all users, in /usr/local
```

- The script builds syspad, which needs Rust. To install a downloaded release instead, add `--binary syspad-linux-x86_64`.
- Run it without `sudo`. A system install asks for your password when it needs it.
- Run it again to update.
- It works with any desktop that follows the freedesktop.org standards, such as GNOME, KDE Plasma, Xfce, Cinnamon, MATE or LXQt.

An installed syspad keeps the notes of each user in `~/.local/share/syspad/notes`, and the choice of another folder in `~/.config/syspad/syspad.conf`. Notes of a portable copy are not moved: choose their folder with **☰ > Notes folder…**.

`scripts/uninstall.sh` removes your copy, and `scripts/uninstall.sh --system` the one for all users. Notes and settings are kept.

## Where notes live

Notes are saved in a `notes` folder next to the program, unless you installed syspad or use the AppImage. Copy the folder and you keep your notes. They are plain `.md` files, readable with any editor.

To use another folder, choose **☰ > Notes folder…**. It can have any name. syspad remembers it for future sessions. Your notes are not moved: copy them yourself, or use a backup. The choice is kept in `syspad.conf` next to the program, or in your user config folder if the program folder is read-only (`~/.config/syspad` on Linux, `%APPDATA%\syspad` on Windows).

To use a folder for one run only, start syspad with `--notes DIR`. This choice is not remembered as the folder in use, but the folder joins the repository list.

Notes repositories: the dropdown at the top of the left panel, right of the ☰ menu, shows the notes folder in use and switches to another one. Ctrl+Shift+O opens it. Each row shows the name, the folder and, for a git folder, its branch. A folder that can't be found, such as an unplugged disk, is greyed with **not found**. Switching asks first what to do with the unsaved text of each tab.

- Every folder you use is added to the list, named after its last part: at the first start, with **☰ > Notes folder…** or with **Add folder…** at the end of the dropdown.
- **Manage repositories…** renames, orders and removes them. Removing one never deletes its files; the folder in use stays in the list. The folder button of a row opens that folder in your file manager.
- In the command palette, **Repository: <name>** switches too.
- **Move to repository** moves a note to another repository of the list. Pick it in the note's ••• menu, in the selection bar for several notes, or as **Move to repository: <name>** in the command palette for the open note. The note keeps its file name and leaves the folder in use; its tab closes. The attachments and images it links are copied to the same folders there, and stay here too, because other notes may link them. Its bookmark moves with it. If a note of that name, or another file of a linked name, is already there, nothing moves. Several notes move one by one and stop at the first problem. With git sync on, the move is committed here, and also there when that folder syncs too; a note that holds a secret is not committed there, and the status bar says `not committed there` with the reason.

The list is kept in `syspad.conf`, one line each: `repository = Work | /home/me/notes/work | git@example.com:me/work-notes.git`. For a git folder the address of its upstream is kept, for a later clone on another computer. An address with a user name or password, such as `https://user:token@example.com/notes.git`, is not kept: syspad says so in the status bar.

Each note is named `{timestamp}-{project}.md`, for example `20261201_193400-infra-backup.md`. Files that use `_` after the timestamp, such as `20261201_191608_project_setup.md`, are notes too: the text after the separator is the project. syspad reads the project only from the filename, never from the file content.

- The timestamp is set when you create the note. It changes only when you use **Change timestamp…** in the note's menu.
- Pick a project from the list, which filters as you type. A name that matches no project creates a new one.
- With no project, the note goes under `unknown`.
- Project names are lowercased, spaces become `-`, and characters Windows forbids are removed.
- New notes use `-`. A note keeps its own separator when you save it.

## Saving

syspad saves a note only when you ask: press Ctrl+S or click **Save**. The status bar shows `*` while the note has unsaved changes. Choosing another project renames the file when you save.

Opening another note or tab, or starting a new note, never asks about unsaved changes: the note keeps them in its tab, which turns red, and several tabs can hold unsaved changes at once. syspad asks whether to save them, discard them or stay when you close a tab that has them (a tab you don't see is shown first), choose another notes folder or close the window. For the last two it asks for each such tab in turn; **Cancel** stops there.

An empty note is never saved: if you delete all the text of a note, its file keeps the last text.

If another program changed the file of the open note, syspad does not overwrite it. It asks whether to keep both, keep your text or load the file. If a save fails, your text stays in the editor and the status bar shows why.

### Drafts

While a tab has unsaved changes, syspad writes a draft of its text every 30 seconds, and only when the text changed. Each tab has its own draft. Drafts are not notes: they live outside the notes folder, so git sync never sees them.

- Packages and the AppImage: `~/.local/share/syspad/drafts/<id>/`, or under `$XDG_DATA_HOME`.
- Portable, and on Windows: a `drafts` folder next to the program.

`<id>` stands for the notes folder, and a file `folder` in it names that folder. On Linux the folder is readable only by you. Drafts keep the text as typed, secrets included.

A save, a discard or closing the tab deletes the draft. If syspad stops before that, after a crash, a kill or a power cut, the next start shows **Unsaved text found** with each draft: its note, project and time. **Restore** opens one as an unsaved note, in its note if the file still exists, else as a new note in that project. The other drafts stay in the list, so you can restore them too, each in its own tab. **Discard** and **Discard all** delete drafts, and **Later** keeps them. If a draft can't be written, the status bar says `Can't write draft:` and why, once.

## Command line

```
syspad [--notes DIR]                                       open the window
syspad [--notes DIR] [-p PROJECT] [--redact] [-t TITLE] -  save standard input as a note
syspad [--notes DIR] [-p PROJECT] [--redact] FILE...       copy files into new notes, then open the window
syspad [--notes DIR] [-p PROJECT] [--redact] --run CMD     run a shell command and save its output as a note
syspad [--notes DIR] [-p PROJECT] --import                 open the window and pick files to copy into notes
syspad --register                                          add syspad to "Open with" in Windows Explorer
syspad --unregister                                        remove syspad from "Open with" in Windows Explorer
```

The `-` saves what comes from a pipe, prints the path of the new note and exits. No window opens, so it also works over ssh:

```bash
journalctl -u nginx | syspad -p infra -
```

- Without `-p`, the note goes under `unknown`.
- The text is saved as it comes, unless you give a title. Bytes that are not UTF-8 are replaced.
- With `-t TITLE`, the note starts with the title as heading, then where and when it was captured, then the text in a code block. Logs then keep their lines in the preview: `journalctl -u nginx -p err | syspad -p web01 -t "nginx errors" -`
- The exit code is 0 if the note was saved, 1 if it was not and 2 for wrong arguments.
- If the window is open, the new note shows up there within two seconds.

### Save the output of a command

`--run` runs a command in the shell (`sh` on Linux, `cmd` on Windows), waits for it, saves a note and prints its path. No window opens.

```bash
syspad -p web01 --run "df -h; free -m"
```

The note looks like this:

````markdown
# df -h; free -m
Ran on `web01` at 2026-12-08 22:15:03, exit code 0.

```console
$ df -h; free -m
Filesystem      Size  Used Avail Use% Mounted on
...
```
````

- What the command writes to standard error follows in its own block.
- The command gets no input, so it can't ask for a password.
- The exit code of syspad is 0 when the note is saved, whatever the command returned. A command that fails is reported on standard error.

### Hide secrets

`--redact` hides passwords, tokens and private keys before the note is saved. Each one becomes `[REDACTED]`, and syspad prints how many it found:

```bash
env | syspad --redact -p infra -
syspad --redact -p app /srv/app/.env
```

It finds:

- Values after keys such as `password`, `passwd`, `secret`, `token`, `api_key` or `credential`, written as `key=value`, `key: value` or `"key": "value"`. In a config file line such as `password = a b`, the rest of the line is hidden.
- The word after the scheme of `Authorization` headers: `Authorization: Bearer [REDACTED]`.
- The password in URLs: `https://user:[REDACTED]@host`.
- Tokens of GitHub, GitLab, Slack, Stripe, OpenAI and AWS access keys, and JSON web tokens, anywhere in the text.
- The body of PEM private keys. Certificates and public keys are kept.

Values such as `$DB_PASS`, `{{ vault_pw }}`, `<token>`, `%s` or `****` are not secrets and stay. Redaction is a help, not a guarantee: read the note before you share it.

In the window, right click in the editor and choose **Redact secrets**. The note changes in the editor only; Ctrl+S saves it and Ctrl+Z takes the change back.

Files given as arguments are copied into new notes; see [Import files](#import-files). The exit code is 0, or 1 if any file was not imported. `-` and files can't be used together.

### One window per notes folder

If a syspad window is already open on the same notes folder, a new start doesn't open a second window. It hands its work to the open one and exits right away:

- `syspad` brings the open window to the front.
- `syspad FILE...` copies the files into notes, prints their paths, and opens them as tabs in the open window. The exit code comes at once.
- `syspad --import` opens the file picker in the open window.

A start with another `--notes` folder gets its own window. On Wayland, the desktop may only mark the open window instead of raising it.

The open window listens on a local port, only on `127.0.0.1`. Its port and a random token are kept in a lock file only you can read: `$XDG_RUNTIME_DIR/syspad` (or `~/.config/syspad`) on Linux, `%LOCALAPPDATA%\syspad` on Windows. A lock file left by a crash is replaced by the next start.

## Import files

syspad copies a file into a new note. The file itself is never changed. Each note starts like this:

````markdown
# nginx.conf
`/etc/nginx/nginx.conf`

```nginx
server { ... }
```
````

- The first line is the file name, the second its full path, the third is empty.
- `.md` and `.markdown` files follow as they are. Other files go in a code block, with the language for `.sh`, `.py`, `.yml`, `.json`, `.toml`, `.ini`, `.rs`, `.ps1`, `Dockerfile`, `Makefile` and `nginx.conf`.
- Windows line endings become Linux ones, and a byte order mark is dropped.
- Bytes that are not UTF-8 are replaced, and syspad says so.
- Binary files, folders, files larger than 5 MB and files that can't be read are not imported.

There are four ways to import:

- **Command line**: `syspad -p infra /etc/nginx/nginx.conf`. Several files give several notes. Without `-p` the notes go under `unknown`.
- **☰ > Import files…** picks one or more files. The notes go under `unknown`. Each new note opens in a tab of its own; a note with unsaved changes keeps them in its tab.
- **`syspad --import`** opens the window and the same file picker. `-p` sets the project.
- **Open with** in the file manager. On Linux, the packages and `scripts/install.sh` add syspad for text and Markdown files, and the desktop menu entry gets an **Import into syspad** action. On Windows, run `syspad --register` once, or use **☰ > Register file types**. It adds syspad for `.txt`, `.md`, `.markdown` and `.log` files, for your user only. `syspad --unregister` or **☰ > Unregister file types** removes it.

Each new note opens in its own tab; the last one is active. Files that were not imported, or not cleanly, are listed in an **Import** dialog, and also printed to the terminal.

## Browse

The left panel starts with the ☰ menu (backup, restore, notes folder, import, git sync, settings, help and about), then a dropdown with its six views, each shown with its icon and name: **Notes** (Ctrl+1), **Bookmarks** (Ctrl+2), **Templates** (Ctrl+3), **Attachments** (Ctrl+4), **Images** (Ctrl+5) and **Tasks** (Ctrl+6). The keys work from anywhere, and the command palette has them too, as **View: Notes** and so on.

**Notes** lists the notes of this month and last month, newest first: the **Recent** period. The last row says how many older notes it hides; click **Show all** to see every note. Narrow the list down with:

- **Search**: words or a phrase. Ctrl+F jumps here and selects the old search.
  - Case and accents don't matter: `cafe` finds `Café`. Ligatures and full-width letters match their plain forms, `ss` finds `ß`, and Greek final `ς` matches `σ`.
  - Several words find notes that contain all of them, anywhere. Put a phrase in quotes to match it exactly: `"disk full"`.
  - The note text, its project and its filename are searched. Each result shows the first line that matches. Click it to open the note at that line.
- **Project**: All, or one project. The list shows how many notes each project has.
- **Metadata**: notes whose metadata gives a value to a property, such as Product is RHEL. Pick the property, then the value; each shows how many notes use it. The filter shows once a note has metadata.
- **Period**, next to Project: Recent, All, Year, Month, Week (Monday to Sunday) or Day. syspad starts at Recent, and so does another notes folder. A search looks in every note while the period is Recent; Year, Month, Week and Day still narrow it. Use `<` and `>` to step to the previous or next period. For Month, Week and Day a calendar shows; days with notes are underlined, and a click shows that day (or its week, in week view).

**Bookmarks** lists the notes you bookmarked, newest first, one row per note with its date and time. They have a ★ in every list.

**Templates** lists the texts a new note can start with. See below.

**Attachments** lists the files you keep next to your notes, and **Images** the pictures. See [Attachments and images](#attachments-and-images).

**Tasks** gathers the open work of all notes. See [Tasks](#tasks).

In **Notes**, the notes sit in a tree, newest first: a row per year, such as `2026 (42)`, under it a row per month, such as `12 December (17)`, under that a row per day, such as `17 Thu (3)`, and under the day its notes. Each row says how many notes it holds.

- Click a year, month or day to show or hide what is under it. Closing a year and opening it again shows its months and days as you left them.
- At start the newest year, its newest month and its newest day are open, and the rest closed. syspad keeps your choices while you change filters, until you quit it.
- A search opens every year, month and day with a match. Clearing it brings the tree back as it was.
- A note you open from elsewhere, such as quick open, opens its year, month and day.
- Ctrl+click and Shift+click select only notes you can see: closing a row drops the notes under it from the selection.

Each note row shows the time (with the date in **Bookmarks**), the project in blue, then the title. Click a row to open the note in a tab, in the preview. A note with nothing after its metadata opens in the editor. Change its project and save to rename the file.

The lists follow the notes folder: a note that another program, or another syspad, adds, renames or removes shows up within two seconds. F5 reads the folder at once.

The left panel takes at most a third of the window.

### Actions on a note

Click a note to open it. The ••• button, or a right click on the note, opens a menu with all actions: **Open**, **Edit**, **Duplicate**, **Change timestamp…**, **Bookmark**, **Export…**, **Export as HTML…**, **Move to trash** and, with more than one repository, **Move to repository**.

The same menu opens with a right click on a tab, on a note in **Bookmarks**, and on a record, a note or a box in **Tasks**. There it starts with **Show in Notes**: it goes to the Notes view and clears only the filters that hide the note: a period that leaves it out becomes **All**, another project becomes all projects, and a search or metadata filter that doesn't find it is cleared. Its year, month and day open, the list scrolls to it, and the note opens in a tab, if it is not the active one.

- **Edit** opens the note in the editor.
- **Duplicate** saves a copy of the note as a new note, with the current time and the same project, and opens it. If the note is open with unsaved changes, syspad asks first.
- **Change timestamp…** gives the note another date and time, for a note written after the fact. Type it as `YYYY-MM-DD HH:MM:SS` and click **Change**: syspad renames the file, for example `20261201_193400-infra.md` to `20261130_080000-infra.md`, and keeps its text, project and bookmark. The note then sorts under its new day. If another note already has that name, syspad says so and changes nothing. With unsaved changes it asks first. The command palette has it too, for the open note.
- **Bookmark** marks the note; **Remove bookmark** takes the mark away. Bookmarks are kept in `notes/.bookmarks`.
- **Move to trash** moves the note to `notes/.trash` after you confirm. Restore it with your file manager.

### Select several notes

- Ctrl+click adds a note to the selection or takes it out.
- Shift+click selects all notes from the last one you clicked. Ctrl+Shift+click adds them to the selection.
- **Clear**, Esc or a click on a note ends the selection.

The buttons below the list act on all selected notes: **Export…**, **Bookmark**, **Move to trash** and **Move to repository**. The ••• menu always acts on its own note only. Notes that a search or filter hides leave the selection.

### Export

One note is saved as a `.md` file, several notes as a zip file. Notes are exported as saved: unsaved changes are left out. **☰ > Restore…** can read that zip. If the file exists, syspad asks first: the button becomes **Replace**. A file you chose in the system file dialog was already asked about there. The same goes for **Back up…** and **Export as HTML…**. On Linux, only you can read the exported file.

**Export as HTML…** saves one note as a web page, for someone who doesn't use syspad, or as a PDF:

- The page is one `.html` file. Its images are inside it, so it can be mailed alone. Pictures over 10 MB, and pictures on the web, stay links.
- It looks like the preview: headings, code blocks, tables, task boxes and KB4IT admonitions. After the note come a **Linked from** section, with the notes that link to it, and a **Metadata** section with its properties as a table. Printed, the metadata starts on a page of its own. It has no scripts.
- Once saved, it opens in your web browser. Print it there, choosing **Save as PDF**, to get a PDF. The page has print styles: no code block, table or picture is cut between two pages.
- The command palette has **Export as HTML…** for the open note. Like **Export…**, it exports the saved text.

## Tasks

**Tasks** (Ctrl+6, or **View: Tasks** in the command palette) gathers the open work of all notes of the folder, as a tree. **Open records** and **Open boxes** start open; the nodes under them start closed: click one to expand it. The box at the top filters the tree by title, project, kind, status, priority or box text, and opens every node while it has text.

- **Open records**: notes whose metadata makes them a record still open: `WorkType` is Change, Incident, Task or Meeting, and `Status` is New, Open, Draft or Planned. They are grouped in one node per kind: Change, Incident, Task and Meeting. In each, the highest `Priority` comes first, from Critical to Low, then notes without one; within a priority, the newest first. Each row shows the title, then the kind, status, priority, project and date.
- **Open boxes**: every `- [ ]` box not ticked yet, in one node per note, named by its title and project, newest note first. Boxes inside code blocks don't count, as in the status bar.

Click a record to open its note. Click a box to open its note at that box. A right click on a record, a note or a box opens the note menu of the Notes view, with **Show in Notes** first. Tick the box in the preview and save: it leaves the list. The lists follow every save, and every change another program makes.

## Templates

A template is a `.md` file in the `resources/templates` folder inside the notes folder. Its filename is its name.

In the **Templates** view:

- Click a template to start a new note with its text. Templates never change an existing note.

A new note always asks first. The blue ➕, Ctrl+N and **New note** in the command palette open **Choose a template**, with **Free style** (an empty note) at the top and the templates below it. Click one, or move with the Up and Down keys and press Enter. Esc or **Cancel** starts nothing. A notes folder without templates starts an empty note at once.
- **New template** creates one. ✏ edits its name and text. 🗑 moves it to `.trash`.
- Files you copy into `resources/templates` show up after F5.

A notes folder without a `resources/templates` folder gets eight templates: Change, Incident, Meeting, Note, Post, Procedure, Report and Task. They are the techdoc skeletons of [KB4IT](https://github.com/t00m/KB4IT/), with the Note's metadata at the top, `{{user}}` as Author and `{{date}}` as Date. syspad adds them once, when it opens the folder. A folder that has a `resources/templates` folder, even an empty one, keeps it as it is. A folder that does not exist yet gets them when the first save creates it. A git checkout gets them too. With sync on, syspad first waits for the first sync, so a server that already has templates wins. If none came, syspad adds the defaults and commits them as `syspad: add the default templates`, and the next sync pushes them.

A note from a template is a new note like any other: Ctrl+S saves it.

A template can hold placeholders. The new note gets their values; the template keeps them:

| Placeholder | Becomes |
|---|---|
| `{{date}}` | the date, such as `2026-12-08` |
| `{{time}}` | the time, such as `22:10` |
| `{{datetime}}` | both, such as `2026-12-08 22:10` |
| `{{hostname}}` | the name of this computer |
| `{{user}}` | your user name |
| `{{os}}` | `linux` or `windows` |

Write them exactly like this, without spaces. Anything else in braces, such as an Ansible `{{ inventory_hostname }}`, stays as it is.

## Attachments and images

An attachment is any file you keep with your notes: a config file, a PDF, a log. Images are pictures: png, jpg, jpeg, gif, svg, webp and bmp. Both are kept as they are, in the KB4IT layout of the notes folder:

| Folder | Holds |
|---|---|
| `resources/templates` | templates |
| `resources/attachments` | attachments |
| `resources/images` | images |

They are not tied to a note; a note links to them. The **Attachments** view lists `resources/attachments`, the **Images** view lists `resources/images`. Both work the same way:

- The search box filters the list by file name. Case doesn't matter.
- Click a file to copy its link, ready to paste into a note: `[nginx.conf](resources/attachments/nginx.conf)` or `![error.png](resources/images/error.png)`. A name with a space or a parenthesis gets `<...>` around its path, so the link still works. The status bar shows what was copied.
- ↗ opens the file with the program your system uses for it (`xdg-open` on Linux, Explorer on Windows).
- ✏ renames it. Links to the old name in notes are not changed.
- 🗑 moves it to `.trash` after you confirm.
- **+ Add attachment** and **+ Add image** copy one or more files in. The original files are not changed.

The extension decides where a file goes, whatever view you add it from: images to `resources/images`, any other file to `resources/attachments`.

You can also drop files on the window. On the Attachments or Images view they are added at once. On another view syspad asks: **As attachments**, **As notes** (imported like **☰ > Import files…**) or **Cancel**. Dropping files needs X11, XWayland or Windows: a native Wayland session does not pass dropped files to syspad. The add buttons work everywhere.

- A file larger than 10 MB is not added.
- A name that is taken gets ` (2)`, ` (3)` and so on before its extension. Nothing is overwritten.
- Files that can't be added are listed in a dialog, with the reason.

In the preview, a click on a link to `resources/attachments/...` or `resources/images/...` opens the file. If it is not there, the status bar shows `Attachment not found: <name>` or `Image not found: <name>`.

Only the files directly in each folder are listed. Hidden files and subfolders are left out.

### Folders of syspad 1.5.0

syspad 1.5.0 and older kept templates in `.template` and attachments in `.attachments`. When syspad opens such a folder, it moves them by itself:

- Templates go to `resources/templates`. Attachments go to `resources/images` or `resources/attachments`, by extension.
- Links in notes, `(.attachments/name)` and `(<.attachments/name>)`, are changed to the new path. Other text is not touched.
- If the new folder has a file with the same name and the same content, the old copy is dropped. If the content differs, the old one gets ` (2)` and its links follow.
- The old folders are removed once they are empty. Subfolders and hidden files stay where they are.
- With sync on, the move waits for the first sync, then goes into one commit: `syspad: move templates and attachments to resources`.
- A file that can't be moved stays where it was, and the status bar says why.

Another computer that still runs 1.5.0 may make `.template` again. 1.5.1 moves it the next time it opens the folder.

## Find in a note

Ctrl+G or **Find** opens the find bar. It also opens when you click a search result.

- All matches are marked. Enter and F3 go to the next one, Shift+Enter and Shift+F3 to the previous one. Esc closes the bar.
- Case, accents and the number of spaces don't matter, as in the notes search.
- The preview marks the paragraph, list item or code block that holds the match.

Ctrl+H, or **Replace…** at the right of the find bar, shows a second row to replace matches. The command palette has it as **Replace in this note**.

- Type the new text in **Replace with**. It goes in as typed: the match ignores case and accents, the new text does not.
- **Replace**, or Enter in that box, replaces the current match and goes to the next one. With no current match, it goes to the first one first.
- **Replace all** replaces every match of the note at once, and the status bar says how many.
- Replacing switches to the editor. Nothing is saved until Ctrl+S, and Ctrl+Z takes the change back.

## Backup and restore

**☰ > Back up…** saves all notes, templates, attachments, images and bookmarks to a zip file, as saved: unsaved changes are left out. Inside the zip they keep their folders, such as `resources/images/error.png`. The trash, the settings and other files are not included. A backup made by 1.5.0, with `.template/` and `.attachments/`, restores into the new folders. On Linux, only you can read the file.

**☰ > Restore…** adds the notes from a backup zip, or from a folder with notes. It never deletes or overwrites anything:

- A note you already have with the same text is skipped.
- If the text differs, both are kept. The restored note gets the next free second in its timestamp.
- An attachment that differs from yours is kept as `name (2).ext`; the same file is skipped.
- syspad 1.5.0 and older restore only the notes and bookmarks of a 1.5.1 backup.

You can type the paths. The buttons that open a system file dialog need a desktop portal or `zenity` on Linux.

## Sync with git

syspad can keep the notes folder in sync with a git server (GitLab, GitHub, Gitea or a plain SSH host), so the same notes are on your laptop, a jump host and a Windows desktop. It runs the `git` program you have installed. It does not need, or use, any web API.

What you need:

- `git` 2.25 or later on the PATH (the Linux package, or Git for Windows).
- A **private** repository. Notes often hold passwords and host names, and a push sends them to the server.
- A login that works without a prompt: an SSH key loaded in `ssh-agent` or Pageant, or a credential helper. syspad runs git with no terminal, so it can't answer a password or host key question. A command that would ask fails, or stops after the timeout.

Choose **☰ > Sync with git…**. The window checks each step and tells you what is missing:

1. **git**: its version, or a link to download it, and **Check again**.
2. **Server**: if the notes folder is not connected yet, create an empty private repository on your server (on GitHub: New repository, Private, without a README), paste its address and click **Connect**. If git doesn't know your name and email yet, the window asks for them; they are saved in the notes folder's repository only. Connect then:
   - makes the notes folder a git repository if it is not one, with the remote `origin`;
   - commits the notes of the folder, except notes with a possible secret, which it asks about one by one;
   - pushes them if the server is empty, or brings in the notes already on the server (from another computer, for example) and syncs both.

   If the connection fails, the window shows git's error and a hint, for example how to set up an SSH key.
3. **Sync**: for a folder that already had an upstream, the window shows the server and **Turn on sync**. With sync on, it shows the last sync, **Sync now** and **Turn off sync**.

The notes folder and the repository on the server can have any name.

A notes folder inside another repository is refused: its commits would go to that repository. The window names the repository it is in. Choose another notes folder, or move your notes to a folder of their own. If `.syspad.conf` is already in the repository, run `git rm --cached .syspad.conf` and commit: its sync settings belong to one machine.

With sync on:

- Each save, rename, duplicate, import, move to the trash, bookmark change, template change and attachment change is committed at once, with a message such as `syspad: save 20261210_101500-infra.md`. An added attachment is committed as `syspad: add <name>`. Only those files go into the commit: anything else you staged stays staged.
- Before each commit, syspad looks for secrets the same way `syspad --redact` does, in notes, templates and the text files among attachments and images, such as a `.conf` or an `.svg`. Binary files are not checked. If it finds one, it asks: **Redact and commit** replaces each secret with `[REDACTED]` and commits, **Commit anyway** commits the text as it is, **Keep local** leaves the file uncommitted and asks again at its next save.
- A sync fetches from the upstream, pulls with rebase only when the server has new commits, then pushes the current branch to it. It runs when syspad starts, every 5 minutes, and when you click **Sync now** in the sync window. The status bar shows **✔ Synced 10:42**, **🔄 Syncing…** or **⚠ Not synced**; hover over it for details, click it to open the sync window. Local commits are kept when a sync fails.
- syspad never force-pushes, deletes branches or changes a remote. It adds the remote `origin` only when you connect a folder that has none.

When sync is turned on, syspad adds these lines if they are missing, keeps yours, and commits the files as `syspad: set up sync`. Before each sync it adds any `.gitignore` line that is still missing the same way.

- `.gitignore`: `.syspad.conf`, `.trash/` and `.syspad-metadata.json`, then temporary files that never belong on the server:
  - Office and LibreOffice: `~$*`, `~*.tmp`, `.~lock.*#`
  - Windows and macOS: `Thumbs.db`, `desktop.ini`, `.DS_Store`
  - Linux editors and desktops: `*~`, `.*.swp`, `.*.swo`, `.*.kate-swp`, `\#*#`, `.#*`, `.directory`, `.Trash-*`, `.nfs*`, `.fuse_hidden*`
  - syspad's own save file, left only if it crashed while saving: `.*.tmp`
- `.gitattributes`: `.bookmarks merge=union` (bookmarks of two machines merge) and `*.md text eol=lf`

Conflicts:

- A note changed on two machines is never merged line by line. Your version is saved as a new note in the same project, the file takes the server's version, and both are committed as `syspad: keep both <file>` and pushed. The status line names the new note.
- A conflict in any other file, a template or an attachment for example, stops the sync. The sync window lists the files and shows how to keep either version. syspad doesn't sync a repository that is in the middle of a merge, rebase or cherry-pick.
- A note that a pull deletes is copied into `.trash/` first.
- If a pull changes the open note and it has unsaved text, syspad asks what to do, as for any change made outside it.

Temporary files and files open in other programs:

- A temporary file that was committed before, such as `~$Tracker.xlsx`, is taken out of git before the pull and committed as `syspad: stop tracking temporary files`. It stays on disk.
- On Windows, a program that has a file open, such as Excel, Word or LibreOffice, locks it, and git can't change a locked file. A rebase rewrites the files changed on the server, the files your unpushed commits changed, and every file with uncommitted changes (they are put aside and back). Before the pull, syspad checks each of those files: an owner file beside it (`~$Tracker.xlsx`, `.~lock.plan.ods#`) or a failed test open with delete access means it is locked. Then syspad stops before the pull and shows **Tracker.xlsx is open in another program**: close it and click **Sync now**. Nothing is half done. If the report names an owner file and the file is not open anywhere, delete the owner file. The timed syncs keep running, so the sync goes on by itself once the file is closed. With nothing new on the server there is no pull, so an open file never stops the sync then.
- Each report and `sync.log` say what the check found, for example `Before the pull: rewrites Tracker.xlsx; locked: Tracker.xlsx`.

When a sync fails, the sync window shows a title, why it happened, numbered steps to fix it, and a folded **Git output** section with each failed command, its exit code and its full output. syspad recognises an unfinished rebase, merge or cherry-pick (with the state of HEAD, uncommitted files and any autostash), a file open in another program, an abort that could not write a file (on Windows, often a file open in Excel), a conflict outside notes, a refused login, an unreachable server, an untrusted certificate, a refused push, a detached HEAD, a missing name and email, a lock file, a timeout and a missing upstream. Anything else shows git's full output. git runs with `LC_ALL=C` and `LANGUAGE=C`, so its messages are in English.

- **Copy details** copies the report as text for a support request. User names and passwords in addresses become `***`.
- **Retry sync** syncs again.
- **Quit the unfinished rebase** (or merge, cherry-pick) runs `git rebase --quit`, only while your branch is checked out: files, commits and any autostash stay. syspad never offers `--abort`, which resets tracked files.
- **Remove lock file** deletes a git lock file older than `git_timeout`.
- **Set name and email** runs `git config user.name` and `git config user.email` for this repository only.

Each fix shows its command and runs only after **Run fix**. For problems only you can fix (unfinished state, failed abort, conflict outside notes, detached HEAD, missing name and email, lock file) the timed syncs pause until you click **Sync now**, **Retry sync** or a fix works. Each report is also appended to `sync.log` next to `syspad.conf` (never in the notes folder); past 1 MiB only the newest half is kept.

Timing, in **☰ > Settings…** or in `notes/.syspad.conf`:

```
git_sync_interval = 5
git_timeout = 60
```

`git_sync_interval` is in minutes (1 to 1440), `git_timeout` in seconds (10 to 600). A value out of range uses the default. If you set `GIT_SSH_COMMAND`, `GIT_SSH` or `core.sshCommand` (for example `plink -batch`), syspad keeps it; otherwise it runs SSH with `BatchMode=yes`.

## Help

**☰ > Help…** or F1 opens a guide to all of syspad, git sync included, with a list of its sections. It is built into the program from [docs/help.md](docs/help.md). **☰ > About syspad…** shows the version, the website, the author and the license.

## Tabs

Each note you open gets its own tab above the editor. A note is open only once: click its row again to go to its tab. In the notes list, notes open in a tab have a light tint, and the note of the active tab also has an outline.

- A note you open shows in the preview, unless it has nothing after its metadata. New notes, notes from a template, duplicates and restored drafts open in the editor.
- Every tab keeps its own undo history and its own preview setting, also when syspad loads a newer version of its file.
- The tab of a note with unsaved changes is red; the active one also has a blue line at its bottom. Hover it to see the file name and `not saved`.
- Close a tab with the × at its right end, a middle click or Ctrl+W. If the note has unsaved changes, syspad shows the tab and asks first.
- A right click on the tab of a saved note opens the note menu of the Notes view, with **Show in Notes** first.
- Opening another note or tab never asks about unsaved changes; several tabs can be red at once.
- ➕, left of the tabs, and Ctrl+N start a new note. They use a tab that is still empty, if there is one.
- When you go to a tab whose file was changed by another program, syspad loads the new text.
- Tabs are not remembered: syspad always starts with one empty note.

## Editor top bar

Each button shows an icon and its name; hover it to see its shortcut. In a window too narrow for the names, only the icons stay. On the left: the project, then the note's actions. On the right: the views of the note and the text looks.

- **Project** picks the project of the note. Empty means `unknown`.
- **Save** saves (Ctrl+S).
- **Preview** shows the preview, and shows as pressed while it is on (Ctrl+P).
- **Find** finds text in the note (Ctrl+G).
- **Run** runs a command and inserts its output (Ctrl+R). See [Run a command](#run-a-command).
- **Metadata** opens the Note's metadata editor at the right of the note (Ctrl+M); in the preview, the metadata shows there to read. See [Note's metadata](#notes-metadata).
- **Outline** shows or hides the list of headings at the right of the note. Click a heading to go to it, in the editor or the preview. Drag the panel edge to make it wider, or to close it.
- **Aa** opens a menu with **A-** and **A+** for the text size, the theme, and a list of all fonts installed on your computer for the editor and preview. **Theme** is **System** (light or dark, as your system), **Light** or **Dark**. Both themes use high-contrast text, near black or near white, on soft grey panels, with blue for selections and links. **Default font** goes back to the built-in fonts. Bold text and headings use a real bold face, in the editor and the preview: the bold of the chosen font if it has one, else the bold fonts built into syspad.

Copy and Paste are in the editor's right-click menu, on Ctrl+C and Ctrl+V, and in the command palette. **Copy** with nothing selected copies the whole note; in the preview, the palette's **Copy** copies the whole note as Markdown.

Help and About are in the ☰ menu. F1 opens the help.

The status bar at the bottom sums up the note: its kind from the Note's metadata, such as Procedure or Change, or **Note not classified yet**, then its lines, words and characters, the cursor line and column, and how many task boxes are ticked, such as `3/7 done`. Messages from syspad follow. The sync state and the time of the note stay on the right.

Language, text size, theme, font and whether the TOC, the metadata editor and line numbers show are the look of the window. They are saved for this computer in `syspad.conf`, next to `notes =`, and are the same for every notes folder. Git sync and its timing are saved for each notes folder in `notes/.syspad.conf`. The first start of 1.6.0 moves the look from the notes folder to `syspad.conf`, so nothing changes on screen.

**☰ > Settings…** shows all the options in one window, under **This computer** (`syspad.conf`) and **This notes folder** (`notes/.syspad.conf`): language, text size, font, theme, TOC, line numbers, the git sync interval and the git timeout. A change is saved and used at once. **Restore defaults** resets them all, but leaves sync on or off as it is. Sync itself is turned on or off in **☰ > Sync with git…**.

### Language

**☰ > Settings… > Language** chooses the language of the window: **System default**, English, Español, Deutsch, Français, Português (Brasil) or Italiano. **System default** follows the language of your computer, and English when syspad doesn't have it. The change shows at once, with no restart. It is kept as `language` in `syspad.conf` (`system`, `en`, `es`, `de`, `fr`, `pt-BR` or `it`), and **Restore defaults** sets it back to **System default**.

The whole window follows it: menus, editor, notes list, dialogs, the metadata panel and its checks, the sync window, the command palette, and month and day names. KB4IT property names and values (`Category`, `Status: New`) stay as KB4IT writes them, and git's own output stays as git prints it. German, French, Portuguese and Italian are marked **(beta)**: they have not been reviewed by a native speaker yet. In other languages the row reads, for example, **Idioma (Language)**, so you can always find the way back to English. The help, the command line, **Copy details** of a sync report and `sync.log` stay in English. Translations are built into the program, in `assets/i18n/`.

Right click in the editor for Copy, Paste, Paste as code block, Lines, Insert timestamp, Insert timeline line, Run command…, Redact secrets and Select all. The timestamp looks like `20261203 09:15:00` and goes in at the cursor. Right click in the preview for Copy selection and Copy note.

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
- **Lists**: Enter at the end of a list item starts the next one, with the same indent and marker. Numbers go up by one, and a task item starts unticked: `- [x] drain web01` gives `- [ ] `. Enter on an item that holds only its marker ends the list.
- **Timeline**: Ctrl+T, or **Insert timeline line** in the editor menu, adds `- HH:MM ` with the current time, for the timeline of an incident. On a blank line it goes there; on a line with text it goes below it.
- **Paste as code block**: Ctrl+Shift+V, or **Paste as code block** in the editor menu, pastes the clipboard inside a code fence of three backticks, on lines of its own. Terminal colour codes and carriage returns are removed. When the first line starts with `$ `, the fence is marked `console`. Ctrl+V still pastes plain text.
- **Lines**: Ctrl+Shift+D duplicates the lines the cursor or selection touches, Ctrl+Shift+K deletes them, and Alt+Up and Alt+Down move them. The **Lines** submenu of the editor menu has the same commands, plus **Sort**, **Unique**, **Reverse** and **Trim trailing spaces**. These four work on the selected lines, or on the whole note when nothing is selected. Sort compares characters, so `web10` comes before `web2`. Unique keeps the first copy of each line, in place.
- **Line numbers**: **Aa > Line numbers** numbers each line at the left of the editor. A line that wraps gets one number. The choice is kept as `line_numbers` in `syspad.conf`, for this computer; it is off at first.
- **Go to line**: Ctrl+J opens **Go to line**. Type a line number, or a line and a column such as `412:7`, and press Enter. A number outside the note shows `Line 1 to <count>`. Esc closes it. In the preview, Ctrl+J goes back to the editor first. The status bar shows where the cursor is, as `Ln 12, Col 5`.
- **Indent**: Tab and Shift+Tab add or remove two spaces at the start of the selected lines, which stay selected. With nothing selected, they do the same on a list item. Elsewhere, Tab inserts a tab.

## Run a command

Ctrl+R, **Run** in the top bar or **Run command…** in the editor menu opens a dialog. Type a command and press Enter or **Run**.

- The command runs in `sh` on Linux and `cmd` on Windows, in your home folder. The window keeps working while it runs, and the output shows as it comes.
- **Stop** ends the command and every program it started.
- When it ends, the dialog shows how long it took and its exit code. **Insert into note** puts the same text as `--run` at the cursor: where and when it ran, the exit code, the command with its output, and standard error. Tick **Hide secrets** first to redact it.
- Nothing changes in the note until you choose **Insert into note**, and Ctrl+S saves it as usual. **Close** leaves the note as it was.
- The dialog opens again with the last command.

There is no terminal. The command gets no input, pagers and colors are turned off, and color codes are removed from the output. So commands that ask for a password or need a terminal, such as `top` or `vim`, can't work here: they end with an error. `sudo` works only where it needs no password, and then the command runs as root: check it before you press Enter. Each stream keeps at most 1 MB of output.

## Preview

Ctrl+P switches between the editor and the preview. A note you open starts in the preview (see [Tabs](#tabs)).

The preview shows the note in a centred column of about 90 characters, with room between blocks. Headings get larger by level, down to level 5, with a line under the first two levels. Quotes have a bar on their left, code blocks a grey background, and list items line up their text, also on wrapped lines.

Text you copy from the preview goes to the clipboard as Markdown source, so links and formatting are kept:

- Plain words inside one paragraph are copied as they are.
- Otherwise, every block your selection touches is copied whole, from its source.

Task lists such as `- [ ] drain web01` show a check box. A click ticks it and writes `[x]` in the note; Ctrl+S saves it. This makes a note a checklist you can follow during a change. While a note has task boxes, the status bar shows how many are ticked, such as `3/7 done`.

Each code block has a **Copy** button in its top right corner. It copies the code as it is, ready to paste in a terminal. In a `console` block, such as the ones `--run` writes, it copies only the commands: the lines after a `$ ` or `# ` prompt, without the prompt and without the output. A line that ends with `\` takes the next line with it.

Tables show as a grid with a bold header row on a grey band, and padded cells. A table wider than the preview scrolls sideways. Column alignment (`:---:`) is not shown.

`~~text~~` shows struck through. A KB4IT admonition, `!!! warning "Title"` with its text indented by four spaces, shows as a tinted box with a bar on its left and the title in capitals, as on a KB4IT techdoc site. It can hold lists, code, tables and other admonitions, and can sit inside a list item. See [Formatting toolbar](#formatting-toolbar).

Images show in the note: `![error](resources/images/error.png)` draws the picture. png, jpg, gif, webp, bmp and svg work. A path is read from the notes folder; a full path works too.

- A picture keeps its own size, unless it is wider than the column: then it is scaled down, and keeps its shape.
- It sits on its own line. Hover it to see its alt text, or its file name without one. A click opens the file, as its link does.
- A picture that can't be found, and one on the web, stays a link with its alt text. syspad never downloads anything.
- A picture changed by another program shows again as it is now.

A link to another note opens it. See [Links between notes](#links-between-notes).

## Links between notes

A note links to another one with the other note's file name, as KB4IT does: `[Kernel update](20261201_193400-infra.md)`. `./` in front and an `#anchor` after the name work too.

- **Link to note…**, in the editor's right-click menu or the command palette, lists the other notes, the last changed first. Type a few letters of a title or a project and press Enter. The link goes in at the cursor, with the note's title as text. Text you selected on one line becomes the link text instead.
- In the preview, a click on the link opens the note in a tab, or goes to its tab. Hover it to see the file name. A link to a note that is not there says `Note not found: <name>` in the status bar.
- **Linked from**, a section of its own at the end of the preview, under a `## Linked from` heading, lists every note that links to this one, newest first, as title and project. Click one to open it. A link in a code block is not a link.
- A note gets another file name when you change its project and save, or use **Change timestamp…**. The links to it in other notes then follow: syspad changes the address of each link, never its text, and saves those notes. With git sync on, they go into one commit: `syspad: update links to <note>`. A note that is open with unsaved text is left as it is, and the status bar says `links in 1 note with unsaved text not updated`: fix that link by hand. Moving a note to another repository or to the trash leaves links to it as they are.

## Note's metadata

A note can start with metadata, also called YAML front matter: `Key: value` lines between two `---` lines at the very top. syspad follows the rules of the kb4itdoc skill of [KB4IT](https://github.com/t00m/KB4IT/), so a notes folder can be published as a KB4IT site.

```markdown
---
Author: Tomás Vírseda
Category: Procedure
Date: 2026-12-13
DocType: How-to guide
Priority: Normal
Product: RHEL
Scope: Unix Administration
Status: Draft
Summary: Update the kernel of a RHEL 9 host and check that it boots on the new one.
Tag: patching
Topic: Upgrade
WorkType: Knowledge
---

# Update the kernel
```

**Metadata** in the editor top bar, or Ctrl+M, opens the **Note's metadata editor** at the right of the note:

- **Add metadata**: for a note without metadata. Choose the kind of note first: Procedure, Note, Post or Report for knowledge, Change, Incident, Task or Meeting for records. syspad adds the properties every KB4IT document needs, with the Category, WorkType, DocType, Status and Priority of that kind, today's date, and the author most of your notes have.
- **Fields**: the mandatory properties (Author, Category, Date, DocType, Product, Scope, Status, Summary, Tag, Topic and WorkType) are always shown, the empty ones with an orange name. Category, WorkType, DocType, Status and Priority take a value from their list; a new Category sets the WorkType that goes with it, and the other way round. Other fields suggest values while you type: first those your other notes use, most used first, then those KB4IT lists. Several values go on one line, separated by commas.
- **Add property** adds a property such as OS, SID, Environment or Server, with suggestions; ✖ removes one. **Now** sets Date to today.
- **Checks** lists what breaks the rules, each with a fix when a program can make one, and **Fix all**.

The editor and the note text stay in step: a field writes its line in the note, and a line you type in the note shows in its field. Lines syspad doesn't understand, such as a YAML list, are kept as they are. Nothing is saved until Ctrl+S, and Ctrl+Z in the text takes a change back.

syspad has no AI, so it checks only what a program can check:

- Every mandatory property is there and has a value. Date, WorkType, Category, DocType and Status get a value from the kind when one follows from it.
- Category, WorkType, DocType, Status and Priority hold a known value, one only. `draft` becomes `Draft`, `Done` becomes `Completed`, and the old `Category: Change` becomes `Category: Record` with `WorkType: Change`.
- Category and WorkType go together, and records use `DocType: Reference`. Procedure, Change, Incident and Task have a Priority (a tip).
- Property names: no duplicates (KB4IT keeps the last), a capital first letter, singular (`Tags` becomes `Tag`), no spaces, no `Version`, no `Title` (it moves to the `# ` heading). The properties go in alphabetical order.
- Values: Date is `YYYY-MM-DD`, `YYYY-MM-DD HH:MM` or `YYYY-MM-DD HH:MM:SS`. Summary is one line that ends with a period; it should have 10 to 25 words and not repeat the title (tips). No em dash and no placeholder such as `TBD` or `N/A`.
- A value goes in one property only. Tags are lowercase, and a tag that is the value of another property is removed from Tag. A tag that looks like a product is a tip. A database engine in Product moves to Database, and OS holds only Linux, Windows or Unix.
- The note starts with a `# ` title, with one blank line after the metadata.

What needs judgement stays with you: the Product, Scope and Topic of the note, its Summary, and which property a value belongs to when it is in two.

syspad keeps the values your notes use in `.syspad-metadata.json` in the notes folder: for each property, how many notes have it and how many use each value. It is written each time syspad reads or saves notes, and only when it changed. It is made from the notes, so a lost file costs nothing, and git sync leaves it out with a line in `.gitignore`.

In the preview, the metadata is not part of the note. With **Metadata** on, it shows at the right, in the place of the editor, to read and copy. A note without metadata says `This note has no metadata.`: switch off the preview to add it. When Find matches a metadata value, the pane shows while that match is current, with its row marked.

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
| Ctrl+S | Save the note |
| Ctrl+P | Toggle Markdown preview |
| Ctrl+L | Go to the project picker |
| Ctrl+F | Search notes, with the old query selected |
| Ctrl+G | Find in this note |
| Ctrl+H | Replace in this note |
| Ctrl+R | Run a command and insert its output |
| Ctrl+M | Show or hide the Note's metadata editor |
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
| Ctrl+1 to Ctrl+6 | Notes, Bookmarks, Templates, Attachments, Images or Tasks view |
| Ctrl+J | Go to a line |
| Tab, Shift+Tab | Indent or outdent the selected lines or the list item |
| F3, Shift+F3 | Next or previous match |
| Ctrl+click, Shift+click | Select notes in the list |
| Esc | Close the find bar, or clear the selection |
| F5 | Rescan the notes folder |
| F1 | Help |

## Build from source

You need Rust (https://rustup.rs). For the Windows build from Linux you also need the MinGW cross compiler (`mingw64-gcc` on Fedora) and the target `rustup target add x86_64-pc-windows-gnu`.

```bash
scripts/run.sh   # builds and runs syspad, without installing it
cargo test
./build.sh       # builds for Linux (x86_64, aarch64, armv7) and Windows into dist/
packaging/package.sh aarch64   # makes the packages of one architecture
```

`scripts/run.sh` keeps its notes in the `notes` folder of the repository, which git ignores. It passes its arguments to syspad. With a plain `cargo run`, notes go to `target/debug/notes`, and `cargo clean` deletes them.

## Releases

Pushing a tag such as `v0.1.0` runs `.github/workflows/release.yml`. It tests and builds everything, installs each package in containers, opens its window, and attaches the files to a new GitHub release. Pull requests run the same steps without the release.

## License

GPL-3.0. See `LICENSE`.

syspad includes two bold fonts in `assets/fonts/`:

- Ubuntu Bold, by Canonical, under the Ubuntu Font Licence 1.0 (`UFL.txt`).
- Hack Bold, by Source Foundry, under the MIT license and the Bitstream Vera license (`Hack-LICENSE.md`).

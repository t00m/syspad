# syspad

Syspad, the best System Administrator companion.

Syspad is a Markdown editor built for system administrators. Write changes, procedures, tasks, incidents, meeting minutes and reports on the fly, from a template or straight from the command line. Notes are plain `.md` files in a folder you choose, readable with any editor.

It's one portable program for Linux and Windows.

![A change in the preview with its status and progress, the notes by day on the left and the outline on the right](docs/screenshots/note-preview.png)

## Features

- **Fast notes**: one file per note, named by timestamp and project, saved with Ctrl+S. Tabs with a list of open notes (Ctrl+E), drafts after a crash and undo per tab.
- **Command line capture**: `journalctl -u nginx | syspad -p web01 -` saves a pipe as a note, also over ssh. `--run "df -h"` saves a command and its output. `FILE...` imports files. `--template Incident` starts from a template. `--list` and `--tasks` print notes and open work, also as JSON.
- **Edit files in place**: `syspad --edit /etc/hosts` opens the file itself instead of a copy.
- **Run commands from the editor**: Ctrl+R runs a command and inserts its output. Shell code blocks have a **Run** button in the preview.
- **Hide secrets**: `--redact` and **Redact secrets** replace passwords, tokens and private keys with `[REDACTED]`.
- **Browse and search**: a list by day that shows the kind, the status and how late each record is, or a tree by year, month and day. Filter by words or a regular expression, project, period and metadata. Find and replace in a note, with regular expressions too. Quick open (Ctrl+O) and a command palette (Ctrl+Shift+P).
- **Work on many notes at once**: select notes with Ctrl+click and Shift+click, then open them all, give them one project, bookmark, export, move or trash them together.
- **Metadata filters**: in the preview, click a metadata value, such as Product RHEL, to filter the Notes view. Click more values to add up filters.
- **KB4IT metadata**: a metadata editor that suggests values and checks the KB4IT rules, with fixes. It works in the editor and, with **Edit**, in the preview.
- **Preview**: headings, tables, images, [Mermaid](https://mermaid.js.org) diagrams, task boxes you can tick, KB4IT admonitions, and a Copy button on code blocks. Records show their status, due date and progress under the title. An outline panel lists the headings.
- **Formatting toolbar**: bold, lists, tables, code blocks, links and admonitions, with shortcuts.
- **Links between notes**, with a **Linked from** section and links that follow renames.
- **Tasks view**: open records (changes, incidents, tasks, meetings) and every unticked box of all notes. Records with a **DueDate** come first and the status bar reminds you of them.
- **Runbooks**: **Start a change** turns a procedure into a Change record with its steps as boxes. Each ticked step keeps the time it was done.
- **Saved searches**: save a search with its filters and run it again from the Searches view.
- **Templates**, attachments and images, in the KB4IT folder layout. Ctrl+V pastes a screenshot as an image.
- **Picks up where you left off**: open tabs, window size and panel widths come back at the next start.
- **Git sync**: keeps the notes folder in sync with a private git repository. It checks for secrets before each commit and never force-pushes.
- **Several notes repositories**, backup and restore to zip, export to Markdown or HTML.
- **MDZip export and import**: notes leave as one [MDZip](https://github.com/mdzip-project/mdzip-spec) `.mdz` file, with their pictures, attachments, an index and an `AGENTS.md` for AI tools. An `.mdz` from any tool comes in as notes, with names, dates and links that follow syspad's rules.
- **At home on [Omarchy](https://omarchy.org)**: live theme colours, due work in the bar, notes in the menu, and crashes saved as Incident notes. See [packaging/omarchy](packaging/omarchy/README.md).
- **Six languages**: English, Español, Deutsch, Français, Português (Brasil) and Italiano. The help, the command line and **Copy details** of a sync report stay in English. KB4IT property names and values stay as they are.

The full guide is built into the program: press F1, or read [docs/help.md](docs/help.md).

## Screenshots

| Notes by day | Tasks view |
|---|---|
| ![Notes list by day, with the kind, the status and the due date of each record](docs/screenshots/notes-list.png) | ![Tasks view with due records, open records and open boxes](docs/screenshots/tasks-view.png) |

Ctrl+E lists the open notes, the last used first:

![List of open notes under the button at the right end of the tabs](docs/screenshots/open-notes.png)

The metadata editor suggests values and checks the KB4IT rules:

![Metadata editor next to the preview of a procedure](docs/screenshots/metadata-editor.png)

![About syspad](docs/screenshots/about.png)

## Install

Download a file for your system from the [Releases](https://github.com/t00m/syspad/releases) page.

| System | File |
|---|---|
| Windows | `syspad-windows-x86_64.exe`: copy it to any folder and run it |
| Debian, Ubuntu, Raspberry Pi OS | `.deb` package: `sudo apt install ./syspad_*.deb` |
| Fedora, RHEL, openSUSE | `.rpm` package: `sudo dnf install ./syspad-*.rpm` |
| Arch Linux, Omarchy | `.pkg.tar.zst` package: `sudo pacman -U ./syspad-*.pkg.tar.zst`. Or build it with the [PKGBUILD](packaging/arch/PKGBUILD) |
| Any Linux distro | `.AppImage`: `chmod +x` it and run it |
| Portable Linux | `syspad-linux-*`: `chmod +x` it and run it from any folder |

Linux builds exist for x86_64, aarch64 and armv7 (Raspberry Pi 2 or newer). `uname -m` shows yours.

The packages and the AppImage keep notes in `~/.local/share/syspad/notes`. The portable program keeps them in a `notes` folder next to itself. **☰ > Notes folder…** chooses another one.

From the sources, `scripts/install.sh` builds and installs syspad for you, or for all users with `--system`. It needs Rust.

## Publish your notes with KB4IT

[KB4IT](https://github.com/t00m/KB4IT/) builds a complete static website from your notes. syspad follows its metadata rules, its Markdown and its folder layout, so a notes folder can be the source of a KB4IT site without changing a note. What you need:

- Metadata and a `# Title` in every note. KB4IT leaves a note without them out of the site. **Checks** in the metadata pane shows what is missing.
- A KB4IT repository whose `source` is the notes folder: create one with `kb4it create techdoc /path/to/site` and set `source` in its `config/repo.json`.
- In that `repo.json`, the `markdown` block that `kb4it create` writes. An older repository may lack `pymdownx.superfences` and `pymdownx.tilde`, which code inside steps and `~~strikethrough~~` need.

KB4IT copies the `resources` folder to the site, so the templates in `resources/templates` go with it.

syspad lists only notes named `YYYYmmdd_HHMMSS-project.md`. Other documents of the folder, such as the `PROFILE-` pages of KB4IT, are published but do not show in syspad.

## Build from source

You need Rust (https://rustup.rs).

```bash
scripts/run.sh   # builds and runs syspad, without installing it
cargo test
./build.sh       # builds for Linux and Windows into dist/
```

## License

GPL-3.0. See `LICENSE`.

syspad includes two bold fonts in `assets/fonts/`: Ubuntu Bold, by Canonical, under the Ubuntu Font Licence 1.0 (`UFL.txt`), and Hack Bold, by Source Foundry, under the MIT and Bitstream Vera licenses (`Hack-LICENSE.md`).

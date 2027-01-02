# syspad on Omarchy

syspad follows the Omarchy theme by itself. The rest of this folder is optional: set up only what you want. It needs syspad 2.4.0 or newer in your `PATH`.

The package puts this folder in `/usr/share/syspad/omarchy`. With the sources, use `packaging/omarchy`.

## The command

```bash
mkdir -p ~/.local/bin
ln -s /usr/share/syspad/omarchy/syspad-omarchy ~/.local/bin/
```

| Command | What it does |
|---|---|
| `syspad-omarchy find` | Pick one of the last 300 notes in the Omarchy menu and open it |
| `syspad-omarchy clipboard` | Save the clipboard text as a note, with secrets hidden |
| `syspad-omarchy screen` | Pick an area of the screen and save its text as a note |
| `syspad-omarchy crash [PID]` | Turn the last crash into an Incident note |
| `syspad-omarchy update` | Note the Omarchy version and the packages of the last update |
| `syspad-omarchy hook` | Write such a note after every Omarchy update |

Hiding secrets finds the common forms only. Read a note before you share it.

## Due work in the bar

```bash
mkdir -p ~/.config/omarchy/plugins
cp -r /usr/share/syspad/omarchy/t00m.syspad ~/.config/omarchy/plugins/
omarchy bar put t00m.syspad --section right
```

The widget counts the records that are due or overdue, and reads the notes again every 5 minutes. A click lists the open records, and a click on one opens it. A right click starts a new note.

## Keys

Add these to `~/.config/hypr/bindings.lua` and change the keys as you like:

```lua
o.bind("SUPER + ALT + N", "New syspad note", "syspad --new")
o.bind("SUPER + ALT + SHIFT + N", "Find a syspad note", "syspad-omarchy find")
```

## Menu

Add these inside the braces of `~/.config/omarchy/extensions/omarchy-menu.jsonc`:

```json
"syspad": {"icon":"󰠮","label":"Syspad"},
"syspad.new": {"icon":"󰎜","label":"New note","action":"syspad --new"},
"syspad.find": {"icon":"󰍉","label":"Find a note","action":"syspad-omarchy find"},
"syspad.clipboard": {"icon":"󰅍","label":"Save the clipboard","action":"syspad-omarchy clipboard"},
"syspad.screen": {"icon":"󰴱","label":"Save text from the screen","action":"syspad-omarchy screen"},
"syspad.crash": {"icon":"󰃤","label":"Note the last crash","action":"syspad-omarchy crash"},
```

## Markdown files

To edit Markdown files where they are with a double click:

```bash
xdg-mime default syspad-edit.desktop text/markdown
```

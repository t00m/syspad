# Settings dialog.
settings-title = Settings
settings-language = Language
settings-language-system = System default
settings-this-computer = This computer
settings-this-folder = This notes folder
settings-saved-in = Saved in { $path }
settings-text-size = Text size
settings-points-unit = pt
settings-font = Font
settings-default-font = Default font
settings-theme = Theme
settings-theme-system = System
settings-theme-system-hover = Light or dark, as your system
settings-theme-light = Light
settings-theme-dark = Dark
settings-toc = TOC
settings-toc-check = Show the headings of the note at the right
settings-line-numbers = Line numbers
settings-line-numbers-check = Number the lines at the left of the editor
settings-sync = Sync
settings-sync-on = On
settings-sync-off = Off
settings-sync-button = Sync with git…
settings-sync-button-hover = Set up, turn on or turn off sync
settings-sync-every = Sync every
settings-minutes-unit = min
settings-sync-every-hover = Minutes between two syncs (1 to 1440)
settings-git-timeout = git timeout
settings-seconds-unit = s
settings-git-timeout-hover = Seconds a git command may run before syspad stops it (10 to 600)
settings-close = Close
settings-restore = Restore defaults
settings-restore-hover = All but sync on or off

# The ☰ menu.
menu-name = Menu
menu-hover = Backup, restore, notes folder, import, git sync, settings and help
menu-backup = Back up…
menu-restore = Restore…
menu-folder = Notes folder…
menu-import = Import files…
menu-register = Register file types
menu-unregister = Unregister file types
menu-sync = Sync with git…
menu-sync-hover = Set up git sync of the notes folder, sync now, or turn it off
menu-settings = Settings…
menu-settings-hover = The look of syspad on this computer, and git sync of this notes folder
menu-help = Help…
menu-help-hover = How to work with syspad (F1)
menu-about = About syspad…

# Status bar.
status-lines = { $n ->
    [one] { $n } line
   *[other] { $n } lines
}

# Editor: top bar, menus, go to line, outline, preview menu, project field.
editor-save = Save
editor-save-hover = Save (Ctrl+S)
editor-preview = Preview
editor-preview-hover = Preview (Ctrl+P)
editor-find = Find
editor-find-hover = Find in this note (Ctrl+G)
editor-run = Run
editor-run-hover = Run a command and insert its output (Ctrl+R)
editor-text-hover = Text size, theme and font
editor-outline = Outline
editor-outline-hover = Outline: headings of the note
editor-metadata = Metadata
editor-metadata-hover = Metadata (Ctrl+M)
editor-hint = Type or paste here
editor-copy = Copy
editor-paste = Paste
editor-paste-code = Paste as code block
editor-paste-code-hover = Paste in a code block, without terminal colours (Ctrl+Shift+V)
editor-lines = Lines
editor-timestamp = Insert timestamp
editor-timeline = Insert timeline line
editor-timeline-hover = A `- HH:MM ` line (Ctrl+T)
editor-run-command = Run command…
editor-link = Link to note…
editor-link-hover = Insert a link to another note
editor-redact = Redact secrets
editor-redact-hover = Hide passwords, tokens and private keys in this note
editor-select-all = Select all
editor-lines-hint = On the selected lines, or on the whole note when nothing is selected
editor-sort = Sort
editor-unique = Unique
editor-reverse = Reverse
editor-trim = Trim trailing spaces
editor-duplicate = Duplicate
editor-delete = Delete
editor-move-up = Move up
editor-move-down = Move down
editor-no-secrets = No secrets found
editor-redacted = { $n ->
    [one] 1 secret hidden. Check the note, then Ctrl+S saves it
   *[other] { $n } secrets hidden. Check the note, then Ctrl+S saves it
}
editor-nothing-to-paste = Nothing to paste
editor-goto = Go to line
editor-goto-hint = line or line:column
editor-goto-error = Line 1 to { $last }
editor-no-headings = No headings
editor-empty-heading = (empty)
editor-copy-selection = Copy selection
editor-copy-note = Copy note
editor-project = Project
editor-project-hover = Project of this note. Empty: unknown
editor-smaller = Smaller text
editor-larger = Larger text

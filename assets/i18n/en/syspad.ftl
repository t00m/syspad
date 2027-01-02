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
editor-empty-heading = (empty)
editor-copy-selection = Copy selection
editor-copy-note = Copy note
editor-project = Project
editor-project-hover = Project of this note. Empty: unknown
editor-smaller = Smaller text
editor-larger = Larger text

# Tabs, status bar, status messages, find bar, Run a command, drafts, Formatting toolbar, Table.
tabs-new-note = New note
tabs-not-saved-yet = Not saved yet
tabs-not-saved = { $name }, not saved
tabs-new-hover = New note (Ctrl+N)
tabs-close = Close tab
tabs-close-all = Close all tabs
tabs-close-left = Close tabs to the left
tabs-close-right = Close tabs to the right
switcher-button = { $n } open notes
copied-text = Copied: { $text }
cant-read = Can't read { $path }: { $error }
note-gone = { $path } is gone. Ctrl+S writes it again
cant-open = Can't open { $path }: { $error }
status-unclassified = Note not classified yet
status-words = { $n ->
    [one] 1 word
   *[other] { $n } words
}
status-characters = { $n ->
    [one] 1 character
   *[other] { $n } characters
}
status-position = Ln { $line }, Col { $column }
status-done = { $done }/{ $total } done
status-done-hover = Ticked boxes of the task list
notes-count = { $n ->
    [one] 1 note
   *[other] { $n } notes
}
repos-secret-address = The remote address of { $name } holds a user name or password, so it is not kept
repos-cant-save = Can't save the repository list to { $path }: { $error }
folder-now = Notes folder: { $path }
folder-not-remembered = Using { $path }, but can't remember it: { $error }
folder-shared = Notes folder: { $path }. Another syspad window shows it too
folder-missing = { $path } does not exist yet. The first save creates it
cant-write = Can't write { $path }: { $error }
settings-cant-save = Can't save settings to { $path }: { $error }
font-not-found = Font { $name } not found
font-not-found-default = Font { $name } not found, using the default
texts-cant-load = Can't load the { $language } texts: { $error }
save-empty = Nothing to save: the note is empty
save-changed = The file was changed by another program
save-cant = Can't save to { $path }: { $error }
saved = Saved { $name }
saved-no-bookmarks = Saved, but couldn't update bookmarks: { $error }
saved-not-removed = Saved, but couldn't remove { $path }
duplicate-cant = Can't duplicate { $name }: { $error }
duplicated = Duplicated as { $name }
bookmarks-cant-save = Can't save bookmarks: { $error }
bookmarks-cant-update = Can't update bookmarks: { $error }
note-not-found = Note not found: { $name }
trash-cant = Can't move { $name } to the trash: { $error }
trashed = Moved { $name } to the trash
trashed-many = { $n ->
    [one] Moved 1 note to the trash
   *[other] Moved { $n } notes to the trash
}
find-replaced-last = Replaced the last match
find-nothing-to-replace = No matches to replace
find-replaced = { $n ->
    [one] Replaced 1 match
   *[other] Replaced { $n } matches
}
find-hint = Find in this note
find-none = No matches
find-invalid = Invalid pattern
find-regex-on = Search with a regular expression
find-regex-off = Search for plain text
find-position = { $at } of { $n }
find-count = { $n ->
    [one] 1 match
   *[other] { $n } matches
}
find-previous = Previous match (Shift+F3)
find-next = Next match (F3)
find-close-hover = Close the find bar (Esc)
find-hide-replace = Hide the replace row
find-replace-hover = Replace matches (Ctrl+H)
find-replace-toggle = Replace…
find-with = Replace with
find-replace = Replace
find-replace-one-hover = Replace this match and go to the next (Enter)
find-replace-all = Replace all
find-replace-all-hover = Replace every match in this note
close = Close
cancel = Cancel
run-cant = Can't run { $shell }: { $error }
run-title = Run a command
run-about = Runs in { $shell }, with no input and no terminal. Commands that ask for a password or need a terminal, such as top, can't work here.
run-about-home = Runs in { $shell } in { $home }, with no input and no terminal. Commands that ask for a password or need a terminal, such as top, can't work here.
run-hint = Command, such as df -h
run-stop = Stop
run-run = Run
run-running = Running, { $secs } s
run-ended = Ended after { $secs } s, { $ending }
run-ending-stopped = stopped
run-ending-code = exit code { $code }
run-ending-signal = ended by a signal
run-insert = Insert into note
run-insert-hover = Insert the command, its exit code and output at the cursor
run-hide-secrets = Hide secrets
run-stop-close = Stop and close
drafts-title = Unsaved text found
drafts-about = syspad closed before this text was saved. Restore opens one of them as an unsaved note.
drafts-restore = Restore
drafts-discard = Discard
drafts-discard-all = Discard all
drafts-later = Later
drafts-later-hover = Keep them for the next start
format-bold = Bold
format-italic = Italic
format-strike = Strikethrough
format-code = Inline code
format-heading = Heading
format-normal = Normal text
format-heading-n = Heading { $n }
format-bullet = Bullet list
format-numbered = Numbered list
format-task = Task list
format-quote = Quote
format-code-block = Code block
format-plain = Plain
format-code-block-plain = Code block plain
format-code-block-lang = Code block { $lang }
format-table = Table
format-table-dots = Table…
format-link = Link
format-rule = Horizontal rule
format-admonition = Admonition
format-admonition-kind = Admonition { $kind }
format-horizontal = Horizontal
format-horizontal-hover = Headers in the first row
format-vertical = Vertical
format-vertical-hover = Headers in the first column
format-columns = Columns
format-rows = Rows
format-range = { $name }: 1 to { $max }
format-insert = Insert

# Notes list, sidebar, views, note menu, Tasks, repositories, moving notes.
sidebar-selected = { $n ->
    [one] 1 selected
   *[other] { $n } selected
}
sidebar-clear = Clear
sidebar-search = Search notes
sidebar-project = Project:
sidebar-all = All
sidebar-period = Period:
sidebar-older = { $n ->
    [one] 1 older note ·
   *[other] { $n } older notes ·
}
sidebar-show-all = Show all
sidebar-expand = Expand all
sidebar-collapse = Collapse all
sidebar-as-list = Show as list
sidebar-as-tree = Show as tree
sidebar-metadata = Metadata:
sidebar-metadata-hover = Show the notes whose metadata has this value. Filters add up.
sidebar-is = is
sidebar-filter-remove = Remove this filter
sidebar-filter-clear = Clear filters
sidebar-no-notes = No notes
period-recent = Recent
period-year = Year
period-month = Month
period-week = Week
period-day = Day
view-name = View
view-notes = Notes
view-bookmarks = Bookmarks
view-templates = Templates
view-attachments = Attachments
view-images = Images
view-tasks = Tasks
view-searches = Saved searches
searches-save = Save search
searches-save-hover = Keep this search, project, period and metadata filters under a name
searches-name = Name:
searches-name-hint = Open RHEL changes
searches-save-button = Save
searches-saved = Saved search "{ $name }"
searches-cant-save = Can't save the saved searches: { $error }
searches-project = project { $project }
searches-none = No saved searches yet. In the Notes view, narrow the list down and click Save search.
searches-remove = Remove this saved search
repos-add = Add folder…
repos-add-hover = Choose a notes folder and add it to the list
repos-manage = Manage repositories…
repos-manage-hover = Rename, order or remove repositories
repos-picker = Repository
repos-picker-hover = Notes repository (Ctrl+Shift+O)
repos-title = Repositories
repos-saved-in = Saved in { $path }. Removing a repository from the list never deletes its files.
repos-name-of = Name of { $path }
repos-open = Open folder
repos-missing = The folder is missing
repos-remove = Remove
repos-remove-hover = Take it off the list. Its files stay
repos-in-use = The folder in use stays in the list
repos-bad-name = A name can't be empty or hold |
note-show = Show in Notes
note-open = Open
note-edit = Edit
note-duplicate = Duplicate
note-retime = Change timestamp…
note-bookmark = Bookmark
note-unbookmark = Remove bookmark
note-copy-path = Copy file path
note-copy-name = Copy file name
note-export = Export…
note-export-mdzip = Export as MDZip…
note-export-html = Export as HTML…
note-trash = Move to trash
note-move = Move to repository
tasks-filter = Filter tasks
tasks-due = Due
tasks-due-today = Due today
tasks-due-on = Due { $day }
tasks-due-count = { $n ->
    [one] 1 record due
   *[other] { $n } records due
}
tasks-due-count-hover = Records due today or overdue. Click to show the Tasks view.
tasks-records = Open records
tasks-records-tip = A Change, Incident, Task or Meeting whose Status is New, Open, Draft or Planned shows here.
tasks-boxes = Open boxes
tasks-boxes-tip = Unticked `- [ ]` boxes of every note show here.
tasks-open-box = Open the note at this box
transfer-no-bookmark = Moved { $name } to { $repo }, but couldn't move its bookmark: { $error }
transfer-exists = { $path } already exists in { $repo }
transfer-cant = Can't move { $name } to { $repo }: { $error }
transfer-moved = Moved { $name } to { $repo }
transfer-moved-many = Moved { $n } notes to { $repo }
transfer-secret = { $done }, not committed there: it holds a secret
transfer-not-committed = { $done }, not committed there: { $error }
sidebar-choose = (choose)
repos-not-found = not found

# Dialogs: unsaved, conflict, trash, About, Change timestamp, links, templates, import.
unsaved-title = Unsaved changes
unsaved-text = This note has changes that are not saved.
save = Save
discard = Discard
conflict-title = The file was changed outside syspad
conflict-text = { $name } is not the version you opened.
conflict-both = Keep both
conflict-both-hover = Save your text as a new note
conflict-mine = Keep my text
conflict-mine-hover = Overwrite the file
conflict-load = Load the file
conflict-load-hover = Drop your unsaved changes
trash-ask-one = Move { $name } to the trash? You can restore it from .trash in the notes folder.
trash-ask-many = Move { $n } notes to the trash? You can restore them from .trash in the notes folder.
trash-and-more = and { $n } more
trash-unsaved-one = Unsaved changes to this note will be lost.
trash-unsaved-many = Unsaved changes to the open note will be lost.
about-version = Version { $version }
about-tagline = A Markdown editor for system administrators.
about-text = Take fast notes: numbers, commands, long text and code. Each note is a plain .md file named after its timestamp and project.
about-portable = One portable file for Windows and Linux. Nothing to install.
about-website = Website
about-downloads = Downloads
about-releases = Releases
about-author = Author
about-license = License
retime-title = Change timestamp
retime-label = Timestamp:
retime-help = YYYY-MM-DD HH:MM:SS. The file is renamed; its text stays as it is.
retime-change = Change
retime-bad-form = Use the form YYYY-MM-DD HH:MM:SS
retime-cant = Can't change the timestamp of { $name }: { $error }
retime-renamed = Renamed { $old } to { $new }
retime-no-bookmarks = Changed the timestamp, but couldn't update bookmarks: { $error }
sidebar-set-project = Set project…
sidebar-copy-paths = Copy file paths
set-project-title = Set the project of { $n } notes
set-project-hint = Type a project, or pick one
set-project-help = The notes keep their text and timestamp. Their files get the new project in their names.
set-project-set = Set
set-project-done =
    { $n ->
        [one] 1 note now has
       *[other] { $n } notes now have
    } the project { $project }
set-project-cant = Can't give { $name } the new project: { $error }
links-updated = updated links in { $notes }
links-skipped = links in { $notes } with unsaved text not updated
links-failed = can't update links in { $error }
templates-cant-read = Can't read the templates: { $error }
templates-cant-add = Can't add the default templates: { $error }
templates-cant-open = Can't open template { $name }: { $error }
templates-save-first = Save or cancel this template before you close syspad
templates-new = New template
templates-none = No templates. A template is the text a new note starts with.
templates-click = Click a template to start a new note.
templates-edit = Edit template
templates-trash-hover = Move template to trash
templates-name = Name:
templates-hint = Text a new note starts with
templates-fills = A new note fills in { $names }
templates-save = Save template
templates-saved = Saved template { $name }
templates-name-taken = There is already a template called { $name }
templates-give-name = Give the template a name
templates-empty = The template is empty
templates-changed-elsewhere = Another program changed this template. Cancel and open it again
templates-choose = Choose a template
templates-free = Free style
templates-trash-ask = Move template { $name } to the trash? You can restore it from .trash in the notes folder.
templates-trashed = Moved template { $name } to the trash
templates-cant-trash = Can't move template { $name } to the trash: { $error }
import-pick = Import files
attach-pick = Add attachments
import-title = Import
file-types-title = File types
ok = OK

# Files dialog, Attachments and Images, preview buttons.
files-cant-back-up = Can't back up: { $error }
files-backed-up = { $n ->
    [one] Backed up 1 file to { $path }
   *[other] Backed up { $n } files to { $path }
}
files-cant-export = Can't export: { $error }
files-exported = Exported { $notes } to { $path }
files-no-note = There is no note to export
files-exported-html = Exported { $path }. Print it from the web browser to get a PDF
files-cant-restore = Can't restore: { $error }
files-no-file-name = the path needs a file name
files-exists = { $path } already exists
files-nothing-to-export = there are no notes to export
files-nothing-to-back-up = there are no notes to back up
files-no-notes-in = no notes found in { $path }
mdz-bad-path = The archive has an unsafe file name: { $path }
mdz-duplicate-path = The archive has two files named { $path }
mdz-path-conflict = The archive has { $path } as a file and as a folder
mdz-not-zip = { $path } is not a ZIP archive or is damaged: { $error }
mdz-encrypted = The archive has an encrypted file: { $path }
mdz-method = The archive packs { $path } in a way syspad can't read
mdz-too-many = The archive has more than { $max } files
mdz-too-large = The archive unpacks to more than { $max } MB
mdz-too-tight = The archive packs { $path } too tightly to be safe
mdz-too-big = { $path } in the archive is bigger than { $max } bytes
mdz-symlink = a symbolic link, not followed
mdz-bad-manifest = The manifest.json of the archive is not valid: { $error }
mdz-version = The archive needs MDZip { $version }, newer than syspad can read
mdz-mode = The archive has a mode syspad doesn't know: { $mode }
mdz-entry-point = The entry point in manifest.json is not a file name
mdz-entry-point-invalid = The manifest.json names { $path } as the start page, which is not a valid path of a Markdown file. Check the notes before you import them
mdz-entry-point-missing = The manifest.json names { $path } as the start page, but the archive does not have it. Check the notes before you import them
mdz-default-title = syspad notes, { $from } to { $to }
mdz-default-title-day = syspad notes, { $date }
mdz-index-intro = Notes exported from syspad on { $date }, newest first.
mdz-readme-what = This file is an MDZip package: Markdown notes and the files they use, in one ZIP archive.
mdz-readme-start = Start with index.md: it lists every note, newest first, with a link to each.
mdz-readme-open-title = How to open it
mdz-readme-open = It is a ZIP file, so any unzip tool opens it. Then open the .md files with a Markdown editor or viewer. syspad imports it with Import files.
mdz-readme-agents = AGENTS.md explains the format and the conventions of the notes, for AI agents and tools.
mdz-readme-more = More information
mdz-readme-spec = MDZip specification
mdz-readme-site = MDZip website
mdz-readme-syspad = syspad, the editor that wrote this file
mdz-report-same = { $name } is already in the notes folder, with the same text
mdz-report-too-big = { $path } is bigger than { $max } MB and is not imported
mdz-report-not-text = { $path } is not UTF-8 text and is not imported
mdz-report-skipped = { $path }: { $why }
mdz-report-document = The archive is one document in parts: each part becomes its own note.
mdz-report-hidden = { $path } is a hidden file and is not imported
mdz-report-links-out = Links that point outside the archive stay as they are: { $count }
mdz-import-title = Import { $name }
mdz-project = Project
mdz-tab-notes = Notes ({ $n })
mdz-tab-support = Support files ({ $n })
mdz-tab-resources = Resources ({ $n })
mdz-tab-report = Report ({ $n })
mdz-view = Show
mdz-hide = Hide
mdz-reused = already in the notes folder
mdz-nothing = Nothing to report.
mdz-support-hint = These files describe the archive. Tick one to import it as a note, next to the others.
mdz-import = Import
mdz-imported = Imported { $notes } and { $files } from { $name }
mdz-from-file-name = keeps its name
mdz-from-front-matter = date from the front matter
mdz-from-manifest = date from the manifest
mdz-from-entry = date of the file in the archive
mdz-from-now = date of the import
mdz-from-notes = next to the latest note
files-restored = { $n ->
    [one] Restored 1 file
   *[other] Restored { $n } files
}
files-restored-both = , { $n } of them next to a different version
files-restored-same = . { $n } already here
files-cant-use = Can't use { $path }: { $error }
files-no-dialog = The system file dialog is not available. Type the path
files-backup-title = Back up notes
files-backup-text = Saves all notes, templates and bookmarks to a zip file. The trash is not included.
files-backup-button = Back up
files-restore-title = Restore notes
files-restore-text = Adds the notes of a backup to this notes folder. Nothing is deleted or overwritten: if a note differs, both versions are kept.
files-restore-button = Restore
files-folder-title = Notes folder
files-folder-text = syspad reads and saves notes here, now and in future sessions. Your notes are not moved.
files-folder-button = Use this folder
files-export-note-title = Export note
files-export-note-text = Saves a copy of the note as a Markdown file.
files-export-notes-title = Export notes
files-export-notes-text = Saves a copy of the selected notes to a zip file.
files-export-button = Export
files-html-title = Export as HTML
files-html-text = Saves the note as one web page, with its images inside. A web browser shows it, and prints it as PDF.
files-mdzip-title = Export as MDZip
files-mdzip-text = Saves the notes, with the images and attachments they link, to an MDZip file (.mdz) that other programs and AI tools can read.
files-mdzip-name = Title
files-mdzip-exported = Exported { $notes } and { $files } to { $path }
files-mdzip-links-out = Links to notes that are not in the export: { $n }.
files-mdzip-missing = Not found, left out: { $names }.
files-mdzip-secrets = Found secrets: { $secrets }, in { $notes }. The archive can hold them as [REDACTED].
files-mdzip-hide = Export with secrets hidden
files-mdzip-as-is = Export as is
mdz-files-count = { $n ->
    [one] 1 image or attachment
   *[other] { $n } images and attachments
}
files-hint-restore = A .zip backup or a folder
files-hint-path = Full path
files-browse = Browse…
files-choose-zip = Choose zip…
files-choose-folder = Choose folder…
files-default-folder = Default folder
files-default-folder-hover = Where syspad keeps notes if you choose nothing
files-replace-ask = { $path } already exists. Replace it?
files-replace = Replace
files-full-path = Give a full path
attach-cant-read = { $kind ->
    [image] Can't read the images: { $error }
   *[attachment] Can't read the attachments: { $error }
}
attach-not-found = { $kind ->
    [image] Image not found: { $name }
   *[attachment] Attachment not found: { $name }
}
attach-cant-add = Can't add { $name }: { $error }
attach-added = Added { $name }
attach-pasted = Pasted picture { $name }
paste-name-not-kept = but couldn't remember its name for the next paste: { $error }
attach-cant-paste = Can't paste the picture: { $error }
attach-is-folder = it is a folder
attach-too-big = larger than 10 MB
attach-no-name = the file has no usable name
attach-bad-picture = the picture has the wrong size
attach-give-name = { $kind ->
    [image] Give the image a name
   *[attachment] Give the attachment a name
}
attach-name-taken = { $kind ->
    [image] There is already an image called { $name }
   *[attachment] There is already an attachment called { $name }
}
paste-title = Paste picture
paste-alt = Alternative text:
paste-alt-help = What the picture shows, for people who can't see it. Left empty, the file name is used.
paste-button = Paste
paste-taken = There is already an image called { $name }
paste-bad-name = Give the image another name
attach-added-attachments = Added { $n } attachments
attach-added-images = Added { $n } images
attach-added-files = Added { $n } files
attach-copied = Copied { $link }
attach-add-hover = { $kind ->
    [image] Copy files into the images folder, at most 10 MB each. Images go to resources/images, other files to resources/attachments
   *[attachment] Copy files into the attachments folder, at most 10 MB each. Images go to resources/images, other files to resources/attachments
}
attach-add = { $kind ->
    [image] + Add image
   *[attachment] + Add attachment
}
attach-search = { $kind ->
    [image] Search images
   *[attachment] Search attachments
}
attach-none = { $kind ->
    [image] No images
   *[attachment] No attachments
}
attach-no-match = { $kind ->
    [image] No image matches
   *[attachment] No attachment matches
}
attach-click = Click a file to copy its link.
attach-open = Open with its program
attach-rename = { $kind ->
    [image] Rename image
   *[attachment] Rename attachment
}
attach-trash-hover = { $kind ->
    [image] Move image to trash
   *[attachment] Move attachment to trash
}
attach-copy-link = Copy its link
attach-files = { $n } files
attach-add-as = Add { $what } as
attach-as-attachments = As attachments
attach-as-attachments-hover = Copy them as they are: images to resources/images, other files to resources/attachments
attach-as-notes = As notes
attach-as-notes-hover = Import text files as new notes
attach-rename-title = { $kind ->
    [image] Rename image
   *[attachment] Rename attachment
}
attach-links-stay = Links to the old name in notes are not changed.
attach-rename-button = Rename
attach-renamed = Renamed { $old } to { $new }
attach-trash-ask = { $kind ->
    [image] Move image { $name } to the trash? You can restore it from .trash in the notes folder.
   *[attachment] Move attachment { $name } to the trash? You can restore it from .trash in the notes folder.
}
attach-trashed = { $kind ->
    [image] Moved image { $name } to the trash
   *[attachment] Moved attachment { $name } to the trash
}
attach-cant-trash = { $kind ->
    [image] Can't move image { $name } to the trash: { $error }
   *[attachment] Can't move attachment { $name } to the trash: { $error }
}
preview-open = Open { $name }
preview-linked-from = Linked from
html-metadata = Metadata
preview-undone = Mark as not done
preview-done = Mark as done
preview-copy = Copy
preview-copy-block = Copy this code block
preview-copy-commands = Copy the commands, without prompts and output
preview-run = Run
preview-run-hover = Run these commands, then put their output under the block

# Metadata panel.
meta-title = Note's metadata
meta-none = This note has no metadata.
meta-preview-off = Click Edit to add it.
meta-edit = Edit
meta-edit-hover = Edit the metadata here. The note stays in the preview.
meta-done = Done
meta-done-hover = Show the metadata to read
meta-filter-hover = Show the notes whose { $key } is { $value }. Filters add up.
meta-about = Metadata describes the note with properties such as Author, Category, Product and Tag. syspad follows the rules of KB4IT for them.
meta-kind = Kind of note:
meta-add = Add metadata
meta-add-hover = Adds the properties KB4IT needs at the top of the note
meta-kind-procedure = Operational procedure, runbook or recurring check
meta-kind-note = Concept, background, comparison or observation
meta-kind-post = Blog-style post, announcement or article
meta-kind-report = Status, analysis or capacity report with findings
meta-kind-change = Record of a planned or completed change
meta-kind-incident = Record of a disruption or degradation of a service
meta-kind-task = Record of a work item to track until done
meta-kind-meeting = Minutes of a meeting, review or discussion
meta-required = Every KB4IT document needs it
meta-now = Now
meta-now-hover = Today's date; a record gets the time too
meta-remove = Remove { $key }
meta-hint-tag = lowercase, words
meta-hint-list = Comma-separated
meta-add-property = Add property:
meta-property-hint = Name, such as OS or SID
meta-add-button = Add
meta-ok = ✔ The metadata follows the KB4IT rules
meta-checks = Checks: { $rules } to do, { $tips } tips
meta-fix-all = Fix all
meta-fix-all-hover = Applies every fix below. Ctrl+Z in the editor takes it back
meta-tip = Tip:

# Metadata checks and fixes. Property names and values stay as KB4IT writes them.
check-repeated = { $key } is there { $n } times. KB4IT keeps the last one
fix-keep-last = Keep the last { $key }
check-unused = { $key } is not used anymore
fix-remove = Remove { $key }
check-title = The title goes in a # heading, not in a Title property
fix-to-heading = Move it to a # heading
check-write-name = Write { $name }, not { $key }
fix-rename = Rename to { $name }
check-spaces = "{ $key }": property names have no spaces
check-capital = Property names start with a capital: { $name }
check-missing = { $key } is missing
check-empty = { $key } is empty
fix-set = Set { $key }: { $value }
check-one-value = { $key } takes one value
check-write-value = Write { $key }: { $value }
check-old-category = Category: { $value } is the old form. Use Category: { $category } and WorkType: { $worktype }
fix-set-pair = Set Category: { $category }, WorkType: { $worktype }
check-near-status = Status: { $value } is not a known value. { $near } is close
check-template = Category: Template is not used by the kb4itdoc rules
check-unknown = { $value } is not a known { $key }. Use one of: { $list }
check-record-pair = A Record goes with WorkType Change, Incident or Task
check-minutes-pair = Minutes go with WorkType Meeting
check-knowledge-pair = Category { $category } goes with WorkType Knowledge
check-record-doctype = Records use DocType Reference
check-priority = A { $kind } has a Priority
check-date = { $key } { $value } is not YYYY-MM-DD, YYYY-MM-DD HH:MM or YYYY-MM-DD HH:MM:SS
check-close = End the metadata with ---, not ...
fix-close = Write ---
check-line = KB4IT can't read this line: { $line }. It would leave the note out of the site
check-unreadable = KB4IT can't read { $key } as written. It would leave the note out of the site
fix-rewrite = Write { $key } again with the right quotes
check-only-signs = { $value } in { $key } has no letters or digits. KB4IT would leave the note out of the site
check-dash = { $key } has an em dash
fix-comma = Use a comma
check-placeholder = { $value } in { $key } is a placeholder. Give a real value
check-tags-lower = Tags are lowercase
fix-lower = Make them lowercase
check-both = { $value } is in both { $first } and { $key }. Keep it in the more specific one
check-tag-taken = { $value } is already in { $key }. A value goes in one property only
fix-remove-tag = Remove { $value } from Tag
check-tag-product = { $value } looks like a product. Put it in Product or Database
check-database = { $value } is a database: it goes in Database, not Product
fix-move = Move { $value } to { $key }
check-os = OS holds Linux, Windows or Unix. { $value } goes in Product
check-slash = Filesystem paths have no slash at the end
fix-slashes = Remove the slashes
check-order = Properties go in alphabetical order
fix-sort = Sort them
check-add-title = Add a # Title heading after the metadata
check-blank-line = Leave one blank line between the metadata and the title
fix-blank-line = Fix the blank line
check-start-title = Start the note with a # Title heading after the metadata
fix-first-line = Make the first line the title

# Sync window, status bar and git errors.
sync-on = Sync with git is on
sync-off = Sync with git is off
sync-not-committed = Not committed { $file }: { $error }
sync-conflict-kept = Sync conflict: your version of { $file } saved as { $copy }
sync-fix-done = Fix done: syncing
sync-fix-failed = Fix failed: { $error }
sync-hint-address = Check the address, that the repository exists and that your account can reach it.
sync-login = syspad can't type a password for git. Use an SSH key with an address like git@github.com:you/notes.git, or a git credential helper for https addresses. With SSH, connect once in a terminal (ssh -T git@github.com) to accept the server's key. In a terminal, git ls-remote ADDRESS must work without questions.
sync-inside-repo = Its commits would go to that repository. Choose another notes folder in ☰ > Notes folder…, or keep your notes in a folder that is not inside a git repository and connect it here.
sync-private = Notes are pushed to this server. Use a private repository: notes can hold passwords and host names.
sync-title = Sync with git
sync-intro = syspad commits each saved note with git and syncs the notes folder with a repository on a server: when syspad starts, every { $minutes } minutes and when you click Sync now.
sync-notes-folder = Notes folder: { $path }
sync-quit-text = Ends the unfinished { $busy }. Your files, your commits and any autostash stay as they are. syspad then syncs.
sync-delete-file = Delete { $file }
sync-lock-text = Removes the lock file. Do it only when no other git program uses the notes folder.
sync-identity-text = Sets the name and email of your commits for this notes folder only.
sync-set-identity = Set name and email
sync-name = Name
sync-email = Email
sync-run-fix-ask = Run this fix?
sync-run-fix = Run fix
sync-checking = Checking git and the notes folder…
sync-no-git = git is not installed
sync-install-git = syspad syncs with the git program of this computer. Install git, then check again:
sync-check-again = Check again
sync-server = Server: { $url }, branch { $branch }
sync-is-off = Sync is off
sync-turn-on = Turn on sync
sync-is-on = Sync is on
sync-syncing = Syncing…
sync-not-synced = Not synced: { $error }
sync-last = Last sync { $at }
sync-now = Sync now
sync-turn-off = Turn off sync
sync-turn-off-hover = Stop committing and syncing; the repository stays as it is
sync-why = Why: { $why }
sync-how = How to fix:
sync-git-output = Git output
sync-copy-details = Copy details
sync-copy-details-hover = Copy this report, without passwords, to ask for help. It stays in English.
sync-retry = Retry sync
sync-quit = Quit the unfinished { $busy }
sync-remove-lock = Remove lock file
sync-lock-recent = The lock file is recent ({ $s } s): a git program may still use it.
sync-not-connected = The notes folder is not connected to a server yet
sync-step-1 = 1. Create an empty private repository on your git server. On GitHub: New repository, Private, without a README. A repository with the notes of another computer works too.
sync-step-2 = 2. This computer must reach the server without a password:
sync-step-3 = 3. Address of the repository:
sync-step-4 = 4. Your name and email, for the commits:
sync-connect-text = Connect makes the notes folder a git repository if it is not one, commits its notes and syncs them. Notes already on the server come into the folder.
sync-connect = Connect
sync-connecting = Connecting…
sync-kept-local = { $name } stays on this computer until its next save
sync-cant-redact = Can't redact { $name }: { $error }
sync-secret-title = Possible secret in { $name }: not committed
sync-secret-text = A pushed secret reaches the server and every copy of the repository.
sync-redact = Redact and commit
sync-redact-hover = Replace each secret with [REDACTED], then commit
sync-commit-anyway = Commit anyway
sync-keep-local = Keep local
sync-keep-local-hover = Don't commit; ask again at the next save
sync-status-error = ⚠ Not synced
sync-click-fix = Click to see what to do
sync-status-syncing = 🔄 Syncing…
sync-status-syncing-hover = Pulling and pushing the notes
sync-status-synced = ✔ Synced { $at }
sync-status-synced-hover = Notes synced with the server at { $at }. Next sync in { $minutes } min.
sync-click-change = Click to sync now or change sync
git-missing = git not found: install git to sync notes
git-not-repo = Not a git repository: { $path }
git-inside = The notes folder { $dir } is inside the git repository { $top }. syspad only syncs a folder that is a repository of its own
git-no-upstream = No upstream for branch { $branch }: run git push -u once
git-busy = Repository needs attention: { $state }
git-stopped = Sync stopped: resolve the conflict in { $files } with git
git-detached = No branch is checked out: HEAD is detached
git-open = { $n ->
    [one] { $file } is open in another program
   *[other] { $n } files are open in other programs
}
git-timed-out = git { $cmd } timed out

# Problem reports of a failed sync. git commands stay as typed.
problem-retry = Click Retry sync.
problem-sync-now = Click Sync now.
problem-online = Check that this computer is online, and on the VPN if the server is internal.
problem-detached-title = No branch is checked out
problem-detached-why = HEAD is detached: the notes folder is not on a branch, so syspad can't tell where to push. A git checkout of a commit or a tag does this.
problem-detached-step-1 = See where you are with git log --oneline -5.
problem-detached-step-2 = If you made commits here that you want to keep, name them first: git branch keep-these
problem-detached-step-3 = Go back to your branch: git switch main (or the name of your branch).
problem-open-why = A program that has the file open, such as Excel, Word or LibreOffice, locks it. git cannot change a locked file, so syspad did not start the pull.
problem-open-close = Save and close { $file } in the program that has it open.
problem-open-owner = If { $file } is not open anywhere, delete { $owner }: a program left it behind when it stopped.
problem-conflict-title = Conflict in { $files }
problem-conflict-why = The server and this computer both changed these files, and syspad only joins the two versions of a note by itself. It undid the pull, so nothing is half done; your commits are safe.
problem-conflict-step-pull = In a terminal in the notes folder, pull with a merge: git pull --no-rebase
problem-conflict-step-file = For { $file }: keep the server's version with git checkout --theirs -- { $file }, or yours with git checkout --ours -- { $file }. Then run git add -- { $file }
problem-conflict-step-both = To keep both versions, copy yours outside the notes folder before you pick the server's.
problem-conflict-step-finish = Finish with git commit --no-edit, then click Retry sync.
problem-upstream-why = The branch { $branch } does not follow a branch on the server, so syspad does not know where to push.
problem-upstream-step-connect = Connect the folder in ☰ > Sync with git…
problem-upstream-step-push = Or in a terminal in the notes folder, run once: git push -u origin { $branch }
problem-timeout-why = git { $cmd } did not finish within the time limit. A slow network, a large repository or a server that does not answer can cause it.
problem-timeout-step-raise = For a slow server or a large repository, raise git_timeout (10 to 600 seconds) in ☰ > Settings…
problem-auth-title = The server refused your login
problem-auth-why = git could not log in to the server, and syspad can't type a password for it. The login is missing, wrong or expired, or your account has no access to the repository.
problem-auth-step-fetch = Open a terminal in the notes folder and run git fetch. It must work without asking anything.
problem-auth-step-https = For an https address, store the login in a credential helper. On Windows, Git Credential Manager does it: run git fetch once and log in.
problem-auth-step-ssh = For an SSH address, load your key into the SSH agent and check it with ssh -T git@{ $host }.
problem-auth-step-access = Check that your account can still open the repository on the server.
problem-cert-title = The server certificate is not trusted
problem-cert-why = git does not trust the certificate of the server. Company servers often use a certificate of the company's own authority, which git does not know.
problem-cert-step-schannel = Make git use the Windows certificate store, which knows the company authority: git config --global http.sslBackend schannel
problem-cert-step-cainfo = Or get the certificate of the company authority as a .pem file and run: git config --global http.sslCAInfo PATH-TO-FILE.pem
problem-cert-step-verify = Never turn off http.sslVerify: anyone on the network could then read your notes.
problem-network-title = Can't reach { $host }
problem-network-why = git could not connect to { $host }. This computer is offline, the VPN is off, or the server is down.
problem-network-step-ls = In a terminal, git ls-remote { $url } must answer.
problem-network-step-next = The next timed sync tries again, or click Retry sync.
problem-rejected-title = The server refused the push
problem-protected-why = The branch { $branch } is protected on the server: your account may not push to it.
problem-protected-step-ask = Ask the admin of the server to let you push to { $branch }, or to unprotect it.
problem-protected-step-retry = Click Retry sync once that is done. Your commits stay on this computer until then.
problem-newer-why = The server has newer commits than this computer: another computer pushed between the pull and the push.
problem-newer-step = Click Retry sync: it pulls the new commits first, then pushes.
problem-identity-title = git does not know your name and email
problem-identity-why = git writes a name and an email into each commit, and has none for this repository.
problem-identity-step-name = In a terminal in the notes folder, run: git config user.name "Your Name"
problem-identity-step-email = Then run: git config user.email you@example.com
problem-identity-step-save = Save the note again, or click Retry sync.
problem-lock-title = Another git program is using the repository
problem-lock-why = git found the lock file { $file }. It exists while a git command runs, and stays behind when one crashed.
problem-lock-step-close = Close other programs that use git in the notes folder: a terminal, an editor, TortoiseGit.
problem-lock-step-delete = If none runs, delete { $file }.
problem-unknown-title = git { $cmd } failed
problem-unknown-why = syspad does not know this git error: { $error }. The full output is under Git output.
problem-unknown-step-read = Read the git output below; it often says what to do.
problem-unknown-step-copy = Click Copy details and include the text when you ask for help.
problem-stash-why = Your uncommitted changes from a failed sync are saved in the git stash.
problem-stash-step = See those changes with git stash show -p { $id }, and bring them back with git stash pop { $id } once the sync works.
problem-your-branch = your branch
problem-leftover-title = An unfinished git { $busy } blocks sync
problem-leftover-why = The notes folder is in the middle of a git { $busy }: a sync or a git command stopped before it ended. syspad does not sync until it is over.
problem-leftover-on-branch = HEAD is on branch { $branch }, so the { $busy } left nothing half done on it.
problem-leftover-detached = HEAD is detached: the { $busy } stopped part way, and { $branch } still points to where it started.
problem-leftover-changed = These files have changes not committed: { $files }.
problem-leftover-autostash = The { $busy } also holds an autostash: changes put aside before it started.
problem-leftover-step-quit = In a terminal in the notes folder, run: git { $busy } --quit. It ends the { $busy } and keeps your files, your commits and any autostash.
problem-leftover-step-compare = Compare where HEAD is with your branch: git log --oneline -5 and git log --oneline -5 { $branch }
problem-leftover-step-finish = To finish the { $busy }: fix the files git status names, git add them, then run git { $busy } --continue.
problem-leftover-step-drop = To drop it instead: git { $busy } --abort. It puts { $branch } back as it was and resets changed tracked files, so back them up first.
problem-leftover-step-pop = If git stash list then shows an autostash entry, bring your changes back with git stash pop.
problem-some-files = some files
problem-abort-title = git could not undo the failed { $busy }
problem-abort-why = The pull failed, and the git { $busy } --abort that syspad runs after it failed too: git could not write { $files }. The { $busy } is still unfinished, so sync stays blocked.
problem-abort-step-close = Close the program that has { $file } open, such as Excel for a .xlsx file. Windows does not let git change an open file.
problem-abort-step-check = Check that no program holds { $files } open and that you may write it.
problem-abort-step-quit = In a terminal in the notes folder, run: git { $busy } --quit. It keeps your files, your commits and any autostash.
problem-abort-step-abort = In a terminal in the notes folder, run: git { $busy } --abort. It puts your branch back as before the sync; git stash list then shows any autostash.
problem-backup-step = Back up these files before anything else, to a folder outside the notes folder: { $files }

# Command palette and quick open.
palette-save = Save
palette-new-note = New note
palette-retime = Change timestamp…
palette-export-html = Export as HTML…
palette-close-tab = Close tab
palette-next-tab = Next tab
palette-previous-tab = Previous tab
palette-open-notes = List of open notes
palette-preview = Preview
palette-find = Find in this note
palette-replace = Replace in this note
palette-search = Search notes
palette-project = Go to the project field
palette-goto-line = Go to line
palette-run = Run command…
palette-metadata = Note's metadata
palette-outline = Outline (TOC)
palette-copy = Copy
palette-paste = Paste
palette-paste-code = Paste as code block
palette-timestamp = Insert timestamp
palette-timeline = Insert timeline line
palette-redact = Redact secrets
palette-link = Link to note…
palette-select-all = Select all
palette-lines = Lines: { $name }
palette-back-up = Back up…
palette-restore = Restore…
palette-folder = Notes folder…
palette-import = Import files…
palette-file-types = Register or unregister file types
palette-sync = Sync with git…
palette-settings = Settings…
palette-help = Help…
palette-about = About syspad…
palette-rescan = Rescan the notes folder
palette-quick-open = Quick open a note
palette-view = View: { $name }
palette-format = Format: { $name }
palette-repository = Repository: { $name }
palette-move = Move to repository: { $name }
palette-title = Command palette
palette-hint = Type a few letters of an action
palette-empty = No matching action
palette-quick-title = Quick open
palette-link-title = Link to note
palette-note-hint = Type a few letters of a title or project
palette-no-note = No matching note

# Month and day names, period labels.
month-1 = January
month-2 = February
month-3 = March
month-4 = April
month-5 = May
month-6 = June
month-7 = July
month-8 = August
month-9 = September
month-10 = October
month-11 = November
month-12 = December
month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = May
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Aug
month-short-9 = Sep
month-short-10 = Oct
month-short-11 = Nov
month-short-12 = Dec
weekday-1 = Monday
weekday-2 = Tuesday
weekday-3 = Wednesday
weekday-4 = Thursday
weekday-5 = Friday
weekday-6 = Saturday
weekday-7 = Sunday
weekday-short-1 = Mon
weekday-short-2 = Tue
weekday-short-3 = Wed
weekday-short-4 = Thu
weekday-short-5 = Fri
weekday-short-6 = Sat
weekday-short-7 = Sun
weekday-min-1 = Mo
weekday-min-2 = Tu
weekday-min-3 = We
weekday-min-4 = Th
weekday-min-5 = Fr
weekday-min-6 = Sa
weekday-min-7 = Su
date-month-year = { $month } { $year }
date-short = { $month } { $day }
date-short-year = { $month } { $day }, { $year }
date-long = { $weekday }, { $month } { $day }, { $year }
period-week-label = Week { $week }, { $year } ({ $from } to { $to })
period-week-plain = Week { $week }, { $year }

# Import messages and the last texts of the window. The command line gets the English ones.
import-cant-save = can't save to { $dir }: { $error }
import-bad-utf8 = not valid UTF-8, bad bytes replaced
import-secrets-hidden = { $n ->
    [one] 1 secret hidden
   *[other] { $n } secrets hidden
}
import-check-note = { $hidden }, check the note
import-cant-read = can't read: { $error }
import-not-found = file not found
import-too-big = larger than 5 MB, not imported
import-folder = is a folder, not imported
import-binary = binary file, not imported
help-title = syspad help
help-about = About syspad
save-first = Save the note first
filter-zip = Zip file
filter-web = Web page
filter-md = Markdown file
filter-mdz = MDZip file
meta-start-change = Start a change
meta-start-change-hover = Start a Change record that runs this procedure
palette-start-change = Start a change from this procedure
meta-change-started = Change record started. Save it to keep it.

# Mermaid diagrams in the preview
preview-diagram = Diagram
preview-diagram-error = Cannot draw this diagram: { $reason }

run-terminal = Run in terminal
run-terminal-hover = Run it in your terminal window, for commands that need a password or a screen. Its output stays there.
templates-not-found = No template named { $name }
outside-file = Outside file
outside-not-a-file = it is not a regular file
outside-too-big = it is larger than 5 MB
outside-not-text = it is not UTF-8 text
outside-no-pictures = Pictures can be pasted only into notes

status-saved = Saved
status-unsaved = Not saved
status-note-time = Time of the note: { $time }
day-today = Today
day-yesterday = Yesterday
day-other = { $weekday }, { $date }
tasks-late = { $n ->
    [one] 1 day late
   *[other] { $n } days late
}
tasks-due-in = { $n ->
    [one] Due tomorrow
   *[other] Due in { $n } days
}
ticket-priority = { $value } priority
ticket-steps = { $n ->
    [one] { $done } of 1 step done
   *[other] { $done } of { $n } steps done
}
editor-fold = { $n ->
    [one] 1 line of metadata
   *[other] { $n } lines of metadata
}
editor-fold-hover = Show or hide the metadata block in the editor
empty-folder = This folder has no notes yet.
empty-new = Write a note
empty-other = Choose another folder…

menu-ai = AI and agents…
menu-ai-hover = Which projects an AI may read, and how to connect an agent
ai-title = AI and agents
ai-about = An AI reads nothing until you open a project to it here. Known secrets are always hidden. These choices stay on this computer and are not synced.
ai-projects = Projects
ai-default = Projects without a choice
ai-default-hover = New projects get this too
ai-closed = Closed
ai-local = AI on this computer
ai-remote = Online AI too
ai-as-above = As above ({ $level })
ai-notes = { $n ->
    [one] { $n } note
   *[other] { $n } notes
}
ai-connect = Connect an agent
ai-connect-about = An agent can search and read the notes of open projects. It can't change them. Copy the command and run it once in a terminal.
ai-connect-local = The agent's AI runs on this computer
ai-connect-local-hover = Then it also reads the projects open only to an AI on this computer
ai-connect-other = another agent (JSON)
ai-copy-for = Copy for { $name }
ai-copied-command = Copied. Run the command in a terminal, then start the agent again.
ai-copied-json = Copied. Paste it into the MCP settings of the agent.
ai-guide = Write AGENTS.md
ai-guide-hover = A file in the notes folder that tells agents how the notes work
ai-guide-done = AGENTS.md is in the notes folder
ai-guide-yours = The notes folder has an AGENTS.md of your own. It was not changed.
ai-cant-save = Can't save: { $error }
ai-limits = An agent that may read files or run commands on this computer can also read notes without Syspad. These choices don't stop that.
ai-log-empty = Nothing yet.
preview-similar = Similar incidents
tasks-care = Needs care
tasks-care-drafts = Old drafts
tasks-care-draft = { $n ->
    [one] Draft for { $n } day
   *[other] Draft for { $n } days
}
tasks-care-records = Open for long
tasks-care-record = { $n ->
    [one] Open for { $n } day
   *[other] Open for { $n } days
}
tasks-care-copies = Near copies
tasks-care-copy = Nearly the same as: { $title }

note-agent = Send to AI…
agent-title = Send to AI
agent-to = To:
agent-yours = your coding agent
agent-open = Open { $name }
agent-open-hover = The agent opens in its own window with this text, and you go on there
agent-here-hover = The answer shows next to the note
agent-stays = This AI runs on this computer. The text stays here.
agent-leaves = This text leaves your computer and goes to an online service.
agent-closed = Left out, because these projects are closed to this AI: { $projects }
agent-hint = What should the AI do? Such as: find the cause of this error
agent-exact = This is the exact text that is sent. Coloured parts are hidden. Select more text to hide it.
agent-hide = Hide selection
agent-hide-hover = Hides the selected text everywhere in what is sent. Your notes don't change.
agent-unhide = Show again
agent-count = Hidden: { $secrets } secrets, { $names } names. { $size } characters.
agent-too-long = The text is too long. Send fewer notes.
agent-names-failed = Can't replace names, so nothing can be sent: { $error }
agent-send = Send
agent-sent = { $n ->
    [one] Sent { $n } note to the agent
   *[other] Sent { $n } notes to the agent
}
agent-no-terminal = No terminal was found to open the agent in
agent-asking = Waiting for the answer, { $secs } s
agent-stop = Stop
agent-answer = Answer, with the real names back. An AI can be wrong: check it before you use it.
agent-cut = The answer was too long and ends early.
agent-copy = Copy
agent-again = Ask again
ai-log = What AI has read
ai-yours = Your AI
ai-yours-about = The AI that syspad asks when you press Send to AI. Nothing is sent before you see the text.
ai-ask = Ask
ai-service-off = No AI
ai-service-command = Another program
ai-service-key = { $name }, with an API key
ai-service-openai = OpenAI or compatible, with an API key
ai-service-local = Model on this computer (Ollama, llama.cpp)
ai-command = Command
ai-command-hint = It reads the question from its input and prints the answer
ai-address = Address
ai-key = API key
ai-key-hint = Paste a key to save it
ai-key-hint-local = Only if your server asks for one
ai-key-keep = Save key
ai-key-keep-hover = The key goes to the password store of your system, never to a file
ai-key-forget = Remove key
ai-key-stored = The key is in the password store.
ai-key-session = There is no password store here. The key is kept until syspad closes.
ai-key-forgotten = The key was removed.
ai-key-failed = The password store did not remove the key.
ai-model = Model
ai-model-hint = Name of the model
ai-model-hint-program = Empty for the usual one
ai-models = List models
ai-models-hover = Asks the service which models it has. No note is sent.
ai-models-pick = Pick a model
ai-models-found = { $n ->
    [one] { $n } model found
   *[other] { $n } models found
}
ai-needs = It gets notes of projects set to: { $level }
ai-names = Replace names before sending
ai-names-hover = Hosts, addresses and your own words become HOST-1 or NAME-1, and turn back in the answer
ai-words = Your own words, such as customers, one per line
ai-words-hint = Acme
ai-problem-off = Choose an AI in AI and agents.
ai-problem-command = Type the command to run.
ai-problem-model = Choose a model.
ai-problem-address = The address is not valid. It looks like https://host/v1.
ai-problem-http = This address needs https, or the text could be read on its way.
ai-problem-program = The program { $name } is not installed.
ai-problem-no-key = There is no API key. Save one in AI and agents.
ai-problem-key = The service did not accept the key: { $error }
ai-problem-service = The service answered with error { $status }: { $error }
ai-problem-refused = The AI declined to answer this.
ai-problem-empty = The AI gave no answer.
ai-problem-time = The AI took too long.
ai-problem-stopped = Stopped
ai-problem-failed = It did not work: { $error }
proposals-title = Proposals
proposals-count-hover = An AI wants to write something. Look at it here
proposals-count = { $n ->
    [one] { $n } proposal
   *[other] { $n } proposals
}
proposals-none = No proposal is waiting.
proposal-previous = Previous
proposal-next = Next
proposal-of = { $at } of { $count }
proposal-new = New note in { $project }
proposal-edit = Change to { $note }
proposal-from = From { $agent }, { $when }
proposal-gap = { $n ->
    [one] { $n } line without changes
   *[other] { $n } lines without changes
}
proposal-more = { $n ->
    [one] { $n } more line is not shown
   *[other] { $n } more lines are not shown
}
proposal-check = An AI can be wrong: check it before you accept it.
proposal-accept = Accept
proposal-discard = Discard
proposal-moved = The note has changed since, and this proposal no longer fits. Discard it and ask the AI again.
proposal-secret = This change would touch a secret, so it can't be made.
proposal-nothing = The note already says this.
proposal-unsaved = The note has text that is not saved. Save it first.
proposal-changed = The note has just changed. Look at the differences again.
proposal-failed = It did not work: { $error }
ask-what = What
ask-task-ask = Ask about the note
ask-task-explain = Explain the selection
ask-task-review = Review the change
ask-task-metadata = Suggest metadata
ask-task-incident = Write an incident from text
ask-task-change = Write a change from text
ask-task-procedure = Write a procedure from the incident
ask-task-handover = Write a handover report
ask-first-explain = Explain this text.
ask-first-review = Review this change before it is done.
ask-first-metadata = Suggest metadata for this note.
ask-first-incident = Write an incident from this text.
ask-first-change = Write a change from this text.
ask-first-procedure = Write a procedure from this incident.
ask-first-handover = Write a handover report from these notes.
ask-paste = Text to use
ask-paste-hint = Paste logs, a chat or an e-mail here
ask-project = Project of the note
ask-days = Days back
ask-only = Project
ask-all = All projects
ask-nothing = There is no text to send.
ask-needs-ai = This needs an AI that answers in syspad. Choose one in AI and agents.
ask-saved = My requests
ask-save = Save request…
ask-save-hover = Keeps this request under a name. It syncs with the notes
ask-remove = Remove request
ask-save-cancel = Don't save
ask-bar = Ask AI
ask-bar-hover = Ask about this note, or let an AI write a draft
answer-close = Close
answer-insert = Insert in the note
answer-insert-hover = At the cursor, or at the end. You still save the note
answer-now = The note has: { $value }
answer-new = Not used before: { $values }
answer-apply = Apply
answer-apply-hover = Puts the ticked values in the metadata. You still save the note
answer-applied = The metadata was changed. Check it and save the note.
answer-other-note = This is about another note. Open that note to apply it.
answer-no-metadata = The note has no metadata yet. Add it first, then apply.
answer-no-suggestions = The AI suggested nothing that fits. This is its answer:
proposal-problems = Still to put right:
palette-ask = AI: { $name }
ask-choose = (choose)
meaning-damaged = The downloaded file is damaged. Try again.
meaning-title = Search by meaning
meaning-about = Finds notes by what they say, not only by their words: "no space left" finds "Disk full" and sometimes notes in another language. It runs on this computer, and no text leaves it.
meaning-needs = It needs a language model from huggingface.co: one download of { $size } MB.
meaning-download = Download
meaning-arrived = { $now } of { $all } MB
meaning-use = Use search by meaning
meaning-reading = Reading the notes: { $part } %
meaning-remove = Remove the model
meaning-remove-hover = Deletes the model and what it noted about your notes. The notes stay
meaning-failed = Search by meaning doesn't work: { $error }
meaning-closest = Closest in meaning first
meaning-closest-hover = The notes closest to your search, at most 20. There is always a closest one, even if none fits
meaning-on = Search by meaning
meaning-off = Search by words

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

# Tabs, status bar, status messages, find bar, Run a command, drafts, Formatting toolbar, Table.
tabs-new-note = New note
tabs-not-saved-yet = Not saved yet
tabs-not-saved = { $name }, not saved
tabs-new-hover = New note (Ctrl+N)
tabs-close = Close tab
cant-read = Can't read { $path }: { $error }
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
sidebar-metadata = Metadata:
sidebar-metadata-hover = Show the notes whose metadata has this value
sidebar-is = is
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
note-export = Export…
note-export-html = Export as HTML…
note-trash = Move to trash
note-move = Move to repository
tasks-filter = Filter tasks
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
about-tagline = A Markdown notepad for system administrators.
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
preview-undone = Mark as not done
preview-done = Mark as done
preview-copy = Copy
preview-copy-block = Copy this code block
preview-copy-commands = Copy the commands, without prompts and output

# Metadata panel.
meta-title = Note's metadata
meta-none = This note has no metadata.
meta-preview-off = Switch off Preview to add it.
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
meta-hint-summary = One sentence: what the note is for.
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
check-date = Date { $value } is not YYYY-MM-DD, YYYY-MM-DD HH:MM or YYYY-MM-DD HH:MM:SS
check-summary-line = The Summary fits on one line
fix-join = Join it into one line
check-summary-period = End the Summary with a period
fix-period = Add the period
check-summary-words = The Summary has { $n } words. Aim for 10 to 25
check-summary-title = The Summary repeats the title. Say what the note is for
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

# Settings dialog.
settings-title = Einstellungen
settings-language = Sprache
settings-language-system = Systemstandard
settings-this-computer = Dieser Computer
settings-this-folder = Dieser Notizordner
settings-saved-in = Gespeichert in { $path }
settings-text-size = Textgröße
settings-points-unit = pt
settings-font = Schrift
settings-default-font = Standardschrift
settings-theme = Design
settings-theme-system = System
settings-theme-system-hover = Hell oder dunkel, wie das System
settings-theme-light = Hell
settings-theme-dark = Dunkel
settings-toc = Inhalt
settings-toc-check = Die Überschriften der Notiz rechts zeigen
settings-line-numbers = Zeilennummern
settings-line-numbers-check = Die Zeilen links im Editor nummerieren
settings-sync = Synchronisierung
settings-sync-on = Ein
settings-sync-off = Aus
settings-sync-button = Mit git synchronisieren…
settings-sync-button-hover = Synchronisierung einrichten, einschalten oder ausschalten
settings-sync-every = Synchronisieren alle
settings-minutes-unit = min
settings-sync-every-hover = Minuten zwischen zwei Synchronisierungen (1 bis 1440)
settings-git-timeout = git-Zeitlimit
settings-seconds-unit = s
settings-git-timeout-hover = Sekunden, die ein git-Befehl laufen darf, bevor syspad ihn stoppt (10 bis 600)
settings-close = Schließen
settings-restore = Standardwerte
settings-restore-hover = Alles außer Synchronisierung ein oder aus

# The ☰ menu.
menu-name = Menü
menu-hover = Sicherung, Wiederherstellung, Notizordner, Import, git-Synchronisierung, Einstellungen und Hilfe
menu-backup = Sichern…
menu-restore = Wiederherstellen…
menu-folder = Notizordner…
menu-import = Dateien importieren…
menu-register = Dateitypen registrieren
menu-unregister = Dateitypen abmelden
menu-sync = Mit git synchronisieren…
menu-sync-hover = git-Synchronisierung des Notizordners einrichten, jetzt synchronisieren oder ausschalten
menu-settings = Einstellungen…
menu-settings-hover = Das Aussehen von syspad auf diesem Computer und die git-Synchronisierung dieses Notizordners
menu-help = Hilfe…
menu-help-hover = So arbeiten Sie mit syspad (F1)
menu-about = Über syspad…

# Status bar.
status-lines = { $n ->
    [one] { $n } Zeile
   *[other] { $n } Zeilen
}

# Editor: top bar, menus, go to line, outline, preview menu, project field.
editor-save = Speichern
editor-save-hover = Speichern (Ctrl+S)
editor-preview = Vorschau
editor-preview-hover = Vorschau (Ctrl+P)
editor-find = Suchen
editor-find-hover = In dieser Notiz suchen (Ctrl+G)
editor-run = Ausführen
editor-run-hover = Einen Befehl ausführen und seine Ausgabe einfügen (Ctrl+R)
editor-text-hover = Textgröße, Design und Schrift
editor-outline = Gliederung
editor-outline-hover = Gliederung: Überschriften der Notiz
editor-metadata = Metadaten
editor-metadata-hover = Metadaten (Ctrl+M)
editor-hint = Hier tippen oder einfügen
editor-copy = Kopieren
editor-paste = Einfügen
editor-paste-code = Als Codeblock einfügen
editor-paste-code-hover = In einen Codeblock einfügen, ohne Terminalfarben (Ctrl+Shift+V)
editor-lines = Zeilen
editor-timestamp = Zeitstempel einfügen
editor-timeline = Zeitleistenzeile einfügen
editor-timeline-hover = Eine Zeile `- HH:MM ` (Ctrl+T)
editor-run-command = Befehl ausführen…
editor-link = Auf Notiz verlinken…
editor-link-hover = Einen Link auf eine andere Notiz einfügen
editor-redact = Geheimnisse schwärzen
editor-redact-hover = Passwörter, Tokens und private Schlüssel in dieser Notiz verbergen
editor-select-all = Alles auswählen
editor-lines-hint = Auf den ausgewählten Zeilen oder auf der ganzen Notiz, wenn nichts ausgewählt ist
editor-sort = Sortieren
editor-unique = Doppelte entfernen
editor-reverse = Umkehren
editor-trim = Leerzeichen am Zeilenende entfernen
editor-duplicate = Duplizieren
editor-delete = Löschen
editor-move-up = Nach oben
editor-move-down = Nach unten
editor-no-secrets = Keine Geheimnisse gefunden
editor-redacted = { $n ->
    [one] 1 Geheimnis verborgen. Prüfen Sie die Notiz, dann speichert Ctrl+S sie
   *[other] { $n } Geheimnisse verborgen. Prüfen Sie die Notiz, dann speichert Ctrl+S sie
}
editor-nothing-to-paste = Nichts zum Einfügen
editor-goto = Gehe zu Zeile
editor-goto-hint = Zeile oder Zeile:Spalte
editor-goto-error = Zeile 1 bis { $last }
editor-no-headings = Keine Überschriften
editor-empty-heading = (leer)
editor-copy-selection = Auswahl kopieren
editor-copy-note = Notiz kopieren
editor-project = Projekt
editor-project-hover = Projekt dieser Notiz. Leer: unbekannt
editor-smaller = Kleinerer Text
editor-larger = Größerer Text

# Tabs, status bar, status messages, find bar, Run a command, drafts, Formatting toolbar, Table.
tabs-new-note = Neue Notiz
tabs-not-saved-yet = Noch nicht gespeichert
tabs-not-saved = { $name }, nicht gespeichert
tabs-new-hover = Neue Notiz (Ctrl+N)
tabs-close = Tab schließen
cant-read = { $path } kann nicht gelesen werden: { $error }
cant-open = { $path } kann nicht geöffnet werden: { $error }
status-unclassified = Notiz noch nicht eingeordnet
status-words = { $n ->
    [one] 1 Wort
   *[other] { $n } Wörter
}
status-characters = { $n ->
    [one] 1 Zeichen
   *[other] { $n } Zeichen
}
status-position = Z { $line }, Sp { $column }
status-done = { $done }/{ $total } erledigt
status-done-hover = Abgehakte Kästchen der Aufgabenliste
notes-count = { $n ->
    [one] 1 Notiz
   *[other] { $n } Notizen
}
repos-secret-address = Die entfernte Adresse von { $name } enthält einen Benutzernamen oder ein Passwort und wird daher nicht gespeichert
repos-cant-save = Die Repository-Liste kann nicht in { $path } gespeichert werden: { $error }
folder-now = Notizordner: { $path }
folder-not-remembered = { $path } wird verwendet, kann aber nicht gemerkt werden: { $error }
folder-shared = Notizordner: { $path }. Ein anderes syspad-Fenster zeigt ihn auch
folder-missing = { $path } existiert noch nicht. Das erste Speichern legt ihn an
cant-write = { $path } kann nicht geschrieben werden: { $error }
settings-cant-save = Einstellungen können nicht in { $path } gespeichert werden: { $error }
font-not-found = Schrift { $name } nicht gefunden
font-not-found-default = Schrift { $name } nicht gefunden, die Standardschrift wird verwendet
texts-cant-load = Die Texte auf { $language } können nicht geladen werden: { $error }
save-empty = Nichts zu speichern: die Notiz ist leer
save-changed = Die Datei wurde von einem anderen Programm geändert
save-cant = Speichern in { $path } nicht möglich: { $error }
saved = { $name } gespeichert
saved-no-bookmarks = Gespeichert, aber die Lesezeichen konnten nicht aktualisiert werden: { $error }
saved-not-removed = Gespeichert, aber { $path } konnte nicht entfernt werden
duplicate-cant = { $name } kann nicht dupliziert werden: { $error }
duplicated = Dupliziert als { $name }
bookmarks-cant-save = Lesezeichen können nicht gespeichert werden: { $error }
bookmarks-cant-update = Lesezeichen können nicht aktualisiert werden: { $error }
note-not-found = Notiz nicht gefunden: { $name }
trash-cant = { $name } kann nicht in den Papierkorb verschoben werden: { $error }
trashed = { $name } in den Papierkorb verschoben
trashed-many = { $n ->
    [one] 1 Notiz in den Papierkorb verschoben
   *[other] { $n } Notizen in den Papierkorb verschoben
}
find-replaced-last = Letzter Treffer ersetzt
find-nothing-to-replace = Keine Treffer zum Ersetzen
find-replaced = { $n ->
    [one] 1 Treffer ersetzt
   *[other] { $n } Treffer ersetzt
}
find-hint = In dieser Notiz suchen
find-none = Keine Treffer
find-position = { $at } von { $n }
find-count = { $n ->
    [one] 1 Treffer
   *[other] { $n } Treffer
}
find-previous = Vorheriger Treffer (Shift+F3)
find-next = Nächster Treffer (F3)
find-close-hover = Suchleiste schließen (Esc)
find-hide-replace = Ersetzen-Zeile ausblenden
find-replace-hover = Treffer ersetzen (Ctrl+H)
find-replace-toggle = Ersetzen…
find-with = Ersetzen durch
find-replace = Ersetzen
find-replace-one-hover = Diesen Treffer ersetzen und zum nächsten gehen (Enter)
find-replace-all = Alle ersetzen
find-replace-all-hover = Alle Treffer in dieser Notiz ersetzen
close = Schließen
cancel = Abbrechen
run-cant = { $shell } kann nicht ausgeführt werden: { $error }
run-title = Einen Befehl ausführen
run-about = Läuft in { $shell }, ohne Eingabe und ohne Terminal. Befehle, die ein Passwort verlangen oder ein Terminal brauchen, wie top, funktionieren hier nicht.
run-about-home = Läuft in { $shell } in { $home }, ohne Eingabe und ohne Terminal. Befehle, die ein Passwort verlangen oder ein Terminal brauchen, wie top, funktionieren hier nicht.
run-hint = Befehl, etwa df -h
run-stop = Stoppen
run-run = Ausführen
run-running = Läuft, { $secs } s
run-ended = Beendet nach { $secs } s, { $ending }
run-ending-stopped = gestoppt
run-ending-code = Exit-Code { $code }
run-ending-signal = durch ein Signal beendet
run-insert = In die Notiz einfügen
run-insert-hover = Befehl, Exit-Code und Ausgabe am Cursor einfügen
run-hide-secrets = Geheimnisse verbergen
run-stop-close = Stoppen und schließen
drafts-title = Ungespeicherter Text gefunden
drafts-about = syspad wurde geschlossen, bevor dieser Text gespeichert war. Wiederherstellen öffnet einen davon als ungespeicherte Notiz.
drafts-restore = Wiederherstellen
drafts-discard = Verwerfen
drafts-discard-all = Alle verwerfen
drafts-later = Später
drafts-later-hover = Für den nächsten Start behalten
format-bold = Fett
format-italic = Kursiv
format-strike = Durchgestrichen
format-code = Code im Text
format-heading = Überschrift
format-normal = Normaler Text
format-heading-n = Überschrift { $n }
format-bullet = Aufzählung
format-numbered = Nummerierte Liste
format-task = Aufgabenliste
format-quote = Zitat
format-code-block = Codeblock
format-plain = Ohne Sprache
format-code-block-plain = Codeblock ohne Sprache
format-code-block-lang = Codeblock { $lang }
format-table = Tabelle
format-table-dots = Tabelle…
format-link = Link
format-rule = Horizontale Linie
format-admonition = Hinweisbox
format-admonition-kind = Hinweisbox { $kind }
format-horizontal = Horizontal
format-horizontal-hover = Überschriften in der ersten Zeile
format-vertical = Vertikal
format-vertical-hover = Überschriften in der ersten Spalte
format-columns = Spalten
format-rows = Zeilen
format-range = { $name }: 1 bis { $max }
format-insert = Einfügen

# Notes list, sidebar, views, note menu, Tasks, repositories, moving notes.
sidebar-selected = { $n ->
    [one] 1 ausgewählt
   *[other] { $n } ausgewählt
}
sidebar-clear = Auswahl aufheben
sidebar-search = Notizen durchsuchen
sidebar-project = Projekt:
sidebar-all = Alle
sidebar-period = Zeitraum:
sidebar-older = { $n ->
    [one] 1 ältere Notiz ·
   *[other] { $n } ältere Notizen ·
}
sidebar-show-all = Alle zeigen
sidebar-metadata = Metadaten:
sidebar-metadata-hover = Die Notizen zeigen, deren Metadaten diesen Wert haben
sidebar-is = ist
sidebar-no-notes = Keine Notizen
period-recent = Neueste
period-year = Jahr
period-month = Monat
period-week = Woche
period-day = Tag
view-name = Ansicht
view-notes = Notizen
view-bookmarks = Lesezeichen
view-templates = Vorlagen
view-attachments = Anhänge
view-images = Bilder
view-tasks = Aufgaben
repos-add = Ordner hinzufügen…
repos-add-hover = Einen Notizordner wählen und zur Liste hinzufügen
repos-manage = Repositories verwalten…
repos-manage-hover = Repositories umbenennen, ordnen oder entfernen
repos-picker = Repository
repos-picker-hover = Notiz-Repository (Ctrl+Shift+O)
repos-title = Repositories
repos-saved-in = Gespeichert in { $path }. Ein Repository aus der Liste zu entfernen löscht nie seine Dateien.
repos-name-of = Name von { $path }
repos-open = Ordner öffnen
repos-missing = Der Ordner fehlt
repos-remove = Entfernen
repos-remove-hover = Von der Liste nehmen. Die Dateien bleiben
repos-in-use = Der verwendete Ordner bleibt in der Liste
repos-bad-name = Ein Name darf nicht leer sein und kein | enthalten
note-show = In Notizen zeigen
note-open = Öffnen
note-edit = Bearbeiten
note-duplicate = Duplizieren
note-retime = Zeitstempel ändern…
note-bookmark = Lesezeichen setzen
note-unbookmark = Lesezeichen entfernen
note-export = Exportieren…
note-export-html = Als HTML exportieren…
note-trash = In den Papierkorb
note-move = In Repository verschieben
tasks-filter = Aufgaben filtern
tasks-records = Offene Einträge
tasks-records-tip = Hier erscheint jeder Change, Incident, Task oder Meeting mit Status New, Open, Draft oder Planned.
tasks-boxes = Offene Kästchen
tasks-boxes-tip = Hier erscheinen die nicht abgehakten `- [ ]`-Kästchen aller Notizen.
tasks-open-box = Die Notiz bei diesem Kästchen öffnen
transfer-no-bookmark = { $name } nach { $repo } verschoben, aber das Lesezeichen konnte nicht mitgehen: { $error }
transfer-exists = { $path } existiert bereits in { $repo }
transfer-cant = { $name } kann nicht nach { $repo } verschoben werden: { $error }
transfer-moved = { $name } nach { $repo } verschoben
transfer-moved-many = { $n } Notizen nach { $repo } verschoben
transfer-secret = { $done }, dort nicht committet: sie enthält ein Geheimnis
transfer-not-committed = { $done }, dort nicht committet: { $error }
sidebar-choose = (wählen)
repos-not-found = nicht gefunden

# Dialogs: unsaved, conflict, trash, About, Change timestamp, links, templates, import.
unsaved-title = Ungespeicherte Änderungen
unsaved-text = Diese Notiz hat ungespeicherte Änderungen.
save = Speichern
discard = Verwerfen
conflict-title = Die Datei wurde außerhalb von syspad geändert
conflict-text = { $name } ist nicht die Version, die Sie geöffnet haben.
conflict-both = Beide behalten
conflict-both-hover = Ihren Text als neue Notiz speichern
conflict-mine = Meinen Text behalten
conflict-mine-hover = Die Datei überschreiben
conflict-load = Die Datei laden
conflict-load-hover = Ihre ungespeicherten Änderungen verwerfen
trash-ask-one = { $name } in den Papierkorb verschieben? Sie können sie aus .trash im Notizordner wiederherstellen.
trash-ask-many = { $n } Notizen in den Papierkorb verschieben? Sie können sie aus .trash im Notizordner wiederherstellen.
trash-and-more = und { $n } weitere
trash-unsaved-one = Ungespeicherte Änderungen an dieser Notiz gehen verloren.
trash-unsaved-many = Ungespeicherte Änderungen an der geöffneten Notiz gehen verloren.
about-version = Version { $version }
about-tagline = Ein Markdown-Notizblock für Systemadministratoren.
about-text = Schnelle Notizen: Zahlen, Befehle, lange Texte und Code. Jede Notiz ist eine einfache .md-Datei, benannt nach Zeitstempel und Projekt.
about-portable = Eine portable Datei für Windows und Linux. Nichts zu installieren.
about-website = Webseite
about-downloads = Downloads
about-releases = Versionen
about-author = Autor
about-license = Lizenz
retime-title = Zeitstempel ändern
retime-label = Zeitstempel:
retime-help = YYYY-MM-DD HH:MM:SS. Die Datei wird umbenannt; ihr Text bleibt, wie er ist.
retime-change = Ändern
retime-bad-form = Verwenden Sie die Form YYYY-MM-DD HH:MM:SS
retime-cant = Der Zeitstempel von { $name } kann nicht geändert werden: { $error }
retime-renamed = { $old } in { $new } umbenannt
retime-no-bookmarks = Zeitstempel geändert, aber die Lesezeichen konnten nicht aktualisiert werden: { $error }
links-updated = Links in { $notes } aktualisiert
links-skipped = Links in { $notes } mit ungespeichertem Text nicht aktualisiert
links-failed = Links in { $error } können nicht aktualisiert werden
templates-cant-read = Die Vorlagen können nicht gelesen werden: { $error }
templates-cant-add = Die Standardvorlagen können nicht hinzugefügt werden: { $error }
templates-cant-open = Vorlage { $name } kann nicht geöffnet werden: { $error }
templates-save-first = Speichern oder verwerfen Sie diese Vorlage, bevor Sie syspad schließen
templates-new = Neue Vorlage
templates-none = Keine Vorlagen. Eine Vorlage ist der Text, mit dem eine neue Notiz beginnt.
templates-click = Klicken Sie auf eine Vorlage, um eine neue Notiz zu beginnen.
templates-edit = Vorlage bearbeiten
templates-trash-hover = Vorlage in den Papierkorb
templates-name = Name:
templates-hint = Text, mit dem eine neue Notiz beginnt
templates-fills = Eine neue Notiz füllt { $names } aus
templates-save = Vorlage speichern
templates-saved = Vorlage { $name } gespeichert
templates-choose = Vorlage wählen
templates-free = Freier Stil
templates-trash-ask = Vorlage { $name } in den Papierkorb verschieben? Sie können sie aus .trash im Notizordner wiederherstellen.
templates-trashed = Vorlage { $name } in den Papierkorb verschoben
templates-cant-trash = Vorlage { $name } kann nicht in den Papierkorb verschoben werden: { $error }
import-pick = Dateien importieren
attach-pick = Anhänge hinzufügen
import-title = Import
file-types-title = Dateitypen
ok = OK

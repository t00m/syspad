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
tabs-close-all = Alle Tabs schließen
tabs-close-left = Tabs links schließen
tabs-close-right = Tabs rechts schließen
switcher-button = { $n } offene Notizen
copied-text = Kopiert: { $text }
cant-read = { $path } kann nicht gelesen werden: { $error }
note-gone = { $path } ist nicht mehr da. Ctrl+S schreibt die Datei neu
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
find-invalid = Ungültiges Muster
find-regex-on = Mit regulärem Ausdruck suchen
find-regex-off = Nach einfachem Text suchen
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
sidebar-expand = Alle aufklappen
sidebar-collapse = Alle zuklappen
sidebar-as-list = Als Liste zeigen
sidebar-as-tree = Als Baum zeigen
sidebar-metadata = Metadaten:
sidebar-metadata-hover = Die Notizen zeigen, deren Metadaten diesen Wert haben. Filter addieren sich.
sidebar-is = ist
sidebar-filter-remove = Diesen Filter entfernen
sidebar-filter-clear = Alle Filter entfernen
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
view-searches = Gespeicherte Suchen
searches-save = Suche speichern
searches-save-hover = Diese Suche, das Projekt, den Zeitraum und die Metadatenfilter unter einem Namen speichern
searches-name = Name:
searches-name-hint = Offene RHEL-Änderungen
searches-save-button = Speichern
searches-saved = Suche „{ $name }“ gespeichert
searches-cant-save = Die gespeicherten Suchen können nicht gespeichert werden: { $error }
searches-project = Projekt { $project }
searches-none = Noch keine gespeicherten Suchen. Grenzen Sie in der Ansicht Notizen die Liste ein und klicken Sie auf Suche speichern.
searches-remove = Diese gespeicherte Suche entfernen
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
note-copy-path = Dateipfad kopieren
note-copy-name = Dateinamen kopieren
note-export = Exportieren…
note-export-mdzip = Als MDZip exportieren…
note-export-html = Als HTML exportieren…
note-trash = In den Papierkorb
note-move = In Repository verschieben
tasks-filter = Aufgaben filtern
tasks-due = Fällig
tasks-due-today = Heute fällig
tasks-due-on = Fällig am { $day }
tasks-due-count = { $n ->
    [one] 1 Eintrag fällig
   *[other] { $n } Einträge fällig
}
tasks-due-count-hover = Heute fällige oder überfällige Einträge. Klicken, um die Ansicht Aufgaben zu zeigen.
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
about-tagline = Ein Markdown-Editor für Systemadministratoren.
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
sidebar-set-project = Projekt festlegen…
sidebar-copy-paths = Dateipfade kopieren
set-project-title = Projekt von { $n } Notizen festlegen
set-project-hint = Projekt eingeben oder auswählen
set-project-help = Die Notizen behalten Text und Zeitstempel. Ihre Dateinamen erhalten das neue Projekt.
set-project-set = Festlegen
set-project-done =
    { $n ->
        [one] 1 Notiz hat jetzt
       *[other] { $n } Notizen haben jetzt
    } das Projekt { $project }
set-project-cant = { $name } kann das neue Projekt nicht erhalten: { $error }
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
templates-name-taken = Es gibt schon eine Vorlage namens { $name }
templates-give-name = Gib der Vorlage einen Namen
templates-empty = Die Vorlage ist leer
templates-changed-elsewhere = Ein anderes Programm hat diese Vorlage geändert. Brich ab und öffne sie neu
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

# Files dialog, Attachments and Images, preview buttons.
files-cant-back-up = Sicherung nicht möglich: { $error }
files-backed-up = { $n ->
    [one] 1 Datei gesichert in { $path }
   *[other] { $n } Dateien gesichert in { $path }
}
files-cant-export = Export nicht möglich: { $error }
files-exported = { $notes } nach { $path } exportiert
files-no-note = Es gibt keine Notiz zum Exportieren
files-exported-html = { $path } exportiert. Drucken Sie es im Webbrowser, um ein PDF zu erhalten
files-cant-restore = Wiederherstellung nicht möglich: { $error }
files-no-file-name = der Pfad braucht einen Dateinamen
files-exists = { $path } gibt es schon
files-nothing-to-export = es gibt keine Notizen zum Exportieren
files-nothing-to-back-up = es gibt keine Notizen zum Sichern
files-no-notes-in = keine Notizen in { $path } gefunden
mdz-bad-path = Das Archiv enthält einen unsicheren Dateinamen: { $path }
mdz-duplicate-path = Das Archiv enthält zwei Dateien namens { $path }
mdz-path-conflict = Das Archiv enthält { $path } als Datei und als Ordner
mdz-not-zip = { $path } ist kein ZIP-Archiv oder ist beschädigt: { $error }
mdz-encrypted = Das Archiv enthält eine verschlüsselte Datei: { $path }
mdz-method = Das Archiv packt { $path } auf eine Art, die syspad nicht lesen kann
mdz-too-many = Das Archiv enthält mehr als { $max } Dateien
mdz-too-large = Das Archiv ist entpackt größer als { $max } MB
mdz-too-tight = Das Archiv packt { $path } zu stark, um sicher zu sein
mdz-too-big = { $path } im Archiv ist größer als { $max } Bytes
mdz-symlink = ein symbolischer Link, nicht gefolgt
mdz-bad-manifest = Die manifest.json des Archivs ist ungültig: { $error }
mdz-version = Das Archiv braucht MDZip { $version }, neuer als syspad lesen kann
mdz-mode = Das Archiv hat einen Modus, den syspad nicht kennt: { $mode }
mdz-entry-point = Der Einstiegspunkt in manifest.json ist kein Dateiname
mdz-entry-point-invalid = Die manifest.json nennt { $path } als Startseite, aber das ist kein gültiger Pfad einer Markdown-Datei. Prüfe die Notizen vor dem Import
mdz-entry-point-missing = Die manifest.json nennt { $path } als Startseite, aber das Archiv enthält sie nicht. Prüfe die Notizen vor dem Import
mdz-default-title = syspad-Notizen, { $from } bis { $to }
mdz-default-title-day = syspad-Notizen, { $date }
mdz-index-intro = Aus syspad exportierte Notizen vom { $date }, die neuesten zuerst.
mdz-readme-what = Diese Datei ist ein MDZip-Paket: Markdown-Notizen und die Dateien, die sie verwenden, in einem ZIP-Archiv.
mdz-readme-start = Beginne mit index.md: Sie listet alle Notizen, die neuesten zuerst, mit einem Link zu jeder.
mdz-readme-open-title = So öffnest du sie
mdz-readme-open = Es ist eine ZIP-Datei, also öffnet sie jedes Entpackprogramm. Öffne dann die .md-Dateien mit einem Markdown-Editor oder -Betrachter. syspad importiert sie mit Dateien importieren.
mdz-readme-agents = AGENTS.md erklärt das Format und die Konventionen der Notizen, für KI-Agenten und Werkzeuge.
mdz-readme-more = Weitere Informationen
mdz-readme-spec = MDZip-Spezifikation
mdz-readme-site = MDZip-Website
mdz-readme-syspad = syspad, der Editor, der diese Datei geschrieben hat
mdz-report-same = { $name } ist schon im Notizordner, mit demselben Text
mdz-report-too-big = { $path } ist größer als { $max } MB und wird nicht importiert
mdz-report-not-text = { $path } ist kein UTF-8-Text und wird nicht importiert
mdz-report-skipped = { $path }: { $why }
mdz-report-document = Das Archiv ist ein Dokument in Teilen: Jeder Teil wird eine eigene Notiz.
mdz-report-hidden = { $path } ist eine versteckte Datei und wird nicht importiert
mdz-report-links-out = Links, die aus dem Archiv hinauszeigen, bleiben, wie sie sind: { $count }
mdz-import-title = { $name } importieren
mdz-project = Projekt
mdz-tab-notes = Notizen ({ $n })
mdz-tab-support = Begleitdateien ({ $n })
mdz-tab-resources = Ressourcen ({ $n })
mdz-tab-report = Bericht ({ $n })
mdz-view = Anzeigen
mdz-hide = Ausblenden
mdz-reused = schon im Notizordner
mdz-nothing = Nichts zu berichten.
mdz-support-hint = Diese Dateien beschreiben das Archiv. Hake eine an, um sie als Notiz neben den anderen zu importieren.
mdz-import = Importieren
mdz-imported = { $notes } und { $files } aus { $name } importiert
mdz-from-file-name = behält ihren Namen
mdz-from-front-matter = Datum aus den Metadaten
mdz-from-manifest = Datum aus dem Manifest
mdz-from-entry = Datum der Datei im Archiv
mdz-from-now = Datum des Imports
mdz-from-notes = neben der neuesten Notiz
files-restored = { $n ->
    [one] 1 Datei wiederhergestellt
   *[other] { $n } Dateien wiederhergestellt
}
files-restored-both = , davon { $n } neben einer anderen Version
files-restored-same = . { $n } bereits vorhanden
files-cant-use = { $path } kann nicht verwendet werden: { $error }
files-no-dialog = Der Dateidialog des Systems ist nicht verfügbar. Geben Sie den Pfad ein
files-backup-title = Notizen sichern
files-backup-text = Speichert alle Notizen, Vorlagen und Lesezeichen in einer ZIP-Datei. Der Papierkorb ist nicht enthalten.
files-backup-button = Sichern
files-restore-title = Notizen wiederherstellen
files-restore-text = Fügt die Notizen einer Sicherung diesem Notizordner hinzu. Nichts wird gelöscht oder überschrieben: Weicht eine Notiz ab, bleiben beide Versionen erhalten.
files-restore-button = Wiederherstellen
files-folder-title = Notizordner
files-folder-text = syspad liest und speichert Notizen hier, jetzt und in künftigen Sitzungen. Ihre Notizen werden nicht verschoben.
files-folder-button = Diesen Ordner verwenden
files-export-note-title = Notiz exportieren
files-export-note-text = Speichert eine Kopie der Notiz als Markdown-Datei.
files-export-notes-title = Notizen exportieren
files-export-notes-text = Speichert eine Kopie der ausgewählten Notizen in einer ZIP-Datei.
files-export-button = Exportieren
files-html-title = Als HTML exportieren
files-html-text = Speichert die Notiz als eine Webseite mit eingebetteten Bildern. Ein Webbrowser zeigt sie an und druckt sie als PDF.
files-mdzip-title = Als MDZip exportieren
files-mdzip-text = Speichert die Notizen mit den Bildern und Anhängen, auf die sie verlinken, in einer MDZip-Datei (.mdz), die andere Programme und KI-Werkzeuge lesen können.
files-mdzip-name = Titel
files-mdzip-exported = { $notes } und { $files } nach { $path } exportiert
files-mdzip-links-out = Links auf Notizen, die nicht im Export sind: { $n }.
files-mdzip-missing = Nicht gefunden, weggelassen: { $names }.
files-mdzip-secrets = Gefundene Geheimnisse: { $secrets }, in { $notes }. Das Archiv kann sie als [REDACTED] enthalten.
files-mdzip-hide = Mit verborgenen Geheimnissen exportieren
files-mdzip-as-is = Unverändert exportieren
mdz-files-count = { $n ->
    [one] 1 Bild oder Anhang
   *[other] { $n } Bilder und Anhänge
}
files-hint-restore = Eine .zip-Sicherung oder ein Ordner
files-hint-path = Vollständiger Pfad
files-browse = Durchsuchen…
files-choose-zip = ZIP wählen…
files-choose-folder = Ordner wählen…
files-default-folder = Standardordner
files-default-folder-hover = Wo syspad Notizen ablegt, wenn Sie nichts wählen
files-replace-ask = { $path } existiert bereits. Ersetzen?
files-replace = Ersetzen
files-full-path = Geben Sie einen vollständigen Pfad an
attach-cant-read = { $kind ->
    [image] Die Bilder können nicht gelesen werden: { $error }
   *[attachment] Die Anhänge können nicht gelesen werden: { $error }
}
attach-not-found = { $kind ->
    [image] Bild nicht gefunden: { $name }
   *[attachment] Anhang nicht gefunden: { $name }
}
attach-cant-add = { $name } kann nicht hinzugefügt werden: { $error }
attach-added = { $name } hinzugefügt
attach-pasted = Bild eingefügt: { $name }
paste-name-not-kept = aber der Name konnte für das nächste Einfügen nicht gespeichert werden: { $error }
attach-cant-paste = Das Bild kann nicht eingefügt werden: { $error }
attach-is-folder = es ist ein Ordner
attach-too-big = größer als 10 MB
attach-no-name = die Datei hat keinen brauchbaren Namen
attach-bad-picture = das Bild hat die falsche Größe
attach-give-name = { $kind ->
    [image] Gib dem Bild einen Namen
   *[attachment] Gib dem Anhang einen Namen
}
attach-name-taken = { $kind ->
    [image] Es gibt schon ein Bild namens { $name }
   *[attachment] Es gibt schon einen Anhang namens { $name }
}
paste-title = Bild einfügen
paste-alt = Alternativtext:
paste-alt-help = Was das Bild zeigt, für alle, die es nicht sehen können. Bleibt das Feld leer, wird der Dateiname verwendet.
paste-button = Einfügen
paste-taken = Es gibt schon ein Bild namens { $name }
paste-bad-name = Geben Sie dem Bild einen anderen Namen
attach-added-attachments = { $n } Anhänge hinzugefügt
attach-added-images = { $n } Bilder hinzugefügt
attach-added-files = { $n } Dateien hinzugefügt
attach-copied = { $link } kopiert
attach-add-hover = { $kind ->
    [image] Dateien in den Bilderordner kopieren, je höchstens 10 MB. Bilder kommen nach resources/images, andere Dateien nach resources/attachments
   *[attachment] Dateien in den Anhangsordner kopieren, je höchstens 10 MB. Bilder kommen nach resources/images, andere Dateien nach resources/attachments
}
attach-add = { $kind ->
    [image] + Bild hinzufügen
   *[attachment] + Anhang hinzufügen
}
attach-search = { $kind ->
    [image] Bilder durchsuchen
   *[attachment] Anhänge durchsuchen
}
attach-none = { $kind ->
    [image] Keine Bilder
   *[attachment] Keine Anhänge
}
attach-no-match = { $kind ->
    [image] Kein Bild passt
   *[attachment] Kein Anhang passt
}
attach-click = Klicken Sie auf eine Datei, um ihren Link zu kopieren.
attach-open = Mit dem zugehörigen Programm öffnen
attach-rename = { $kind ->
    [image] Bild umbenennen
   *[attachment] Anhang umbenennen
}
attach-trash-hover = { $kind ->
    [image] Bild in den Papierkorb
   *[attachment] Anhang in den Papierkorb
}
attach-copy-link = Link kopieren
attach-files = { $n } Dateien
attach-add-as = { $what } hinzufügen als
attach-as-attachments = Anhänge
attach-as-attachments-hover = Unverändert kopieren: Bilder nach resources/images, andere Dateien nach resources/attachments
attach-as-notes = Notizen
attach-as-notes-hover = Textdateien als neue Notizen importieren
attach-rename-title = { $kind ->
    [image] Bild umbenennen
   *[attachment] Anhang umbenennen
}
attach-links-stay = Links auf den alten Namen in Notizen werden nicht geändert.
attach-rename-button = Umbenennen
attach-renamed = { $old } in { $new } umbenannt
attach-trash-ask = { $kind ->
    [image] Bild { $name } in den Papierkorb verschieben? Sie können es aus .trash im Notizordner wiederherstellen.
   *[attachment] Anhang { $name } in den Papierkorb verschieben? Sie können ihn aus .trash im Notizordner wiederherstellen.
}
attach-trashed = { $kind ->
    [image] Bild { $name } in den Papierkorb verschoben
   *[attachment] Anhang { $name } in den Papierkorb verschoben
}
attach-cant-trash = { $kind ->
    [image] Bild { $name } kann nicht in den Papierkorb verschoben werden: { $error }
   *[attachment] Anhang { $name } kann nicht in den Papierkorb verschoben werden: { $error }
}
preview-open = { $name } öffnen
preview-linked-from = Verlinkt von
html-metadata = Metadaten
preview-undone = Als nicht erledigt markieren
preview-done = Als erledigt markieren
preview-copy = Kopieren
preview-copy-block = Diesen Codeblock kopieren
preview-copy-commands = Die Befehle kopieren, ohne Prompts und Ausgabe
preview-run = Ausführen
preview-run-hover = Diese Befehle ausführen und ihre Ausgabe unter den Block setzen

# Metadata panel.
meta-title = Metadaten der Notiz
meta-none = Diese Notiz hat keine Metadaten.
meta-preview-off = Klicken Sie auf Bearbeiten, um sie hinzuzufügen.
meta-edit = Bearbeiten
meta-edit-hover = Die Metadaten hier bearbeiten. Die Notiz bleibt in der Vorschau.
meta-done = Fertig
meta-done-hover = Die Metadaten zum Lesen zeigen
meta-filter-hover = Die Notizen zeigen, deren { $key } { $value } ist. Filter addieren sich.
meta-about = Metadaten beschreiben die Notiz mit Eigenschaften wie Author, Category, Product und Tag. syspad folgt dabei den Regeln von KB4IT.
meta-kind = Art der Notiz:
meta-add = Metadaten hinzufügen
meta-add-hover = Fügt oben in der Notiz die Eigenschaften ein, die KB4IT braucht
meta-kind-procedure = Betriebsverfahren, Runbook oder wiederkehrende Prüfung
meta-kind-note = Konzept, Hintergrund, Vergleich oder Beobachtung
meta-kind-post = Blogbeitrag, Ankündigung oder Artikel
meta-kind-report = Status-, Analyse- oder Kapazitätsbericht mit Befunden
meta-kind-change = Eintrag zu einer geplanten oder erledigten Änderung
meta-kind-incident = Eintrag zu einer Störung oder Beeinträchtigung eines Dienstes
meta-kind-task = Eintrag zu einer Aufgabe, die bis zum Abschluss verfolgt wird
meta-kind-meeting = Protokoll einer Besprechung, Überprüfung oder Diskussion
meta-required = Jedes KB4IT-Dokument braucht sie
meta-now = Jetzt
meta-now-hover = Das heutige Datum; ein Eintrag bekommt auch die Uhrzeit
meta-remove = { $key } entfernen
meta-hint-tag = kleingeschriebene Wörter
meta-hint-list = Durch Kommas getrennt
meta-add-property = Eigenschaft hinzufügen:
meta-property-hint = Name, etwa OS oder SID
meta-add-button = Hinzufügen
meta-ok = ✔ Die Metadaten folgen den Regeln von KB4IT
meta-checks = Prüfungen: { $rules } offen, { $tips } Tipps
meta-fix-all = Alles beheben
meta-fix-all-hover = Wendet alle Korrekturen unten an. Strg+Z im Editor macht sie rückgängig
meta-tip = Tipp:

# Metadata checks and fixes. Property names and values stay as KB4IT writes them.
check-repeated = { $key } kommt { $n }-mal vor. KB4IT behält die letzte
fix-keep-last = Letzte { $key } behalten
check-unused = { $key } wird nicht mehr verwendet
fix-remove = { $key } entfernen
check-title = Der Titel gehört in eine #-Überschrift, nicht in eine Eigenschaft Title
fix-to-heading = In eine #-Überschrift verschieben
check-write-name = Schreiben Sie { $name }, nicht { $key }
fix-rename = In { $name } umbenennen
check-spaces = "{ $key }": Eigenschaftsnamen haben keine Leerzeichen
check-capital = Eigenschaftsnamen beginnen mit einem Großbuchstaben: { $name }
check-missing = { $key } fehlt
check-empty = { $key } ist leer
fix-set = { $key }: { $value } setzen
check-one-value = { $key } nimmt einen Wert
check-write-value = Schreiben Sie { $key }: { $value }
check-old-category = Category: { $value } ist die alte Form. Verwenden Sie Category: { $category } und WorkType: { $worktype }
fix-set-pair = Category: { $category }, WorkType: { $worktype } setzen
check-near-status = Status: { $value } ist kein bekannter Wert. { $near } kommt nahe
check-template = Category: Template wird von den kb4itdoc-Regeln nicht verwendet
check-unknown = { $value } ist kein bekannter Wert für { $key }. Verwenden Sie einen von: { $list }
check-record-pair = Ein Record gehört zu WorkType Change, Incident oder Task
check-minutes-pair = Minutes gehört zu WorkType Meeting
check-knowledge-pair = Category { $category } gehört zu WorkType Knowledge
check-record-doctype = Einträge verwenden DocType Reference
check-priority = Ein { $kind } hat eine Priority
check-date = { $key } { $value } ist nicht YYYY-MM-DD, YYYY-MM-DD HH:MM oder YYYY-MM-DD HH:MM:SS
check-close = Beenden Sie die Metadaten mit ---, nicht mit ...
fix-close = --- schreiben
check-line = KB4IT kann diese Zeile nicht lesen: { $line }. Die Notiz würde auf der Website fehlen
check-unreadable = KB4IT kann { $key } so nicht lesen. Die Notiz würde auf der Website fehlen
fix-rewrite = { $key } mit den richtigen Anführungszeichen neu schreiben
check-only-signs = { $value } in { $key } hat keine Buchstaben oder Ziffern. Die Notiz würde auf der Website von KB4IT fehlen
check-dash = { $key } enthält einen Geviertstrich
fix-comma = Komma verwenden
check-placeholder = { $value } in { $key } ist ein Platzhalter. Geben Sie einen echten Wert an
check-tags-lower = Tags sind kleingeschrieben
fix-lower = Kleinschreiben
check-both = { $value } steht in { $first } und in { $key }. Behalten Sie es in der genaueren
check-tag-taken = { $value } steht schon in { $key }. Ein Wert gehört in nur eine Eigenschaft
fix-remove-tag = { $value } aus Tag entfernen
check-tag-product = { $value } sieht wie ein Produkt aus. Setzen Sie es in Product oder Database
check-database = { $value } ist eine Datenbank: sie gehört in Database, nicht in Product
fix-move = { $value } nach { $key } verschieben
check-os = OS enthält Linux, Windows oder Unix. { $value } gehört in Product
check-slash = Filesystem-Pfade enden ohne Schrägstrich
fix-slashes = Schrägstriche entfernen
check-order = Eigenschaften stehen in alphabetischer Reihenfolge
fix-sort = Sortieren
check-add-title = Fügen Sie nach den Metadaten eine Überschrift # Titel ein
check-blank-line = Lassen Sie eine Leerzeile zwischen Metadaten und Titel
fix-blank-line = Leerzeile korrigieren
check-start-title = Beginnen Sie die Notiz nach den Metadaten mit einer Überschrift # Titel
fix-first-line = Erste Zeile zum Titel machen

# Sync window, status bar and git errors.
sync-on = Synchronisierung mit git ist an
sync-off = Synchronisierung mit git ist aus
sync-not-committed = Nicht committet { $file }: { $error }
sync-conflict-kept = Sync-Konflikt: Ihre Version von { $file } wurde als { $copy } gespeichert
sync-fix-done = Korrektur erledigt: synchronisiere
sync-fix-failed = Korrektur fehlgeschlagen: { $error }
sync-hint-address = Prüfen Sie die Adresse, ob das Repository existiert und ob Ihr Konto darauf zugreifen kann.
sync-login = syspad kann für git kein Passwort eingeben. Verwenden Sie einen SSH-Schlüssel mit einer Adresse wie git@github.com:sie/notizen.git oder einen git credential helper für https-Adressen. Mit SSH verbinden Sie sich einmal im Terminal (ssh -T git@github.com), um den Serverschlüssel zu akzeptieren. Im Terminal muss git ls-remote ADRESSE ohne Rückfragen funktionieren.
sync-inside-repo = Die Commits würden in jenes Repository gehen. Wählen Sie einen anderen Notizordner unter ☰ > Notizordner… oder legen Sie Ihre Notizen in einen Ordner außerhalb eines git-Repositorys und verbinden Sie ihn hier.
sync-private = Notizen werden auf diesen Server gepusht. Verwenden Sie ein privates Repository: Notizen können Passwörter und Hostnamen enthalten.
sync-title = Mit git synchronisieren
sync-intro = syspad committet jede gespeicherte Notiz mit git und synchronisiert den Notizordner mit einem Repository auf einem Server: beim Start von syspad, alle { $minutes } Minuten und wenn Sie auf Jetzt synchronisieren klicken.
sync-notes-folder = Notizordner: { $path }
sync-quit-text = Beendet den unfertigen { $busy }. Ihre Dateien, Commits und ein etwaiger Autostash bleiben, wie sie sind. Danach synchronisiert syspad.
sync-delete-file = { $file } löschen
sync-lock-text = Entfernt die Sperrdatei. Tun Sie das nur, wenn kein anderes git-Programm den Notizordner nutzt.
sync-identity-text = Setzt Name und E-Mail Ihrer Commits nur für diesen Notizordner.
sync-set-identity = Name und E-Mail setzen
sync-name = Name
sync-email = E-Mail
sync-run-fix-ask = Diese Korrektur ausführen?
sync-run-fix = Korrektur ausführen
sync-checking = Prüfe git und den Notizordner…
sync-no-git = git ist nicht installiert
sync-install-git = syspad synchronisiert mit dem git-Programm dieses Computers. Installieren Sie git und prüfen Sie erneut:
sync-check-again = Erneut prüfen
sync-server = Server: { $url }, Branch { $branch }
sync-is-off = Synchronisierung ist aus
sync-turn-on = Synchronisierung einschalten
sync-is-on = Synchronisierung ist an
sync-syncing = Synchronisiere…
sync-not-synced = Nicht synchronisiert: { $error }
sync-last = Letzte Synchronisierung { $at }
sync-now = Jetzt synchronisieren
sync-turn-off = Synchronisierung ausschalten
sync-turn-off-hover = Kein Committen und Synchronisieren mehr; das Repository bleibt, wie es ist
sync-why = Warum: { $why }
sync-how = So beheben Sie es:
sync-git-output = Ausgabe von git
sync-copy-details = Details kopieren
sync-copy-details-hover = Diesen Bericht ohne Passwörter kopieren, um Hilfe zu erbitten. Er bleibt auf Englisch.
sync-retry = Synchronisierung wiederholen
sync-quit = Unfertigen { $busy } beenden
sync-remove-lock = Sperrdatei entfernen
sync-lock-recent = Die Sperrdatei ist neu ({ $s } s): Ein git-Programm nutzt sie vielleicht noch.
sync-not-connected = Der Notizordner ist noch mit keinem Server verbunden
sync-step-1 = 1. Legen Sie auf Ihrem git-Server ein leeres privates Repository an. Auf GitHub: New repository, Private, ohne README. Ein Repository mit den Notizen eines anderen Computers geht auch.
sync-step-2 = 2. Dieser Computer muss den Server ohne Passwort erreichen:
sync-step-3 = 3. Adresse des Repositorys:
sync-step-4 = 4. Ihr Name und Ihre E-Mail, für die Commits:
sync-connect-text = Verbinden macht den Notizordner zu einem git-Repository, falls er keins ist, committet seine Notizen und synchronisiert sie. Notizen auf dem Server kommen in den Ordner.
sync-connect = Verbinden
sync-connecting = Verbinde…
sync-kept-local = { $name } bleibt bis zum nächsten Speichern auf diesem Computer
sync-cant-redact = { $name } kann nicht geschwärzt werden: { $error }
sync-secret-title = Mögliches Geheimnis in { $name }: nicht committet
sync-secret-text = Ein gepushtes Geheimnis erreicht den Server und jede Kopie des Repositorys.
sync-redact = Schwärzen und committen
sync-redact-hover = Jedes Geheimnis durch [REDACTED] ersetzen, dann committen
sync-commit-anyway = Trotzdem committen
sync-keep-local = Lokal behalten
sync-keep-local-hover = Nicht committen; beim nächsten Speichern erneut fragen
sync-status-error = ⚠ Nicht synchronisiert
sync-click-fix = Klicken, um zu sehen, was zu tun ist
sync-status-syncing = 🔄 Synchronisiere…
sync-status-syncing-hover = Notizen werden geholt und gepusht
sync-status-synced = ✔ Synchronisiert { $at }
sync-status-synced-hover = Notizen um { $at } mit dem Server synchronisiert. Nächste Synchronisierung in { $minutes } min.
sync-click-change = Klicken, um jetzt zu synchronisieren oder die Synchronisierung zu ändern
git-missing = git nicht gefunden: Installieren Sie git, um Notizen zu synchronisieren
git-not-repo = Kein git-Repository: { $path }
git-inside = Der Notizordner { $dir } liegt im git-Repository { $top }. syspad synchronisiert nur einen Ordner, der ein eigenes Repository ist
git-no-upstream = Kein Upstream für Branch { $branch }: einmal git push -u ausführen
git-busy = Repository braucht Aufmerksamkeit: { $state }
git-stopped = Synchronisierung gestoppt: Lösen Sie den Konflikt in { $files } mit git
git-detached = Kein Branch ausgecheckt: HEAD ist losgelöst
git-open = { $n ->
    [one] { $file } ist in einem anderen Programm geöffnet
   *[other] { $n } Dateien sind in anderen Programmen geöffnet
}
git-timed-out = git { $cmd } hat das Zeitlimit überschritten

# Problem reports of a failed sync. git commands stay as typed.
problem-retry = Klicken Sie auf Synchronisierung wiederholen.
problem-sync-now = Klicken Sie auf Jetzt synchronisieren.
problem-online = Prüfen Sie, ob dieser Computer online ist, und im VPN, wenn der Server intern ist.
problem-detached-title = Kein Branch ist ausgecheckt
problem-detached-why = HEAD ist losgelöst: Der Notizordner ist auf keinem Branch, daher weiß syspad nicht, wohin es pushen soll. Ein git checkout eines Commits oder Tags bewirkt das.
problem-detached-step-1 = Sehen Sie mit git log --oneline -5 nach, wo Sie sind.
problem-detached-step-2 = Wenn Sie hier Commits gemacht haben, die Sie behalten wollen, benennen Sie sie zuerst: git branch keep-these
problem-detached-step-3 = Gehen Sie zurück zu Ihrem Branch: git switch main (oder der Name Ihres Branches).
problem-open-why = Ein Programm, das die Datei geöffnet hat, etwa Excel, Word oder LibreOffice, sperrt sie. git kann keine gesperrte Datei ändern, daher hat syspad den Pull nicht gestartet.
problem-open-close = Speichern und schließen Sie { $file } in dem Programm, das sie geöffnet hat.
problem-open-owner = Wenn { $file } nirgends geöffnet ist, löschen Sie { $owner }: Ein Programm hat sie beim Beenden zurückgelassen.
problem-conflict-title = Konflikt in { $files }
problem-conflict-why = Server und dieser Computer haben diese Dateien beide geändert, und syspad führt nur die zwei Versionen einer Notiz selbst zusammen. Es hat den Pull rückgängig gemacht, nichts ist halb erledigt; Ihre Commits sind sicher.
problem-conflict-step-pull = Im Terminal im Notizordner mit Merge pullen: git pull --no-rebase
problem-conflict-step-file = Für { $file }: Behalten Sie die Server-Version mit git checkout --theirs -- { $file } oder Ihre mit git checkout --ours -- { $file }. Dann git add -- { $file } ausführen
problem-conflict-step-both = Um beide Versionen zu behalten, kopieren Sie Ihre aus dem Notizordner, bevor Sie die des Servers wählen.
problem-conflict-step-finish = Schließen Sie mit git commit --no-edit ab und klicken Sie dann auf Synchronisierung wiederholen.
problem-upstream-why = Der Branch { $branch } folgt keinem Branch auf dem Server, daher weiß syspad nicht, wohin es pushen soll.
problem-upstream-step-connect = Verbinden Sie den Ordner unter ☰ > Mit git synchronisieren…
problem-upstream-step-push = Oder im Terminal im Notizordner einmal ausführen: git push -u origin { $branch }
problem-timeout-why = git { $cmd } wurde nicht im Zeitlimit fertig. Ein langsames Netz, ein großes Repository oder ein Server, der nicht antwortet, kann die Ursache sein.
problem-timeout-step-raise = Für einen langsamen Server oder ein großes Repository erhöhen Sie git_timeout (10 bis 600 Sekunden) unter ☰ > Einstellungen…
problem-auth-title = Der Server hat Ihre Anmeldung abgelehnt
problem-auth-why = git konnte sich nicht beim Server anmelden, und syspad kann kein Passwort dafür eingeben. Die Anmeldung fehlt, ist falsch oder abgelaufen, oder Ihr Konto hat keinen Zugriff auf das Repository.
problem-auth-step-fetch = Öffnen Sie ein Terminal im Notizordner und führen Sie git fetch aus. Es muss ohne Rückfragen funktionieren.
problem-auth-step-https = Für eine https-Adresse speichern Sie die Anmeldung in einem Credential Helper. Unter Windows macht das der Git Credential Manager: einmal git fetch ausführen und anmelden.
problem-auth-step-ssh = Für eine SSH-Adresse laden Sie Ihren Schlüssel in den SSH-Agenten und prüfen ihn mit ssh -T git@{ $host }.
problem-auth-step-access = Prüfen Sie, ob Ihr Konto das Repository auf dem Server noch öffnen kann.
problem-cert-title = Dem Serverzertifikat wird nicht vertraut
problem-cert-why = git vertraut dem Zertifikat des Servers nicht. Firmenserver nutzen oft ein Zertifikat der firmeneigenen Stelle, die git nicht kennt.
problem-cert-step-schannel = Lassen Sie git den Windows-Zertifikatspeicher nutzen, der die Firmenstelle kennt: git config --global http.sslBackend schannel
problem-cert-step-cainfo = Oder besorgen Sie das Zertifikat der Firmenstelle als .pem-Datei und führen Sie aus: git config --global http.sslCAInfo PFAD-ZUR-DATEI.pem
problem-cert-step-verify = Schalten Sie http.sslVerify nie aus: Dann könnte jeder im Netz Ihre Notizen lesen.
problem-network-title = { $host } ist nicht erreichbar
problem-network-why = git konnte keine Verbindung zu { $host } herstellen. Dieser Computer ist offline, das VPN ist aus oder der Server ist nicht erreichbar.
problem-network-step-ls = Im Terminal muss git ls-remote { $url } antworten.
problem-network-step-next = Die nächste geplante Synchronisierung versucht es erneut, oder klicken Sie auf Synchronisierung wiederholen.
problem-rejected-title = Der Server hat den Push abgelehnt
problem-protected-why = Der Branch { $branch } ist auf dem Server geschützt: Ihr Konto darf nicht dorthin pushen.
problem-protected-step-ask = Bitten Sie den Admin des Servers, Sie nach { $branch } pushen zu lassen oder den Schutz aufzuheben.
problem-protected-step-retry = Klicken Sie danach auf Synchronisierung wiederholen. Bis dahin bleiben Ihre Commits auf diesem Computer.
problem-newer-why = Der Server hat neuere Commits als dieser Computer: Ein anderer Computer hat zwischen Pull und Push gepusht.
problem-newer-step = Klicken Sie auf Synchronisierung wiederholen: Es holt zuerst die neuen Commits und pusht dann.
problem-identity-title = git kennt Ihren Namen und Ihre E-Mail nicht
problem-identity-why = git schreibt einen Namen und eine E-Mail in jeden Commit und hat keine für dieses Repository.
problem-identity-step-name = Im Terminal im Notizordner ausführen: git config user.name "Ihr Name"
problem-identity-step-email = Dann ausführen: git config user.email sie@example.com
problem-identity-step-save = Speichern Sie die Notiz erneut oder klicken Sie auf Synchronisierung wiederholen.
problem-lock-title = Ein anderes git-Programm nutzt das Repository
problem-lock-why = git hat die Sperrdatei { $file } gefunden. Sie existiert, während ein git-Befehl läuft, und bleibt zurück, wenn einer abgestürzt ist.
problem-lock-step-close = Schließen Sie andere Programme, die git im Notizordner nutzen: ein Terminal, einen Editor, TortoiseGit.
problem-lock-step-delete = Wenn keines läuft, löschen Sie { $file }.
problem-unknown-title = git { $cmd } ist fehlgeschlagen
problem-unknown-why = syspad kennt diesen git-Fehler nicht: { $error }. Die volle Ausgabe steht unter Ausgabe von git.
problem-unknown-step-read = Lesen Sie die git-Ausgabe unten; sie sagt oft, was zu tun ist.
problem-unknown-step-copy = Klicken Sie auf Details kopieren und fügen Sie den Text an, wenn Sie um Hilfe bitten.
problem-stash-why = Ihre nicht committeten Änderungen aus einer fehlgeschlagenen Synchronisierung liegen im git-Stash.
problem-stash-step = Sehen Sie diese Änderungen mit git stash show -p { $id } an und holen Sie sie mit git stash pop { $id } zurück, sobald die Synchronisierung geht.
problem-your-branch = Ihr Branch
problem-leftover-title = Ein unfertiger git { $busy } blockiert die Synchronisierung
problem-leftover-why = Der Notizordner steckt mitten in einem git { $busy }: Eine Synchronisierung oder ein git-Befehl hat vor dem Ende aufgehört. syspad synchronisiert erst, wenn er vorbei ist.
problem-leftover-on-branch = HEAD steht auf Branch { $branch }, daher hat der { $busy } dort nichts halb fertig gelassen.
problem-leftover-detached = HEAD ist losgelöst: Der { $busy } hat mittendrin aufgehört, und { $branch } zeigt noch auf den Anfang.
problem-leftover-changed = Diese Dateien haben nicht committete Änderungen: { $files }.
problem-leftover-autostash = Der { $busy } hält auch einen Autostash: Änderungen, die vor dem Start beiseitegelegt wurden.
problem-leftover-step-quit = Im Terminal im Notizordner ausführen: git { $busy } --quit. Das beendet den { $busy } und behält Ihre Dateien, Commits und einen etwaigen Autostash.
problem-leftover-step-compare = Vergleichen Sie, wo HEAD steht, mit Ihrem Branch: git log --oneline -5 und git log --oneline -5 { $branch }
problem-leftover-step-finish = Um den { $busy } abzuschließen: Korrigieren Sie die Dateien, die git status nennt, fügen Sie sie mit git add hinzu und führen Sie git { $busy } --continue aus.
problem-leftover-step-drop = Um ihn stattdessen zu verwerfen: git { $busy } --abort. Das setzt { $branch } zurück und setzt geänderte verfolgte Dateien zurück, sichern Sie sie also vorher.
problem-leftover-step-pop = Zeigt git stash list danach einen Autostash-Eintrag, holen Sie Ihre Änderungen mit git stash pop zurück.
problem-some-files = einige Dateien
problem-abort-title = git konnte den fehlgeschlagenen { $busy } nicht rückgängig machen
problem-abort-why = Der Pull ist fehlgeschlagen, und das git { $busy } --abort, das syspad danach ausführt, auch: git konnte { $files } nicht schreiben. Der { $busy } ist noch unfertig, die Synchronisierung bleibt blockiert.
problem-abort-step-close = Schließen Sie das Programm, das { $file } geöffnet hat, etwa Excel für eine .xlsx-Datei. Windows lässt git keine geöffnete Datei ändern.
problem-abort-step-check = Prüfen Sie, dass kein Programm { $files } geöffnet hat und dass Sie schreiben dürfen.
problem-abort-step-quit = Im Terminal im Notizordner ausführen: git { $busy } --quit. Das behält Ihre Dateien, Commits und einen etwaigen Autostash.
problem-abort-step-abort = Im Terminal im Notizordner ausführen: git { $busy } --abort. Das setzt Ihren Branch auf den Stand vor der Synchronisierung; git stash list zeigt dann einen etwaigen Autostash.
problem-backup-step = Sichern Sie zuerst diese Dateien in einen Ordner außerhalb des Notizordners: { $files }

# Command palette and quick open.
palette-save = Speichern
palette-new-note = Neue Notiz
palette-retime = Zeitstempel ändern…
palette-export-html = Als HTML exportieren…
palette-close-tab = Tab schließen
palette-next-tab = Nächster Tab
palette-previous-tab = Vorheriger Tab
palette-open-notes = Liste der offenen Notizen
palette-preview = Vorschau
palette-find = In dieser Notiz suchen
palette-replace = In dieser Notiz ersetzen
palette-search = Notizen durchsuchen
palette-project = Zum Projektfeld
palette-goto-line = Gehe zu Zeile
palette-run = Befehl ausführen…
palette-metadata = Metadaten der Notiz
palette-outline = Gliederung (Inhaltsverzeichnis)
palette-copy = Kopieren
palette-paste = Einfügen
palette-paste-code = Als Codeblock einfügen
palette-timestamp = Zeitstempel einfügen
palette-timeline = Zeitleistenzeile einfügen
palette-redact = Geheimnisse schwärzen
palette-link = Auf Notiz verlinken…
palette-select-all = Alles auswählen
palette-lines = Zeilen: { $name }
palette-back-up = Sichern…
palette-restore = Wiederherstellen…
palette-folder = Notizordner…
palette-import = Dateien importieren…
palette-file-types = Dateitypen registrieren oder abmelden
palette-sync = Mit git synchronisieren…
palette-settings = Einstellungen…
palette-help = Hilfe…
palette-about = Über syspad…
palette-rescan = Notizordner neu einlesen
palette-quick-open = Notiz schnell öffnen
palette-view = Ansicht: { $name }
palette-format = Format: { $name }
palette-repository = Repository: { $name }
palette-move = In Repository verschieben: { $name }
palette-title = Befehlspalette
palette-hint = Tippen Sie ein paar Buchstaben einer Aktion
palette-empty = Keine passende Aktion
palette-quick-title = Schnell öffnen
palette-link-title = Auf Notiz verlinken
palette-note-hint = Tippen Sie ein paar Buchstaben eines Titels oder Projekts
palette-no-note = Keine passende Notiz

# Month and day names, period labels.
month-1 = Januar
month-2 = Februar
month-3 = März
month-4 = April
month-5 = Mai
month-6 = Juni
month-7 = Juli
month-8 = August
month-9 = September
month-10 = Oktober
month-11 = November
month-12 = Dezember
month-short-1 = Jan.
month-short-2 = Feb.
month-short-3 = März
month-short-4 = Apr.
month-short-5 = Mai
month-short-6 = Juni
month-short-7 = Juli
month-short-8 = Aug.
month-short-9 = Sept.
month-short-10 = Okt.
month-short-11 = Nov.
month-short-12 = Dez.
weekday-1 = Montag
weekday-2 = Dienstag
weekday-3 = Mittwoch
weekday-4 = Donnerstag
weekday-5 = Freitag
weekday-6 = Samstag
weekday-7 = Sonntag
weekday-short-1 = Mo.
weekday-short-2 = Di.
weekday-short-3 = Mi.
weekday-short-4 = Do.
weekday-short-5 = Fr.
weekday-short-6 = Sa.
weekday-short-7 = So.
weekday-min-1 = Mo
weekday-min-2 = Di
weekday-min-3 = Mi
weekday-min-4 = Do
weekday-min-5 = Fr
weekday-min-6 = Sa
weekday-min-7 = So
date-month-year = { $month } { $year }
date-short = { $day }. { $month }
date-short-year = { $day }. { $month } { $year }
date-long = { $weekday }, { $day }. { $month } { $year }
period-week-label = Woche { $week }, { $year } ({ $from } bis { $to })
period-week-plain = Woche { $week }, { $year }

# Import messages and the last texts of the window. The command line gets the English ones.
import-cant-save = kann nicht in { $dir } speichern: { $error }
import-bad-utf8 = kein gültiges UTF-8, fehlerhafte Bytes ersetzt
import-secrets-hidden = { $n ->
    [one] 1 Geheimnis verborgen
   *[other] { $n } Geheimnisse verborgen
}
import-check-note = { $hidden }, prüfen Sie die Notiz
import-cant-read = nicht lesbar: { $error }
import-not-found = Datei nicht gefunden
import-too-big = größer als 5 MB, nicht importiert
import-folder = ist ein Ordner, nicht importiert
import-binary = Binärdatei, nicht importiert
help-title = syspad-Hilfe
help-about = Über syspad
save-first = Speichern Sie zuerst die Notiz
filter-zip = ZIP-Datei
filter-web = Webseite
filter-md = Markdown-Datei
filter-mdz = MDZip-Datei
meta-start-change = Änderung starten
meta-start-change-hover = Startet einen Änderungseintrag, der dieses Verfahren ausführt
palette-start-change = Änderung aus diesem Verfahren starten
meta-change-started = Änderungseintrag gestartet. Speichern, um ihn zu behalten.

# Mermaid diagrams in the preview
preview-diagram = Diagramm
preview-diagram-error = Dieses Diagramm kann nicht gezeichnet werden: { $reason }

run-terminal = Im Terminal ausführen
run-terminal-hover = Im Terminalfenster ausführen, für Befehle, die ein Passwort oder einen Bildschirm brauchen. Die Ausgabe bleibt dort.
templates-not-found = Keine Vorlage namens { $name }
outside-file = Externe Datei
outside-not-a-file = das ist keine normale Datei
outside-too-big = sie ist größer als 5 MB
outside-not-text = sie enthält keinen UTF-8-Text
outside-no-pictures = Bilder lassen sich nur in Notizen einfügen

status-saved = Gespeichert
status-unsaved = Nicht gespeichert
status-note-time = Zeit der Notiz: { $time }
day-today = Heute
day-yesterday = Gestern
day-other = { $weekday }, { $date }
tasks-late = { $n ->
    [one] 1 Tag überfällig
   *[other] { $n } Tage überfällig
}
tasks-due-in = { $n ->
    [one] Morgen fällig
   *[other] Fällig in { $n } Tagen
}
ticket-priority = Priorität { $value }
ticket-steps = { $n ->
    [one] { $done } von 1 Schritt erledigt
   *[other] { $done } von { $n } Schritten erledigt
}
editor-fold = { $n ->
    [one] 1 Zeile Metadaten
   *[other] { $n } Zeilen Metadaten
}
editor-fold-hover = Metadatenblock im Editor ein- oder ausblenden
empty-folder = Dieser Ordner enthält noch keine Notizen.
empty-new = Notiz schreiben
empty-other = Anderen Ordner wählen…

menu-ai = KI und Agenten…
menu-ai-hover = Welche Projekte eine KI lesen darf und wie du einen Agenten verbindest
ai-title = KI und Agenten
ai-about = Eine KI liest nichts, bis du hier ein Projekt für sie öffnest. Bekannte Geheimnisse werden immer verborgen. Diese Auswahl bleibt auf diesem Computer und wird nicht synchronisiert.
ai-projects = Projekte
ai-default = Projekte ohne Auswahl
ai-default-hover = Gilt auch für neue Projekte
ai-closed = Geschlossen
ai-local = KI auf diesem Computer
ai-remote = Auch Online-KI
ai-as-above = Wie oben ({ $level })
ai-notes = { $n ->
    [one] { $n } Notiz
   *[other] { $n } Notizen
}
ai-connect = Agenten verbinden
ai-connect-about = Ein Agent kann die Notizen offener Projekte durchsuchen und lesen. Er kann sie nicht ändern. Kopiere den Befehl und führe ihn einmal in einem Terminal aus.
ai-connect-local = Die KI des Agenten läuft auf diesem Computer
ai-connect-local-hover = Dann liest er auch Projekte, die nur für eine KI auf diesem Computer offen sind
ai-connect-other = einen anderen Agenten (JSON)
ai-copy-for = Für { $name } kopieren
ai-copied-command = Kopiert. Führe den Befehl in einem Terminal aus und starte den Agenten neu.
ai-copied-json = Kopiert. Füge es in die MCP-Einstellungen des Agenten ein.
ai-guide = AGENTS.md schreiben
ai-guide-hover = Eine Datei im Notizordner, die Agenten die Notizen erklärt
ai-guide-done = AGENTS.md ist im Notizordner
ai-guide-yours = Im Notizordner liegt eine eigene AGENTS.md von dir. Sie wurde nicht geändert.
ai-cant-save = Speichern nicht möglich: { $error }
ai-limits = Ein Agent, der auf diesem Computer Dateien lesen oder Befehle ausführen darf, kann Notizen auch ohne Syspad lesen. Diese Auswahl verhindert das nicht.
ai-log-empty = Noch nichts.
preview-similar = Ähnliche Störungen
tasks-care = Braucht Aufmerksamkeit
tasks-care-drafts = Alte Entwürfe
tasks-care-draft = { $n ->
    [one] Entwurf seit { $n } Tag
   *[other] Entwurf seit { $n } Tagen
}
tasks-care-records = Lange offen
tasks-care-record = { $n ->
    [one] Offen seit { $n } Tag
   *[other] Offen seit { $n } Tagen
}
tasks-care-copies = Fast gleiche Notizen
tasks-care-copy = Fast gleich wie: { $title }

note-agent = An KI senden…
agent-title = An KI senden
agent-to = An:
agent-yours = deinen Coding-Agenten
agent-open = { $name } öffnen
agent-open-hover = Der Agent öffnet sich mit diesem Text in einem eigenen Fenster, und du machst dort weiter
agent-here-hover = Die Antwort erscheint neben der Notiz
agent-stays = Diese KI läuft auf diesem Computer. Der Text bleibt hier.
agent-leaves = Dieser Text verlässt deinen Computer und geht an einen Online-Dienst.
agent-closed = Weggelassen, weil diese Projekte für diese KI geschlossen sind: { $projects }
agent-hint = Was soll die KI tun? Zum Beispiel: Finde die Ursache dieses Fehlers
agent-exact = Genau dieser Text wird gesendet. Farbige Teile sind verborgen. Markiere weiteren Text, um ihn zu verbergen.
agent-hide = Auswahl verbergen
agent-hide-hover = Verbirgt den markierten Text überall in der Sendung. Deine Notizen ändern sich nicht.
agent-unhide = Wieder zeigen
agent-count = Verborgen: { $secrets } Geheimnisse, { $names } Namen. { $size } Zeichen.
agent-too-long = Der Text ist zu lang. Sende weniger Notizen.
agent-names-failed = Namen können nicht ersetzt werden, daher kann nichts gesendet werden: { $error }
agent-send = Senden
agent-sent = { $n ->
    [one] { $n } Notiz an den Agenten gesendet
   *[other] { $n } Notizen an den Agenten gesendet
}
agent-no-terminal = Es wurde kein Terminal gefunden, um den Agenten zu öffnen
agent-asking = Warten auf die Antwort, { $secs } s
agent-stop = Stopp
agent-answer = Antwort, wieder mit den echten Namen. Eine KI kann sich irren: Prüfen Sie sie, bevor Sie sie verwenden.
agent-cut = Die Antwort war zu lang und endet vorzeitig.
agent-copy = Kopieren
agent-again = Neu fragen
ai-log = Was KI gelesen hat
ai-yours = Deine KI
ai-yours-about = Die KI, die syspad fragt, wenn du An KI senden drückst. Nichts wird gesendet, bevor du den Text siehst.
ai-ask = Fragen
ai-service-off = Keine KI
ai-service-command = Anderes Programm
ai-service-key = { $name }, mit API-Schlüssel
ai-service-openai = OpenAI oder kompatibel, mit API-Schlüssel
ai-service-local = Modell auf diesem Computer (Ollama, llama.cpp)
ai-command = Befehl
ai-command-hint = Liest die Frage von der Eingabe und gibt die Antwort aus
ai-address = Adresse
ai-key = API-Schlüssel
ai-key-hint = Schlüssel einfügen, um ihn zu speichern
ai-key-hint-local = Nur wenn dein Server einen verlangt
ai-key-keep = Schlüssel speichern
ai-key-keep-hover = Der Schlüssel kommt in den Passwortspeicher des Systems, nie in eine Datei
ai-key-forget = Schlüssel entfernen
ai-key-stored = Der Schlüssel ist im Passwortspeicher.
ai-key-session = Hier gibt es keinen Passwortspeicher. Der Schlüssel bleibt, bis syspad geschlossen wird.
ai-key-forgotten = Der Schlüssel wurde entfernt.
ai-key-failed = Der Passwortspeicher hat den Schlüssel nicht entfernt.
ai-model = Modell
ai-model-hint = Name des Modells
ai-model-hint-program = Leer für das übliche
ai-models = Modelle auflisten
ai-models-hover = Fragt den Dienst nach seinen Modellen. Es wird keine Notiz gesendet.
ai-models-pick = Modell wählen
ai-models-found = { $n ->
    [one] { $n } Modell gefunden
   *[other] { $n } Modelle gefunden
}
ai-needs = Sie bekommt Notizen aus Projekten mit: { $level }
ai-names = Namen vor dem Senden ersetzen
ai-names-hover = Hosts, Adressen und deine eigenen Wörter werden zu HOST-1 oder NAME-1 und in der Antwort zurückverwandelt
ai-words = Deine eigenen Wörter, etwa Kunden, eines pro Zeile
ai-words-hint = Acme
ai-problem-off = Wähle eine KI unter KI und Agenten.
ai-problem-command = Gib den Befehl ein, der laufen soll.
ai-problem-model = Wähle ein Modell.
ai-problem-address = Die Adresse ist ungültig. Sie sieht so aus: https://host/v1.
ai-problem-http = Diese Adresse braucht https, sonst könnte der Text unterwegs gelesen werden.
ai-problem-program = Das Programm { $name } ist nicht installiert.
ai-problem-no-key = Es gibt keinen API-Schlüssel. Speichere einen unter KI und Agenten.
ai-problem-key = Der Dienst hat den Schlüssel nicht angenommen: { $error }
ai-problem-service = Der Dienst antwortete mit Fehler { $status }: { $error }
ai-problem-refused = Die KI wollte darauf nicht antworten.
ai-problem-empty = Die KI gab keine Antwort.
ai-problem-time = Die KI brauchte zu lange.
ai-problem-stopped = Gestoppt
ai-problem-failed = Es hat nicht geklappt: { $error }
proposals-title = Vorschläge
proposals-count-hover = Eine KI möchte etwas schreiben. Hier ansehen
proposals-count = { $n ->
    [one] { $n } Vorschlag
   *[other] { $n } Vorschläge
}
proposals-none = Kein Vorschlag wartet.
proposal-previous = Zurück
proposal-next = Weiter
proposal-of = { $at } von { $count }
proposal-new = Neue Notiz in { $project }
proposal-edit = Änderung an { $note }
proposal-from = Von { $agent }, { $when }
proposal-gap = { $n ->
    [one] { $n } Zeile ohne Änderung
   *[other] { $n } Zeilen ohne Änderung
}
proposal-more = { $n ->
    [one] { $n } weitere Zeile wird nicht gezeigt
   *[other] { $n } weitere Zeilen werden nicht gezeigt
}
proposal-check = Eine KI kann sich irren: Prüfen Sie den Vorschlag, bevor Sie ihn annehmen.
proposal-accept = Annehmen
proposal-discard = Verwerfen
proposal-moved = Die Notiz wurde seitdem geändert, und der Vorschlag passt nicht mehr. Verwerfen Sie ihn und fragen Sie die KI erneut.
proposal-secret = Diese Änderung würde ein Geheimnis berühren und ist daher nicht möglich.
proposal-nothing = Das steht schon in der Notiz.
proposal-unsaved = Die Notiz hat ungespeicherten Text. Speichern Sie sie zuerst.
proposal-changed = Die Notiz wurde gerade geändert. Sehen Sie sich die Unterschiede noch einmal an.
proposal-failed = Es hat nicht geklappt: { $error }
ask-what = Was
ask-task-ask = Zur Notiz fragen
ask-task-explain = Auswahl erklären
ask-task-review = Änderung prüfen
ask-task-metadata = Metadaten vorschlagen
ask-task-incident = Störung aus Text schreiben
ask-task-change = Änderung aus Text schreiben
ask-task-procedure = Anleitung aus der Störung schreiben
ask-task-handover = Übergabebericht schreiben
ask-first-explain = Erkläre diesen Text.
ask-first-review = Prüfe diese Änderung, bevor sie gemacht wird.
ask-first-metadata = Schlage Metadaten für diese Notiz vor.
ask-first-incident = Schreibe eine Störung aus diesem Text.
ask-first-change = Schreibe eine Änderung aus diesem Text.
ask-first-procedure = Schreibe eine Anleitung aus dieser Störung.
ask-first-handover = Schreibe einen Übergabebericht aus diesen Notizen.
ask-paste = Text dafür
ask-paste-hint = Protokolle, einen Chat oder eine E-Mail hier einfügen
ask-project = Projekt der Notiz
ask-days = Tage zurück
ask-only = Projekt
ask-all = Alle Projekte
ask-nothing = Es gibt keinen Text zum Senden.
ask-needs-ai = Das braucht eine KI, die in syspad antwortet. Wählen Sie eine unter KI und Agenten.
ask-saved = Meine Anfragen
ask-save = Anfrage speichern…
ask-save-hover = Behält diese Anfrage unter einem Namen. Sie wird mit den Notizen synchronisiert
ask-remove = Anfrage entfernen
ask-save-cancel = Nicht speichern
ask-bar = KI fragen
ask-bar-hover = Zu dieser Notiz fragen oder eine KI einen Entwurf schreiben lassen
answer-close = Schließen
answer-insert = In die Notiz einfügen
answer-insert-hover = Am Cursor oder am Ende. Speichern müssen Sie selbst
answer-now = Die Notiz hat: { $value }
answer-new = Bisher nicht verwendet: { $values }
answer-apply = Übernehmen
answer-apply-hover = Setzt die angehakten Werte in die Metadaten. Speichern müssen Sie selbst
answer-applied = Die Metadaten wurden geändert. Prüfen Sie sie und speichern Sie die Notiz.
answer-other-note = Das gehört zu einer anderen Notiz. Öffnen Sie diese, um es zu übernehmen.
answer-no-metadata = Die Notiz hat noch keine Metadaten. Fügen Sie sie zuerst hinzu.
answer-no-suggestions = Die KI hat nichts Passendes vorgeschlagen. Das ist ihre Antwort:
proposal-problems = Noch zu berichtigen:
palette-ask = KI: { $name }
ask-choose = (wählen)
meaning-damaged = Die heruntergeladene Datei ist beschädigt. Versuchen Sie es noch einmal.
meaning-title = Suche nach Bedeutung
meaning-about = Findet Notizen nach dem, was sie sagen, nicht nur nach Wörtern: „kein Platz mehr“ findet „Festplatte voll“ und manchmal auch Notizen in einer anderen Sprache. Sie läuft auf diesem Computer, und kein Text verlässt ihn.
meaning-needs = Sie braucht ein Sprachmodell von huggingface.co: einmal { $size } MB.
meaning-download = Herunterladen
meaning-arrived = { $now } von { $all } MB
meaning-use = Suche nach Bedeutung verwenden
meaning-reading = Notizen werden gelesen: { $part } %
meaning-remove = Modell entfernen
meaning-remove-hover = Löscht das Modell und was es zu Ihren Notizen vermerkt hat. Die Notizen bleiben
meaning-failed = Die Suche nach Bedeutung geht nicht: { $error }
meaning-closest = Ähnlichste Bedeutung zuerst
meaning-closest-hover = Die Notizen, die Ihrer Suche am nächsten sind, höchstens 20. Eine ist immer die nächste, auch wenn keine passt
meaning-on = Nach Bedeutung suchen
meaning-off = Nach Wörtern suchen

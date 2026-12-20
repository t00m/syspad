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
preview-undone = Als nicht erledigt markieren
preview-done = Als erledigt markieren
preview-copy = Kopieren
preview-copy-block = Diesen Codeblock kopieren
preview-copy-commands = Die Befehle kopieren, ohne Prompts und Ausgabe

# Metadata panel.
meta-title = Metadaten der Notiz
meta-none = Diese Notiz hat keine Metadaten.
meta-preview-off = Schalten Sie die Vorschau aus, um sie hinzuzufügen.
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
meta-hint-summary = Ein Satz: wozu die Notiz dient.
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
check-date = Date { $value } ist nicht YYYY-MM-DD, YYYY-MM-DD HH:MM oder YYYY-MM-DD HH:MM:SS
check-summary-line = Die Summary passt in eine Zeile
fix-join = Zu einer Zeile verbinden
check-summary-period = Beenden Sie die Summary mit einem Punkt
fix-period = Punkt hinzufügen
check-summary-words = Die Summary hat { $n } Wörter. Ziel sind 10 bis 25
check-summary-title = Die Summary wiederholt den Titel. Sagen Sie, wozu die Notiz dient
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

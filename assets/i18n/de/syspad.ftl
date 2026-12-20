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

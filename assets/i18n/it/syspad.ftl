# Settings dialog.
settings-title = Impostazioni
settings-language = Lingua
settings-language-system = Predefinita di sistema
settings-this-computer = Questo computer
settings-this-folder = Questa cartella di note
settings-saved-in = Salvato in { $path }
settings-text-size = Dimensione del testo
settings-points-unit = pt
settings-font = Carattere
settings-default-font = Carattere predefinito
settings-theme = Tema
settings-theme-system = Sistema
settings-theme-system-hover = Chiaro o scuro, come il sistema
settings-theme-light = Chiaro
settings-theme-dark = Scuro
settings-toc = Indice
settings-toc-check = Mostra i titoli della nota a destra
settings-line-numbers = Numeri di riga
settings-line-numbers-check = Numera le righe a sinistra dell'editor
settings-sync = Sincronizzazione
settings-sync-on = Attiva
settings-sync-off = Disattiva
settings-sync-button = Sincronizza con git…
settings-sync-button-hover = Configura, attiva o disattiva la sincronizzazione
settings-sync-every = Sincronizza ogni
settings-minutes-unit = min
settings-sync-every-hover = Minuti tra due sincronizzazioni (da 1 a 1440)
settings-git-timeout = Timeout di git
settings-seconds-unit = s
settings-git-timeout-hover = Secondi che un comando git può durare prima che syspad lo fermi (da 10 a 600)
settings-close = Chiudi
settings-restore = Ripristina predefiniti
settings-restore-hover = Tutto tranne attivare o disattivare la sincronizzazione

# The ☰ menu.
menu-name = Menu
menu-hover = Backup, ripristino, cartella di note, importazione, sincronizzazione git, impostazioni e guida
menu-backup = Backup…
menu-restore = Ripristina…
menu-folder = Cartella di note…
menu-import = Importa file…
menu-register = Registra i tipi di file
menu-unregister = Annulla la registrazione dei tipi di file
menu-sync = Sincronizza con git…
menu-sync-hover = Configura la sincronizzazione git della cartella di note, sincronizza ora o disattivala
menu-settings = Impostazioni…
menu-settings-hover = L'aspetto di syspad su questo computer e la sincronizzazione git di questa cartella di note
menu-help = Guida…
menu-help-hover = Come lavorare con syspad (F1)
menu-about = Informazioni su syspad…

# Status bar.
status-lines = { $n ->
    [one] { $n } riga
   *[other] { $n } righe
}

# Editor: top bar, menus, go to line, outline, preview menu, project field.
editor-save = Salva
editor-save-hover = Salva (Ctrl+S)
editor-preview = Anteprima
editor-preview-hover = Anteprima (Ctrl+P)
editor-find = Trova
editor-find-hover = Trova in questa nota (Ctrl+G)
editor-run = Esegui
editor-run-hover = Esegui un comando e inserisci il suo output (Ctrl+R)
editor-text-hover = Dimensione del testo, tema e carattere
editor-outline = Struttura
editor-outline-hover = Struttura: titoli della nota
editor-metadata = Metadati
editor-metadata-hover = Metadati (Ctrl+M)
editor-hint = Scrivi o incolla qui
editor-copy = Copia
editor-paste = Incolla
editor-paste-code = Incolla come blocco di codice
editor-paste-code-hover = Incolla in un blocco di codice, senza i colori del terminale (Ctrl+Shift+V)
editor-lines = Righe
editor-timestamp = Inserisci data e ora
editor-timeline = Inserisci riga di cronologia
editor-timeline-hover = Una riga `- HH:MM ` (Ctrl+T)
editor-run-command = Esegui comando…
editor-link = Collegamento a una nota…
editor-link-hover = Inserisci un collegamento a un'altra nota
editor-redact = Oscura i segreti
editor-redact-hover = Nascondi password, token e chiavi private in questa nota
editor-select-all = Seleziona tutto
editor-lines-hint = Sulle righe selezionate, o su tutta la nota se non è selezionato nulla
editor-sort = Ordina
editor-unique = Rimuovi duplicati
editor-reverse = Inverti
editor-trim = Rimuovi spazi finali
editor-duplicate = Duplica
editor-delete = Elimina
editor-move-up = Sposta su
editor-move-down = Sposta giù
editor-no-secrets = Nessun segreto trovato
editor-redacted = { $n ->
    [one] 1 segreto nascosto. Controlla la nota, poi salvala con Ctrl+S
   *[other] { $n } segreti nascosti. Controlla la nota, poi salvala con Ctrl+S
}
editor-nothing-to-paste = Niente da incollare
editor-goto = Vai alla riga
editor-goto-hint = riga o riga:colonna
editor-goto-error = Riga da 1 a { $last }
editor-no-headings = Nessun titolo
editor-empty-heading = (vuoto)
editor-copy-selection = Copia selezione
editor-copy-note = Copia nota
editor-project = Progetto
editor-project-hover = Progetto di questa nota. Vuoto: sconosciuto
editor-smaller = Testo più piccolo
editor-larger = Testo più grande

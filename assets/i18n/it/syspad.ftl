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
editor-empty-heading = (vuoto)
editor-copy-selection = Copia selezione
editor-copy-note = Copia nota
editor-project = Progetto
editor-project-hover = Progetto di questa nota. Vuoto: sconosciuto
editor-smaller = Testo più piccolo
editor-larger = Testo più grande

# Tabs, status bar, status messages, find bar, Run a command, drafts, Formatting toolbar, Table.
tabs-new-note = Nuova nota
tabs-not-saved-yet = Non ancora salvata
tabs-not-saved = { $name }, non salvata
tabs-new-hover = Nuova nota (Ctrl+N)
tabs-close = Chiudi scheda
tabs-close-all = Chiudi tutte le schede
tabs-close-left = Chiudi le schede a sinistra
tabs-close-right = Chiudi le schede a destra
switcher-button = { $n } note aperte
copied-text = Copiato: { $text }
cant-read = Impossibile leggere { $path }: { $error }
note-gone = { $path } non esiste più. Ctrl+S lo scrive di nuovo
cant-open = Impossibile aprire { $path }: { $error }
status-unclassified = Nota non ancora classificata
status-words = { $n ->
    [one] 1 parola
   *[other] { $n } parole
}
status-characters = { $n ->
    [one] 1 carattere
   *[other] { $n } caratteri
}
status-position = Rg { $line }, Col { $column }
status-done = { $done }/{ $total } fatte
status-done-hover = Caselle spuntate dell'elenco attività
notes-count = { $n ->
    [one] 1 nota
   *[other] { $n } note
}
repos-secret-address = L'indirizzo remoto di { $name } contiene un nome utente o una password, quindi non viene conservato
repos-cant-save = Impossibile salvare l'elenco dei repository in { $path }: { $error }
folder-now = Cartella di note: { $path }
folder-not-remembered = Uso { $path }, ma non posso ricordarlo: { $error }
folder-shared = Cartella di note: { $path }. Anche un'altra finestra di syspad la mostra
folder-missing = { $path } non esiste ancora. Il primo salvataggio lo crea
cant-write = Impossibile scrivere { $path }: { $error }
settings-cant-save = Impossibile salvare le impostazioni in { $path }: { $error }
font-not-found = Carattere { $name } non trovato
font-not-found-default = Carattere { $name } non trovato, uso quello predefinito
texts-cant-load = Impossibile caricare i testi in { $language }: { $error }
save-empty = Niente da salvare: la nota è vuota
save-changed = Il file è stato modificato da un altro programma
save-cant = Impossibile salvare in { $path }: { $error }
saved = { $name } salvato
saved-no-bookmarks = Salvato, ma impossibile aggiornare i segnalibri: { $error }
saved-not-removed = Salvato, ma impossibile rimuovere { $path }
duplicate-cant = Impossibile duplicare { $name }: { $error }
duplicated = Duplicata come { $name }
bookmarks-cant-save = Impossibile salvare i segnalibri: { $error }
bookmarks-cant-update = Impossibile aggiornare i segnalibri: { $error }
note-not-found = Nota non trovata: { $name }
trash-cant = Impossibile spostare { $name } nel cestino: { $error }
trashed = { $name } spostata nel cestino
trashed-many = { $n ->
    [one] 1 nota spostata nel cestino
   *[other] { $n } note spostate nel cestino
}
find-replaced-last = Sostituita l'ultima occorrenza
find-nothing-to-replace = Nessuna occorrenza da sostituire
find-replaced = { $n ->
    [one] 1 occorrenza sostituita
   *[other] { $n } occorrenze sostituite
}
find-hint = Trova in questa nota
find-none = Nessuna occorrenza
find-invalid = Modello non valido
find-regex-on = Trova con un'espressione regolare
find-regex-off = Trova testo semplice
find-position = { $at } di { $n }
find-count = { $n ->
    [one] 1 occorrenza
   *[other] { $n } occorrenze
}
find-previous = Occorrenza precedente (Shift+F3)
find-next = Occorrenza successiva (F3)
find-close-hover = Chiudi la barra di ricerca (Esc)
find-hide-replace = Nascondi la riga di sostituzione
find-replace-hover = Sostituisci le occorrenze (Ctrl+H)
find-replace-toggle = Sostituisci…
find-with = Sostituisci con
find-replace = Sostituisci
find-replace-one-hover = Sostituisci questa occorrenza e vai alla successiva (Invio)
find-replace-all = Sostituisci tutto
find-replace-all-hover = Sostituisci tutte le occorrenze in questa nota
close = Chiudi
cancel = Annulla
run-cant = Impossibile eseguire { $shell }: { $error }
run-title = Esegui un comando
run-about = Viene eseguito in { $shell }, senza input e senza terminale. I comandi che chiedono una password o hanno bisogno di un terminale, come top, qui non funzionano.
run-about-home = Viene eseguito in { $shell } in { $home }, senza input e senza terminale. I comandi che chiedono una password o hanno bisogno di un terminale, come top, qui non funzionano.
run-hint = Comando, ad esempio df -h
run-stop = Ferma
run-run = Esegui
run-running = In esecuzione, { $secs } s
run-ended = Terminato dopo { $secs } s, { $ending }
run-ending-stopped = fermato
run-ending-code = codice di uscita { $code }
run-ending-signal = terminato da un segnale
run-insert = Inserisci nella nota
run-insert-hover = Inserisci il comando, il codice di uscita e l'output al cursore
run-hide-secrets = Nascondi i segreti
run-stop-close = Ferma e chiudi
drafts-title = Trovato testo non salvato
drafts-about = syspad si è chiuso prima di salvare questo testo. Ripristina ne apre uno come nota non salvata.
drafts-restore = Ripristina
drafts-discard = Scarta
drafts-discard-all = Scarta tutto
drafts-later = Più tardi
drafts-later-hover = Conservali per il prossimo avvio
format-bold = Grassetto
format-italic = Corsivo
format-strike = Barrato
format-code = Codice in linea
format-heading = Titolo
format-normal = Testo normale
format-heading-n = Titolo { $n }
format-bullet = Elenco puntato
format-numbered = Elenco numerato
format-task = Elenco attività
format-quote = Citazione
format-code-block = Blocco di codice
format-plain = Senza linguaggio
format-code-block-plain = Blocco di codice senza linguaggio
format-code-block-lang = Blocco di codice { $lang }
format-table = Tabella
format-table-dots = Tabella…
format-link = Collegamento
format-rule = Linea orizzontale
format-admonition = Riquadro
format-admonition-kind = Riquadro { $kind }
format-horizontal = Orizzontale
format-horizontal-hover = Intestazioni nella prima riga
format-vertical = Verticale
format-vertical-hover = Intestazioni nella prima colonna
format-columns = Colonne
format-rows = Righe
format-range = { $name }: da 1 a { $max }
format-insert = Inserisci

# Notes list, sidebar, views, note menu, Tasks, repositories, moving notes.
sidebar-selected = { $n ->
    [one] 1 selezionata
   *[other] { $n } selezionate
}
sidebar-clear = Deseleziona
sidebar-search = Cerca note
sidebar-project = Progetto:
sidebar-all = Tutti
sidebar-period = Periodo:
sidebar-older = { $n ->
    [one] 1 nota precedente ·
   *[other] { $n } note precedenti ·
}
sidebar-show-all = Mostra tutte
sidebar-expand = Espandi tutto
sidebar-collapse = Comprimi tutto
sidebar-as-list = Mostra come elenco
sidebar-as-tree = Mostra come albero
sidebar-metadata = Metadati:
sidebar-metadata-hover = Mostra le note i cui metadati hanno questo valore. I filtri si sommano.
sidebar-is = è
sidebar-filter-remove = Rimuovi questo filtro
sidebar-filter-clear = Rimuovi tutti i filtri
sidebar-no-notes = Nessuna nota
period-recent = Recenti
period-year = Anno
period-month = Mese
period-week = Settimana
period-day = Giorno
view-name = Vista
view-notes = Note
view-bookmarks = Segnalibri
view-templates = Modelli
view-attachments = Allegati
view-images = Immagini
view-tasks = Attività
view-searches = Ricerche salvate
searches-save = Salva ricerca
searches-save-hover = Salva questa ricerca, il progetto, il periodo e i filtri dei metadati con un nome
searches-name = Nome:
searches-name-hint = Modifiche RHEL aperte
searches-save-button = Salva
searches-saved = Ricerca "{ $name }" salvata
searches-cant-save = Impossibile salvare le ricerche: { $error }
searches-project = progetto { $project }
searches-none = Ancora nessuna ricerca salvata. Nella vista Note, restringi l'elenco e fai clic su Salva ricerca.
searches-remove = Rimuovi questa ricerca salvata
repos-add = Aggiungi cartella…
repos-add-hover = Scegli una cartella di note e aggiungila all'elenco
repos-manage = Gestisci repository…
repos-manage-hover = Rinomina, ordina o rimuovi repository
repos-picker = Repository
repos-picker-hover = Repository di note (Ctrl+Shift+O)
repos-title = Repository
repos-saved-in = Salvato in { $path }. Rimuovere un repository dall'elenco non ne elimina mai i file.
repos-name-of = Nome di { $path }
repos-open = Apri cartella
repos-missing = La cartella non esiste
repos-remove = Rimuovi
repos-remove-hover = Toglilo dall'elenco. I suoi file restano
repos-in-use = La cartella in uso resta nell'elenco
repos-bad-name = Un nome non può essere vuoto né contenere |
note-show = Mostra in Note
note-open = Apri
note-edit = Modifica
note-duplicate = Duplica
note-retime = Cambia data e ora…
note-bookmark = Aggiungi segnalibro
note-unbookmark = Rimuovi segnalibro
note-copy-path = Copia percorso del file
note-copy-name = Copia nome del file
note-export = Esporta…
note-export-mdzip = Esporta come MDZip…
note-export-html = Esporta come HTML…
note-trash = Sposta nel cestino
note-move = Sposta in un repository
tasks-filter = Filtra attività
tasks-due = Scadenze
tasks-due-today = Scade oggi
tasks-due-on = Scade il { $day }
tasks-due-count = { $n ->
    [one] 1 registrazione in scadenza
   *[other] { $n } registrazioni in scadenza
}
tasks-due-count-hover = Registrazioni in scadenza oggi o scadute. Fai clic per mostrare la vista Attività.
tasks-records = Registrazioni aperte
tasks-records-tip = Qui compare ogni Change, Incident, Task o Meeting con Status New, Open, Draft o Planned.
tasks-boxes = Caselle aperte
tasks-boxes-tip = Qui compaiono le caselle `- [ ]` non spuntate di tutte le note.
tasks-open-box = Apri la nota a questa casella
transfer-no-bookmark = { $name } spostata in { $repo }, ma non è stato possibile spostare il segnalibro: { $error }
transfer-exists = { $path } esiste già in { $repo }
transfer-cant = Impossibile spostare { $name } in { $repo }: { $error }
transfer-moved = { $name } spostata in { $repo }
transfer-moved-many = { $n } note spostate in { $repo }
transfer-secret = { $done }, senza commit lì: contiene un segreto
transfer-not-committed = { $done }, senza commit lì: { $error }
sidebar-choose = (scegli)
repos-not-found = non trovata

# Dialogs: unsaved, conflict, trash, About, Change timestamp, links, templates, import.
unsaved-title = Modifiche non salvate
unsaved-text = Questa nota ha modifiche non salvate.
save = Salva
discard = Scarta
conflict-title = Il file è stato modificato fuori da syspad
conflict-text = { $name } non è la versione che hai aperto.
conflict-both = Tieni entrambi
conflict-both-hover = Salva il tuo testo come nuova nota
conflict-mine = Tieni il mio testo
conflict-mine-hover = Sovrascrivi il file
conflict-load = Carica il file
conflict-load-hover = Scarta le modifiche non salvate
trash-ask-one = Spostare { $name } nel cestino? Puoi ripristinarla da .trash nella cartella di note.
trash-ask-many = Spostare { $n } note nel cestino? Puoi ripristinarle da .trash nella cartella di note.
trash-and-more = e altre { $n }
trash-unsaved-one = Le modifiche non salvate di questa nota andranno perse.
trash-unsaved-many = Le modifiche non salvate della nota aperta andranno perse.
about-version = Versione { $version }
about-tagline = Un editor Markdown per amministratori di sistema.
about-text = Prendi note veloci: numeri, comandi, testi lunghi e codice. Ogni nota è un semplice file .md con il nome della sua data e ora e del progetto.
about-portable = Un unico file portabile per Windows e Linux. Niente da installare.
about-website = Sito web
about-downloads = Download
about-releases = Versioni
about-author = Autore
about-license = Licenza
retime-title = Cambia data e ora
retime-label = Data e ora:
retime-help = YYYY-MM-DD HH:MM:SS. Il file viene rinominato; il testo resta com'è.
retime-change = Cambia
retime-bad-form = Usa il formato YYYY-MM-DD HH:MM:SS
retime-cant = Impossibile cambiare data e ora di { $name }: { $error }
retime-renamed = { $old } rinominata in { $new }
retime-no-bookmarks = Data e ora cambiate, ma impossibile aggiornare i segnalibri: { $error }
sidebar-set-project = Imposta progetto…
sidebar-copy-paths = Copia percorsi dei file
set-project-title = Imposta il progetto di { $n } note
set-project-hint = Scrivi un progetto o scegline uno
set-project-help = Le note mantengono testo e data. I loro file prendono il nuovo progetto nel nome.
set-project-set = Imposta
set-project-done =
    { $n ->
        [one] 1 nota ha ora
       *[other] { $n } note hanno ora
    } il progetto { $project }
set-project-cant = Impossibile dare il nuovo progetto a { $name }: { $error }
links-updated = collegamenti aggiornati in { $notes }
links-skipped = collegamenti in { $notes } con testo non salvato non aggiornati
links-failed = impossibile aggiornare i collegamenti in { $error }
templates-cant-read = Impossibile leggere i modelli: { $error }
templates-cant-add = Impossibile aggiungere i modelli predefiniti: { $error }
templates-cant-open = Impossibile aprire il modello { $name }: { $error }
templates-save-first = Salva o annulla questo modello prima di chiudere syspad
templates-new = Nuovo modello
templates-none = Nessun modello. Un modello è il testo con cui inizia una nuova nota.
templates-click = Fai clic su un modello per iniziare una nuova nota.
templates-edit = Modifica modello
templates-trash-hover = Sposta il modello nel cestino
templates-name = Nome:
templates-hint = Testo con cui inizia una nuova nota
templates-fills = Una nuova nota compila { $names }
templates-save = Salva modello
templates-saved = Modello { $name } salvato
templates-name-taken = Esiste già un modello chiamato { $name }
templates-give-name = Dai un nome al modello
templates-empty = Il modello è vuoto
templates-changed-elsewhere = Un altro programma ha modificato questo modello. Annulla e riaprilo
templates-choose = Scegli un modello
templates-free = Stile libero
templates-trash-ask = Spostare il modello { $name } nel cestino? Puoi ripristinarlo da .trash nella cartella di note.
templates-trashed = Modello { $name } spostato nel cestino
templates-cant-trash = Impossibile spostare il modello { $name } nel cestino: { $error }
import-pick = Importa file
attach-pick = Aggiungi allegati
import-title = Importazione
file-types-title = Tipi di file
ok = OK

# Files dialog, Attachments and Images, preview buttons.
files-cant-back-up = Impossibile eseguire il backup: { $error }
files-backed-up = { $n ->
    [one] 1 file salvato in { $path }
   *[other] { $n } file salvati in { $path }
}
files-cant-export = Impossibile esportare: { $error }
files-exported = { $notes } esportate in { $path }
files-no-note = Non ci sono note da esportare
files-exported-html = { $path } esportato. Stampalo dal browser per ottenere un PDF
files-cant-restore = Impossibile ripristinare: { $error }
files-no-file-name = il percorso deve avere un nome di file
files-exists = { $path } esiste già
files-nothing-to-export = non ci sono note da esportare
files-nothing-to-back-up = non ci sono note da salvare
files-no-notes-in = nessuna nota trovata in { $path }
mdz-bad-path = L'archivio contiene un nome di file non sicuro: { $path }
mdz-duplicate-path = L'archivio contiene due file chiamati { $path }
mdz-path-conflict = L'archivio contiene { $path } come file e come cartella
mdz-not-zip = { $path } non è un archivio ZIP o è danneggiato: { $error }
mdz-encrypted = L'archivio contiene un file cifrato: { $path }
mdz-method = L'archivio comprime { $path } in un modo che syspad non sa leggere
mdz-too-many = L'archivio contiene più di { $max } file
mdz-too-large = L'archivio decompresso supera { $max } MB
mdz-too-tight = L'archivio comprime { $path } troppo per essere sicuro
mdz-too-big = { $path } nell'archivio supera { $max } byte
mdz-symlink = un collegamento simbolico, non seguito
mdz-bad-manifest = Il manifest.json dell'archivio non è valido: { $error }
mdz-version = L'archivio richiede MDZip { $version }, più recente di quanto syspad sappia leggere
mdz-mode = L'archivio ha una modalità che syspad non conosce: { $mode }
mdz-entry-point = Il punto di ingresso in manifest.json non è un nome di file
mdz-entry-point-invalid = Il manifest.json indica { $path } come pagina iniziale, ma non è un percorso valido di un file Markdown. Controlla le note prima di importarle
mdz-entry-point-missing = Il manifest.json indica { $path } come pagina iniziale, ma l'archivio non la contiene. Controlla le note prima di importarle
mdz-default-title = Note di syspad, dal { $from } al { $to }
mdz-default-title-day = Note di syspad, { $date }
mdz-index-intro = Note esportate da syspad il { $date }, dalla più recente.
mdz-readme-what = Questo file è un pacchetto MDZip: note in Markdown e i file che usano, in un unico archivio ZIP.
mdz-readme-start = Inizia da index.md: elenca tutte le note, dalla più recente, con un link a ciascuna.
mdz-readme-open-title = Come aprirlo
mdz-readme-open = È un file ZIP, quindi qualsiasi programma di decompressione lo apre. Poi apri i file .md con un editor o un visualizzatore Markdown. syspad lo importa con Importa file.
mdz-readme-agents = AGENTS.md spiega il formato e le convenzioni delle note, per agenti di IA e strumenti.
mdz-readme-more = Altre informazioni
mdz-readme-spec = Specifica MDZip
mdz-readme-site = Sito di MDZip
mdz-readme-syspad = syspad, l'editor che ha scritto questo file
mdz-report-same = { $name } è già nella cartella delle note, con lo stesso testo
mdz-report-too-big = { $path } supera { $max } MB e non viene importato
mdz-report-not-text = { $path } non è testo UTF-8 e non viene importato
mdz-report-skipped = { $path }: { $why }
mdz-report-document = L'archivio è un documento in più parti: ogni parte diventa una nota.
mdz-report-hidden = { $path } è un file nascosto e non viene importato
mdz-report-links-out = Link che puntano fuori dall'archivio e restano come sono: { $count }
mdz-import-title = Importa { $name }
mdz-project = Progetto
mdz-tab-notes = Note ({ $n })
mdz-tab-support = File di supporto ({ $n })
mdz-tab-resources = Risorse ({ $n })
mdz-tab-report = Rapporto ({ $n })
mdz-view = Mostra
mdz-hide = Nascondi
mdz-reused = già nella cartella delle note
mdz-nothing = Niente da segnalare.
mdz-support-hint = Questi file descrivono l'archivio. Spuntane uno per importarlo come nota, accanto alle altre.
mdz-import = Importa
mdz-imported = Importate { $notes } e { $files } da { $name }
mdz-from-file-name = mantiene il suo nome
mdz-from-front-matter = data dai metadati
mdz-from-manifest = data dal manifest
mdz-from-entry = data del file nell'archivio
mdz-from-now = data dell'importazione
mdz-from-notes = accanto alla nota più recente
files-restored = { $n ->
    [one] 1 file ripristinato
   *[other] { $n } file ripristinati
}
files-restored-both = , { $n } accanto a una versione diversa
files-restored-same = . { $n } già presenti
files-cant-use = Impossibile usare { $path }: { $error }
files-no-dialog = La finestra dei file di sistema non è disponibile. Scrivi il percorso
files-backup-title = Backup delle note
files-backup-text = Salva tutte le note, i modelli e i segnalibri in un file zip. Il cestino non è incluso.
files-backup-button = Esegui backup
files-restore-title = Ripristina note
files-restore-text = Aggiunge le note di un backup a questa cartella di note. Niente viene eliminato o sovrascritto: se una nota è diversa, restano entrambe le versioni.
files-restore-button = Ripristina
files-folder-title = Cartella di note
files-folder-text = syspad legge e salva le note qui, ora e nelle prossime sessioni. Le tue note non vengono spostate.
files-folder-button = Usa questa cartella
files-export-note-title = Esporta nota
files-export-note-text = Salva una copia della nota come file Markdown.
files-export-notes-title = Esporta note
files-export-notes-text = Salva una copia delle note selezionate in un file zip.
files-export-button = Esporta
files-html-title = Esporta come HTML
files-html-text = Salva la nota come una sola pagina web, con le immagini incluse. Un browser la mostra e la stampa come PDF.
files-mdzip-title = Esporta come MDZip
files-mdzip-text = Salva le note, con le immagini e gli allegati che collegano, in un file MDZip (.mdz) che altri programmi e strumenti di IA sanno leggere.
files-mdzip-name = Titolo
files-mdzip-exported = Esportate { $notes } e { $files } in { $path }
files-mdzip-links-out = Link a note che non sono nell'esportazione: { $n }.
files-mdzip-missing = Non trovati, lasciati fuori: { $names }.
files-mdzip-secrets = Segreti trovati: { $secrets }, in { $notes }. L'archivio può contenerli come [REDACTED].
files-mdzip-hide = Esporta con i segreti nascosti
files-mdzip-as-is = Esporta così com'è
mdz-files-count = { $n ->
    [one] 1 immagine o allegato
   *[other] { $n } immagini e allegati
}
files-hint-restore = Un backup .zip o una cartella
files-hint-path = Percorso completo
files-browse = Sfoglia…
files-choose-zip = Scegli zip…
files-choose-folder = Scegli cartella…
files-default-folder = Cartella predefinita
files-default-folder-hover = Dove syspad tiene le note se non scegli nulla
files-replace-ask = { $path } esiste già. Sostituirlo?
files-replace = Sostituisci
files-full-path = Indica un percorso completo
attach-cant-read = { $kind ->
    [image] Impossibile leggere le immagini: { $error }
   *[attachment] Impossibile leggere gli allegati: { $error }
}
attach-not-found = { $kind ->
    [image] Immagine non trovata: { $name }
   *[attachment] Allegato non trovato: { $name }
}
attach-cant-add = Impossibile aggiungere { $name }: { $error }
attach-added = { $name } aggiunto
attach-pasted = Immagine incollata: { $name }
paste-name-not-kept = ma non è stato possibile ricordarne il nome per il prossimo incolla: { $error }
attach-cant-paste = Impossibile incollare l'immagine: { $error }
attach-is-folder = è una cartella
attach-too-big = più grande di 10 MB
attach-no-name = il file non ha un nome utilizzabile
attach-bad-picture = l'immagine ha la dimensione sbagliata
attach-give-name = { $kind ->
    [image] Dai un nome all'immagine
   *[attachment] Dai un nome all'allegato
}
attach-name-taken = { $kind ->
    [image] Esiste già un'immagine chiamata { $name }
   *[attachment] Esiste già un allegato chiamato { $name }
}
paste-title = Incolla immagine
paste-alt = Testo alternativo:
paste-alt-help = Che cosa mostra l'immagine, per chi non può vederla. Se vuoto, si usa il nome del file.
paste-button = Incolla
paste-taken = C'è già un'immagine chiamata { $name }
paste-bad-name = Dai un altro nome all'immagine
attach-added-attachments = { $n } allegati aggiunti
attach-added-images = { $n } immagini aggiunte
attach-added-files = { $n } file aggiunti
attach-copied = { $link } copiato
attach-add-hover = { $kind ->
    [image] Copia i file nella cartella delle immagini, al massimo 10 MB ciascuno. Le immagini vanno in resources/images, gli altri file in resources/attachments
   *[attachment] Copia i file nella cartella degli allegati, al massimo 10 MB ciascuno. Le immagini vanno in resources/images, gli altri file in resources/attachments
}
attach-add = { $kind ->
    [image] + Aggiungi immagine
   *[attachment] + Aggiungi allegato
}
attach-search = { $kind ->
    [image] Cerca immagini
   *[attachment] Cerca allegati
}
attach-none = { $kind ->
    [image] Nessuna immagine
   *[attachment] Nessun allegato
}
attach-no-match = { $kind ->
    [image] Nessuna immagine corrisponde
   *[attachment] Nessun allegato corrisponde
}
attach-click = Fai clic su un file per copiarne il collegamento.
attach-open = Apri con il suo programma
attach-rename = { $kind ->
    [image] Rinomina immagine
   *[attachment] Rinomina allegato
}
attach-trash-hover = { $kind ->
    [image] Sposta l'immagine nel cestino
   *[attachment] Sposta l'allegato nel cestino
}
attach-copy-link = Copia il collegamento
attach-files = { $n } file
attach-add-as = Aggiungi { $what } come
attach-as-attachments = Allegati
attach-as-attachments-hover = Copiali così come sono: immagini in resources/images, altri file in resources/attachments
attach-as-notes = Note
attach-as-notes-hover = Importa i file di testo come nuove note
attach-rename-title = { $kind ->
    [image] Rinomina immagine
   *[attachment] Rinomina allegato
}
attach-links-stay = I collegamenti al vecchio nome nelle note non cambiano.
attach-rename-button = Rinomina
attach-renamed = { $old } rinominato in { $new }
attach-trash-ask = { $kind ->
    [image] Spostare l'immagine { $name } nel cestino? Puoi ripristinarla da .trash nella cartella di note.
   *[attachment] Spostare l'allegato { $name } nel cestino? Puoi ripristinarlo da .trash nella cartella di note.
}
attach-trashed = { $kind ->
    [image] Immagine { $name } spostata nel cestino
   *[attachment] Allegato { $name } spostato nel cestino
}
attach-cant-trash = { $kind ->
    [image] Impossibile spostare l'immagine { $name } nel cestino: { $error }
   *[attachment] Impossibile spostare l'allegato { $name } nel cestino: { $error }
}
preview-open = Apri { $name }
preview-linked-from = Collegata da
html-metadata = Metadati
preview-undone = Segna come non fatta
preview-done = Segna come fatta
preview-copy = Copia
preview-copy-block = Copia questo blocco di codice
preview-copy-commands = Copia i comandi, senza prompt e output
preview-run = Esegui
preview-run-hover = Esegui questi comandi e metti il loro output sotto il blocco

# Metadata panel.
meta-title = Metadati della nota
meta-none = Questa nota non ha metadati.
meta-preview-off = Fai clic su Modifica per aggiungerli.
meta-edit = Modifica
meta-edit-hover = Modifica i metadati qui. La nota resta nell'anteprima.
meta-done = Fatto
meta-done-hover = Mostra i metadati da leggere
meta-filter-hover = Mostra le note il cui { $key } è { $value }. I filtri si sommano.
meta-about = I metadati descrivono la nota con proprietà come Author, Category, Product e Tag. syspad segue per essi le regole di KB4IT.
meta-kind = Tipo di nota:
meta-add = Aggiungi metadati
meta-add-hover = Aggiunge all'inizio della nota le proprietà che servono a KB4IT
meta-kind-procedure = Procedura operativa, runbook o controllo periodico
meta-kind-note = Concetto, contesto, confronto o osservazione
meta-kind-post = Post di blog, annuncio o articolo
meta-kind-report = Rapporto di stato, analisi o capacità con risultati
meta-kind-change = Registrazione di una modifica pianificata o completata
meta-kind-incident = Registrazione di un'interruzione o degrado di un servizio
meta-kind-task = Registrazione di un'attività da seguire fino alla fine
meta-kind-meeting = Verbale di una riunione, revisione o discussione
meta-required = Ogni documento KB4IT ne ha bisogno
meta-now = Adesso
meta-now-hover = La data di oggi; una registrazione riceve anche l'ora
meta-remove = Rimuovi { $key }
meta-hint-tag = parole, in minuscolo
meta-hint-list = Separati da virgole
meta-add-property = Aggiungi proprietà:
meta-property-hint = Nome, come OS o SID
meta-add-button = Aggiungi
meta-ok = ✔ I metadati seguono le regole di KB4IT
meta-checks = Controlli: { $rules } da fare, { $tips } consigli
meta-fix-all = Correggi tutto
meta-fix-all-hover = Applica tutte le correzioni qui sotto. Ctrl+Z nell'editor le annulla
meta-tip = Consiglio:

# Metadata checks and fixes. Property names and values stay as KB4IT writes them.
check-repeated = { $key } compare { $n } volte. KB4IT tiene l'ultima
fix-keep-last = Tieni l'ultima { $key }
check-unused = { $key } non si usa più
fix-remove = Rimuovi { $key }
check-title = Il titolo va in un'intestazione #, non in una proprietà Title
fix-to-heading = Spostalo in un'intestazione #
check-write-name = Scrivi { $name }, non { $key }
fix-rename = Rinomina in { $name }
check-spaces = "{ $key }": i nomi delle proprietà non hanno spazi
check-capital = I nomi delle proprietà iniziano con la maiuscola: { $name }
check-missing = Manca { $key }
check-empty = { $key } è vuota
fix-set = Imposta { $key }: { $value }
check-one-value = { $key } accetta un solo valore
check-write-value = Scrivi { $key }: { $value }
check-old-category = Category: { $value } è la forma vecchia. Usa Category: { $category } e WorkType: { $worktype }
fix-set-pair = Imposta Category: { $category }, WorkType: { $worktype }
check-near-status = Status: { $value } non è un valore noto. { $near } è vicino
check-template = Category: Template non è usata dalle regole kb4itdoc
check-unknown = { $value } non è un { $key } noto. Usa uno tra: { $list }
check-record-pair = Un Record va con WorkType Change, Incident o Task
check-minutes-pair = Minutes va con WorkType Meeting
check-knowledge-pair = Category { $category } va con WorkType Knowledge
check-record-doctype = Le registrazioni usano DocType Reference
check-priority = Un { $kind } ha una Priority
check-date = { $key } { $value } non è YYYY-MM-DD, YYYY-MM-DD HH:MM o YYYY-MM-DD HH:MM:SS
check-close = Chiudi i metadati con ---, non con ...
fix-close = Scrivi ---
check-line = KB4IT non può leggere questa riga: { $line }. La nota mancherebbe dal sito
check-unreadable = KB4IT non può leggere { $key } così com'è. La nota mancherebbe dal sito
fix-rewrite = Riscrivi { $key } con le virgolette giuste
check-only-signs = { $value } in { $key } non ha lettere né cifre. La nota mancherebbe dal sito di KB4IT
check-dash = { $key } contiene una lineetta
fix-comma = Usa una virgola
check-placeholder = { $value } in { $key } è un segnaposto. Indica un valore reale
check-tags-lower = I tag sono in minuscolo
fix-lower = Rendili minuscoli
check-both = { $value } è sia in { $first } sia in { $key }. Tienilo in quella più specifica
check-tag-taken = { $value } è già in { $key }. Un valore va in una sola proprietà
fix-remove-tag = Rimuovi { $value } da Tag
check-tag-product = { $value } sembra un prodotto. Mettilo in Product o Database
check-database = { $value } è un database: va in Database, non in Product
fix-move = Sposta { $value } in { $key }
check-os = OS contiene Linux, Windows o Unix. { $value } va in Product
check-slash = I percorsi di Filesystem non finiscono con la barra
fix-slashes = Rimuovi le barre
check-order = Le proprietà vanno in ordine alfabetico
fix-sort = Ordinale
check-add-title = Aggiungi un'intestazione # Titolo dopo i metadati
check-blank-line = Lascia una riga vuota tra i metadati e il titolo
fix-blank-line = Correggi la riga vuota
check-start-title = Inizia la nota con un'intestazione # Titolo dopo i metadati
fix-first-line = Rendi la prima riga il titolo

# Sync window, status bar and git errors.
sync-on = La sincronizzazione con git è attiva
sync-off = La sincronizzazione con git è disattivata
sync-not-committed = Senza commit { $file }: { $error }
sync-conflict-kept = Conflitto di sincronizzazione: la tua versione di { $file } è salvata come { $copy }
sync-fix-done = Correzione fatta: sincronizzazione
sync-fix-failed = Correzione non riuscita: { $error }
sync-hint-address = Controlla l'indirizzo, che il repository esista e che il tuo account possa raggiungerlo.
sync-login = syspad non può digitare una password per git. Usa una chiave SSH con un indirizzo come git@github.com:tu/note.git, o un credential helper di git per gli indirizzi https. Con SSH, collegati una volta in un terminale (ssh -T git@github.com) per accettare la chiave del server. In un terminale, git ls-remote INDIRIZZO deve funzionare senza domande.
sync-inside-repo = I suoi commit andrebbero in quel repository. Scegli un'altra cartella di note in ☰ > Cartella di note…, oppure tieni le note in una cartella che non sia dentro un repository git e collegala qui.
sync-private = Le note vengono inviate a questo server. Usa un repository privato: le note possono contenere password e nomi di host.
sync-title = Sincronizza con git
sync-intro = syspad fa il commit di ogni nota salvata con git e sincronizza la cartella di note con un repository su un server: all'avvio di syspad, ogni { $minutes } minuti e quando fai clic su Sincronizza ora.
sync-notes-folder = Cartella di note: { $path }
sync-quit-text = Termina il { $busy } incompiuto. I tuoi file, i tuoi commit e qualsiasi autostash restano come sono. Poi syspad sincronizza.
sync-delete-file = Elimina { $file }
sync-lock-text = Rimuove il file di blocco. Fallo solo quando nessun altro programma git usa la cartella di note.
sync-identity-text = Imposta nome ed email dei tuoi commit solo per questa cartella di note.
sync-set-identity = Imposta nome ed email
sync-name = Nome
sync-email = Email
sync-run-fix-ask = Eseguire questa correzione?
sync-run-fix = Esegui correzione
sync-checking = Controllo di git e della cartella di note…
sync-no-git = git non è installato
sync-install-git = syspad sincronizza con il programma git di questo computer. Installa git, poi controlla di nuovo:
sync-check-again = Controlla di nuovo
sync-server = Server: { $url }, branch { $branch }
sync-is-off = La sincronizzazione è disattivata
sync-turn-on = Attiva sincronizzazione
sync-is-on = La sincronizzazione è attiva
sync-syncing = Sincronizzazione…
sync-not-synced = Non sincronizzato: { $error }
sync-last = Ultima sincronizzazione { $at }
sync-now = Sincronizza ora
sync-turn-off = Disattiva sincronizzazione
sync-turn-off-hover = Smetti di fare commit e sincronizzare; il repository resta com'è
sync-why = Perché: { $why }
sync-how = Come correggere:
sync-git-output = Output di git
sync-copy-details = Copia dettagli
sync-copy-details-hover = Copia questo rapporto, senza password, per chiedere aiuto. Resta in inglese.
sync-retry = Riprova sincronizzazione
sync-quit = Chiudi il { $busy } incompiuto
sync-remove-lock = Rimuovi file di blocco
sync-lock-recent = Il file di blocco è recente ({ $s } s): un programma git potrebbe usarlo ancora.
sync-not-connected = La cartella di note non è ancora collegata a un server
sync-step-1 = 1. Crea un repository privato vuoto sul tuo server git. Su GitHub: New repository, Private, senza README. Va bene anche un repository con le note di un altro computer.
sync-step-2 = 2. Questo computer deve raggiungere il server senza password:
sync-step-3 = 3. Indirizzo del repository:
sync-step-4 = 4. Il tuo nome e la tua email, per i commit:
sync-connect-text = Collega rende la cartella di note un repository git se non lo è, fa il commit delle note e le sincronizza. Le note già sul server arrivano nella cartella.
sync-connect = Collega
sync-connecting = Connessione…
sync-kept-local = { $name } resta su questo computer fino al prossimo salvataggio
sync-cant-redact = Impossibile oscurare { $name }: { $error }
sync-secret-title = Possibile segreto in { $name }: nessun commit
sync-secret-text = Un segreto inviato raggiunge il server e ogni copia del repository.
sync-redact = Oscura e fai commit
sync-redact-hover = Sostituisci ogni segreto con [REDACTED], poi fai commit
sync-commit-anyway = Fai commit comunque
sync-keep-local = Tieni in locale
sync-keep-local-hover = Nessun commit; chiedi di nuovo al prossimo salvataggio
sync-status-error = ⚠ Non sincronizzato
sync-click-fix = Fai clic per vedere cosa fare
sync-status-syncing = 🔄 Sincronizzazione…
sync-status-syncing-hover = Ricezione e invio delle note
sync-status-synced = ✔ Sincronizzato { $at }
sync-status-synced-hover = Note sincronizzate con il server alle { $at }. Prossima sincronizzazione tra { $minutes } min.
sync-click-change = Fai clic per sincronizzare ora o cambiare la sincronizzazione
git-missing = git non trovato: installa git per sincronizzare le note
git-not-repo = Non è un repository git: { $path }
git-inside = La cartella di note { $dir } è dentro il repository git { $top }. syspad sincronizza solo una cartella che sia un repository a sé
git-no-upstream = Nessun upstream per il branch { $branch }: esegui git push -u una volta
git-busy = Il repository richiede attenzione: { $state }
git-stopped = Sincronizzazione fermata: risolvi il conflitto in { $files } con git
git-detached = Nessun branch attivo: HEAD è staccato
git-open = { $n ->
    [one] { $file } è aperto in un altro programma
   *[other] { $n } file sono aperti in altri programmi
}
git-timed-out = git { $cmd } ha superato il tempo limite

# Problem reports of a failed sync. git commands stay as typed.
problem-retry = Fai clic su Riprova sincronizzazione.
problem-sync-now = Fai clic su Sincronizza ora.
problem-online = Controlla che questo computer sia online, e sulla VPN se il server è interno.
problem-detached-title = Nessun branch è attivo
problem-detached-why = HEAD è staccato: la cartella di note non è su un branch, quindi syspad non sa dove inviare. Lo causa un git checkout di un commit o di un tag.
problem-detached-step-1 = Guarda dove sei con git log --oneline -5.
problem-detached-step-2 = Se hai fatto qui dei commit da tenere, dai loro un nome prima: git branch keep-these
problem-detached-step-3 = Torna al tuo branch: git switch main (o il nome del tuo branch).
problem-open-why = Un programma che ha il file aperto, come Excel, Word o LibreOffice, lo blocca. git non può modificare un file bloccato, quindi syspad non ha avviato il pull.
problem-open-close = Salva e chiudi { $file } nel programma che lo tiene aperto.
problem-open-owner = Se { $file } non è aperto da nessuna parte, elimina { $owner }: un programma lo ha lasciato chiudendosi.
problem-conflict-title = Conflitto in { $files }
problem-conflict-why = Il server e questo computer hanno cambiato entrambi questi file, e syspad unisce da solo solo le due versioni di una nota. Ha annullato il pull, quindi niente è a metà; i tuoi commit sono al sicuro.
problem-conflict-step-pull = In un terminale nella cartella di note, fai pull con merge: git pull --no-rebase
problem-conflict-step-file = Per { $file }: tieni la versione del server con git checkout --theirs -- { $file }, o la tua con git checkout --ours -- { $file }. Poi esegui git add -- { $file }
problem-conflict-step-both = Per tenere entrambe le versioni, copia la tua fuori dalla cartella di note prima di scegliere quella del server.
problem-conflict-step-finish = Concludi con git commit --no-edit, poi fai clic su Riprova sincronizzazione.
problem-upstream-why = Il branch { $branch } non segue un branch sul server, quindi syspad non sa dove inviare.
problem-upstream-step-connect = Collega la cartella in ☰ > Sincronizza con git…
problem-upstream-step-push = Oppure in un terminale nella cartella di note, esegui una volta: git push -u origin { $branch }
problem-timeout-why = git { $cmd } non è finito entro il tempo limite. Può dipendere da una rete lenta, un repository grande o un server che non risponde.
problem-timeout-step-raise = Per un server lento o un repository grande, aumenta git_timeout (da 10 a 600 secondi) in ☰ > Impostazioni…
problem-auth-title = Il server ha rifiutato il tuo accesso
problem-auth-why = git non è riuscito ad accedere al server, e syspad non può digitare una password per lui. L'accesso manca, è errato o scaduto, oppure il tuo account non ha accesso al repository.
problem-auth-step-fetch = Apri un terminale nella cartella di note ed esegui git fetch. Deve funzionare senza chiedere nulla.
problem-auth-step-https = Per un indirizzo https, salva l'accesso in un credential helper. Su Windows lo fa Git Credential Manager: esegui git fetch una volta e accedi.
problem-auth-step-ssh = Per un indirizzo SSH, carica la tua chiave nell'agente SSH e verificala con ssh -T git@{ $host }.
problem-auth-step-access = Controlla che il tuo account possa ancora aprire il repository sul server.
problem-cert-title = Il certificato del server non è attendibile
problem-cert-why = git non si fida del certificato del server. I server aziendali usano spesso un certificato dell'autorità interna dell'azienda, che git non conosce.
problem-cert-step-schannel = Fai usare a git l'archivio certificati di Windows, che conosce l'autorità aziendale: git config --global http.sslBackend schannel
problem-cert-step-cainfo = Oppure ottieni il certificato dell'autorità aziendale come file .pem ed esegui: git config --global http.sslCAInfo PERCORSO-DEL-FILE.pem
problem-cert-step-verify = Non disattivare mai http.sslVerify: chiunque sulla rete potrebbe leggere le tue note.
problem-network-title = Impossibile raggiungere { $host }
problem-network-why = git non è riuscito a collegarsi a { $host }. Questo computer è offline, la VPN è spenta o il server non funziona.
problem-network-step-ls = In un terminale, git ls-remote { $url } deve rispondere.
problem-network-step-next = La prossima sincronizzazione programmata riprova, oppure fai clic su Riprova sincronizzazione.
problem-rejected-title = Il server ha rifiutato il push
problem-protected-why = Il branch { $branch } è protetto sul server: il tuo account non può inviarvi.
problem-protected-step-ask = Chiedi all'amministratore del server di farti inviare a { $branch }, o di togliere la protezione.
problem-protected-step-retry = Fai clic su Riprova sincronizzazione quando è fatto. I tuoi commit restano su questo computer fino ad allora.
problem-newer-why = Il server ha commit più recenti di questo computer: un altro computer ha inviato tra il pull e il push.
problem-newer-step = Fai clic su Riprova sincronizzazione: prima scarica i nuovi commit, poi invia.
problem-identity-title = git non conosce il tuo nome e la tua email
problem-identity-why = git scrive un nome e una email in ogni commit, e non ne ha per questo repository.
problem-identity-step-name = In un terminale nella cartella di note, esegui: git config user.name "Il Tuo Nome"
problem-identity-step-email = Poi esegui: git config user.email tu@example.com
problem-identity-step-save = Salva di nuovo la nota, oppure fai clic su Riprova sincronizzazione.
problem-lock-title = Un altro programma git sta usando il repository
problem-lock-why = git ha trovato il file di blocco { $file }. Esiste mentre un comando git è in esecuzione, e resta se uno si è bloccato.
problem-lock-step-close = Chiudi gli altri programmi che usano git nella cartella di note: un terminale, un editor, TortoiseGit.
problem-lock-step-delete = Se nessuno è in esecuzione, elimina { $file }.
problem-unknown-title = git { $cmd } non è riuscito
problem-unknown-why = syspad non conosce questo errore di git: { $error }. L'output completo è in Output di git.
problem-unknown-step-read = Leggi l'output di git qui sotto; spesso dice cosa fare.
problem-unknown-step-copy = Fai clic su Copia dettagli e includi il testo quando chiedi aiuto.
problem-stash-why = Le tue modifiche senza commit di una sincronizzazione fallita sono salvate nello stash di git.
problem-stash-step = Guarda queste modifiche con git stash show -p { $id }, e riprendile con git stash pop { $id } quando la sincronizzazione funziona.
problem-your-branch = il tuo branch
problem-leftover-title = Un git { $busy } incompiuto blocca la sincronizzazione
problem-leftover-why = La cartella di note è a metà di un git { $busy }: una sincronizzazione o un comando git si è fermato prima della fine. syspad non sincronizza finché non è finito.
problem-leftover-on-branch = HEAD è sul branch { $branch }, quindi il { $busy } non vi ha lasciato nulla a metà.
problem-leftover-detached = HEAD è staccato: il { $busy } si è fermato a metà, e { $branch } punta ancora a dove è iniziato.
problem-leftover-changed = Questi file hanno modifiche senza commit: { $files }.
problem-leftover-autostash = Il { $busy } contiene anche un autostash: modifiche messe da parte prima dell'inizio.
problem-leftover-step-quit = In un terminale nella cartella di note, esegui: git { $busy } --quit. Termina il { $busy } e tiene i tuoi file, i tuoi commit e qualsiasi autostash.
problem-leftover-step-compare = Confronta dove si trova HEAD con il tuo branch: git log --oneline -5 e git log --oneline -5 { $branch }
problem-leftover-step-finish = Per finire il { $busy }: correggi i file che git status nomina, fai git add, poi esegui git { $busy } --continue.
problem-leftover-step-drop = Per scartarlo invece: git { $busy } --abort. Riporta { $branch } com'era e ripristina i file tracciati modificati, quindi fanne prima una copia.
problem-leftover-step-pop = Se poi git stash list mostra una voce autostash, riprendi le tue modifiche con git stash pop.
problem-some-files = alcuni file
problem-abort-title = git non è riuscito ad annullare il { $busy } fallito
problem-abort-why = Il pull è fallito, e anche il git { $busy } --abort che syspad esegue dopo: git non è riuscito a scrivere { $files }. Il { $busy } è ancora incompiuto, quindi la sincronizzazione resta bloccata.
problem-abort-step-close = Chiudi il programma che ha { $file } aperto, come Excel per un file .xlsx. Windows non lascia a git modificare un file aperto.
problem-abort-step-check = Controlla che nessun programma tenga { $files } aperto e che tu possa scriverlo.
problem-abort-step-quit = In un terminale nella cartella di note, esegui: git { $busy } --quit. Tiene i tuoi file, i tuoi commit e qualsiasi autostash.
problem-abort-step-abort = In un terminale nella cartella di note, esegui: git { $busy } --abort. Riporta il tuo branch a prima della sincronizzazione; poi git stash list mostra qualsiasi autostash.
problem-backup-step = Prima di tutto, copia questi file in una cartella fuori dalla cartella di note: { $files }

# Command palette and quick open.
palette-save = Salva
palette-new-note = Nuova nota
palette-retime = Cambia data e ora…
palette-export-html = Esporta come HTML…
palette-close-tab = Chiudi scheda
palette-next-tab = Scheda successiva
palette-previous-tab = Scheda precedente
palette-open-notes = Elenco delle note aperte
palette-preview = Anteprima
palette-find = Trova in questa nota
palette-replace = Sostituisci in questa nota
palette-search = Cerca note
palette-project = Vai al campo progetto
palette-goto-line = Vai alla riga
palette-run = Esegui comando…
palette-metadata = Metadati della nota
palette-outline = Struttura (indice)
palette-copy = Copia
palette-paste = Incolla
palette-paste-code = Incolla come blocco di codice
palette-timestamp = Inserisci data e ora
palette-timeline = Inserisci riga di cronologia
palette-redact = Oscura i segreti
palette-link = Collega a una nota…
palette-select-all = Seleziona tutto
palette-lines = Righe: { $name }
palette-back-up = Backup…
palette-restore = Ripristina…
palette-folder = Cartella di note…
palette-import = Importa file…
palette-file-types = Registra o rimuovi tipi di file
palette-sync = Sincronizza con git…
palette-settings = Impostazioni…
palette-help = Aiuto…
palette-about = Informazioni su syspad…
palette-rescan = Rileggi la cartella di note
palette-quick-open = Apri velocemente una nota
palette-view = Vista: { $name }
palette-format = Formato: { $name }
palette-repository = Repository: { $name }
palette-move = Sposta nel repository: { $name }
palette-title = Tavolozza dei comandi
palette-hint = Scrivi alcune lettere di un'azione
palette-empty = Nessuna azione corrisponde
palette-quick-title = Apertura veloce
palette-link-title = Collega a una nota
palette-note-hint = Scrivi alcune lettere di un titolo o progetto
palette-no-note = Nessuna nota corrisponde

# Month and day names, period labels.
month-1 = gennaio
month-2 = febbraio
month-3 = marzo
month-4 = aprile
month-5 = maggio
month-6 = giugno
month-7 = luglio
month-8 = agosto
month-9 = settembre
month-10 = ottobre
month-11 = novembre
month-12 = dicembre
month-short-1 = gen
month-short-2 = feb
month-short-3 = mar
month-short-4 = apr
month-short-5 = mag
month-short-6 = giu
month-short-7 = lug
month-short-8 = ago
month-short-9 = set
month-short-10 = ott
month-short-11 = nov
month-short-12 = dic
weekday-1 = lunedì
weekday-2 = martedì
weekday-3 = mercoledì
weekday-4 = giovedì
weekday-5 = venerdì
weekday-6 = sabato
weekday-7 = domenica
weekday-short-1 = lun
weekday-short-2 = mar
weekday-short-3 = mer
weekday-short-4 = gio
weekday-short-5 = ven
weekday-short-6 = sab
weekday-short-7 = dom
weekday-min-1 = lu
weekday-min-2 = ma
weekday-min-3 = me
weekday-min-4 = gi
weekday-min-5 = ve
weekday-min-6 = sa
weekday-min-7 = do
date-month-year = { $month } { $year }
date-short = { $day } { $month }
date-short-year = { $day } { $month } { $year }
date-long = { $weekday } { $day } { $month } { $year }
period-week-label = Settimana { $week }, { $year } ({ $from } - { $to })
period-week-plain = Settimana { $week }, { $year }

# Import messages and the last texts of the window. The command line gets the English ones.
import-cant-save = impossibile salvare in { $dir }: { $error }
import-bad-utf8 = UTF-8 non valido, byte errati sostituiti
import-secrets-hidden = { $n ->
    [one] 1 segreto nascosto
   *[other] { $n } segreti nascosti
}
import-check-note = { $hidden }, controlla la nota
import-cant-read = impossibile leggere: { $error }
import-not-found = file non trovato
import-too-big = più di 5 MB, non importato
import-folder = è una cartella, non importata
import-binary = file binario, non importato
help-title = Guida di syspad
help-about = Informazioni su syspad
save-first = Salva prima la nota
filter-zip = File zip
filter-web = Pagina web
filter-md = File Markdown
filter-mdz = File MDZip
meta-start-change = Avvia una modifica
meta-start-change-hover = Avvia un record di modifica che esegue questa procedura
palette-start-change = Avvia una modifica da questa procedura
meta-change-started = Record di modifica avviato. Salvalo per conservarlo.

# Mermaid diagrams in the preview
preview-diagram = Diagramma
preview-diagram-error = Impossibile disegnare questo diagramma: { $reason }

run-terminal = Esegui nel terminale
run-terminal-hover = Esegui nella finestra del terminale, per i comandi che chiedono una password o uno schermo. L'output resta lì.
templates-not-found = Nessun modello chiamato { $name }
outside-file = File esterno
outside-not-a-file = non è un file normale
outside-too-big = supera i 5 MB
outside-not-text = non è testo UTF-8
outside-no-pictures = Le immagini si possono incollare solo nelle note

status-saved = Salvata
status-unsaved = Non salvata
status-note-time = Ora della nota: { $time }
day-today = Oggi
day-yesterday = Ieri
day-other = { $weekday } { $date }
tasks-late = { $n ->
    [one] 1 giorno di ritardo
   *[other] { $n } giorni di ritardo
}
tasks-due-in = { $n ->
    [one] Scade domani
   *[other] Scade tra { $n } giorni
}
ticket-priority = Priorità { $value }
ticket-steps = { $n ->
    [one] { $done } di 1 passo fatto
   *[other] { $done } di { $n } passi fatti
}
editor-fold = { $n ->
    [one] 1 riga di metadati
   *[other] { $n } righe di metadati
}
editor-fold-hover = Mostra o nascondi il blocco dei metadati nell'editor
empty-folder = Questa cartella non ha ancora note.
empty-new = Scrivi una nota
empty-other = Scegli un'altra cartella…

menu-ai = IA e agenti…
menu-ai-hover = Quali progetti può leggere un'IA e come collegare un agente
ai-title = IA e agenti
ai-about = Un'IA non legge nulla finché non le apri qui un progetto. I segreti noti sono sempre nascosti. Queste scelte restano su questo computer e non vengono sincronizzate.
ai-projects = Progetti
ai-default = Progetti senza scelta
ai-default-hover = Vale anche per i nuovi progetti
ai-closed = Chiuso
ai-local = IA su questo computer
ai-remote = Anche IA online
ai-as-above = Come sopra ({ $level })
ai-notes = { $n ->
    [one] { $n } nota
   *[other] { $n } note
}
ai-connect = Collega un agente
ai-connect-about = Un agente può cercare e leggere le note dei progetti aperti. Non può modificarle. Copia il comando ed eseguilo una volta in un terminale.
ai-connect-local = L'IA dell'agente gira su questo computer
ai-connect-local-hover = Così legge anche i progetti aperti solo a un'IA su questo computer
ai-connect-other = un altro agente (JSON)
ai-copy-for = Copia per { $name }
ai-copied-command = Copiato. Esegui il comando in un terminale e riavvia l'agente.
ai-copied-json = Copiato. Incollalo nelle impostazioni MCP dell'agente.
ai-guide = Scrivi AGENTS.md
ai-guide-hover = Un file nella cartella delle note che spiega agli agenti come sono fatte le note
ai-guide-done = AGENTS.md è nella cartella delle note
ai-guide-yours = La cartella delle note contiene un tuo AGENTS.md. Non è stato modificato.
ai-cant-save = Impossibile salvare: { $error }
ai-limits = Un agente che può leggere file o eseguire comandi su questo computer può leggere le note anche senza Syspad. Queste scelte non lo impediscono.
ai-log-empty = Ancora nulla.
preview-similar = Incidenti simili
tasks-care = Da controllare
tasks-care-drafts = Vecchie bozze
tasks-care-draft = { $n ->
    [one] Bozza da { $n } giorno
   *[other] Bozza da { $n } giorni
}
tasks-care-records = Aperti da molto
tasks-care-record = { $n ->
    [one] Aperto da { $n } giorno
   *[other] Aperto da { $n } giorni
}
tasks-care-copies = Quasi copie
tasks-care-copy = Quasi uguale a: { $title }

note-agent = Invia all'IA…
agent-title = Invia all'IA
agent-to = A:
agent-yours = il tuo agente di programmazione
agent-open = Apri { $name }
agent-open-hover = L'agente si apre in una finestra propria con questo testo e continui lì
agent-here-hover = La risposta appare accanto alla nota
agent-stays = Questa IA gira su questo computer. Il testo resta qui.
agent-leaves = Questo testo lascia il computer e va a un servizio online.
agent-closed = Esclusi, perché questi progetti sono chiusi per questa IA: { $projects }
agent-hint = Che cosa deve fare l'IA? Per esempio: trova la causa di questo errore
agent-exact = Questo è il testo esatto che viene inviato. Le parti colorate sono nascoste. Seleziona altro testo per nasconderlo.
agent-hide = Nascondi selezione
agent-hide-hover = Nasconde il testo selezionato ovunque in ciò che viene inviato. Le tue note non cambiano.
agent-unhide = Mostra di nuovo
agent-count = Nascosti: { $secrets } segreti, { $names } nomi. { $size } caratteri.
agent-too-long = Il testo è troppo lungo. Invia meno note.
agent-names-failed = Impossibile sostituire i nomi, quindi non si può inviare nulla: { $error }
agent-send = Invia
agent-sent = { $n ->
    [one] { $n } nota inviata all'agente
   *[other] { $n } note inviate all'agente
}
agent-no-terminal = Nessun terminale trovato in cui aprire l'agente
agent-asking = In attesa della risposta, { $secs } s
agent-stop = Ferma
agent-answer = Risposta, con i nomi reali. Un'IA può sbagliare: controlla prima di usarla.
agent-cut = La risposta era troppo lunga e finisce prima.
agent-copy = Copia
agent-again = Chiedi di nuovo
ai-log = Che cosa ha letto l'IA
ai-yours = La tua IA
ai-yours-about = L'IA a cui syspad chiede quando premi Invia all'IA. Nulla viene inviato prima che tu veda il testo.
ai-ask = Chiedi a
ai-service-off = Nessuna IA
ai-service-command = Altro programma
ai-service-key = { $name }, con una chiave API
ai-service-openai = OpenAI o compatibile, con una chiave API
ai-service-local = Modello su questo computer (Ollama, llama.cpp)
ai-command = Comando
ai-command-hint = Legge la domanda dal suo input e stampa la risposta
ai-address = Indirizzo
ai-key = Chiave API
ai-key-hint = Incolla una chiave per salvarla
ai-key-hint-local = Solo se il tuo server la chiede
ai-key-keep = Salva chiave
ai-key-keep-hover = La chiave va nell'archivio password del sistema, mai in un file
ai-key-forget = Rimuovi chiave
ai-key-stored = La chiave è nell'archivio password.
ai-key-session = Qui non c'è un archivio password. La chiave resta fino alla chiusura di syspad.
ai-key-forgotten = La chiave è stata rimossa.
ai-key-failed = L'archivio password non ha rimosso la chiave.
ai-model = Modello
ai-model-hint = Nome del modello
ai-model-hint-program = Vuoto per quello abituale
ai-models = Elenca modelli
ai-models-hover = Chiede al servizio quali modelli ha. Nessuna nota viene inviata.
ai-models-pick = Scegli un modello
ai-models-found = { $n ->
    [one] { $n } modello trovato
   *[other] { $n } modelli trovati
}
ai-needs = Riceve note dei progetti impostati su: { $level }
ai-names = Sostituisci i nomi prima dell'invio
ai-names-hover = Host, indirizzi e le tue parole diventano HOST-1 o NAME-1, e tornano nella risposta
ai-words = Le tue parole, come i clienti, una per riga
ai-words-hint = Acme
ai-problem-off = Scegli un'IA in IA e agenti.
ai-problem-command = Scrivi il comando da eseguire.
ai-problem-model = Scegli un modello.
ai-problem-address = L'indirizzo non è valido. Ha la forma https://host/v1.
ai-problem-http = Questo indirizzo richiede https, altrimenti il testo potrebbe essere letto lungo il percorso.
ai-problem-program = Il programma { $name } non è installato.
ai-problem-no-key = Non c'è una chiave API. Salvane una in IA e agenti.
ai-problem-key = Il servizio non ha accettato la chiave: { $error }
ai-problem-service = Il servizio ha risposto con l'errore { $status }: { $error }
ai-problem-refused = L'IA non ha voluto rispondere.
ai-problem-empty = L'IA non ha dato risposta.
ai-problem-time = L'IA ha impiegato troppo tempo.
ai-problem-stopped = Fermato
ai-problem-failed = Non ha funzionato: { $error }
proposals-title = Proposte
proposals-count-hover = Un'IA vuole scrivere qualcosa. Guardalo qui
proposals-count = { $n ->
    [one] { $n } proposta
   *[other] { $n } proposte
}
proposals-none = Nessuna proposta in attesa.
proposal-previous = Precedente
proposal-next = Successiva
proposal-of = { $at } di { $count }
proposal-new = Nuova nota in { $project }
proposal-edit = Modifica a { $note }
proposal-from = Da { $agent }, { $when }
proposal-gap = { $n ->
    [one] { $n } riga senza modifiche
   *[other] { $n } righe senza modifiche
}
proposal-more = { $n ->
    [one] { $n } altra riga non è mostrata
   *[other] { $n } altre righe non sono mostrate
}
proposal-check = Un'IA può sbagliare: controlla prima di accettare.
proposal-accept = Accetta
proposal-discard = Scarta
proposal-moved = La nota è cambiata e questa proposta non va più bene. Scartala e chiedi di nuovo all'IA.
proposal-secret = Questa modifica toccherebbe un segreto, quindi non si può fare.
proposal-nothing = La nota dice già questo.
proposal-unsaved = La nota ha del testo non salvato. Salvala prima.
proposal-changed = La nota è appena cambiata. Guarda di nuovo le differenze.
proposal-failed = Non ha funzionato: { $error }
ask-what = Che cosa
ask-task-ask = Chiedi della nota
ask-task-explain = Spiega la selezione
ask-task-review = Controlla la modifica
ask-task-metadata = Suggerisci metadati
ask-task-incident = Scrivi un incidente da un testo
ask-task-change = Scrivi una modifica da un testo
ask-task-procedure = Scrivi una procedura dall'incidente
ask-task-handover = Scrivi un rapporto di passaggio consegne
ask-first-explain = Spiega questo testo.
ask-first-review = Controlla questa modifica prima che sia fatta.
ask-first-metadata = Suggerisci metadati per questa nota.
ask-first-incident = Scrivi un incidente da questo testo.
ask-first-change = Scrivi una modifica da questo testo.
ask-first-procedure = Scrivi una procedura da questo incidente.
ask-first-handover = Scrivi un rapporto di passaggio consegne da queste note.
ask-paste = Testo da usare
ask-paste-hint = Incolla qui log, una chat o un'e-mail
ask-project = Progetto della nota
ask-days = Giorni indietro
ask-only = Progetto
ask-all = Tutti i progetti
ask-nothing = Non c'è testo da inviare.
ask-needs-ai = Serve un'IA che risponde in syspad. Scegline una in IA e agenti.
ask-saved = Le mie richieste
ask-save = Salva richiesta…
ask-save-hover = Conserva questa richiesta con un nome. Si sincronizza con le note
ask-remove = Rimuovi richiesta
ask-save-cancel = Non salvare
ask-bar = Chiedi all'IA
ask-bar-hover = Chiedi di questa nota, o lascia che un'IA scriva una bozza
answer-close = Chiudi
answer-insert = Inserisci nella nota
answer-insert-hover = Al cursore, o alla fine. La nota la salvi tu
answer-now = La nota ha: { $value }
answer-new = Mai usato prima: { $values }
answer-apply = Applica
answer-apply-hover = Mette i valori spuntati nei metadati. La nota la salvi tu
answer-applied = I metadati sono cambiati. Controllali e salva la nota.
answer-other-note = Riguarda un'altra nota. Apri quella nota per applicarlo.
answer-no-metadata = La nota non ha ancora metadati. Aggiungili prima.
answer-no-suggestions = L'IA non ha suggerito nulla di adatto. Questa è la sua risposta:
proposal-problems = Ancora da correggere:
palette-ask = IA: { $name }
ask-choose = (scegli)
meaning-damaged = Il file scaricato è danneggiato. Riprova.
meaning-title = Ricerca per significato
meaning-about = Trova le note per quello che dicono, non solo per le parole: "spazio finito" trova "Disco pieno" e a volte note in un'altra lingua. Funziona su questo computer e nessun testo ne esce.
meaning-needs = Serve un modello linguistico da huggingface.co: un solo scaricamento di { $size } MB.
meaning-download = Scarica
meaning-arrived = { $now } di { $all } MB
meaning-use = Usa la ricerca per significato
meaning-reading = Lettura delle note: { $part } %
meaning-remove = Rimuovi il modello
meaning-remove-hover = Elimina il modello e ciò che ha annotato sulle tue note. Le note restano
meaning-failed = La ricerca per significato non funziona: { $error }
meaning-closest = Prima le più vicine per significato
meaning-closest-hover = Le note più vicine alla tua ricerca, al massimo 20. Ce n'è sempre una più vicina, anche se nessuna è adatta
meaning-on = Cerca per significato
meaning-off = Cerca per parole

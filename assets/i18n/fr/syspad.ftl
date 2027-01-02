# Settings dialog.
settings-title = Paramètres
settings-language = Langue
settings-language-system = Langue du système
settings-this-computer = Cet ordinateur
settings-this-folder = Ce dossier de notes
settings-saved-in = Enregistré dans { $path }
settings-text-size = Taille du texte
settings-points-unit = pt
settings-font = Police
settings-default-font = Police par défaut
settings-theme = Thème
settings-theme-system = Système
settings-theme-system-hover = Clair ou sombre, comme le système
settings-theme-light = Clair
settings-theme-dark = Sombre
settings-toc = Sommaire
settings-toc-check = Afficher les titres de la note à droite
settings-line-numbers = Numéros de ligne
settings-line-numbers-check = Numéroter les lignes à gauche de l'éditeur
settings-sync = Synchronisation
settings-sync-on = Activée
settings-sync-off = Désactivée
settings-sync-button = Synchroniser avec git…
settings-sync-button-hover = Configurer, activer ou désactiver la synchronisation
settings-sync-every = Synchroniser toutes les
settings-minutes-unit = min
settings-sync-every-hover = Minutes entre deux synchronisations (de 1 à 1440)
settings-git-timeout = Délai de git
settings-seconds-unit = s
settings-git-timeout-hover = Secondes qu'une commande git peut durer avant que syspad ne l'arrête (de 10 à 600)
settings-close = Fermer
settings-restore = Valeurs par défaut
settings-restore-hover = Tout sauf l'activation de la synchronisation

# The ☰ menu.
menu-name = Menu
menu-hover = Sauvegarde, restauration, dossier de notes, import, synchronisation git, paramètres et aide
menu-backup = Sauvegarder…
menu-restore = Restaurer…
menu-folder = Dossier de notes…
menu-import = Importer des fichiers…
menu-register = Associer les types de fichier
menu-unregister = Dissocier les types de fichier
menu-sync = Synchroniser avec git…
menu-sync-hover = Configurer la synchronisation git du dossier de notes, synchroniser maintenant ou la désactiver
menu-settings = Paramètres…
menu-settings-hover = L'apparence de syspad sur cet ordinateur et la synchronisation git de ce dossier de notes
menu-help = Aide…
menu-help-hover = Comment utiliser syspad (F1)
menu-about = À propos de syspad…

# Status bar.
status-lines = { $n ->
    [one] { $n } ligne
   *[other] { $n } lignes
}

# Editor: top bar, menus, go to line, outline, preview menu, project field.
editor-save = Enregistrer
editor-save-hover = Enregistrer (Ctrl+S)
editor-preview = Aperçu
editor-preview-hover = Aperçu (Ctrl+P)
editor-find = Rechercher
editor-find-hover = Rechercher dans cette note (Ctrl+G)
editor-run = Exécuter
editor-run-hover = Exécuter une commande et insérer sa sortie (Ctrl+R)
editor-text-hover = Taille du texte, thème et police
editor-outline = Plan
editor-outline-hover = Plan : titres de la note
editor-metadata = Métadonnées
editor-metadata-hover = Métadonnées (Ctrl+M)
editor-hint = Tapez ou collez ici
editor-copy = Copier
editor-paste = Coller
editor-paste-code = Coller comme bloc de code
editor-paste-code-hover = Coller dans un bloc de code, sans les couleurs du terminal (Ctrl+Shift+V)
editor-lines = Lignes
editor-timestamp = Insérer l'horodatage
editor-timeline = Insérer une ligne de chronologie
editor-timeline-hover = Une ligne `- HH:MM ` (Ctrl+T)
editor-run-command = Exécuter une commande…
editor-link = Lien vers une note…
editor-link-hover = Insérer un lien vers une autre note
editor-redact = Masquer les secrets
editor-redact-hover = Masquer les mots de passe, jetons et clés privées de cette note
editor-select-all = Tout sélectionner
editor-lines-hint = Sur les lignes sélectionnées, ou sur toute la note si rien n'est sélectionné
editor-sort = Trier
editor-unique = Supprimer les doublons
editor-reverse = Inverser
editor-trim = Supprimer les espaces finaux
editor-duplicate = Dupliquer
editor-delete = Supprimer
editor-move-up = Monter
editor-move-down = Descendre
editor-no-secrets = Aucun secret trouvé
editor-redacted = { $n ->
    [one] 1 secret masqué. Vérifiez la note, puis Ctrl+S l'enregistre
   *[other] { $n } secrets masqués. Vérifiez la note, puis Ctrl+S l'enregistre
}
editor-nothing-to-paste = Rien à coller
editor-goto = Aller à la ligne
editor-goto-hint = ligne ou ligne:colonne
editor-goto-error = Ligne 1 à { $last }
editor-empty-heading = (vide)
editor-copy-selection = Copier la sélection
editor-copy-note = Copier la note
editor-project = Projet
editor-project-hover = Projet de cette note. Vide : inconnu
editor-smaller = Texte plus petit
editor-larger = Texte plus grand

# Tabs, status bar, status messages, find bar, Run a command, drafts, Formatting toolbar, Table.
tabs-new-note = Nouvelle note
tabs-not-saved-yet = Pas encore enregistrée
tabs-not-saved = { $name }, non enregistrée
tabs-new-hover = Nouvelle note (Ctrl+N)
tabs-close = Fermer l'onglet
tabs-close-all = Fermer tous les onglets
tabs-close-left = Fermer les onglets à gauche
tabs-close-right = Fermer les onglets à droite
switcher-button = { $n } notes ouvertes
copied-text = Copié : { $text }
cant-read = Impossible de lire { $path } : { $error }
note-gone = { $path } n'existe plus. Ctrl+S l'écrit à nouveau
cant-open = Impossible d'ouvrir { $path } : { $error }
status-unclassified = Note pas encore classée
status-words = { $n ->
    [one] { $n } mot
   *[other] { $n } mots
}
status-characters = { $n ->
    [one] { $n } caractère
   *[other] { $n } caractères
}
status-position = Ln { $line }, Col { $column }
status-done = { $done }/{ $total } faites
status-done-hover = Cases cochées de la liste de tâches
notes-count = { $n ->
    [one] { $n } note
   *[other] { $n } notes
}
repos-secret-address = L'adresse distante de { $name } contient un nom d'utilisateur ou un mot de passe, elle n'est donc pas conservée
repos-cant-save = Impossible d'enregistrer la liste des dépôts dans { $path } : { $error }
folder-now = Dossier de notes : { $path }
folder-not-remembered = { $path } est utilisé, mais ne peut pas être mémorisé : { $error }
folder-shared = Dossier de notes : { $path }. Une autre fenêtre de syspad l'affiche aussi
folder-missing = { $path } n'existe pas encore. Le premier enregistrement le crée
cant-write = Impossible d'écrire { $path } : { $error }
settings-cant-save = Impossible d'enregistrer les paramètres dans { $path } : { $error }
font-not-found = Police { $name } introuvable
font-not-found-default = Police { $name } introuvable, la police par défaut est utilisée
texts-cant-load = Impossible de charger les textes en { $language } : { $error }
save-empty = Rien à enregistrer : la note est vide
save-changed = Le fichier a été modifié par un autre programme
save-cant = Impossible d'enregistrer dans { $path } : { $error }
saved = { $name } enregistré
saved-no-bookmarks = Enregistré, mais impossible de mettre à jour les signets : { $error }
saved-not-removed = Enregistré, mais impossible de supprimer { $path }
duplicate-cant = Impossible de dupliquer { $name } : { $error }
duplicated = Dupliquée sous { $name }
bookmarks-cant-save = Impossible d'enregistrer les signets : { $error }
bookmarks-cant-update = Impossible de mettre à jour les signets : { $error }
note-not-found = Note introuvable : { $name }
trash-cant = Impossible de mettre { $name } à la corbeille : { $error }
trashed = { $name } mise à la corbeille
trashed-many = { $n ->
    [one] { $n } note mise à la corbeille
   *[other] { $n } notes mises à la corbeille
}
find-replaced-last = Dernière occurrence remplacée
find-nothing-to-replace = Aucune occurrence à remplacer
find-replaced = { $n ->
    [one] { $n } occurrence remplacée
   *[other] { $n } occurrences remplacées
}
find-hint = Rechercher dans cette note
find-none = Aucune occurrence
find-invalid = Motif non valide
find-regex-on = Rechercher avec une expression régulière
find-regex-off = Rechercher du texte simple
find-position = { $at } sur { $n }
find-count = { $n ->
    [one] { $n } occurrence
   *[other] { $n } occurrences
}
find-previous = Occurrence précédente (Shift+F3)
find-next = Occurrence suivante (F3)
find-close-hover = Fermer la barre de recherche (Échap)
find-hide-replace = Masquer la ligne de remplacement
find-replace-hover = Remplacer les occurrences (Ctrl+H)
find-replace-toggle = Remplacer…
find-with = Remplacer par
find-replace = Remplacer
find-replace-one-hover = Remplacer cette occurrence et passer à la suivante (Entrée)
find-replace-all = Tout remplacer
find-replace-all-hover = Remplacer toutes les occurrences de cette note
close = Fermer
cancel = Annuler
run-cant = Impossible d'exécuter { $shell } : { $error }
run-title = Exécuter une commande
run-about = S'exécute dans { $shell }, sans entrée ni terminal. Les commandes qui demandent un mot de passe ou ont besoin d'un terminal, comme top, ne fonctionnent pas ici.
run-about-home = S'exécute dans { $shell } dans { $home }, sans entrée ni terminal. Les commandes qui demandent un mot de passe ou ont besoin d'un terminal, comme top, ne fonctionnent pas ici.
run-hint = Commande, par exemple df -h
run-stop = Arrêter
run-run = Exécuter
run-running = En cours, { $secs } s
run-ended = Terminé après { $secs } s, { $ending }
run-ending-stopped = arrêtée
run-ending-code = code de sortie { $code }
run-ending-signal = terminée par un signal
run-insert = Insérer dans la note
run-insert-hover = Insérer la commande, son code de sortie et sa sortie au curseur
run-hide-secrets = Masquer les secrets
run-stop-close = Arrêter et fermer
drafts-title = Texte non enregistré trouvé
drafts-about = syspad s'est fermé avant l'enregistrement de ce texte. Restaurer en ouvre un comme note non enregistrée.
drafts-restore = Restaurer
drafts-discard = Abandonner
drafts-discard-all = Tout abandonner
drafts-later = Plus tard
drafts-later-hover = Les garder pour le prochain démarrage
format-bold = Gras
format-italic = Italique
format-strike = Barré
format-code = Code en ligne
format-heading = Titre
format-normal = Texte normal
format-heading-n = Titre { $n }
format-bullet = Liste à puces
format-numbered = Liste numérotée
format-task = Liste de tâches
format-quote = Citation
format-code-block = Bloc de code
format-plain = Sans langage
format-code-block-plain = Bloc de code sans langage
format-code-block-lang = Bloc de code { $lang }
format-table = Tableau
format-table-dots = Tableau…
format-link = Lien
format-rule = Ligne horizontale
format-admonition = Encadré
format-admonition-kind = Encadré { $kind }
format-horizontal = Horizontal
format-horizontal-hover = En-têtes dans la première ligne
format-vertical = Vertical
format-vertical-hover = En-têtes dans la première colonne
format-columns = Colonnes
format-rows = Lignes
format-range = { $name } : de 1 à { $max }
format-insert = Insérer

# Notes list, sidebar, views, note menu, Tasks, repositories, moving notes.
sidebar-selected = { $n ->
    [one] { $n } sélectionnée
   *[other] { $n } sélectionnées
}
sidebar-clear = Désélectionner
sidebar-search = Rechercher des notes
sidebar-project = Projet :
sidebar-all = Tous
sidebar-period = Période :
sidebar-older = { $n ->
    [one] { $n } note plus ancienne ·
   *[other] { $n } notes plus anciennes ·
}
sidebar-show-all = Tout afficher
sidebar-expand = Tout développer
sidebar-collapse = Tout réduire
sidebar-as-list = Afficher en liste
sidebar-as-tree = Afficher en arborescence
sidebar-metadata = Métadonnées :
sidebar-metadata-hover = Afficher les notes dont les métadonnées ont cette valeur. Les filtres s'additionnent.
sidebar-is = est
sidebar-filter-remove = Retirer ce filtre
sidebar-filter-clear = Effacer les filtres
sidebar-no-notes = Aucune note
period-recent = Récentes
period-year = Année
period-month = Mois
period-week = Semaine
period-day = Jour
view-name = Vue
view-notes = Notes
view-bookmarks = Signets
view-templates = Modèles
view-attachments = Pièces jointes
view-images = Images
view-tasks = Tâches
view-searches = Recherches enregistrées
searches-save = Enregistrer la recherche
searches-save-hover = Garder cette recherche, ce projet, cette période et ces filtres de métadonnées sous un nom
searches-name = Nom :
searches-name-hint = Changements RHEL ouverts
searches-save-button = Enregistrer
searches-saved = Recherche « { $name } » enregistrée
searches-cant-save = Impossible d'enregistrer les recherches : { $error }
searches-project = projet { $project }
searches-none = Aucune recherche enregistrée. Dans la vue Notes, filtrez la liste et cliquez sur Enregistrer la recherche.
searches-remove = Retirer cette recherche enregistrée
repos-add = Ajouter un dossier…
repos-add-hover = Choisir un dossier de notes et l'ajouter à la liste
repos-manage = Gérer les dépôts…
repos-manage-hover = Renommer, ordonner ou retirer des dépôts
repos-picker = Dépôt
repos-picker-hover = Dépôt de notes (Ctrl+Shift+O)
repos-title = Dépôts
repos-saved-in = Enregistré dans { $path }. Retirer un dépôt de la liste ne supprime jamais ses fichiers.
repos-name-of = Nom de { $path }
repos-open = Ouvrir le dossier
repos-missing = Le dossier est introuvable
repos-remove = Retirer
repos-remove-hover = Le retirer de la liste. Ses fichiers restent
repos-in-use = Le dossier utilisé reste dans la liste
repos-bad-name = Un nom ne peut pas être vide ni contenir |
note-show = Afficher dans Notes
note-open = Ouvrir
note-edit = Modifier
note-duplicate = Dupliquer
note-retime = Changer l'horodatage…
note-bookmark = Ajouter un signet
note-unbookmark = Retirer le signet
note-copy-path = Copier le chemin du fichier
note-copy-name = Copier le nom du fichier
note-export = Exporter…
note-export-mdzip = Exporter en MDZip…
note-export-html = Exporter en HTML…
note-trash = Mettre à la corbeille
note-move = Déplacer vers un dépôt
tasks-filter = Filtrer les tâches
tasks-due = Échéances
tasks-due-today = Échéance aujourd'hui
tasks-due-on = Échéance le { $day }
tasks-due-count = { $n ->
    [one] 1 enregistrement à échéance
   *[other] { $n } enregistrements à échéance
}
tasks-due-count-hover = Enregistrements à échéance aujourd'hui ou en retard. Cliquez pour afficher la vue Tâches.
tasks-records = Enregistrements ouverts
tasks-records-tip = Chaque Change, Incident, Task ou Meeting dont le Status est New, Open, Draft ou Planned apparaît ici.
tasks-boxes = Cases ouvertes
tasks-boxes-tip = Les cases `- [ ]` non cochées de toutes les notes apparaissent ici.
tasks-open-box = Ouvrir la note à cette case
transfer-no-bookmark = { $name } déplacée vers { $repo }, mais son signet n'a pas pu suivre : { $error }
transfer-exists = { $path } existe déjà dans { $repo }
transfer-cant = Impossible de déplacer { $name } vers { $repo } : { $error }
transfer-moved = { $name } déplacée vers { $repo }
transfer-moved-many = { $n } notes déplacées vers { $repo }
transfer-secret = { $done }, pas de commit là-bas : elle contient un secret
transfer-not-committed = { $done }, pas de commit là-bas : { $error }
sidebar-choose = (choisir)
repos-not-found = introuvable

# Dialogs: unsaved, conflict, trash, About, Change timestamp, links, templates, import.
unsaved-title = Modifications non enregistrées
unsaved-text = Cette note a des modifications non enregistrées.
save = Enregistrer
discard = Abandonner
conflict-title = Le fichier a été modifié hors de syspad
conflict-text = { $name } n'est pas la version que vous avez ouverte.
conflict-both = Garder les deux
conflict-both-hover = Enregistrer votre texte comme nouvelle note
conflict-mine = Garder mon texte
conflict-mine-hover = Écraser le fichier
conflict-load = Charger le fichier
conflict-load-hover = Abandonner vos modifications non enregistrées
trash-ask-one = Mettre { $name } à la corbeille ? Vous pouvez la restaurer depuis .trash dans le dossier de notes.
trash-ask-many = Mettre { $n } notes à la corbeille ? Vous pouvez les restaurer depuis .trash dans le dossier de notes.
trash-and-more = et { $n } de plus
trash-unsaved-one = Les modifications non enregistrées de cette note seront perdues.
trash-unsaved-many = Les modifications non enregistrées de la note ouverte seront perdues.
about-version = Version { $version }
about-tagline = Un éditeur Markdown pour les administrateurs système.
about-text = Prenez des notes rapides : nombres, commandes, longs textes et code. Chaque note est un simple fichier .md nommé d'après son horodatage et son projet.
about-portable = Un seul fichier portable pour Windows et Linux. Rien à installer.
about-website = Site web
about-downloads = Téléchargements
about-releases = Versions
about-author = Auteur
about-license = Licence
retime-title = Changer l'horodatage
retime-label = Horodatage :
retime-help = YYYY-MM-DD HH:MM:SS. Le fichier est renommé ; son texte ne change pas.
retime-change = Changer
retime-bad-form = Utilisez la forme YYYY-MM-DD HH:MM:SS
retime-cant = Impossible de changer l'horodatage de { $name } : { $error }
retime-renamed = { $old } renommée en { $new }
retime-no-bookmarks = Horodatage changé, mais impossible de mettre à jour les signets : { $error }
sidebar-set-project = Définir le projet…
sidebar-copy-paths = Copier les chemins des fichiers
set-project-title = Définir le projet de { $n } notes
set-project-hint = Saisissez un projet ou choisissez-en un
set-project-help = Les notes gardent leur texte et leur horodatage. Leurs fichiers prennent le nouveau projet dans leur nom.
set-project-set = Définir
set-project-done =
    { $n ->
        [one] 1 note a maintenant
       *[other] { $n } notes ont maintenant
    } le projet { $project }
set-project-cant = Impossible de donner le nouveau projet à { $name } : { $error }
links-updated = liens mis à jour dans { $notes }
links-skipped = liens de { $notes } au texte non enregistré non mis à jour
links-failed = impossible de mettre à jour les liens dans { $error }
templates-cant-read = Impossible de lire les modèles : { $error }
templates-cant-add = Impossible d'ajouter les modèles par défaut : { $error }
templates-cant-open = Impossible d'ouvrir le modèle { $name } : { $error }
templates-save-first = Enregistrez ou annulez ce modèle avant de fermer syspad
templates-new = Nouveau modèle
templates-none = Aucun modèle. Un modèle est le texte par lequel commence une nouvelle note.
templates-click = Cliquez sur un modèle pour commencer une nouvelle note.
templates-edit = Modifier le modèle
templates-trash-hover = Mettre le modèle à la corbeille
templates-name = Nom :
templates-hint = Texte par lequel commence une nouvelle note
templates-fills = Une nouvelle note remplit { $names }
templates-save = Enregistrer le modèle
templates-saved = Modèle { $name } enregistré
templates-name-taken = Il existe déjà un modèle nommé { $name }
templates-give-name = Donnez un nom au modèle
templates-empty = Le modèle est vide
templates-changed-elsewhere = Un autre programme a modifié ce modèle. Annulez et rouvrez-le
templates-choose = Choisir un modèle
templates-free = Style libre
templates-trash-ask = Mettre le modèle { $name } à la corbeille ? Vous pouvez le restaurer depuis .trash dans le dossier de notes.
templates-trashed = Modèle { $name } mis à la corbeille
templates-cant-trash = Impossible de mettre le modèle { $name } à la corbeille : { $error }
import-pick = Importer des fichiers
attach-pick = Ajouter des pièces jointes
import-title = Import
file-types-title = Types de fichier
ok = OK

# Files dialog, Attachments and Images, preview buttons.
files-cant-back-up = Sauvegarde impossible : { $error }
files-backed-up = { $n ->
    [one] { $n } fichier sauvegardé dans { $path }
   *[other] { $n } fichiers sauvegardés dans { $path }
}
files-cant-export = Export impossible : { $error }
files-exported = { $notes } exportées vers { $path }
files-no-note = Il n'y a aucune note à exporter
files-exported-html = { $path } exporté. Imprimez-le depuis le navigateur pour obtenir un PDF
files-cant-restore = Restauration impossible : { $error }
files-no-file-name = le chemin doit avoir un nom de fichier
files-exists = { $path } existe déjà
files-nothing-to-export = il n'y a pas de notes à exporter
files-nothing-to-back-up = il n'y a pas de notes à sauvegarder
files-no-notes-in = aucune note trouvée dans { $path }
mdz-bad-path = L'archive contient un nom de fichier dangereux : { $path }
mdz-duplicate-path = L'archive contient deux fichiers nommés { $path }
mdz-path-conflict = L'archive contient { $path } comme fichier et comme dossier
mdz-not-zip = { $path } n'est pas une archive ZIP ou est endommagé : { $error }
mdz-encrypted = L'archive contient un fichier chiffré : { $path }
mdz-method = L'archive compresse { $path } d'une façon que syspad ne sait pas lire
mdz-too-many = L'archive contient plus de { $max } fichiers
mdz-too-large = L'archive décompressée dépasse { $max } Mo
mdz-too-tight = L'archive compresse { $path } trop fortement pour être sûre
mdz-too-big = { $path } dans l'archive dépasse { $max } octets
mdz-symlink = un lien symbolique, non suivi
mdz-bad-manifest = Le manifest.json de l'archive n'est pas valide : { $error }
mdz-version = L'archive demande MDZip { $version }, plus récent que ce que syspad sait lire
mdz-mode = L'archive a un mode que syspad ne connaît pas : { $mode }
mdz-entry-point = Le point d'entrée de manifest.json n'est pas un nom de fichier
mdz-entry-point-invalid = Le manifest.json indique { $path } comme page de départ, ce qui n'est pas un chemin valide de fichier Markdown. Vérifiez les notes avant de les importer
mdz-entry-point-missing = Le manifest.json indique { $path } comme page de départ, mais l'archive ne la contient pas. Vérifiez les notes avant de les importer
mdz-default-title = Notes syspad, du { $from } au { $to }
mdz-default-title-day = Notes syspad, { $date }
mdz-index-intro = Notes exportées de syspad le { $date }, de la plus récente à la plus ancienne.
mdz-readme-what = Ce fichier est un paquet MDZip : des notes Markdown et les fichiers qu'elles utilisent, dans une seule archive ZIP.
mdz-readme-start = Commencez par index.md : il liste toutes les notes, de la plus récente à la plus ancienne, avec un lien vers chacune.
mdz-readme-open-title = Comment l'ouvrir
mdz-readme-open = C'est un fichier ZIP, donc tout outil de décompression l'ouvre. Ouvrez ensuite les fichiers .md avec un éditeur ou une visionneuse Markdown. syspad l'importe avec Importer des fichiers.
mdz-readme-agents = AGENTS.md explique le format et les conventions des notes, pour les agents d'IA et les outils.
mdz-readme-more = Pour en savoir plus
mdz-readme-spec = Spécification MDZip
mdz-readme-site = Site de MDZip
mdz-readme-syspad = syspad, l'éditeur qui a écrit ce fichier
mdz-report-same = { $name } est déjà dans le dossier des notes, avec le même texte
mdz-report-too-big = { $path } dépasse { $max } Mo et n'est pas importé
mdz-report-not-text = { $path } n'est pas du texte UTF-8 et n'est pas importé
mdz-report-skipped = { $path } : { $why }
mdz-report-document = L'archive est un document en plusieurs parties : chaque partie devient une note.
mdz-report-hidden = { $path } est un fichier caché et n'est pas importé
mdz-report-links-out = Liens qui pointent hors de l'archive et restent tels quels : { $count }
mdz-import-title = Importer { $name }
mdz-project = Projet
mdz-tab-notes = Notes ({ $n })
mdz-tab-support = Fichiers d'accompagnement ({ $n })
mdz-tab-resources = Ressources ({ $n })
mdz-tab-report = Rapport ({ $n })
mdz-view = Afficher
mdz-hide = Masquer
mdz-reused = déjà dans le dossier des notes
mdz-nothing = Rien à signaler.
mdz-support-hint = Ces fichiers décrivent l'archive. Cochez-en un pour l'importer comme note, à côté des autres.
mdz-import = Importer
mdz-imported = { $notes } et { $files } importés depuis { $name }
mdz-from-file-name = garde son nom
mdz-from-front-matter = date des métadonnées
mdz-from-manifest = date du manifeste
mdz-from-entry = date du fichier dans l'archive
mdz-from-now = date de l'import
mdz-from-notes = à côté de la note la plus récente
files-restored = { $n ->
    [one] { $n } fichier restauré
   *[other] { $n } fichiers restaurés
}
files-restored-both = , dont { $n } à côté d'une autre version
files-restored-same = . { $n } déjà présents
files-cant-use = Impossible d'utiliser { $path } : { $error }
files-no-dialog = La boîte de dialogue de fichiers du système n'est pas disponible. Saisissez le chemin
files-backup-title = Sauvegarder les notes
files-backup-text = Enregistre toutes les notes, modèles et signets dans un fichier zip. La corbeille n'est pas incluse.
files-backup-button = Sauvegarder
files-restore-title = Restaurer des notes
files-restore-text = Ajoute les notes d'une sauvegarde à ce dossier de notes. Rien n'est supprimé ni écrasé : si une note diffère, les deux versions sont gardées.
files-restore-button = Restaurer
files-folder-title = Dossier de notes
files-folder-text = syspad lit et enregistre les notes ici, maintenant et lors des prochaines sessions. Vos notes ne sont pas déplacées.
files-folder-button = Utiliser ce dossier
files-export-note-title = Exporter la note
files-export-note-text = Enregistre une copie de la note en fichier Markdown.
files-export-notes-title = Exporter les notes
files-export-notes-text = Enregistre une copie des notes sélectionnées dans un fichier zip.
files-export-button = Exporter
files-html-title = Exporter en HTML
files-html-text = Enregistre la note en une seule page web, images incluses. Un navigateur l'affiche et l'imprime en PDF.
files-mdzip-title = Exporter en MDZip
files-mdzip-text = Enregistre les notes, avec les images et pièces jointes qu'elles lient, dans un fichier MDZip (.mdz) que d'autres programmes et outils d'IA savent lire.
files-mdzip-name = Titre
files-mdzip-exported = { $notes } et { $files } exportés vers { $path }
files-mdzip-links-out = Liens vers des notes absentes de l'export : { $n }.
files-mdzip-missing = Introuvables, laissés de côté : { $names }.
files-mdzip-secrets = Secrets trouvés : { $secrets }, dans { $notes }. L'archive peut les contenir sous la forme [REDACTED].
files-mdzip-hide = Exporter avec les secrets masqués
files-mdzip-as-is = Exporter tel quel
mdz-files-count = { $n ->
    [one] 1 image ou pièce jointe
   *[other] { $n } images et pièces jointes
}
files-hint-restore = Une sauvegarde .zip ou un dossier
files-hint-path = Chemin complet
files-browse = Parcourir…
files-choose-zip = Choisir un zip…
files-choose-folder = Choisir un dossier…
files-default-folder = Dossier par défaut
files-default-folder-hover = Où syspad garde les notes si vous ne choisissez rien
files-replace-ask = { $path } existe déjà. Le remplacer ?
files-replace = Remplacer
files-full-path = Indiquez un chemin complet
attach-cant-read = { $kind ->
    [image] Impossible de lire les images : { $error }
   *[attachment] Impossible de lire les pièces jointes : { $error }
}
attach-not-found = { $kind ->
    [image] Image introuvable : { $name }
   *[attachment] Pièce jointe introuvable : { $name }
}
attach-cant-add = Impossible d'ajouter { $name } : { $error }
attach-added = { $name } ajouté
attach-pasted = Image collée : { $name }
paste-name-not-kept = mais son nom n'a pas pu être retenu pour le prochain collage : { $error }
attach-cant-paste = Impossible de coller l'image : { $error }
attach-is-folder = c'est un dossier
attach-too-big = plus de 10 Mo
attach-no-name = le fichier n'a pas de nom utilisable
attach-bad-picture = l'image n'a pas la bonne taille
attach-give-name = { $kind ->
    [image] Donnez un nom à l'image
   *[attachment] Donnez un nom à la pièce jointe
}
attach-name-taken = { $kind ->
    [image] Il existe déjà une image nommée { $name }
   *[attachment] Il existe déjà une pièce jointe nommée { $name }
}
paste-title = Coller l'image
paste-alt = Texte alternatif :
paste-alt-help = Ce que montre l'image, pour ceux qui ne peuvent pas la voir. Si le champ est vide, le nom du fichier est utilisé.
paste-button = Coller
paste-taken = Il y a déjà une image nommée { $name }
paste-bad-name = Donnez un autre nom à l'image
attach-added-attachments = { $n } pièces jointes ajoutées
attach-added-images = { $n } images ajoutées
attach-added-files = { $n } fichiers ajoutés
attach-copied = { $link } copié
attach-add-hover = { $kind ->
    [image] Copier des fichiers dans le dossier des images, 10 Mo au plus chacun. Les images vont dans resources/images, les autres fichiers dans resources/attachments
   *[attachment] Copier des fichiers dans le dossier des pièces jointes, 10 Mo au plus chacun. Les images vont dans resources/images, les autres fichiers dans resources/attachments
}
attach-add = { $kind ->
    [image] + Ajouter une image
   *[attachment] + Ajouter une pièce jointe
}
attach-search = { $kind ->
    [image] Rechercher des images
   *[attachment] Rechercher des pièces jointes
}
attach-none = { $kind ->
    [image] Aucune image
   *[attachment] Aucune pièce jointe
}
attach-no-match = { $kind ->
    [image] Aucune image ne correspond
   *[attachment] Aucune pièce jointe ne correspond
}
attach-click = Cliquez sur un fichier pour copier son lien.
attach-open = Ouvrir avec son programme
attach-rename = { $kind ->
    [image] Renommer l'image
   *[attachment] Renommer la pièce jointe
}
attach-trash-hover = { $kind ->
    [image] Mettre l'image à la corbeille
   *[attachment] Mettre la pièce jointe à la corbeille
}
attach-copy-link = Copier son lien
attach-files = { $n } fichiers
attach-add-as = Ajouter { $what } comme
attach-as-attachments = Pièces jointes
attach-as-attachments-hover = Les copier tels quels : images dans resources/images, autres fichiers dans resources/attachments
attach-as-notes = Notes
attach-as-notes-hover = Importer les fichiers texte comme nouvelles notes
attach-rename-title = { $kind ->
    [image] Renommer l'image
   *[attachment] Renommer la pièce jointe
}
attach-links-stay = Les liens vers l'ancien nom dans les notes ne changent pas.
attach-rename-button = Renommer
attach-renamed = { $old } renommé en { $new }
attach-trash-ask = { $kind ->
    [image] Mettre l'image { $name } à la corbeille ? Vous pouvez la restaurer depuis .trash dans le dossier de notes.
   *[attachment] Mettre la pièce jointe { $name } à la corbeille ? Vous pouvez la restaurer depuis .trash dans le dossier de notes.
}
attach-trashed = { $kind ->
    [image] Image { $name } mise à la corbeille
   *[attachment] Pièce jointe { $name } mise à la corbeille
}
attach-cant-trash = { $kind ->
    [image] Impossible de mettre l'image { $name } à la corbeille : { $error }
   *[attachment] Impossible de mettre la pièce jointe { $name } à la corbeille : { $error }
}
preview-open = Ouvrir { $name }
preview-linked-from = Liée depuis
html-metadata = Métadonnées
preview-undone = Marquer comme non faite
preview-done = Marquer comme faite
preview-copy = Copier
preview-copy-block = Copier ce bloc de code
preview-copy-commands = Copier les commandes, sans invites ni sortie
preview-run = Exécuter
preview-run-hover = Exécuter ces commandes, puis placer leur sortie sous le bloc

# Metadata panel.
meta-title = Métadonnées de la note
meta-none = Cette note n'a pas de métadonnées.
meta-preview-off = Cliquez sur Modifier pour les ajouter.
meta-edit = Modifier
meta-edit-hover = Modifier les métadonnées ici. La note reste dans l'aperçu.
meta-done = Terminé
meta-done-hover = Afficher les métadonnées en lecture
meta-filter-hover = Afficher les notes dont { $key } est { $value }. Les filtres s'additionnent.
meta-about = Les métadonnées décrivent la note avec des propriétés comme Author, Category, Product et Tag. syspad suit pour elles les règles de KB4IT.
meta-kind = Type de note :
meta-add = Ajouter des métadonnées
meta-add-hover = Ajoute en haut de la note les propriétés dont KB4IT a besoin
meta-kind-procedure = Procédure opérationnelle, runbook ou contrôle récurrent
meta-kind-note = Concept, contexte, comparaison ou observation
meta-kind-post = Billet de blog, annonce ou article
meta-kind-report = Rapport d'état, d'analyse ou de capacité avec constats
meta-kind-change = Enregistrement d'un changement prévu ou effectué
meta-kind-incident = Enregistrement d'une interruption ou dégradation d'un service
meta-kind-task = Enregistrement d'une tâche à suivre jusqu'à la fin
meta-kind-meeting = Compte rendu d'une réunion, revue ou discussion
meta-required = Tout document KB4IT en a besoin
meta-now = Maintenant
meta-now-hover = La date du jour ; un enregistrement reçoit aussi l'heure
meta-remove = Retirer { $key }
meta-hint-tag = mots, en minuscules
meta-hint-list = Séparés par des virgules
meta-add-property = Ajouter une propriété :
meta-property-hint = Nom, comme OS ou SID
meta-add-button = Ajouter
meta-ok = ✔ Les métadonnées suivent les règles de KB4IT
meta-checks = Vérifications : { $rules } à faire, { $tips } conseils
meta-fix-all = Tout corriger
meta-fix-all-hover = Applique toutes les corrections ci-dessous. Ctrl+Z dans l'éditeur les annule
meta-tip = Conseil :

# Metadata checks and fixes. Property names and values stay as KB4IT writes them.
check-repeated = { $key } figure { $n } fois. KB4IT garde la dernière
fix-keep-last = Garder la dernière { $key }
check-unused = { $key } n'est plus utilisée
fix-remove = Retirer { $key }
check-title = Le titre va dans un titre #, pas dans une propriété Title
fix-to-heading = Le mettre dans un titre #
check-write-name = Écrivez { $name }, pas { $key }
fix-rename = Renommer en { $name }
check-spaces = "{ $key }" : les noms de propriété n'ont pas d'espaces
check-capital = Les noms de propriété commencent par une majuscule : { $name }
check-missing = { $key } manque
check-empty = { $key } est vide
fix-set = Mettre { $key } : { $value }
check-one-value = { $key } prend une seule valeur
check-write-value = Écrivez { $key } : { $value }
check-old-category = Category: { $value } est l'ancienne forme. Utilisez Category: { $category } et WorkType: { $worktype }
fix-set-pair = Mettre Category: { $category }, WorkType: { $worktype }
check-near-status = Status: { $value } n'est pas une valeur connue. { $near } est proche
check-template = Category: Template n'est pas utilisée par les règles kb4itdoc
check-unknown = { $value } n'est pas une valeur connue de { $key }. Utilisez l'une de : { $list }
check-record-pair = Un Record va avec WorkType Change, Incident ou Task
check-minutes-pair = Minutes va avec WorkType Meeting
check-knowledge-pair = Category { $category } va avec WorkType Knowledge
check-record-doctype = Les enregistrements utilisent DocType Reference
check-priority = Un { $kind } a une Priority
check-date = { $key } { $value } n'est pas YYYY-MM-DD, YYYY-MM-DD HH:MM ou YYYY-MM-DD HH:MM:SS
check-close = Terminez les métadonnées par ---, pas par ...
fix-close = Écrire ---
check-line = KB4IT ne peut pas lire cette ligne : { $line }. La note manquerait sur le site
check-unreadable = KB4IT ne peut pas lire { $key } tel quel. La note manquerait sur le site
fix-rewrite = Réécrire { $key } avec les bons guillemets
check-only-signs = { $value } dans { $key } n'a ni lettre ni chiffre. La note manquerait sur le site de KB4IT
check-dash = { $key } contient un tiret cadratin
fix-comma = Utiliser une virgule
check-placeholder = { $value } dans { $key } est un espace réservé. Donnez une vraie valeur
check-tags-lower = Les tags sont en minuscules
fix-lower = Les mettre en minuscules
check-both = { $value } est dans { $first } et dans { $key }. Gardez-le dans la plus précise
check-tag-taken = { $value } est déjà dans { $key }. Une valeur va dans une seule propriété
fix-remove-tag = Retirer { $value } de Tag
check-tag-product = { $value } ressemble à un produit. Mettez-le dans Product ou Database
check-database = { $value } est une base de données : elle va dans Database, pas dans Product
fix-move = Déplacer { $value } vers { $key }
check-os = OS contient Linux, Windows ou Unix. { $value } va dans Product
check-slash = Les chemins Filesystem ne finissent pas par une barre oblique
fix-slashes = Retirer les barres obliques
check-order = Les propriétés vont dans l'ordre alphabétique
fix-sort = Les trier
check-add-title = Ajoutez un titre # Titre après les métadonnées
check-blank-line = Laissez une ligne vide entre les métadonnées et le titre
fix-blank-line = Corriger la ligne vide
check-start-title = Commencez la note par un titre # Titre après les métadonnées
fix-first-line = Faire de la première ligne le titre

# Sync window, status bar and git errors.
sync-on = La synchronisation avec git est activée
sync-off = La synchronisation avec git est désactivée
sync-not-committed = Pas de commit pour { $file } : { $error }
sync-conflict-kept = Conflit de synchronisation : votre version de { $file } est enregistrée sous { $copy }
sync-fix-done = Correction faite : synchronisation
sync-fix-failed = La correction a échoué : { $error }
sync-hint-address = Vérifiez l'adresse, que le dépôt existe et que votre compte y a accès.
sync-login = syspad ne peut pas saisir de mot de passe pour git. Utilisez une clé SSH avec une adresse comme git@github.com:vous/notes.git, ou un credential helper git pour les adresses https. Avec SSH, connectez-vous une fois dans un terminal (ssh -T git@github.com) pour accepter la clé du serveur. Dans un terminal, git ls-remote ADRESSE doit fonctionner sans questions.
sync-inside-repo = Ses commits iraient dans ce dépôt. Choisissez un autre dossier de notes dans ☰ > Dossier de notes…, ou gardez vos notes dans un dossier hors de tout dépôt git et connectez-le ici.
sync-private = Les notes sont poussées vers ce serveur. Utilisez un dépôt privé : les notes peuvent contenir des mots de passe et des noms de machines.
sync-title = Synchroniser avec git
sync-intro = syspad fait un commit de chaque note enregistrée avec git et synchronise le dossier de notes avec un dépôt sur un serveur : au démarrage de syspad, toutes les { $minutes } minutes et quand vous cliquez sur Synchroniser.
sync-notes-folder = Dossier de notes : { $path }
sync-quit-text = Termine le { $busy } inachevé. Vos fichiers, vos commits et tout autostash restent tels quels. syspad synchronise ensuite.
sync-delete-file = Supprimer { $file }
sync-lock-text = Retire le fichier de verrou. Faites-le seulement si aucun autre programme git n'utilise le dossier de notes.
sync-identity-text = Définit le nom et l'e-mail de vos commits pour ce dossier de notes uniquement.
sync-set-identity = Définir le nom et l'e-mail
sync-name = Nom
sync-email = E-mail
sync-run-fix-ask = Lancer cette correction ?
sync-run-fix = Lancer la correction
sync-checking = Vérification de git et du dossier de notes…
sync-no-git = git n'est pas installé
sync-install-git = syspad synchronise avec le programme git de cet ordinateur. Installez git, puis vérifiez à nouveau :
sync-check-again = Vérifier à nouveau
sync-server = Serveur : { $url }, branche { $branch }
sync-is-off = La synchronisation est désactivée
sync-turn-on = Activer la synchronisation
sync-is-on = La synchronisation est activée
sync-syncing = Synchronisation…
sync-not-synced = Non synchronisé : { $error }
sync-last = Dernière synchronisation { $at }
sync-now = Synchroniser
sync-turn-off = Désactiver la synchronisation
sync-turn-off-hover = Arrêter les commits et la synchronisation ; le dépôt reste tel quel
sync-why = Pourquoi : { $why }
sync-how = Comment corriger :
sync-git-output = Sortie de git
sync-copy-details = Copier les détails
sync-copy-details-hover = Copier ce rapport, sans mots de passe, pour demander de l'aide. Il reste en anglais.
sync-retry = Relancer la synchronisation
sync-quit = Quitter le { $busy } inachevé
sync-remove-lock = Retirer le fichier de verrou
sync-lock-recent = Le fichier de verrou est récent ({ $s } s) : un programme git peut encore l'utiliser.
sync-not-connected = Le dossier de notes n'est pas encore connecté à un serveur
sync-step-1 = 1. Créez un dépôt privé vide sur votre serveur git. Sur GitHub : New repository, Private, sans README. Un dépôt avec les notes d'un autre ordinateur convient aussi.
sync-step-2 = 2. Cet ordinateur doit joindre le serveur sans mot de passe :
sync-step-3 = 3. Adresse du dépôt :
sync-step-4 = 4. Votre nom et votre e-mail, pour les commits :
sync-connect-text = Connecter fait du dossier de notes un dépôt git s'il n'en est pas un, fait un commit de ses notes et les synchronise. Les notes déjà sur le serveur arrivent dans le dossier.
sync-connect = Connecter
sync-connecting = Connexion…
sync-kept-local = { $name } reste sur cet ordinateur jusqu'au prochain enregistrement
sync-cant-redact = Impossible de masquer { $name } : { $error }
sync-secret-title = Secret possible dans { $name } : pas de commit
sync-secret-text = Un secret poussé atteint le serveur et chaque copie du dépôt.
sync-redact = Masquer et faire un commit
sync-redact-hover = Remplacer chaque secret par [REDACTED], puis faire un commit
sync-commit-anyway = Faire le commit quand même
sync-keep-local = Garder en local
sync-keep-local-hover = Pas de commit ; redemander au prochain enregistrement
sync-status-error = ⚠ Non synchronisé
sync-click-fix = Cliquez pour voir quoi faire
sync-status-syncing = 🔄 Synchronisation…
sync-status-syncing-hover = Récupération et envoi des notes
sync-status-synced = ✔ Synchronisé { $at }
sync-status-synced-hover = Notes synchronisées avec le serveur à { $at }. Prochaine synchronisation dans { $minutes } min.
sync-click-change = Cliquez pour synchroniser ou modifier la synchronisation
git-missing = git introuvable : installez git pour synchroniser les notes
git-not-repo = Ce n'est pas un dépôt git : { $path }
git-inside = Le dossier de notes { $dir } est dans le dépôt git { $top }. syspad ne synchronise qu'un dossier qui est un dépôt à part entière
git-no-upstream = Pas d'upstream pour la branche { $branch } : lancez git push -u une fois
git-busy = Le dépôt demande votre attention : { $state }
git-stopped = Synchronisation arrêtée : résolvez le conflit dans { $files } avec git
git-detached = Aucune branche n'est extraite : HEAD est détaché
git-open = { $n ->
    [one] { $file } est ouvert dans un autre programme
   *[other] { $n } fichiers sont ouverts dans d'autres programmes
}
git-timed-out = git { $cmd } a dépassé le délai

# Problem reports of a failed sync. git commands stay as typed.
problem-retry = Cliquez sur Relancer la synchronisation.
problem-sync-now = Cliquez sur Synchroniser.
problem-online = Vérifiez que cet ordinateur est en ligne, et sur le VPN si le serveur est interne.
problem-detached-title = Aucune branche n'est extraite
problem-detached-why = HEAD est détaché : le dossier de notes n'est sur aucune branche, donc syspad ne sait pas où pousser. Un git checkout d'un commit ou d'un tag produit cela.
problem-detached-step-1 = Voyez où vous êtes avec git log --oneline -5.
problem-detached-step-2 = Si vous avez fait ici des commits à garder, nommez-les d'abord : git branch keep-these
problem-detached-step-3 = Revenez à votre branche : git switch main (ou le nom de votre branche).
problem-open-why = Un programme qui a le fichier ouvert, comme Excel, Word ou LibreOffice, le verrouille. git ne peut pas modifier un fichier verrouillé, donc syspad n'a pas lancé le pull.
problem-open-close = Enregistrez et fermez { $file } dans le programme qui l'a ouvert.
problem-open-owner = Si { $file } n'est ouvert nulle part, supprimez { $owner } : un programme l'a laissé en s'arrêtant.
problem-conflict-title = Conflit dans { $files }
problem-conflict-why = Le serveur et cet ordinateur ont tous deux modifié ces fichiers, et syspad ne fusionne seul que les deux versions d'une note. Il a annulé le pull, rien n'est à moitié fait ; vos commits sont en sécurité.
problem-conflict-step-pull = Dans un terminal dans le dossier de notes, faites un pull avec merge : git pull --no-rebase
problem-conflict-step-file = Pour { $file } : gardez la version du serveur avec git checkout --theirs -- { $file }, ou la vôtre avec git checkout --ours -- { $file }. Puis lancez git add -- { $file }
problem-conflict-step-both = Pour garder les deux versions, copiez la vôtre hors du dossier de notes avant de choisir celle du serveur.
problem-conflict-step-finish = Terminez par git commit --no-edit, puis cliquez sur Relancer la synchronisation.
problem-upstream-why = La branche { $branch } ne suit aucune branche du serveur, donc syspad ne sait pas où pousser.
problem-upstream-step-connect = Connectez le dossier dans ☰ > Synchroniser avec git…
problem-upstream-step-push = Ou dans un terminal dans le dossier de notes, lancez une fois : git push -u origin { $branch }
problem-timeout-why = git { $cmd } n'a pas fini dans le délai. Un réseau lent, un gros dépôt ou un serveur qui ne répond pas peut en être la cause.
problem-timeout-step-raise = Pour un serveur lent ou un gros dépôt, augmentez git_timeout (10 à 600 secondes) dans ☰ > Paramètres…
problem-auth-title = Le serveur a refusé votre connexion
problem-auth-why = git n'a pas pu se connecter au serveur, et syspad ne peut pas saisir de mot de passe pour lui. L'identifiant manque, est faux ou a expiré, ou votre compte n'a pas accès au dépôt.
problem-auth-step-fetch = Ouvrez un terminal dans le dossier de notes et lancez git fetch. Il doit fonctionner sans rien demander.
problem-auth-step-https = Pour une adresse https, enregistrez l'identifiant dans un credential helper. Sous Windows, Git Credential Manager le fait : lancez git fetch une fois et connectez-vous.
problem-auth-step-ssh = Pour une adresse SSH, chargez votre clé dans l'agent SSH et vérifiez-la avec ssh -T git@{ $host }.
problem-auth-step-access = Vérifiez que votre compte peut encore ouvrir le dépôt sur le serveur.
problem-cert-title = Le certificat du serveur n'est pas reconnu
problem-cert-why = git ne fait pas confiance au certificat du serveur. Les serveurs d'entreprise utilisent souvent un certificat de l'autorité propre à l'entreprise, que git ne connaît pas.
problem-cert-step-schannel = Faites utiliser à git le magasin de certificats de Windows, qui connaît l'autorité de l'entreprise : git config --global http.sslBackend schannel
problem-cert-step-cainfo = Ou récupérez le certificat de l'autorité de l'entreprise en fichier .pem et lancez : git config --global http.sslCAInfo CHEMIN-DU-FICHIER.pem
problem-cert-step-verify = Ne désactivez jamais http.sslVerify : n'importe qui sur le réseau pourrait alors lire vos notes.
problem-network-title = Impossible de joindre { $host }
problem-network-why = git n'a pas pu se connecter à { $host }. Cet ordinateur est hors ligne, le VPN est coupé ou le serveur est en panne.
problem-network-step-ls = Dans un terminal, git ls-remote { $url } doit répondre.
problem-network-step-next = La prochaine synchronisation programmée réessaie, ou cliquez sur Relancer la synchronisation.
problem-rejected-title = Le serveur a refusé le push
problem-protected-why = La branche { $branch } est protégée sur le serveur : votre compte ne peut pas y pousser.
problem-protected-step-ask = Demandez à l'administrateur du serveur de vous laisser pousser vers { $branch }, ou de la déprotéger.
problem-protected-step-retry = Cliquez sur Relancer la synchronisation une fois cela fait. Vos commits restent sur cet ordinateur jusque-là.
problem-newer-why = Le serveur a des commits plus récents que cet ordinateur : un autre ordinateur a poussé entre le pull et le push.
problem-newer-step = Cliquez sur Relancer la synchronisation : elle récupère d'abord les nouveaux commits, puis pousse.
problem-identity-title = git ne connaît pas votre nom ni votre e-mail
problem-identity-why = git écrit un nom et un e-mail dans chaque commit, et n'en a aucun pour ce dépôt.
problem-identity-step-name = Dans un terminal dans le dossier de notes, lancez : git config user.name "Votre Nom"
problem-identity-step-email = Puis lancez : git config user.email vous@example.com
problem-identity-step-save = Enregistrez à nouveau la note, ou cliquez sur Relancer la synchronisation.
problem-lock-title = Un autre programme git utilise le dépôt
problem-lock-why = git a trouvé le fichier de verrou { $file }. Il existe pendant qu'une commande git tourne, et reste si l'une a planté.
problem-lock-step-close = Fermez les autres programmes qui utilisent git dans le dossier de notes : un terminal, un éditeur, TortoiseGit.
problem-lock-step-delete = Si aucun ne tourne, supprimez { $file }.
problem-unknown-title = git { $cmd } a échoué
problem-unknown-why = syspad ne connaît pas cette erreur git : { $error }. La sortie complète est sous Sortie de git.
problem-unknown-step-read = Lisez la sortie de git ci-dessous ; elle dit souvent quoi faire.
problem-unknown-step-copy = Cliquez sur Copier les détails et joignez le texte quand vous demandez de l'aide.
problem-stash-why = Vos modifications sans commit d'une synchronisation ratée sont gardées dans le stash git.
problem-stash-step = Voyez ces modifications avec git stash show -p { $id }, et récupérez-les avec git stash pop { $id } une fois la synchronisation rétablie.
problem-your-branch = votre branche
problem-leftover-title = Un git { $busy } inachevé bloque la synchronisation
problem-leftover-why = Le dossier de notes est au milieu d'un git { $busy } : une synchronisation ou une commande git s'est arrêtée avant la fin. syspad ne synchronise pas tant qu'il n'est pas fini.
problem-leftover-on-branch = HEAD est sur la branche { $branch }, donc le { $busy } n'y a rien laissé à moitié fait.
problem-leftover-detached = HEAD est détaché : le { $busy } s'est arrêté en cours, et { $branch } pointe toujours là où il a commencé.
problem-leftover-changed = Ces fichiers ont des modifications sans commit : { $files }.
problem-leftover-autostash = Le { $busy } contient aussi un autostash : des modifications mises de côté avant son début.
problem-leftover-step-quit = Dans un terminal dans le dossier de notes, lancez : git { $busy } --quit. Cela termine le { $busy } et garde vos fichiers, vos commits et tout autostash.
problem-leftover-step-compare = Comparez où est HEAD avec votre branche : git log --oneline -5 et git log --oneline -5 { $branch }
problem-leftover-step-finish = Pour finir le { $busy } : corrigez les fichiers que cite git status, faites git add, puis lancez git { $busy } --continue.
problem-leftover-step-drop = Pour l'abandonner : git { $busy } --abort. Cela remet { $branch } comme avant et réinitialise les fichiers suivis modifiés, sauvegardez-les donc d'abord.
problem-leftover-step-pop = Si git stash list montre ensuite une entrée autostash, récupérez vos modifications avec git stash pop.
problem-some-files = certains fichiers
problem-abort-title = git n'a pas pu annuler le { $busy } raté
problem-abort-why = Le pull a échoué, et le git { $busy } --abort que syspad lance ensuite aussi : git n'a pas pu écrire { $files }. Le { $busy } est toujours inachevé, la synchronisation reste bloquée.
problem-abort-step-close = Fermez le programme qui a { $file } ouvert, comme Excel pour un fichier .xlsx. Windows ne laisse pas git modifier un fichier ouvert.
problem-abort-step-check = Vérifiez qu'aucun programme ne garde { $files } ouvert et que vous pouvez l'écrire.
problem-abort-step-quit = Dans un terminal dans le dossier de notes, lancez : git { $busy } --quit. Cela garde vos fichiers, vos commits et tout autostash.
problem-abort-step-abort = Dans un terminal dans le dossier de notes, lancez : git { $busy } --abort. Cela remet votre branche comme avant la synchronisation ; git stash list montre ensuite tout autostash.
problem-backup-step = Avant tout, sauvegardez ces fichiers dans un dossier hors du dossier de notes : { $files }

# Command palette and quick open.
palette-save = Enregistrer
palette-new-note = Nouvelle note
palette-retime = Changer l'horodatage…
palette-export-html = Exporter en HTML…
palette-close-tab = Fermer l'onglet
palette-next-tab = Onglet suivant
palette-previous-tab = Onglet précédent
palette-open-notes = Liste des notes ouvertes
palette-preview = Aperçu
palette-find = Rechercher dans cette note
palette-replace = Remplacer dans cette note
palette-search = Rechercher des notes
palette-project = Aller au champ projet
palette-goto-line = Aller à la ligne
palette-run = Exécuter une commande…
palette-metadata = Métadonnées de la note
palette-outline = Plan (table des matières)
palette-copy = Copier
palette-paste = Coller
palette-paste-code = Coller comme bloc de code
palette-timestamp = Insérer l'horodatage
palette-timeline = Insérer une ligne de chronologie
palette-redact = Masquer les secrets
palette-link = Lier à une note…
palette-select-all = Tout sélectionner
palette-lines = Lignes : { $name }
palette-back-up = Sauvegarder…
palette-restore = Restaurer…
palette-folder = Dossier de notes…
palette-import = Importer des fichiers…
palette-file-types = Associer ou dissocier des types de fichier
palette-sync = Synchroniser avec git…
palette-settings = Paramètres…
palette-help = Aide…
palette-about = À propos de syspad…
palette-rescan = Relire le dossier de notes
palette-quick-open = Ouvrir vite une note
palette-view = Vue : { $name }
palette-format = Format : { $name }
palette-repository = Dépôt : { $name }
palette-move = Déplacer vers le dépôt : { $name }
palette-title = Palette de commandes
palette-hint = Tapez quelques lettres d'une action
palette-empty = Aucune action ne correspond
palette-quick-title = Ouverture rapide
palette-link-title = Lier à une note
palette-note-hint = Tapez quelques lettres d'un titre ou d'un projet
palette-no-note = Aucune note ne correspond

# Month and day names, period labels.
month-1 = janvier
month-2 = février
month-3 = mars
month-4 = avril
month-5 = mai
month-6 = juin
month-7 = juillet
month-8 = août
month-9 = septembre
month-10 = octobre
month-11 = novembre
month-12 = décembre
month-short-1 = janv.
month-short-2 = févr.
month-short-3 = mars
month-short-4 = avr.
month-short-5 = mai
month-short-6 = juin
month-short-7 = juil.
month-short-8 = août
month-short-9 = sept.
month-short-10 = oct.
month-short-11 = nov.
month-short-12 = déc.
weekday-1 = lundi
weekday-2 = mardi
weekday-3 = mercredi
weekday-4 = jeudi
weekday-5 = vendredi
weekday-6 = samedi
weekday-7 = dimanche
weekday-short-1 = lun.
weekday-short-2 = mar.
weekday-short-3 = mer.
weekday-short-4 = jeu.
weekday-short-5 = ven.
weekday-short-6 = sam.
weekday-short-7 = dim.
weekday-min-1 = lu
weekday-min-2 = ma
weekday-min-3 = me
weekday-min-4 = je
weekday-min-5 = ve
weekday-min-6 = sa
weekday-min-7 = di
date-month-year = { $month } { $year }
date-short = { $day } { $month }
date-short-year = { $day } { $month } { $year }
date-long = { $weekday } { $day } { $month } { $year }
period-week-label = Semaine { $week }, { $year } ({ $from } au { $to })
period-week-plain = Semaine { $week }, { $year }

# Import messages and the last texts of the window. The command line gets the English ones.
import-cant-save = impossible d'enregistrer dans { $dir } : { $error }
import-bad-utf8 = UTF-8 non valide, octets erronés remplacés
import-secrets-hidden = { $n ->
    [one] { $n } secret masqué
   *[other] { $n } secrets masqués
}
import-check-note = { $hidden }, vérifiez la note
import-cant-read = illisible : { $error }
import-not-found = fichier introuvable
import-too-big = plus de 5 Mo, non importé
import-folder = est un dossier, non importé
import-binary = fichier binaire, non importé
help-title = Aide de syspad
help-about = À propos de syspad
save-first = Enregistrez d'abord la note
filter-zip = Fichier zip
filter-web = Page web
filter-md = Fichier Markdown
filter-mdz = Fichier MDZip
meta-start-change = Démarrer un changement
meta-start-change-hover = Démarre un enregistrement de changement qui exécute cette procédure
palette-start-change = Démarrer un changement depuis cette procédure
meta-change-started = Enregistrement de changement démarré. Enregistrez-le pour le garder.

# Mermaid diagrams in the preview
preview-diagram = Diagramme
preview-diagram-error = Impossible de dessiner ce diagramme : { $reason }

run-terminal = Exécuter dans le terminal
run-terminal-hover = Exécuter dans la fenêtre du terminal, pour les commandes qui demandent un mot de passe ou un écran. La sortie y reste.
templates-not-found = Aucun modèle nommé { $name }
outside-file = Fichier externe
outside-not-a-file = ce n'est pas un fichier normal
outside-too-big = il dépasse 5 Mo
outside-not-text = ce n'est pas du texte UTF-8
outside-no-pictures = Les images ne peuvent être collées que dans les notes

status-saved = Enregistrée
status-unsaved = Non enregistrée
status-note-time = Heure de la note : { $time }
day-today = Aujourd'hui
day-yesterday = Hier
day-other = { $weekday } { $date }
tasks-late = { $n ->
    [one] 1 jour de retard
   *[other] { $n } jours de retard
}
tasks-due-in = { $n ->
    [one] Échéance demain
   *[other] Échéance dans { $n } jours
}
ticket-priority = Priorité { $value }
ticket-steps = { $n ->
    [one] { $done } étape sur 1 terminée
   *[other] { $done } étapes sur { $n } terminées
}
editor-fold = { $n ->
    [one] 1 ligne de métadonnées
   *[other] { $n } lignes de métadonnées
}
editor-fold-hover = Afficher ou masquer le bloc de métadonnées dans l'éditeur
empty-folder = Ce dossier n'a pas encore de notes.
empty-new = Écrire une note
empty-other = Choisir un autre dossier…

menu-ai = IA et agents…
menu-ai-hover = Quels projets une IA peut lire, et comment connecter un agent
ai-title = IA et agents
ai-about = Une IA ne lit rien tant que vous ne lui ouvrez pas un projet ici. Les secrets connus sont toujours masqués. Ces choix restent sur cet ordinateur et ne sont pas synchronisés.
ai-projects = Projets
ai-default = Projets sans choix
ai-default-hover = Vaut aussi pour les nouveaux projets
ai-closed = Fermé
ai-local = IA sur cet ordinateur
ai-remote = IA en ligne aussi
ai-as-above = Comme ci-dessus ({ $level })
ai-notes = { $n ->
    [one] { $n } note
   *[other] { $n } notes
}
ai-connect = Connecter un agent
ai-connect-about = Un agent peut chercher et lire les notes des projets ouverts. Il ne peut pas les modifier. Copiez la commande et lancez-la une fois dans un terminal.
ai-connect-local = L'IA de l'agent tourne sur cet ordinateur
ai-connect-local-hover = Il lit alors aussi les projets ouverts seulement à une IA sur cet ordinateur
ai-connect-other = un autre agent (JSON)
ai-copy-for = Copier pour { $name }
ai-copied-command = Copié. Lancez la commande dans un terminal, puis redémarrez l'agent.
ai-copied-json = Copié. Collez-le dans les réglages MCP de l'agent.
ai-guide = Écrire AGENTS.md
ai-guide-hover = Un fichier dans le dossier de notes qui explique les notes aux agents
ai-guide-done = AGENTS.md est dans le dossier de notes
ai-guide-yours = Le dossier de notes contient votre propre AGENTS.md. Il n'a pas été modifié.
ai-cant-save = Impossible d'enregistrer : { $error }
ai-limits = Un agent qui peut lire des fichiers ou lancer des commandes sur cet ordinateur peut aussi lire les notes sans Syspad. Ces choix ne l'empêchent pas.
ai-log-empty = Rien pour l'instant.
preview-similar = Incidents similaires
tasks-care = À vérifier
tasks-care-drafts = Anciens brouillons
tasks-care-draft = { $n ->
    [one] Brouillon depuis { $n } jour
   *[other] Brouillon depuis { $n } jours
}
tasks-care-records = Ouverts depuis longtemps
tasks-care-record = { $n ->
    [one] Ouvert depuis { $n } jour
   *[other] Ouvert depuis { $n } jours
}
tasks-care-copies = Presque des copies
tasks-care-copy = Presque identique à : { $title }

note-agent = Envoyer à l'IA…
agent-title = Envoyer à l'IA
agent-to = À :
agent-yours = votre agent de code
agent-open = Ouvrir { $name }
agent-open-hover = L'agent s'ouvre dans sa propre fenêtre avec ce texte, et vous continuez là-bas
agent-here-hover = La réponse s'affiche à côté de la note
agent-stays = Cette IA tourne sur cet ordinateur. Le texte reste ici.
agent-leaves = Ce texte quitte votre ordinateur et va à un service en ligne.
agent-closed = Laissés de côté, car ces projets sont fermés à cette IA : { $projects }
agent-hint = Que doit faire l'IA ? Par exemple : trouve la cause de cette erreur
agent-exact = Voici le texte exact qui est envoyé. Les parties en couleur sont masquées. Sélectionnez plus de texte pour le masquer.
agent-hide = Masquer la sélection
agent-hide-hover = Masque le texte sélectionné partout dans l'envoi. Vos notes ne changent pas.
agent-unhide = Afficher à nouveau
agent-count = Masqué : { $secrets } secrets, { $names } noms. { $size } caractères.
agent-too-long = Le texte est trop long. Envoyez moins de notes.
agent-names-failed = Impossible de remplacer les noms, donc rien ne peut être envoyé : { $error }
agent-send = Envoyer
agent-sent = { $n ->
    [one] { $n } note envoyée à l'agent
   *[other] { $n } notes envoyées à l'agent
}
agent-no-terminal = Aucun terminal trouvé pour ouvrir l'agent
agent-asking = En attente de la réponse, { $secs } s
agent-stop = Arrêter
agent-answer = Réponse, avec les vrais noms. Une IA peut se tromper : vérifiez avant de l'utiliser.
agent-cut = La réponse était trop longue et s'arrête avant la fin.
agent-copy = Copier
agent-again = Demander à nouveau
ai-log = Ce que l'IA a lu
ai-yours = Votre IA
ai-yours-about = L'IA que syspad interroge quand vous appuyez sur Envoyer à l'IA. Rien n'est envoyé avant que vous voyiez le texte.
ai-ask = Interroger
ai-service-off = Aucune IA
ai-service-command = Autre programme
ai-service-key = { $name }, avec une clé d'API
ai-service-openai = OpenAI ou compatible, avec une clé d'API
ai-service-local = Modèle sur cet ordinateur (Ollama, llama.cpp)
ai-command = Commande
ai-command-hint = Lit la question sur son entrée et affiche la réponse
ai-address = Adresse
ai-key = Clé d'API
ai-key-hint = Collez une clé pour l'enregistrer
ai-key-hint-local = Seulement si votre serveur en demande une
ai-key-keep = Enregistrer la clé
ai-key-keep-hover = La clé va dans le gestionnaire de mots de passe du système, jamais dans un fichier
ai-key-forget = Retirer la clé
ai-key-stored = La clé est dans le gestionnaire de mots de passe.
ai-key-session = Il n'y a pas de gestionnaire de mots de passe ici. La clé est gardée jusqu'à la fermeture de syspad.
ai-key-forgotten = La clé a été retirée.
ai-key-failed = Le gestionnaire de mots de passe n'a pas retiré la clé.
ai-model = Modèle
ai-model-hint = Nom du modèle
ai-model-hint-program = Vide pour le modèle habituel
ai-models = Lister les modèles
ai-models-hover = Demande au service quels modèles il a. Aucune note n'est envoyée.
ai-models-pick = Choisir un modèle
ai-models-found = { $n ->
    [one] { $n } modèle trouvé
   *[other] { $n } modèles trouvés
}
ai-needs = Elle reçoit les notes des projets réglés sur : { $level }
ai-names = Remplacer les noms avant l'envoi
ai-names-hover = Hôtes, adresses et vos propres mots deviennent HOST-1 ou NAME-1, et reviennent dans la réponse
ai-words = Vos propres mots, comme des clients, un par ligne
ai-words-hint = Acme
ai-problem-off = Choisissez une IA dans IA et agents.
ai-problem-command = Saisissez la commande à lancer.
ai-problem-model = Choisissez un modèle.
ai-problem-address = L'adresse n'est pas valide. Elle ressemble à https://host/v1.
ai-problem-http = Cette adresse a besoin de https, sinon le texte pourrait être lu en chemin.
ai-problem-program = Le programme { $name } n'est pas installé.
ai-problem-no-key = Il n'y a pas de clé d'API. Enregistrez-en une dans IA et agents.
ai-problem-key = Le service n'a pas accepté la clé : { $error }
ai-problem-service = Le service a répondu avec l'erreur { $status } : { $error }
ai-problem-refused = L'IA a refusé de répondre à cela.
ai-problem-empty = L'IA n'a donné aucune réponse.
ai-problem-time = L'IA a mis trop de temps.
ai-problem-stopped = Arrêté
ai-problem-failed = Cela n'a pas marché : { $error }
proposals-title = Propositions
proposals-count-hover = Une IA veut écrire quelque chose. À voir ici
proposals-count = { $n ->
    [one] { $n } proposition
   *[other] { $n } propositions
}
proposals-none = Aucune proposition en attente.
proposal-previous = Précédente
proposal-next = Suivante
proposal-of = { $at } sur { $count }
proposal-new = Nouvelle note dans { $project }
proposal-edit = Modification de { $note }
proposal-from = De { $agent }, { $when }
proposal-gap = { $n ->
    [one] { $n } ligne sans changement
   *[other] { $n } lignes sans changement
}
proposal-more = { $n ->
    [one] { $n } autre ligne n'est pas affichée
   *[other] { $n } autres lignes ne sont pas affichées
}
proposal-check = Une IA peut se tromper : vérifiez avant d'accepter.
proposal-accept = Accepter
proposal-discard = Rejeter
proposal-moved = La note a changé depuis et cette proposition ne convient plus. Rejetez-la et redemandez à l'IA.
proposal-secret = Cette modification toucherait un secret, elle est donc impossible.
proposal-nothing = La note dit déjà cela.
proposal-unsaved = La note contient du texte non enregistré. Enregistrez-la d'abord.
proposal-changed = La note vient de changer. Regardez à nouveau les différences.
proposal-failed = Cela n'a pas fonctionné : { $error }
ask-what = Quoi
ask-task-ask = Poser une question sur la note
ask-task-explain = Expliquer la sélection
ask-task-review = Vérifier le changement
ask-task-metadata = Suggérer des métadonnées
ask-task-incident = Écrire un incident à partir d'un texte
ask-task-change = Écrire un changement à partir d'un texte
ask-task-procedure = Écrire une procédure à partir de l'incident
ask-task-handover = Écrire un rapport de passation
ask-first-explain = Explique ce texte.
ask-first-review = Vérifie ce changement avant qu'il soit fait.
ask-first-metadata = Suggère des métadonnées pour cette note.
ask-first-incident = Écris un incident à partir de ce texte.
ask-first-change = Écris un changement à partir de ce texte.
ask-first-procedure = Écris une procédure à partir de cet incident.
ask-first-handover = Écris un rapport de passation à partir de ces notes.
ask-paste = Texte à utiliser
ask-paste-hint = Collez ici des journaux, une discussion ou un e-mail
ask-project = Projet de la note
ask-days = Jours en arrière
ask-only = Projet
ask-all = Tous les projets
ask-nothing = Il n'y a pas de texte à envoyer.
ask-needs-ai = Il faut une IA qui répond dans syspad. Choisissez-en une dans IA et agents.
ask-saved = Mes demandes
ask-save = Enregistrer la demande…
ask-save-hover = Garde cette demande sous un nom. Elle se synchronise avec les notes
ask-remove = Supprimer la demande
ask-save-cancel = Ne pas enregistrer
ask-bar = Demander à l'IA
ask-bar-hover = Poser une question sur cette note, ou laisser une IA écrire un brouillon
answer-close = Fermer
answer-insert = Insérer dans la note
answer-insert-hover = Au curseur, ou à la fin. C'est vous qui enregistrez la note
answer-now = La note a : { $value }
answer-new = Jamais utilisé : { $values }
answer-apply = Appliquer
answer-apply-hover = Met les valeurs cochées dans les métadonnées. C'est vous qui enregistrez la note
answer-applied = Les métadonnées ont changé. Vérifiez-les et enregistrez la note.
answer-other-note = Ceci concerne une autre note. Ouvrez-la pour l'appliquer.
answer-no-metadata = La note n'a pas encore de métadonnées. Ajoutez-les d'abord.
answer-no-suggestions = L'IA n'a rien suggéré qui convienne. Voici sa réponse :
proposal-problems = Reste à corriger :
palette-ask = IA : { $name }
ask-choose = (choisir)
meaning-damaged = Le fichier téléchargé est endommagé. Réessayez.
meaning-title = Recherche par le sens
meaning-about = Trouve les notes par ce qu'elles disent, pas seulement par leurs mots : « plus de place » trouve « Disque plein » et parfois des notes dans une autre langue. Elle fonctionne sur cet ordinateur et aucun texte n'en sort.
meaning-needs = Il faut un modèle de langue de huggingface.co : un téléchargement de { $size } Mo.
meaning-download = Télécharger
meaning-arrived = { $now } sur { $all } Mo
meaning-use = Utiliser la recherche par le sens
meaning-reading = Lecture des notes : { $part } %
meaning-remove = Supprimer le modèle
meaning-remove-hover = Supprime le modèle et ce qu'il a noté sur vos notes. Les notes restent
meaning-failed = La recherche par le sens ne marche pas : { $error }
meaning-closest = Les plus proches par le sens d'abord
meaning-closest-hover = Les notes les plus proches de votre recherche, 20 au plus. Il y en a toujours une plus proche, même si aucune ne convient
meaning-on = Chercher par le sens
meaning-off = Chercher par les mots

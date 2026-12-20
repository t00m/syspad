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
editor-no-headings = Aucun titre
editor-empty-heading = (vide)
editor-copy-selection = Copier la sélection
editor-copy-note = Copier la note
editor-project = Projet
editor-project-hover = Projet de cette note. Vide : inconnu
editor-smaller = Texte plus petit
editor-larger = Texte plus grand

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

# Settings dialog.
settings-title = Ajustes
settings-language = Idioma
settings-language-system = Predeterminado del sistema
settings-this-computer = Este equipo
settings-this-folder = Esta carpeta de notas
settings-saved-in = Guardado en { $path }
settings-text-size = Tamaño del texto
settings-points-unit = pt
settings-font = Fuente
settings-default-font = Fuente predeterminada
settings-theme = Tema
settings-theme-system = Sistema
settings-theme-system-hover = Claro u oscuro, como el sistema
settings-theme-light = Claro
settings-theme-dark = Oscuro
settings-toc = Índice
settings-toc-check = Mostrar los títulos de la nota a la derecha
settings-line-numbers = Números de línea
settings-line-numbers-check = Numerar las líneas a la izquierda del editor
settings-sync = Sincronización
settings-sync-on = Activada
settings-sync-off = Desactivada
settings-sync-button = Sincronizar con git…
settings-sync-button-hover = Configurar, activar o desactivar la sincronización
settings-sync-every = Sincronizar cada
settings-minutes-unit = min
settings-sync-every-hover = Minutos entre dos sincronizaciones (de 1 a 1440)
settings-git-timeout = Tiempo límite de git
settings-seconds-unit = s
settings-git-timeout-hover = Segundos que puede durar una orden de git antes de que syspad la detenga (de 10 a 600)
settings-close = Cerrar
settings-restore = Restaurar valores predeterminados
settings-restore-hover = Todo salvo activar o desactivar la sincronización

# The ☰ menu.
menu-name = Menú
menu-hover = Copia de seguridad, restaurar, carpeta de notas, importar, sincronización con git, ajustes y ayuda
menu-backup = Copia de seguridad…
menu-restore = Restaurar…
menu-folder = Carpeta de notas…
menu-import = Importar archivos…
menu-register = Registrar tipos de archivo
menu-unregister = Quitar el registro de tipos de archivo
menu-sync = Sincronizar con git…
menu-sync-hover = Configurar la sincronización con git de la carpeta de notas, sincronizar ahora o desactivarla
menu-settings = Ajustes…
menu-settings-hover = El aspecto de syspad en este equipo y la sincronización con git de esta carpeta de notas
menu-help = Ayuda…
menu-help-hover = Cómo trabajar con syspad (F1)
menu-about = Acerca de syspad…

# Status bar.
status-lines = { $n ->
    [one] { $n } línea
   *[other] { $n } líneas
}

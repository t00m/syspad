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

# Editor: top bar, menus, go to line, outline, preview menu, project field.
editor-save = Guardar
editor-save-hover = Guardar (Ctrl+S)
editor-preview = Vista previa
editor-preview-hover = Vista previa (Ctrl+P)
editor-find = Buscar
editor-find-hover = Buscar en esta nota (Ctrl+G)
editor-run = Ejecutar
editor-run-hover = Ejecutar una orden e insertar su salida (Ctrl+R)
editor-text-hover = Tamaño del texto, tema y fuente
editor-outline = Esquema
editor-outline-hover = Esquema: títulos de la nota
editor-metadata = Metadatos
editor-metadata-hover = Metadatos (Ctrl+M)
editor-hint = Escribe o pega aquí
editor-copy = Copiar
editor-paste = Pegar
editor-paste-code = Pegar como bloque de código
editor-paste-code-hover = Pegar en un bloque de código, sin colores de terminal (Ctrl+Shift+V)
editor-lines = Líneas
editor-timestamp = Insertar marca de tiempo
editor-timeline = Insertar línea de cronología
editor-timeline-hover = Una línea `- HH:MM ` (Ctrl+T)
editor-run-command = Ejecutar orden…
editor-link = Enlazar a una nota…
editor-link-hover = Insertar un enlace a otra nota
editor-redact = Ocultar secretos
editor-redact-hover = Ocultar contraseñas, tokens y claves privadas de esta nota
editor-select-all = Seleccionar todo
editor-lines-hint = En las líneas seleccionadas, o en toda la nota si no hay nada seleccionado
editor-sort = Ordenar
editor-unique = Quitar duplicados
editor-reverse = Invertir
editor-trim = Quitar espacios finales
editor-duplicate = Duplicar
editor-delete = Borrar
editor-move-up = Subir
editor-move-down = Bajar
editor-no-secrets = No se encontraron secretos
editor-redacted = { $n ->
    [one] 1 secreto oculto. Revisa la nota y guárdala con Ctrl+S
   *[other] { $n } secretos ocultos. Revisa la nota y guárdala con Ctrl+S
}
editor-nothing-to-paste = Nada que pegar
editor-goto = Ir a la línea
editor-goto-hint = línea o línea:columna
editor-goto-error = Línea 1 a { $last }
editor-no-headings = Sin títulos
editor-empty-heading = (vacío)
editor-copy-selection = Copiar selección
editor-copy-note = Copiar nota
editor-project = Proyecto
editor-project-hover = Proyecto de esta nota. Vacío: desconocido
editor-smaller = Texto más pequeño
editor-larger = Texto más grande

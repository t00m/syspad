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

# Tabs, status bar, status messages, find bar, Run a command, drafts, Formatting toolbar, Table.
tabs-new-note = Nota nueva
tabs-not-saved-yet = Aún sin guardar
tabs-not-saved = { $name }, sin guardar
tabs-new-hover = Nota nueva (Ctrl+N)
tabs-close = Cerrar pestaña
cant-read = No se puede leer { $path }: { $error }
cant-open = No se puede abrir { $path }: { $error }
status-unclassified = Nota sin clasificar
status-words = { $n ->
    [one] 1 palabra
   *[other] { $n } palabras
}
status-characters = { $n ->
    [one] 1 carácter
   *[other] { $n } caracteres
}
status-position = Lín { $line }, Col { $column }
status-done = { $done }/{ $total } hechas
status-done-hover = Casillas marcadas de la lista de tareas
notes-count = { $n ->
    [one] 1 nota
   *[other] { $n } notas
}
repos-secret-address = La dirección remota de { $name } contiene un usuario o una contraseña, así que no se guarda
repos-cant-save = No se puede guardar la lista de repositorios en { $path }: { $error }
folder-now = Carpeta de notas: { $path }
folder-not-remembered = Se usa { $path }, pero no se puede recordar: { $error }
folder-shared = Carpeta de notas: { $path }. Otra ventana de syspad también la muestra
folder-missing = { $path } todavía no existe. El primer guardado lo crea
cant-write = No se puede escribir { $path }: { $error }
settings-cant-save = No se pueden guardar los ajustes en { $path }: { $error }
font-not-found = No se encuentra la fuente { $name }
font-not-found-default = No se encuentra la fuente { $name }, se usa la predeterminada
texts-cant-load = No se pueden cargar los textos en { $language }: { $error }
save-empty = Nada que guardar: la nota está vacía
save-changed = Otro programa cambió el archivo
save-cant = No se puede guardar en { $path }: { $error }
saved = Guardado { $name }
saved-no-bookmarks = Guardado, pero no se pudieron actualizar los marcadores: { $error }
saved-not-removed = Guardado, pero no se pudo quitar { $path }
duplicate-cant = No se puede duplicar { $name }: { $error }
duplicated = Duplicada como { $name }
bookmarks-cant-save = No se pueden guardar los marcadores: { $error }
bookmarks-cant-update = No se pueden actualizar los marcadores: { $error }
note-not-found = Nota no encontrada: { $name }
trash-cant = No se puede mover { $name } a la papelera: { $error }
trashed = { $name } movida a la papelera
trashed-many = { $n ->
    [one] 1 nota movida a la papelera
   *[other] { $n } notas movidas a la papelera
}
find-replaced-last = Reemplazada la última coincidencia
find-nothing-to-replace = No hay coincidencias que reemplazar
find-replaced = { $n ->
    [one] 1 coincidencia reemplazada
   *[other] { $n } coincidencias reemplazadas
}
find-hint = Buscar en esta nota
find-none = Sin coincidencias
find-position = { $at } de { $n }
find-count = { $n ->
    [one] 1 coincidencia
   *[other] { $n } coincidencias
}
find-previous = Coincidencia anterior (Shift+F3)
find-next = Coincidencia siguiente (F3)
find-close-hover = Cerrar la barra de búsqueda (Esc)
find-hide-replace = Ocultar la fila de reemplazo
find-replace-hover = Reemplazar coincidencias (Ctrl+H)
find-replace-toggle = Reemplazar…
find-with = Reemplazar por
find-replace = Reemplazar
find-replace-one-hover = Reemplazar esta coincidencia e ir a la siguiente (Enter)
find-replace-all = Reemplazar todo
find-replace-all-hover = Reemplazar todas las coincidencias de esta nota
close = Cerrar
cancel = Cancelar
run-cant = No se puede ejecutar { $shell }: { $error }
run-title = Ejecutar una orden
run-about = Se ejecuta en { $shell }, sin entrada y sin terminal. Las órdenes que piden una contraseña o necesitan un terminal, como top, no funcionan aquí.
run-about-home = Se ejecuta en { $shell } en { $home }, sin entrada y sin terminal. Las órdenes que piden una contraseña o necesitan un terminal, como top, no funcionan aquí.
run-hint = Orden, como df -h
run-stop = Detener
run-run = Ejecutar
run-running = Ejecutando, { $secs } s
run-ended = Terminó tras { $secs } s, { $ending }
run-ending-stopped = detenida
run-ending-code = código de salida { $code }
run-ending-signal = terminada por una señal
run-insert = Insertar en la nota
run-insert-hover = Insertar la orden, su código de salida y su salida en el cursor
run-hide-secrets = Ocultar secretos
run-stop-close = Detener y cerrar
drafts-title = Texto sin guardar encontrado
drafts-about = syspad se cerró antes de guardar este texto. Restaurar abre uno de ellos como nota sin guardar.
drafts-restore = Restaurar
drafts-discard = Descartar
drafts-discard-all = Descartar todo
drafts-later = Más tarde
drafts-later-hover = Guardarlos para el próximo inicio
format-bold = Negrita
format-italic = Cursiva
format-strike = Tachado
format-code = Código en línea
format-heading = Título
format-normal = Texto normal
format-heading-n = Título { $n }
format-bullet = Lista con viñetas
format-numbered = Lista numerada
format-task = Lista de tareas
format-quote = Cita
format-code-block = Bloque de código
format-plain = Sin lenguaje
format-code-block-plain = Bloque de código sin lenguaje
format-code-block-lang = Bloque de código { $lang }
format-table = Tabla
format-table-dots = Tabla…
format-link = Enlace
format-rule = Línea horizontal
format-admonition = Aviso
format-admonition-kind = Aviso { $kind }
format-horizontal = Horizontal
format-horizontal-hover = Cabeceras en la primera fila
format-vertical = Vertical
format-vertical-hover = Cabeceras en la primera columna
format-columns = Columnas
format-rows = Filas
format-range = { $name }: de 1 a { $max }
format-insert = Insertar

# Notes list, sidebar, views, note menu, Tasks, repositories, moving notes.
sidebar-selected = { $n ->
    [one] 1 seleccionada
   *[other] { $n } seleccionadas
}
sidebar-clear = Quitar selección
sidebar-search = Buscar notas
sidebar-project = Proyecto:
sidebar-all = Todos
sidebar-period = Periodo:
sidebar-older = { $n ->
    [one] 1 nota anterior ·
   *[other] { $n } notas anteriores ·
}
sidebar-show-all = Mostrar todas
sidebar-metadata = Metadatos:
sidebar-metadata-hover = Mostrar las notas cuyos metadatos tienen este valor
sidebar-is = es
sidebar-no-notes = No hay notas
period-recent = Recientes
period-year = Año
period-month = Mes
period-week = Semana
period-day = Día
view-name = Vista
view-notes = Notas
view-bookmarks = Marcadores
view-templates = Plantillas
view-attachments = Adjuntos
view-images = Imágenes
view-tasks = Tareas
repos-add = Añadir carpeta…
repos-add-hover = Elegir una carpeta de notas y añadirla a la lista
repos-manage = Gestionar repositorios…
repos-manage-hover = Renombrar, ordenar o quitar repositorios
repos-picker = Repositorio
repos-picker-hover = Repositorio de notas (Ctrl+Shift+O)
repos-title = Repositorios
repos-saved-in = Guardado en { $path }. Quitar un repositorio de la lista nunca borra sus archivos.
repos-name-of = Nombre de { $path }
repos-open = Abrir carpeta
repos-missing = La carpeta no existe
repos-remove = Quitar
repos-remove-hover = Quitarlo de la lista. Sus archivos se quedan
repos-in-use = La carpeta en uso se queda en la lista
repos-bad-name = Un nombre no puede estar vacío ni contener |
note-show = Mostrar en Notas
note-open = Abrir
note-edit = Editar
note-duplicate = Duplicar
note-retime = Cambiar marca de tiempo…
note-bookmark = Añadir marcador
note-unbookmark = Quitar marcador
note-export = Exportar…
note-export-html = Exportar como HTML…
note-trash = Mover a la papelera
note-move = Mover a otro repositorio
tasks-filter = Filtrar tareas
tasks-records = Registros abiertos
tasks-records-tip = Aquí aparece cada Change, Incident, Task o Meeting cuyo Status es New, Open, Draft o Planned.
tasks-boxes = Casillas abiertas
tasks-boxes-tip = Aquí aparecen las casillas `- [ ]` sin marcar de todas las notas.
tasks-open-box = Abrir la nota en esta casilla
transfer-no-bookmark = Movida { $name } a { $repo }, pero no se pudo mover su marcador: { $error }
transfer-exists = { $path } ya existe en { $repo }
transfer-cant = No se puede mover { $name } a { $repo }: { $error }
transfer-moved = { $name } movida a { $repo }
transfer-moved-many = { $n } notas movidas a { $repo }
transfer-secret = { $done }, sin commit allí: contiene un secreto
transfer-not-committed = { $done }, sin commit allí: { $error }
sidebar-choose = (elegir)
repos-not-found = no encontrada

# Dialogs: unsaved, conflict, trash, About, Change timestamp, links, templates, import.
unsaved-title = Cambios sin guardar
unsaved-text = Esta nota tiene cambios sin guardar.
save = Guardar
discard = Descartar
conflict-title = El archivo se cambió fuera de syspad
conflict-text = { $name } no es la versión que abriste.
conflict-both = Conservar ambos
conflict-both-hover = Guardar tu texto como nota nueva
conflict-mine = Conservar mi texto
conflict-mine-hover = Sobrescribir el archivo
conflict-load = Cargar el archivo
conflict-load-hover = Descartar tus cambios sin guardar
trash-ask-one = ¿Mover { $name } a la papelera? Puedes recuperarla desde .trash en la carpeta de notas.
trash-ask-many = ¿Mover { $n } notas a la papelera? Puedes recuperarlas desde .trash en la carpeta de notas.
trash-and-more = y { $n } más
trash-unsaved-one = Se perderán los cambios sin guardar de esta nota.
trash-unsaved-many = Se perderán los cambios sin guardar de la nota abierta.
about-version = Versión { $version }
about-tagline = Un bloc de notas Markdown para administradores de sistemas.
about-text = Toma notas rápidas: números, órdenes, textos largos y código. Cada nota es un archivo .md normal con el nombre de su marca de tiempo y su proyecto.
about-portable = Un único archivo portable para Windows y Linux. Nada que instalar.
about-website = Sitio web
about-downloads = Descargas
about-releases = Versiones
about-author = Autor
about-license = Licencia
retime-title = Cambiar marca de tiempo
retime-label = Marca de tiempo:
retime-help = YYYY-MM-DD HH:MM:SS. El archivo cambia de nombre; su texto no cambia.
retime-change = Cambiar
retime-bad-form = Usa el formato YYYY-MM-DD HH:MM:SS
retime-cant = No se puede cambiar la marca de tiempo de { $name }: { $error }
retime-renamed = { $old } renombrada a { $new }
retime-no-bookmarks = Marca de tiempo cambiada, pero no se pudieron actualizar los marcadores: { $error }
links-updated = enlaces actualizados en { $notes }
links-skipped = enlaces de { $notes } con texto sin guardar no actualizados
links-failed = no se pueden actualizar los enlaces en { $error }
templates-cant-read = No se pueden leer las plantillas: { $error }
templates-cant-add = No se pueden añadir las plantillas predeterminadas: { $error }
templates-cant-open = No se puede abrir la plantilla { $name }: { $error }
templates-save-first = Guarda o cancela esta plantilla antes de cerrar syspad
templates-new = Nueva plantilla
templates-none = No hay plantillas. Una plantilla es el texto con el que empieza una nota nueva.
templates-click = Haz clic en una plantilla para empezar una nota nueva.
templates-edit = Editar plantilla
templates-trash-hover = Mover la plantilla a la papelera
templates-name = Nombre:
templates-hint = Texto con el que empieza una nota nueva
templates-fills = Una nota nueva rellena { $names }
templates-save = Guardar plantilla
templates-saved = Plantilla { $name } guardada
templates-choose = Elegir una plantilla
templates-free = Estilo libre
templates-trash-ask = ¿Mover la plantilla { $name } a la papelera? Puedes recuperarla desde .trash en la carpeta de notas.
templates-trashed = Plantilla { $name } movida a la papelera
templates-cant-trash = No se puede mover la plantilla { $name } a la papelera: { $error }
import-pick = Importar archivos
attach-pick = Añadir adjuntos
import-title = Importar
file-types-title = Tipos de archivo
ok = Aceptar

# Files dialog, Attachments and Images, preview buttons.
files-cant-back-up = No se puede hacer la copia de seguridad: { $error }
files-backed-up = { $n ->
    [one] 1 archivo copiado en { $path }
   *[other] { $n } archivos copiados en { $path }
}
files-cant-export = No se puede exportar: { $error }
files-exported = { $notes } exportadas a { $path }
files-no-note = No hay ninguna nota que exportar
files-exported-html = { $path } exportado. Imprímelo desde el navegador para obtener un PDF
files-cant-restore = No se puede restaurar: { $error }
files-restored = { $n ->
    [one] 1 archivo restaurado
   *[other] { $n } archivos restaurados
}
files-restored-both = , { $n } junto a una versión distinta
files-restored-same = . { $n } ya estaban
files-cant-use = No se puede usar { $path }: { $error }
files-no-dialog = El diálogo de archivos del sistema no está disponible. Escribe la ruta
files-backup-title = Copia de seguridad de las notas
files-backup-text = Guarda todas las notas, plantillas y marcadores en un archivo zip. La papelera no se incluye.
files-backup-button = Hacer copia
files-restore-title = Restaurar notas
files-restore-text = Añade las notas de una copia a esta carpeta de notas. No se borra ni se sobrescribe nada: si una nota es distinta, se conservan las dos versiones.
files-restore-button = Restaurar
files-folder-title = Carpeta de notas
files-folder-text = syspad lee y guarda las notas aquí, ahora y en las próximas sesiones. Tus notas no se mueven.
files-folder-button = Usar esta carpeta
files-export-note-title = Exportar nota
files-export-note-text = Guarda una copia de la nota como archivo Markdown.
files-export-notes-title = Exportar notas
files-export-notes-text = Guarda una copia de las notas seleccionadas en un archivo zip.
files-export-button = Exportar
files-html-title = Exportar como HTML
files-html-text = Guarda la nota como una sola página web, con sus imágenes dentro. Un navegador la muestra y la imprime como PDF.
files-hint-restore = Una copia .zip o una carpeta
files-hint-path = Ruta completa
files-browse = Examinar…
files-choose-zip = Elegir zip…
files-choose-folder = Elegir carpeta…
files-default-folder = Carpeta predeterminada
files-default-folder-hover = Donde syspad guarda las notas si no eliges nada
files-replace-ask = { $path } ya existe. ¿Reemplazarlo?
files-replace = Reemplazar
files-full-path = Indica una ruta completa
attach-cant-read = { $kind ->
    [image] No se pueden leer las imágenes: { $error }
   *[attachment] No se pueden leer los adjuntos: { $error }
}
attach-not-found = { $kind ->
    [image] Imagen no encontrada: { $name }
   *[attachment] Adjunto no encontrado: { $name }
}
attach-cant-add = No se puede añadir { $name }: { $error }
attach-added = { $name } añadido
attach-added-attachments = { $n } adjuntos añadidos
attach-added-images = { $n } imágenes añadidas
attach-added-files = { $n } archivos añadidos
attach-copied = Copiado { $link }
attach-add-hover = { $kind ->
    [image] Copiar archivos a la carpeta de imágenes, 10 MB como máximo cada uno. Las imágenes van a resources/images y el resto a resources/attachments
   *[attachment] Copiar archivos a la carpeta de adjuntos, 10 MB como máximo cada uno. Las imágenes van a resources/images y el resto a resources/attachments
}
attach-add = { $kind ->
    [image] + Añadir imagen
   *[attachment] + Añadir adjunto
}
attach-search = { $kind ->
    [image] Buscar imágenes
   *[attachment] Buscar adjuntos
}
attach-none = { $kind ->
    [image] No hay imágenes
   *[attachment] No hay adjuntos
}
attach-no-match = { $kind ->
    [image] Ninguna imagen coincide
   *[attachment] Ningún adjunto coincide
}
attach-click = Haz clic en un archivo para copiar su enlace.
attach-open = Abrir con su programa
attach-rename = { $kind ->
    [image] Renombrar imagen
   *[attachment] Renombrar adjunto
}
attach-trash-hover = { $kind ->
    [image] Mover la imagen a la papelera
   *[attachment] Mover el adjunto a la papelera
}
attach-copy-link = Copiar su enlace
attach-files = { $n } archivos
attach-add-as = Añadir { $what } como
attach-as-attachments = Adjuntos
attach-as-attachments-hover = Copiarlos tal cual: las imágenes a resources/images y el resto a resources/attachments
attach-as-notes = Notas
attach-as-notes-hover = Importar los archivos de texto como notas nuevas
attach-rename-title = { $kind ->
    [image] Renombrar imagen
   *[attachment] Renombrar adjunto
}
attach-links-stay = Los enlaces al nombre anterior en las notas no cambian.
attach-rename-button = Renombrar
attach-renamed = { $old } renombrado a { $new }
attach-trash-ask = { $kind ->
    [image] ¿Mover la imagen { $name } a la papelera? Puedes recuperarla desde .trash en la carpeta de notas.
   *[attachment] ¿Mover el adjunto { $name } a la papelera? Puedes recuperarlo desde .trash en la carpeta de notas.
}
attach-trashed = { $kind ->
    [image] Imagen { $name } movida a la papelera
   *[attachment] Adjunto { $name } movido a la papelera
}
attach-cant-trash = { $kind ->
    [image] No se puede mover la imagen { $name } a la papelera: { $error }
   *[attachment] No se puede mover el adjunto { $name } a la papelera: { $error }
}
preview-open = Abrir { $name }
preview-undone = Marcar como no hecha
preview-done = Marcar como hecha
preview-copy = Copiar
preview-copy-block = Copiar este bloque de código
preview-copy-commands = Copiar las órdenes, sin prompts ni salida

# Metadata panel.
meta-title = Metadatos de la nota
meta-none = Esta nota no tiene metadatos.
meta-preview-off = Desactiva la vista previa para añadirlos.
meta-about = Los metadatos describen la nota con propiedades como Author, Category, Product y Tag. syspad sigue para ellos las reglas de KB4IT.
meta-kind = Tipo de nota:
meta-add = Añadir metadatos
meta-add-hover = Añade al principio de la nota las propiedades que KB4IT necesita
meta-kind-procedure = Procedimiento operativo, runbook o comprobación periódica
meta-kind-note = Concepto, contexto, comparación u observación
meta-kind-post = Entrada de blog, anuncio o artículo
meta-kind-report = Informe de estado, análisis o capacidad con hallazgos
meta-kind-change = Registro de un cambio planificado o realizado
meta-kind-incident = Registro de una interrupción o degradación de un servicio
meta-kind-task = Registro de una tarea que seguir hasta terminarla
meta-kind-meeting = Acta de una reunión, revisión o debate
meta-required = Todo documento KB4IT la necesita
meta-now = Ahora
meta-now-hover = La fecha de hoy; un registro también recibe la hora
meta-remove = Quitar { $key }
meta-hint-summary = Una frase: para qué sirve la nota.
meta-hint-tag = palabras, en minúsculas
meta-hint-list = Separados por comas
meta-add-property = Añadir propiedad:
meta-property-hint = Nombre, como OS o SID
meta-add-button = Añadir
meta-ok = ✔ Los metadatos siguen las reglas de KB4IT
meta-checks = Comprobaciones: { $rules } pendientes, { $tips } consejos
meta-fix-all = Corregir todo
meta-fix-all-hover = Aplica todas las correcciones de abajo. Ctrl+Z en el editor las deshace
meta-tip = Consejo:

# Metadata checks and fixes. Property names and values stay as KB4IT writes them.
check-repeated = { $key } aparece { $n } veces. KB4IT se queda con la última
fix-keep-last = Dejar la última { $key }
check-unused = { $key } ya no se usa
fix-remove = Quitar { $key }
check-title = El título va en un encabezado #, no en una propiedad Title
fix-to-heading = Pasarlo a un encabezado #
check-write-name = Escribe { $name }, no { $key }
fix-rename = Renombrar a { $name }
check-spaces = "{ $key }": los nombres de propiedad no llevan espacios
check-capital = Los nombres de propiedad empiezan con mayúscula: { $name }
check-missing = Falta { $key }
check-empty = { $key } está vacía
fix-set = Poner { $key }: { $value }
check-one-value = { $key } admite un solo valor
check-write-value = Escribe { $key }: { $value }
check-old-category = Category: { $value } es la forma antigua. Usa Category: { $category } y WorkType: { $worktype }
fix-set-pair = Poner Category: { $category }, WorkType: { $worktype }
check-near-status = Status: { $value } no es un valor conocido. { $near } se acerca
check-template = Category: Template no se usa en las reglas de kb4itdoc
check-unknown = { $value } no es un { $key } conocido. Usa uno de: { $list }
check-record-pair = Un Record va con WorkType Change, Incident o Task
check-minutes-pair = Minutes va con WorkType Meeting
check-knowledge-pair = Category { $category } va con WorkType Knowledge
check-record-doctype = Los registros usan DocType Reference
check-priority = Un { $kind } lleva Priority
check-date = Date { $value } no es YYYY-MM-DD, YYYY-MM-DD HH:MM ni YYYY-MM-DD HH:MM:SS
check-summary-line = El Summary cabe en una línea
fix-join = Unirlo en una línea
check-summary-period = Termina el Summary con un punto
fix-period = Añadir el punto
check-summary-words = El Summary tiene { $n } palabras. Apunta a entre 10 y 25
check-summary-title = El Summary repite el título. Di para qué sirve la nota
check-dash = { $key } tiene una raya
fix-comma = Usar una coma
check-placeholder = { $value } en { $key } es un relleno. Pon un valor real
check-tags-lower = Las etiquetas van en minúsculas
fix-lower = Pasarlas a minúsculas
check-both = { $value } está en { $first } y en { $key }. Déjalo en la más específica
check-tag-taken = { $value } ya está en { $key }. Un valor va en una sola propiedad
fix-remove-tag = Quitar { $value } de Tag
check-tag-product = { $value } parece un producto. Ponlo en Product o Database
check-database = { $value } es una base de datos: va en Database, no en Product
fix-move = Mover { $value } a { $key }
check-os = OS contiene Linux, Windows o Unix. { $value } va en Product
check-slash = Las rutas de Filesystem no terminan en barra
fix-slashes = Quitar las barras
check-order = Las propiedades van en orden alfabético
fix-sort = Ordenarlas
check-add-title = Añade un encabezado # Título después de los metadatos
check-blank-line = Deja una línea en blanco entre los metadatos y el título
fix-blank-line = Arreglar la línea en blanco
check-start-title = Empieza la nota con un encabezado # Título después de los metadatos
fix-first-line = Convertir la primera línea en el título

# Sync window, status bar and git errors.
sync-on = La sincronización con git está activada
sync-off = La sincronización con git está desactivada
sync-not-committed = Sin commit { $file }: { $error }
sync-conflict-kept = Conflicto de sincronización: tu versión de { $file } se guardó como { $copy }
sync-fix-done = Corrección hecha: sincronizando
sync-fix-failed = La corrección falló: { $error }
sync-hint-address = Comprueba la dirección, que el repositorio existe y que tu cuenta tiene acceso.
sync-login = syspad no puede escribir una contraseña para git. Usa una clave SSH con una dirección como git@github.com:tu/notas.git, o un credential helper de git para direcciones https. Con SSH, conéctate una vez en un terminal (ssh -T git@github.com) para aceptar la clave del servidor. En un terminal, git ls-remote DIRECCIÓN debe funcionar sin preguntas.
sync-inside-repo = Sus commits irían a ese repositorio. Elige otra carpeta de notas en ☰ > Carpeta de notas…, o guarda tus notas en una carpeta que no esté dentro de un repositorio git y conéctala aquí.
sync-private = Las notas se envían a este servidor. Usa un repositorio privado: las notas pueden contener contraseñas y nombres de máquinas.
sync-title = Sincronizar con git
sync-intro = syspad hace commit de cada nota guardada con git y sincroniza la carpeta de notas con un repositorio en un servidor: al arrancar syspad, cada { $minutes } minutos y cuando pulsas Sincronizar ahora.
sync-notes-folder = Carpeta de notas: { $path }
sync-quit-text = Termina el { $busy } inacabado. Tus archivos, tus commits y cualquier autostash se quedan como están. Después syspad sincroniza.
sync-delete-file = Borrar { $file }
sync-lock-text = Quita el archivo de bloqueo. Hazlo solo cuando ningún otro programa git use la carpeta de notas.
sync-identity-text = Pone el nombre y el correo de tus commits solo para esta carpeta de notas.
sync-set-identity = Poner nombre y correo
sync-name = Nombre
sync-email = Correo
sync-run-fix-ask = ¿Aplicar esta corrección?
sync-run-fix = Aplicar corrección
sync-checking = Comprobando git y la carpeta de notas…
sync-no-git = git no está instalado
sync-install-git = syspad sincroniza con el programa git de este equipo. Instala git y vuelve a comprobar:
sync-check-again = Comprobar de nuevo
sync-server = Servidor: { $url }, rama { $branch }
sync-is-off = La sincronización está desactivada
sync-turn-on = Activar sincronización
sync-is-on = La sincronización está activada
sync-syncing = Sincronizando…
sync-not-synced = Sin sincronizar: { $error }
sync-last = Última sincronización { $at }
sync-now = Sincronizar ahora
sync-turn-off = Desactivar sincronización
sync-turn-off-hover = Dejar de hacer commits y de sincronizar; el repositorio se queda como está
sync-why = Por qué: { $why }
sync-how = Cómo arreglarlo:
sync-git-output = Salida de git
sync-copy-details = Copiar detalles
sync-copy-details-hover = Copiar este informe, sin contraseñas, para pedir ayuda. Se copia en inglés.
sync-retry = Reintentar sincronización
sync-quit = Terminar el { $busy } inacabado
sync-remove-lock = Quitar archivo de bloqueo
sync-lock-recent = El archivo de bloqueo es reciente ({ $s } s): puede que un programa git aún lo use.
sync-not-connected = La carpeta de notas aún no está conectada a un servidor
sync-step-1 = 1. Crea un repositorio privado vacío en tu servidor git. En GitHub: New repository, Private, sin README. También sirve un repositorio con las notas de otro equipo.
sync-step-2 = 2. Este equipo debe llegar al servidor sin contraseña:
sync-step-3 = 3. Dirección del repositorio:
sync-step-4 = 4. Tu nombre y correo, para los commits:
sync-connect-text = Conectar convierte la carpeta de notas en un repositorio git si no lo es, hace commit de sus notas y las sincroniza. Las notas que ya estén en el servidor llegan a la carpeta.
sync-connect = Conectar
sync-connecting = Conectando…
sync-kept-local = { $name } se queda en este equipo hasta que se vuelva a guardar
sync-cant-redact = No se puede ocultar el secreto de { $name }: { $error }
sync-secret-title = Posible secreto en { $name }: sin commit
sync-secret-text = Un secreto enviado llega al servidor y a cada copia del repositorio.
sync-redact = Ocultar y hacer commit
sync-redact-hover = Sustituir cada secreto por [REDACTED] y hacer commit
sync-commit-anyway = Hacer commit de todos modos
sync-keep-local = Dejar en local
sync-keep-local-hover = Sin commit; volver a preguntar en el próximo guardado
sync-status-error = ⚠ Sin sincronizar
sync-click-fix = Haz clic para ver qué hacer
sync-status-syncing = 🔄 Sincronizando…
sync-status-syncing-hover = Trayendo y enviando las notas
sync-status-synced = ✔ Sincronizado { $at }
sync-status-synced-hover = Notas sincronizadas con el servidor a las { $at }. Próxima sincronización en { $minutes } min.
sync-click-change = Haz clic para sincronizar ahora o cambiar la sincronización
git-missing = No se encuentra git: instala git para sincronizar las notas
git-not-repo = No es un repositorio git: { $path }
git-inside = La carpeta de notas { $dir } está dentro del repositorio git { $top }. syspad solo sincroniza una carpeta que sea un repositorio propio
git-no-upstream = La rama { $branch } no tiene upstream: ejecuta git push -u una vez
git-busy = El repositorio necesita atención: { $state }
git-stopped = Sincronización detenida: resuelve el conflicto en { $files } con git
git-detached = No hay ninguna rama activa: HEAD está separado
git-open = { $n ->
    [one] { $file } está abierto en otro programa
   *[other] { $n } archivos están abiertos en otros programas
}
git-timed-out = git { $cmd } superó el tiempo límite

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
tabs-close-all = Cerrar todas las pestañas
tabs-close-left = Cerrar pestañas a la izquierda
tabs-close-right = Cerrar pestañas a la derecha
switcher-button = { $n } notas abiertas
copied-text = Copiado: { $text }
cant-read = No se puede leer { $path }: { $error }
note-gone = { $path } ya no existe. Ctrl+S lo vuelve a escribir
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
find-invalid = Patrón no válido
find-regex-on = Buscar con una expresión regular
find-regex-off = Buscar texto normal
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
sidebar-expand = Expandir todo
sidebar-collapse = Contraer todo
sidebar-as-list = Mostrar como lista
sidebar-as-tree = Mostrar como árbol
sidebar-metadata = Metadatos:
sidebar-metadata-hover = Mostrar las notas cuyos metadatos tienen este valor. Los filtros se suman.
sidebar-is = es
sidebar-filter-remove = Quitar este filtro
sidebar-filter-clear = Quitar todos los filtros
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
view-searches = Búsquedas guardadas
searches-save = Guardar búsqueda
searches-save-hover = Guardar esta búsqueda, proyecto, periodo y filtros de metadatos con un nombre
searches-name = Nombre:
searches-name-hint = Cambios RHEL abiertos
searches-save-button = Guardar
searches-saved = Búsqueda "{ $name }" guardada
searches-cant-save = No se pueden guardar las búsquedas: { $error }
searches-project = proyecto { $project }
searches-none = Aún no hay búsquedas guardadas. En la vista Notas, filtra la lista y pulsa Guardar búsqueda.
searches-remove = Quitar esta búsqueda guardada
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
note-copy-path = Copiar ruta del archivo
note-copy-name = Copiar nombre del archivo
note-export = Exportar…
note-export-mdzip = Exportar como MDZip…
note-export-html = Exportar como HTML…
note-trash = Mover a la papelera
note-move = Mover a otro repositorio
tasks-filter = Filtrar tareas
tasks-due = Vencimientos
tasks-due-today = Vence hoy
tasks-due-on = Vence el { $day }
tasks-due-count = { $n ->
    [one] 1 registro vence
   *[other] { $n } registros vencen
}
tasks-due-count-hover = Registros que vencen hoy o ya vencidos. Pulsa para ver la vista Tareas.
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
about-tagline = Un editor Markdown para administradores de sistemas.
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
sidebar-set-project = Asignar proyecto…
sidebar-copy-paths = Copiar rutas de los archivos
set-project-title = Asignar el proyecto de { $n } notas
set-project-hint = Escribe un proyecto o elige uno
set-project-help = Las notas conservan su texto y su fecha. Sus archivos llevan el nuevo proyecto en el nombre.
set-project-set = Asignar
set-project-done =
    { $n ->
        [one] 1 nota tiene ahora
       *[other] { $n } notas tienen ahora
    } el proyecto { $project }
set-project-cant = No se puede dar el nuevo proyecto a { $name }: { $error }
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
templates-name-taken = Ya hay una plantilla llamada { $name }
templates-give-name = Dale un nombre a la plantilla
templates-empty = La plantilla está vacía
templates-changed-elsewhere = Otro programa cambió esta plantilla. Cancela y ábrela de nuevo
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
files-no-file-name = la ruta necesita un nombre de archivo
files-exists = { $path } ya existe
files-nothing-to-export = no hay notas que exportar
files-nothing-to-back-up = no hay notas que copiar
files-no-notes-in = no se encontraron notas en { $path }
mdz-bad-path = El archivo comprimido tiene un nombre de archivo no seguro: { $path }
mdz-duplicate-path = El archivo comprimido tiene dos archivos llamados { $path }
mdz-path-conflict = El archivo comprimido tiene { $path } como archivo y como carpeta
mdz-not-zip = { $path } no es un archivo ZIP o está dañado: { $error }
mdz-encrypted = El archivo comprimido tiene un archivo cifrado: { $path }
mdz-method = El archivo comprimido guarda { $path } de una forma que syspad no puede leer
mdz-too-many = El archivo comprimido tiene más de { $max } archivos
mdz-too-large = El archivo comprimido ocupa más de { $max } MB descomprimido
mdz-too-tight = El archivo comprimido comprime { $path } demasiado para ser seguro
mdz-too-big = { $path } en el archivo comprimido ocupa más de { $max } bytes
mdz-symlink = un enlace simbólico, no se sigue
mdz-bad-manifest = El manifest.json del archivo comprimido no es válido: { $error }
mdz-version = El archivo comprimido necesita MDZip { $version }, más nuevo de lo que syspad puede leer
mdz-mode = El archivo comprimido tiene un modo que syspad no conoce: { $mode }
mdz-entry-point = El punto de entrada de manifest.json no es un nombre de archivo
mdz-entry-point-invalid = El manifest.json indica { $path } como página inicial, que no es una ruta válida de un archivo Markdown. Revisa las notas antes de importarlas
mdz-entry-point-missing = El manifest.json indica { $path } como página inicial, pero no está en el archivo comprimido. Revisa las notas antes de importarlas
mdz-default-title = Notas de syspad, del { $from } al { $to }
mdz-default-title-day = Notas de syspad, { $date }
mdz-index-intro = Notas exportadas desde syspad el { $date }, de la más reciente a la más antigua.
mdz-readme-what = Este archivo es un paquete MDZip: notas en Markdown y los archivos que usan, en un único archivo ZIP.
mdz-readme-start = Empieza por index.md: lista todas las notas, de la más reciente a la más antigua, con un enlace a cada una.
mdz-readme-open-title = Cómo abrirlo
mdz-readme-open = Es un archivo ZIP, así que cualquier herramienta de descompresión lo abre. Después abre los archivos .md con un editor o visor de Markdown. syspad lo importa con Importar archivos.
mdz-readme-agents = AGENTS.md explica el formato y las convenciones de las notas, para agentes de IA y herramientas.
mdz-readme-more = Más información
mdz-readme-spec = Especificación de MDZip
mdz-readme-site = Web de MDZip
mdz-readme-syspad = syspad, el editor que escribió este archivo
mdz-report-same = { $name } ya está en la carpeta de notas, con el mismo texto
mdz-report-too-big = { $path } ocupa más de { $max } MB y no se importa
mdz-report-not-text = { $path } no es texto UTF-8 y no se importa
mdz-report-skipped = { $path }: { $why }
mdz-report-document = El archivo comprimido es un documento en partes: cada parte será una nota.
mdz-report-hidden = { $path } es un archivo oculto y no se importa
mdz-report-links-out = Enlaces que apuntan fuera del archivo comprimido y se quedan como están: { $count }
mdz-import-title = Importar { $name }
mdz-project = Proyecto
mdz-tab-notes = Notas ({ $n })
mdz-tab-support = Archivos de apoyo ({ $n })
mdz-tab-resources = Recursos ({ $n })
mdz-tab-report = Informe ({ $n })
mdz-view = Mostrar
mdz-hide = Ocultar
mdz-reused = ya está en la carpeta de notas
mdz-nothing = Nada que informar.
mdz-support-hint = Estos archivos describen el archivo comprimido. Marca uno para importarlo como nota, junto a las demás.
mdz-import = Importar
mdz-imported = Importadas { $notes } y { $files } desde { $name }
mdz-from-file-name = conserva su nombre
mdz-from-front-matter = fecha de los metadatos
mdz-from-manifest = fecha del manifiesto
mdz-from-entry = fecha del archivo en el comprimido
mdz-from-now = fecha de la importación
mdz-from-notes = junto a la nota más reciente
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
files-mdzip-title = Exportar como MDZip
files-mdzip-text = Guarda las notas, con las imágenes y adjuntos que enlazan, en un archivo MDZip (.mdz) que otros programas y herramientas de IA pueden leer.
files-mdzip-name = Título
files-mdzip-exported = Exportadas { $notes } y { $files } a { $path }
files-mdzip-links-out = Enlaces a notas que no están en la exportación: { $n }.
files-mdzip-missing = No encontrados, se quedan fuera: { $names }.
files-mdzip-secrets = Secretos encontrados: { $secrets }, en { $notes }. El archivo puede guardarlos como [REDACTED].
files-mdzip-hide = Exportar con los secretos ocultos
files-mdzip-as-is = Exportar tal cual
mdz-files-count = { $n ->
    [one] 1 imagen o adjunto
   *[other] { $n } imágenes y adjuntos
}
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
attach-pasted = Imagen pegada: { $name }
paste-name-not-kept = pero no se pudo recordar su nombre para la próxima vez: { $error }
attach-cant-paste = No se puede pegar la imagen: { $error }
attach-is-folder = es una carpeta
attach-too-big = mayor de 10 MB
attach-no-name = el archivo no tiene un nombre que se pueda usar
attach-bad-picture = la imagen no tiene el tamaño correcto
attach-give-name = { $kind ->
    [image] Dale un nombre a la imagen
   *[attachment] Dale un nombre al adjunto
}
attach-name-taken = { $kind ->
    [image] Ya hay una imagen llamada { $name }
   *[attachment] Ya hay un adjunto llamado { $name }
}
paste-title = Pegar imagen
paste-alt = Texto alternativo:
paste-alt-help = Qué muestra la imagen, para quien no puede verla. Si se deja vacío, se usa el nombre del archivo.
paste-button = Pegar
paste-taken = Ya hay una imagen llamada { $name }
paste-bad-name = Dale otro nombre a la imagen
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
preview-linked-from = Enlazada desde
html-metadata = Metadatos
preview-undone = Marcar como no hecha
preview-done = Marcar como hecha
preview-copy = Copiar
preview-copy-block = Copiar este bloque de código
preview-copy-commands = Copiar las órdenes, sin prompts ni salida
preview-run = Ejecutar
preview-run-hover = Ejecutar estos comandos y poner su salida debajo del bloque

# Metadata panel.
meta-title = Metadatos de la nota
meta-none = Esta nota no tiene metadatos.
meta-preview-off = Pulsa Editar para añadirlos.
meta-edit = Editar
meta-edit-hover = Editar los metadatos aquí. La nota sigue en la vista previa.
meta-done = Hecho
meta-done-hover = Mostrar los metadatos para leer
meta-filter-hover = Mostrar las notas cuyo { $key } es { $value }. Los filtros se suman.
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
check-date = { $key } { $value } no es YYYY-MM-DD, YYYY-MM-DD HH:MM ni YYYY-MM-DD HH:MM:SS
check-close = Cierra los metadatos con ---, no con ...
fix-close = Escribir ---
check-line = KB4IT no puede leer esta línea: { $line }. Dejaría la nota fuera del sitio
check-unreadable = KB4IT no puede leer { $key } tal como está. Dejaría la nota fuera del sitio
fix-rewrite = Escribir { $key } de nuevo con las comillas correctas
check-only-signs = { $value } en { $key } no tiene letras ni cifras. KB4IT dejaría la nota fuera del sitio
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

# Problem reports of a failed sync. git commands stay as typed.
problem-retry = Pulsa Reintentar sincronización.
problem-sync-now = Pulsa Sincronizar ahora.
problem-online = Comprueba que este equipo tiene conexión, y que está en la VPN si el servidor es interno.
problem-detached-title = No hay ninguna rama activa
problem-detached-why = HEAD está separado: la carpeta de notas no está en una rama, así que syspad no sabe adónde enviar. Lo provoca un git checkout de un commit o de una etiqueta.
problem-detached-step-1 = Mira dónde estás con git log --oneline -5.
problem-detached-step-2 = Si hiciste aquí commits que quieres conservar, ponles nombre antes: git branch keep-these
problem-detached-step-3 = Vuelve a tu rama: git switch main (o el nombre de tu rama).
problem-open-why = Un programa que tiene el archivo abierto, como Excel, Word o LibreOffice, lo bloquea. git no puede cambiar un archivo bloqueado, así que syspad no empezó el pull.
problem-open-close = Guarda y cierra { $file } en el programa que lo tiene abierto.
problem-open-owner = Si { $file } no está abierto en ningún sitio, borra { $owner }: un programa lo dejó al cerrarse.
problem-conflict-title = Conflicto en { $files }
problem-conflict-why = El servidor y este equipo cambiaron estos archivos, y syspad solo une por sí mismo las dos versiones de una nota. Deshizo el pull, así que nada queda a medias; tus commits están a salvo.
problem-conflict-step-pull = En un terminal en la carpeta de notas, haz pull con merge: git pull --no-rebase
problem-conflict-step-file = Para { $file }: conserva la versión del servidor con git checkout --theirs -- { $file }, o la tuya con git checkout --ours -- { $file }. Después ejecuta git add -- { $file }
problem-conflict-step-both = Para conservar las dos versiones, copia la tuya fuera de la carpeta de notas antes de elegir la del servidor.
problem-conflict-step-finish = Termina con git commit --no-edit y pulsa Reintentar sincronización.
problem-upstream-why = La rama { $branch } no sigue a ninguna rama del servidor, así que syspad no sabe adónde enviar.
problem-upstream-step-connect = Conecta la carpeta en ☰ > Sincronizar con git…
problem-upstream-step-push = O en un terminal en la carpeta de notas, ejecuta una vez: git push -u origin { $branch }
problem-timeout-why = git { $cmd } no terminó dentro del tiempo límite. Puede deberse a una red lenta, un repositorio grande o un servidor que no responde.
problem-timeout-step-raise = Para un servidor lento o un repositorio grande, sube git_timeout (10 a 600 segundos) en ☰ > Ajustes…
problem-auth-title = El servidor rechazó tu acceso
problem-auth-why = git no pudo entrar en el servidor, y syspad no puede escribir una contraseña por él. El acceso falta, es incorrecto o caducó, o tu cuenta no tiene acceso al repositorio.
problem-auth-step-fetch = Abre un terminal en la carpeta de notas y ejecuta git fetch. Debe funcionar sin preguntar nada.
problem-auth-step-https = Para una dirección https, guarda el acceso en un credential helper. En Windows lo hace Git Credential Manager: ejecuta git fetch una vez e inicia sesión.
problem-auth-step-ssh = Para una dirección SSH, carga tu clave en el agente SSH y compruébala con ssh -T git@{ $host }.
problem-auth-step-access = Comprueba que tu cuenta todavía puede abrir el repositorio en el servidor.
problem-cert-title = El certificado del servidor no es de confianza
problem-cert-why = git no confía en el certificado del servidor. Los servidores de empresa suelen usar un certificado de la autoridad propia de la empresa, que git no conoce.
problem-cert-step-schannel = Haz que git use el almacén de certificados de Windows, que conoce la autoridad de la empresa: git config --global http.sslBackend schannel
problem-cert-step-cainfo = O consigue el certificado de la autoridad de la empresa como archivo .pem y ejecuta: git config --global http.sslCAInfo RUTA-AL-ARCHIVO.pem
problem-cert-step-verify = Nunca desactives http.sslVerify: cualquiera en la red podría leer tus notas.
problem-network-title = No se puede llegar a { $host }
problem-network-why = git no pudo conectar con { $host }. Este equipo no tiene conexión, la VPN está desactivada o el servidor está caído.
problem-network-step-ls = En un terminal, git ls-remote { $url } debe responder.
problem-network-step-next = La próxima sincronización programada lo vuelve a intentar, o pulsa Reintentar sincronización.
problem-rejected-title = El servidor rechazó el push
problem-protected-why = La rama { $branch } está protegida en el servidor: tu cuenta no puede enviar a ella.
problem-protected-step-ask = Pide al administrador del servidor que te deje enviar a { $branch }, o que la desproteja.
problem-protected-step-retry = Pulsa Reintentar sincronización cuando esté hecho. Tus commits se quedan en este equipo hasta entonces.
problem-newer-why = El servidor tiene commits más nuevos que este equipo: otro equipo envió entre el pull y el push.
problem-newer-step = Pulsa Reintentar sincronización: primero trae los commits nuevos y después envía.
problem-identity-title = git no conoce tu nombre ni tu correo
problem-identity-why = git escribe un nombre y un correo en cada commit, y no tiene ninguno para este repositorio.
problem-identity-step-name = En un terminal en la carpeta de notas, ejecuta: git config user.name "Tu Nombre"
problem-identity-step-email = Después ejecuta: git config user.email tu@example.com
problem-identity-step-save = Vuelve a guardar la nota, o pulsa Reintentar sincronización.
problem-lock-title = Otro programa git está usando el repositorio
problem-lock-why = git encontró el archivo de bloqueo { $file }. Existe mientras se ejecuta una orden git, y se queda si una falló de golpe.
problem-lock-step-close = Cierra otros programas que usen git en la carpeta de notas: un terminal, un editor, TortoiseGit.
problem-lock-step-delete = Si no se ejecuta ninguno, borra { $file }.
problem-unknown-title = git { $cmd } falló
problem-unknown-why = syspad no conoce este error de git: { $error }. La salida completa está en Salida de git.
problem-unknown-step-read = Lee la salida de git de abajo; a menudo dice qué hacer.
problem-unknown-step-copy = Pulsa Copiar detalles e incluye el texto cuando pidas ayuda.
problem-stash-why = Tus cambios sin commit de una sincronización fallida están guardados en el stash de git.
problem-stash-step = Mira esos cambios con git stash show -p { $id }, y recupéralos con git stash pop { $id } cuando la sincronización funcione.
problem-your-branch = tu rama
problem-leftover-title = Un git { $busy } inacabado bloquea la sincronización
problem-leftover-why = La carpeta de notas está en medio de un git { $busy }: una sincronización o una orden git se detuvo antes de terminar. syspad no sincroniza hasta que acabe.
problem-leftover-on-branch = HEAD está en la rama { $branch }, así que el { $busy } no dejó nada a medias en ella.
problem-leftover-detached = HEAD está separado: el { $busy } se detuvo a medias y { $branch } sigue apuntando a donde empezó.
problem-leftover-changed = Estos archivos tienen cambios sin commit: { $files }.
problem-leftover-autostash = El { $busy } también guarda un autostash: cambios apartados antes de empezar.
problem-leftover-step-quit = En un terminal en la carpeta de notas, ejecuta: git { $busy } --quit. Termina el { $busy } y conserva tus archivos, tus commits y cualquier autostash.
problem-leftover-step-compare = Compara dónde está HEAD con tu rama: git log --oneline -5 y git log --oneline -5 { $branch }
problem-leftover-step-finish = Para terminar el { $busy }: arregla los archivos que nombra git status, haz git add de ellos y ejecuta git { $busy } --continue.
problem-leftover-step-drop = Para descartarlo: git { $busy } --abort. Deja { $branch } como estaba y restablece los archivos seguidos que cambiaron, así que haz copia de ellos antes.
problem-leftover-step-pop = Si después git stash list muestra una entrada autostash, recupera tus cambios con git stash pop.
problem-some-files = algunos archivos
problem-abort-title = git no pudo deshacer el { $busy } fallido
problem-abort-why = El pull falló, y el git { $busy } --abort que syspad ejecuta después también falló: git no pudo escribir { $files }. El { $busy } sigue sin terminar, así que la sincronización sigue bloqueada.
problem-abort-step-close = Cierra el programa que tiene { $file } abierto, como Excel para un archivo .xlsx. Windows no deja a git cambiar un archivo abierto.
problem-abort-step-check = Comprueba que ningún programa tiene { $files } abierto y que puedes escribirlo.
problem-abort-step-quit = En un terminal en la carpeta de notas, ejecuta: git { $busy } --quit. Conserva tus archivos, tus commits y cualquier autostash.
problem-abort-step-abort = En un terminal en la carpeta de notas, ejecuta: git { $busy } --abort. Deja tu rama como antes de la sincronización; después git stash list muestra cualquier autostash.
problem-backup-step = Antes de nada, haz copia de estos archivos en una carpeta fuera de la carpeta de notas: { $files }

# Command palette and quick open.
palette-save = Guardar
palette-new-note = Nueva nota
palette-retime = Cambiar marca de tiempo…
palette-export-html = Exportar como HTML…
palette-close-tab = Cerrar pestaña
palette-next-tab = Pestaña siguiente
palette-previous-tab = Pestaña anterior
palette-open-notes = Lista de notas abiertas
palette-preview = Vista previa
palette-find = Buscar en esta nota
palette-replace = Reemplazar en esta nota
palette-search = Buscar notas
palette-project = Ir al campo de proyecto
palette-goto-line = Ir a la línea
palette-run = Ejecutar orden…
palette-metadata = Metadatos de la nota
palette-outline = Esquema (índice)
palette-copy = Copiar
palette-paste = Pegar
palette-paste-code = Pegar como bloque de código
palette-timestamp = Insertar marca de tiempo
palette-timeline = Insertar línea de cronología
palette-redact = Ocultar secretos
palette-link = Enlazar a una nota…
palette-select-all = Seleccionar todo
palette-lines = Líneas: { $name }
palette-back-up = Copia de seguridad…
palette-restore = Restaurar…
palette-folder = Carpeta de notas…
palette-import = Importar archivos…
palette-file-types = Registrar o quitar tipos de archivo
palette-sync = Sincronizar con git…
palette-settings = Ajustes…
palette-help = Ayuda…
palette-about = Acerca de syspad…
palette-rescan = Volver a leer la carpeta de notas
palette-quick-open = Abrir una nota rápido
palette-view = Vista: { $name }
palette-format = Formato: { $name }
palette-repository = Repositorio: { $name }
palette-move = Mover a otro repositorio: { $name }
palette-title = Paleta de órdenes
palette-hint = Escribe unas letras de una acción
palette-empty = Ninguna acción coincide
palette-quick-title = Apertura rápida
palette-link-title = Enlazar a una nota
palette-note-hint = Escribe unas letras de un título o proyecto
palette-no-note = Ninguna nota coincide

# Month and day names, period labels.
month-1 = enero
month-2 = febrero
month-3 = marzo
month-4 = abril
month-5 = mayo
month-6 = junio
month-7 = julio
month-8 = agosto
month-9 = septiembre
month-10 = octubre
month-11 = noviembre
month-12 = diciembre
month-short-1 = ene
month-short-2 = feb
month-short-3 = mar
month-short-4 = abr
month-short-5 = may
month-short-6 = jun
month-short-7 = jul
month-short-8 = ago
month-short-9 = sept
month-short-10 = oct
month-short-11 = nov
month-short-12 = dic
weekday-1 = lunes
weekday-2 = martes
weekday-3 = miércoles
weekday-4 = jueves
weekday-5 = viernes
weekday-6 = sábado
weekday-7 = domingo
weekday-short-1 = lun
weekday-short-2 = mar
weekday-short-3 = mié
weekday-short-4 = jue
weekday-short-5 = vie
weekday-short-6 = sáb
weekday-short-7 = dom
weekday-min-1 = lu
weekday-min-2 = ma
weekday-min-3 = mi
weekday-min-4 = ju
weekday-min-5 = vi
weekday-min-6 = sá
weekday-min-7 = do
date-month-year = { $month } de { $year }
date-short = { $day } { $month }
date-short-year = { $day } { $month } { $year }
date-long = { $weekday }, { $day } { $month } { $year }
period-week-label = Semana { $week }, { $year } ({ $from } a { $to })
period-week-plain = Semana { $week }, { $year }

# Import messages and the last texts of the window. The command line gets the English ones.
import-cant-save = no se puede guardar en { $dir }: { $error }
import-bad-utf8 = no es UTF-8 válido, bytes erróneos sustituidos
import-secrets-hidden = { $n ->
    [one] 1 secreto oculto
   *[other] { $n } secretos ocultos
}
import-check-note = { $hidden }, revisa la nota
import-cant-read = no se puede leer: { $error }
import-not-found = archivo no encontrado
import-too-big = mayor de 5 MB, no importado
import-folder = es una carpeta, no importada
import-binary = archivo binario, no importado
help-title = Ayuda de syspad
help-about = Acerca de syspad
save-first = Guarda antes la nota
filter-zip = Archivo zip
filter-web = Página web
filter-md = Archivo Markdown
filter-mdz = Archivo MDZip
meta-start-change = Iniciar un cambio
meta-start-change-hover = Inicia un registro de cambio que ejecuta este procedimiento
palette-start-change = Iniciar un cambio desde este procedimiento
meta-change-started = Registro de cambio iniciado. Guárdalo para conservarlo.

# Mermaid diagrams in the preview
preview-diagram = Diagrama
preview-diagram-error = No se puede dibujar este diagrama: { $reason }

run-terminal = Ejecutar en terminal
run-terminal-hover = Ejecutar en la ventana de terminal, para órdenes que piden una contraseña o necesitan una pantalla. La salida se queda allí.
templates-not-found = No hay ninguna plantilla llamada { $name }
outside-file = Archivo externo
outside-not-a-file = no es un archivo normal
outside-too-big = ocupa más de 5 MB
outside-not-text = no es texto UTF-8
outside-no-pictures = Las imágenes solo se pueden pegar en notas

status-saved = Guardada
status-unsaved = Sin guardar
status-note-time = Hora de la nota: { $time }
day-today = Hoy
day-yesterday = Ayer
day-other = { $weekday }, { $date }
tasks-late = { $n ->
    [one] 1 día de retraso
   *[other] { $n } días de retraso
}
tasks-due-in = { $n ->
    [one] Vence mañana
   *[other] Vence en { $n } días
}
ticket-priority = Prioridad { $value }
ticket-steps = { $n ->
    [one] { $done } de 1 paso hecho
   *[other] { $done } de { $n } pasos hechos
}
editor-fold = { $n ->
    [one] 1 línea de metadatos
   *[other] { $n } líneas de metadatos
}
editor-fold-hover = Mostrar u ocultar el bloque de metadatos en el editor
empty-folder = Esta carpeta aún no tiene notas.
empty-new = Escribir una nota
empty-other = Elegir otra carpeta…

menu-ai = IA y agentes…
menu-ai-hover = Qué proyectos puede leer una IA y cómo conectar un agente
ai-title = IA y agentes
ai-about = Una IA no lee nada hasta que le abras aquí un proyecto. Los secretos conocidos siempre se ocultan. Estas opciones se quedan en este equipo y no se sincronizan.
ai-projects = Proyectos
ai-default = Proyectos sin elección
ai-default-hover = También vale para los proyectos nuevos
ai-closed = Cerrado
ai-local = IA en este equipo
ai-remote = También IA en línea
ai-as-above = Como arriba ({ $level })
ai-notes = { $n ->
    [one] { $n } nota
   *[other] { $n } notas
}
ai-connect = Conectar un agente
ai-connect-about = Un agente puede buscar y leer las notas de los proyectos abiertos. No puede cambiarlas. Copia el comando y ejecútalo una vez en un terminal.
ai-connect-local = La IA del agente funciona en este equipo
ai-connect-local-hover = Entonces lee también los proyectos abiertos solo a una IA en este equipo
ai-connect-other = otro agente (JSON)
ai-copy-for = Copiar para { $name }
ai-copied-command = Copiado. Ejecuta el comando en un terminal y reinicia el agente.
ai-copied-json = Copiado. Pégalo en los ajustes MCP del agente.
ai-guide = Escribir AGENTS.md
ai-guide-hover = Un archivo en la carpeta de notas que explica a los agentes cómo son las notas
ai-guide-done = AGENTS.md está en la carpeta de notas
ai-guide-yours = La carpeta de notas tiene un AGENTS.md tuyo. No se ha cambiado.
ai-cant-save = No se puede guardar: { $error }
ai-limits = Un agente que pueda leer archivos o ejecutar comandos en este equipo también puede leer las notas sin Syspad. Estas opciones no lo impiden.
ai-log-empty = Nada todavía.
preview-similar = Incidentes parecidos
tasks-care = Necesitan atención
tasks-care-drafts = Borradores antiguos
tasks-care-draft = { $n ->
    [one] Borrador desde hace { $n } día
   *[other] Borrador desde hace { $n } días
}
tasks-care-records = Abiertos hace mucho
tasks-care-record = { $n ->
    [one] Abierto desde hace { $n } día
   *[other] Abierto desde hace { $n } días
}
tasks-care-copies = Casi copias
tasks-care-copy = Casi igual que: { $title }

note-agent = Enviar a la IA…
agent-title = Enviar a la IA
agent-to = Para:
agent-yours = tu agente de programación
agent-open = Abrir { $name }
agent-open-hover = El agente se abre en su propia ventana con este texto y sigues allí
agent-here-hover = La respuesta se muestra junto a la nota
agent-stays = Esta IA funciona en este equipo. El texto se queda aquí.
agent-leaves = Este texto sale de tu equipo y va a un servicio en línea.
agent-closed = No se incluyen, porque estos proyectos están cerrados para esta IA: { $projects }
agent-hint = ¿Qué debe hacer la IA? Por ejemplo: busca la causa de este error
agent-exact = Este es el texto exacto que se envía. Las partes en color están ocultas. Selecciona más texto para ocultarlo.
agent-hide = Ocultar selección
agent-hide-hover = Oculta el texto seleccionado en todo lo que se envía. Tus notas no cambian.
agent-unhide = Mostrar de nuevo
agent-count = Oculto: { $secrets } secretos, { $names } nombres. { $size } caracteres.
agent-too-long = El texto es demasiado largo. Envía menos notas.
agent-names-failed = No se pueden reemplazar los nombres, así que no se puede enviar nada: { $error }
agent-send = Enviar
agent-sent = { $n ->
    [one] { $n } nota enviada al agente
   *[other] { $n } notas enviadas al agente
}
agent-no-terminal = No se encontró un terminal donde abrir el agente
agent-asking = Esperando la respuesta, { $secs } s
agent-stop = Detener
agent-answer = Respuesta, con los nombres reales. Una IA puede equivocarse: compruébala antes de usarla.
agent-cut = La respuesta era demasiado larga y termina antes de tiempo.
agent-copy = Copiar
agent-again = Preguntar de nuevo
ai-log = Lo que ha leído la IA
ai-yours = Tu IA
ai-yours-about = La IA a la que pregunta syspad cuando pulsas Enviar a la IA. No se envía nada antes de que veas el texto.
ai-ask = Preguntar a
ai-service-off = Ninguna IA
ai-service-command = Otro programa
ai-service-key = { $name }, con una clave de API
ai-service-openai = OpenAI o compatible, con una clave de API
ai-service-local = Modelo en este equipo (Ollama, llama.cpp)
ai-command = Comando
ai-command-hint = Lee la pregunta de su entrada y escribe la respuesta
ai-address = Dirección
ai-key = Clave de API
ai-key-hint = Pega una clave para guardarla
ai-key-hint-local = Solo si tu servidor la pide
ai-key-keep = Guardar clave
ai-key-keep-hover = La clave va al almacén de contraseñas del sistema, nunca a un archivo
ai-key-forget = Quitar clave
ai-key-stored = La clave está en el almacén de contraseñas.
ai-key-session = Aquí no hay almacén de contraseñas. La clave se conserva hasta que se cierre syspad.
ai-key-forgotten = Se quitó la clave.
ai-key-failed = El almacén de contraseñas no quitó la clave.
ai-model = Modelo
ai-model-hint = Nombre del modelo
ai-model-hint-program = Vacío para el habitual
ai-models = Listar modelos
ai-models-hover = Pregunta al servicio qué modelos tiene. No se envía ninguna nota.
ai-models-pick = Elige un modelo
ai-models-found = { $n ->
    [one] { $n } modelo encontrado
   *[other] { $n } modelos encontrados
}
ai-needs = Recibe notas de proyectos con el nivel: { $level }
ai-names = Reemplazar nombres antes de enviar
ai-names-hover = Equipos, direcciones y tus propias palabras pasan a ser HOST-1 o NAME-1, y vuelven en la respuesta
ai-words = Tus propias palabras, como clientes, una por línea
ai-words-hint = Acme
ai-problem-off = Elige una IA en IA y agentes.
ai-problem-command = Escribe el comando que se ejecutará.
ai-problem-model = Elige un modelo.
ai-problem-address = La dirección no es válida. Tiene la forma https://host/v1.
ai-problem-http = Esta dirección necesita https, o el texto podría leerse en el camino.
ai-problem-program = El programa { $name } no está instalado.
ai-problem-no-key = No hay clave de API. Guarda una en IA y agentes.
ai-problem-key = El servicio no aceptó la clave: { $error }
ai-problem-service = El servicio respondió con el error { $status }: { $error }
ai-problem-refused = La IA no quiso responder a esto.
ai-problem-empty = La IA no dio respuesta.
ai-problem-time = La IA tardó demasiado.
ai-problem-stopped = Detenido
ai-problem-failed = No funcionó: { $error }
proposals-title = Propuestas
proposals-count-hover = Una IA quiere escribir algo. Míralo aquí
proposals-count = { $n ->
    [one] { $n } propuesta
   *[other] { $n } propuestas
}
proposals-none = No hay propuestas pendientes.
proposal-previous = Anterior
proposal-next = Siguiente
proposal-of = { $at } de { $count }
proposal-new = Nota nueva en { $project }
proposal-edit = Cambio en { $note }
proposal-from = De { $agent }, { $when }
proposal-gap = { $n ->
    [one] { $n } línea sin cambios
   *[other] { $n } líneas sin cambios
}
proposal-more = { $n ->
    [one] { $n } línea más no se muestra
   *[other] { $n } líneas más no se muestran
}
proposal-check = Una IA puede equivocarse: revísalo antes de aceptarlo.
proposal-accept = Aceptar
proposal-discard = Descartar
proposal-moved = La nota ha cambiado y esta propuesta ya no encaja. Descártala y pregunta otra vez a la IA.
proposal-secret = Este cambio tocaría un secreto, así que no se puede hacer.
proposal-nothing = La nota ya dice esto.
proposal-unsaved = La nota tiene texto sin guardar. Guárdala primero.
proposal-changed = La nota acaba de cambiar. Mira otra vez las diferencias.
proposal-failed = No ha funcionado: { $error }
ask-what = Qué
ask-task-ask = Preguntar sobre la nota
ask-task-explain = Explicar la selección
ask-task-review = Revisar el cambio
ask-task-metadata = Sugerir metadatos
ask-task-incident = Escribir un incidente a partir de un texto
ask-task-change = Escribir un cambio a partir de un texto
ask-task-procedure = Escribir un procedimiento a partir del incidente
ask-task-handover = Escribir un informe de traspaso
ask-first-explain = Explica este texto.
ask-first-review = Revisa este cambio antes de hacerlo.
ask-first-metadata = Sugiere metadatos para esta nota.
ask-first-incident = Escribe un incidente a partir de este texto.
ask-first-change = Escribe un cambio a partir de este texto.
ask-first-procedure = Escribe un procedimiento a partir de este incidente.
ask-first-handover = Escribe un informe de traspaso a partir de estas notas.
ask-paste = Texto que se usa
ask-paste-hint = Pega aquí registros, un chat o un correo
ask-project = Proyecto de la nota
ask-days = Días atrás
ask-only = Proyecto
ask-all = Todos los proyectos
ask-nothing = No hay texto que enviar.
ask-needs-ai = Esto necesita una IA que responda en syspad. Elige una en IA y agentes.
ask-saved = Mis peticiones
ask-save = Guardar petición…
ask-save-hover = Guarda esta petición con un nombre. Se sincroniza con las notas
ask-remove = Quitar petición
ask-save-cancel = No guardar
ask-bar = Preguntar a la IA
ask-bar-hover = Pregunta sobre esta nota, o deja que una IA escriba un borrador
answer-close = Cerrar
answer-insert = Insertar en la nota
answer-insert-hover = En el cursor, o al final. La nota la guardas tú
answer-now = La nota tiene: { $value }
answer-new = Sin usar hasta ahora: { $values }
answer-apply = Aplicar
answer-apply-hover = Pone los valores marcados en los metadatos. La nota la guardas tú
answer-applied = Los metadatos han cambiado. Revísalos y guarda la nota.
answer-other-note = Esto es sobre otra nota. Abre esa nota para aplicarlo.
answer-no-metadata = La nota aún no tiene metadatos. Añádelos primero y luego aplica.
answer-no-suggestions = La IA no ha sugerido nada que encaje. Esta es su respuesta:
proposal-problems = Queda por corregir:
palette-ask = IA: { $name }
ask-choose = (elegir)
meaning-damaged = El archivo descargado está dañado. Inténtalo de nuevo.
meaning-title = Buscar por significado
meaning-about = Encuentra notas por lo que dicen, no solo por sus palabras: «sin espacio libre» encuentra «Disco lleno» y, a veces, notas en otro idioma. Funciona en este equipo y ningún texto sale de él.
meaning-needs = Necesita un modelo de lenguaje de huggingface.co: una descarga de { $size } MB.
meaning-download = Descargar
meaning-arrived = { $now } de { $all } MB
meaning-use = Usar la búsqueda por significado
meaning-reading = Leyendo las notas: { $part } %
meaning-remove = Quitar el modelo
meaning-remove-hover = Borra el modelo y lo que anotó sobre tus notas. Las notas se quedan
meaning-failed = La búsqueda por significado no funciona: { $error }
meaning-closest = Primero las de significado más cercano
meaning-closest-hover = Las notas más cercanas a tu búsqueda, 20 como mucho. Siempre hay una más cercana, aunque ninguna encaje
meaning-on = Buscar por significado
meaning-off = Buscar por palabras

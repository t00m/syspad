# Settings dialog.
settings-title = Configurações
settings-language = Idioma
settings-language-system = Padrão do sistema
settings-this-computer = Este computador
settings-this-folder = Esta pasta de notas
settings-saved-in = Salvo em { $path }
settings-text-size = Tamanho do texto
settings-points-unit = pt
settings-font = Fonte
settings-default-font = Fonte padrão
settings-theme = Tema
settings-theme-system = Sistema
settings-theme-system-hover = Claro ou escuro, como o sistema
settings-theme-light = Claro
settings-theme-dark = Escuro
settings-toc = Sumário
settings-toc-check = Mostrar os títulos da nota à direita
settings-line-numbers = Números de linha
settings-line-numbers-check = Numerar as linhas à esquerda do editor
settings-sync = Sincronização
settings-sync-on = Ativada
settings-sync-off = Desativada
settings-sync-button = Sincronizar com git…
settings-sync-button-hover = Configurar, ativar ou desativar a sincronização
settings-sync-every = Sincronizar a cada
settings-minutes-unit = min
settings-sync-every-hover = Minutos entre duas sincronizações (de 1 a 1440)
settings-git-timeout = Tempo limite do git
settings-seconds-unit = s
settings-git-timeout-hover = Segundos que um comando git pode durar antes de o syspad pará-lo (de 10 a 600)
settings-close = Fechar
settings-restore = Restaurar padrões
settings-restore-hover = Tudo, exceto ativar ou desativar a sincronização

# The ☰ menu.
menu-name = Menu
menu-hover = Backup, restauração, pasta de notas, importação, sincronização com git, configurações e ajuda
menu-backup = Fazer backup…
menu-restore = Restaurar…
menu-folder = Pasta de notas…
menu-import = Importar arquivos…
menu-register = Registrar tipos de arquivo
menu-unregister = Cancelar registro de tipos de arquivo
menu-sync = Sincronizar com git…
menu-sync-hover = Configurar a sincronização com git da pasta de notas, sincronizar agora ou desativá-la
menu-settings = Configurações…
menu-settings-hover = A aparência do syspad neste computador e a sincronização com git desta pasta de notas
menu-help = Ajuda…
menu-help-hover = Como trabalhar com o syspad (F1)
menu-about = Sobre o syspad…

# Status bar.
status-lines = { $n ->
    [one] { $n } linha
   *[other] { $n } linhas
}

# Editor: top bar, menus, go to line, outline, preview menu, project field.
editor-save = Salvar
editor-save-hover = Salvar (Ctrl+S)
editor-preview = Visualizar
editor-preview-hover = Visualizar (Ctrl+P)
editor-find = Localizar
editor-find-hover = Localizar nesta nota (Ctrl+G)
editor-run = Executar
editor-run-hover = Executar um comando e inserir sua saída (Ctrl+R)
editor-text-hover = Tamanho do texto, tema e fonte
editor-outline = Estrutura
editor-outline-hover = Estrutura: títulos da nota
editor-metadata = Metadados
editor-metadata-hover = Metadados (Ctrl+M)
editor-hint = Digite ou cole aqui
editor-copy = Copiar
editor-paste = Colar
editor-paste-code = Colar como bloco de código
editor-paste-code-hover = Colar em um bloco de código, sem as cores do terminal (Ctrl+Shift+V)
editor-lines = Linhas
editor-timestamp = Inserir data e hora
editor-timeline = Inserir linha de cronologia
editor-timeline-hover = Uma linha `- HH:MM ` (Ctrl+T)
editor-run-command = Executar comando…
editor-link = Link para nota…
editor-link-hover = Inserir um link para outra nota
editor-redact = Ocultar segredos
editor-redact-hover = Ocultar senhas, tokens e chaves privadas desta nota
editor-select-all = Selecionar tudo
editor-lines-hint = Nas linhas selecionadas, ou na nota inteira quando nada está selecionado
editor-sort = Ordenar
editor-unique = Remover duplicadas
editor-reverse = Inverter
editor-trim = Remover espaços finais
editor-duplicate = Duplicar
editor-delete = Excluir
editor-move-up = Mover para cima
editor-move-down = Mover para baixo
editor-no-secrets = Nenhum segredo encontrado
editor-redacted = { $n ->
    [one] 1 segredo oculto. Confira a nota e salve com Ctrl+S
   *[other] { $n } segredos ocultos. Confira a nota e salve com Ctrl+S
}
editor-nothing-to-paste = Nada para colar
editor-goto = Ir para a linha
editor-goto-hint = linha ou linha:coluna
editor-goto-error = Linha 1 a { $last }
editor-empty-heading = (vazio)
editor-copy-selection = Copiar seleção
editor-copy-note = Copiar nota
editor-project = Projeto
editor-project-hover = Projeto desta nota. Vazio: desconhecido
editor-smaller = Texto menor
editor-larger = Texto maior

# Tabs, status bar, status messages, find bar, Run a command, drafts, Formatting toolbar, Table.
tabs-new-note = Nova nota
tabs-not-saved-yet = Ainda não salva
tabs-not-saved = { $name }, não salva
tabs-new-hover = Nova nota (Ctrl+N)
tabs-close = Fechar aba
tabs-close-all = Fechar todas as abas
tabs-close-left = Fechar abas à esquerda
tabs-close-right = Fechar abas à direita
switcher-button = { $n } notas abertas
copied-text = Copiado: { $text }
cant-read = Não é possível ler { $path }: { $error }
note-gone = { $path } não existe mais. Ctrl+S o grava de novo
cant-open = Não é possível abrir { $path }: { $error }
status-unclassified = Nota ainda não classificada
status-words = { $n ->
    [one] 1 palavra
   *[other] { $n } palavras
}
status-characters = { $n ->
    [one] 1 caractere
   *[other] { $n } caracteres
}
status-position = Ln { $line }, Col { $column }
status-done = { $done }/{ $total } feitas
status-done-hover = Caixas marcadas da lista de tarefas
notes-count = { $n ->
    [one] 1 nota
   *[other] { $n } notas
}
repos-secret-address = O endereço remoto de { $name } contém um usuário ou uma senha, por isso não é guardado
repos-cant-save = Não é possível salvar a lista de repositórios em { $path }: { $error }
folder-now = Pasta de notas: { $path }
folder-not-remembered = Usando { $path }, mas não é possível lembrá-lo: { $error }
folder-shared = Pasta de notas: { $path }. Outra janela do syspad também a mostra
folder-missing = { $path } ainda não existe. O primeiro salvamento o cria
cant-write = Não é possível gravar { $path }: { $error }
settings-cant-save = Não é possível salvar as configurações em { $path }: { $error }
font-not-found = Fonte { $name } não encontrada
font-not-found-default = Fonte { $name } não encontrada, usando a padrão
texts-cant-load = Não é possível carregar os textos em { $language }: { $error }
save-empty = Nada para salvar: a nota está vazia
save-changed = O arquivo foi alterado por outro programa
save-cant = Não é possível salvar em { $path }: { $error }
saved = { $name } salvo
saved-no-bookmarks = Salvo, mas não foi possível atualizar os favoritos: { $error }
saved-not-removed = Salvo, mas não foi possível remover { $path }
duplicate-cant = Não é possível duplicar { $name }: { $error }
duplicated = Duplicada como { $name }
bookmarks-cant-save = Não é possível salvar os favoritos: { $error }
bookmarks-cant-update = Não é possível atualizar os favoritos: { $error }
note-not-found = Nota não encontrada: { $name }
trash-cant = Não é possível mover { $name } para a lixeira: { $error }
trashed = { $name } movida para a lixeira
trashed-many = { $n ->
    [one] 1 nota movida para a lixeira
   *[other] { $n } notas movidas para a lixeira
}
find-replaced-last = Última ocorrência substituída
find-nothing-to-replace = Nenhuma ocorrência para substituir
find-replaced = { $n ->
    [one] 1 ocorrência substituída
   *[other] { $n } ocorrências substituídas
}
find-hint = Localizar nesta nota
find-none = Nenhuma ocorrência
find-invalid = Padrão inválido
find-regex-on = Localizar com uma expressão regular
find-regex-off = Localizar texto simples
find-position = { $at } de { $n }
find-count = { $n ->
    [one] 1 ocorrência
   *[other] { $n } ocorrências
}
find-previous = Ocorrência anterior (Shift+F3)
find-next = Próxima ocorrência (F3)
find-close-hover = Fechar a barra de busca (Esc)
find-hide-replace = Ocultar a linha de substituição
find-replace-hover = Substituir ocorrências (Ctrl+H)
find-replace-toggle = Substituir…
find-with = Substituir por
find-replace = Substituir
find-replace-one-hover = Substituir esta ocorrência e ir para a próxima (Enter)
find-replace-all = Substituir tudo
find-replace-all-hover = Substituir todas as ocorrências desta nota
close = Fechar
cancel = Cancelar
run-cant = Não é possível executar { $shell }: { $error }
run-title = Executar um comando
run-about = Executa em { $shell }, sem entrada e sem terminal. Comandos que pedem senha ou precisam de um terminal, como top, não funcionam aqui.
run-about-home = Executa em { $shell } em { $home }, sem entrada e sem terminal. Comandos que pedem senha ou precisam de um terminal, como top, não funcionam aqui.
run-hint = Comando, como df -h
run-stop = Parar
run-run = Executar
run-running = Executando, { $secs } s
run-ended = Terminou após { $secs } s, { $ending }
run-ending-stopped = parado
run-ending-code = código de saída { $code }
run-ending-signal = encerrado por um sinal
run-insert = Inserir na nota
run-insert-hover = Inserir o comando, seu código de saída e sua saída no cursor
run-hide-secrets = Ocultar segredos
run-stop-close = Parar e fechar
drafts-title = Texto não salvo encontrado
drafts-about = O syspad fechou antes de salvar este texto. Restaurar abre um deles como nota não salva.
drafts-restore = Restaurar
drafts-discard = Descartar
drafts-discard-all = Descartar tudo
drafts-later = Mais tarde
drafts-later-hover = Mantê-los para a próxima inicialização
format-bold = Negrito
format-italic = Itálico
format-strike = Tachado
format-code = Código em linha
format-heading = Título
format-normal = Texto normal
format-heading-n = Título { $n }
format-bullet = Lista com marcadores
format-numbered = Lista numerada
format-task = Lista de tarefas
format-quote = Citação
format-code-block = Bloco de código
format-plain = Sem linguagem
format-code-block-plain = Bloco de código sem linguagem
format-code-block-lang = Bloco de código { $lang }
format-table = Tabela
format-table-dots = Tabela…
format-link = Link
format-rule = Linha horizontal
format-admonition = Aviso
format-admonition-kind = Aviso { $kind }
format-horizontal = Horizontal
format-horizontal-hover = Cabeçalhos na primeira linha
format-vertical = Vertical
format-vertical-hover = Cabeçalhos na primeira coluna
format-columns = Colunas
format-rows = Linhas
format-range = { $name }: de 1 a { $max }
format-insert = Inserir

# Notes list, sidebar, views, note menu, Tasks, repositories, moving notes.
sidebar-selected = { $n ->
    [one] 1 selecionada
   *[other] { $n } selecionadas
}
sidebar-clear = Limpar seleção
sidebar-search = Buscar notas
sidebar-project = Projeto:
sidebar-all = Todos
sidebar-period = Período:
sidebar-older = { $n ->
    [one] 1 nota mais antiga ·
   *[other] { $n } notas mais antigas ·
}
sidebar-show-all = Mostrar todas
sidebar-expand = Expandir tudo
sidebar-collapse = Recolher tudo
sidebar-as-list = Mostrar como lista
sidebar-as-tree = Mostrar como árvore
sidebar-metadata = Metadados:
sidebar-metadata-hover = Mostrar as notas cujos metadados têm este valor. Os filtros se somam.
sidebar-is = é
sidebar-filter-remove = Remover este filtro
sidebar-filter-clear = Limpar filtros
sidebar-no-notes = Nenhuma nota
period-recent = Recentes
period-year = Ano
period-month = Mês
period-week = Semana
period-day = Dia
view-name = Visão
view-notes = Notas
view-bookmarks = Favoritos
view-templates = Modelos
view-attachments = Anexos
view-images = Imagens
view-tasks = Tarefas
view-searches = Buscas salvas
searches-save = Salvar busca
searches-save-hover = Guardar esta busca, projeto, período e filtros de metadados com um nome
searches-name = Nome:
searches-name-hint = Mudanças RHEL abertas
searches-save-button = Salvar
searches-saved = Busca "{ $name }" salva
searches-cant-save = Não é possível salvar as buscas: { $error }
searches-project = projeto { $project }
searches-none = Ainda não há buscas salvas. Na visão Notas, filtre a lista e clique em Salvar busca.
searches-remove = Remover esta busca salva
repos-add = Adicionar pasta…
repos-add-hover = Escolher uma pasta de notas e adicioná-la à lista
repos-manage = Gerenciar repositórios…
repos-manage-hover = Renomear, ordenar ou remover repositórios
repos-picker = Repositório
repos-picker-hover = Repositório de notas (Ctrl+Shift+O)
repos-title = Repositórios
repos-saved-in = Salvo em { $path }. Remover um repositório da lista nunca apaga seus arquivos.
repos-name-of = Nome de { $path }
repos-open = Abrir pasta
repos-missing = A pasta não existe
repos-remove = Remover
repos-remove-hover = Tirá-lo da lista. Os arquivos ficam
repos-in-use = A pasta em uso fica na lista
repos-bad-name = Um nome não pode estar vazio nem conter |
note-show = Mostrar em Notas
note-open = Abrir
note-edit = Editar
note-duplicate = Duplicar
note-retime = Alterar data e hora…
note-bookmark = Adicionar favorito
note-unbookmark = Remover favorito
note-copy-path = Copiar caminho do arquivo
note-copy-name = Copiar nome do arquivo
note-export = Exportar…
note-export-mdzip = Exportar como MDZip…
note-export-html = Exportar como HTML…
note-trash = Mover para a lixeira
note-move = Mover para repositório
tasks-filter = Filtrar tarefas
tasks-due = Prazos
tasks-due-today = Vence hoje
tasks-due-on = Vence em { $day }
tasks-due-count = { $n ->
    [one] 1 registro vencendo
   *[other] { $n } registros vencendo
}
tasks-due-count-hover = Registros que vencem hoje ou atrasados. Clique para mostrar a visão Tarefas.
tasks-records = Registros abertos
tasks-records-tip = Aqui aparece cada Change, Incident, Task ou Meeting cujo Status é New, Open, Draft ou Planned.
tasks-boxes = Caixas abertas
tasks-boxes-tip = Aqui aparecem as caixas `- [ ]` não marcadas de todas as notas.
tasks-open-box = Abrir a nota nesta caixa
transfer-no-bookmark = { $name } movida para { $repo }, mas não foi possível mover seu favorito: { $error }
transfer-exists = { $path } já existe em { $repo }
transfer-cant = Não é possível mover { $name } para { $repo }: { $error }
transfer-moved = { $name } movida para { $repo }
transfer-moved-many = { $n } notas movidas para { $repo }
transfer-secret = { $done }, sem commit lá: contém um segredo
transfer-not-committed = { $done }, sem commit lá: { $error }
sidebar-choose = (escolher)
repos-not-found = não encontrada

# Dialogs: unsaved, conflict, trash, About, Change timestamp, links, templates, import.
unsaved-title = Alterações não salvas
unsaved-text = Esta nota tem alterações não salvas.
save = Salvar
discard = Descartar
conflict-title = O arquivo foi alterado fora do syspad
conflict-text = { $name } não é a versão que você abriu.
conflict-both = Manter ambos
conflict-both-hover = Salvar seu texto como nova nota
conflict-mine = Manter meu texto
conflict-mine-hover = Sobrescrever o arquivo
conflict-load = Carregar o arquivo
conflict-load-hover = Descartar suas alterações não salvas
trash-ask-one = Mover { $name } para a lixeira? Você pode restaurá-la de .trash na pasta de notas.
trash-ask-many = Mover { $n } notas para a lixeira? Você pode restaurá-las de .trash na pasta de notas.
trash-and-more = e mais { $n }
trash-unsaved-one = As alterações não salvas desta nota serão perdidas.
trash-unsaved-many = As alterações não salvas da nota aberta serão perdidas.
about-version = Versão { $version }
about-tagline = Um editor Markdown para administradores de sistemas.
about-text = Faça anotações rápidas: números, comandos, textos longos e código. Cada nota é um arquivo .md simples com o nome de sua data e hora e de seu projeto.
about-portable = Um único arquivo portátil para Windows e Linux. Nada para instalar.
about-website = Site
about-downloads = Downloads
about-releases = Versões
about-author = Autor
about-license = Licença
retime-title = Alterar data e hora
retime-label = Data e hora:
retime-help = YYYY-MM-DD HH:MM:SS. O arquivo é renomeado; o texto fica como está.
retime-change = Alterar
retime-bad-form = Use o formato YYYY-MM-DD HH:MM:SS
retime-cant = Não é possível alterar a data e hora de { $name }: { $error }
retime-renamed = { $old } renomeada para { $new }
retime-no-bookmarks = Data e hora alteradas, mas não foi possível atualizar os favoritos: { $error }
sidebar-set-project = Definir projeto…
sidebar-copy-paths = Copiar caminhos dos arquivos
set-project-title = Definir o projeto de { $n } notas
set-project-hint = Digite um projeto ou escolha um
set-project-help = As notas mantêm o texto e a data. Os arquivos recebem o novo projeto no nome.
set-project-set = Definir
set-project-done =
    { $n ->
        [one] 1 nota agora tem
       *[other] { $n } notas agora têm
    } o projeto { $project }
set-project-cant = Não foi possível dar o novo projeto a { $name }: { $error }
links-updated = links atualizados em { $notes }
links-skipped = links em { $notes } com texto não salvo não atualizados
links-failed = não é possível atualizar os links em { $error }
templates-cant-read = Não é possível ler os modelos: { $error }
templates-cant-add = Não é possível adicionar os modelos padrão: { $error }
templates-cant-open = Não é possível abrir o modelo { $name }: { $error }
templates-save-first = Salve ou cancele este modelo antes de fechar o syspad
templates-new = Novo modelo
templates-none = Nenhum modelo. Um modelo é o texto com que uma nova nota começa.
templates-click = Clique em um modelo para começar uma nova nota.
templates-edit = Editar modelo
templates-trash-hover = Mover modelo para a lixeira
templates-name = Nome:
templates-hint = Texto com que uma nova nota começa
templates-fills = Uma nova nota preenche { $names }
templates-save = Salvar modelo
templates-saved = Modelo { $name } salvo
templates-name-taken = Já existe um modelo chamado { $name }
templates-give-name = Dê um nome ao modelo
templates-empty = O modelo está vazio
templates-changed-elsewhere = Outro programa alterou este modelo. Cancele e abra-o de novo
templates-choose = Escolher um modelo
templates-free = Estilo livre
templates-trash-ask = Mover o modelo { $name } para a lixeira? Você pode restaurá-lo de .trash na pasta de notas.
templates-trashed = Modelo { $name } movido para a lixeira
templates-cant-trash = Não é possível mover o modelo { $name } para a lixeira: { $error }
import-pick = Importar arquivos
attach-pick = Adicionar anexos
import-title = Importar
file-types-title = Tipos de arquivo
ok = OK

# Files dialog, Attachments and Images, preview buttons.
files-cant-back-up = Não é possível fazer o backup: { $error }
files-backed-up = { $n ->
    [one] 1 arquivo salvo em { $path }
   *[other] { $n } arquivos salvos em { $path }
}
files-cant-export = Não é possível exportar: { $error }
files-exported = { $notes } exportadas para { $path }
files-no-note = Não há nota para exportar
files-exported-html = { $path } exportado. Imprima pelo navegador para obter um PDF
files-cant-restore = Não é possível restaurar: { $error }
files-no-file-name = o caminho precisa de um nome de arquivo
files-exists = { $path } já existe
files-nothing-to-export = não há notas para exportar
files-nothing-to-back-up = não há notas para fazer backup
files-no-notes-in = nenhuma nota encontrada em { $path }
mdz-bad-path = O arquivo compactado tem um nome de arquivo inseguro: { $path }
mdz-duplicate-path = O arquivo compactado tem dois arquivos chamados { $path }
mdz-path-conflict = O arquivo compactado tem { $path } como arquivo e como pasta
mdz-not-zip = { $path } não é um arquivo ZIP ou está danificado: { $error }
mdz-encrypted = O arquivo compactado tem um arquivo criptografado: { $path }
mdz-method = O arquivo compactado guarda { $path } de um jeito que o syspad não consegue ler
mdz-too-many = O arquivo compactado tem mais de { $max } arquivos
mdz-too-large = O arquivo compactado descompactado passa de { $max } MB
mdz-too-tight = O arquivo compactado comprime { $path } demais para ser seguro
mdz-too-big = { $path } no arquivo compactado passa de { $max } bytes
mdz-symlink = um link simbólico, não seguido
mdz-bad-manifest = O manifest.json do arquivo compactado não é válido: { $error }
mdz-version = O arquivo compactado precisa do MDZip { $version }, mais novo do que o syspad consegue ler
mdz-mode = O arquivo compactado tem um modo que o syspad não conhece: { $mode }
mdz-entry-point = O ponto de entrada em manifest.json não é um nome de arquivo
mdz-entry-point-invalid = O manifest.json indica { $path } como página inicial, mas esse não é um caminho válido de arquivo Markdown. Confira as notas antes de importar
mdz-entry-point-missing = O manifest.json indica { $path } como página inicial, mas o arquivo compactado não a contém. Confira as notas antes de importar
mdz-default-title = Notas do syspad, de { $from } a { $to }
mdz-default-title-day = Notas do syspad, { $date }
mdz-index-intro = Notas exportadas do syspad em { $date }, da mais recente para a mais antiga.
mdz-readme-what = Este arquivo é um pacote MDZip: notas em Markdown e os arquivos que elas usam, em um único arquivo ZIP.
mdz-readme-start = Comece por index.md: ele lista todas as notas, da mais recente para a mais antiga, com um link para cada uma.
mdz-readme-open-title = Como abrir
mdz-readme-open = É um arquivo ZIP, então qualquer programa de descompactação abre. Depois abra os arquivos .md com um editor ou visualizador de Markdown. O syspad o importa com Importar arquivos.
mdz-readme-agents = AGENTS.md explica o formato e as convenções das notas, para agentes de IA e ferramentas.
mdz-readme-more = Mais informações
mdz-readme-spec = Especificação do MDZip
mdz-readme-site = Site do MDZip
mdz-readme-syspad = syspad, o editor que escreveu este arquivo
mdz-report-same = { $name } já está na pasta de notas, com o mesmo texto
mdz-report-too-big = { $path } passa de { $max } MB e não é importado
mdz-report-not-text = { $path } não é texto UTF-8 e não é importado
mdz-report-skipped = { $path }: { $why }
mdz-report-document = O arquivo compactado é um documento em partes: cada parte vira uma nota.
mdz-report-hidden = { $path } é um arquivo oculto e não é importado
mdz-report-links-out = Links que apontam para fora do arquivo compactado e ficam como estão: { $count }
mdz-import-title = Importar { $name }
mdz-project = Projeto
mdz-tab-notes = Notas ({ $n })
mdz-tab-support = Arquivos de apoio ({ $n })
mdz-tab-resources = Recursos ({ $n })
mdz-tab-report = Relatório ({ $n })
mdz-view = Mostrar
mdz-hide = Ocultar
mdz-reused = já está na pasta de notas
mdz-nothing = Nada a relatar.
mdz-support-hint = Estes arquivos descrevem o arquivo compactado. Marque um para importá-lo como nota, ao lado das outras.
mdz-import = Importar
mdz-imported = Importadas { $notes } e { $files } de { $name }
mdz-from-file-name = mantém seu nome
mdz-from-front-matter = data dos metadados
mdz-from-manifest = data do manifesto
mdz-from-entry = data do arquivo no compactado
mdz-from-now = data da importação
mdz-from-notes = ao lado da nota mais recente
files-restored = { $n ->
    [one] 1 arquivo restaurado
   *[other] { $n } arquivos restaurados
}
files-restored-both = , { $n } ao lado de uma versão diferente
files-restored-same = . { $n } já estavam aqui
files-cant-use = Não é possível usar { $path }: { $error }
files-no-dialog = A janela de arquivos do sistema não está disponível. Digite o caminho
files-backup-title = Fazer backup das notas
files-backup-text = Salva todas as notas, modelos e favoritos em um arquivo zip. A lixeira não é incluída.
files-backup-button = Fazer backup
files-restore-title = Restaurar notas
files-restore-text = Adiciona as notas de um backup a esta pasta de notas. Nada é apagado ou sobrescrito: se uma nota for diferente, as duas versões ficam.
files-restore-button = Restaurar
files-folder-title = Pasta de notas
files-folder-text = O syspad lê e salva notas aqui, agora e nas próximas sessões. Suas notas não são movidas.
files-folder-button = Usar esta pasta
files-export-note-title = Exportar nota
files-export-note-text = Salva uma cópia da nota como arquivo Markdown.
files-export-notes-title = Exportar notas
files-export-notes-text = Salva uma cópia das notas selecionadas em um arquivo zip.
files-export-button = Exportar
files-html-title = Exportar como HTML
files-html-text = Salva a nota como uma única página web, com as imagens dentro. Um navegador a mostra e a imprime como PDF.
files-mdzip-title = Exportar como MDZip
files-mdzip-text = Salva as notas, com as imagens e anexos que elas vinculam, em um arquivo MDZip (.mdz) que outros programas e ferramentas de IA conseguem ler.
files-mdzip-name = Título
files-mdzip-exported = Exportadas { $notes } e { $files } para { $path }
files-mdzip-links-out = Links para notas que não estão na exportação: { $n }.
files-mdzip-missing = Não encontrados, deixados de fora: { $names }.
files-mdzip-secrets = Segredos encontrados: { $secrets }, em { $notes }. O arquivo pode guardá-los como [REDACTED].
files-mdzip-hide = Exportar com os segredos ocultos
files-mdzip-as-is = Exportar como está
mdz-files-count = { $n ->
    [one] 1 imagem ou anexo
   *[other] { $n } imagens e anexos
}
files-hint-restore = Um backup .zip ou uma pasta
files-hint-path = Caminho completo
files-browse = Procurar…
files-choose-zip = Escolher zip…
files-choose-folder = Escolher pasta…
files-default-folder = Pasta padrão
files-default-folder-hover = Onde o syspad guarda as notas se você não escolher nada
files-replace-ask = { $path } já existe. Substituir?
files-replace = Substituir
files-full-path = Informe um caminho completo
attach-cant-read = { $kind ->
    [image] Não é possível ler as imagens: { $error }
   *[attachment] Não é possível ler os anexos: { $error }
}
attach-not-found = { $kind ->
    [image] Imagem não encontrada: { $name }
   *[attachment] Anexo não encontrado: { $name }
}
attach-cant-add = Não é possível adicionar { $name }: { $error }
attach-added = { $name } adicionado
attach-pasted = Imagem colada: { $name }
paste-name-not-kept = mas não foi possível lembrar o nome para a próxima colagem: { $error }
attach-cant-paste = Não é possível colar a imagem: { $error }
attach-is-folder = é uma pasta
attach-too-big = maior que 10 MB
attach-no-name = o arquivo não tem um nome utilizável
attach-bad-picture = a imagem tem o tamanho errado
attach-give-name = { $kind ->
    [image] Dê um nome à imagem
   *[attachment] Dê um nome ao anexo
}
attach-name-taken = { $kind ->
    [image] Já existe uma imagem chamada { $name }
   *[attachment] Já existe um anexo chamado { $name }
}
paste-title = Colar imagem
paste-alt = Texto alternativo:
paste-alt-help = O que a imagem mostra, para quem não pode vê-la. Se ficar vazio, o nome do arquivo é usado.
paste-button = Colar
paste-taken = Já existe uma imagem chamada { $name }
paste-bad-name = Dê outro nome à imagem
attach-added-attachments = { $n } anexos adicionados
attach-added-images = { $n } imagens adicionadas
attach-added-files = { $n } arquivos adicionados
attach-copied = { $link } copiado
attach-add-hover = { $kind ->
    [image] Copiar arquivos para a pasta de imagens, no máximo 10 MB cada. Imagens vão para resources/images, outros arquivos para resources/attachments
   *[attachment] Copiar arquivos para a pasta de anexos, no máximo 10 MB cada. Imagens vão para resources/images, outros arquivos para resources/attachments
}
attach-add = { $kind ->
    [image] + Adicionar imagem
   *[attachment] + Adicionar anexo
}
attach-search = { $kind ->
    [image] Buscar imagens
   *[attachment] Buscar anexos
}
attach-none = { $kind ->
    [image] Nenhuma imagem
   *[attachment] Nenhum anexo
}
attach-no-match = { $kind ->
    [image] Nenhuma imagem corresponde
   *[attachment] Nenhum anexo corresponde
}
attach-click = Clique em um arquivo para copiar o link.
attach-open = Abrir com o programa dele
attach-rename = { $kind ->
    [image] Renomear imagem
   *[attachment] Renomear anexo
}
attach-trash-hover = { $kind ->
    [image] Mover imagem para a lixeira
   *[attachment] Mover anexo para a lixeira
}
attach-copy-link = Copiar o link
attach-files = { $n } arquivos
attach-add-as = Adicionar { $what } como
attach-as-attachments = Anexos
attach-as-attachments-hover = Copiá-los como estão: imagens para resources/images, outros arquivos para resources/attachments
attach-as-notes = Notas
attach-as-notes-hover = Importar arquivos de texto como novas notas
attach-rename-title = { $kind ->
    [image] Renomear imagem
   *[attachment] Renomear anexo
}
attach-links-stay = Links para o nome antigo nas notas não são alterados.
attach-rename-button = Renomear
attach-renamed = { $old } renomeado para { $new }
attach-trash-ask = { $kind ->
    [image] Mover a imagem { $name } para a lixeira? Você pode restaurá-la de .trash na pasta de notas.
   *[attachment] Mover o anexo { $name } para a lixeira? Você pode restaurá-lo de .trash na pasta de notas.
}
attach-trashed = { $kind ->
    [image] Imagem { $name } movida para a lixeira
   *[attachment] Anexo { $name } movido para a lixeira
}
attach-cant-trash = { $kind ->
    [image] Não é possível mover a imagem { $name } para a lixeira: { $error }
   *[attachment] Não é possível mover o anexo { $name } para a lixeira: { $error }
}
preview-open = Abrir { $name }
preview-linked-from = Vinculada a partir de
html-metadata = Metadados
preview-undone = Marcar como não feita
preview-done = Marcar como feita
preview-copy = Copiar
preview-copy-block = Copiar este bloco de código
preview-copy-commands = Copiar os comandos, sem prompts e saída
preview-run = Executar
preview-run-hover = Executar estes comandos e colocar a saída abaixo do bloco

# Metadata panel.
meta-title = Metadados da nota
meta-none = Esta nota não tem metadados.
meta-preview-off = Clique em Editar para adicioná-los.
meta-edit = Editar
meta-edit-hover = Editar os metadados aqui. A nota continua na pré-visualização.
meta-done = Concluir
meta-done-hover = Mostrar os metadados para leitura
meta-filter-hover = Mostrar as notas cujo { $key } é { $value }. Os filtros se somam.
meta-about = Os metadados descrevem a nota com propriedades como Author, Category, Product e Tag. O syspad segue as regras do KB4IT para elas.
meta-kind = Tipo de nota:
meta-add = Adicionar metadados
meta-add-hover = Adiciona no início da nota as propriedades que o KB4IT precisa
meta-kind-procedure = Procedimento operacional, runbook ou verificação recorrente
meta-kind-note = Conceito, contexto, comparação ou observação
meta-kind-post = Post de blog, anúncio ou artigo
meta-kind-report = Relatório de status, análise ou capacidade com constatações
meta-kind-change = Registro de uma mudança planejada ou concluída
meta-kind-incident = Registro de uma interrupção ou degradação de um serviço
meta-kind-task = Registro de um item de trabalho a acompanhar até o fim
meta-kind-meeting = Ata de uma reunião, revisão ou discussão
meta-required = Todo documento KB4IT precisa dela
meta-now = Agora
meta-now-hover = A data de hoje; um registro recebe também a hora
meta-remove = Remover { $key }
meta-hint-tag = palavras, em minúsculas
meta-hint-list = Separados por vírgulas
meta-add-property = Adicionar propriedade:
meta-property-hint = Nome, como OS ou SID
meta-add-button = Adicionar
meta-ok = ✔ Os metadados seguem as regras do KB4IT
meta-checks = Verificações: { $rules } a fazer, { $tips } dicas
meta-fix-all = Corrigir tudo
meta-fix-all-hover = Aplica todas as correções abaixo. Ctrl+Z no editor desfaz
meta-tip = Dica:

# Metadata checks and fixes. Property names and values stay as KB4IT writes them.
check-repeated = { $key } aparece { $n } vezes. O KB4IT fica com a última
fix-keep-last = Manter a última { $key }
check-unused = { $key } não é mais usada
fix-remove = Remover { $key }
check-title = O título vai em um cabeçalho #, não em uma propriedade Title
fix-to-heading = Passar para um cabeçalho #
check-write-name = Escreva { $name }, não { $key }
fix-rename = Renomear para { $name }
check-spaces = "{ $key }": nomes de propriedade não têm espaços
check-capital = Nomes de propriedade começam com maiúscula: { $name }
check-missing = Falta { $key }
check-empty = { $key } está vazia
fix-set = Definir { $key }: { $value }
check-one-value = { $key } aceita um só valor
check-write-value = Escreva { $key }: { $value }
check-old-category = Category: { $value } é a forma antiga. Use Category: { $category } e WorkType: { $worktype }
fix-set-pair = Definir Category: { $category }, WorkType: { $worktype }
check-near-status = Status: { $value } não é um valor conhecido. { $near } é próximo
check-template = Category: Template não é usada pelas regras do kb4itdoc
check-unknown = { $value } não é um { $key } conhecido. Use um de: { $list }
check-record-pair = Um Record vai com WorkType Change, Incident ou Task
check-minutes-pair = Minutes vai com WorkType Meeting
check-knowledge-pair = Category { $category } vai com WorkType Knowledge
check-record-doctype = Registros usam DocType Reference
check-priority = Um { $kind } tem Priority
check-date = { $key } { $value } não é YYYY-MM-DD, YYYY-MM-DD HH:MM ou YYYY-MM-DD HH:MM:SS
check-close = Termine os metadados com ---, não com ...
fix-close = Escrever ---
check-line = O KB4IT não consegue ler esta linha: { $line }. A nota ficaria fora do site
check-unreadable = O KB4IT não consegue ler { $key } como está. A nota ficaria fora do site
fix-rewrite = Escrever { $key } de novo com as aspas certas
check-only-signs = { $value } em { $key } não tem letras nem números. O KB4IT deixaria a nota fora do site
check-dash = { $key } tem um travessão
fix-comma = Usar uma vírgula
check-placeholder = { $value } em { $key } é um marcador. Informe um valor real
check-tags-lower = Tags são em minúsculas
fix-lower = Passar para minúsculas
check-both = { $value } está em { $first } e em { $key }. Deixe na mais específica
check-tag-taken = { $value } já está em { $key }. Um valor vai em uma só propriedade
fix-remove-tag = Remover { $value } de Tag
check-tag-product = { $value } parece um produto. Coloque em Product ou Database
check-database = { $value } é um banco de dados: vai em Database, não em Product
fix-move = Mover { $value } para { $key }
check-os = OS contém Linux, Windows ou Unix. { $value } vai em Product
check-slash = Caminhos de Filesystem não terminam com barra
fix-slashes = Remover as barras
check-order = As propriedades ficam em ordem alfabética
fix-sort = Ordenar
check-add-title = Adicione um cabeçalho # Título depois dos metadados
check-blank-line = Deixe uma linha em branco entre os metadados e o título
fix-blank-line = Corrigir a linha em branco
check-start-title = Comece a nota com um cabeçalho # Título depois dos metadados
fix-first-line = Transformar a primeira linha no título

# Sync window, status bar and git errors.
sync-on = A sincronização com git está ativada
sync-off = A sincronização com git está desativada
sync-not-committed = Sem commit { $file }: { $error }
sync-conflict-kept = Conflito de sincronização: sua versão de { $file } foi salva como { $copy }
sync-fix-done = Correção feita: sincronizando
sync-fix-failed = A correção falhou: { $error }
sync-hint-address = Verifique o endereço, se o repositório existe e se sua conta tem acesso.
sync-login = O syspad não consegue digitar uma senha para o git. Use uma chave SSH com um endereço como git@github.com:voce/notas.git, ou um credential helper do git para endereços https. Com SSH, conecte uma vez em um terminal (ssh -T git@github.com) para aceitar a chave do servidor. Em um terminal, git ls-remote ENDEREÇO deve funcionar sem perguntas.
sync-inside-repo = Os commits iriam para aquele repositório. Escolha outra pasta de notas em ☰ > Pasta de notas…, ou guarde as notas em uma pasta fora de um repositório git e conecte-a aqui.
sync-private = As notas são enviadas para este servidor. Use um repositório privado: notas podem conter senhas e nomes de máquinas.
sync-title = Sincronizar com git
sync-intro = O syspad faz commit de cada nota salva com git e sincroniza a pasta de notas com um repositório em um servidor: quando o syspad inicia, a cada { $minutes } minutos e quando você clica em Sincronizar agora.
sync-notes-folder = Pasta de notas: { $path }
sync-quit-text = Encerra o { $busy } inacabado. Seus arquivos, seus commits e qualquer autostash ficam como estão. Depois o syspad sincroniza.
sync-delete-file = Apagar { $file }
sync-lock-text = Remove o arquivo de bloqueio. Faça isso só quando nenhum outro programa git usar a pasta de notas.
sync-identity-text = Define o nome e o e-mail dos seus commits só para esta pasta de notas.
sync-set-identity = Definir nome e e-mail
sync-name = Nome
sync-email = E-mail
sync-run-fix-ask = Executar esta correção?
sync-run-fix = Executar correção
sync-checking = Verificando o git e a pasta de notas…
sync-no-git = O git não está instalado
sync-install-git = O syspad sincroniza com o programa git deste computador. Instale o git e verifique de novo:
sync-check-again = Verificar de novo
sync-server = Servidor: { $url }, branch { $branch }
sync-is-off = A sincronização está desativada
sync-turn-on = Ativar sincronização
sync-is-on = A sincronização está ativada
sync-syncing = Sincronizando…
sync-not-synced = Não sincronizado: { $error }
sync-last = Última sincronização { $at }
sync-now = Sincronizar agora
sync-turn-off = Desativar sincronização
sync-turn-off-hover = Parar de fazer commits e sincronizar; o repositório fica como está
sync-why = Por quê: { $why }
sync-how = Como corrigir:
sync-git-output = Saída do git
sync-copy-details = Copiar detalhes
sync-copy-details-hover = Copiar este relatório, sem senhas, para pedir ajuda. Ele fica em inglês.
sync-retry = Tentar sincronizar de novo
sync-quit = Encerrar o { $busy } inacabado
sync-remove-lock = Remover arquivo de bloqueio
sync-lock-recent = O arquivo de bloqueio é recente ({ $s } s): um programa git ainda pode estar usando.
sync-not-connected = A pasta de notas ainda não está conectada a um servidor
sync-step-1 = 1. Crie um repositório privado vazio no seu servidor git. No GitHub: New repository, Private, sem README. Um repositório com as notas de outro computador também serve.
sync-step-2 = 2. Este computador deve acessar o servidor sem senha:
sync-step-3 = 3. Endereço do repositório:
sync-step-4 = 4. Seu nome e e-mail, para os commits:
sync-connect-text = Conectar transforma a pasta de notas em um repositório git se não for um, faz commit das notas e as sincroniza. Notas que já estão no servidor chegam à pasta.
sync-connect = Conectar
sync-connecting = Conectando…
sync-kept-local = { $name } fica neste computador até o próximo salvamento
sync-cant-redact = Não é possível ocultar { $name }: { $error }
sync-secret-title = Possível segredo em { $name }: sem commit
sync-secret-text = Um segredo enviado chega ao servidor e a cada cópia do repositório.
sync-redact = Ocultar e fazer commit
sync-redact-hover = Substituir cada segredo por [REDACTED] e fazer commit
sync-commit-anyway = Fazer commit mesmo assim
sync-keep-local = Manter local
sync-keep-local-hover = Sem commit; perguntar de novo no próximo salvamento
sync-status-error = ⚠ Não sincronizado
sync-click-fix = Clique para ver o que fazer
sync-status-syncing = 🔄 Sincronizando…
sync-status-syncing-hover = Buscando e enviando as notas
sync-status-synced = ✔ Sincronizado { $at }
sync-status-synced-hover = Notas sincronizadas com o servidor às { $at }. Próxima sincronização em { $minutes } min.
sync-click-change = Clique para sincronizar agora ou mudar a sincronização
git-missing = git não encontrado: instale o git para sincronizar as notas
git-not-repo = Não é um repositório git: { $path }
git-inside = A pasta de notas { $dir } está dentro do repositório git { $top }. O syspad só sincroniza uma pasta que seja um repositório próprio
git-no-upstream = Sem upstream para o branch { $branch }: execute git push -u uma vez
git-busy = O repositório precisa de atenção: { $state }
git-stopped = Sincronização parada: resolva o conflito em { $files } com git
git-detached = Nenhum branch ativo: HEAD está desanexado
git-open = { $n ->
    [one] { $file } está aberto em outro programa
   *[other] { $n } arquivos estão abertos em outros programas
}
git-timed-out = git { $cmd } excedeu o tempo limite

# Problem reports of a failed sync. git commands stay as typed.
problem-retry = Clique em Tentar sincronizar de novo.
problem-sync-now = Clique em Sincronizar agora.
problem-online = Verifique se este computador está on-line, e na VPN se o servidor for interno.
problem-detached-title = Nenhum branch está ativo
problem-detached-why = HEAD está desanexado: a pasta de notas não está em um branch, então o syspad não sabe para onde enviar. Um git checkout de um commit ou de uma tag causa isso.
problem-detached-step-1 = Veja onde você está com git log --oneline -5.
problem-detached-step-2 = Se você fez aqui commits que quer manter, dê um nome a eles antes: git branch keep-these
problem-detached-step-3 = Volte ao seu branch: git switch main (ou o nome do seu branch).
problem-open-why = Um programa com o arquivo aberto, como Excel, Word ou LibreOffice, o bloqueia. O git não consegue alterar um arquivo bloqueado, então o syspad não iniciou o pull.
problem-open-close = Salve e feche { $file } no programa que o tem aberto.
problem-open-owner = Se { $file } não está aberto em lugar nenhum, apague { $owner }: um programa o deixou ao fechar.
problem-conflict-title = Conflito em { $files }
problem-conflict-why = O servidor e este computador alteraram estes arquivos, e o syspad só junta sozinho as duas versões de uma nota. Ele desfez o pull, então nada ficou pela metade; seus commits estão seguros.
problem-conflict-step-pull = Em um terminal na pasta de notas, faça pull com merge: git pull --no-rebase
problem-conflict-step-file = Para { $file }: mantenha a versão do servidor com git checkout --theirs -- { $file }, ou a sua com git checkout --ours -- { $file }. Depois execute git add -- { $file }
problem-conflict-step-both = Para manter as duas versões, copie a sua para fora da pasta de notas antes de escolher a do servidor.
problem-conflict-step-finish = Termine com git commit --no-edit e clique em Tentar sincronizar de novo.
problem-upstream-why = O branch { $branch } não segue um branch no servidor, então o syspad não sabe para onde enviar.
problem-upstream-step-connect = Conecte a pasta em ☰ > Sincronizar com git…
problem-upstream-step-push = Ou em um terminal na pasta de notas, execute uma vez: git push -u origin { $branch }
problem-timeout-why = git { $cmd } não terminou dentro do tempo limite. Uma rede lenta, um repositório grande ou um servidor que não responde podem causar isso.
problem-timeout-step-raise = Para um servidor lento ou um repositório grande, aumente git_timeout (10 a 600 segundos) em ☰ > Configurações…
problem-auth-title = O servidor recusou seu login
problem-auth-why = O git não conseguiu entrar no servidor, e o syspad não pode digitar uma senha por ele. O login está faltando, errado ou expirado, ou sua conta não tem acesso ao repositório.
problem-auth-step-fetch = Abra um terminal na pasta de notas e execute git fetch. Deve funcionar sem perguntar nada.
problem-auth-step-https = Para um endereço https, guarde o login em um credential helper. No Windows, o Git Credential Manager faz isso: execute git fetch uma vez e faça login.
problem-auth-step-ssh = Para um endereço SSH, carregue sua chave no agente SSH e verifique com ssh -T git@{ $host }.
problem-auth-step-access = Verifique se sua conta ainda consegue abrir o repositório no servidor.
problem-cert-title = O certificado do servidor não é confiável
problem-cert-why = O git não confia no certificado do servidor. Servidores de empresa costumam usar um certificado da autoridade da própria empresa, que o git não conhece.
problem-cert-step-schannel = Faça o git usar o repositório de certificados do Windows, que conhece a autoridade da empresa: git config --global http.sslBackend schannel
problem-cert-step-cainfo = Ou obtenha o certificado da autoridade da empresa como arquivo .pem e execute: git config --global http.sslCAInfo CAMINHO-DO-ARQUIVO.pem
problem-cert-step-verify = Nunca desative http.sslVerify: qualquer pessoa na rede poderia ler suas notas.
problem-network-title = Não é possível acessar { $host }
problem-network-why = O git não conseguiu conectar a { $host }. Este computador está off-line, a VPN está desligada ou o servidor está fora do ar.
problem-network-step-ls = Em um terminal, git ls-remote { $url } deve responder.
problem-network-step-next = A próxima sincronização programada tenta de novo, ou clique em Tentar sincronizar de novo.
problem-rejected-title = O servidor recusou o push
problem-protected-why = O branch { $branch } está protegido no servidor: sua conta não pode enviar para ele.
problem-protected-step-ask = Peça ao administrador do servidor para deixar você enviar para { $branch }, ou para desprotegê-lo.
problem-protected-step-retry = Clique em Tentar sincronizar de novo quando isso estiver feito. Seus commits ficam neste computador até lá.
problem-newer-why = O servidor tem commits mais novos que este computador: outro computador enviou entre o pull e o push.
problem-newer-step = Clique em Tentar sincronizar de novo: ele busca primeiro os commits novos e depois envia.
problem-identity-title = O git não conhece seu nome e e-mail
problem-identity-why = O git escreve um nome e um e-mail em cada commit, e não tem nenhum para este repositório.
problem-identity-step-name = Em um terminal na pasta de notas, execute: git config user.name "Seu Nome"
problem-identity-step-email = Depois execute: git config user.email voce@example.com
problem-identity-step-save = Salve a nota de novo, ou clique em Tentar sincronizar de novo.
problem-lock-title = Outro programa git está usando o repositório
problem-lock-why = O git encontrou o arquivo de bloqueio { $file }. Ele existe enquanto um comando git roda, e fica para trás quando um travou.
problem-lock-step-close = Feche outros programas que usam git na pasta de notas: um terminal, um editor, TortoiseGit.
problem-lock-step-delete = Se nenhum estiver rodando, apague { $file }.
problem-unknown-title = git { $cmd } falhou
problem-unknown-why = O syspad não conhece este erro do git: { $error }. A saída completa está em Saída do git.
problem-unknown-step-read = Leia a saída do git abaixo; ela costuma dizer o que fazer.
problem-unknown-step-copy = Clique em Copiar detalhes e inclua o texto quando pedir ajuda.
problem-stash-why = Suas alterações sem commit de uma sincronização que falhou estão salvas no stash do git.
problem-stash-step = Veja essas alterações com git stash show -p { $id }, e traga-as de volta com git stash pop { $id } quando a sincronização funcionar.
problem-your-branch = seu branch
problem-leftover-title = Um git { $busy } inacabado bloqueia a sincronização
problem-leftover-why = A pasta de notas está no meio de um git { $busy }: uma sincronização ou um comando git parou antes de terminar. O syspad não sincroniza até que ele acabe.
problem-leftover-on-branch = HEAD está no branch { $branch }, então o { $busy } não deixou nada pela metade nele.
problem-leftover-detached = HEAD está desanexado: o { $busy } parou no meio, e { $branch } ainda aponta para onde começou.
problem-leftover-changed = Estes arquivos têm alterações sem commit: { $files }.
problem-leftover-autostash = O { $busy } também guarda um autostash: alterações deixadas de lado antes de começar.
problem-leftover-step-quit = Em um terminal na pasta de notas, execute: git { $busy } --quit. Isso encerra o { $busy } e mantém seus arquivos, seus commits e qualquer autostash.
problem-leftover-step-compare = Compare onde está o HEAD com seu branch: git log --oneline -5 e git log --oneline -5 { $branch }
problem-leftover-step-finish = Para terminar o { $busy }: corrija os arquivos que o git status cita, faça git add deles e execute git { $busy } --continue.
problem-leftover-step-drop = Para descartá-lo: git { $busy } --abort. Ele volta { $branch } ao que era e restaura arquivos rastreados alterados, então faça backup deles antes.
problem-leftover-step-pop = Se depois o git stash list mostrar uma entrada autostash, traga suas alterações de volta com git stash pop.
problem-some-files = alguns arquivos
problem-abort-title = O git não conseguiu desfazer o { $busy } que falhou
problem-abort-why = O pull falhou, e o git { $busy } --abort que o syspad executa depois também falhou: o git não conseguiu gravar { $files }. O { $busy } continua inacabado, então a sincronização segue bloqueada.
problem-abort-step-close = Feche o programa que tem { $file } aberto, como o Excel para um arquivo .xlsx. O Windows não deixa o git alterar um arquivo aberto.
problem-abort-step-check = Verifique se nenhum programa mantém { $files } aberto e se você pode gravá-lo.
problem-abort-step-quit = Em um terminal na pasta de notas, execute: git { $busy } --quit. Isso mantém seus arquivos, seus commits e qualquer autostash.
problem-abort-step-abort = Em um terminal na pasta de notas, execute: git { $busy } --abort. Isso volta seu branch ao estado de antes da sincronização; depois o git stash list mostra qualquer autostash.
problem-backup-step = Antes de tudo, faça backup destes arquivos em uma pasta fora da pasta de notas: { $files }

# Command palette and quick open.
palette-save = Salvar
palette-new-note = Nova nota
palette-retime = Alterar data e hora…
palette-export-html = Exportar como HTML…
palette-close-tab = Fechar aba
palette-next-tab = Próxima aba
palette-previous-tab = Aba anterior
palette-open-notes = Lista de notas abertas
palette-preview = Pré-visualização
palette-find = Localizar nesta nota
palette-replace = Substituir nesta nota
palette-search = Buscar notas
palette-project = Ir para o campo de projeto
palette-goto-line = Ir para a linha
palette-run = Executar comando…
palette-metadata = Metadados da nota
palette-outline = Estrutura (sumário)
palette-copy = Copiar
palette-paste = Colar
palette-paste-code = Colar como bloco de código
palette-timestamp = Inserir data e hora
palette-timeline = Inserir linha de linha do tempo
palette-redact = Ocultar segredos
palette-link = Link para nota…
palette-select-all = Selecionar tudo
palette-lines = Linhas: { $name }
palette-back-up = Fazer backup…
palette-restore = Restaurar…
palette-folder = Pasta de notas…
palette-import = Importar arquivos…
palette-file-types = Registrar ou remover tipos de arquivo
palette-sync = Sincronizar com git…
palette-settings = Configurações…
palette-help = Ajuda…
palette-about = Sobre o syspad…
palette-rescan = Ler de novo a pasta de notas
palette-quick-open = Abrir uma nota rapidamente
palette-view = Visão: { $name }
palette-format = Formato: { $name }
palette-repository = Repositório: { $name }
palette-move = Mover para repositório: { $name }
palette-title = Paleta de comandos
palette-hint = Digite algumas letras de uma ação
palette-empty = Nenhuma ação corresponde
palette-quick-title = Abertura rápida
palette-link-title = Link para nota
palette-note-hint = Digite algumas letras de um título ou projeto
palette-no-note = Nenhuma nota corresponde

# Month and day names, period labels.
month-1 = janeiro
month-2 = fevereiro
month-3 = março
month-4 = abril
month-5 = maio
month-6 = junho
month-7 = julho
month-8 = agosto
month-9 = setembro
month-10 = outubro
month-11 = novembro
month-12 = dezembro
month-short-1 = jan.
month-short-2 = fev.
month-short-3 = mar.
month-short-4 = abr.
month-short-5 = mai.
month-short-6 = jun.
month-short-7 = jul.
month-short-8 = ago.
month-short-9 = set.
month-short-10 = out.
month-short-11 = nov.
month-short-12 = dez.
weekday-1 = segunda-feira
weekday-2 = terça-feira
weekday-3 = quarta-feira
weekday-4 = quinta-feira
weekday-5 = sexta-feira
weekday-6 = sábado
weekday-7 = domingo
weekday-short-1 = seg.
weekday-short-2 = ter.
weekday-short-3 = qua.
weekday-short-4 = qui.
weekday-short-5 = sex.
weekday-short-6 = sáb.
weekday-short-7 = dom.
weekday-min-1 = seg
weekday-min-2 = ter
weekday-min-3 = qua
weekday-min-4 = qui
weekday-min-5 = sex
weekday-min-6 = sáb
weekday-min-7 = dom
date-month-year = { $month } de { $year }
date-short = { $day } de { $month }
date-short-year = { $day } de { $month } de { $year }
date-long = { $weekday }, { $day } de { $month } de { $year }
period-week-label = Semana { $week }, { $year } ({ $from } a { $to })
period-week-plain = Semana { $week }, { $year }

# Import messages and the last texts of the window. The command line gets the English ones.
import-cant-save = não é possível salvar em { $dir }: { $error }
import-bad-utf8 = UTF-8 inválido, bytes errados substituídos
import-secrets-hidden = { $n ->
    [one] 1 segredo oculto
   *[other] { $n } segredos ocultos
}
import-check-note = { $hidden }, verifique a nota
import-cant-read = não é possível ler: { $error }
import-not-found = arquivo não encontrado
import-too-big = maior que 5 MB, não importado
import-folder = é uma pasta, não importada
import-binary = arquivo binário, não importado
help-title = Ajuda do syspad
help-about = Sobre o syspad
save-first = Salve a nota primeiro
filter-zip = Arquivo zip
filter-web = Página web
filter-md = Arquivo Markdown
filter-mdz = Arquivo MDZip
meta-start-change = Iniciar uma mudança
meta-start-change-hover = Inicia um registro de mudança que executa este procedimento
palette-start-change = Iniciar uma mudança a partir deste procedimento
meta-change-started = Registro de mudança iniciado. Salve-o para mantê-lo.

# Mermaid diagrams in the preview
preview-diagram = Diagrama
preview-diagram-error = Não é possível desenhar este diagrama: { $reason }

run-terminal = Executar no terminal
run-terminal-hover = Executar na janela do terminal, para comandos que pedem uma senha ou uma tela. A saída fica lá.
templates-not-found = Nenhum modelo chamado { $name }
outside-file = Arquivo externo
outside-not-a-file = não é um arquivo comum
outside-too-big = tem mais de 5 MB
outside-not-text = não é texto UTF-8
outside-no-pictures = Imagens só podem ser coladas em notas

status-saved = Salva
status-unsaved = Não salva
status-note-time = Hora da nota: { $time }
day-today = Hoje
day-yesterday = Ontem
day-other = { $weekday }, { $date }
tasks-late = { $n ->
    [one] 1 dia de atraso
   *[other] { $n } dias de atraso
}
tasks-due-in = { $n ->
    [one] Vence amanhã
   *[other] Vence em { $n } dias
}
ticket-priority = Prioridade { $value }
ticket-steps = { $n ->
    [one] { $done } de 1 passo feito
   *[other] { $done } de { $n } passos feitos
}
editor-fold = { $n ->
    [one] 1 linha de metadados
   *[other] { $n } linhas de metadados
}
editor-fold-hover = Mostrar ou ocultar o bloco de metadados no editor
empty-folder = Esta pasta ainda não tem notas.
empty-new = Escrever uma nota
empty-other = Escolher outra pasta…

menu-ai = IA e agentes…
menu-ai-hover = Quais projetos uma IA pode ler e como conectar um agente
ai-title = IA e agentes
ai-about = Uma IA não lê nada até você abrir um projeto para ela aqui. Segredos conhecidos sempre ficam ocultos. Estas escolhas ficam neste computador e não são sincronizadas.
ai-projects = Projetos
ai-default = Projetos sem escolha
ai-default-hover = Vale também para projetos novos
ai-closed = Fechado
ai-local = IA neste computador
ai-remote = Também IA online
ai-as-above = Como acima ({ $level })
ai-notes = { $n ->
    [one] { $n } nota
   *[other] { $n } notas
}
ai-connect = Conectar um agente
ai-connect-about = Um agente pode buscar e ler as notas dos projetos abertos. Ele não pode alterá-las. Copie o comando e execute-o uma vez em um terminal.
ai-connect-local = A IA do agente roda neste computador
ai-connect-local-hover = Assim ele lê também os projetos abertos só para uma IA neste computador
ai-connect-other = outro agente (JSON)
ai-copy-for = Copiar para { $name }
ai-copied-command = Copiado. Execute o comando em um terminal e reinicie o agente.
ai-copied-json = Copiado. Cole nas configurações de MCP do agente.
ai-guide = Gravar AGENTS.md
ai-guide-hover = Um arquivo na pasta de notas que explica as notas aos agentes
ai-guide-done = AGENTS.md está na pasta de notas
ai-guide-yours = A pasta de notas tem um AGENTS.md seu. Ele não foi alterado.
ai-cant-save = Não foi possível salvar: { $error }
ai-limits = Um agente que pode ler arquivos ou executar comandos neste computador também pode ler as notas sem o Syspad. Estas escolhas não impedem isso.
ai-log-empty = Nada ainda.
preview-similar = Incidentes parecidos
tasks-care = Precisam de atenção
tasks-care-drafts = Rascunhos antigos
tasks-care-draft = { $n ->
    [one] Rascunho há { $n } dia
   *[other] Rascunho há { $n } dias
}
tasks-care-records = Abertos há muito tempo
tasks-care-record = { $n ->
    [one] Aberto há { $n } dia
   *[other] Aberto há { $n } dias
}
tasks-care-copies = Quase cópias
tasks-care-copy = Quase igual a: { $title }

note-agent = Enviar para a IA…
agent-title = Enviar para a IA
agent-to = Para:
agent-yours = seu agente de programação
agent-open = Abrir { $name }
agent-open-hover = O agente abre em sua própria janela com este texto, e você continua lá
agent-here-hover = A resposta aparece ao lado da nota
agent-stays = Esta IA roda neste computador. O texto fica aqui.
agent-leaves = Este texto sai do seu computador e vai para um serviço online.
agent-closed = Deixados de fora, porque estes projetos estão fechados para esta IA: { $projects }
agent-hint = O que a IA deve fazer? Por exemplo: encontre a causa deste erro
agent-exact = Este é o texto exato que é enviado. As partes coloridas estão ocultas. Selecione mais texto para ocultá-lo.
agent-hide = Ocultar seleção
agent-hide-hover = Oculta o texto selecionado em tudo o que é enviado. Suas notas não mudam.
agent-unhide = Mostrar de novo
agent-count = Ocultos: { $secrets } segredos, { $names } nomes. { $size } caracteres.
agent-too-long = O texto é longo demais. Envie menos notas.
agent-names-failed = Não é possível substituir os nomes, então nada pode ser enviado: { $error }
agent-send = Enviar
agent-sent = { $n ->
    [one] { $n } nota enviada ao agente
   *[other] { $n } notas enviadas ao agente
}
agent-no-terminal = Nenhum terminal encontrado para abrir o agente
agent-asking = Aguardando a resposta, { $secs } s
agent-stop = Parar
agent-answer = Resposta, com os nomes reais de volta. Uma IA pode errar: confira antes de usar.
agent-cut = A resposta era longa demais e termina antes.
agent-copy = Copiar
agent-again = Perguntar de novo
ai-log = O que a IA leu
ai-yours = Sua IA
ai-yours-about = A IA que o syspad consulta quando você clica em Enviar para a IA. Nada é enviado antes de você ver o texto.
ai-ask = Perguntar a
ai-service-off = Nenhuma IA
ai-service-command = Outro programa
ai-service-key = { $name }, com uma chave de API
ai-service-openai = OpenAI ou compatível, com uma chave de API
ai-service-local = Modelo neste computador (Ollama, llama.cpp)
ai-command = Comando
ai-command-hint = Lê a pergunta da entrada e escreve a resposta
ai-address = Endereço
ai-key = Chave de API
ai-key-hint = Cole uma chave para salvá-la
ai-key-hint-local = Só se o seu servidor pedir uma
ai-key-keep = Salvar chave
ai-key-keep-hover = A chave vai para o cofre de senhas do sistema, nunca para um arquivo
ai-key-forget = Remover chave
ai-key-stored = A chave está no cofre de senhas.
ai-key-session = Não há cofre de senhas aqui. A chave é mantida até o syspad fechar.
ai-key-forgotten = A chave foi removida.
ai-key-failed = O cofre de senhas não removeu a chave.
ai-model = Modelo
ai-model-hint = Nome do modelo
ai-model-hint-program = Vazio para o habitual
ai-models = Listar modelos
ai-models-hover = Pergunta ao serviço quais modelos ele tem. Nenhuma nota é enviada.
ai-models-pick = Escolha um modelo
ai-models-found = { $n ->
    [one] { $n } modelo encontrado
   *[other] { $n } modelos encontrados
}
ai-needs = Recebe notas de projetos definidos como: { $level }
ai-names = Substituir nomes antes de enviar
ai-names-hover = Hosts, endereços e suas próprias palavras viram HOST-1 ou NAME-1, e voltam na resposta
ai-words = Suas próprias palavras, como clientes, uma por linha
ai-words-hint = Acme
ai-problem-off = Escolha uma IA em IA e agentes.
ai-problem-command = Digite o comando a executar.
ai-problem-model = Escolha um modelo.
ai-problem-address = O endereço não é válido. Ele tem a forma https://host/v1.
ai-problem-http = Este endereço precisa de https, ou o texto poderia ser lido no caminho.
ai-problem-program = O programa { $name } não está instalado.
ai-problem-no-key = Não há chave de API. Salve uma em IA e agentes.
ai-problem-key = O serviço não aceitou a chave: { $error }
ai-problem-service = O serviço respondeu com o erro { $status }: { $error }
ai-problem-refused = A IA não quis responder a isto.
ai-problem-empty = A IA não deu resposta.
ai-problem-time = A IA demorou demais.
ai-problem-stopped = Parado
ai-problem-failed = Não funcionou: { $error }
proposals-title = Propostas
proposals-count-hover = Uma IA quer escrever algo. Veja aqui
proposals-count = { $n ->
    [one] { $n } proposta
   *[other] { $n } propostas
}
proposals-none = Nenhuma proposta pendente.
proposal-previous = Anterior
proposal-next = Próxima
proposal-of = { $at } de { $count }
proposal-new = Nova nota em { $project }
proposal-edit = Alteração em { $note }
proposal-from = De { $agent }, { $when }
proposal-gap = { $n ->
    [one] { $n } linha sem alterações
   *[other] { $n } linhas sem alterações
}
proposal-more = { $n ->
    [one] { $n } outra linha não é mostrada
   *[other] { $n } outras linhas não são mostradas
}
proposal-check = Uma IA pode errar: confira antes de aceitar.
proposal-accept = Aceitar
proposal-discard = Descartar
proposal-moved = A nota mudou e esta proposta não serve mais. Descarte-a e pergunte de novo à IA.
proposal-secret = Esta alteração tocaria em um segredo, então não pode ser feita.
proposal-nothing = A nota já diz isso.
proposal-unsaved = A nota tem texto não salvo. Salve-a primeiro.
proposal-changed = A nota acabou de mudar. Veja as diferenças de novo.
proposal-failed = Não funcionou: { $error }
ask-what = O quê
ask-task-ask = Perguntar sobre a nota
ask-task-explain = Explicar a seleção
ask-task-review = Revisar a mudança
ask-task-metadata = Sugerir metadados
ask-task-incident = Escrever um incidente a partir de um texto
ask-task-change = Escrever uma mudança a partir de um texto
ask-task-procedure = Escrever um procedimento a partir do incidente
ask-task-handover = Escrever um relatório de passagem
ask-first-explain = Explique este texto.
ask-first-review = Revise esta mudança antes que seja feita.
ask-first-metadata = Sugira metadados para esta nota.
ask-first-incident = Escreva um incidente a partir deste texto.
ask-first-change = Escreva uma mudança a partir deste texto.
ask-first-procedure = Escreva um procedimento a partir deste incidente.
ask-first-handover = Escreva um relatório de passagem a partir destas notas.
ask-paste = Texto a usar
ask-paste-hint = Cole aqui logs, uma conversa ou um e-mail
ask-project = Projeto da nota
ask-days = Dias atrás
ask-only = Projeto
ask-all = Todos os projetos
ask-nothing = Não há texto para enviar.
ask-needs-ai = Isto precisa de uma IA que responda no syspad. Escolha uma em IA e agentes.
ask-saved = Meus pedidos
ask-save = Salvar pedido…
ask-save-hover = Guarda este pedido com um nome. Ele sincroniza com as notas
ask-remove = Remover pedido
ask-save-cancel = Não salvar
ask-bar = Perguntar à IA
ask-bar-hover = Pergunte sobre esta nota, ou deixe uma IA escrever um rascunho
answer-close = Fechar
answer-insert = Inserir na nota
answer-insert-hover = No cursor, ou no fim. Quem salva a nota é você
answer-now = A nota tem: { $value }
answer-new = Nunca usado antes: { $values }
answer-apply = Aplicar
answer-apply-hover = Coloca os valores marcados nos metadados. Quem salva a nota é você
answer-applied = Os metadados mudaram. Confira e salve a nota.
answer-other-note = Isto é sobre outra nota. Abra essa nota para aplicar.
answer-no-metadata = A nota ainda não tem metadados. Adicione primeiro.
answer-no-suggestions = A IA não sugeriu nada que sirva. Esta é a resposta dela:
proposal-problems = Ainda a corrigir:
palette-ask = IA: { $name }
ask-choose = (escolher)
meaning-damaged = O arquivo baixado está danificado. Tente de novo.
meaning-title = Busca por significado
meaning-about = Encontra notas pelo que dizem, não só pelas palavras: "sem espaço livre" encontra "Disco cheio" e, às vezes, notas em outro idioma. Funciona neste computador e nenhum texto sai dele.
meaning-needs = Precisa de um modelo de linguagem de huggingface.co: um download de { $size } MB.
meaning-download = Baixar
meaning-arrived = { $now } de { $all } MB
meaning-use = Usar a busca por significado
meaning-reading = Lendo as notas: { $part } %
meaning-remove = Remover o modelo
meaning-remove-hover = Apaga o modelo e o que ele anotou sobre suas notas. As notas ficam
meaning-failed = A busca por significado não funciona: { $error }
meaning-closest = Primeiro as mais próximas em significado
meaning-closest-hover = As notas mais próximas da sua busca, no máximo 20. Sempre há uma mais próxima, mesmo que nenhuma sirva
meaning-on = Buscar por significado
meaning-off = Buscar por palavras

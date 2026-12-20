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
editor-no-headings = Sem títulos
editor-empty-heading = (vazio)
editor-copy-selection = Copiar seleção
editor-copy-note = Copiar nota
editor-project = Projeto
editor-project-hover = Projeto desta nota. Vazio: desconhecido
editor-smaller = Texto menor
editor-larger = Texto maior

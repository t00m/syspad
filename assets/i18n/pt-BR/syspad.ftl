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

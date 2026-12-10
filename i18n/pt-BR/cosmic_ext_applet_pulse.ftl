# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Desconhecido
common-none = Nenhum
common-enabled = Ativado
common-disabled = Desativado
common-active = Ativo
common-paused = Pausado
common-pause = Pausar
common-reset = Redefinir
common-apply = Aplicar
common-cancel = Cancelar
common-save = Salvar
common-refresh = Atualizar
common-copy = Copiar
common-default = Padrão
common-custom = Personalizado

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA grande
contrast-low = Baixo

### Color Palettes
palette-system-native = Nativo do sistema (destaque ao vivo)
palette-teal-amber = Verde-azulado e âmbar
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Mapa de calor térmico
palette-monochrome = Monocromático
palette-cyberpunk-neon = Neon cyberpunk

### Top-Bar Item Categories
item-category-cpu = CPU
item-category-gpu = GPU
item-category-memory = Memória
item-category-fan-sensor = Ventoinha / Sensor
item-category-storage = Armazenamento
item-category-network = Rede
item-category-battery = Bateria
item-category-separator = Separador

### Top-Bar Layout Presets
preset-minimalist = Minimalista
preset-performance-pro = Desempenho Pro
preset-thermal-watcher = Monitor térmico
preset-power-bar = Barra de energia
preset-micro-rings-only = Apenas microanéis

### Flatpak Sandbox Notice
sandbox-flatpak-headline = Isolado no Flatpak — use o Monitor do sistema ou o `.deb` nativo para inspeção completa de processos e montagens do host
sandbox-open-system-monitor = Abrir Monitor do sistema
sandbox-open-system-monitor-desc = Abrir o Monitor do sistema do COSMIC no host para inspeção completa de processos e montagens

### Popover Shell, Header & Footer
popup-sampling-telemetry = Coletando telemetria…

header-tab-overview = Resumo
header-tab-cpu = CPU
header-tab-gpu = GPU
header-tab-fans = Sensores
header-tab-storage = Discos
header-tab-memory = Memória
header-tab-net = Rede
header-tab-power = Energia
header-tab-desc-selected = Aba { $label }, selecionada
header-tab-desc-switch = Alternar para a aba { $label }

header-power-profile-performance = Desempenho
header-power-profile-balanced = Equilibrado
header-power-profile-battery = Bateria
header-power-profile-power-saver = Economia

header-pause-name = Pausar telemetria em tempo real
header-pause-desc = Congelar atualizações de telemetria e gráficos no painel flutuante
header-pause-tooltip = Pausar telemetria em tempo real
header-pause-resume-name = Retomar telemetria em tempo real
header-pause-resume-desc = As atualizações de telemetria estão congeladas; ative para retomar a coleta em tempo real
header-pause-resume-tooltip = Telemetria pausada — clique para retomar

header-settings-name = Configurações
header-settings-desc = Abrir configurações do Pulse
header-settings-desc-active = Configurações do Pulse, selecionada
header-settings-tooltip = Configurações do Pulse
header-settings-tooltip-active = Configurações (ativo)

header-close-name = Fechar Pulse
header-close-desc = Fechar painel flutuante do Pulse
header-close-tooltip = Fechar painel flutuante

footer-customize-top-bar = Ajustar barra
footer-customize-top-bar-desc = Abrir as configurações do Pulse para personalizar indicadores e predefinições da barra superior
footer-system-monitor = Monitor sist.
footer-system-monitor-desc = Abrir o Monitor do sistema do COSMIC
footer-system-monitor-custom-desc = Abrir { $cmd }
footer-back-overview-desc = Voltar ao painel Resumo
footer-net-offline = Offline
footer-net-strip-desc = Abrir a aba de detalhes de rede

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (indicadores ocultos)
panel-fallback-name = Monitor de hardware Pulse
panel-pill-desc-selected = Selecionado; pressione para fechar o painel flutuante do Pulse
panel-pill-desc-open-close = Painel flutuante do Pulse aberto; pressione para fechar
panel-pill-desc-switch-tab = Alternar aba do painel flutuante do Pulse
panel-pill-desc-open = Abrir painel flutuante do Pulse
panel-a11y-telemetry = Telemetria de { $prefix }
panel-a11y-disabled = { $prefix } desativado
panel-pill-cpu = CPU
panel-pill-gpu = GPU
panel-pill-memory = Memória
panel-pill-sensor = Sensor
panel-pill-fan = Ventoinha
panel-pill-storage = Armazenamento
panel-pill-network = Rede
panel-pill-battery = Bateria
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Pacote de tema colado — clique em Importar para aplicar
applet-clipboard-empty = A área de transferência está vazia ou indisponível
applet-copied-hex = { $hex } copiado para a área de transferência
applet-custom-theme-name = Tema personalizado do Pulse
applet-exported-theme-bundle = Pacote de tema exportado
applet-copied-theme-bundle = Pacote de tema copiado para a área de transferência
applet-imported-theme-bundle = Pacote de tema importado e aplicado
applet-theme-bundle-err-too-large = O tamanho do pacote de tema ({ $bytes } bytes) excede o máximo de { $max } bytes
applet-theme-bundle-err-schema = Versão de esquema do pacote de tema { $version } não suportada (suportada: { $supported })
applet-theme-bundle-err-invalid-name = Nome inválido do pacote de tema: { $reason }
applet-theme-bundle-err-invalid-author = Autor inválido do pacote de tema: { $reason }
applet-theme-bundle-err-invalid-contrast = Taxa de contraste mínima inválida ({ $value }); esperado valor finito em [1.0, 21.0]
applet-theme-bundle-err-invalid-alpha = Valor alfa inválido para '{ $field }': { $value }; esperado valor finito em [0.0, 1.0]
applet-theme-bundle-err-ron-encode = Falha ao codificar pacote de tema RON: { $error }
applet-theme-bundle-err-ron-decode = Falha ao decodificar pacote de tema RON: { $error }
applet-theme-bundle-err-json-encode = Falha ao codificar pacote de tema JSON: { $error }
applet-theme-bundle-err-json-decode = Falha ao decodificar pacote de tema JSON: { $error }
applet-sent-test-alert = Alerta de teste enviado via { $backend }
applet-sysmon-invalid-chars = O comando do monitor do sistema não pode conter caracteres NUL nem quebras de linha
applet-sysmon-set = Comando do monitor do sistema definido como { $command }
applet-exported-config = Configuração v1 RON completa exportada
applet-export-config-failed = Falha ao exportar configuração: { $error }
applet-copied-config = Configuração RON completa copiada para a área de transferência
applet-reset-defaults-done = Todas as configurações do Pulse foram redefinidas para o padrão

### Desktop Alerts & Notifications
alerts-backend-portal = XDG Portal (org.freedesktop.portal.Notification)
alerts-backend-fdo = Notificações da área de trabalho (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse: Uso elevado de CPU
alerts-cpu-usage-warn-body = O uso da CPU atingiu { $usage }% (aviso ≥ { $threshold }%)
alerts-cpu-usage-critical-title = Pulse: Uso crítico de CPU
alerts-cpu-usage-critical-body = O uso da CPU atingiu { $usage }% (crítico ≥ { $threshold }%)
alerts-cpu-temp-warn-title = Pulse: Temperatura elevada da CPU
alerts-cpu-temp-critical-title = Pulse: Temperatura crítica da CPU
alerts-cpu-temp-body = A temperatura do pacote da CPU está em { $current } (limite ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse: Uso elevado de GPU
alerts-gpu-usage-warn-body = O uso da GPU atingiu { $usage }% (aviso ≥ { $threshold }%)
alerts-gpu-usage-critical-title = Pulse: Uso crítico de GPU
alerts-gpu-usage-critical-body = O uso da GPU atingiu { $usage }% (crítico ≥ { $threshold }%)
alerts-gpu-temp-warn-title = Pulse: Temperatura elevada da GPU
alerts-gpu-temp-critical-title = Pulse: Temperatura crítica da GPU
alerts-gpu-temp-body = A temperatura da GPU está em { $current } (limite ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse: Uso elevado de memória
alerts-memory-usage-warn-body = O uso de RAM atingiu { $usage }% (aviso ≥ { $threshold }%)
alerts-memory-usage-critical-title = Pulse: Uso crítico de memória
alerts-memory-usage-critical-body = O uso de RAM atingiu { $usage }% (crítico ≥ { $threshold }%)
alerts-swap-usage-warn-title = Pulse: Uso elevado de Swap
alerts-swap-usage-warn-body = O uso de Swap atingiu { $usage }% (aviso ≥ { $threshold }%)
alerts-swap-usage-critical-title = Pulse: Uso crítico de Swap
alerts-swap-usage-critical-body = O uso de Swap atingiu { $usage }% (crítico ≥ { $threshold }%)
alerts-disk-usage-warn-title = Pulse: Uso elevado de disco
alerts-disk-usage-warn-body = O sistema de arquivos { $mount } está { $usage }% cheio (aviso ≥ { $threshold }%)
alerts-disk-usage-critical-title = Pulse: Uso crítico de disco
alerts-disk-usage-critical-body = O sistema de arquivos { $mount } está { $usage }% cheio (crítico ≥ { $threshold }%)
alerts-battery-low-warn-title = Pulse: Bateria fraca
alerts-battery-low-warn-body = Bateria { $battery } com { $percent }% restante (aviso ≤ { $threshold }%)
alerts-battery-low-critical-title = Pulse: Nível crítico de bateria
alerts-battery-low-critical-body = Bateria { $battery } com { $percent }% restante (crítico ≤ { $threshold }%)
alerts-sensor-warn-title = Pulse: Alerta elevado de sensor — { $label }
alerts-sensor-critical-title = Pulse: Alerta crítico de sensor — { $label }
alerts-sensor-default-title = Pulse: Alerta de sensor — { $label }
alerts-sensor-body = { $label } atingiu { $current } (limite ≥ { $threshold })
alerts-test-title = Alerta de teste do Pulse
alerts-test-mode-enabled = ativados
alerts-test-mode-preview = prévia
alerts-test-body = Alertas da área de trabalho ({ $mode }) · { $count } regra(s) ativa(s) · Intervalo { $cooldown } s
alerts-err-both-failed = Falha no portal ({ $portal }); falha nas notificações da área de trabalho ({ $fdo })
alerts-err-dbus-timeout = Tempo esgotado ao conectar ao D-Bus de sessão
alerts-err-dbus-connect = Erro ao conectar ao D-Bus de sessão: { $error }
alerts-err-portal-timeout = Tempo esgotado na notificação do portal
alerts-err-fdo-timeout = Tempo esgotado na notificação da área de trabalho

# === Overview Cards ===
overview-severity-warn = aviso
overview-severity-critical = crítico

## Overview: CPU Card
overview-cpu-title = CPU
overview-cpu-sampling-cores = Coletando núcleos…
overview-cpu-fallback-model = Processador
overview-cpu-avg-freq = méd. { $freq }
overview-cpu-load-avg = carga { $load }
overview-cpu-load-5m = 5m { $load }
overview-cpu-sampling = coletando…
overview-cpu-cores-compact = { $total }n
overview-cpu-cores-online-compact = { $online }/{ $total }n
overview-cpu-a11y-name = Cartão de resumo da CPU
overview-cpu-a11y-utilization = { $model }, { $usage } de uso
overview-cpu-a11y-package-temp = pacote a { $temp }
overview-cpu-a11y-peak-freq = pico { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [0] { $count } núcleos
        [one] { $count } núcleo
       *[other] { $count } núcleos
    }
overview-cpu-a11y-cores-online = { $online } de { $total } núcleos ativos
overview-cpu-a11y-desc = { $summary }. Abrir aba detalhada de CPU.

## Overview: GPU Card
overview-gpu-title = GPU
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Acordando…
overview-gpu-status-sleeping-d3 = Suspensa (D3)
overview-gpu-software-display = Vídeo por software
overview-gpu-wakes-on-demand = Acorda sob demanda
overview-gpu-clock-bar-label = Clock GT
overview-gpu-status-standby = Em espera
overview-gpu-status-resuming = Retomando…
overview-gpu-runtime-pm = PM em execução
overview-gpu-no-supported = Sem GPU suportada
overview-gpu-none-detected = Nenhuma detectada
overview-gpu-unavailable = Indisponível
overview-gpu-drm-title = GPU { $vendor }
overview-gpu-drm-title-driver = GPU { $vendor } · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = iGPU { $vendor }
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = máx. { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Clocks
overview-gpu-footer-clock-range = Faixa de clock
overview-gpu-footer-max-clock = Clock máx.
overview-gpu-footer-driver = Driver
overview-gpu-a11y-name = Cartão de resumo da GPU
overview-gpu-a11y-name-named = Resumo da GPU: { $name }
overview-gpu-a11y-none = Nenhuma GPU suportada detectada. Abrir aba de GPU.
overview-gpu-a11y-active-nvidia = { $name } ativa em { $usage }, { $temp }, { $power }, VRAM { $vram }. Abrir aba de GPU.
overview-gpu-a11y-active-nvidia-hybrid = { $name } ativa em { $usage }, { $temp }, { $power }, VRAM { $vram }; { $companion } { $companion_status }. Abrir aba de GPU.
overview-gpu-a11y-state-waking-d3 = acordando de D3
overview-gpu-a11y-state-sleeping-d3 = suspensa em D3
overview-gpu-a11y-dormant = { $name } { $state }. Abrir aba de GPU.
overview-gpu-a11y-dormant-hybrid = { $name } { $state }; { $igpu } em { $value }. Abrir aba de GPU.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state }; { $igpu } em { $value }, { $detail }. Abrir aba de GPU.
overview-gpu-a11y-active-drm = { $name } ativa em { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. Abrir aba de GPU.

## Overview: Memory Card
overview-memory-title = Memória
overview-memory-zram = ZRAM
overview-memory-zswap = Zswap
overview-memory-swap = Swap
overview-memory-swapfile = Arquivo swap
overview-memory-swap-partition = Part. swap
overview-memory-disk-swap = Swap em disco
overview-memory-legend-active = Usada
overview-memory-legend-cache = Cache
overview-memory-legend-free = Livre
overview-memory-status-off = Desligada
overview-memory-status-idle = Ociosa
overview-memory-status-no-swap = Sem Swap
overview-memory-status-zram-only = Só ZRAM
overview-memory-status-high = Alto
overview-memory-status-crit = Crít.
overview-memory-a11y-name = Cartão de resumo de memória
overview-memory-a11y-sampling = Coletando telemetria de memória. Abrir aba detalhada de Memória.
overview-memory-a11y-ram = RAM { $percent }, { $used_of_total } ativa, { $cache } em cache, { $free } livre.
overview-memory-a11y-zram-compressed = ZRAM { $orig } ({ $compr } comprimido, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM ociosa.
overview-memory-a11y-no-swap = Nenhuma Swap configurada.
overview-memory-a11y-zram-only = Apenas ZRAM, sem Swap em disco.
overview-memory-a11y-disk-swap-idle = { $label } ociosa ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Abrir aba detalhada de Memória.

## Overview: Storage Card
overview-storage-title = Armazenamento
overview-storage-flatpak-sandbox-note = Capacidade de montagens do host oculta no sandbox Flatpak
overview-storage-mounts-unavailable-note = Capacidades dos sistemas de arquivos montados indisponíveis
overview-storage-smart-ok = SMART OK
overview-storage-smart-warn = AVISO SMART
overview-storage-read-only-badge = SL
overview-storage-wear = Desgaste { $percent }%
overview-storage-fallback-drive = Unidade
overview-storage-empty = Nenhum dispositivo de armazenamento ou montagem detectado
overview-storage-empty-flatpak = Nenhuma unidade UDisks2 ou de bloco detectada
overview-storage-more-mounts =
    { $count ->
        [0] +{ $count } montagens na aba Discos
        [one] +{ $count } montagem na aba Discos
       *[other] +{ $count } montagens na aba Discos
    }
overview-storage-a11y-name = Armazenamento
overview-storage-a11y-io = E/S agregada { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [0] { $count } sistemas de arquivos montados, maior uso { $percent } em { $mount }.
        [one] { $count } sistema de arquivos montado, maior uso { $percent } em { $mount }.
       *[other] { $count } sistemas de arquivos montados, maior uso { $percent } em { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [0] { $count } unidades via UDisks2.
        [one] { $count } unidade via UDisks2.
       *[other] { $count } unidades via UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Limite de aviso ativo.
overview-storage-a11y-critical = Alerta crítico de armazenamento ativo.
overview-storage-a11y-open-tab = Abrir aba de Discos.

## Overview: Fans & Thermals Card
overview-fans-title = Vent. e temp.
overview-fans-badge-crit = Crít.
overview-fans-badge-warn = Aviso
overview-fans-unit-rpm = RPM
overview-fans-passive-no-fans = Sem sensores de ventoinha
overview-fans-vm-empty-title = Sem sensores térmicos ou de ventoinha
overview-fans-vm-empty-sub = Sensores de hardware indisponíveis
overview-fans-all-hidden = Ventoinhas ocultas
overview-fans-overflow = +{ $count } · máx. { $max_rpm } RPM
overview-fans-no-board-thermals = Sem sensores térmicos na placa
overview-fans-thermals-hidden = Sensores térmicos ocultos
overview-fans-fallback-fan = Ventoinha { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = Wi-Fi
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Placa
overview-fans-thermal-battery = Bateria
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Cartão de resumo de ventoinhas e temperaturas
overview-fans-a11y-passive = Resfriamento passivo, nenhuma ventoinha detectada
overview-fans-a11y-all-hidden = Todas as ventoinhas detectadas estão ocultas
overview-fans-a11y-fan-item = { $label } { $rpm } RPM
overview-fans-a11y-fan-overflow = +{ $count } (máx. { $max_rpm } RPM)
overview-fans-a11y-fans-list = Ventoinhas: { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp } aviso
overview-fans-a11y-thermal-item-critical = { $label } { $temp } crítico
overview-fans-a11y-thermals-list = Temperaturas: { $items }
overview-fans-a11y-open-tab = Abrir aba detalhada de Ventoinhas e Sensores
overview-fans-a11y-open-tab-warn = Limite térmico de aviso excedido; abrir aba de Ventoinhas e Sensores
overview-fans-a11y-open-tab-critical = Limite térmico crítico excedido; abrir aba de Ventoinhas e Sensores

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Rede
tab-net-empty-no-interfaces-title = Nenhuma interface de rede
tab-net-empty-no-interfaces-subtitle = Nenhuma interface de rede foi detectada neste host.
tab-net-empty-filtered-title = Todas as interfaces ocultas
tab-net-empty-filtered-both = { $virtual_count } interfaces virtuais e { $vpn_count } VPN estão ocultas. Use os botões de filtro acima para exibi-las.
tab-net-empty-filtered-virtual =
    { $count ->
        [0] { $count } interfaces virtuais/de contêiner estão ocultas. Ative o filtro Virtual acima para exibi-las.
        [one] { $count } interface virtual/de contêiner está oculta. Ative o filtro Virtual acima para exibi-la.
       *[other] { $count } interfaces virtuais/de contêiner estão ocultas. Ative o filtro Virtual acima para exibi-las.
    }
tab-net-empty-filtered-vpn =
    { $count ->
        [0] { $count } interfaces VPN estão ocultas. Ative o filtro VPN acima para exibi-las.
        [one] { $count } interface VPN está oculta. Ative o filtro VPN acima para exibi-la.
       *[other] { $count } interfaces VPN estão ocultas. Ative o filtro VPN acima para exibi-las.
    }
tab-net-empty-filtered-generic = Todas as interfaces estão atualmente ocultas pelos filtros ativos.
tab-net-link-up = Ativa
tab-net-link-lower-layer-down = Sem sinal
tab-net-link-dormant = Inativa
tab-net-link-down = Desconectada
tab-net-link-unknown = Desconhecido
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = Wi-Fi
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Ponte
tab-net-kind-virtual = Virtual
tab-net-kind-loopback = Loopback
tab-net-kind-other = Outra
tab-net-summary-primary = Principal: { $name }
tab-net-summary-physical-up = { $active }/{ $total } físicas ativas
tab-net-summary-no-physical = Sem interfaces físicas
tab-net-summary-phys-count = { $count } fís.
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } virt.
tab-net-filter-virtual-count = Virtual ({ $count })
tab-net-filter-virtual-hidden = Virtual ({ $count } ocultas)
tab-net-filter-virtual-a11y-empty = Alternar interfaces virtuais e de contêiner (0 detectadas)
tab-net-filter-virtual-a11y-hide =
    { $count ->
        [0] Ocultar { $count } interfaces virtuais e de contêiner (lo, docker, bridges, veth)
        [one] Ocultar { $count } interface virtual ou de contêiner (lo, docker, bridges, veth)
       *[other] Ocultar { $count } interfaces virtuais e de contêiner (lo, docker, bridges, veth)
    }
tab-net-filter-virtual-a11y-show =
    { $count ->
        [0] Mostrar { $count } interfaces virtuais e de contêiner ocultas (lo, docker, bridges, veth)
        [one] Mostrar { $count } interface virtual ou de contêiner oculta (lo, docker, bridges, veth)
       *[other] Mostrar { $count } interfaces virtuais e de contêiner ocultas (lo, docker, bridges, veth)
    }
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN ({ $count } ocultas)
tab-net-filter-vpn-a11y-empty = Alternar interfaces de túnel VPN e Tailscale (0 detectadas)
tab-net-filter-vpn-a11y-hide =
    { $count ->
        [0] Ocultar { $count } interfaces de túnel VPN e Tailscale
        [one] Ocultar { $count } interface de túnel VPN e Tailscale
       *[other] Ocultar { $count } interfaces de túnel VPN e Tailscale
    }
tab-net-filter-vpn-a11y-show =
    { $count ->
        [0] Mostrar { $count } interfaces de túnel VPN e Tailscale ocultas
        [one] Mostrar { $count } interface de túnel VPN e Tailscale oculta
       *[other] Mostrar { $count } interfaces de túnel VPN e Tailscale ocultas
    }
tab-net-sparkline-max = máx. { $ceiling }
tab-net-label-session = Sessão
tab-net-label-since-boot = Desde a inicialização
tab-net-errors-and-drops = Erros / Descartes
tab-net-errors = Erros
tab-net-drops = Descartes
tab-net-errors-drops-summary = Err ↓{ $rx_err } ↑{ $tx_err } · Desc ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Desconectado
tab-net-wifi-hidden = Rede oculta

### Power Tab
tab-power-desktop-empty-title = Energia de desktop · Sem bateria
tab-power-desktop-empty-online = Alimentação CA conectada. O perfil de energia do sistema e o estado gráfico são exibidos abaixo.
tab-power-desktop-empty-on-battery = Rede elétrica desconectada sem bateria detectada. O perfil de energia do sistema e o estado gráfico são exibidos abaixo.
tab-power-desktop-empty-unknown = CA desconhecida — nenhuma bateria detectada. O perfil de energia do sistema e o estado gráfico são exibidos abaixo.
tab-power-ac-online = Na tomada (CA)
tab-power-ac-on-battery = Na bateria
tab-power-ac-unknown = CA desconhecida
tab-power-battery-numbered = Bateria { $index }
tab-power-battery-named = Bateria · { $name }
tab-power-status-charging = Carregando
tab-power-status-discharging = Descarregando
tab-power-status-full = Completa
tab-power-status-not-charging = Não carregando
tab-power-status-unknown = Desconhecido
tab-power-alert-critical = Nível crítico de bateria (≤ { $percent }%)
tab-power-alert-critical-charging = Nível crítico de bateria (≤ { $percent }%) · Carregando
tab-power-alert-low = Aviso de bateria fraca (≤ { $percent }%)
tab-power-alert-low-charging = Aviso de bateria fraca (≤ { $percent }%) · Carregando
tab-power-duration-under-min = <1m
tab-power-duration-over-99h = 99h+
tab-power-duration-hours-mins = { $hours }h { $mins }m
tab-power-duration-mins = { $mins }m
tab-power-eta-remaining = { $duration } restantes
tab-power-eta-until-full = { $duration } até completar
tab-power-eta-fully-charged = Carga completa
tab-power-eta-not-charging-ac = Não carregando (na tomada)
tab-power-label-voltage-current = Tensão / Corrente
tab-power-label-stored-full = Armazenada / Cheia
tab-power-label-design-capacity = Capacidade de projeto
tab-power-label-battery-health = Saúde da bateria
tab-power-label-cycle-count = Contagem de ciclos
tab-power-label-charge-thresholds = Limites de carga
tab-power-unavailable = Indisponível
tab-power-cycles-not-reported = Não informado
tab-power-cycles-not-reported-zero = Não informado (0)
tab-power-cycles-count =
    { $count ->
        [0] { $count } ciclos
        [one] { $count } ciclo
       *[other] { $count } ciclos
    }
tab-power-thresholds-start-stop = Início { $start }% · Parada { $stop }%
tab-power-thresholds-start-only = Início { $start }%
tab-power-thresholds-stop-only = Parada { $stop }%
tab-power-thresholds-unsupported = Padrão / Não suportado
tab-power-section-system-power = Energia e gráficos do sistema
tab-power-badge-read-only = Somente leitura
tab-power-label-power-profile = Perfil de energia
tab-power-label-cpu-governor = Governador da CPU
tab-power-label-cpu-epp = Preferência energética
tab-power-label-gpu-power = Consumo da GPU
tab-power-label-graphics-mode = Modo gráfico
tab-power-label-discrete-gpu = GPU dedicada
tab-power-profile-performance = Desempenho
tab-power-profile-balanced = Equilibrado
tab-power-profile-battery = Bateria
tab-power-profile-power-saver = Economia de energia
tab-power-gfx-integrated = Integrada
tab-power-gfx-hybrid = Híbrido
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Computação
tab-power-dgpu-powered-off = Desligada
tab-power-dgpu-active = Ativa
tab-power-dgpu-suspended-d3cold = Suspensa (D3cold)
tab-power-dgpu-transitioning = Em transição
tab-power-dgpu-none-detected = Nenhuma detectada
tab-power-dgpu-nvidia-fallback = GPU NVIDIA · { $bdf }
tab-power-dgpu-vendor-fallback = GPU { $vendor } · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = Sem sensores de hardware
tab-sensors-empty-no-sensors-subtitle = Nenhum canal legível de ventoinha ou sensor hwmon do Linux foi detectado neste sistema.
tab-sensors-empty-all-hidden-title = Todos os sensores ocultos
tab-sensors-empty-all-hidden-subtitle =
    { $count ->
        [0] Nenhum dos { $count } sensores hwmon detectados está visível na sua configuração.
        [one] O sensor hwmon detectado ({ $count }) está atualmente oculto na sua configuração.
       *[other] Todos os { $count } sensores hwmon detectados estão atualmente ocultos na sua configuração.
    }
tab-sensors-hidden-count =
    { $count ->
        [0] { $count } sensores ocultos pela configuração
        [one] { $count } sensor oculto pela configuração
       *[other] { $count } sensores ocultos pela configuração
    }
tab-sensors-section-fans = Ventoinhas
tab-sensors-fans-count =
    { $count ->
        [0] { $count } ventoinhas
        [one] { $count } ventoinha
       *[other] { $count } ventoinhas
    }
tab-sensors-fan-numbered = Ventoinha { $index }
tab-sensors-fan-pwm = PWM { $percent }%
tab-sensors-fan-max = máx. { $rpm }
tab-sensors-fan-target = alvo { $rpm } RPM
tab-sensors-fan-tachometer = Tacômetro
tab-sensors-chip-sensor-count =
    { $count ->
        [0] { $count } sensores
        [one] { $count } sensor
       *[other] { $count } sensores
    }
tab-sensors-badge-crit = Crít.
tab-sensors-badge-warn = Aviso
tab-sensors-badge-fault = Falha
tab-sensors-pin = Fixar
tab-sensors-pinned = Fixado
tab-sensors-pin-a11y = Fixar { $label } na barra superior
tab-sensors-unpin-a11y = Desafixar { $label } da barra superior
tab-sensors-tag-fan = Vent.
tab-sensors-tag-cpu = CPU
tab-sensors-tag-gpu = GPU
tab-sensors-tag-ddr5 = DDR5
tab-sensors-tag-ram = RAM
tab-sensors-tag-nvme = NVMe
tab-sensors-tag-drive = Disco
tab-sensors-tag-wifi = Wi-Fi
tab-sensors-tag-nic = NIC
tab-sensors-tag-acpi = ACPI
tab-sensors-tag-board = Placa
tab-sensors-tag-usbc = USB-C
tab-sensors-tag-power = Energia
tab-sensors-fault-reported = Falha de sensor relatada
tab-sensors-bound-min = mín. { $value }
tab-sensors-bound-max = máx. { $value }
tab-sensors-bound-crit = crít. { $value }
tab-sensors-bound-range = faixa { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = As montagens do sistema de arquivos do host estão ocultas no sandbox Flatpak; exibindo diagnósticos de unidades UDisks2.
tab-storage-empty-title = Nenhum dispositivo de armazenamento
tab-storage-empty-subtitle = Nenhum dispositivo de bloco ou sistema de arquivos montado foi detectado.
tab-storage-section-smart = Diagnósticos SMART
tab-storage-smart-empty = Telemetria SMART do UDisks2 indisponível ou aguardando primeira leitura
tab-storage-smart-virtual-note = O diagnóstico SMART não está disponível em discos virtuais.
tab-storage-smart-refreshing-msg = Consultando diagnósticos SMART do UDisks2…
tab-storage-refreshing = Atualizando…
tab-storage-refresh-a11y = Forçar atualização imediata somente leitura dos diagnósticos SMART do UDisks2
tab-storage-smart-badge-ok = SMART OK
tab-storage-smart-badge-warn = AVISO SMART
tab-storage-smart-badge-na = SMART N/D
tab-storage-smart-warning = Aviso: { $details }
tab-storage-smart-no-counters = Nenhum contador SMART detalhado informado
tab-storage-drive-fallback = Unidade
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Virt
tab-storage-metric-temp = Temp.
tab-storage-metric-wear = Desgaste
tab-storage-metric-avail-spare = Reserva disp.
tab-storage-metric-data-written = Dados gravados
tab-storage-metric-power-on = Tempo ligado
tab-storage-metric-media-errors = Erros de mídia
tab-storage-metric-data-read = Dados lidos
tab-storage-metric-unsafe-off = Deslig. inseguros
tab-storage-metric-power-cycles = Ciclos de energia
tab-storage-metric-bad-sectors = Setores defeituosos
tab-storage-smart-cache-ttl = cache { $ttl } s
tab-storage-smart-cache-secs-ago = cache { $ttl } s · há { $age } s
tab-storage-smart-cache-mins-ago = cache { $ttl } s · há { $age } min
tab-storage-smart-cache-hours-ago = cache { $ttl } s · há { $age } h
tab-storage-power-on-hours = { $hours } h
tab-storage-section-block-io = E/S de bloco
tab-storage-io-read-rate = L: { $rate }
tab-storage-io-write-rate = E: { $rate }
tab-storage-io-busy = { $percent } ocupado
tab-storage-section-mounts = Sistemas de arquivos montados
tab-storage-mounts-count =
    { $count ->
        [0] { $count } volumes
        [one] { $count } volume
       *[other] { $count } volumes
    }
tab-storage-mounts-empty = Nenhum sistema de arquivos local montado informado.
tab-storage-badge-ro = SL
tab-storage-mount-free = { $size } livres

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60s
tabs-history-range-5m = 5m
tabs-history-range-60s-desc = Exibir histórico de telemetria de 60 segundos
tabs-history-range-5m-desc = Exibir histórico de telemetria de 5 minutos reduzido

### CPU Tab
tab-cpu-title = CPU
tab-cpu-default-model = Processador
tab-cpu-freq-max = Máx.
tab-cpu-freq-avg = Méd.
tab-cpu-core-count =
    { $count ->
        [0] { $count } núcleos
        [one] { $count } núcleo
       *[other] { $count } núcleos
    }
tab-cpu-cores-online = { $online }/{ $total } ativos
tab-cpu-history-sampling = Coletando histórico…
tab-cpu-history-60s = Histórico de 60s · 0–100%
tab-cpu-history-5m-downsampled = Histórico de 5m (reduzido) · 0–100%
tab-cpu-history-5m-warming-up = Histórico de 5m (aquecendo) · 0–100%
tab-cpu-breakdown-user = Usuário
tab-cpu-breakdown-sys = Sistema
tab-cpu-breakdown-iowait = Espera E/S
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Roubo
tab-cpu-section-scheduler = Sistema e escalonador
tab-cpu-label-governor = Governador
tab-cpu-label-scaling-driver = Driver de frequência
tab-cpu-label-epp = Pref. energia/desempenho
tab-cpu-label-load-avg = Carga média (1m / 5m / 15m)
tab-cpu-label-scheduler-entities = Entidades do escalonador
tab-cpu-scheduler-entities-value = { $runnable } executáveis / { $total } no total
tab-cpu-label-tasks = Tarefas (Em exec. / Bloq.)
tab-cpu-tasks-value = { $running } em execução / { $blocked } bloqueadas
tab-cpu-label-context-switches = Trocas de contexto
tab-cpu-label-interrupts = Interrupções
tab-cpu-section-per-core = Uso por núcleo
tab-cpu-sampling-per-core = Coletando telemetria por núcleo…
tab-cpu-core-offline = inativo
tab-cpu-core-temps-title = Temperaturas de núcleo / pastilha
tab-cpu-core-temps-peak = Temperaturas de núcleo / pastilha · pico { $peak }
tab-cpu-core-temps-unavailable = Sensores térmicos por núcleo indisponíveis (--)
tab-cpu-core-temps-unavailable-pkg = Sensores térmicos por núcleo indisponíveis · Pacote { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [0] { $cores } · { $count } sensores
        [one] { $cores } · { $count } sensor
       *[other] { $cores } · { $count } sensores
    }
tab-cpu-per-core-summary-pkg = { $cores } · Pac. { $temp }
tab-cpu-section-top-processes = Processos com mais uso de CPU
tab-cpu-sampling-processes = Coletando processos ativos do host…
tab-cpu-top-count = Top { $count }
tab-cpu-col-process = Processo
tab-cpu-col-pid-threads-state = PID · Thr · Estado
tab-cpu-col-cpu = CPU
tab-cpu-process-unknown = <desconhecido>
tab-cpu-process-meta = PID { $pid } · { $threads }t · { $state }
tab-cpu-flatpak-process-detail = A lista de processos do host está isolada dentro do Flatpak.

### GPU Tab
tab-gpu-empty-title = Nenhuma GPU detectada
tab-gpu-empty-subtitle = Nenhum adaptador gráfico NVIDIA NVML ou DRM do Linux foi detectado neste sistema.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Acordando
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = ativa
tab-gpu-state-sleeping-d3 = suspensa em D3
tab-gpu-state-waking-d3 = acordando de D3
tab-gpu-selector-selected-desc = { $name } ({ $state }), selecionada
tab-gpu-selector-select-desc = Selecionar { $name } ({ $state })
tab-gpu-hero-core = Núcleo
tab-gpu-hero-busy = Uso
tab-gpu-hero-clock = Clock
tab-gpu-hero-state = Estado
tab-gpu-mem-util-inline = Mem. { $percent }
tab-gpu-badge-throttled = Limitada
tab-gpu-subtitle-driver = Driver { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Usada
tab-gpu-vram-free = Livre
tab-gpu-vram-total = Total
tab-gpu-label-memory-controller = Controlador de memória
tab-gpu-label-gtt-memory = Memória GTT
tab-gpu-section-power-cooling = Energia e resfriamento
tab-gpu-power-pending-after-wake = Consumo pendente ou filtrado após despertar.
tab-gpu-label-power-draw = Consumo
tab-gpu-label-power-limit = Limite de potência
tab-gpu-label-die-temp = Temperatura do núcleo
tab-gpu-label-hotspot-temp = Temperatura de ponto quente
tab-gpu-label-memory-temp = Temperatura da memória
tab-gpu-label-fan-speed = Velocidade da ventoinha
tab-gpu-section-clocks-pcie-media = Clocks, PCIe e mídia
tab-gpu-label-graphics-clock = Clock gráfico
tab-gpu-label-memory-clock = Clock de memória
tab-gpu-label-sm-clock = Clock SM
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Codificador (NVENC)
tab-gpu-label-decoder-nvdec = Decodificador (NVDEC)
tab-gpu-section-clocks-device = Clocks e dispositivo
tab-gpu-label-actual-clock = Clock real
tab-gpu-label-current-clock = Clock atual
tab-gpu-label-min-max-clock = Clock mín. / máx.
tab-gpu-label-min-clock = Clock mínimo
tab-gpu-label-max-clock = Clock máximo
tab-gpu-gt0-render = GT0 (Renderização)
tab-gpu-gt1-media = GT1 (Mídia)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Temperatura
tab-gpu-label-vendor = Fabricante
tab-gpu-label-driver = Driver
tab-gpu-label-drm-card = Placa DRM
tab-gpu-label-pci-address = Endereço PCI
tab-gpu-label-gpu = GPU
tab-gpu-label-vram-capacity = Capacidade VRAM
tab-gpu-label-rtd3-guard = Proteção RTD3
tab-gpu-label-runtime-pm = PM em execução
tab-gpu-pm-transitioning = Em transição
tab-gpu-pm-suspended-d3 = Suspensa (D3)
tab-gpu-status-waking = Acordando…
tab-gpu-status-sleeping-d3 = Suspensa (D3)
tab-gpu-status-standby = Em espera
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = A GPU está em transição entre D0 e D3; nenhuma consulta NVML é feita até o estado de energia estabilizar para preservar a bateria e evitar travamentos ao despertar.
tab-gpu-nvidia-d3-note = Nenhuma consulta NVML é feita enquanto esta GPU permanece suspensa em D3cold, preservando a autonomia sem acordar a GPU dedicada.
tab-gpu-drm-waking-note = A GPU está mudando de estado de energia; consultas de frequência DRM e sysfs hwmon ficam pausadas até o dispositivo estabilizar.
tab-gpu-drm-d3-note = Nenhuma leitura de frequência DRM ou sysfs hwmon é feita enquanto suspensa em D3cold para poupar bateria sem acordar a GPU.
tab-gpu-section-fdinfo = Uso de motores (fdinfo)
tab-gpu-fdinfo-on = fdinfo: Ativo
tab-gpu-fdinfo-off = fdinfo: Inativo
tab-gpu-fdinfo-disable-desc = Desativar perfilamento opcional de motores GPU em /proc/<pid>/fdinfo do mesmo UID
tab-gpu-fdinfo-enable-desc = Ativar perfilamento opcional de motores GPU em /proc/<pid>/fdinfo do mesmo UID enquanto a aba GPU estiver aberta
tab-gpu-fdinfo-disabled-note = Desativado por padrão. Ativar fdinfo inspeciona /proc/<pid>/fdinfo do mesmo UID APENAS enquanto a aba GPU está aberta para mostrar o uso por motor (Renderização, Vídeo, Computação, Cópia).
tab-gpu-fdinfo-idle = Ociosa / nenhum cliente DRM ativo
tab-gpu-flatpak-fdinfo-detail = A inspeção fdinfo de GPU entre processos está isolada dentro do Flatpak.
tab-gpu-throttle-hw-thermal = Térmico HW
tab-gpu-throttle-power-brake = Freio de energia
tab-gpu-throttle-hw-slowdown = Redução HW
tab-gpu-throttle-sw-thermal = Térmico SW
tab-gpu-throttle-power-cap = Limite de energia
tab-gpu-throttle-sync-boost = Sync Boost
tab-gpu-throttle-app-clocks = Clocks de app
tab-gpu-throttle-display-clock = Clock de tela
tab-gpu-throttle-flags = Flags 0x{ $hex }
tab-gpu-nvidia-default-title = GPU NVIDIA
tab-gpu-pill-nvidia-dgpu = dGPU NVIDIA
tab-gpu-drm-title-intel-igpu = GPU integrada Intel
tab-gpu-drm-title-intel = Gráficos Intel
tab-gpu-drm-title-amd-dgpu = dGPU AMD Radeon
tab-gpu-drm-title-amd = Gráficos AMD
tab-gpu-drm-title-amd-apu = Gráficos AMD Radeon
tab-gpu-drm-title-nvidia = GPU DRM NVIDIA
tab-gpu-drm-title-generic = Gráficos DRM
tab-gpu-drm-title-driver = GPU DRM ({ $driver })
tab-gpu-pill-intel-igpu = iGPU Intel
tab-gpu-pill-intel-dgpu = dGPU Intel
tab-gpu-pill-amd-dgpu = dGPU AMD
tab-gpu-pill-amd-igpu = iGPU AMD
tab-gpu-pill-amd = GPU AMD
tab-gpu-pill-nvidia-drm = NVIDIA DRM
tab-gpu-pill-drm-generic = GPU DRM
tab-gpu-engine-render = Renderização
tab-gpu-engine-graphics = Gráficos
tab-gpu-engine-compute = Computação
tab-gpu-engine-video = Vídeo
tab-gpu-engine-video-enhance = Aprimor. de vídeo
tab-gpu-engine-copy = Cópia
tab-gpu-engine-dma-copy = Cópia DMA
tab-gpu-engine-encode = Codificação
tab-gpu-engine-decode = Decodificação
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Vídeo (VCN)
tab-gpu-engine-video-uvd = Vídeo (UVD)
tab-gpu-engine-encode-vce = Codificação (VCE)
tab-gpu-engine-generic = Motor

### Memory Tab
tab-memory-title = Memória
tab-memory-status-high = Alto
tab-memory-status-critical = Crítico
tab-memory-status-idle = Ociosa
tab-memory-legend-used = Usada
tab-memory-legend-cache = Cache
tab-memory-legend-free = Livre
tab-memory-label-active = Ativa
tab-memory-label-inactive = Inativa
tab-memory-label-cached = Em cache
tab-memory-label-buffers = Buffers
tab-memory-label-available = Disponível
tab-memory-label-usable-total = Utilizável / Total
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Compartilhada
tab-memory-label-dirty = Suja
tab-memory-slab-with-recl = { $total } ({ $recl } recl.)
tab-memory-slab-recl-only = { $recl } recl.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } grav.)
tab-memory-section-history = Histórico de RAM
tab-memory-history-peak = Pico { $percent }
tab-memory-sampling-history = Coletando histórico de RAM…
tab-memory-section-zram = Compressão ZRAM
tab-memory-zram-device-count =
    { $count ->
        [0] { $count } dispositivos
        [one] { $count } dispositivo
       *[other] { $count } dispositivos
    }
tab-memory-zram-disksize = Tamanho do disco
tab-memory-zram-priority = Prioridade
tab-memory-zram-uncompressed = Não comprimido
tab-memory-zram-compressed = Comprimido
tab-memory-zram-allocator = Alocador
tab-memory-zram-ram-saved = RAM economizada
tab-memory-zram-not-configured = ZRAM: Não configurada
tab-memory-section-swap-and-zram = Swap e ZRAM
tab-memory-section-disk-swap = Swap em disco
tab-memory-swap-total = Swap total
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Disco
tab-memory-swap-not-configured = Não configurada
tab-memory-swap-zram-only = Apenas ZRAM
tab-memory-swap-empty-none = Nenhum dispositivo de Swap em disco ou ZRAM configurado neste host.
tab-memory-swap-empty-disk = Nenhum arquivo swap ou partição swap em disco configurado.
tab-memory-swap-priority-value = pri { $priority }
tab-memory-system-swap = Swap do sistema
tab-memory-swap-kind-file = Arquivo
tab-memory-swap-kind-partition = Partição
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Swap
tab-memory-section-top-processes = Processos com mais uso de memória
tab-memory-processes-col-rss-ram = RSS / RAM
tab-memory-sampling-processes = Coletando memória de processos…
tab-memory-process-unknown = [desconhecido]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = A lista de memória de processos do host está isolada dentro do Flatpak.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Barra
settings-tab-colors = Cores
settings-tab-sensors = Sensores
settings-tab-alerts = Alertas
settings-tab-general = Geral
settings-tab-top-bar-desc = Personalizar indicadores da barra superior, predefinições e ação ao clicar no painel
settings-tab-colors-desc = Personalizar paletas de cores, cores RGBA por módulo e contraste WCAG
settings-tab-sensors-desc = Configurar apelidos de sensores hwmon, sensores ocultos, interfaces de rede e sondas de GPU
settings-tab-alerts-desc = Configurar alertas por limite e notificações da área de trabalho
settings-tab-general-desc = Configurar intervalos de coleta, unidades, comando do monitor do sistema e backup
settings-tab-selected-desc = Seção de configurações { $section }, selecionada
settings-seconds-short = { $value } s

### Color & Hex Studio Widget
color-studio-default-theme-name = Tema personalizado do Pulse
color-studio-element-icon = Ícone
color-studio-element-primary-text = Texto principal
color-studio-element-secondary-text = Texto secundário
color-studio-element-graph-stroke = Traço de gráfico / anel
color-studio-element-graph-fill = Preenchimento do gráfico e opacidade
color-studio-element-pill-bg = Fundo do indicador
color-studio-element-pill-border = Borda do indicador
color-studio-element-warn = Limite de aviso
color-studio-element-critical = Limite crítico
color-studio-element-short-icon = Ícone
color-studio-element-short-primary-text = Texto princ.
color-studio-element-short-secondary-text = Texto sec.
color-studio-element-short-graph-stroke = Traço gráf.
color-studio-element-short-graph-fill = Preench. gráf.
color-studio-element-short-pill-bg = Fundo ind.
color-studio-element-short-pill-border = Borda ind.
color-studio-element-short-warn = Aviso
color-studio-element-short-critical = Crítico
color-studio-target-global = Global · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = CPU
color-studio-module-gpu = GPU
color-studio-module-memory = Memória
color-studio-module-thermal = Térmico
color-studio-module-fan = Ventoinha
color-studio-module-storage = Armazenamento
color-studio-module-network = Rede
color-studio-module-battery = Bateria
color-studio-stop-normal = Normal
color-studio-stop-warn = Aviso
color-studio-stop-critical = Crítico
color-studio-stop-sub = Parada { $stop } · { $hex }
color-studio-stop-name = Parada de limite { $stop }
color-studio-stop-desc = Selecionar cor da parada { $stop } para edição HSVA e HEX
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Contraste abaixo de { $ratio }:1 no painel ativo do COSMIC
color-studio-fix-contrast = Corrigir contraste
color-studio-fix-contrast-desc = Ajustar luminosidade ou opacidade para atingir a taxa de contraste WCAG alvo
color-studio-fill-opacity-sub = Opacidade de preenchimento { $percent }% (herda a matiz do traço)
color-studio-area-fill-opacity = Opacidade do preenchimento de área
color-studio-graph-fill-opacity-a11y = Opacidade de preenchimento do gráfico
color-studio-graph-fill-opacity-desc = Ajustar a porcentagem de opacidade de preenchimento do minigráfico
color-studio-hex-placeholder = #RRGGBB ou #RRGGBBAA
color-studio-hex-hint = Digite #RGB, #RGBA, #RRGGBB ou #RRGGBBAA
color-studio-hex-err-empty = A string de cor HEX está vazia
color-studio-hex-err-prefix = A cor HEX contém espaços inesperados ou prefixo '#' duplicado
color-studio-hex-err-length = Comprimento de cor HEX inválido ({ $actual }); esperados 3, 4, 6 ou 8 dígitos hexadecimais
color-studio-hex-err-digit = Dígito hexadecimal inválido '{ $ch }' no índice { $index }
color-studio-hex-apply-desc = Aplicar cor HEX digitada
color-studio-hex-copy-desc = Copiar cor HEX ativa para a área de transferência
color-studio-paste = Colar
color-studio-hex-paste-desc = Colar cor HEX da área de transferência
color-studio-channel-hue = Matiz
color-studio-channel-hue-desc = Ângulo de matiz em graus
color-studio-channel-saturation = Saturação
color-studio-channel-saturation-desc = Porcentagem de saturação da cor
color-studio-channel-value = Brilho
color-studio-channel-value-desc = Porcentagem de brilho da cor
color-studio-channel-alpha = Alfa
color-studio-channel-alpha-desc = Opacidade alfa da cor de 0 a 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Modo de cor
color-studio-mode-solid = Sólido
color-studio-mode-solid-desc = Editar uma única cor RGBA sólida
color-studio-mode-threshold = Limite
color-studio-mode-threshold-desc = Editar paradas de cor dinâmicas Normal / Aviso / Crítico
color-studio-transition = Transição
color-studio-transition-step = Degrau
color-studio-transition-step-desc = Trocar imediatamente nos limites de aviso e crítico
color-studio-transition-smooth = Gradiente suave
color-studio-transition-smooth-desc = Interpolar suavemente entre as paradas Normal, Aviso e Crítico
color-studio-curated-swatches = Amostras selecionadas
color-studio-recent-colors = Cores personalizadas recentes
color-studio-recent-empty = Cores HEX ou amostras aplicadas aparecem aqui (máx. 8)
color-studio-recent-swatch-name = Recente { $index } ({ $hex })
color-studio-swatch-apply-desc = Aplicar amostra { $name } ({ $hex })
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = Ciano COSMIC
color-studio-swatch-teal = Verde-azulado
color-studio-swatch-sapphire = Safira
color-studio-swatch-indigo = Índigo
color-studio-swatch-amethyst = Ametista
color-studio-swatch-rose = Rosa
color-studio-swatch-coral = Coral
color-studio-swatch-amber = Âmbar
color-studio-swatch-emerald = Esmeralda
color-studio-swatch-mint = Menta
color-studio-swatch-sky = Céu
color-studio-swatch-lavender = Lavanda
color-studio-swatch-crimson = Carmesim
color-studio-swatch-gold = Ouro
color-studio-swatch-lime = Lima
color-studio-swatch-cobalt = Cobalto
color-studio-swatch-slate = Ardósia
color-studio-swatch-graphite = Grafite
color-studio-swatch-charcoal = Carvão
color-studio-swatch-ink = Tinta
color-studio-swatch-frost = Geada
color-studio-swatch-cloud = Nuvem
color-studio-swatch-glass-dark = Vidro escuro
color-studio-swatch-glass-light = Vidro claro

### Settings: Colors Sub-Tab
settings-colors-palette-title = Paleta de cores
settings-colors-live-dark-sync = Sinc. escura ao vivo
settings-colors-live-light-sync = Sinc. clara ao vivo
settings-colors-palette-apply-desc = Aplicar paleta de cores { $palette }
settings-colors-contrast-title = Legibilidade e guarda de contraste
settings-colors-contrast-auto-adjust = Ajustar automaticamente para leitura clara/escura
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Contraste mín. { $ratio }:1
settings-colors-min-contrast-preset-desc = Definir meta mínima de contraste WCAG como { $ratio }:1
settings-colors-min-contrast-slider-name = Taxa de contraste WCAG mínima
settings-colors-min-contrast-slider-desc = Ajustar taxa de contraste mínima alvo de 1.0 a 10.0
settings-colors-overrides-active = Sobreposições globais ou por módulo ativas
settings-colors-overrides-clean = Todos os módulos usando padrões da paleta
settings-colors-reset-all = Redefinir tudo para a paleta
settings-colors-reset-all-desc = Limpar todas as sobreposições de cor globais e por módulo
settings-colors-global-overrides-title = Sobreposições globais
settings-colors-custom-count = { $count } pers.
settings-colors-module-overrides-title = Sobreposições por módulo
settings-colors-modules-count =
    { $count ->
        [0] { $count } módulos
        [one] { $count } módulo
       *[other] { $count } módulos
    }
settings-colors-module-overrides-name = Sobreposições de cor de { $module }
settings-colors-module-overrides-desc = Expandir ou recolher sobreposições de cor por elemento de { $module }
settings-colors-select-target-desc = Selecionar { $target } para edição no Estúdio de cores
settings-colors-graph-fill-opacity = Opacidade de preenchimento do gráfico
settings-colors-reset-global = Redefinir globais
settings-colors-reset-global-desc = Limpar todas as sobreposições globais de elementos
settings-colors-reset-module = Redefinir para paleta
settings-colors-reset-module-desc = Limpar sobreposições de cor do módulo { $module }
settings-colors-apply-all = Aplicar { $element } a todos
settings-colors-apply-all-desc = Aplicar a cor do elemento ativo globalmente a todos os 8 módulos
settings-colors-theme-share-title = Compartilhar tema (RON / JSON)
settings-colors-theme-name-placeholder = Nome do tema
settings-colors-bundle-format-desc = Selecionar formato de pacote de tema { $format }
settings-colors-bundle-export = Exportar
settings-colors-bundle-export-desc = Gerar pacote de tema compartilhável em RON ou JSON
settings-colors-bundle-copy-desc = Copiar texto do pacote de tema para a área de transferência
settings-colors-bundle-paste-desc = Colar pacote de tema da área de transferência
settings-colors-bundle-import = Importar
settings-colors-bundle-import-desc = Validar e aplicar pacote de tema colado
settings-colors-bundle-payload-placeholder = Colar pacote de tema RON ou JSON…
settings-colors-bundle-hint = Exportar gera pacotes RON portáteis ou JSON compactos

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = falha
settings-top-bar-val-rpm = { $value } RPM
settings-top-bar-val-volts = { $value } V
settings-top-bar-val-amps = { $value } A
settings-top-bar-val-watts = { $value } W
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = { $enabled }/{ $total } ativos
settings-top-bar-preview-title = Prévia ao vivo da barra superior
settings-top-bar-preview-hint = Prévia ao vivo com o tema ativo do painel do COSMIC (rola se for larga)
settings-top-bar-budget-title = Espaço do painel
settings-top-bar-budget-fits = { $used } / { $budget } px · Cabe
settings-top-bar-budget-shed = { $requested } / { $budget } px · { $count } oculto(s) por espaço
settings-top-bar-budget-icon-fallback = Modo somente ícone
settings-top-bar-budget-fallback-notice = O espaço disponível ({ $budget } px) é menor que o primeiro indicador — o Pulse exibe um botão de ícone compacto.
settings-top-bar-budget-compact-tip = Espaço do painel cheio — mova módulos prioritários para o topo, use fonte pequena ou remova métricas extras.
settings-top-bar-presets-title = Predefinições rápidas de layout
settings-top-bar-preset-apply-desc = Aplicar predefinição de barra superior { $preset }
settings-top-bar-modules-title = Módulos ordenados da barra
settings-top-bar-priority-hint = A ordem define a prioridade: os itens do topo mantêm espaço primeiro quando o painel encolhe.
settings-top-bar-hidden-no-space = Oculto — sem espaço
settings-top-bar-items-count =
    { $count ->
        [0] { $count } itens
        [one] { $count } item
       *[other] { $count } itens
    }
settings-top-bar-close-module-picker = − Fechar seletor de módulos
settings-top-bar-add-module = + Adicionar módulo
settings-top-bar-add-module-desc = Alternar seletor em linha para adicionar um módulo de telemetria à barra
settings-top-bar-close-sensor-picker = − Fechar seletor de sensores
settings-top-bar-add-sensor = + Sensor hwmon personalizado
settings-top-bar-add-sensor-desc = Alternar seletor de sensores hwmon ao vivo para fixar um indicador próprio
settings-top-bar-add-separator = Adicionar separador:
settings-top-bar-sep-pipe = | Barra
settings-top-bar-sep-dot = · Ponto
settings-top-bar-sep-gap = Espaço
settings-top-bar-sep-pipe-append-desc = Adicionar um separador de barra vertical
settings-top-bar-sep-dot-append-desc = Adicionar um separador de ponto centralizado
settings-top-bar-sep-gap-append-desc = Adicionar um separador de espaço transparente
settings-top-bar-modules-empty = Nenhum módulo ou separador configurado. Escolha uma predefinição ou clique em '+ Adicionar módulo' acima.
settings-top-bar-pick-module-hint = Clique em um módulo ou separador para adicionar:
settings-top-bar-pick-cpu = + CPU
settings-top-bar-pick-cpu-desc = Adicionar indicador de telemetria de CPU
settings-top-bar-pick-gpu = + GPU
settings-top-bar-pick-gpu-desc = Adicionar indicador de telemetria de GPU
settings-top-bar-pick-memory = + Memória
settings-top-bar-pick-memory-desc = Adicionar indicador de telemetria de Memória
settings-top-bar-pick-fan = + Ventoinha
settings-top-bar-pick-fan-desc = Adicionar indicador de Ventoinha / Sensor
settings-top-bar-pick-storage = + Armazenamento
settings-top-bar-pick-storage-desc = Adicionar indicador de E/S de Armazenamento
settings-top-bar-pick-network = + Rede
settings-top-bar-pick-network-desc = Adicionar indicador de tráfego de Rede
settings-top-bar-pick-battery = + Bateria
settings-top-bar-pick-battery-desc = Adicionar indicador de Bateria / Energia
settings-top-bar-pick-pipe = + | Barra
settings-top-bar-pick-pipe-desc = Adicionar separador de barra vertical
settings-top-bar-pick-dot = + · Ponto
settings-top-bar-pick-dot-desc = Adicionar separador de ponto centralizado
settings-top-bar-pick-gap = + Espaço
settings-top-bar-pick-gap-desc = Adicionar espaço separador transparente
settings-top-bar-sensor-picker-title = Sensores hwmon disponíveis
settings-top-bar-sensor-picker-sampling = Coletando chips hwmon… sensores de barramento lento (NVMe, SPD5118 DDR5, ventoinhas) aparecerão em breve.
settings-common-not-detected = Não detectado
settings-top-bar-sensor-picker-empty = Nenhum sensor hwmon detectado neste sistema.
settings-top-bar-sensor-picker-hint = Escolha qualquer canal hwmon detectado para adicionar como indicador personalizado:
settings-top-bar-sensor-pinned = Fixado
settings-top-bar-sensor-add = + Adicionar
settings-top-bar-sensor-pin-desc = Fixar { $sensor } na barra superior
settings-top-bar-move-up-desc = Mover item para a esquerda / cima na barra superior
settings-top-bar-move-down-desc = Mover item para a direita / baixo na barra superior
settings-top-bar-item-done = Concluir
settings-top-bar-item-edit = Editar
settings-top-bar-item-edit-desc = Expandir ou recolher opções detalhadas do item
settings-top-bar-item-remove-desc = Remover este item da barra superior
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Pac°
settings-top-bar-sub-max-temp = Máx°
settings-top-bar-sub-ghz = GHz
settings-top-bar-sub-load = Carga
settings-top-bar-sub-icon-only = Só ícone
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = W
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:Ocultar
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Visual
settings-top-bar-sub-avail = Disp.
settings-top-bar-sub-fastest-fan-pwm = Vent. mais rápida · PWM %
settings-top-bar-sub-fastest-fan-rpm = RPM da vent. mais rápida
settings-top-bar-sub-all-fans = Todas as vent.
settings-top-bar-sub-two-line = 2 linhas
settings-top-bar-sub-hide-below = { $parts } · Ocultar <{ $kbs }K
settings-top-bar-sub-hide-below-only = Ocultar <{ $kbs }K
settings-top-bar-sub-auto-hide-ac = Auto-ocultar CA
settings-top-bar-sep-pipe-sub = Barra vertical (|)
settings-top-bar-sep-dot-sub = Ponto centralizado (·)
settings-top-bar-sep-gap-sub = Espaço transparente
settings-top-bar-title-sensor-named = Sensor · { $label }
settings-top-bar-title-fan-max = Ventoinha · RPM máx.
settings-top-bar-title-fan-all = Ventoinha · Todas
settings-top-bar-title-sep-pipe = Separador · Barra
settings-top-bar-title-sep-dot = Separador · Ponto
settings-top-bar-title-sep-gap = Separador · Espaço
settings-top-bar-visual-area = Área
settings-top-bar-visual-line = Linha
settings-top-bar-visual-ring = Anel
settings-top-bar-visual-bar = Barra
settings-top-bar-visual-cores = Núcleos
settings-top-bar-visual-style = Estilo visual em linha:
settings-top-bar-visual-set-desc = Definir visual em linha como { $style }
settings-top-bar-decimals = Casas decimais:
settings-top-bar-decimals-desc =
    { $count ->
        [0] Exibir { $count } casas decimais
        [one] Exibir { $count } casa decimal
       *[other] Exibir { $count } casas decimais
    }
settings-top-bar-field-label = Rótulo
settings-top-bar-field-prefix = { $label }:
settings-top-bar-clear = Limpar
settings-top-bar-clear-field-desc = Limpar { $label }
settings-top-bar-toggle-icon = Ícone
settings-top-bar-toggle-usage = Uso %
settings-top-bar-toggle-percent = Porcentagem %
settings-top-bar-toggle-power = Potência W
settings-top-bar-toggle-two-line = 2 linhas
settings-top-bar-toggle-two-line-stack = Pilha de 2 linhas
settings-top-bar-quick-combos = Combinações rápidas:
settings-top-bar-cpu-usage-only = Apenas uso
settings-top-bar-cpu-usage-only-desc = Mostrar uso da CPU em % sem temperatura ou gráfico
settings-top-bar-cpu-usage-temp = Uso + °C
settings-top-bar-cpu-usage-temp-desc = Mostrar uso da CPU em % e temperatura do pacote
settings-top-bar-cpu-ghz-spark = GHz + Gráfico
settings-top-bar-cpu-ghz-spark-desc = Mostrar uso da CPU em %, frequência em GHz e minigráfico de área
settings-top-bar-cpu-icon-desc = Alternar ícone da CPU
settings-top-bar-cpu-usage-desc = Alternar uso da CPU em %
settings-top-bar-cpu-clock = Clock GHz
settings-top-bar-cpu-clock-desc = Alternar frequência de clock da CPU
settings-top-bar-cpu-load = Carga média
settings-top-bar-cpu-load-desc = Alternar carga de 1 min do kernel
settings-top-bar-cpu-stack-desc = Empilhar leituras secundárias da CPU em 2 linhas
settings-top-bar-cpu-temp-source = Fonte de temperatura:
settings-top-bar-cpu-temp-off = Temp.: Não
settings-top-bar-cpu-temp-off-desc = Ocultar temperatura da CPU
settings-top-bar-cpu-temp-pkg = Pacote
settings-top-bar-cpu-temp-pkg-desc = Mostrar temperatura do pacote da CPU (FD rápido)
settings-top-bar-cpu-temp-max = Núcleo máx.
settings-top-bar-cpu-temp-max-desc = Mostrar temperatura do núcleo mais quente
settings-top-bar-cpu-label-placeholder = Prefixo opcional (ex.: CPU)
settings-top-bar-gpu-icon-desc = Alternar ícone da GPU
settings-top-bar-gpu-usage-desc = Alternar uso da GPU em %
settings-top-bar-gpu-temp = Temp.
settings-top-bar-gpu-temp-desc = Alternar temperatura da GPU
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = Alternar uso de VRAM
settings-top-bar-gpu-power-desc = Alternar consumo da GPU em watts
settings-top-bar-gpu-clock = Clock
settings-top-bar-gpu-clock-desc = Alternar clock gráfico da GPU
settings-top-bar-gpu-stack-desc = Empilhar leituras secundárias da GPU
settings-top-bar-gpu-selector = Seletor de GPU:
settings-top-bar-gpu-auto = Auto
settings-top-bar-gpu-auto-desc = Preferir dGPU ativa, recorrendo à iGPU
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Fixar GPU dedicada
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Fixar GPU integrada
settings-top-bar-gpu-both = Ambas
settings-top-bar-gpu-both-desc = Exibir tanto dGPU quanto iGPU
settings-top-bar-gpu-d3-label = Comportamento em suspensão D3cold:
settings-top-bar-gpu-d3-zzz = Zzz esmaecido
settings-top-bar-gpu-d3-zzz-desc = Mostrar Zzz esmaecido enquanto a dGPU dorme em D3cold
settings-top-bar-gpu-d3-hide = Ocultar indicador
settings-top-bar-gpu-d3-hide-desc = Ocultar indicador da GPU enquanto a dGPU dorme em D3cold
settings-top-bar-gpu-d3-igpu = Mostrar iGPU
settings-top-bar-gpu-d3-igpu-desc = Mostrar telemetria da iGPU enquanto a dGPU dorme em D3cold
settings-top-bar-gpu-label-placeholder = Prefixo opcional (ex.: GPU)
settings-top-bar-mem-format = Formato de exibição da RAM:
settings-top-bar-mem-percent-desc = Mostrar porcentagem de RAM usada
settings-top-bar-mem-used = Usada
settings-top-bar-mem-used-desc = Mostrar quantidade de RAM usada
settings-top-bar-mem-used-total = Usada/Total
settings-top-bar-mem-used-total-desc = Mostrar RAM usada/total
settings-top-bar-mem-available = Disponível
settings-top-bar-mem-available-desc = Mostrar RAM disponível
settings-top-bar-mem-text-off = Sem texto
settings-top-bar-mem-text-off-desc = Exibir apenas ícone ou gráfico sem texto da RAM
settings-top-bar-mem-icon-desc = Alternar ícone de memória
settings-top-bar-mem-swap = Swap
settings-top-bar-mem-swap-desc = Mostrar uso ativo de Swap
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = Mostrar taxa de compressão ZRAM
settings-top-bar-mem-stack-desc = Empilhar métricas secundárias de memória
settings-top-bar-mem-label-placeholder = Prefixo opcional (ex.: RAM)
settings-top-bar-fan-target = Alvo do sensor:
settings-top-bar-fan-fastest = Vent. mais rápida
settings-top-bar-fan-fastest-desc = Mostrar RPM do tacômetro da ventoinha mais rápida detectada
settings-top-bar-fan-all = Todas as vent.
settings-top-bar-fan-all-desc = Mostrar todos os tacômetros de ventoinhas detectados
settings-top-bar-fan-pick-sensor = Escolher sensor
settings-top-bar-fan-pick-sensor-desc = Abrir seletor hwmon para adicionar um indicador de sensor específico
settings-top-bar-fan-bound-key = Chave vinculada: { $key } ({ $label })
settings-top-bar-fan-icon-desc = Alternar ícone de ventoinha/sensor
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = Mostrar porcentagem de ciclo PWM
settings-top-bar-fan-hide-zero = Ocultar 0 RPM
settings-top-bar-fan-hide-zero-desc = Ocultar indicador quando a ventoinha estiver em 0 RPM
settings-top-bar-fan-stack-desc = Empilhar leitura secundária
settings-top-bar-fan-label-placeholder = Rótulo personalizado (ex.: DIMM)
settings-top-bar-storage-icon-desc = Alternar ícone de armazenamento
settings-top-bar-storage-read = Leitura
settings-top-bar-storage-read-desc = Mostrar taxa de leitura do disco
settings-top-bar-storage-write = Gravação
settings-top-bar-storage-write-desc = Mostrar taxa de gravação do disco
settings-top-bar-storage-mount-pct = Montagem %
settings-top-bar-storage-mount-pct-desc = Mostrar porcentagem de capacidade do sistema de arquivos
settings-top-bar-storage-stack = Pilha L/E em 2 linhas
settings-top-bar-storage-stack-desc = Empilhar taxas de leitura e gravação verticalmente
settings-top-bar-storage-mount = Montagem
settings-top-bar-storage-mount-placeholder = Caminho de montagem (ex.: / ou /home)
settings-top-bar-storage-device = Dispositivo
settings-top-bar-storage-device-placeholder = Filtro de disco (vazio = todos físicos)
settings-top-bar-storage-all-disks = Todos os discos
settings-top-bar-storage-all-disks-desc = Agregar todos os discos físicos
settings-top-bar-storage-filter-disk-desc = Filtrar indicador de armazenamento para { $disk }
settings-top-bar-storage-label-placeholder = Prefixo opcional (ex.: SSD)
settings-top-bar-net-layout = Layout de direção:
settings-top-bar-net-two-line = ↓/↑ 2 linhas
settings-top-bar-net-two-line-desc = Mostrar taxas de download e upload empilhadas em 2 linhas
settings-top-bar-net-down-only = Apenas download
settings-top-bar-net-down-only-desc = Mostrar apenas a taxa de download (RX)
settings-top-bar-net-up-only = Apenas upload
settings-top-bar-net-up-only-desc = Mostrar apenas a taxa de upload (TX)
settings-top-bar-net-icon-desc = Alternar ícone de rede
settings-top-bar-net-down = Download ↓
settings-top-bar-net-down-desc = Mostrar taxa de download
settings-top-bar-net-up = Upload ↑
settings-top-bar-net-up-desc = Mostrar taxa de upload
settings-top-bar-net-stack-desc = Empilhar taxas ↓ e ↑ verticalmente
settings-top-bar-net-wifi = Sinal Wi-Fi %
settings-top-bar-net-wifi-desc = Mostrar porcentagem de sinal Wi-Fi (ativa coleta Wi-Fi via D-Bus)
settings-top-bar-net-auto-hide = Auto-ocultar quando ociosa
settings-top-bar-net-auto-hide-threshold = < { $kbs } KB/s
settings-top-bar-net-interface = Interface
settings-top-bar-net-interface-placeholder = Filtro de interface (vazio = agregado físico)
settings-top-bar-net-all-phys = Todas físicas
settings-top-bar-net-all-phys-desc = Agregar todas as interfaces físicas
settings-top-bar-net-pin-nic-desc = Fixar interface { $nic }
settings-top-bar-net-label-placeholder = Prefixo opcional (ex.: REDE)
settings-top-bar-battery-icon-desc = Alternar ícone de bateria
settings-top-bar-battery-percent-desc = Mostrar porcentagem de carga
settings-top-bar-battery-power-desc = Mostrar watts de carga/descarga
settings-top-bar-battery-eta = Tempo est.
settings-top-bar-battery-eta-desc = Mostrar tempo restante até completar ou descarregar
settings-top-bar-battery-hide-full = Ocultar cheia na CA
settings-top-bar-battery-hide-full-desc = Ocultar indicador de bateria quando cheia e na tomada
settings-top-bar-battery-stack-desc = Empilhar métrica secundária da bateria
settings-top-bar-battery-label-placeholder = Prefixo opcional (ex.: BAT)
settings-top-bar-sep-style = Estilo do separador:
settings-top-bar-sep-pipe-desc = Renderizar linha divisória vertical sutil
settings-top-bar-sep-dot-desc = Renderizar ponto centralizado sutil
settings-top-bar-sep-gap-desc = Renderizar espaço separador transparente
settings-top-bar-global-title = Controles globais do painel
settings-top-bar-container-style = Estilo do contêiner:
settings-top-bar-container-unified = Unificado
settings-top-bar-container-unified-desc = Uma única cápsula compartilhada atrás de todos os itens da barra
settings-top-bar-container-individual = Individual
settings-top-bar-container-individual-desc = Cápsula separada ao redor de cada indicador da barra
settings-top-bar-container-borderless = Sem borda
settings-top-bar-container-borderless-desc = Leituras transparentes diretamente sobre o painel do COSMIC
settings-top-bar-corner-radius = Raio dos cantos
settings-top-bar-pill-padding = Espaçamento interno do indicador
settings-top-bar-font-scale = Escala da fonte:
settings-top-bar-font-compact = Pequena (0.88×)
settings-top-bar-font-compact-desc = Tipografia compacta da barra superior
settings-top-bar-font-default = Normal (1.0×)
settings-top-bar-font-default-desc = Tipografia padrão do painel do COSMIC
settings-top-bar-font-large = Grande (1.15×)
settings-top-bar-font-large-desc = Tipografia ampliada de alta legibilidade
settings-top-bar-click-behavior = Comportamento ao clicar no painel:
settings-top-bar-click-overview = Abrir Resumo
settings-top-bar-click-overview-desc = Clicar em qualquer indicador do painel abre o painel principal Resumo
settings-top-bar-click-jump = Ir para a aba
settings-top-bar-click-jump-desc = Clicar em um indicador abre a aba de telemetria dedicada daquele módulo
settings-top-bar-click-jump-hint = Clicar em um indicador leva direto à aba correspondente (CPU, GPU, Memória etc.)
settings-top-bar-click-overview-hint = Clicar em qualquer indicador da barra superior abre o painel unificado Resumo

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Filtrar sensores ou interfaces…
settings-sensors-clear = Limpar
settings-sensors-clear-search-desc = Limpar filtro de busca de sensores
settings-sensors-search-summary = Exibindo { $matching } de { $total } { $total ->
    [0] sensores hwmon
    [one] sensor hwmon
   *[other] sensores hwmon
    } · { $nics } { $nics ->
    [0] interfaces
    [one] interface
   *[other] interfaces
    }
settings-sensors-probes-title = Telemetria de hardware e GPU
settings-sensors-rtd3-title = Proteção de suspensão NVIDIA RTD3 D3cold
settings-sensors-rtd3-desc = Verifica PCI runtime_status antes das chamadas NVML e reduz as verificações ociosas para 15 s após 3 amostras de 0%.
settings-sensors-fdinfo-title = Uso de motores GPU DRM (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Perfilamento opcional de motores em /proc/<pid>/fdinfo do mesmo UID enquanto a aba GPU estiver aberta.
settings-sensors-fdinfo-desc-native = Detalhamento opcional de motores Intel/DRM em /proc/<pid>/fdinfo do mesmo UID (ativo somente com a aba GPU aberta; sandboxes Flatpak isolam PIDs do host).
settings-sensors-flatpak-fdinfo-warning = Sandbox Flatpak detectado: os namespaces de PID do host estão isolados, portanto o fdinfo inspeciona apenas processos dentro deste sandbox.
settings-sensors-nics-title = Interfaces de rede
settings-sensors-nics-empty = Nenhuma interface de rede detectada.
settings-sensors-nics-detected = { $count } detectadas
settings-sensors-show-virtual-nics = Mostrar interfaces virtuais e de contêiner (lo, docker, veth)
settings-sensors-show-vpn-nics = Mostrar túneis VPN (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = Aguardando captura inicial de telemetria para listar interfaces…
settings-sensors-nics-no-match = Nenhuma interface de rede corresponde ao filtro atual.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Virtual
settings-sensors-nic-cat-physical = Física
settings-sensors-nic-cat-saved = Salva
settings-sensors-link-up = Ativa
settings-sensors-link-down = Desconectada
settings-sensors-link-dormant = Inativa
settings-sensors-link-offline = Offline
settings-sensors-hidden = Oculta
settings-sensors-visible = Visível
settings-sensors-nic-show-desc = Mostrar { $nic } nos diagnósticos de Rede
settings-sensors-nic-hide-desc = Ocultar { $nic } dos diagnósticos de Rede
settings-sensors-hwmon-title = Sensores de hardware (hwmon)
settings-sensors-hwmon-sampling = Coletando árvore de sensores hwmon… Os sensores aparecerão em breve.
settings-sensors-hwmon-empty = Nenhum canal de sensor hwmon foi detectado neste host.
settings-sensors-hwmon-no-match = Nenhum sensor hwmon corresponde ao filtro de busca atual.
settings-sensors-channel-count = { $count } can.
settings-sensors-fault = Falha
settings-sensors-badge-aliased = Com apelido
settings-sensors-val-rpm = { $value } RPM
settings-sensors-val-volts = { $value } V
settings-sensors-val-amps = { $value } A
settings-sensors-val-watts = { $value } W
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Apelido personalizado…
settings-sensors-alias-save-desc = Salvar apelido personalizado do sensor
settings-sensors-alias-clear-desc = Redefinir apelido do sensor para o rótulo do hardware
settings-sensors-action-alias = Apelido
settings-sensors-action-alias-desc = Renomear { $sensor }
settings-sensors-action-reset-alias = Redefinir apelido
settings-sensors-action-reset-alias-desc = Limpar apelido personalizado de { $sensor }
settings-sensors-action-show = Mostrar
settings-sensors-action-hide = Ocultar
settings-sensors-action-show-desc = Exibir novamente { $sensor } na aba Sensores
settings-sensors-action-hide-desc = Ocultar { $sensor } da aba Sensores
settings-sensors-action-pinned = Fixado
settings-sensors-action-pin = Fixar na barra
settings-sensors-action-unpin-desc = Desafixar { $sensor } da barra superior do COSMIC
settings-sensors-action-pin-desc = Fixar { $sensor } na barra superior do COSMIC
settings-sensors-offline-title = Sensores offline salvos
settings-sensors-action-unhide = Mostrar
settings-sensors-action-unhide-key-desc = Voltar a exibir { $sensor }

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Alertas da área de trabalho
settings-alerts-status-off = Deslig.
settings-alerts-enable-title = Ativar notificações de alerta na área de trabalho
settings-alerts-enable-desc = Entregues via XDG Portal sem permissões extras (org.freedesktop.portal.Notification) com fallback para org.freedesktop.Notifications.
settings-alerts-test-prompt = Verificar entrega ao vivo de notificações no COSMIC:
settings-alerts-send-test = Enviar alerta de teste
settings-alerts-send-test-desc = Enviar uma notificação de teste na área de trabalho agora
settings-alerts-cooldown = Intervalo entre notificações
settings-alerts-builtin-title = Regras de limite por métrica
settings-alerts-rule-cpu-usage = Uso de CPU
settings-alerts-rule-cpu-temp = Temp. pacote CPU
settings-alerts-rule-gpu-usage = Uso de GPU
settings-alerts-rule-gpu-temp = Temp. GPU
settings-alerts-rule-memory-usage = Uso de memória
settings-alerts-rule-swap-usage = Uso de Swap
settings-alerts-rule-disk-usage = Uso de montagem de disco
settings-alerts-rule-battery-low = Bateria fraca (descarregando)
settings-alerts-custom-title = Limites de sensores personalizados (NVMe / DIMM / hwmon)
settings-alerts-rule-count =
    { $count ->
        [0] { $count } regras
        [one] { $count } regra
       *[other] { $count } regras
    }
settings-alerts-waiting-snapshot = Aguardando captura hwmon para descobrir sensores NVMe, DIMM e ventoinhas…
settings-alerts-no-hwmon-detected = Nenhum sensor hwmon detectado neste sistema.
settings-alerts-all-configured = Todos os sensores hwmon visíveis detectados já possuem regras de alerta personalizadas.
settings-alerts-no-custom-rules = Nenhuma regra personalizada para sensores hwmon configurada ainda.
settings-alerts-quick-select-label = Seleção rápida de sensores térmicos NVMe e DIMM:
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = Selecionar { $sensor } para regra de alerta personalizada
settings-alerts-add-sensor-rule = Adicionar regra de sensor
settings-alerts-add-sensor-rule-desc = Adicionar regra de limite de alerta para { $sensor }
settings-alerts-remove = Remover
settings-alerts-remove-desc = Remover regra de alerta para { $rule }
settings-alerts-bound-warn = Aviso
settings-alerts-bound-crit = Crít.
settings-alerts-decrease-desc = Diminuir limite de { $bound }
settings-alerts-increase-desc = Aumentar limite de { $bound }
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } RPM
settings-alerts-val-watts = { $value } W

### Settings: General Sub-Tab
settings-general-polling-title = Intervalos de coleta e cache
settings-general-closed-poll = Coleta com painel fechado (barra)
settings-general-open-poll = Coleta com painel aberto
settings-general-smart-ttl = TTL do cache SMART
settings-general-polling-hint = Intervalos maiores com o painel fechado reduzem ativações; consultas SMART via UDisks2 ocorrem apenas quando Resumo ou a aba Discos está aberta.
settings-general-units-title = Unidades de exibição
settings-general-units-temp = Temperatura
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Usar graus Celsius
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Usar graus Fahrenheit
settings-general-units-size = Armazenamento e memória
settings-general-unit-iec = IEC GiB
settings-general-unit-iec-desc = Usar prefixos binários IEC (KiB, MiB, GiB)
settings-general-unit-si = SI GB
settings-general-unit-si-desc = Usar prefixos decimais SI (kB, MB, GB)
settings-general-units-net = Tráfego de rede
settings-general-unit-bytes-per-sec = B/s (MB/s)
settings-general-unit-bytes-per-sec-desc = Exibir tráfego de rede em bytes por segundo
settings-general-unit-bits-per-sec = bps (Mbps)
settings-general-unit-bits-per-sec-desc = Exibir tráfego de rede em bits por segundo
settings-general-unit-compact = Compacto
settings-general-unit-compact-desc = Exibir sufixo ultracompacto de taxa de rede
settings-general-sysmon-title = Monitor do sistema externo
settings-general-sysmon-apply-desc = Salvar comando personalizado do monitor do sistema
settings-general-sysmon-default-desc = Limpar rascunho para redefinir o comando para cosmic-monitor
settings-general-sysmon-active = Comando ativo: { $command }
settings-general-sysmon-draft = Ativo: { $command } (rascunho não salvo — clique em Aplicar)
settings-general-sysmon-hint-flatpak = Executado via flatpak-spawn --host ao clicar no rodapé. Deixe em branco e clique em Aplicar para restaurar cosmic-monitor.
settings-general-sysmon-hint-native = Iniciado ao clicar no rodapé (argumentos separados por espaço, sem shell). Deixe em branco e clique em Aplicar para restaurar cosmic-monitor.
settings-general-backup-title = Backup e redefinição
settings-general-schema-badge = v1 RON
settings-general-export-config = Exportar configuração completa (RON)
settings-general-export-config-desc = Serializar toda a configuração do Pulse em texto RON legível
settings-general-copy-config-desc = Copiar a configuração RON exportada para a área de transferência
settings-general-reset-confirm-prompt = Redefinir todas as configurações, paletas e alertas do Pulse?
settings-general-reset-confirm = Confirmar redefinição
settings-general-reset-confirm-desc = Confirmar a redefinição de todas as configurações do Pulse para os padrões de fábrica
settings-general-reset-cancel-desc = Cancelar redefinição para os padrões
settings-general-reset-hint = Restaurar padrões de fábrica (pede confirmação antes).
settings-general-reset-defaults = Redefinir para o padrão
settings-general-reset-defaults-desc = Preparar confirmação para redefinir todas as configurações do Pulse para o padrão

# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Sconosciuto
common-none = Nessuno
common-enabled = Attivo
common-disabled = Disattivo
common-active = Attivo
common-paused = In pausa
common-pause = Pausa
common-reset = Ripristina
common-apply = Applica
common-cancel = Annulla
common-save = Salva
common-refresh = Aggiorna
common-copy = Copia
common-default = Predefinito
common-custom = Personalizzato

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA grande
contrast-low = Basso

### Color Palettes
palette-system-native = Nativo di sistema (accento dinamico)
palette-teal-amber = Verde acqua e ambra
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Mappa termica
palette-monochrome = Monocromatico
palette-cyberpunk-neon = Neon cyberpunk

### Top-Bar Item Categories
item-category-cpu = CPU
item-category-gpu = GPU
item-category-memory = Memoria
item-category-fan-sensor = Ventola / Sensore
item-category-storage = Dischi
item-category-network = Rete
item-category-battery = Batteria
item-category-separator = Separatore

### Top-Bar Layout Presets
preset-minimalist = Minimalista
preset-performance-pro = Prestazioni Pro
preset-thermal-watcher = Monitor termico
preset-power-bar = Barra energia
preset-micro-rings-only = Solo micro-anelli

### Flatpak Sandbox Notice
sandbox-flatpak-headline = Isolato in Flatpak — usa il Monitor di sistema o il pacchetto nativo `.deb` per ispezionare processi e punti di mount dell'host
sandbox-open-system-monitor = Apri Monitor di sistema
sandbox-open-system-monitor-desc = Avvia il Monitor di sistema COSMIC sull'host per ispezionare tutti i processi e i punti di mount

### Popover Shell, Header & Footer
popup-sampling-telemetry = Campionamento telemetria…

header-tab-overview = Riepilogo
header-tab-cpu = CPU
header-tab-gpu = GPU
header-tab-fans = Sensori
header-tab-storage = Dischi
header-tab-memory = Memoria
header-tab-net = Rete
header-tab-power = Energia
header-tab-desc-selected = Scheda { $label }, selezionata
header-tab-desc-switch = Passa alla scheda { $label }

header-power-profile-performance = Prestazioni
header-power-profile-balanced = Bilanciato
header-power-profile-battery = Batteria
header-power-profile-power-saver = Risparmio

header-pause-name = Metti in pausa telemetria live
header-pause-desc = Congela gli aggiornamenti live e i grafici nel riquadro
header-pause-tooltip = Metti in pausa telemetria live
header-pause-resume-name = Riprendi telemetria live
header-pause-resume-desc = Gli aggiornamenti di telemetria sono bloccati; attiva per riprendere il campionamento live
header-pause-resume-tooltip = In pausa — clicca per riprendere

header-settings-name = Impostazioni
header-settings-desc = Apri le impostazioni di Pulse
header-settings-desc-active = Impostazioni di Pulse, selezionate
header-settings-tooltip = Impostazioni di Pulse
header-settings-tooltip-active = Impostazioni (attive)

header-close-name = Chiudi Pulse
header-close-desc = Chiudi il riquadro di Pulse
header-close-tooltip = Chiudi riquadro

footer-customize-top-bar = Configura barra
footer-customize-top-bar-desc = Apri le impostazioni di Pulse per personalizzare gli indicatori della barra superiore e i profili di layout
footer-system-monitor = Monitor sist.
footer-system-monitor-desc = Avvia il Monitor di sistema COSMIC
footer-system-monitor-custom-desc = Avvia { $cmd }
footer-back-overview-desc = Torna alla panoramica
footer-net-offline = Offline
footer-net-strip-desc = Apri la scheda dettagli di rete

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (tutti gli indicatori nascosti)
panel-fallback-name = Monitor hardware Pulse
panel-pill-desc-selected = Selezionato; premi per chiudere il riquadro di Pulse
panel-pill-desc-open-close = Riquadro di Pulse aperto; premi per chiudere
panel-pill-desc-switch-tab = Cambia scheda del riquadro di Pulse
panel-pill-desc-open = Apri il riquadro di Pulse
panel-a11y-telemetry = Telemetria { $prefix }
panel-a11y-disabled = { $prefix }: disattivato
panel-pill-cpu = CPU
panel-pill-gpu = GPU
panel-pill-memory = Memoria
panel-pill-sensor = Sensore
panel-pill-fan = Ventola
panel-pill-storage = Dischi
panel-pill-network = Rete
panel-pill-battery = Batteria
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Pacchetto tema incollato — clicca su Importa per applicarlo
applet-clipboard-empty = Gli appunti sono vuoti o non disponibili
applet-copied-hex = Copiato { $hex } negli appunti
applet-custom-theme-name = Tema Pulse personalizzato
applet-exported-theme-bundle = Pacchetto tema esportato
applet-copied-theme-bundle = Pacchetto tema copiato negli appunti
applet-imported-theme-bundle = Pacchetto tema importato e applicato
applet-theme-bundle-err-too-large = La dimensione del pacchetto tema ({ $bytes } byte) supera il limite massimo di { $max } byte
applet-theme-bundle-err-schema = Versione schema del pacchetto tema non supportata: { $version } (supportata: { $supported })
applet-theme-bundle-err-invalid-name = Nome del pacchetto tema non valido: { $reason }
applet-theme-bundle-err-invalid-author = Autore del pacchetto tema non valido: { $reason }
applet-theme-bundle-err-invalid-contrast = Rapporto di contrasto minimo non valido ({ $value }); atteso un valore finito in [1.0, 21.0]
applet-theme-bundle-err-invalid-alpha = Valore alfa non valido per '{ $field }': { $value }; atteso un valore finito in [0.0, 1.0]
applet-theme-bundle-err-ron-encode = Impossibile codificare il pacchetto tema RON: { $error }
applet-theme-bundle-err-ron-decode = Impossibile decodificare il pacchetto tema RON: { $error }
applet-theme-bundle-err-json-encode = Impossibile codificare il pacchetto tema JSON: { $error }
applet-theme-bundle-err-json-decode = Impossibile decodificare il pacchetto tema JSON: { $error }
applet-sent-test-alert = Avviso di prova inviato tramite { $backend }
applet-sysmon-invalid-chars = Il comando del monitor di sistema non può contenere caratteri NUL o di nuova riga
applet-sysmon-set = Comando del monitor di sistema impostato su { $command }
applet-exported-config = Configurazione completa RON v1 esportata
applet-export-config-failed = Impossibile esportare la configurazione: { $error }
applet-copied-config = Configurazione completa RON copiata negli appunti
applet-reset-defaults-done = Tutte le impostazioni di Pulse sono state ripristinate ai valori predefiniti

### Desktop Alerts & Notifications
alerts-backend-portal = Portale XDG (org.freedesktop.portal.Notification)
alerts-backend-fdo = Notifiche desktop (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse: utilizzo CPU elevato
alerts-cpu-usage-warn-body = L'utilizzo della CPU ha raggiunto il { $usage }% (avviso ≥ { $threshold }%)
alerts-cpu-usage-critical-title = Pulse: utilizzo CPU critico
alerts-cpu-usage-critical-body = L'utilizzo della CPU ha raggiunto il { $usage }% (critico ≥ { $threshold }%)
alerts-cpu-temp-warn-title = Pulse: temperatura CPU elevata
alerts-cpu-temp-critical-title = Pulse: temperatura CPU critica
alerts-cpu-temp-body = La temperatura del package CPU è { $current } (soglia ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse: utilizzo GPU elevato
alerts-gpu-usage-warn-body = L'utilizzo della GPU ha raggiunto il { $usage }% (avviso ≥ { $threshold }%)
alerts-gpu-usage-critical-title = Pulse: utilizzo GPU critico
alerts-gpu-usage-critical-body = L'utilizzo della GPU ha raggiunto il { $usage }% (critico ≥ { $threshold }%)
alerts-gpu-temp-warn-title = Pulse: temperatura GPU elevata
alerts-gpu-temp-critical-title = Pulse: temperatura GPU critica
alerts-gpu-temp-body = La temperatura della GPU è { $current } (soglia ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse: utilizzo memoria elevato
alerts-memory-usage-warn-body = L'utilizzo della RAM ha raggiunto il { $usage }% (avviso ≥ { $threshold }%)
alerts-memory-usage-critical-title = Pulse: utilizzo memoria critico
alerts-memory-usage-critical-body = L'utilizzo della RAM ha raggiunto il { $usage }% (critico ≥ { $threshold }%)
alerts-swap-usage-warn-title = Pulse: utilizzo Swap elevato
alerts-swap-usage-warn-body = L'utilizzo dello Swap ha raggiunto il { $usage }% (avviso ≥ { $threshold }%)
alerts-swap-usage-critical-title = Pulse: utilizzo Swap critico
alerts-swap-usage-critical-body = L'utilizzo dello Swap ha raggiunto il { $usage }% (critico ≥ { $threshold }%)
alerts-disk-usage-warn-title = Pulse: utilizzo disco elevato
alerts-disk-usage-warn-body = Il filesystem { $mount } è pieno al { $usage }% (avviso ≥ { $threshold }%)
alerts-disk-usage-critical-title = Pulse: utilizzo disco critico
alerts-disk-usage-critical-body = Il filesystem { $mount } è pieno al { $usage }% (critico ≥ { $threshold }%)
alerts-battery-low-warn-title = Pulse: batteria scarica
alerts-battery-low-warn-body = Batteria { $battery } al { $percent }% residuo (avviso ≤ { $threshold }%)
alerts-battery-low-critical-title = Pulse: livello batteria critico
alerts-battery-low-critical-body = Batteria { $battery } al { $percent }% residuo (critico ≤ { $threshold }%)
alerts-sensor-warn-title = Pulse: avviso sensore elevato — { $label }
alerts-sensor-critical-title = Pulse: avviso sensore critico — { $label }
alerts-sensor-default-title = Pulse: avviso sensore — { $label }
alerts-sensor-body = { $label } ha raggiunto { $current } (soglia ≥ { $threshold })
alerts-test-title = Avviso di prova di Pulse
alerts-test-mode-enabled = attivi
alerts-test-mode-preview = anteprima
alerts-test-body = Avvisi desktop ({ $mode }) · Regole attive: { $count } · Attesa { $cooldown } s
alerts-err-both-failed = Portale non riuscito ({ $portal }); notifiche desktop non riuscite ({ $fdo })
alerts-err-dbus-timeout = Timeout connessione al bus di sessione D-Bus
alerts-err-dbus-connect = Errore di connessione al bus di sessione D-Bus: { $error }
alerts-err-portal-timeout = Timeout chiamata notifica del portale
alerts-err-fdo-timeout = Timeout chiamata notifica desktop

# === Overview Cards ===
overview-severity-warn = avviso
overview-severity-critical = critico

## Overview: CPU Card
overview-cpu-title = CPU
overview-cpu-sampling-cores = Campionamento core…
overview-cpu-fallback-model = Processore
overview-cpu-avg-freq = media { $freq }
overview-cpu-load-avg = carico { $load }
overview-cpu-load-5m = 5m { $load }
overview-cpu-sampling = campionamento…
overview-cpu-cores-compact = { $total }c
overview-cpu-cores-online-compact = { $online }/{ $total }c
overview-cpu-a11y-name = Scheda riepilogo CPU
overview-cpu-a11y-utilization = { $model }, utilizzo { $usage }
overview-cpu-a11y-package-temp = package { $temp }
overview-cpu-a11y-peak-freq = picco { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [one] { $count } core
       *[other] { $count } core
    }
overview-cpu-a11y-cores-online = { $online } di { $total } core attivi
overview-cpu-a11y-desc = { $summary }. Apri scheda dettagliata CPU.

## Overview: GPU Card
overview-gpu-title = GPU
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Riattivazione…
overview-gpu-status-sleeping-d3 = Sospesa (D3)
overview-gpu-software-display = Schermo software
overview-gpu-wakes-on-demand = Si attiva su richiesta
overview-gpu-clock-bar-label = Clock GT
overview-gpu-status-standby = Standby
overview-gpu-status-resuming = Ripresa…
overview-gpu-runtime-pm = PM runtime
overview-gpu-no-supported = Nessuna GPU supportata
overview-gpu-none-detected = Nessuna rilevata
overview-gpu-unavailable = Non disponibile
overview-gpu-drm-title = GPU { $vendor }
overview-gpu-drm-title-driver = GPU { $vendor } · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = iGPU { $vendor }
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = max { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Frequenze
overview-gpu-footer-clock-range = Intervallo freq.
overview-gpu-footer-max-clock = Freq. massima
overview-gpu-footer-driver = Driver
overview-gpu-a11y-name = Scheda riepilogo GPU
overview-gpu-a11y-name-named = Riepilogo GPU: { $name }
overview-gpu-a11y-none = Nessuna GPU supportata rilevata. Apri scheda GPU.
overview-gpu-a11y-active-nvidia = { $name } attiva al { $usage }, { $temp }, { $power }, VRAM { $vram }. Apri scheda GPU.
overview-gpu-a11y-active-nvidia-hybrid = { $name } attiva al { $usage }, { $temp }, { $power }, VRAM { $vram }; { $companion } { $companion_status }. Apri scheda GPU.
overview-gpu-a11y-state-waking-d3 = in riattivazione da D3
overview-gpu-a11y-state-sleeping-d3 = sospesa in D3
overview-gpu-a11y-dormant = { $name } { $state }. Apri scheda GPU.
overview-gpu-a11y-dormant-hybrid = { $name } { $state }; { $igpu } a { $value }. Apri scheda GPU.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state }; { $igpu } a { $value }, { $detail }. Apri scheda GPU.
overview-gpu-a11y-active-drm = { $name } attiva a { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. Apri scheda GPU.

## Overview: Memory Card
overview-memory-title = Memoria
overview-memory-zram = ZRAM
overview-memory-zswap = Zswap
overview-memory-swap = Swap
overview-memory-swapfile = File swap
overview-memory-swap-partition = Part. swap
overview-memory-disk-swap = Swap su disco
overview-memory-legend-active = Usata
overview-memory-legend-cache = Cache
overview-memory-legend-free = Libera
overview-memory-status-off = Off
overview-memory-status-idle = Inattiva
overview-memory-status-no-swap = Nessuno swap
overview-memory-status-zram-only = Solo ZRAM
overview-memory-status-high = Alta
overview-memory-status-crit = Crit.
overview-memory-a11y-name = Scheda riepilogo memoria
overview-memory-a11y-sampling = Campionamento telemetria memoria. Apri scheda dettagliata Memoria.
overview-memory-a11y-ram = RAM { $percent }, { $used_of_total } attiva, { $cache } cache, { $free } libera.
overview-memory-a11y-zram-compressed = ZRAM { $orig } ({ $compr } compressi, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM inattiva.
overview-memory-a11y-no-swap = Nessuno swap configurato.
overview-memory-a11y-zram-only = Solo ZRAM, nessuno swap su disco.
overview-memory-a11y-disk-swap-idle = { $label } inattivo ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Apri scheda dettagliata Memoria.

## Overview: Storage Card
overview-storage-title = Dischi
overview-storage-flatpak-sandbox-note = Capacità dei mount host nascosta nella sandbox Flatpak
overview-storage-mounts-unavailable-note = Capacità dei filesystem montati non disponibili
overview-storage-smart-ok = SMART OK
overview-storage-smart-warn = SMART AVVISO
overview-storage-read-only-badge = RO
overview-storage-wear = Usura { $percent }%
overview-storage-fallback-drive = Unità
overview-storage-empty = Nessun dispositivo di archiviazione o mount rilevato
overview-storage-empty-flatpak = Nessuna unità UDisks2 o dispositivo a blocchi rilevato
overview-storage-more-mounts =
    { $count ->
        [one] +{ $count } altro mount nella scheda Dischi
       *[other] +{ $count } altri mount nella scheda Dischi
    }
overview-storage-a11y-name = Dischi
overview-storage-a11y-io = I/O aggregato { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [one] { $count } filesystem montato, massimo { $percent } su { $mount }.
       *[other] { $count } filesystem montati, massimo { $percent } su { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [one] { $count } unità tramite UDisks2.
       *[other] { $count } unità tramite UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Soglia di avviso attiva.
overview-storage-a11y-critical = Avviso critico archiviazione attivo.
overview-storage-a11y-open-tab = Apri scheda Dischi.

## Overview: Fans & Thermals Card
overview-fans-title = Ventole e temp.
overview-fans-badge-crit = Crit.
overview-fans-badge-warn = Avv.
overview-fans-unit-rpm = RPM
overview-fans-passive-no-fans = Nessun sensore ventola
overview-fans-vm-empty-title = Nessun sensore termico o ventola
overview-fans-vm-empty-sub = Sensori hardware non disponibili
overview-fans-all-hidden = Tutte le ventole nascoste
overview-fans-overflow = +{ $count } altre · max { $max_rpm } RPM
overview-fans-no-board-thermals = Nessun sensore scheda
overview-fans-thermals-hidden = Temperature nascoste
overview-fans-fallback-fan = Ventola { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = Wi-Fi
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Scheda
overview-fans-thermal-battery = Batteria
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Scheda riepilogo ventole e temperature
overview-fans-a11y-passive = Raffreddamento passivo, nessuna ventola rilevata
overview-fans-a11y-all-hidden = Tutte le ventole rilevate sono nascoste
overview-fans-a11y-fan-item = { $label } { $rpm } RPM
overview-fans-a11y-fan-overflow = +{ $count } altre (max { $max_rpm } RPM)
overview-fans-a11y-fans-list = Ventole: { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp } avviso
overview-fans-a11y-thermal-item-critical = { $label } { $temp } critico
overview-fans-a11y-thermals-list = Temperature: { $items }
overview-fans-a11y-open-tab = Apri scheda dettagliata Ventole e sensori
overview-fans-a11y-open-tab-warn = Soglia termica di avviso superata; apri scheda Ventole e sensori
overview-fans-a11y-open-tab-critical = Soglia termica critica superata; apri scheda Ventole e sensori

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Rete
tab-net-empty-no-interfaces-title = Nessuna interfaccia di rete
tab-net-empty-no-interfaces-subtitle = Nessuna interfaccia di rete rilevata su questo host.
tab-net-empty-filtered-title = Tutte le interfacce nascoste
tab-net-empty-filtered-both = { $virtual_count } interfacce virtuali e { $vpn_count } VPN sono nascoste. Usa i pulsanti di filtro sopra per mostrarle.
tab-net-empty-filtered-virtual = { $count ->
    [one] 1 interfaccia virtuale/container è nascosta. Attiva il filtro Virtuali sopra per mostrarla.
   *[other] { $count } interfacce virtuali/container sono nascoste. Attiva il filtro Virtuali sopra per mostrarle.
}
tab-net-empty-filtered-vpn = { $count ->
    [one] 1 interfaccia VPN è nascosta. Attiva il filtro VPN sopra per mostrarla.
   *[other] { $count } interfacce VPN sono nascoste. Attiva il filtro VPN sopra per mostrarle.
}
tab-net-empty-filtered-generic = Tutte le interfacce sono attualmente nascoste dai filtri attivi.
tab-net-link-up = Attivo
tab-net-link-lower-layer-down = Nessun segnale
tab-net-link-dormant = Inattivo
tab-net-link-down = Disconnesso
tab-net-link-unknown = Sconosciuto
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = Wi-Fi
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Bridge
tab-net-kind-virtual = Virtuale
tab-net-kind-loopback = Loopback
tab-net-kind-other = Altro
tab-net-summary-primary = Principale: { $name }
tab-net-summary-physical-up = { $active }/{ $total } fisiche attive
tab-net-summary-no-physical = Nessuna NIC fisica
tab-net-summary-phys-count = { $count } fis.
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } virt.
tab-net-filter-virtual-count = Virtuali ({ $count })
tab-net-filter-virtual-hidden = Virtuali ({ $count } nasc.)
tab-net-filter-virtual-a11y-empty = Attiva/disattiva interfacce virtuali e container (0 rilevate)
tab-net-filter-virtual-a11y-hide = { $count ->
    [one] Nascondi 1 interfaccia virtuale o container (lo, docker, bridge, veth)
   *[other] Nascondi { $count } interfacce virtuali e container (lo, docker, bridge, veth)
}
tab-net-filter-virtual-a11y-show = { $count ->
    [one] Mostra 1 interfaccia virtuale o container nascosta (lo, docker, bridge, veth)
   *[other] Mostra { $count } interfacce virtuali e container nascoste (lo, docker, bridge, veth)
}
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN ({ $count } nasc.)
tab-net-filter-vpn-a11y-empty = Attiva/disattiva interfacce VPN e tunnel Tailscale (0 rilevate)
tab-net-filter-vpn-a11y-hide = { $count ->
    [one] Nascondi 1 interfaccia VPN o tunnel Tailscale
   *[other] Nascondi { $count } interfacce VPN e tunnel Tailscale
}
tab-net-filter-vpn-a11y-show = { $count ->
    [one] Mostra 1 interfaccia VPN o tunnel Tailscale nascosta
   *[other] Mostra { $count } interfacce VPN e tunnel Tailscale nascoste
}
tab-net-sparkline-max = max { $ceiling }
tab-net-label-session = Sessione
tab-net-label-since-boot = Dall'avvio
tab-net-errors-and-drops = Errori / Scarti
tab-net-errors = Errori
tab-net-drops = Scarti
tab-net-errors-drops-summary = Err ↓{ $rx_err } ↑{ $tx_err } · Scarti ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Disconnesso
tab-net-wifi-hidden = Rete nascosta

### Power Tab
tab-power-desktop-empty-title = Alimentazione desktop · Nessuna batteria rilevata
tab-power-desktop-empty-online = Rete elettrica collegata — alimentazione esterna attiva. Il profilo energetico e lo stato grafico sono mostrati di seguito.
tab-power-desktop-empty-on-battery = Alimentazione di rete scollegata segnalata senza alcuna batteria presente. Il profilo energetico e lo stato grafico sono mostrati di seguito.
tab-power-desktop-empty-unknown = Stato alimentazione sconosciuto — nessuna batteria rilevata. Il profilo energetico e lo stato grafico sono mostrati di seguito.
tab-power-ac-online = Rete elettrica
tab-power-ac-on-battery = A batteria
tab-power-ac-unknown = Alimentazione sconosciuta
tab-power-battery-numbered = Batteria { $index }
tab-power-battery-named = Batteria · { $name }
tab-power-status-charging = In carica
tab-power-status-discharging = In scarica
tab-power-status-full = Carica completa
tab-power-status-not-charging = Non in carica
tab-power-status-unknown = Sconosciuto
tab-power-alert-critical = Livello batteria critico (≤ { $percent }%)
tab-power-alert-critical-charging = Livello batteria critico (≤ { $percent }%) · In carica
tab-power-alert-low = Avviso batteria scarica (≤ { $percent }%)
tab-power-alert-low-charging = Avviso batteria scarica (≤ { $percent }%) · In carica
tab-power-duration-under-min = <1m
tab-power-duration-over-99h = 99h+
tab-power-duration-hours-mins = { $hours }h { $mins }m
tab-power-duration-mins = { $mins }m
tab-power-eta-remaining = { $duration } rimanenti
tab-power-eta-until-full = { $duration } al 100%
tab-power-eta-fully-charged = Completamente carica
tab-power-eta-not-charging-ac = Non in carica (su rete elettrica)
tab-power-label-voltage-current = Tensione / Corrente
tab-power-label-stored-full = Carica / Massima
tab-power-label-design-capacity = Capacità di progetto
tab-power-label-battery-health = Salute batteria
tab-power-label-cycle-count = Cicli di carica
tab-power-label-charge-thresholds = Soglie di carica
tab-power-unavailable = Non disponibile
tab-power-cycles-not-reported = Non segnalati
tab-power-cycles-not-reported-zero = Non segnalati (0)
tab-power-cycles-count = { $count ->
    [one] 1 ciclo
   *[other] { $count } cicli
}
tab-power-thresholds-start-stop = Avvio { $start }% · Arresto { $stop }%
tab-power-thresholds-start-only = Avvio { $start }%
tab-power-thresholds-stop-only = Arresto { $stop }%
tab-power-thresholds-unsupported = Predefinito / Non supportato
tab-power-section-system-power = Energia e grafica di sistema
tab-power-badge-read-only = Sola lettura
tab-power-label-power-profile = Profilo energetico
tab-power-label-cpu-governor = Governor CPU
tab-power-label-cpu-epp = Preferenza energetica
tab-power-label-gpu-power = Consumo GPU
tab-power-label-graphics-mode = Modalità grafica
tab-power-label-discrete-gpu = GPU dedicata
tab-power-profile-performance = Prestazioni
tab-power-profile-balanced = Bilanciato
tab-power-profile-battery = Batteria
tab-power-profile-power-saver = Risparmio energetico
tab-power-gfx-integrated = Integrata
tab-power-gfx-hybrid = Ibrida
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Calcolo
tab-power-dgpu-powered-off = Spenta
tab-power-dgpu-active = Attiva
tab-power-dgpu-suspended-d3cold = Sospesa (D3cold)
tab-power-dgpu-transitioning = In transizione
tab-power-dgpu-none-detected = Nessuna rilevata
tab-power-dgpu-nvidia-fallback = GPU NVIDIA · { $bdf }
tab-power-dgpu-vendor-fallback = GPU { $vendor } · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = Nessun sensore hardware
tab-sensors-empty-no-sensors-subtitle = Nessuna ventola o canale sensore hwmon leggibile rilevato su questo sistema.
tab-sensors-empty-all-hidden-title = Tutti i sensori nascosti
tab-sensors-empty-all-hidden-subtitle = { $count ->
    [one] L'unico sensore hwmon rilevato è attualmente nascosto nella configurazione.
   *[other] Tutti i { $count } sensori hwmon rilevati sono attualmente nascosti nella configurazione.
}
tab-sensors-hidden-count = { $count ->
    [one] 1 sensore nascosto dalla configurazione
   *[other] { $count } sensori nascosti dalla configurazione
}
tab-sensors-section-fans = Ventole
tab-sensors-fans-count = { $count ->
    [one] 1 ventola
   *[other] { $count } ventole
}
tab-sensors-fan-numbered = Ventola { $index }
tab-sensors-fan-pwm = PWM { $percent }%
tab-sensors-fan-max = max { $rpm }
tab-sensors-fan-target = target { $rpm } RPM
tab-sensors-fan-tachometer = Tachimetro
tab-sensors-chip-sensor-count = { $count ->
    [one] 1 sensore
   *[other] { $count } sensori
}
tab-sensors-badge-crit = Crit.
tab-sensors-badge-warn = Avv.
tab-sensors-badge-fault = Guasto
tab-sensors-pin = Fissa
tab-sensors-pinned = Fissato
tab-sensors-pin-a11y = Fissa { $label } nella barra superiore
tab-sensors-unpin-a11y = Rimuovi { $label } dalla barra superiore
tab-sensors-tag-fan = Ventola
tab-sensors-tag-cpu = CPU
tab-sensors-tag-gpu = GPU
tab-sensors-tag-ddr5 = DDR5
tab-sensors-tag-ram = RAM
tab-sensors-tag-nvme = NVMe
tab-sensors-tag-drive = Unità
tab-sensors-tag-wifi = Wi-Fi
tab-sensors-tag-nic = NIC
tab-sensors-tag-acpi = ACPI
tab-sensors-tag-board = Scheda
tab-sensors-tag-usbc = USB-C
tab-sensors-tag-power = Energia
tab-sensors-fault-reported = Guasto del sensore segnalato
tab-sensors-bound-min = min { $value }
tab-sensors-bound-max = max { $value }
tab-sensors-bound-crit = crit { $value }
tab-sensors-bound-range = intervallo { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = I mount del filesystem host sono nascosti nella sandbox Flatpak; visualizzazione diagnostica unità UDisks2.
tab-storage-empty-title = Nessun dispositivo di archiviazione
tab-storage-empty-subtitle = Nessun dispositivo a blocchi o filesystem montato rilevato.
tab-storage-section-smart = Diagnostica SMART
tab-storage-smart-empty = Telemetria SMART UDisks2 non disponibile o in attesa della prima scansione
tab-storage-smart-virtual-note = La diagnostica SMART non è disponibile sui dischi virtuali.
tab-storage-smart-refreshing-msg = Interrogazione diagnostica SMART UDisks2…
tab-storage-refreshing = Aggiornamento…
tab-storage-refresh-a11y = Forza un aggiornamento immediato in sola lettura della diagnostica SMART tramite UDisks2
tab-storage-smart-badge-ok = SMART OK
tab-storage-smart-badge-warn = SMART AVVISO
tab-storage-smart-badge-na = SMART N/D
tab-storage-smart-warning = Avviso: { $details }
tab-storage-smart-no-counters = Nessun contatore SMART dettagliato segnalato
tab-storage-drive-fallback = Unità
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Virt
tab-storage-metric-temp = Temp.
tab-storage-metric-wear = Usura
tab-storage-metric-avail-spare = Riserva disp.
tab-storage-metric-data-written = Dati scritti
tab-storage-metric-power-on = Ore acceso
tab-storage-metric-media-errors = Errori supporto
tab-storage-metric-data-read = Dati letti
tab-storage-metric-unsafe-off = Spegn. anomali
tab-storage-metric-power-cycles = Cicli accens.
tab-storage-metric-bad-sectors = Settori dannegg.
tab-storage-smart-cache-ttl = cache { $ttl } s
tab-storage-smart-cache-secs-ago = cache { $ttl } s · { $age } s fa
tab-storage-smart-cache-mins-ago = cache { $ttl } s · { $age } m fa
tab-storage-smart-cache-hours-ago = cache { $ttl } s · { $age } h fa
tab-storage-power-on-hours = { $hours } h
tab-storage-section-block-io = I/O a blocchi
tab-storage-io-read-rate = L: { $rate }
tab-storage-io-write-rate = S: { $rate }
tab-storage-io-busy = { $percent } occupato
tab-storage-section-mounts = Filesystem montati
tab-storage-mounts-count = { $count ->
    [one] 1 volume
   *[other] { $count } volumi
}
tab-storage-mounts-empty = Nessun filesystem locale montato rilevato.
tab-storage-badge-ro = RO
tab-storage-mount-free = { $size } liberi

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60s
tabs-history-range-5m = 5m
tabs-history-range-60s-desc = Mostra lo storico della telemetria degli ultimi 60 secondi
tabs-history-range-5m-desc = Mostra lo storico sottocampionato della telemetria degli ultimi 5 minuti

### CPU Tab
tab-cpu-title = CPU
tab-cpu-default-model = Processore
tab-cpu-freq-max = Max
tab-cpu-freq-avg = Media
tab-cpu-core-count =
    { $count ->
        [one] { $count } core
       *[other] { $count } core
    }
tab-cpu-cores-online = { $online }/{ $total } attivi
tab-cpu-history-sampling = Campionamento storico…
tab-cpu-history-60s = Storico 60s · 0–100%
tab-cpu-history-5m-downsampled = Storico 5m (sottocampionato) · 0–100%
tab-cpu-history-5m-warming-up = Storico 5m (avvio) · 0–100%
tab-cpu-breakdown-user = Utente
tab-cpu-breakdown-sys = Sistema
tab-cpu-breakdown-iowait = Attesa I/O
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Steal
tab-cpu-section-scheduler = Sistema e scheduler
tab-cpu-label-governor = Governor
tab-cpu-label-scaling-driver = Driver di scaling
tab-cpu-label-epp = Pref. energia/prest.
tab-cpu-label-load-avg = Carico medio (1m / 5m / 15m)
tab-cpu-label-scheduler-entities = Entità scheduler
tab-cpu-scheduler-entities-value = { $runnable } eseguibili / { $total } totali
tab-cpu-label-tasks = Attività (in esec. / bloccate)
tab-cpu-tasks-value = { $running } in esecuzione / { $blocked } bloccate
tab-cpu-label-context-switches = Cambi di contesto
tab-cpu-label-interrupts = Interrupt
tab-cpu-section-per-core = Utilizzo per core
tab-cpu-sampling-per-core = Campionamento telemetria per core…
tab-cpu-core-offline = offline
tab-cpu-core-temps-title = Temperature core / die
tab-cpu-core-temps-peak = Temperature core / die · picco { $peak }
tab-cpu-core-temps-unavailable = Sensori termici per core non disponibili (--)
tab-cpu-core-temps-unavailable-pkg = Sensori termici per core non disponibili · Package { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [one] { $cores } · { $count } sensore
       *[other] { $cores } · { $count } sensori
    }
tab-cpu-per-core-summary-pkg = { $cores } · Pkg { $temp }
tab-cpu-section-top-processes = Processi CPU principali
tab-cpu-sampling-processes = Campionamento processi host attivi…
tab-cpu-top-count = Primi { $count }
tab-cpu-col-process = Processo
tab-cpu-col-pid-threads-state = PID · Thr · Stato
tab-cpu-col-cpu = CPU
tab-cpu-process-unknown = <sconosciuto>
tab-cpu-process-meta = PID { $pid } · { $threads }t · { $state }
tab-cpu-flatpak-process-detail = L'elenco dei processi host è isolato all'interno di Flatpak.

### GPU Tab
tab-gpu-empty-title = Nessuna GPU rilevata
tab-gpu-empty-subtitle = Nessuna scheda grafica NVIDIA NVML o Linux DRM rilevata su questo sistema.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Riattiv.
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = attiva
tab-gpu-state-sleeping-d3 = sospesa in D3
tab-gpu-state-waking-d3 = in riattivazione da D3
tab-gpu-selector-selected-desc = { $name } ({ $state }), selezionata
tab-gpu-selector-select-desc = Seleziona { $name } ({ $state })
tab-gpu-hero-core = Core
tab-gpu-hero-busy = Uso
tab-gpu-hero-clock = Freq.
tab-gpu-hero-state = Stato
tab-gpu-mem-util-inline = Mem { $percent }
tab-gpu-badge-throttled = Limitata
tab-gpu-subtitle-driver = Driver { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Usata
tab-gpu-vram-free = Libera
tab-gpu-vram-total = Totale
tab-gpu-label-memory-controller = Controller memoria
tab-gpu-label-gtt-memory = Memoria GTT
tab-gpu-section-power-cooling = Alimentazione e raffreddamento
tab-gpu-power-pending-after-wake = Consumo in attesa o filtrato dopo il risveglio.
tab-gpu-label-power-draw = Consumo energetico
tab-gpu-label-power-limit = Limite di potenza
tab-gpu-label-die-temp = Temperatura die
tab-gpu-label-hotspot-temp = Temperatura hotspot
tab-gpu-label-memory-temp = Temperatura memoria
tab-gpu-label-fan-speed = Velocità ventola
tab-gpu-section-clocks-pcie-media = Frequenze, PCIe e media
tab-gpu-label-graphics-clock = Frequenza grafica
tab-gpu-label-memory-clock = Frequenza memoria
tab-gpu-label-sm-clock = Frequenza SM
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Codificatore (NVENC)
tab-gpu-label-decoder-nvdec = Decodificatore (NVDEC)
tab-gpu-section-clocks-device = Frequenze e dispositivo
tab-gpu-label-actual-clock = Frequenza effettiva
tab-gpu-label-current-clock = Frequenza attuale
tab-gpu-label-min-max-clock = Frequenza min / max
tab-gpu-label-min-clock = Frequenza min
tab-gpu-label-max-clock = Frequenza max
tab-gpu-gt0-render = GT0 (Rendering)
tab-gpu-gt1-media = GT1 (Media)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Temperatura
tab-gpu-label-vendor = Produttore
tab-gpu-label-driver = Driver
tab-gpu-label-drm-card = Scheda DRM
tab-gpu-label-pci-address = Indirizzo PCI
tab-gpu-label-gpu = GPU
tab-gpu-label-vram-capacity = Capacità VRAM
tab-gpu-label-rtd3-guard = Protezione sospensione RTD3
tab-gpu-label-runtime-pm = PM runtime
tab-gpu-pm-transitioning = In transizione
tab-gpu-pm-suspended-d3 = Sospesa (D3)
tab-gpu-status-waking = Riattivazione…
tab-gpu-status-sleeping-d3 = Sospesa (D3)
tab-gpu-status-standby = Standby
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = La GPU è in transizione tra D0 e D3; nessuna interrogazione NVML viene inviata finché lo stato energetico non si stabilizza per proteggere la batteria ed evitare blocchi al risveglio.
tab-gpu-nvidia-d3-note = Nessuna interrogazione NVML viene eseguita mentre questa GPU è sospesa in D3cold, preservando l'autonomia senza risvegliare la GPU dedicata.
tab-gpu-drm-waking-note = La GPU è in transizione energetica; le letture sysfs DRM di frequenza e hwmon sono in pausa finché il dispositivo non si stabilizza.
tab-gpu-drm-d3-note = Nessuna lettura sysfs DRM di frequenza o hwmon viene eseguita mentre è sospesa in D3cold per preservare la batteria senza risvegliare la GPU.
tab-gpu-section-fdinfo = Utilizzo motori (fdinfo)
tab-gpu-fdinfo-on = fdinfo: On
tab-gpu-fdinfo-off = fdinfo: Off
tab-gpu-fdinfo-disable-desc = Disattiva la profilazione opzionale dei motori GPU tramite /proc/<pid>/fdinfo per lo stesso UID
tab-gpu-fdinfo-enable-desc = Attiva la profilazione opzionale dei motori GPU tramite /proc/<pid>/fdinfo per lo stesso UID mentre la scheda GPU è aperta
tab-gpu-fdinfo-disabled-note = Funzione opzionale disattivata. Attivando fdinfo viene eseguita la scansione di /proc/<pid>/fdinfo per lo stesso UID SOLO mentre la scheda GPU è aperta per mostrare l'utilizzo per motore (Rendering, Video, Calcolo, Copia).
tab-gpu-fdinfo-idle = Inattiva / nessun client DRM attivo
tab-gpu-flatpak-fdinfo-detail = L'ispezione fdinfo della GPU tra processi è isolata all'interno di Flatpak.
tab-gpu-throttle-hw-thermal = Termico HW
tab-gpu-throttle-power-brake = Freno potenza
tab-gpu-throttle-hw-slowdown = Rallentamento HW
tab-gpu-throttle-sw-thermal = Termico SW
tab-gpu-throttle-power-cap = Limite potenza
tab-gpu-throttle-sync-boost = Sync Boost
tab-gpu-throttle-app-clocks = Freq. app
tab-gpu-throttle-display-clock = Freq. schermo
tab-gpu-throttle-flags = Flag 0x{ $hex }
tab-gpu-nvidia-default-title = GPU NVIDIA
tab-gpu-pill-nvidia-dgpu = dGPU NVIDIA
tab-gpu-drm-title-intel-igpu = GPU integrata Intel
tab-gpu-drm-title-intel = Grafica Intel
tab-gpu-drm-title-amd-dgpu = dGPU AMD Radeon
tab-gpu-drm-title-amd = Grafica AMD
tab-gpu-drm-title-amd-apu = Grafica AMD Radeon
tab-gpu-drm-title-nvidia = GPU NVIDIA DRM
tab-gpu-drm-title-generic = Grafica DRM
tab-gpu-drm-title-driver = GPU DRM ({ $driver })
tab-gpu-pill-intel-igpu = iGPU Intel
tab-gpu-pill-intel-dgpu = dGPU Intel
tab-gpu-pill-amd-dgpu = dGPU AMD
tab-gpu-pill-amd-igpu = iGPU AMD
tab-gpu-pill-amd = GPU AMD
tab-gpu-pill-nvidia-drm = NVIDIA DRM
tab-gpu-pill-drm-generic = GPU DRM
tab-gpu-engine-render = Rendering
tab-gpu-engine-graphics = Grafica
tab-gpu-engine-compute = Calcolo
tab-gpu-engine-video = Video
tab-gpu-engine-video-enhance = Ottimizz. video
tab-gpu-engine-copy = Copia
tab-gpu-engine-dma-copy = Copia DMA
tab-gpu-engine-encode = Codifica
tab-gpu-engine-decode = Decodifica
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Video (VCN)
tab-gpu-engine-video-uvd = Video (UVD)
tab-gpu-engine-encode-vce = Codifica (VCE)
tab-gpu-engine-generic = Motore

### Memory Tab
tab-memory-title = Memoria
tab-memory-status-high = Alta
tab-memory-status-critical = Critica
tab-memory-status-idle = Inattiva
tab-memory-legend-used = Usata
tab-memory-legend-cache = Cache
tab-memory-legend-free = Libera
tab-memory-label-active = Attiva
tab-memory-label-inactive = Inattiva
tab-memory-label-cached = In cache
tab-memory-label-buffers = Buffer
tab-memory-label-available = Disponibile
tab-memory-label-usable-total = Utilizzabile / Totale
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Condivisa
tab-memory-label-dirty = Sporca
tab-memory-slab-with-recl = { $total } ({ $recl } ricl.)
tab-memory-slab-recl-only = { $recl } ricl.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } wb)
tab-memory-section-history = Storico RAM
tab-memory-history-peak = Picco { $percent }
tab-memory-sampling-history = Campionamento storico RAM…
tab-memory-section-zram = Compressione ZRAM
tab-memory-zram-device-count =
    { $count ->
        [one] { $count } dispositivo
       *[other] { $count } dispositivi
    }
tab-memory-zram-disksize = Dimensione disco
tab-memory-zram-priority = Priorità
tab-memory-zram-uncompressed = Non compressi
tab-memory-zram-compressed = Compressi
tab-memory-zram-allocator = Allocatore
tab-memory-zram-ram-saved = RAM risparmiata
tab-memory-zram-not-configured = ZRAM: non configurato
tab-memory-section-swap-and-zram = Swap e ZRAM
tab-memory-section-disk-swap = Swap su disco
tab-memory-swap-total = Swap totale
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Disco
tab-memory-swap-not-configured = Non configurato
tab-memory-swap-zram-only = Solo ZRAM
tab-memory-swap-empty-none = Nessuno swap su disco o dispositivo ZRAM configurato su questo host.
tab-memory-swap-empty-disk = Nessun file di swap o partizione swap configurata su disco.
tab-memory-swap-priority-value = pri { $priority }
tab-memory-system-swap = Swap di sistema
tab-memory-swap-kind-file = File
tab-memory-swap-kind-partition = Partizione
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Swap
tab-memory-section-top-processes = Processi memoria principali
tab-memory-processes-col-rss-ram = RSS / RAM
tab-memory-sampling-processes = Campionamento memoria processi…
tab-memory-process-unknown = [sconosciuto]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = L'elenco memoria dei processi host è isolato all'interno di Flatpak.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Barra
settings-tab-colors = Colori
settings-tab-sensors = Sensori
settings-tab-alerts = Avvisi
settings-tab-general = Generali
settings-tab-top-bar-desc = Personalizza indicatori della barra superiore, profili e comportamento al clic sul pannello
settings-tab-colors-desc = Personalizza palette di colori, RGBA per modulo e contrasto WCAG
settings-tab-sensors-desc = Configura alias sensori hwmon, sensori nascosti, NIC e sonde GPU
settings-tab-alerts-desc = Configura soglie di avviso e notifiche desktop
settings-tab-general-desc = Configura intervalli di campionamento, unità, monitor di sistema e backup configurazione
settings-tab-selected-desc = Sezione impostazioni { $section }, selezionata
settings-seconds-short = { $value } s

### Color & Hex Studio Widget
color-studio-default-theme-name = Tema Pulse personalizzato
color-studio-element-icon = Icona
color-studio-element-primary-text = Testo primario
color-studio-element-secondary-text = Testo secondario
color-studio-element-graph-stroke = Tratto grafico / anello
color-studio-element-graph-fill = Riempimento grafico + opacità
color-studio-element-pill-bg = Sfondo indicatore
color-studio-element-pill-border = Bordo indicatore
color-studio-element-warn = Soglia avviso
color-studio-element-critical = Soglia critica
color-studio-element-short-icon = Icona
color-studio-element-short-primary-text = Testo prim.
color-studio-element-short-secondary-text = Testo sec.
color-studio-element-short-graph-stroke = Tratto graf.
color-studio-element-short-graph-fill = Riemp. graf.
color-studio-element-short-pill-bg = Sfondo ind.
color-studio-element-short-pill-border = Bordo ind.
color-studio-element-short-warn = Avviso
color-studio-element-short-critical = Critico
color-studio-target-global = Globale · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = CPU
color-studio-module-gpu = GPU
color-studio-module-memory = Memoria
color-studio-module-thermal = Termico
color-studio-module-fan = Ventola
color-studio-module-storage = Dischi
color-studio-module-network = Rete
color-studio-module-battery = Batteria
color-studio-stop-normal = Normale
color-studio-stop-warn = Avviso
color-studio-stop-critical = Critico
color-studio-stop-sub = Soglia { $stop } · { $hex }
color-studio-stop-name = Soglia colore { $stop }
color-studio-stop-desc = Seleziona il colore della soglia { $stop } per la modifica HSVA ed esadecimale
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Contrasto inferiore a { $ratio }:1 sul pannello COSMIC attivo
color-studio-fix-contrast = Correggi contrasto
color-studio-fix-contrast-desc = Regola luminosità o opacità per raggiungere il rapporto di contrasto WCAG desiderato
color-studio-fill-opacity-sub = Opacità riempimento { $percent }% (eredita la tonalità del tratto)
color-studio-area-fill-opacity = Opacità riempimento area
color-studio-graph-fill-opacity-a11y = Opacità riempimento grafico
color-studio-graph-fill-opacity-desc = Regola la percentuale di opacità del riempimento dello sparkline
color-studio-hex-placeholder = #RRGGBB o #RRGGBBAA
color-studio-hex-hint = Inserisci #RGB, #RGBA, #RRGGBB o #RRGGBBAA
color-studio-hex-err-empty = La stringa colore HEX è vuota
color-studio-hex-err-prefix = Il colore HEX contiene spazi imprevisti o un prefisso '#' duplicato
color-studio-hex-err-length = Lunghezza colore HEX non valida ({ $actual }); attese 3, 4, 6 o 8 cifre esadecimali
color-studio-hex-err-digit = Cifra esadecimale non valida '{ $ch }' all'indice { $index }
color-studio-hex-apply-desc = Applica il colore HEX digitato
color-studio-hex-copy-desc = Copia il colore HEX attivo negli appunti
color-studio-paste = Incolla
color-studio-hex-paste-desc = Incolla il colore HEX dagli appunti
color-studio-channel-hue = Tonalità
color-studio-channel-hue-desc = Angolo di tonalità in gradi
color-studio-channel-saturation = Saturazione
color-studio-channel-saturation-desc = Percentuale di saturazione del colore
color-studio-channel-value = Luminosità
color-studio-channel-value-desc = Percentuale di luminosità (valore HSV) del colore
color-studio-channel-alpha = Alfa
color-studio-channel-alpha-desc = Opacità del canale alfa da 0 a 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Modalità colore
color-studio-mode-solid = Fisso
color-studio-mode-solid-desc = Modifica un singolo colore RGBA fisso
color-studio-mode-threshold = A soglie
color-studio-mode-threshold-desc = Modifica i colori dinamici per le soglie Normale / Avviso / Critico
color-studio-transition = Transizione
color-studio-transition-step = A scatti
color-studio-transition-step-desc = Cambia nettamente alle soglie di avviso e critico
color-studio-transition-smooth = Gradiente fluido
color-studio-transition-smooth-desc = Interpola in modo fluido tra le soglie Normale, Avviso e Critico
color-studio-curated-swatches = Campioni selezionati
color-studio-recent-colors = Colori personalizzati recenti
color-studio-recent-empty = I colori HEX o campioni applicati appaiono qui (max 8)
color-studio-recent-swatch-name = Recente { $index } ({ $hex })
color-studio-swatch-apply-desc = Applica il campione { $name } ({ $hex })
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = Ciano COSMIC
color-studio-swatch-teal = Verde acqua
color-studio-swatch-sapphire = Zaffiro
color-studio-swatch-indigo = Indaco
color-studio-swatch-amethyst = Ametista
color-studio-swatch-rose = Rosa
color-studio-swatch-coral = Corallo
color-studio-swatch-amber = Ambra
color-studio-swatch-emerald = Smeraldo
color-studio-swatch-mint = Menta
color-studio-swatch-sky = Cielo
color-studio-swatch-lavender = Lavanda
color-studio-swatch-crimson = Cremisi
color-studio-swatch-gold = Oro
color-studio-swatch-lime = Lime
color-studio-swatch-cobalt = Cobalto
color-studio-swatch-slate = Ardesia
color-studio-swatch-graphite = Grafite
color-studio-swatch-charcoal = Antracite
color-studio-swatch-ink = Inchiostro
color-studio-swatch-frost = Gelo
color-studio-swatch-cloud = Nuvola
color-studio-swatch-glass-dark = Vetro scuro
color-studio-swatch-glass-light = Vetro chiaro

### Settings: Colors Sub-Tab
settings-colors-palette-title = Palette di colori
settings-colors-live-dark-sync = Sincr. tema scuro
settings-colors-live-light-sync = Sincr. tema chiaro
settings-colors-palette-apply-desc = Applica la palette di colori { $palette }
settings-colors-contrast-title = Leggibilità e controllo contrasto
settings-colors-contrast-auto-adjust = Regolazione automatica per temi chiari/scuri
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Contrasto min { $ratio }:1
settings-colors-min-contrast-preset-desc = Imposta l'obiettivo di contrasto minimo WCAG a { $ratio }:1
settings-colors-min-contrast-slider-name = Rapporto di contrasto minimo WCAG
settings-colors-min-contrast-slider-desc = Regola il rapporto di contrasto minimo obiettivo da 1.0 a 10.0
settings-colors-overrides-active = Personalizzazioni globali o per modulo attive
settings-colors-overrides-clean = Tutti i moduli usano i colori predefiniti della palette
settings-colors-reset-all = Ripristina tutto alla palette
settings-colors-reset-all-desc = Cancella tutte le personalizzazioni di colore globali e per modulo
settings-colors-global-overrides-title = Personalizzazioni globali
settings-colors-custom-count = { $count } pers.
settings-colors-module-overrides-title = Personalizzazioni per modulo
settings-colors-modules-count = { $count ->
    [one] { $count } modulo
   *[other] { $count } moduli
    }
settings-colors-module-overrides-name = Personalizzazioni colore { $module }
settings-colors-module-overrides-desc = Espandi o comprimi le personalizzazioni colore per elemento di { $module }
settings-colors-select-target-desc = Seleziona { $target } per modificarlo nello Studio colori
settings-colors-graph-fill-opacity = Opacità riempimento grafico
settings-colors-reset-global = Ripristina globali
settings-colors-reset-global-desc = Cancella tutte le personalizzazioni globali degli elementi
settings-colors-reset-module = Ripristina alla palette
settings-colors-reset-module-desc = Cancella le personalizzazioni di colore del modulo { $module }
settings-colors-apply-all = Applica { $element } a tutti
settings-colors-apply-all-desc = Applica il colore dell'elemento attivo globalmente a tutti gli 8 moduli
settings-colors-theme-share-title = Condivisione tema (RON / JSON)
settings-colors-theme-name-placeholder = Nome tema
settings-colors-bundle-format-desc = Seleziona il formato { $format } del pacchetto tema
settings-colors-bundle-export = Esporta
settings-colors-bundle-export-desc = Genera un pacchetto tema condivisibile in RON o JSON
settings-colors-bundle-copy-desc = Copia il testo del pacchetto tema negli appunti
settings-colors-bundle-paste-desc = Incolla il pacchetto tema dagli appunti
settings-colors-bundle-import = Importa
settings-colors-bundle-import-desc = Convalida e applica il pacchetto tema incollato
settings-colors-bundle-payload-placeholder = Incolla pacchetto tema RON o JSON…
settings-colors-bundle-hint = L'esportazione genera pacchetti RON portatili o JSON compatti

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = guasto
settings-top-bar-val-rpm = { $value } RPM
settings-top-bar-val-volts = { $value } V
settings-top-bar-val-amps = { $value } A
settings-top-bar-val-watts = { $value } W
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = { $enabled }/{ $total } attivi
settings-top-bar-preview-title = Anteprima live barra superiore
settings-top-bar-preview-hint = Anteprima live non interattiva sul tema attivo del pannello COSMIC (scorre se larga)
settings-top-bar-budget-title = Spazio pannello
settings-top-bar-budget-fits = { $used } / { $budget } px · Entra
settings-top-bar-budget-shed = { $requested } / { $budget } px · { $count } nascosti per spazio
settings-top-bar-budget-icon-fallback = Solo icona
settings-top-bar-budget-fallback-notice = Lo spazio disponibile sul pannello ({ $budget } px) è inferiore al primo indicatore — Pulse mostra un pulsante icona compatto.
settings-top-bar-budget-compact-tip = Spazio pannello esaurito — sposta in alto i moduli prioritari, usa il carattere piccolo o riduci le metriche extra.
settings-top-bar-presets-title = Profili di layout rapidi
settings-top-bar-preset-apply-desc = Applica il profilo barra superiore { $preset }
settings-top-bar-modules-title = Moduli ordinati della barra superiore
settings-top-bar-priority-hint = L'ordine definisce la priorità: gli elementi in alto mantengono spazio per primi quando il pannello si restringe.
settings-top-bar-hidden-no-space = Nascosto — spazio esaurito
settings-top-bar-items-count = { $count ->
    [one] { $count } elemento
   *[other] { $count } elementi
    }
settings-top-bar-close-module-picker = − Chiudi selettore moduli
settings-top-bar-add-module = + Aggiungi modulo
settings-top-bar-add-module-desc = Apri o chiudi il selettore per aggiungere un modulo di telemetria alla barra superiore
settings-top-bar-close-sensor-picker = − Chiudi selettore sensori
settings-top-bar-add-sensor = + Sensore hwmon pers.
settings-top-bar-add-sensor-desc = Apri o chiudi il selettore di sensori hwmon live per fissare un indicatore personalizzato
settings-top-bar-add-separator = Aggiungi separatore:
settings-top-bar-sep-pipe = | Barra
settings-top-bar-sep-dot = · Punto
settings-top-bar-sep-gap = Spazio
settings-top-bar-sep-pipe-append-desc = Aggiungi un separatore verticale a barra
settings-top-bar-sep-dot-append-desc = Aggiungi un separatore a punto centrato
settings-top-bar-sep-gap-append-desc = Aggiungi un separatore di spaziatura
settings-top-bar-modules-empty = Nessun modulo o separatore configurato. Scegli un profilo o clicca su '+ Aggiungi modulo' sopra.
settings-top-bar-pick-module-hint = Clicca su un modulo o separatore per aggiungerlo:
settings-top-bar-pick-cpu = + CPU
settings-top-bar-pick-cpu-desc = Aggiungi indicatore telemetria CPU
settings-top-bar-pick-gpu = + GPU
settings-top-bar-pick-gpu-desc = Aggiungi indicatore telemetria GPU
settings-top-bar-pick-memory = + Memoria
settings-top-bar-pick-memory-desc = Aggiungi indicatore telemetria memoria
settings-top-bar-pick-fan = + Ventola
settings-top-bar-pick-fan-desc = Aggiungi indicatore ventola / sensore
settings-top-bar-pick-storage = + Dischi
settings-top-bar-pick-storage-desc = Aggiungi indicatore I/O dischi
settings-top-bar-pick-network = + Rete
settings-top-bar-pick-network-desc = Aggiungi indicatore traffico di rete
settings-top-bar-pick-battery = + Batteria
settings-top-bar-pick-battery-desc = Aggiungi indicatore batteria / alimentazione
settings-top-bar-pick-pipe = + | Barra
settings-top-bar-pick-pipe-desc = Aggiungi separatore verticale a barra
settings-top-bar-pick-dot = + · Punto
settings-top-bar-pick-dot-desc = Aggiungi separatore a punto centrato
settings-top-bar-pick-gap = + Spazio
settings-top-bar-pick-gap-desc = Aggiungi spazio trasparente
settings-top-bar-sensor-picker-title = Sensori hwmon disponibili
settings-top-bar-sensor-picker-sampling = Campionamento chip hwmon… i sensori su bus lenti (NVMe, SPD5118 DDR5, ventole) appariranno a breve.
settings-common-not-detected = Non rilevato
settings-top-bar-sensor-picker-empty = Nessun sensore hwmon rilevato su questo sistema.
settings-top-bar-sensor-picker-hint = Scegli un canale hwmon rilevato da aggiungere come indicatore personalizzato:
settings-top-bar-sensor-pinned = Fissato
settings-top-bar-sensor-add = + Aggiungi
settings-top-bar-sensor-pin-desc = Fissa { $sensor } nella barra superiore
settings-top-bar-move-up-desc = Sposta l'elemento a sinistra / in alto nella barra superiore
settings-top-bar-move-down-desc = Sposta l'elemento a destra / in basso nella barra superiore
settings-top-bar-item-done = Fine
settings-top-bar-item-edit = Modifica
settings-top-bar-item-edit-desc = Espandi o comprimi le opzioni dettagliate dei campi
settings-top-bar-item-remove-desc = Rimuovi questo elemento dalla barra superiore
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Pkg°
settings-top-bar-sub-max-temp = Max°
settings-top-bar-sub-ghz = GHz
settings-top-bar-sub-load = Carico
settings-top-bar-sub-icon-only = Solo icona
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = W
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:Nasc.
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Grafico
settings-top-bar-sub-avail = Disp.
settings-top-bar-sub-fastest-fan-pwm = Ventola più veloce · PWM %
settings-top-bar-sub-fastest-fan-rpm = Ventola più veloce RPM
settings-top-bar-sub-all-fans = Tutte le ventole
settings-top-bar-sub-two-line = 2 righe
settings-top-bar-sub-hide-below = { $parts } · Nasc. <{ $kbs }K
settings-top-bar-sub-hide-below-only = Nasc. <{ $kbs }K
settings-top-bar-sub-auto-hide-ac = Nascondi su rete
settings-top-bar-sep-pipe-sub = Barra verticale (|)
settings-top-bar-sep-dot-sub = Punto centrato (·)
settings-top-bar-sep-gap-sub = Spazio trasparente
settings-top-bar-title-sensor-named = Sensore · { $label }
settings-top-bar-title-fan-max = Ventola · Max RPM
settings-top-bar-title-fan-all = Ventola · Tutte
settings-top-bar-title-sep-pipe = Separatore · Barra
settings-top-bar-title-sep-dot = Separatore · Punto
settings-top-bar-title-sep-gap = Separatore · Spazio
settings-top-bar-visual-area = Area
settings-top-bar-visual-line = Linea
settings-top-bar-visual-ring = Anello
settings-top-bar-visual-bar = Barra
settings-top-bar-visual-cores = Core
settings-top-bar-visual-style = Stile grafico inline:
settings-top-bar-visual-set-desc = Imposta grafico inline su { $style }
settings-top-bar-decimals = Decimali:
settings-top-bar-decimals-desc = { $count ->
    [one] Mostra { $count } cifra decimale
   *[other] Mostra { $count } cifre decimali
    }
settings-top-bar-field-label = Etichetta
settings-top-bar-field-prefix = { $label }:
settings-top-bar-clear = Pulisci
settings-top-bar-clear-field-desc = Pulisci { $label }
settings-top-bar-toggle-icon = Icona
settings-top-bar-toggle-usage = Uso %
settings-top-bar-toggle-percent = Perc. %
settings-top-bar-toggle-power = Potenza W
settings-top-bar-toggle-two-line = 2 righe
settings-top-bar-toggle-two-line-stack = Impila 2 righe
settings-top-bar-quick-combos = Combinazioni rapide:
settings-top-bar-cpu-usage-only = Solo uso
settings-top-bar-cpu-usage-only-desc = Mostra percentuale di utilizzo CPU senza temperatura né grafico
settings-top-bar-cpu-usage-temp = Uso + °C
settings-top-bar-cpu-usage-temp-desc = Mostra utilizzo CPU % e temperatura package
settings-top-bar-cpu-ghz-spark = GHz + Grafico
settings-top-bar-cpu-ghz-spark-desc = Mostra utilizzo CPU %, frequenza in GHz e sparkline ad area
settings-top-bar-cpu-icon-desc = Attiva o disattiva icona CPU
settings-top-bar-cpu-usage-desc = Attiva o disattiva utilizzo CPU %
settings-top-bar-cpu-clock = Freq. GHz
settings-top-bar-cpu-clock-desc = Attiva o disattiva frequenza CPU
settings-top-bar-cpu-load = Carico medio
settings-top-bar-cpu-load-desc = Attiva o disattiva carico kernel a 1 minuto
settings-top-bar-cpu-stack-desc = Impila i valori secondari CPU su 2 righe
settings-top-bar-cpu-temp-source = Sorgente temperatura:
settings-top-bar-cpu-temp-off = Temp: Off
settings-top-bar-cpu-temp-off-desc = Nascondi temperatura CPU
settings-top-bar-cpu-temp-pkg = Package
settings-top-bar-cpu-temp-pkg-desc = Mostra temperatura package CPU (FD Hot-Tier)
settings-top-bar-cpu-temp-max = Core max
settings-top-bar-cpu-temp-max-desc = Mostra la temperatura del core più caldo
settings-top-bar-cpu-label-placeholder = Prefisso opzionale (es. CPU)
settings-top-bar-gpu-icon-desc = Attiva o disattiva icona GPU
settings-top-bar-gpu-usage-desc = Attiva o disattiva utilizzo GPU %
settings-top-bar-gpu-temp = Temp
settings-top-bar-gpu-temp-desc = Attiva o disattiva temperatura GPU
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = Attiva o disattiva utilizzo VRAM
settings-top-bar-gpu-power-desc = Attiva o disattiva consumo GPU in watt
settings-top-bar-gpu-clock = Freq.
settings-top-bar-gpu-clock-desc = Attiva o disattiva frequenza grafica GPU
settings-top-bar-gpu-stack-desc = Impila i valori secondari GPU
settings-top-bar-gpu-selector = Selettore GPU:
settings-top-bar-gpu-auto = Auto
settings-top-bar-gpu-auto-desc = Preferisci dGPU attiva, ripiega su iGPU
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Fissa GPU dedicata
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Fissa GPU integrata
settings-top-bar-gpu-both = Entrambe
settings-top-bar-gpu-both-desc = Mostra sia dGPU che iGPU
settings-top-bar-gpu-d3-label = Comportamento in sospensione D3cold:
settings-top-bar-gpu-d3-zzz = Zzz attenuato
settings-top-bar-gpu-d3-zzz-desc = Mostra Zzz attenuato mentre la dGPU è sospesa in D3cold
settings-top-bar-gpu-d3-hide = Nascondi
settings-top-bar-gpu-d3-hide-desc = Nascondi l'indicatore GPU mentre la dGPU è sospesa in D3cold
settings-top-bar-gpu-d3-igpu = Mostra iGPU
settings-top-bar-gpu-d3-igpu-desc = Mostra la telemetria iGPU mentre la dGPU è sospesa in D3cold
settings-top-bar-gpu-label-placeholder = Prefisso opzionale (es. GPU)
settings-top-bar-mem-format = Formato visualizzazione RAM:
settings-top-bar-mem-percent-desc = Mostra percentuale di RAM usata
settings-top-bar-mem-used = Usata
settings-top-bar-mem-used-desc = Mostra quantità di RAM usata
settings-top-bar-mem-used-total = Usata/Totale
settings-top-bar-mem-used-total-desc = Mostra RAM usata/totale
settings-top-bar-mem-available = Disponibile
settings-top-bar-mem-available-desc = Mostra RAM disponibile
settings-top-bar-mem-text-off = Senza testo
settings-top-bar-mem-text-off-desc = Mostra solo icona/grafico senza testo RAM
settings-top-bar-mem-icon-desc = Attiva o disattiva icona memoria
settings-top-bar-mem-swap = Swap
settings-top-bar-mem-swap-desc = Mostra utilizzo swap attivo
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = Mostra rapporto di compressione ZRAM
settings-top-bar-mem-stack-desc = Impila le metriche secondarie di memoria
settings-top-bar-mem-label-placeholder = Prefisso opzionale (es. RAM)
settings-top-bar-fan-target = Sensore di destinazione:
settings-top-bar-fan-fastest = Più veloce
settings-top-bar-fan-fastest-desc = Mostra gli RPM del tachimetro della ventola più veloce rilevata
settings-top-bar-fan-all = Tutte
settings-top-bar-fan-all-desc = Mostra tutti i tachimetri delle ventole rilevate
settings-top-bar-fan-pick-sensor = Scegli sensore
settings-top-bar-fan-pick-sensor-desc = Apri il selettore hwmon per aggiungere un sensore specifico
settings-top-bar-fan-bound-key = Chiave associata: { $key } ({ $label })
settings-top-bar-fan-icon-desc = Attiva o disattiva icona ventola/sensore
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = Mostra percentuale ciclo PWM
settings-top-bar-fan-hide-zero = Nascondi 0 RPM
settings-top-bar-fan-hide-zero-desc = Nascondi indicatore quando la ventola è a 0 RPM
settings-top-bar-fan-stack-desc = Impila la lettura secondaria
settings-top-bar-fan-label-placeholder = Etichetta personalizzata (es. DIMM)
settings-top-bar-storage-icon-desc = Attiva o disattiva icona dischi
settings-top-bar-storage-read = Lettura
settings-top-bar-storage-read-desc = Mostra velocità di lettura disco
settings-top-bar-storage-write = Scrittura
settings-top-bar-storage-write-desc = Mostra velocità di scrittura disco
settings-top-bar-storage-mount-pct = Mount %
settings-top-bar-storage-mount-pct-desc = Mostra percentuale occupazione filesystem
settings-top-bar-storage-stack = Impila L/S 2 righe
settings-top-bar-storage-stack-desc = Impila verticalmente velocità di lettura e scrittura
settings-top-bar-storage-mount = Mount
settings-top-bar-storage-mount-placeholder = Percorso di mount (es. / o /home)
settings-top-bar-storage-device = Dispositivo
settings-top-bar-storage-device-placeholder = Filtro disco (vuoto = tutti i fisici)
settings-top-bar-storage-all-disks = Tutti i dischi
settings-top-bar-storage-all-disks-desc = Aggrega tutti i dischi fisici
settings-top-bar-storage-filter-disk-desc = Filtra indicatore dischi su { $disk }
settings-top-bar-storage-label-placeholder = Prefisso opzionale (es. SSD)
settings-top-bar-net-layout = Disposizione direzioni:
settings-top-bar-net-two-line = ↓/↑ 2 righe
settings-top-bar-net-two-line-desc = Mostra velocità di ricezione e invio impilate su 2 righe
settings-top-bar-net-down-only = Solo download
settings-top-bar-net-down-only-desc = Mostra solo velocità di download (RX)
settings-top-bar-net-up-only = Solo upload
settings-top-bar-net-up-only-desc = Mostra solo velocità di upload (TX)
settings-top-bar-net-icon-desc = Attiva o disattiva icona rete
settings-top-bar-net-down = Giù ↓
settings-top-bar-net-down-desc = Mostra velocità di download
settings-top-bar-net-up = Su ↑
settings-top-bar-net-up-desc = Mostra velocità di upload
settings-top-bar-net-stack-desc = Impila verticalmente le velocità ↓ e ↑
settings-top-bar-net-wifi = Segnale Wi-Fi %
settings-top-bar-net-wifi-desc = Mostra percentuale segnale Wi-Fi (attiva polling D-Bus Wi-Fi)
settings-top-bar-net-auto-hide = Nascondi se inattiva
settings-top-bar-net-auto-hide-threshold = < { $kbs } KB/s
settings-top-bar-net-interface = Interfaccia
settings-top-bar-net-interface-placeholder = Filtro NIC (vuoto = aggregato fisico)
settings-top-bar-net-all-phys = Tutte fis.
settings-top-bar-net-all-phys-desc = Aggrega tutte le NIC fisiche
settings-top-bar-net-pin-nic-desc = Fissa NIC { $nic }
settings-top-bar-net-label-placeholder = Prefisso opzionale (es. NET)
settings-top-bar-battery-icon-desc = Attiva o disattiva icona batteria
settings-top-bar-battery-percent-desc = Mostra percentuale di carica
settings-top-bar-battery-power-desc = Mostra potenza di carica/scarica in watt
settings-top-bar-battery-eta = Stima
settings-top-bar-battery-eta-desc = Mostra tempo rimanente a carica/scarica
settings-top-bar-battery-hide-full = Nascondi se carica su AC
settings-top-bar-battery-hide-full-desc = Nascondi indicatore batteria quando carica e collegata alla rete
settings-top-bar-battery-stack-desc = Impila la metrica secondaria batteria
settings-top-bar-battery-label-placeholder = Prefisso opzionale (es. BAT)
settings-top-bar-sep-style = Stile separatore:
settings-top-bar-sep-pipe-desc = Mostra una sottile linea divisoria verticale
settings-top-bar-sep-dot-desc = Mostra un discreto punto centrato
settings-top-bar-sep-gap-desc = Mostra una spaziatura trasparente
settings-top-bar-global-title = Controlli globali del pannello
settings-top-bar-container-style = Stile contenitore:
settings-top-bar-container-unified = Unificato
settings-top-bar-container-unified-desc = Unica capsula condivisa dietro tutti gli elementi della barra
settings-top-bar-container-individual = Individuale
settings-top-bar-container-individual-desc = Capsula separata attorno a ciascun indicatore
settings-top-bar-container-borderless = Senza bordi
settings-top-bar-container-borderless-desc = Valori trasparenti direttamente sul pannello COSMIC
settings-top-bar-corner-radius = Raggio angoli
settings-top-bar-pill-padding = Spaziatura interna
settings-top-bar-font-scale = Scala caratteri:
settings-top-bar-font-compact = Piccolo (0.88×)
settings-top-bar-font-compact-desc = Tipografia compatta per la barra superiore
settings-top-bar-font-default = Normale (1.0×)
settings-top-bar-font-default-desc = Tipografia predefinita del pannello COSMIC
settings-top-bar-font-large = Grande (1.15×)
settings-top-bar-font-large-desc = Tipografia ingrandita ad alta leggibilità
settings-top-bar-click-behavior = Azione al clic sul pannello:
settings-top-bar-click-overview = Apri Riepilogo
settings-top-bar-click-overview-desc = Cliccando su qualsiasi indicatore si apre la dashboard Riepilogo
settings-top-bar-click-jump = Vai alla scheda
settings-top-bar-click-jump-desc = Cliccando su un indicatore si apre la scheda di telemetria dedicata
settings-top-bar-click-jump-hint = Cliccando su un indicatore si passa direttamente alla relativa scheda (CPU, GPU, Memoria, ecc.)
settings-top-bar-click-overview-hint = Cliccando su qualsiasi indicatore della barra si apre la dashboard Riepilogo unificata

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Filtra sensori o NIC…
settings-sensors-clear = Pulisci
settings-sensors-clear-search-desc = Pulisci filtro di ricerca sensori
settings-sensors-search-summary = Visualizzati { $matching } di { $total } { $total ->
    [one] sensore hwmon
   *[other] sensori hwmon
    } · { $nics } { $nics ->
    [one] NIC
   *[other] NIC
    }
settings-sensors-probes-title = Telemetria hardware e GPU
settings-sensors-rtd3-title = Protezione sospensione NVIDIA RTD3 D3cold
settings-sensors-rtd3-desc = Verifica PCI runtime_status prima delle chiamate NVML e riduce i controlli a riposo a 15 s dopo 3 campioni allo 0%.
settings-sensors-fdinfo-title = Utilizzo motori GPU DRM (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Profilazione opzionale dei motori tramite /proc/<pid>/fdinfo per lo stesso UID mentre la scheda GPU è aperta.
settings-sensors-fdinfo-desc-native = Dettaglio opzionale dei motori Intel/DRM tramite /proc/<pid>/fdinfo per lo stesso UID (attivo solo con scheda GPU aperta; Flatpak isola i PID host).
settings-sensors-flatpak-fdinfo-warning = Sandbox Flatpak rilevata: gli spazi dei nomi PID dell'host sono isolati, quindi fdinfo ispeziona solo i processi nella sandbox.
settings-sensors-nics-title = Interfacce di rete
settings-sensors-nics-empty = Nessuna interfaccia di rete rilevata.
settings-sensors-nics-detected = { $count } rilevate
settings-sensors-show-virtual-nics = Mostra NIC virtuali e container (lo, docker, veth)
settings-sensors-show-vpn-nics = Mostra tunnel VPN (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = In attesa della prima istantanea di telemetria per elencare le interfacce…
settings-sensors-nics-no-match = Nessuna interfaccia di rete corrisponde al filtro attuale.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Virtuale
settings-sensors-nic-cat-physical = Fisica
settings-sensors-nic-cat-saved = Salvata
settings-sensors-link-up = Attivo
settings-sensors-link-down = Giù
settings-sensors-link-dormant = Inattivo
settings-sensors-link-offline = Offline
settings-sensors-hidden = Nascosta
settings-sensors-visible = Visibile
settings-sensors-nic-show-desc = Mostra { $nic } nella diagnostica di rete
settings-sensors-nic-hide-desc = Nascondi { $nic } dalla diagnostica di rete
settings-sensors-hwmon-title = Sensori hardware (hwmon)
settings-sensors-hwmon-sampling = Campionamento albero sensori hwmon… I sensori appariranno a breve.
settings-sensors-hwmon-empty = Nessun canale sensore hwmon rilevato su questo host.
settings-sensors-hwmon-no-match = Nessun sensore hwmon corrisponde al filtro di ricerca attuale.
settings-sensors-channel-count = { $count } can.
settings-sensors-fault = Guasto
settings-sensors-badge-aliased = Con alias
settings-sensors-val-rpm = { $value } RPM
settings-sensors-val-volts = { $value } V
settings-sensors-val-amps = { $value } A
settings-sensors-val-watts = { $value } W
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Alias personalizzato…
settings-sensors-alias-save-desc = Salva alias personalizzato del sensore
settings-sensors-alias-clear-desc = Ripristina alias del sensore all'etichetta hardware
settings-sensors-action-alias = Alias
settings-sensors-action-alias-desc = Rinomina { $sensor }
settings-sensors-action-reset-alias = Ripristina alias
settings-sensors-action-reset-alias-desc = Cancella alias personalizzato per { $sensor }
settings-sensors-action-show = Mostra
settings-sensors-action-hide = Nascondi
settings-sensors-action-show-desc = Mostra nuovamente { $sensor } nella scheda Sensori
settings-sensors-action-hide-desc = Nascondi { $sensor } dalla scheda Sensori
settings-sensors-action-pinned = Fissato
settings-sensors-action-pin = Fissa in barra
settings-sensors-action-unpin-desc = Rimuovi { $sensor } dalla barra superiore COSMIC
settings-sensors-action-pin-desc = Fissa { $sensor } nella barra superiore COSMIC
settings-sensors-offline-title = Sensori offline salvati
settings-sensors-action-unhide = Mostra
settings-sensors-action-unhide-key-desc = Mostra nuovamente { $sensor }

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Avvisi desktop
settings-alerts-status-off = Off
settings-alerts-enable-title = Attiva notifiche di avviso desktop
settings-alerts-enable-desc = Inviate tramite il portale XDG senza privilegi aggiuntivi (org.freedesktop.portal.Notification) con ripiego su org.freedesktop.Notifications.
settings-alerts-test-prompt = Verifica invio notifiche live sul portale COSMIC:
settings-alerts-send-test = Invia avviso di prova
settings-alerts-send-test-desc = Invia subito una notifica desktop di prova
settings-alerts-cooldown = Intervallo di attesa notifiche
settings-alerts-builtin-title = Regole di soglia per metrica
settings-alerts-rule-cpu-usage = Utilizzo CPU
settings-alerts-rule-cpu-temp = Temperatura package CPU
settings-alerts-rule-gpu-usage = Utilizzo GPU
settings-alerts-rule-gpu-temp = Temperatura GPU
settings-alerts-rule-memory-usage = Utilizzo memoria
settings-alerts-rule-swap-usage = Utilizzo Swap
settings-alerts-rule-disk-usage = Utilizzo mount disco
settings-alerts-rule-battery-low = Batteria scarica (in scarica)
settings-alerts-custom-title = Soglie sensori personalizzate (NVMe / DIMM / hwmon)
settings-alerts-rule-count = { $count ->
    [one] { $count } regola
   *[other] { $count } regole
    }
settings-alerts-waiting-snapshot = In attesa dell'istantanea hwmon per rilevare sensori NVMe, DIMM e ventole…
settings-alerts-no-hwmon-detected = Nessun sensore hwmon rilevato su questo sistema.
settings-alerts-all-configured = Tutti i sensori hwmon visibili rilevati hanno già una regola di avviso personalizzata.
settings-alerts-no-custom-rules = Nessuna regola personalizzata per sensori hwmon configurata.
settings-alerts-quick-select-label = Selezione rapida sensori termici NVMe e DIMM:
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = Seleziona { $sensor } per una regola di avviso personalizzata
settings-alerts-add-sensor-rule = Aggiungi regola sensore
settings-alerts-add-sensor-rule-desc = Aggiungi regola di soglia avviso per { $sensor }
settings-alerts-remove = Rimuovi
settings-alerts-remove-desc = Rimuovi regola di avviso per { $rule }
settings-alerts-bound-warn = Avv.
settings-alerts-bound-crit = Crit.
settings-alerts-decrease-desc = Riduci soglia { $bound }
settings-alerts-increase-desc = Aumenta soglia { $bound }
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } RPM
settings-alerts-val-watts = { $value } W

### Settings: General Sub-Tab
settings-general-polling-title = Intervalli di campionamento e cache
settings-general-closed-poll = Campionamento riquadro chiuso (Barra superiore)
settings-general-open-poll = Campionamento riquadro aperto (Dashboard)
settings-general-smart-ttl = Durata cache stato SMART
settings-general-polling-hint = Intervalli più lunghi a riquadro chiuso riducono i risvegli; le letture SMART via UDisks2 avvengono solo con Panoramica o la scheda Dischi aperta.
settings-general-units-title = Unità di misura
settings-general-units-temp = Temperatura
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Usa gradi Celsius
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Usa gradi Fahrenheit
settings-general-units-size = Archiviazione e memoria
settings-general-unit-iec = IEC GiB
settings-general-unit-iec-desc = Usa prefissi binari IEC (KiB, MiB, GiB)
settings-general-unit-si = SI GB
settings-general-unit-si-desc = Usa prefissi decimali SI (kB, MB, GB)
settings-general-units-net = Velocità di rete
settings-general-unit-bytes-per-sec = B/s (MB/s)
settings-general-unit-bytes-per-sec-desc = Mostra la velocità di rete in byte al secondo
settings-general-unit-bits-per-sec = bps (Mbps)
settings-general-unit-bits-per-sec-desc = Mostra la velocità di rete in bit al secondo
settings-general-unit-compact = Compatto
settings-general-unit-compact-desc = Mostra suffissi ultracompatti per la velocità di rete
settings-general-sysmon-title = Monitor di sistema esterno
settings-general-sysmon-apply-desc = Salva il comando personalizzato del monitor di sistema
settings-general-sysmon-default-desc = Cancella la bozza per ripristinare il comando cosmic-monitor
settings-general-sysmon-active = Comando attivo: { $command }
settings-general-sysmon-draft = Attivo: { $command } (bozza non salvata — clicca su Applica)
settings-general-sysmon-hint-flatpak = Eseguito tramite flatpak-spawn --host al clic nel piè di pagina. Lascia vuoto e clicca su Applica per ripristinare cosmic-monitor.
settings-general-sysmon-hint-native = Avviato al clic nel piè di pagina (argomenti separati da spazi, senza shell). Lascia vuoto e clicca su Applica per ripristinare cosmic-monitor.
settings-general-backup-title = Backup e ripristino configurazione
settings-general-schema-badge = v1 RON
settings-general-export-config = Esporta config. completa (RON)
settings-general-export-config-desc = Serializza l'intera PulseConfig in testo RON leggibile
settings-general-copy-config-desc = Copia la configurazione RON esportata negli appunti
settings-general-reset-confirm-prompt = Ripristinare tutte le impostazioni, palette e avvisi di Pulse?
settings-general-reset-confirm = Conferma ripristino
settings-general-reset-confirm-desc = Conferma il ripristino di tutte le impostazioni di Pulse ai valori di fabbrica
settings-general-reset-cancel-desc = Annulla ripristino ai valori predefiniti
settings-general-reset-hint = Ripristina i valori di fabbrica (richiede prima conferma).
settings-general-reset-defaults = Ripristina predefiniti
settings-general-reset-defaults-desc = Attiva la conferma per ripristinare tutte le impostazioni di Pulse ai valori predefiniti

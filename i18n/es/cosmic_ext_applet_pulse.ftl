# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Desconocido
common-none = Ninguno
common-enabled = Activado
common-disabled = Desactivado
common-active = Activo
common-paused = Pausado
common-pause = Pausar
common-reset = Restablecer
common-apply = Aplicar
common-cancel = Cancelar
common-save = Guardar
common-refresh = Actualizar
common-copy = Copiar
common-default = Predeterminado
common-custom = Personalizado

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA grande
contrast-low = Bajo

### Color Palettes
palette-system-native = Nativo del sistema (acento vivo)
palette-teal-amber = Turquesa y ámbar
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Mapa térmico
palette-monochrome = Monocromo
palette-cyberpunk-neon = Neón cyberpunk

### Top-Bar Item Categories
item-category-cpu = CPU
item-category-gpu = GPU
item-category-memory = Memoria
item-category-fan-sensor = Ventilador / Sensor
item-category-storage = Almacenamiento
item-category-network = Red
item-category-battery = Batería
item-category-separator = Separador

### Top-Bar Layout Presets
preset-minimalist = Minimalista
preset-performance-pro = Rendimiento Pro
preset-thermal-watcher = Monitor térmico
preset-power-bar = Barra de energía
preset-micro-rings-only = Solo microanillos

### Flatpak Sandbox Notice
sandbox-flatpak-headline = Aislado en Flatpak — usa el Monitor del sistema o el paquete `.deb` nativo para inspeccionar todos los procesos y montajes del equipo
sandbox-open-system-monitor = Abrir Monitor del sistema
sandbox-open-system-monitor-desc = Abrir el Monitor del sistema de COSMIC en el anfitrión para inspeccionar todos los procesos y montajes

### Popover Shell, Header & Footer
popup-sampling-telemetry = Muestreando telemetría…

header-tab-overview = Resumen
header-tab-cpu = CPU
header-tab-gpu = GPU
header-tab-fans = Sensores
header-tab-storage = Discos
header-tab-memory = Memoria
header-tab-net = Red
header-tab-power = Energía
header-tab-desc-selected = Pestaña { $label }, seleccionada
header-tab-desc-switch = Cambiar a la pestaña { $label }

header-power-profile-performance = Rendimiento
header-power-profile-balanced = Equilibrado
header-power-profile-battery = Batería
header-power-profile-power-saver = Ahorro

header-pause-name = Pausar telemetría en vivo
header-pause-desc = Congelar las actualizaciones y gráficos de telemetría en el panel emergente
header-pause-tooltip = Pausar telemetría en vivo
header-pause-resume-name = Reanudar telemetría en vivo
header-pause-resume-desc = Las actualizaciones de telemetría están pausadas; activa para reanudar el sondeo en vivo
header-pause-resume-tooltip = Telemetría en pausa — clic para reanudar

header-settings-name = Ajustes
header-settings-desc = Abrir ajustes de Pulse
header-settings-desc-active = Ajustes de Pulse, seleccionado
header-settings-tooltip = Ajustes de Pulse
header-settings-tooltip-active = Ajustes (activo)

header-close-name = Cerrar Pulse
header-close-desc = Cerrar el panel emergente de Pulse
header-close-tooltip = Cerrar panel emergente

footer-customize-top-bar = Ajustar barra
footer-customize-top-bar-desc = Abrir los ajustes de Pulse para personalizar los indicadores y preajustes de la barra superior
footer-system-monitor = Monitor sist.
footer-system-monitor-desc = Abrir el Monitor del sistema de COSMIC
footer-system-monitor-custom-desc = Abrir { $cmd }
footer-back-overview-desc = Volver al panel de Resumen
footer-net-offline = Sin conexión
footer-net-strip-desc = Abrir la pestaña de detalles de red

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (indicadores ocultos)
panel-fallback-name = Monitor de hardware Pulse
panel-pill-desc-selected = Seleccionado; pulsa para cerrar el panel emergente de Pulse
panel-pill-desc-open-close = Panel emergente de Pulse abierto; pulsa para cerrar
panel-pill-desc-switch-tab = Cambiar de pestaña en el panel emergente de Pulse
panel-pill-desc-open = Abrir el panel emergente de Pulse
panel-a11y-telemetry = Telemetría de { $prefix }
panel-a11y-disabled = { $prefix } desactivado
panel-pill-cpu = CPU
panel-pill-gpu = GPU
panel-pill-memory = Memoria
panel-pill-sensor = Sensor
panel-pill-fan = Ventilador
panel-pill-storage = Almacenamiento
panel-pill-network = Red
panel-pill-battery = Batería
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Paquete de tema pegado — haz clic en Importar para aplicarlo
applet-clipboard-empty = El portapapeles está vacío o no disponible
applet-copied-hex = { $hex } copiado al portapapeles
applet-custom-theme-name = Tema personalizado de Pulse
applet-exported-theme-bundle = Paquete de tema exportado
applet-copied-theme-bundle = Paquete de tema copiado al portapapeles
applet-imported-theme-bundle = Paquete de tema importado y aplicado
applet-theme-bundle-err-too-large = El tamaño del paquete de tema ({ $bytes } bytes) supera el máximo de { $max } bytes
applet-theme-bundle-err-schema = Versión de esquema de tema { $version } no admitida (admitida: { $supported })
applet-theme-bundle-err-invalid-name = Nombre de paquete de tema no válido: { $reason }
applet-theme-bundle-err-invalid-author = Autor del paquete de tema no válido: { $reason }
applet-theme-bundle-err-invalid-contrast = Relación de contraste mínima no válida ({ $value }); se esperaba un valor finito en [1.0, 21.0]
applet-theme-bundle-err-invalid-alpha = Valor alfa no válido para «{ $field }»: { $value }; se esperaba un valor finito en [0.0, 1.0]
applet-theme-bundle-err-ron-encode = Error al codificar el paquete de tema RON: { $error }
applet-theme-bundle-err-ron-decode = Error al decodificar el paquete de tema RON: { $error }
applet-theme-bundle-err-json-encode = Error al codificar el paquete de tema JSON: { $error }
applet-theme-bundle-err-json-decode = Error al decodificar el paquete de tema JSON: { $error }
applet-sent-test-alert = Alerta de prueba enviada mediante { $backend }
applet-sysmon-invalid-chars = El comando del monitor del sistema no puede contener caracteres NUL ni saltos de línea
applet-sysmon-set = Comando del monitor del sistema establecido en { $command }
applet-exported-config = Configuración v1 RON completa exportada
applet-export-config-failed = Error al exportar la configuración: { $error }
applet-copied-config = Configuración RON completa copiada al portapapeles
applet-reset-defaults-done = Todos los ajustes de Pulse se han restablecido a los valores predeterminados

### Desktop Alerts & Notifications
alerts-backend-portal = XDG Portal (org.freedesktop.portal.Notification)
alerts-backend-fdo = Notificaciones de escritorio (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse: Uso elevado de CPU
alerts-cpu-usage-warn-body = El uso de CPU alcanzó el { $usage }% (aviso ≥ { $threshold }%)
alerts-cpu-usage-critical-title = Pulse: Uso crítico de CPU
alerts-cpu-usage-critical-body = El uso de CPU alcanzó el { $usage }% (crítico ≥ { $threshold }%)
alerts-cpu-temp-warn-title = Pulse: Temperatura elevada de CPU
alerts-cpu-temp-critical-title = Pulse: Temperatura crítica de CPU
alerts-cpu-temp-body = La temperatura del paquete de CPU es { $current } (umbral ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse: Uso elevado de GPU
alerts-gpu-usage-warn-body = El uso de GPU alcanzó el { $usage }% (aviso ≥ { $threshold }%)
alerts-gpu-usage-critical-title = Pulse: Uso crítico de GPU
alerts-gpu-usage-critical-body = El uso de GPU alcanzó el { $usage }% (crítico ≥ { $threshold }%)
alerts-gpu-temp-warn-title = Pulse: Temperatura elevada de GPU
alerts-gpu-temp-critical-title = Pulse: Temperatura crítica de GPU
alerts-gpu-temp-body = La temperatura de la GPU es { $current } (umbral ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse: Uso elevado de memoria
alerts-memory-usage-warn-body = El uso de RAM alcanzó el { $usage }% (aviso ≥ { $threshold }%)
alerts-memory-usage-critical-title = Pulse: Uso crítico de memoria
alerts-memory-usage-critical-body = El uso de RAM alcanzó el { $usage }% (crítico ≥ { $threshold }%)
alerts-swap-usage-warn-title = Pulse: Uso elevado de Swap
alerts-swap-usage-warn-body = El uso de Swap alcanzó el { $usage }% (aviso ≥ { $threshold }%)
alerts-swap-usage-critical-title = Pulse: Uso crítico de Swap
alerts-swap-usage-critical-body = El uso de Swap alcanzó el { $usage }% (crítico ≥ { $threshold }%)
alerts-disk-usage-warn-title = Pulse: Uso elevado de disco
alerts-disk-usage-warn-body = El sistema de archivos { $mount } está lleno al { $usage }% (aviso ≥ { $threshold }%)
alerts-disk-usage-critical-title = Pulse: Uso crítico de disco
alerts-disk-usage-critical-body = El sistema de archivos { $mount } está lleno al { $usage }% (crítico ≥ { $threshold }%)
alerts-battery-low-warn-title = Pulse: Batería baja
alerts-battery-low-warn-body = Batería { $battery } al { $percent }% restante (aviso ≤ { $threshold }%)
alerts-battery-low-critical-title = Pulse: Nivel crítico de batería
alerts-battery-low-critical-body = Batería { $battery } al { $percent }% restante (crítico ≤ { $threshold }%)
alerts-sensor-warn-title = Pulse: Alerta elevada de sensor — { $label }
alerts-sensor-critical-title = Pulse: Alerta crítica de sensor — { $label }
alerts-sensor-default-title = Pulse: Alerta de sensor — { $label }
alerts-sensor-body = { $label } alcanzó { $current } (umbral ≥ { $threshold })
alerts-test-title = Alerta de prueba de Pulse
alerts-test-mode-enabled = activadas
alerts-test-mode-preview = vista previa
alerts-test-body = Alertas de escritorio ({ $mode }) · { $count } regla(s) activa(s) · Espera { $cooldown } s
alerts-err-both-failed = Falló el portal ({ $portal }); fallaron las notificaciones de escritorio ({ $fdo })
alerts-err-dbus-timeout = Tiempo de espera agotado al conectar con el D-Bus de sesión
alerts-err-dbus-connect = Error de conexión al D-Bus de sesión: { $error }
alerts-err-portal-timeout = Tiempo de espera agotado en la notificación del portal
alerts-err-fdo-timeout = Tiempo de espera agotado en la notificación de escritorio

# === Overview Cards ===
overview-severity-warn = aviso
overview-severity-critical = crítico

## Overview: CPU Card
overview-cpu-title = CPU
overview-cpu-sampling-cores = Muestreando núcleos…
overview-cpu-fallback-model = Procesador
overview-cpu-avg-freq = prom. { $freq }
overview-cpu-load-avg = carga { $load }
overview-cpu-load-5m = 5m { $load }
overview-cpu-sampling = muestreando…
overview-cpu-cores-compact = { $total }n
overview-cpu-cores-online-compact = { $online }/{ $total }n
overview-cpu-a11y-name = Tarjeta de resumen de CPU
overview-cpu-a11y-utilization = { $model }, uso del { $usage }
overview-cpu-a11y-package-temp = paquete a { $temp }
overview-cpu-a11y-peak-freq = pico { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [one] { $count } núcleo
       *[other] { $count } núcleos
    }
overview-cpu-a11y-cores-online = { $online } de { $total } núcleos en línea
overview-cpu-a11y-desc = { $summary }. Abrir pestaña detallada de CPU.

## Overview: GPU Card
overview-gpu-title = GPU
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Activando…
overview-gpu-status-sleeping-d3 = Suspendida (D3)
overview-gpu-software-display = Pantalla por software
overview-gpu-wakes-on-demand = Despierta bajo demanda
overview-gpu-clock-bar-label = Reloj GT
overview-gpu-status-standby = En espera
overview-gpu-status-resuming = Reanudando…
overview-gpu-runtime-pm = Gestión PM
overview-gpu-no-supported = Sin GPU compatible
overview-gpu-none-detected = Ninguna detectada
overview-gpu-unavailable = No disponible
overview-gpu-drm-title = GPU { $vendor }
overview-gpu-drm-title-driver = GPU { $vendor } · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = iGPU { $vendor }
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = máx. { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Frecuencias
overview-gpu-footer-clock-range = Rango de reloj
overview-gpu-footer-max-clock = Reloj máx.
overview-gpu-footer-driver = Controlador
overview-gpu-a11y-name = Tarjeta de resumen de GPU
overview-gpu-a11y-name-named = Resumen de GPU: { $name }
overview-gpu-a11y-none = No se detectaron GPU compatibles. Abrir pestaña de GPU.
overview-gpu-a11y-active-nvidia = { $name } activa al { $usage }, { $temp }, { $power }, VRAM { $vram }. Abrir pestaña de GPU.
overview-gpu-a11y-active-nvidia-hybrid = { $name } activa al { $usage }, { $temp }, { $power }, VRAM { $vram }; { $companion } { $companion_status }. Abrir pestaña de GPU.
overview-gpu-a11y-state-waking-d3 = despertando de D3
overview-gpu-a11y-state-sleeping-d3 = suspendida en D3
overview-gpu-a11y-dormant = { $name } { $state }. Abrir pestaña de GPU.
overview-gpu-a11y-dormant-hybrid = { $name } { $state }; { $igpu } al { $value }. Abrir pestaña de GPU.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state }; { $igpu } al { $value }, { $detail }. Abrir pestaña de GPU.
overview-gpu-a11y-active-drm = { $name } activa al { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. Abrir pestaña de GPU.

## Overview: Memory Card
overview-memory-title = Memoria
overview-memory-zram = ZRAM
overview-memory-zswap = Zswap
overview-memory-swap = Swap
overview-memory-swapfile = Archivo swap
overview-memory-swap-partition = Part. swap
overview-memory-disk-swap = Swap en disco
overview-memory-legend-active = Usada
overview-memory-legend-cache = Caché
overview-memory-legend-free = Libre
overview-memory-status-off = Desact.
overview-memory-status-idle = Inactiva
overview-memory-status-no-swap = Sin Swap
overview-memory-status-zram-only = Solo ZRAM
overview-memory-status-high = Alto
overview-memory-status-crit = Crít.
overview-memory-a11y-name = Tarjeta de resumen de memoria
overview-memory-a11y-sampling = Muestreando telemetría de memoria. Abrir pestaña detallada de Memoria.
overview-memory-a11y-ram = RAM { $percent }, { $used_of_total } activa, { $cache } en caché, { $free } libre.
overview-memory-a11y-zram-compressed = ZRAM { $orig } ({ $compr } comprimido, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM inactiva.
overview-memory-a11y-no-swap = No hay Swap configurada.
overview-memory-a11y-zram-only = Solo ZRAM, sin Swap en disco.
overview-memory-a11y-disk-swap-idle = { $label } inactiva ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Abrir pestaña detallada de Memoria.

## Overview: Storage Card
overview-storage-title = Almacenamiento
overview-storage-flatpak-sandbox-note = Capacidad de montajes del anfitrión oculta en el entorno aislado Flatpak
overview-storage-mounts-unavailable-note = Capacidades de sistemas de archivos montados no disponibles
overview-storage-smart-ok = SMART OK
overview-storage-smart-warn = AVISO SMART
overview-storage-read-only-badge = SL
overview-storage-wear = Desgaste { $percent }%
overview-storage-fallback-drive = Unidad
overview-storage-empty = No se detectaron dispositivos de almacenamiento ni montajes
overview-storage-empty-flatpak = No se detectaron unidades UDisks2 ni de bloques
overview-storage-more-mounts =
    { $count ->
        [one] +{ $count } montaje más en la pestaña Discos
       *[other] +{ $count } montajes más en la pestaña Discos
    }
overview-storage-a11y-name = Almacenamiento
overview-storage-a11y-io = E/S agregada { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [one] { $count } sistema de archivos montado, mayor uso { $percent } en { $mount }.
       *[other] { $count } sistemas de archivos montados, mayor uso { $percent } en { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [one] { $count } unidad mediante UDisks2.
       *[other] { $count } unidades mediante UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Umbral de aviso activo.
overview-storage-a11y-critical = Alerta crítica de almacenamiento activa.
overview-storage-a11y-open-tab = Abrir pestaña de Discos.

## Overview: Fans & Thermals Card
overview-fans-title = Vent. y temp.
overview-fans-badge-crit = Crít.
overview-fans-badge-warn = Aviso
overview-fans-unit-rpm = RPM
overview-fans-passive-no-fans = Sin sensores de ventilador
overview-fans-vm-empty-title = Sin sensores térmicos ni de ventilador
overview-fans-vm-empty-sub = Sensores de hardware no disponibles
overview-fans-all-hidden = Ventiladores ocultos
overview-fans-overflow = +{ $count } más · máx. { $max_rpm } RPM
overview-fans-no-board-thermals = Sin sensores térmicos de placa
overview-fans-thermals-hidden = Sensores térmicos ocultos
overview-fans-fallback-fan = Ventilador { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = Wi-Fi
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Placa
overview-fans-thermal-battery = Batería
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Tarjeta de resumen de ventiladores y temperaturas
overview-fans-a11y-passive = Refrigeración pasiva, sin ventiladores detectados
overview-fans-a11y-all-hidden = Todos los ventiladores detectados están ocultos
overview-fans-a11y-fan-item = { $label } { $rpm } RPM
overview-fans-a11y-fan-overflow = +{ $count } más (máx. { $max_rpm } RPM)
overview-fans-a11y-fans-list = Ventiladores: { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp } aviso
overview-fans-a11y-thermal-item-critical = { $label } { $temp } crítico
overview-fans-a11y-thermals-list = Temperaturas: { $items }
overview-fans-a11y-open-tab = Abrir pestaña detallada de Ventiladores y Sensores
overview-fans-a11y-open-tab-warn = Umbral térmico de aviso superado; abrir pestaña de Ventiladores y Sensores
overview-fans-a11y-open-tab-critical = Umbral térmico crítico superado; abrir pestaña de Ventiladores y Sensores

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Red
tab-net-empty-no-interfaces-title = Sin interfaces de red
tab-net-empty-no-interfaces-subtitle = No se detectaron interfaces de red en este equipo.
tab-net-empty-filtered-title = Todas las interfaces ocultas
tab-net-empty-filtered-both = { $virtual_count } interfaces virtuales y { $vpn_count } VPN están ocultas. Usa los botones de filtro superiores para mostrarlas.
tab-net-empty-filtered-virtual =
    { $count ->
        [one] 1 interfaz virtual o de contenedor está oculta. Activa el filtro Virtual arriba para mostrarla.
       *[other] { $count } interfaces virtuales o de contenedor están ocultas. Activa el filtro Virtual arriba para mostrarlas.
    }
tab-net-empty-filtered-vpn =
    { $count ->
        [one] 1 interfaz VPN está oculta. Activa el filtro VPN arriba para mostrarla.
       *[other] { $count } interfaces VPN están ocultas. Activa el filtro VPN arriba para mostrarlas.
    }
tab-net-empty-filtered-generic = Todas las interfaces están ocultas actualmente por los filtros activos.
tab-net-link-up = Activa
tab-net-link-lower-layer-down = Sin señal
tab-net-link-dormant = Inactiva
tab-net-link-down = Caída
tab-net-link-unknown = Desconocido
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = Wi-Fi
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Puente
tab-net-kind-virtual = Virtual
tab-net-kind-loopback = Loopback
tab-net-kind-other = Otra
tab-net-summary-primary = Principal: { $name }
tab-net-summary-physical-up = { $active }/{ $total } físicas activas
tab-net-summary-no-physical = Sin interfaces físicas
tab-net-summary-phys-count = { $count } fís.
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } virt.
tab-net-filter-virtual-count = Virtual ({ $count })
tab-net-filter-virtual-hidden = Virtual ({ $count } ocultas)
tab-net-filter-virtual-a11y-empty = Alternar interfaces virtuales y de contenedor (0 detectadas)
tab-net-filter-virtual-a11y-hide =
    { $count ->
        [one] Ocultar 1 interfaz virtual o de contenedor (lo, docker, bridges, veth)
       *[other] Ocultar { $count } interfaces virtuales y de contenedor (lo, docker, bridges, veth)
    }
tab-net-filter-virtual-a11y-show =
    { $count ->
        [one] Mostrar 1 interfaz virtual o de contenedor oculta (lo, docker, bridges, veth)
       *[other] Mostrar { $count } interfaces virtuales y de contenedor ocultas (lo, docker, bridges, veth)
    }
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN ({ $count } ocultas)
tab-net-filter-vpn-a11y-empty = Alternar interfaces de túnel VPN y Tailscale (0 detectadas)
tab-net-filter-vpn-a11y-hide =
    { $count ->
        [one] Ocultar 1 interfaz de túnel VPN y Tailscale
       *[other] Ocultar { $count } interfaces de túnel VPN y Tailscale
    }
tab-net-filter-vpn-a11y-show =
    { $count ->
        [one] Mostrar 1 interfaz de túnel VPN y Tailscale oculta
       *[other] Mostrar { $count } interfaces de túnel VPN y Tailscale ocultas
    }
tab-net-sparkline-max = máx. { $ceiling }
tab-net-label-session = Sesión
tab-net-label-since-boot = Desde el inicio
tab-net-errors-and-drops = Errores / Descartes
tab-net-errors = Errores
tab-net-drops = Descartes
tab-net-errors-drops-summary = Err ↓{ $rx_err } ↑{ $tx_err } · Desc ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Desconectado
tab-net-wifi-hidden = Red oculta

### Power Tab
tab-power-desktop-empty-title = Energía de escritorio · Sin batería
tab-power-desktop-empty-online = Corriente alterna conectada. A continuación se muestran el perfil de energía y el estado gráfico del sistema.
tab-power-desktop-empty-on-battery = Alimentación externa desconectada sin batería presente. A continuación se muestran el perfil de energía y el estado gráfico del sistema.
tab-power-desktop-empty-unknown = Corriente desconocida — sin batería detectada. A continuación se muestran el perfil de energía y el estado gráfico del sistema.
tab-power-ac-online = Conectado a CA
tab-power-ac-on-battery = Con batería
tab-power-ac-unknown = CA desconocida
tab-power-battery-numbered = Batería { $index }
tab-power-battery-named = Batería · { $name }
tab-power-status-charging = Cargando
tab-power-status-discharging = Descargando
tab-power-status-full = Completa
tab-power-status-not-charging = Sin cargar
tab-power-status-unknown = Desconocido
tab-power-alert-critical = Nivel crítico de batería (≤ { $percent }%)
tab-power-alert-critical-charging = Nivel crítico de batería (≤ { $percent }%) · Cargando
tab-power-alert-low = Aviso de batería baja (≤ { $percent }%)
tab-power-alert-low-charging = Aviso de batería baja (≤ { $percent }%) · Cargando
tab-power-duration-under-min = <1m
tab-power-duration-over-99h = 99h+
tab-power-duration-hours-mins = { $hours }h { $mins }m
tab-power-duration-mins = { $mins }m
tab-power-eta-remaining = { $duration } restantes
tab-power-eta-until-full = { $duration } para carga completa
tab-power-eta-fully-charged = Carga completa
tab-power-eta-not-charging-ac = Sin cargar (en CA)
tab-power-label-voltage-current = Voltaje / Corriente
tab-power-label-stored-full = Almacenada / Máxima
tab-power-label-design-capacity = Capacidad de diseño
tab-power-label-battery-health = Salud de la batería
tab-power-label-cycle-count = Ciclos de carga
tab-power-label-charge-thresholds = Umbrales de carga
tab-power-unavailable = No disponible
tab-power-cycles-not-reported = No informado
tab-power-cycles-not-reported-zero = No informado (0)
tab-power-cycles-count =
    { $count ->
        [one] 1 ciclo
       *[other] { $count } ciclos
    }
tab-power-thresholds-start-stop = Inicio { $start }% · Fin { $stop }%
tab-power-thresholds-start-only = Inicio { $start }%
tab-power-thresholds-stop-only = Fin { $stop }%
tab-power-thresholds-unsupported = Predeterminado / No compatible
tab-power-section-system-power = Energía y gráficos del sistema
tab-power-badge-read-only = Solo lectura
tab-power-label-power-profile = Perfil de energía
tab-power-label-cpu-governor = Gobernador de CPU
tab-power-label-cpu-epp = Preferencia energética
tab-power-label-gpu-power = Consumo de GPU
tab-power-label-graphics-mode = Modo gráfico
tab-power-label-discrete-gpu = GPU dedicada
tab-power-profile-performance = Rendimiento
tab-power-profile-balanced = Equilibrado
tab-power-profile-battery = Batería
tab-power-profile-power-saver = Ahorro de energía
tab-power-gfx-integrated = Integrada
tab-power-gfx-hybrid = Híbrido
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Cómputo
tab-power-dgpu-powered-off = Apagada
tab-power-dgpu-active = Activa
tab-power-dgpu-suspended-d3cold = Suspendida (D3cold)
tab-power-dgpu-transitioning = En transición
tab-power-dgpu-none-detected = Ninguna detectada
tab-power-dgpu-nvidia-fallback = GPU NVIDIA · { $bdf }
tab-power-dgpu-vendor-fallback = GPU { $vendor } · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = Sin sensores de hardware
tab-sensors-empty-no-sensors-subtitle = No se detectaron canales legibles de ventiladores o sensores hwmon de Linux en este sistema.
tab-sensors-empty-all-hidden-title = Todos los sensores ocultos
tab-sensors-empty-all-hidden-subtitle =
    { $count ->
        [one] El único sensor hwmon detectado está oculto en tu configuración.
       *[other] Los { $count } sensores hwmon detectados están ocultos en tu configuración.
    }
tab-sensors-hidden-count =
    { $count ->
        [one] 1 sensor oculto por configuración
       *[other] { $count } sensores ocultos por configuración
    }
tab-sensors-section-fans = Ventiladores
tab-sensors-fans-count =
    { $count ->
        [one] 1 ventilador
       *[other] { $count } ventiladores
    }
tab-sensors-fan-numbered = Ventilador { $index }
tab-sensors-fan-pwm = PWM { $percent }%
tab-sensors-fan-max = máx. { $rpm }
tab-sensors-fan-target = objetivo { $rpm } RPM
tab-sensors-fan-tachometer = Tacómetro
tab-sensors-chip-sensor-count =
    { $count ->
        [one] 1 sensor
       *[other] { $count } sensores
    }
tab-sensors-badge-crit = Crít.
tab-sensors-badge-warn = Aviso
tab-sensors-badge-fault = Fallo
tab-sensors-pin = Fijar
tab-sensors-pinned = Fijado
tab-sensors-pin-a11y = Fijar { $label } en la barra superior
tab-sensors-unpin-a11y = Desfijar { $label } de la barra superior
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
tab-sensors-tag-power = Energía
tab-sensors-fault-reported = Fallo de sensor detectado
tab-sensors-bound-min = mín. { $value }
tab-sensors-bound-max = máx. { $value }
tab-sensors-bound-crit = crít. { $value }
tab-sensors-bound-range = rango { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = Los montajes del anfitrión están ocultos en el entorno aislado Flatpak; mostrando diagnósticos de unidades UDisks2.
tab-storage-empty-title = Sin dispositivos de almacenamiento
tab-storage-empty-subtitle = No se detectaron dispositivos de bloques ni sistemas de archivos montados.
tab-storage-section-smart = Diagnósticos SMART
tab-storage-smart-empty = Telemetría SMART de UDisks2 no disponible o esperando el primer escaneo
tab-storage-smart-virtual-note = El diagnóstico SMART no está disponible en discos virtuales.
tab-storage-smart-refreshing-msg = Consultando diagnósticos SMART de UDisks2…
tab-storage-refreshing = Actualizando…
tab-storage-refresh-a11y = Forzar una actualización inmediata de solo lectura de los diagnósticos SMART de UDisks2
tab-storage-smart-badge-ok = SMART OK
tab-storage-smart-badge-warn = AVISO SMART
tab-storage-smart-badge-na = SMART N/D
tab-storage-smart-warning = Aviso: { $details }
tab-storage-smart-no-counters = No se informaron contadores SMART detallados
tab-storage-drive-fallback = Unidad
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Virt
tab-storage-metric-temp = Temp.
tab-storage-metric-wear = Desgaste
tab-storage-metric-avail-spare = Reserva disp.
tab-storage-metric-data-written = Datos escritos
tab-storage-metric-power-on = Encendido
tab-storage-metric-media-errors = Errores de medio
tab-storage-metric-data-read = Datos leídos
tab-storage-metric-unsafe-off = Apagados abruptos
tab-storage-metric-power-cycles = Ciclos encendido
tab-storage-metric-bad-sectors = Sectores dañados
tab-storage-smart-cache-ttl = caché { $ttl } s
tab-storage-smart-cache-secs-ago = caché { $ttl } s · hace { $age } s
tab-storage-smart-cache-mins-ago = caché { $ttl } s · hace { $age } min
tab-storage-smart-cache-hours-ago = caché { $ttl } s · hace { $age } h
tab-storage-power-on-hours = { $hours } h
tab-storage-section-block-io = E/S de bloques
tab-storage-io-read-rate = L: { $rate }
tab-storage-io-write-rate = E: { $rate }
tab-storage-io-busy = { $percent } ocupado
tab-storage-section-mounts = Sistemas de archivos montados
tab-storage-mounts-count =
    { $count ->
        [one] 1 volumen
       *[other] { $count } volúmenes
    }
tab-storage-mounts-empty = No se informaron sistemas de archivos locales montados.
tab-storage-badge-ro = SL
tab-storage-mount-free = { $size } libres

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60s
tabs-history-range-5m = 5m
tabs-history-range-60s-desc = Mostrar historial de telemetría de 60 segundos
tabs-history-range-5m-desc = Mostrar historial de telemetría de 5 minutos submuestreado

### CPU Tab
tab-cpu-title = CPU
tab-cpu-default-model = Procesador
tab-cpu-freq-max = Máx.
tab-cpu-freq-avg = Prom.
tab-cpu-core-count =
    { $count ->
        [one] { $count } núcleo
       *[other] { $count } núcleos
    }
tab-cpu-cores-online = { $online }/{ $total } en línea
tab-cpu-history-sampling = Muestreando historial…
tab-cpu-history-60s = Historial de 60s · 0–100%
tab-cpu-history-5m-downsampled = Historial de 5m (submuestreado) · 0–100%
tab-cpu-history-5m-warming-up = Historial de 5m (iniciando) · 0–100%
tab-cpu-breakdown-user = Usuario
tab-cpu-breakdown-sys = Sistema
tab-cpu-breakdown-iowait = Espera E/S
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Robo
tab-cpu-section-scheduler = Sistema y planificador
tab-cpu-label-governor = Gobernador
tab-cpu-label-scaling-driver = Controlador de frecuencia
tab-cpu-label-epp = Pref. rendimiento/energía
tab-cpu-label-load-avg = Carga media (1m / 5m / 15m)
tab-cpu-label-scheduler-entities = Entidades del planificador
tab-cpu-scheduler-entities-value = { $runnable } ejecutables / { $total } totales
tab-cpu-label-tasks = Tareas (Ejecución / Bloqueadas)
tab-cpu-tasks-value = { $running } en ejecución / { $blocked } bloqueadas
tab-cpu-label-context-switches = Cambios de contexto
tab-cpu-label-interrupts = Interrupciones
tab-cpu-section-per-core = Uso por núcleo
tab-cpu-sampling-per-core = Muestreando telemetría por núcleo…
tab-cpu-core-offline = desconectado
tab-cpu-core-temps-title = Temperaturas de núcleo / pastilla
tab-cpu-core-temps-peak = Temperaturas de núcleo / pastilla · pico { $peak }
tab-cpu-core-temps-unavailable = Sensores térmicos por núcleo no disponibles (--)
tab-cpu-core-temps-unavailable-pkg = Sensores térmicos por núcleo no disponibles · Paquete { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [one] { $cores } · { $count } sensor
       *[other] { $cores } · { $count } sensores
    }
tab-cpu-per-core-summary-pkg = { $cores } · Paq. { $temp }
tab-cpu-section-top-processes = Procesos con más uso de CPU
tab-cpu-sampling-processes = Muestreando procesos activos del equipo…
tab-cpu-top-count = Top { $count }
tab-cpu-col-process = Proceso
tab-cpu-col-pid-threads-state = PID · Hilos · Estado
tab-cpu-col-cpu = CPU
tab-cpu-process-unknown = <desconocido>
tab-cpu-process-meta = PID { $pid } · { $threads }h · { $state }
tab-cpu-flatpak-process-detail = La lista de procesos del anfitrión está aislada dentro de Flatpak.

### GPU Tab
tab-gpu-empty-title = Sin GPU detectadas
tab-gpu-empty-subtitle = No se detectaron adaptadores gráficos NVIDIA NVML ni DRM de Linux en este sistema.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Activando
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = activa
tab-gpu-state-sleeping-d3 = suspendida en D3
tab-gpu-state-waking-d3 = despertando de D3
tab-gpu-selector-selected-desc = { $name } ({ $state }), seleccionada
tab-gpu-selector-select-desc = Seleccionar { $name } ({ $state })
tab-gpu-hero-core = Núcleo
tab-gpu-hero-busy = Uso
tab-gpu-hero-clock = Reloj
tab-gpu-hero-state = Estado
tab-gpu-mem-util-inline = Mem. { $percent }
tab-gpu-badge-throttled = Limitada
tab-gpu-subtitle-driver = Controlador { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Usada
tab-gpu-vram-free = Libre
tab-gpu-vram-total = Total
tab-gpu-label-memory-controller = Controlador de memoria
tab-gpu-label-gtt-memory = Memoria GTT
tab-gpu-section-power-cooling = Energía y refrigeración
tab-gpu-power-pending-after-wake = Consumo pendiente o filtrado tras despertar.
tab-gpu-label-power-draw = Consumo
tab-gpu-label-power-limit = Límite de potencia
tab-gpu-label-die-temp = Temperatura del núcleo
tab-gpu-label-hotspot-temp = Temperatura punto caliente
tab-gpu-label-memory-temp = Temperatura memoria
tab-gpu-label-fan-speed = Velocidad del ventilador
tab-gpu-section-clocks-pcie-media = Relojes, PCIe y multimedia
tab-gpu-label-graphics-clock = Reloj de gráficos
tab-gpu-label-memory-clock = Reloj de memoria
tab-gpu-label-sm-clock = Reloj SM
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Codificador (NVENC)
tab-gpu-label-decoder-nvdec = Decodificador (NVDEC)
tab-gpu-section-clocks-device = Relojes y dispositivo
tab-gpu-label-actual-clock = Reloj real
tab-gpu-label-current-clock = Reloj actual
tab-gpu-label-min-max-clock = Reloj mín. / máx.
tab-gpu-label-min-clock = Reloj mínimo
tab-gpu-label-max-clock = Reloj máximo
tab-gpu-gt0-render = GT0 (Renderizado)
tab-gpu-gt1-media = GT1 (Multimedia)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Temperatura
tab-gpu-label-vendor = Fabricante
tab-gpu-label-driver = Controlador
tab-gpu-label-drm-card = Tarjeta DRM
tab-gpu-label-pci-address = Dirección PCI
tab-gpu-label-gpu = GPU
tab-gpu-label-vram-capacity = Capacidad VRAM
tab-gpu-label-rtd3-guard = Protección RTD3
tab-gpu-label-runtime-pm = Gestión PM
tab-gpu-pm-transitioning = En transición
tab-gpu-pm-suspended-d3 = Suspendida (D3)
tab-gpu-status-waking = Activando…
tab-gpu-status-sleeping-d3 = Suspendida (D3)
tab-gpu-status-standby = En espera
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = La GPU está en transición entre D0 y D3; no se realizan consultas NVML hasta que el estado de energía se estabilice para ahorrar batería y evitar bloqueos al despertar.
tab-gpu-nvidia-d3-note = No se realiza ninguna consulta NVML mientras esta GPU permanece suspendida en D3cold, preservando la autonomía sin despertar la GPU dedicada.
tab-gpu-drm-waking-note = La GPU está cambiando de estado de energía; las consultas de frecuencia DRM y sysfs hwmon se pausan hasta que el dispositivo se estabilice.
tab-gpu-drm-d3-note = No se leen frecuencias DRM ni sysfs hwmon mientras está suspendida en D3cold para ahorrar batería sin despertar la GPU.
tab-gpu-section-fdinfo = Uso de motores (fdinfo)
tab-gpu-fdinfo-on = fdinfo: Sí
tab-gpu-fdinfo-off = fdinfo: No
tab-gpu-fdinfo-disable-desc = Desactivar perfilado opcional de motores GPU en /proc/<pid>/fdinfo del mismo UID
tab-gpu-fdinfo-enable-desc = Activar perfilado opcional de motores GPU en /proc/<pid>/fdinfo del mismo UID mientras la pestaña GPU esté abierta
tab-gpu-fdinfo-disabled-note = Desactivado de forma opcional. Al activar fdinfo se escanea /proc/<pid>/fdinfo del mismo UID SOLO mientras la pestaña GPU está abierta para mostrar el uso por motor (Renderizado, Video, Cómputo, Copia).
tab-gpu-fdinfo-idle = Inactiva / sin clientes DRM activos
tab-gpu-flatpak-fdinfo-detail = La inspección fdinfo de GPU entre procesos está aislada dentro de Flatpak.
tab-gpu-throttle-hw-thermal = Térmico HW
tab-gpu-throttle-power-brake = Freno de energía
tab-gpu-throttle-hw-slowdown = Reducción HW
tab-gpu-throttle-sw-thermal = Térmico SW
tab-gpu-throttle-power-cap = Límite de energía
tab-gpu-throttle-sync-boost = Sync Boost
tab-gpu-throttle-app-clocks = Relojes de app
tab-gpu-throttle-display-clock = Reloj de pantalla
tab-gpu-throttle-flags = Indicadores 0x{ $hex }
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
tab-gpu-engine-render = Renderizado
tab-gpu-engine-graphics = Gráficos
tab-gpu-engine-compute = Cómputo
tab-gpu-engine-video = Video
tab-gpu-engine-video-enhance = Mejora de video
tab-gpu-engine-copy = Copia
tab-gpu-engine-dma-copy = Copia DMA
tab-gpu-engine-encode = Codificación
tab-gpu-engine-decode = Decodificación
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Video (VCN)
tab-gpu-engine-video-uvd = Video (UVD)
tab-gpu-engine-encode-vce = Codificación (VCE)
tab-gpu-engine-generic = Motor

### Memory Tab
tab-memory-title = Memoria
tab-memory-status-high = Alto
tab-memory-status-critical = Crítico
tab-memory-status-idle = Inactiva
tab-memory-legend-used = Usada
tab-memory-legend-cache = Caché
tab-memory-legend-free = Libre
tab-memory-label-active = Activa
tab-memory-label-inactive = Inactiva
tab-memory-label-cached = En caché
tab-memory-label-buffers = Búferes
tab-memory-label-available = Disponible
tab-memory-label-usable-total = Utilizable / Total
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Compartida
tab-memory-label-dirty = Pendiente
tab-memory-slab-with-recl = { $total } ({ $recl } recl.)
tab-memory-slab-recl-only = { $recl } recl.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } escr.)
tab-memory-section-history = Historial de RAM
tab-memory-history-peak = Pico { $percent }
tab-memory-sampling-history = Muestreando historial de RAM…
tab-memory-section-zram = Compresión ZRAM
tab-memory-zram-device-count =
    { $count ->
        [one] { $count } dispositivo
       *[other] { $count } dispositivos
    }
tab-memory-zram-disksize = Tamaño de disco
tab-memory-zram-priority = Prioridad
tab-memory-zram-uncompressed = Sin comprimir
tab-memory-zram-compressed = Comprimido
tab-memory-zram-allocator = Asignador
tab-memory-zram-ram-saved = RAM ahorrada
tab-memory-zram-not-configured = ZRAM: No configurada
tab-memory-section-swap-and-zram = Swap y ZRAM
tab-memory-section-disk-swap = Swap en disco
tab-memory-swap-total = Swap total
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Disco
tab-memory-swap-not-configured = No configurada
tab-memory-swap-zram-only = Solo ZRAM
tab-memory-swap-empty-none = No hay dispositivos de Swap en disco ni ZRAM configurados en este equipo.
tab-memory-swap-empty-disk = No hay archivo swap ni partición swap configurados en disco.
tab-memory-swap-priority-value = pri { $priority }
tab-memory-system-swap = Swap del sistema
tab-memory-swap-kind-file = Archivo
tab-memory-swap-kind-partition = Partición
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Swap
tab-memory-section-top-processes = Procesos con más uso de memoria
tab-memory-processes-col-rss-ram = RSS / RAM
tab-memory-sampling-processes = Muestreando memoria de procesos…
tab-memory-process-unknown = [desconocido]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = La lista de memoria de procesos del anfitrión está aislada dentro de Flatpak.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Barra
settings-tab-colors = Colores
settings-tab-sensors = Sensores
settings-tab-alerts = Alertas
settings-tab-general = General
settings-tab-top-bar-desc = Personalizar los indicadores de la barra superior, preajustes y acción al hacer clic
settings-tab-colors-desc = Personalizar paletas de colores, colores RGBA por módulo y contraste WCAG
settings-tab-sensors-desc = Configurar alias de sensores hwmon, sensores ocultos, interfaces de red y sondas GPU
settings-tab-alerts-desc = Configurar alertas por umbral y notificaciones de escritorio
settings-tab-general-desc = Configurar intervalos de sondeo, unidades, comando del monitor del sistema y respaldo
settings-tab-selected-desc = Sección de ajustes { $section }, seleccionada
settings-seconds-short = { $value } s

### Color & Hex Studio Widget
color-studio-default-theme-name = Tema personalizado de Pulse
color-studio-element-icon = Icono
color-studio-element-primary-text = Texto principal
color-studio-element-secondary-text = Texto secundario
color-studio-element-graph-stroke = Trazo de gráfico / anillo
color-studio-element-graph-fill = Relleno de gráfico y opacidad
color-studio-element-pill-bg = Fondo del indicador
color-studio-element-pill-border = Borde del indicador
color-studio-element-warn = Umbral de aviso
color-studio-element-critical = Umbral crítico
color-studio-element-short-icon = Icono
color-studio-element-short-primary-text = Texto princ.
color-studio-element-short-secondary-text = Texto sec.
color-studio-element-short-graph-stroke = Trazo gráf.
color-studio-element-short-graph-fill = Relleno gráf.
color-studio-element-short-pill-bg = Fondo ind.
color-studio-element-short-pill-border = Borde ind.
color-studio-element-short-warn = Aviso
color-studio-element-short-critical = Crítico
color-studio-target-global = Global · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = CPU
color-studio-module-gpu = GPU
color-studio-module-memory = Memoria
color-studio-module-thermal = Térmico
color-studio-module-fan = Ventilador
color-studio-module-storage = Almacenamiento
color-studio-module-network = Red
color-studio-module-battery = Batería
color-studio-stop-normal = Normal
color-studio-stop-warn = Aviso
color-studio-stop-critical = Crítico
color-studio-stop-sub = Parada { $stop } · { $hex }
color-studio-stop-name = Parada de umbral { $stop }
color-studio-stop-desc = Seleccionar color de parada { $stop } para edición HSVA y HEX
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Contraste inferior a { $ratio }:1 en el panel activo de COSMIC
color-studio-fix-contrast = Corregir contraste
color-studio-fix-contrast-desc = Ajustar luminosidad u opacidad para alcanzar la relación de contraste WCAG objetivo
color-studio-fill-opacity-sub = Opacidad de relleno { $percent }% (hereda el tono del trazo)
color-studio-area-fill-opacity = Opacidad del relleno de área
color-studio-graph-fill-opacity-a11y = Opacidad del relleno del gráfico
color-studio-graph-fill-opacity-desc = Ajustar el porcentaje de opacidad del relleno del minigráfico
color-studio-hex-placeholder = #RRGGBB o #RRGGBBAA
color-studio-hex-hint = Introduce #RGB, #RGBA, #RRGGBB o #RRGGBBAA
color-studio-hex-err-empty = La cadena de color HEX está vacía
color-studio-hex-err-prefix = El color HEX contiene espacios inesperados o un prefijo '#' duplicado
color-studio-hex-err-length = Longitud de color HEX no válida ({ $actual }); se esperaban 3, 4, 6 u 8 dígitos hexadecimales
color-studio-hex-err-digit = Dígito hexadecimal no válido «{ $ch }» en el índice { $index }
color-studio-hex-apply-desc = Aplicar color HEX escrito
color-studio-hex-copy-desc = Copiar color HEX activo al portapapeles
color-studio-paste = Pegar
color-studio-hex-paste-desc = Pegar color HEX desde el portapapeles
color-studio-channel-hue = Tono
color-studio-channel-hue-desc = Ángulo de tono en grados
color-studio-channel-saturation = Saturación
color-studio-channel-saturation-desc = Porcentaje de saturación del color
color-studio-channel-value = Brillo
color-studio-channel-value-desc = Porcentaje de luminosidad del color
color-studio-channel-alpha = Alfa
color-studio-channel-alpha-desc = Opacidad alfa del color de 0 a 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Modo de color
color-studio-mode-solid = Sólido
color-studio-mode-solid-desc = Editar un único color RGBA sólido
color-studio-mode-threshold = Umbral
color-studio-mode-threshold-desc = Editar paradas de color dinámicas Normal / Aviso / Crítico
color-studio-transition = Transición
color-studio-transition-step = Escalonada
color-studio-transition-step-desc = Cambiar directamente en los umbrales de aviso y crítico
color-studio-transition-smooth = Degradado suave
color-studio-transition-smooth-desc = Interpolar suavemente entre las paradas Normal, Aviso y Crítico
color-studio-curated-swatches = Muestras seleccionadas
color-studio-recent-colors = Colores personalizados recientes
color-studio-recent-empty = Los colores HEX o muestras aplicados aparecen aquí (máx. 8)
color-studio-recent-swatch-name = Reciente { $index } ({ $hex })
color-studio-swatch-apply-desc = Aplicar muestra { $name } ({ $hex })
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = Cian COSMIC
color-studio-swatch-teal = Turquesa
color-studio-swatch-sapphire = Zafiro
color-studio-swatch-indigo = Índigo
color-studio-swatch-amethyst = Amatista
color-studio-swatch-rose = Rosa
color-studio-swatch-coral = Coral
color-studio-swatch-amber = Ámbar
color-studio-swatch-emerald = Esmeralda
color-studio-swatch-mint = Menta
color-studio-swatch-sky = Cielo
color-studio-swatch-lavender = Lavanda
color-studio-swatch-crimson = Carmesí
color-studio-swatch-gold = Oro
color-studio-swatch-lime = Lima
color-studio-swatch-cobalt = Cobalto
color-studio-swatch-slate = Pizarra
color-studio-swatch-graphite = Grafito
color-studio-swatch-charcoal = Carbón
color-studio-swatch-ink = Tinta
color-studio-swatch-frost = Escarcha
color-studio-swatch-cloud = Nube
color-studio-swatch-glass-dark = Cristal oscuro
color-studio-swatch-glass-light = Cristal claro

### Settings: Colors Sub-Tab
settings-colors-palette-title = Paleta de colores
settings-colors-live-dark-sync = Sinc. oscura viva
settings-colors-live-light-sync = Sinc. clara viva
settings-colors-palette-apply-desc = Aplicar paleta de colores { $palette }
settings-colors-contrast-title = Legibilidad y guardia de contraste
settings-colors-contrast-auto-adjust = Autoajustar para legibilidad clara/oscura
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Contraste mín. { $ratio }:1
settings-colors-min-contrast-preset-desc = Establecer objetivo mínimo de contraste WCAG en { $ratio }:1
settings-colors-min-contrast-slider-name = Relación de contraste WCAG mínima
settings-colors-min-contrast-slider-desc = Ajustar la relación de contraste mínima objetivo de 1.0 a 10.0
settings-colors-overrides-active = Ajustes globales o por módulo activos
settings-colors-overrides-clean = Todos los módulos usan los valores de la paleta
settings-colors-reset-all = Restablecer todo a la paleta
settings-colors-reset-all-desc = Borrar todos los ajustes de color globales y por módulo
settings-colors-global-overrides-title = Ajustes globales
settings-colors-custom-count = { $count } pers.
settings-colors-module-overrides-title = Ajustes por módulo
settings-colors-modules-count =
    { $count ->
        [one] { $count } módulo
       *[other] { $count } módulos
    }
settings-colors-module-overrides-name = Ajustes de color de { $module }
settings-colors-module-overrides-desc = Expandir o contraer ajustes de color por elemento de { $module }
settings-colors-select-target-desc = Seleccionar { $target } para editar en el Estudio de color
settings-colors-graph-fill-opacity = Opacidad del relleno del gráfico
settings-colors-reset-global = Restablecer globales
settings-colors-reset-global-desc = Borrar todos los ajustes globales de elementos
settings-colors-reset-module = Restablecer a paleta
settings-colors-reset-module-desc = Borrar los ajustes de color del módulo { $module }
settings-colors-apply-all = Aplicar { $element } a todos
settings-colors-apply-all-desc = Aplicar el color del elemento activo globalmente a los 8 módulos
settings-colors-theme-share-title = Compartir tema (RON / JSON)
settings-colors-theme-name-placeholder = Nombre del tema
settings-colors-bundle-format-desc = Seleccionar formato de paquete de tema { $format }
settings-colors-bundle-export = Exportar
settings-colors-bundle-export-desc = Generar paquete de tema compartible en RON o JSON
settings-colors-bundle-copy-desc = Copiar texto del paquete de tema al portapapeles
settings-colors-bundle-paste-desc = Pegar paquete de tema desde el portapapeles
settings-colors-bundle-import = Importar
settings-colors-bundle-import-desc = Validar y aplicar el paquete de tema pegado
settings-colors-bundle-payload-placeholder = Pegar paquete de tema RON o JSON…
settings-colors-bundle-hint = Exportar genera paquetes RON portables o JSON compactos

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = fallo
settings-top-bar-val-rpm = { $value } RPM
settings-top-bar-val-volts = { $value } V
settings-top-bar-val-amps = { $value } A
settings-top-bar-val-watts = { $value } W
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = { $enabled }/{ $total } act.
settings-top-bar-preview-title = Vista previa en vivo de la barra
settings-top-bar-preview-hint = Vista previa en vivo con tu tema activo del panel de COSMIC (se desplaza si es ancha)
settings-top-bar-budget-title = Espacio del panel
settings-top-bar-budget-fits = { $used } / { $budget } px · Cabe
settings-top-bar-budget-shed = { $requested } / { $budget } px · { $count } oculto(s) por espacio
settings-top-bar-budget-icon-fallback = Modo solo icono
settings-top-bar-budget-fallback-notice = El espacio disponible ({ $budget } px) es menor que el primer indicador — Pulse muestra un botón de icono compacto.
settings-top-bar-budget-compact-tip = Espacio del panel lleno — sube los módulos prioritarios, usa fuente pequeña o quita métricas extra.
settings-top-bar-presets-title = Preajustes de diseño rápidos
settings-top-bar-preset-apply-desc = Aplicar preajuste de barra superior { $preset }
settings-top-bar-modules-title = Módulos ordenados de la barra
settings-top-bar-priority-hint = El orden define la prioridad: los primeros elementos conservan espacio cuando el panel se estrecha.
settings-top-bar-hidden-no-space = Oculto — sin espacio
settings-top-bar-items-count =
    { $count ->
        [one] { $count } elemento
       *[other] { $count } elementos
    }
settings-top-bar-close-module-picker = − Cerrar selector de módulos
settings-top-bar-add-module = + Añadir módulo
settings-top-bar-add-module-desc = Mostrar u ocultar selector para añadir un módulo de telemetría a la barra
settings-top-bar-close-sensor-picker = − Cerrar selector de sensores
settings-top-bar-add-sensor = + Sensor hwmon personalizado
settings-top-bar-add-sensor-desc = Mostrar u ocultar selector de sensores hwmon en vivo para fijar un indicador propio
settings-top-bar-add-separator = Añadir separador:
settings-top-bar-sep-pipe = | Barra
settings-top-bar-sep-dot = · Punto
settings-top-bar-sep-gap = Espacio
settings-top-bar-sep-pipe-append-desc = Añadir un separador de barra vertical
settings-top-bar-sep-dot-append-desc = Añadir un separador de punto centrado
settings-top-bar-sep-gap-append-desc = Añadir un separador de espacio transparente
settings-top-bar-modules-empty = No hay módulos ni separadores configurados. Elige un preajuste o pulsa «+ Añadir módulo» arriba.
settings-top-bar-pick-module-hint = Haz clic en un módulo o separador para añadirlo:
settings-top-bar-pick-cpu = + CPU
settings-top-bar-pick-cpu-desc = Añadir indicador de telemetría de CPU
settings-top-bar-pick-gpu = + GPU
settings-top-bar-pick-gpu-desc = Añadir indicador de telemetría de GPU
settings-top-bar-pick-memory = + Memoria
settings-top-bar-pick-memory-desc = Añadir indicador de telemetría de Memoria
settings-top-bar-pick-fan = + Ventilador
settings-top-bar-pick-fan-desc = Añadir indicador de Ventilador / Sensor
settings-top-bar-pick-storage = + Almacenamiento
settings-top-bar-pick-storage-desc = Añadir indicador de E/S de Almacenamiento
settings-top-bar-pick-network = + Red
settings-top-bar-pick-network-desc = Añadir indicador de tráfico de Red
settings-top-bar-pick-battery = + Batería
settings-top-bar-pick-battery-desc = Añadir indicador de Batería / Energía
settings-top-bar-pick-pipe = + | Barra
settings-top-bar-pick-pipe-desc = Añadir separador de barra vertical
settings-top-bar-pick-dot = + · Punto
settings-top-bar-pick-dot-desc = Añadir separador de punto centrado
settings-top-bar-pick-gap = + Espacio
settings-top-bar-pick-gap-desc = Añadir espacio separador transparente
settings-top-bar-sensor-picker-title = Sensores hwmon disponibles
settings-top-bar-sensor-picker-sampling = Muestreando chips hwmon… los sensores de bus lento (NVMe, SPD5118 DDR5, ventiladores) aparecerán en breve.
settings-common-not-detected = No detectado
settings-top-bar-sensor-picker-empty = No se detectaron sensores hwmon en este sistema.
settings-top-bar-sensor-picker-hint = Elige cualquier canal hwmon detectado para añadirlo como indicador personalizado:
settings-top-bar-sensor-pinned = Fijado
settings-top-bar-sensor-add = + Añadir
settings-top-bar-sensor-pin-desc = Fijar { $sensor } en la barra superior
settings-top-bar-move-up-desc = Mover elemento a la izquierda / arriba en la barra superior
settings-top-bar-move-down-desc = Mover elemento a la derecha / abajo en la barra superior
settings-top-bar-item-done = Listo
settings-top-bar-item-edit = Editar
settings-top-bar-item-edit-desc = Expandir o contraer opciones detalladas del elemento
settings-top-bar-item-remove-desc = Quitar este elemento de la barra superior
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Paq°
settings-top-bar-sub-max-temp = Máx°
settings-top-bar-sub-ghz = GHz
settings-top-bar-sub-load = Carga
settings-top-bar-sub-icon-only = Solo icono
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = W
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:Ocultar
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Visual
settings-top-bar-sub-avail = Disp.
settings-top-bar-sub-fastest-fan-pwm = Vent. más rápido · PWM %
settings-top-bar-sub-fastest-fan-rpm = RPM del vent. más rápido
settings-top-bar-sub-all-fans = Todos los vent.
settings-top-bar-sub-two-line = 2 líneas
settings-top-bar-sub-hide-below = { $parts } · Ocultar <{ $kbs }K
settings-top-bar-sub-hide-below-only = Ocultar <{ $kbs }K
settings-top-bar-sub-auto-hide-ac = Autoocultar CA
settings-top-bar-sep-pipe-sub = Barra vertical (|)
settings-top-bar-sep-dot-sub = Punto centrado (·)
settings-top-bar-sep-gap-sub = Espacio transparente
settings-top-bar-title-sensor-named = Sensor · { $label }
settings-top-bar-title-fan-max = Ventilador · RPM máx.
settings-top-bar-title-fan-all = Ventilador · Todos
settings-top-bar-title-sep-pipe = Separador · Barra
settings-top-bar-title-sep-dot = Separador · Punto
settings-top-bar-title-sep-gap = Separador · Espacio
settings-top-bar-visual-area = Área
settings-top-bar-visual-line = Línea
settings-top-bar-visual-ring = Anillo
settings-top-bar-visual-bar = Barra
settings-top-bar-visual-cores = Núcleos
settings-top-bar-visual-style = Estilo visual integrado:
settings-top-bar-visual-set-desc = Establecer gráfico integrado en { $style }
settings-top-bar-decimals = Decimales:
settings-top-bar-decimals-desc =
    { $count ->
        [one] Mostrar { $count } decimal
       *[other] Mostrar { $count } decimales
    }
settings-top-bar-field-label = Etiqueta
settings-top-bar-field-prefix = { $label }:
settings-top-bar-clear = Limpiar
settings-top-bar-clear-field-desc = Limpiar { $label }
settings-top-bar-toggle-icon = Icono
settings-top-bar-toggle-usage = Uso %
settings-top-bar-toggle-percent = Porcentaje %
settings-top-bar-toggle-power = Potencia W
settings-top-bar-toggle-two-line = 2 líneas
settings-top-bar-toggle-two-line-stack = Pila de 2 líneas
settings-top-bar-quick-combos = Combinaciones rápidas:
settings-top-bar-cpu-usage-only = Solo uso
settings-top-bar-cpu-usage-only-desc = Mostrar uso de CPU en % sin temperatura ni gráfico
settings-top-bar-cpu-usage-temp = Uso + °C
settings-top-bar-cpu-usage-temp-desc = Mostrar uso de CPU en % y temperatura del paquete
settings-top-bar-cpu-ghz-spark = GHz + Gráfico
settings-top-bar-cpu-ghz-spark-desc = Mostrar uso de CPU en %, frecuencia en GHz y minigráfico de área
settings-top-bar-cpu-icon-desc = Alternar icono de CPU
settings-top-bar-cpu-usage-desc = Alternar uso de CPU en %
settings-top-bar-cpu-clock = Reloj GHz
settings-top-bar-cpu-clock-desc = Alternar frecuencia de reloj de CPU
settings-top-bar-cpu-load = Carga media
settings-top-bar-cpu-load-desc = Alternar carga del núcleo de 1 min
settings-top-bar-cpu-stack-desc = Apilar lecturas secundarias de CPU en 2 líneas
settings-top-bar-cpu-temp-source = Origen de temperatura:
settings-top-bar-cpu-temp-off = Temp.: No
settings-top-bar-cpu-temp-off-desc = Ocultar temperatura de CPU
settings-top-bar-cpu-temp-pkg = Paquete
settings-top-bar-cpu-temp-pkg-desc = Mostrar temperatura del paquete de CPU (FD rápido)
settings-top-bar-cpu-temp-max = Núcleo máx.
settings-top-bar-cpu-temp-max-desc = Mostrar temperatura del núcleo más caliente
settings-top-bar-cpu-label-placeholder = Prefijo opcional (p. ej. CPU)
settings-top-bar-gpu-icon-desc = Alternar icono de GPU
settings-top-bar-gpu-usage-desc = Alternar uso de GPU en %
settings-top-bar-gpu-temp = Temp.
settings-top-bar-gpu-temp-desc = Alternar temperatura de GPU
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = Alternar uso de VRAM
settings-top-bar-gpu-power-desc = Alternar consumo de GPU en vatios
settings-top-bar-gpu-clock = Reloj
settings-top-bar-gpu-clock-desc = Alternar reloj de gráficos de GPU
settings-top-bar-gpu-stack-desc = Apilar lecturas secundarias de GPU
settings-top-bar-gpu-selector = Selector de GPU:
settings-top-bar-gpu-auto = Auto
settings-top-bar-gpu-auto-desc = Preferir dGPU activa y usar iGPU como respaldo
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Fijar GPU dedicada
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Fijar GPU integrada
settings-top-bar-gpu-both = Ambas
settings-top-bar-gpu-both-desc = Mostrar tanto dGPU como iGPU
settings-top-bar-gpu-d3-label = Comportamiento en suspensión D3cold:
settings-top-bar-gpu-d3-zzz = Zzz atenuado
settings-top-bar-gpu-d3-zzz-desc = Mostrar Zzz atenuado mientras la dGPU duerme en D3cold
settings-top-bar-gpu-d3-hide = Ocultar indicador
settings-top-bar-gpu-d3-hide-desc = Ocultar indicador de GPU mientras la dGPU duerme en D3cold
settings-top-bar-gpu-d3-igpu = Mostrar iGPU
settings-top-bar-gpu-d3-igpu-desc = Mostrar telemetría de iGPU mientras la dGPU duerme en D3cold
settings-top-bar-gpu-label-placeholder = Prefijo opcional (p. ej. GPU)
settings-top-bar-mem-format = Formato de RAM:
settings-top-bar-mem-percent-desc = Mostrar porcentaje de RAM usada
settings-top-bar-mem-used = Usada
settings-top-bar-mem-used-desc = Mostrar cantidad de RAM usada
settings-top-bar-mem-used-total = Usada/Total
settings-top-bar-mem-used-total-desc = Mostrar RAM usada/total
settings-top-bar-mem-available = Disponible
settings-top-bar-mem-available-desc = Mostrar RAM disponible
settings-top-bar-mem-text-off = Sin texto
settings-top-bar-mem-text-off-desc = Mostrar solo icono o gráfico sin texto de RAM
settings-top-bar-mem-icon-desc = Alternar icono de memoria
settings-top-bar-mem-swap = Swap
settings-top-bar-mem-swap-desc = Mostrar uso activo de Swap
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = Mostrar relación de compresión ZRAM
settings-top-bar-mem-stack-desc = Apilar métricas secundarias de memoria
settings-top-bar-mem-label-placeholder = Prefijo opcional (p. ej. RAM)
settings-top-bar-fan-target = Origen del sensor:
settings-top-bar-fan-fastest = Vent. más rápido
settings-top-bar-fan-fastest-desc = Mostrar RPM del tacómetro del ventilador más rápido detectado
settings-top-bar-fan-all = Todos los vent.
settings-top-bar-fan-all-desc = Mostrar todos los tacómetros de ventiladores detectados
settings-top-bar-fan-pick-sensor = Elegir sensor
settings-top-bar-fan-pick-sensor-desc = Abrir selector hwmon para añadir un indicador de sensor específico
settings-top-bar-fan-bound-key = Clave vinculada: { $key } ({ $label })
settings-top-bar-fan-icon-desc = Alternar icono de ventilador/sensor
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = Mostrar porcentaje de ciclo PWM
settings-top-bar-fan-hide-zero = Ocultar 0 RPM
settings-top-bar-fan-hide-zero-desc = Ocultar indicador cuando el ventilador marca 0 RPM
settings-top-bar-fan-stack-desc = Apilar lectura secundaria
settings-top-bar-fan-label-placeholder = Etiqueta personalizada (p. ej. DIMM)
settings-top-bar-storage-icon-desc = Alternar icono de almacenamiento
settings-top-bar-storage-read = Lectura
settings-top-bar-storage-read-desc = Mostrar velocidad de lectura en disco
settings-top-bar-storage-write = Escritura
settings-top-bar-storage-write-desc = Mostrar velocidad de escritura en disco
settings-top-bar-storage-mount-pct = Montaje %
settings-top-bar-storage-mount-pct-desc = Mostrar porcentaje de capacidad del sistema de archivos
settings-top-bar-storage-stack = Pila L/E en 2 líneas
settings-top-bar-storage-stack-desc = Apilar velocidades de lectura y escritura verticalmente
settings-top-bar-storage-mount = Montaje
settings-top-bar-storage-mount-placeholder = Ruta de montaje (p. ej. / o /home)
settings-top-bar-storage-device = Dispositivo
settings-top-bar-storage-device-placeholder = Filtro de disco (vacío = todos físicos)
settings-top-bar-storage-all-disks = Todos los discos
settings-top-bar-storage-all-disks-desc = Agregar todos los discos físicos
settings-top-bar-storage-filter-disk-desc = Filtrar indicador de almacenamiento a { $disk }
settings-top-bar-storage-label-placeholder = Prefijo opcional (p. ej. SSD)
settings-top-bar-net-layout = Disposición de dirección:
settings-top-bar-net-two-line = ↓/↑ 2 líneas
settings-top-bar-net-two-line-desc = Mostrar tasas de descarga y subida apiladas en 2 líneas
settings-top-bar-net-down-only = Solo descarga
settings-top-bar-net-down-only-desc = Mostrar solo la tasa de descarga (RX)
settings-top-bar-net-up-only = Solo subida
settings-top-bar-net-up-only-desc = Mostrar solo la tasa de subida (TX)
settings-top-bar-net-icon-desc = Alternar icono de red
settings-top-bar-net-down = Bajada ↓
settings-top-bar-net-down-desc = Mostrar velocidad de descarga
settings-top-bar-net-up = Subida ↑
settings-top-bar-net-up-desc = Mostrar velocidad de subida
settings-top-bar-net-stack-desc = Apilar velocidades ↓ y ↑ verticalmente
settings-top-bar-net-wifi = Señal Wi-Fi %
settings-top-bar-net-wifi-desc = Mostrar porcentaje de señal Wi-Fi (activa sondeo Wi-Fi por D-Bus)
settings-top-bar-net-auto-hide = Autoocultar al estar inactiva
settings-top-bar-net-auto-hide-threshold = < { $kbs } KB/s
settings-top-bar-net-interface = Interfaz
settings-top-bar-net-interface-placeholder = Filtro de interfaz (vacío = agregado físico)
settings-top-bar-net-all-phys = Todas físicas
settings-top-bar-net-all-phys-desc = Agregar todas las interfaces físicas
settings-top-bar-net-pin-nic-desc = Fijar interfaz { $nic }
settings-top-bar-net-label-placeholder = Prefijo opcional (p. ej. RED)
settings-top-bar-battery-icon-desc = Alternar icono de batería
settings-top-bar-battery-percent-desc = Mostrar porcentaje de carga
settings-top-bar-battery-power-desc = Mostrar vatios de carga/descarga
settings-top-bar-battery-eta = Tiempo est.
settings-top-bar-battery-eta-desc = Mostrar tiempo restante para carga completa o descarga
settings-top-bar-battery-hide-full = Ocultar llena en CA
settings-top-bar-battery-hide-full-desc = Ocultar indicador de batería cuando está llena y conectada a CA
settings-top-bar-battery-stack-desc = Apilar métrica secundaria de batería
settings-top-bar-battery-label-placeholder = Prefijo opcional (p. ej. BAT)
settings-top-bar-sep-style = Estilo de separador:
settings-top-bar-sep-pipe-desc = Dibujar una línea divisoria vertical sutil
settings-top-bar-sep-dot-desc = Dibujar un punto centrado sutil
settings-top-bar-sep-gap-desc = Dejar un espacio separador transparente
settings-top-bar-global-title = Controles globales del panel
settings-top-bar-container-style = Estilo de contenedor:
settings-top-bar-container-unified = Unificado
settings-top-bar-container-unified-desc = Una única cápsula compartida detrás de todos los elementos de la barra
settings-top-bar-container-individual = Individual
settings-top-bar-container-individual-desc = Cápsula separada alrededor de cada indicador de la barra
settings-top-bar-container-borderless = Sin borde
settings-top-bar-container-borderless-desc = Lecturas transparentes directamente sobre el panel de COSMIC
settings-top-bar-corner-radius = Radio de esquina
settings-top-bar-pill-padding = Relleno interno del indicador
settings-top-bar-font-scale = Escala de fuente:
settings-top-bar-font-compact = Pequeña (0.88×)
settings-top-bar-font-compact-desc = Tipografía compacta de la barra superior
settings-top-bar-font-default = Normal (1.0×)
settings-top-bar-font-default-desc = Tipografía predeterminada del panel de COSMIC
settings-top-bar-font-large = Grande (1.15×)
settings-top-bar-font-large-desc = Tipografía ampliada de alta legibilidad
settings-top-bar-click-behavior = Acción al hacer clic en el panel:
settings-top-bar-click-overview = Abrir Resumen
settings-top-bar-click-overview-desc = Hacer clic en cualquier indicador del panel abre el panel principal Resumen
settings-top-bar-click-jump = Ir a la pestaña
settings-top-bar-click-jump-desc = Hacer clic en un indicador abre la pestaña de telemetría de ese módulo
settings-top-bar-click-jump-hint = Hacer clic en un indicador abre directamente su pestaña correspondiente (CPU, GPU, Memoria, etc.)
settings-top-bar-click-overview-hint = Hacer clic en cualquier indicador de la barra superior abre el panel unificado Resumen

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Filtrar sensores o interfaces…
settings-sensors-clear = Limpiar
settings-sensors-clear-search-desc = Limpiar filtro de búsqueda de sensores
settings-sensors-search-summary = Mostrando { $matching } de { $total } { $total ->
    [one] sensor hwmon
   *[other] sensores hwmon
    } · { $nics } { $nics ->
    [one] interfaz
   *[other] interfaces
    }
settings-sensors-probes-title = Telemetría de hardware y GPU
settings-sensors-rtd3-title = Protección de suspensión NVIDIA RTD3 D3cold
settings-sensors-rtd3-desc = Comprueba PCI runtime_status antes de llamar a NVML y limita los sondeos en reposo a 15 s tras 3 muestras al 0%.
settings-sensors-fdinfo-title = Uso de motores DRM GPU (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Perfilado opcional de motores /proc/<pid>/fdinfo del mismo UID mientras la pestaña GPU está abierta.
settings-sensors-fdinfo-desc-native = Desglose opcional de motores Intel/DRM en /proc/<pid>/fdinfo del mismo UID (activo solo con la pestaña GPU abierta; Flatpak aísla los PID del anfitrión).
settings-sensors-flatpak-fdinfo-warning = Entorno aislado Flatpak detectado: los espacios de nombres PID del anfitrión están aislados, por lo que fdinfo solo inspecciona procesos dentro de este entorno.
settings-sensors-nics-title = Interfaces de red
settings-sensors-nics-empty = No se detectaron interfaces de red.
settings-sensors-nics-detected = { $count } detectadas
settings-sensors-show-virtual-nics = Mostrar interfaces virtuales y de contenedor (lo, docker, veth)
settings-sensors-show-vpn-nics = Mostrar túneles VPN (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = Esperando captura inicial de telemetría para listar interfaces…
settings-sensors-nics-no-match = Ninguna interfaz de red coincide con el filtro actual.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Virtual
settings-sensors-nic-cat-physical = Física
settings-sensors-nic-cat-saved = Guardada
settings-sensors-link-up = Activa
settings-sensors-link-down = Caída
settings-sensors-link-dormant = Inactiva
settings-sensors-link-offline = Desconectada
settings-sensors-hidden = Oculta
settings-sensors-visible = Visible
settings-sensors-nic-show-desc = Mostrar { $nic } en los diagnósticos de Red
settings-sensors-nic-hide-desc = Ocultar { $nic } de los diagnósticos de Red
settings-sensors-hwmon-title = Sensores de hardware (hwmon)
settings-sensors-hwmon-sampling = Muestreando árbol de sensores hwmon… Los sensores aparecerán en breve.
settings-sensors-hwmon-empty = No se detectaron canales de sensores hwmon en este equipo.
settings-sensors-hwmon-no-match = Ningún sensor hwmon coincide con el filtro de búsqueda actual.
settings-sensors-channel-count = { $count } can.
settings-sensors-fault = Fallo
settings-sensors-badge-aliased = Con alias
settings-sensors-val-rpm = { $value } RPM
settings-sensors-val-volts = { $value } V
settings-sensors-val-amps = { $value } A
settings-sensors-val-watts = { $value } W
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Alias personalizado…
settings-sensors-alias-save-desc = Guardar alias personalizado del sensor
settings-sensors-alias-clear-desc = Restablecer alias del sensor a la etiqueta de hardware
settings-sensors-action-alias = Alias
settings-sensors-action-alias-desc = Renombrar { $sensor }
settings-sensors-action-reset-alias = Restablecer alias
settings-sensors-action-reset-alias-desc = Borrar alias personalizado de { $sensor }
settings-sensors-action-show = Mostrar
settings-sensors-action-hide = Ocultar
settings-sensors-action-show-desc = Mostrar de nuevo { $sensor } en la pestaña Sensores
settings-sensors-action-hide-desc = Ocultar { $sensor } de la pestaña Sensores
settings-sensors-action-pinned = Fijado
settings-sensors-action-pin = Fijar en la barra
settings-sensors-action-unpin-desc = Desfijar { $sensor } de la barra superior de COSMIC
settings-sensors-action-pin-desc = Fijar { $sensor } en la barra superior de COSMIC
settings-sensors-offline-title = Sensores sin conexión guardados
settings-sensors-action-unhide = Mostrar
settings-sensors-action-unhide-key-desc = Volver a mostrar { $sensor }

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Alertas de escritorio
settings-alerts-status-off = Desact.
settings-alerts-enable-title = Activar notificaciones de alerta de escritorio
settings-alerts-enable-desc = Enviadas mediante XDG Portal sin permisos extra (org.freedesktop.portal.Notification) con respaldo en org.freedesktop.Notifications.
settings-alerts-test-prompt = Comprobar entrega en vivo de notificaciones en COSMIC:
settings-alerts-send-test = Enviar alerta de prueba
settings-alerts-send-test-desc = Enviar una notificación de escritorio de prueba ahora
settings-alerts-cooldown = Espera entre notificaciones
settings-alerts-builtin-title = Reglas de umbral por métrica
settings-alerts-rule-cpu-usage = Uso de CPU
settings-alerts-rule-cpu-temp = Temp. paquete CPU
settings-alerts-rule-gpu-usage = Uso de GPU
settings-alerts-rule-gpu-temp = Temp. GPU
settings-alerts-rule-memory-usage = Uso de memoria
settings-alerts-rule-swap-usage = Uso de Swap
settings-alerts-rule-disk-usage = Uso de montaje de disco
settings-alerts-rule-battery-low = Batería baja (descargando)
settings-alerts-custom-title = Umbrales de sensores personalizados (NVMe / DIMM / hwmon)
settings-alerts-rule-count =
    { $count ->
        [one] { $count } regla
       *[other] { $count } reglas
    }
settings-alerts-waiting-snapshot = Esperando captura hwmon para detectar sensores NVMe, DIMM y ventiladores…
settings-alerts-no-hwmon-detected = No se detectaron sensores hwmon en este sistema.
settings-alerts-all-configured = Todos los sensores hwmon visibles detectados ya tienen reglas de alerta personalizadas.
settings-alerts-no-custom-rules = Aún no hay reglas personalizadas para sensores hwmon.
settings-alerts-quick-select-label = Selección rápida de sensores térmicos NVMe y DIMM:
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = Seleccionar { $sensor } para una regla de alerta personalizada
settings-alerts-add-sensor-rule = Añadir regla de sensor
settings-alerts-add-sensor-rule-desc = Añadir regla de umbral de alerta para { $sensor }
settings-alerts-remove = Quitar
settings-alerts-remove-desc = Quitar regla de alerta para { $rule }
settings-alerts-bound-warn = Aviso
settings-alerts-bound-crit = Crít.
settings-alerts-decrease-desc = Disminuir umbral de { $bound }
settings-alerts-increase-desc = Aumentar umbral de { $bound }
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } RPM
settings-alerts-val-watts = { $value } W

### Settings: General Sub-Tab
settings-general-polling-title = Intervalos de sondeo y caché
settings-general-closed-poll = Sondeo con panel cerrado (barra)
settings-general-open-poll = Sondeo con panel abierto
settings-general-smart-ttl = TTL de caché SMART
settings-general-polling-hint = Los intervalos más largos con el panel cerrado reducen los despertares; las consultas SMART por UDisks2 solo se ejecutan al abrir Resumen o la pestaña Discos.
settings-general-units-title = Unidades de visualización
settings-general-units-temp = Temperatura
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Usar grados Celsius
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Usar grados Fahrenheit
settings-general-units-size = Almacenamiento y memoria
settings-general-unit-iec = IEC GiB
settings-general-unit-iec-desc = Usar prefijos binarios IEC (KiB, MiB, GiB)
settings-general-unit-si = SI GB
settings-general-unit-si-desc = Usar prefijos decimales SI (kB, MB, GB)
settings-general-units-net = Tráfico de red
settings-general-unit-bytes-per-sec = B/s (MB/s)
settings-general-unit-bytes-per-sec-desc = Mostrar tráfico de red en bytes por segundo
settings-general-unit-bits-per-sec = bps (Mbps)
settings-general-unit-bits-per-sec-desc = Mostrar tráfico de red en bits por segundo
settings-general-unit-compact = Compacto
settings-general-unit-compact-desc = Mostrar sufijo ultracompacto de velocidad de red
settings-general-sysmon-title = Monitor del sistema externo
settings-general-sysmon-apply-desc = Guardar comando personalizado del monitor del sistema
settings-general-sysmon-default-desc = Limpiar borrador para restablecer el comando a cosmic-monitor
settings-general-sysmon-active = Comando activo: { $command }
settings-general-sysmon-draft = Activo: { $command } (borrador sin guardar — pulsa Aplicar)
settings-general-sysmon-hint-flatpak = Se ejecuta mediante flatpak-spawn --host al pulsar el pie. Déjalo vacío y pulsa Aplicar para restaurar cosmic-monitor.
settings-general-sysmon-hint-native = Se inicia al pulsar el pie (argumentos separados por espacios, sin shell). Déjalo vacío y pulsa Aplicar para restaurar cosmic-monitor.
settings-general-backup-title = Respaldo y restablecimiento
settings-general-schema-badge = v1 RON
settings-general-export-config = Exportar configuración completa (RON)
settings-general-export-config-desc = Serializar la configuración completa de Pulse en texto RON legible
settings-general-copy-config-desc = Copiar la configuración RON exportada al portapapeles
settings-general-reset-confirm-prompt = ¿Restablecer todos los ajustes, paletas y alertas de Pulse?
settings-general-reset-confirm = Confirmar restablecimiento
settings-general-reset-confirm-desc = Confirmar el restablecimiento de todos los ajustes de Pulse a los valores de fábrica
settings-general-reset-cancel-desc = Cancelar el restablecimiento de valores predeterminados
settings-general-reset-hint = Restaurar valores predeterminados de fábrica (pide confirmación primero).
settings-general-reset-defaults = Restablecer valores predeterminados
settings-general-reset-defaults-desc = Preparar confirmación para restablecer todos los ajustes de Pulse a los valores predeterminados

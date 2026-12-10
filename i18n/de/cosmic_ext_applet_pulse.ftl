# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Unbekannt
common-none = Keine
common-enabled = Aktiviert
common-disabled = Deaktiviert
common-active = Aktiv
common-paused = Pausiert
common-pause = Pause
common-reset = Zurücksetzen
common-apply = Anwenden
common-cancel = Abbrechen
common-save = Speichern
common-refresh = Aktualisieren
common-copy = Kopieren
common-default = Standard
common-custom = Benutzerdefiniert

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA Groß
contrast-low = Gering

### Color Palettes
palette-system-native = Systemnativ (Live-Akzent)
palette-teal-amber = Petrol & Bernstein
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Wärmebild
palette-monochrome = Monochrom
palette-cyberpunk-neon = Cyberpunk-Neon

### Top-Bar Item Categories
item-category-cpu = CPU
item-category-gpu = GPU
item-category-memory = Arbeitsspeicher
item-category-fan-sensor = Lüfter / Sensor
item-category-storage = Datenträger
item-category-network = Netzwerk
item-category-battery = Akku
item-category-separator = Trennzeichen

### Top-Bar Layout Presets
preset-minimalist = Minimalistisch
preset-performance-pro = Leistung Pro
preset-thermal-watcher = Temperaturwächter
preset-power-bar = Energieleiste
preset-micro-rings-only = Nur Mikroringe

### Flatpak Sandbox Notice
sandbox-flatpak-headline = In Flatpak isoliert — nutzen Sie den Systemmonitor oder das native `.deb`-Paket für vollständige Host-Prozess- und Einhängepunkt-Einsicht
sandbox-open-system-monitor = Systemmonitor öffnen
sandbox-open-system-monitor-desc = COSMIC-Systemmonitor auf dem Host für vollständige Prozess- und Einhängepunkt-Einsicht starten

### Popover Shell, Header & Footer
popup-sampling-telemetry = Telemetrie wird erfasst…

header-tab-overview = Überblick
header-tab-cpu = CPU
header-tab-gpu = GPU
header-tab-fans = Sensoren
header-tab-storage = Laufw.
header-tab-memory = RAM
header-tab-net = Netz
header-tab-power = Strom
header-tab-desc-selected = Reiter „{ $label }“, ausgewählt
header-tab-desc-switch = Zum Reiter „{ $label }“ wechseln

header-power-profile-performance = Leistung
header-power-profile-balanced = Ausgeglichen
header-power-profile-battery = Akku
header-power-profile-power-saver = Energiespar.

header-pause-name = Live-Telemetrie pausieren
header-pause-desc = Live-Telemetrie-Aktualisierungen und Diagramme im Popup einfrieren
header-pause-tooltip = Live-Telemetrie pausieren
header-pause-resume-name = Live-Telemetrie fortsetzen
header-pause-resume-desc = Telemetrie-Aktualisierungen sind eingefroren; aktivieren, um Live-Abfragen fortzusetzen
header-pause-resume-tooltip = Pausiert — zum Fortsetzen klicken

header-settings-name = Einstellungen
header-settings-desc = Pulse-Einstellungen öffnen
header-settings-desc-active = Pulse-Einstellungen, ausgewählt
header-settings-tooltip = Pulse-Einstellungen
header-settings-tooltip-active = Einstellungen (aktiv)

header-close-name = Pulse schließen
header-close-desc = Pulse-Popup schließen
header-close-tooltip = Popup schließen

footer-customize-top-bar = Leiste anpassen
footer-customize-top-bar-desc = Pulse-Einstellungen zum Anpassen der Leistenelemente und Layout-Vorlagen öffnen
footer-system-monitor = Systemmonitor
footer-system-monitor-desc = COSMIC-Systemmonitor starten
footer-system-monitor-custom-desc = { $cmd } starten
footer-back-overview-desc = Zur Übersicht zurückkehren
footer-net-offline = Offline
footer-net-strip-desc = Netzwerk-Detailreiter öffnen

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (alle Elemente ausgeblendet)
panel-fallback-name = Pulse Hardware-Monitor
panel-pill-desc-selected = Ausgewählt; drücken, um das Pulse-Popup zu schließen
panel-pill-desc-open-close = Pulse-Popup geöffnet; drücken zum Schließen
panel-pill-desc-switch-tab = Reiter im Pulse-Popup wechseln
panel-pill-desc-open = Pulse-Popup öffnen
panel-a11y-telemetry = { $prefix }-Telemetrie
panel-a11y-disabled = { $prefix } deaktiviert
panel-pill-cpu = CPU
panel-pill-gpu = GPU
panel-pill-memory = RAM
panel-pill-sensor = Sensor
panel-pill-fan = Lüfter
panel-pill-storage = Datenträger
panel-pill-network = Netzwerk
panel-pill-battery = Akku
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Designpaket eingefügt — zum Anwenden auf „Importieren“ klicken
applet-clipboard-empty = Zwischenablage ist leer oder nicht verfügbar
applet-copied-hex = { $hex } in die Zwischenablage kopiert
applet-custom-theme-name = Eigenes Pulse-Design
applet-exported-theme-bundle = Designpaket exportiert
applet-copied-theme-bundle = Designpaket in die Zwischenablage kopiert
applet-imported-theme-bundle = Designpaket importiert und angewendet
applet-theme-bundle-err-too-large = Größe des Designpakets ({ $bytes } Bytes) überschreitet das Maximum von { $max } Bytes
applet-theme-bundle-err-schema = Nicht unterstützte Schemaversion { $version } des Designpakets (unterstützt: { $supported })
applet-theme-bundle-err-invalid-name = Ungültiger Name des Designpakets: { $reason }
applet-theme-bundle-err-invalid-author = Ungültiger Autor des Designpakets: { $reason }
applet-theme-bundle-err-invalid-contrast = Ungültiges Mindestkontrastverhältnis { $value }; endlicher Wert in [1.0, 21.0] erwartet
applet-theme-bundle-err-invalid-alpha = Ungültiger Alpha-Wert für '{ $field }': { $value }; endlicher Wert in [0.0, 1.0] erwartet
applet-theme-bundle-err-ron-encode = RON-Designpaket konnte nicht kodiert werden: { $error }
applet-theme-bundle-err-ron-decode = RON-Designpaket konnte nicht dekodiert werden: { $error }
applet-theme-bundle-err-json-encode = JSON-Designpaket konnte nicht kodiert werden: { $error }
applet-theme-bundle-err-json-decode = JSON-Designpaket konnte nicht dekodiert werden: { $error }
applet-sent-test-alert = Testwarnung über { $backend } gesendet
applet-sysmon-invalid-chars = Der Systemmonitor-Befehl darf keine NUL- oder Zeilenumbruchzeichen enthalten
applet-sysmon-set = Systemmonitor-Befehl auf { $command } gesetzt
applet-exported-config = Vollständige v1-RON-Konfiguration exportiert
applet-export-config-failed = Konfiguration konnte nicht exportiert werden: { $error }
applet-copied-config = Vollständige RON-Konfiguration in die Zwischenablage kopiert
applet-reset-defaults-done = Alle Pulse-Einstellungen auf Standardwerte zurückgesetzt

### Desktop Alerts & Notifications
alerts-backend-portal = XDG-Portal (org.freedesktop.portal.Notification)
alerts-backend-fdo = Desktop-Benachrichtigungen (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse: Hohe CPU-Auslastung
alerts-cpu-usage-warn-body = CPU-Auslastung erreichte { $usage } % (Warnung ≥ { $threshold } %)
alerts-cpu-usage-critical-title = Pulse: Kritische CPU-Auslastung
alerts-cpu-usage-critical-body = CPU-Auslastung erreichte { $usage } % (Kritisch ≥ { $threshold } %)
alerts-cpu-temp-warn-title = Pulse: Hohe CPU-Temperatur
alerts-cpu-temp-critical-title = Pulse: Kritische CPU-Temperatur
alerts-cpu-temp-body = CPU-Package-Temperatur beträgt { $current } (Schwellenwert ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse: Hohe GPU-Auslastung
alerts-gpu-usage-warn-body = GPU-Auslastung erreichte { $usage } % (Warnung ≥ { $threshold } %)
alerts-gpu-usage-critical-title = Pulse: Kritische GPU-Auslastung
alerts-gpu-usage-critical-body = GPU-Auslastung erreichte { $usage } % (Kritisch ≥ { $threshold } %)
alerts-gpu-temp-warn-title = Pulse: Hohe GPU-Temperatur
alerts-gpu-temp-critical-title = Pulse: Kritische GPU-Temperatur
alerts-gpu-temp-body = GPU-Temperatur beträgt { $current } (Schwellenwert ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse: Hohe Speicherauslastung
alerts-memory-usage-warn-body = RAM-Auslastung erreichte { $usage } % (Warnung ≥ { $threshold } %)
alerts-memory-usage-critical-title = Pulse: Kritische Speicherauslastung
alerts-memory-usage-critical-body = RAM-Auslastung erreichte { $usage } % (Kritisch ≥ { $threshold } %)
alerts-swap-usage-warn-title = Pulse: Hohe Swap-Auslastung
alerts-swap-usage-warn-body = Swap-Auslastung erreichte { $usage } % (Warnung ≥ { $threshold } %)
alerts-swap-usage-critical-title = Pulse: Kritische Swap-Auslastung
alerts-swap-usage-critical-body = Swap-Auslastung erreichte { $usage } % (Kritisch ≥ { $threshold } %)
alerts-disk-usage-warn-title = Pulse: Hohe Datenträgerbelegung
alerts-disk-usage-warn-body = Dateisystem { $mount } ist zu { $usage } % belegt (Warnung ≥ { $threshold } %)
alerts-disk-usage-critical-title = Pulse: Kritische Datenträgerbelegung
alerts-disk-usage-critical-body = Dateisystem { $mount } ist zu { $usage } % belegt (Kritisch ≥ { $threshold } %)
alerts-battery-low-warn-title = Pulse: Niedriger Akkustand
alerts-battery-low-warn-body = Akku { $battery } bei { $percent } % Restladung (Warnung ≤ { $threshold } %)
alerts-battery-low-critical-title = Pulse: Kritischer Akkustand
alerts-battery-low-critical-body = Akku { $battery } bei { $percent } % Restladung (Kritisch ≤ { $threshold } %)
alerts-sensor-warn-title = Pulse: Hoher Sensorwert — { $label }
alerts-sensor-critical-title = Pulse: Kritischer Sensorwert — { $label }
alerts-sensor-default-title = Pulse: Sensorwarnung — { $label }
alerts-sensor-body = { $label } erreichte { $current } (Schwellenwert ≥ { $threshold })
alerts-test-title = Pulse-Testwarnung
alerts-test-mode-enabled = aktiviert
alerts-test-mode-preview = im Vorschaumodus
alerts-test-body = Desktop-Warnungen { $mode } · { $count } aktive Regel(n) · Abklingzeit { $cooldown } s
alerts-err-both-failed = Portal fehlgeschlagen ({ $portal }); Desktop-Benachrichtigungen fehlgeschlagen ({ $fdo })
alerts-err-dbus-timeout = Zeitüberschreitung bei Sitzungs-D-Bus-Verbindung
alerts-err-dbus-connect = Sitzungs-D-Bus-Verbindungsfehler: { $error }
alerts-err-portal-timeout = Zeitüberschreitung beim Portal-Benachrichtigungsaufruf
alerts-err-fdo-timeout = Zeitüberschreitung beim Desktop-Benachrichtigungsaufruf

# === Overview Cards ===
overview-severity-warn = Warnung
overview-severity-critical = Kritisch

## Overview: CPU Card
overview-cpu-title = CPU
overview-cpu-sampling-cores = Kerne werden erfasst…
overview-cpu-fallback-model = Prozessor
overview-cpu-avg-freq = Ø { $freq }
overview-cpu-load-avg = Last { $load }
overview-cpu-load-5m = 5m { $load }
overview-cpu-sampling = Erfassung…
overview-cpu-cores-compact = { $total } K.
overview-cpu-cores-online-compact = { $online }/{ $total } K.
overview-cpu-a11y-name = CPU-Übersichtskarte
overview-cpu-a11y-utilization = { $model }, { $usage } Auslastung
overview-cpu-a11y-package-temp = { $temp } Paket
overview-cpu-a11y-peak-freq = Spitze { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [one] { $count } Kern
       *[other] { $count } Kerne
    }
overview-cpu-a11y-cores-online = { $online } von { $total } Kernen online
overview-cpu-a11y-desc = { $summary }. Detaillierten CPU-Reiter öffnen.

## Overview: GPU Card
overview-gpu-title = GPU
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Wacht auf…
overview-gpu-status-sleeping-d3 = Ruht (D3)
overview-gpu-software-display = Software-Anzeige
overview-gpu-wakes-on-demand = Wacht bei Bedarf auf
overview-gpu-clock-bar-label = GT-Takt
overview-gpu-status-standby = Bereitschaft
overview-gpu-status-resuming = Wird reaktiviert…
overview-gpu-runtime-pm = Laufzeit-PM
overview-gpu-no-supported = Keine unterstützte GPU
overview-gpu-none-detected = Keine erkannt
overview-gpu-unavailable = Nicht verfügbar
overview-gpu-drm-title = { $vendor }-GPU
overview-gpu-drm-title-driver = { $vendor }-GPU · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = { $vendor }-iGPU
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = max. { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Taktraten
overview-gpu-footer-clock-range = Taktbereich
overview-gpu-footer-max-clock = Max. Takt
overview-gpu-footer-driver = Treiber
overview-gpu-a11y-name = GPU-Übersichtskarte
overview-gpu-a11y-name-named = GPU-Übersicht: { $name }
overview-gpu-a11y-none = Keine unterstützten GPUs erkannt. GPU-Reiter öffnen.
overview-gpu-a11y-active-nvidia = { $name } aktiv bei { $usage }, { $temp }, { $power }, VRAM { $vram }. GPU-Reiter öffnen.
overview-gpu-a11y-active-nvidia-hybrid = { $name } aktiv bei { $usage }, { $temp }, { $power }, VRAM { $vram }; { $companion } { $companion_status }. GPU-Reiter öffnen.
overview-gpu-a11y-state-waking-d3 = wacht aus D3 auf
overview-gpu-a11y-state-sleeping-d3 = ruht in D3
overview-gpu-a11y-dormant = { $name } { $state }. GPU-Reiter öffnen.
overview-gpu-a11y-dormant-hybrid = { $name } { $state }; { $igpu } bei { $value }. GPU-Reiter öffnen.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state }; { $igpu } bei { $value }, { $detail }. GPU-Reiter öffnen.
overview-gpu-a11y-active-drm = { $name } aktiv bei { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. GPU-Reiter öffnen.

## Overview: Memory Card
overview-memory-title = Speicher
overview-memory-zram = ZRAM
overview-memory-zswap = Zswap
overview-memory-swap = Swap
overview-memory-swapfile = Swap-Datei
overview-memory-swap-partition = Swap-Part.
overview-memory-disk-swap = Festplatten-Swap
overview-memory-legend-active = Belegt
overview-memory-legend-cache = Cache
overview-memory-legend-free = Frei
overview-memory-status-off = Aus
overview-memory-status-idle = Leerlauf
overview-memory-status-no-swap = Kein Swap
overview-memory-status-zram-only = Nur ZRAM
overview-memory-status-high = Hoch
overview-memory-status-crit = Krit.
overview-memory-a11y-name = Arbeitsspeicher-Übersichtskarte
overview-memory-a11y-sampling = Arbeitsspeicher-Telemetrie wird erfasst. Detaillierten RAM-Reiter öffnen.
overview-memory-a11y-ram = RAM { $percent }, { $used_of_total } aktiv, { $cache } Cache, { $free } frei.
overview-memory-a11y-zram-compressed = ZRAM { $orig } ({ $compr } komprimiert, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM im Leerlauf.
overview-memory-a11y-no-swap = Kein Swap konfiguriert.
overview-memory-a11y-zram-only = Nur ZRAM, kein Festplatten-Swap.
overview-memory-a11y-disk-swap-idle = { $label } im Leerlauf ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Detaillierten RAM-Reiter öffnen.

## Overview: Storage Card
overview-storage-title = Datenträger
overview-storage-flatpak-sandbox-note = Host-Einhängepunkte in Flatpak-Sandbox verborgen
overview-storage-mounts-unavailable-note = Kapazitäten eingehängter Dateisysteme nicht verfügbar
overview-storage-smart-ok = SMART OK
overview-storage-smart-warn = SMART WARN
overview-storage-read-only-badge = RO
overview-storage-wear = Verschleiß { $percent } %
overview-storage-fallback-drive = Laufwerk
overview-storage-empty = Keine Datenträger oder Einhängepunkte erkannt
overview-storage-empty-flatpak = Keine UDisks2- oder Blocklaufwerke erkannt
overview-storage-more-mounts =
    { $count ->
        [one] +{ $count } weiterer Einhängepunkt im Laufw.-Reiter
       *[other] +{ $count } weitere Einhängepunkte im Laufw.-Reiter
    }
overview-storage-a11y-name = Datenträger
overview-storage-a11y-io = Gesamt-E/A { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [one] { $count } eingehängtes Dateisystem, höchste Belegung { $percent } auf { $mount }.
       *[other] { $count } eingehängte Dateisysteme, höchste Belegung { $percent } auf { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [one] { $count } Laufwerk über UDisks2.
       *[other] { $count } Laufwerke über UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Warnschwelle aktiv.
overview-storage-a11y-critical = Kritische Datenträgerwarnung aktiv.
overview-storage-a11y-open-tab = Laufw.-Reiter öffnen.

## Overview: Fans & Thermals Card
overview-fans-title = Lüfter & Temp.
overview-fans-badge-crit = Krit.
overview-fans-badge-warn = Warn.
overview-fans-unit-rpm = RPM
overview-fans-passive-no-fans = Keine Lüftersensoren
overview-fans-vm-empty-title = Keine Temperatur- oder Lüftersensoren
overview-fans-vm-empty-sub = Hardwaresensoren nicht verfügbar
overview-fans-all-hidden = Alle Lüfter ausgeblendet
overview-fans-overflow = +{ $count } weitere · max. { $max_rpm } RPM
overview-fans-no-board-thermals = Keine Platinensensoren
overview-fans-thermals-hidden = Temperatursensoren ausgeblendet
overview-fans-fallback-fan = Lüfter { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = WLAN
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Platine
overview-fans-thermal-battery = Akku
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Übersichtskarte für Lüfter und Temperaturen
overview-fans-a11y-passive = Passive Kühlung, keine Lüfter erkannt
overview-fans-a11y-all-hidden = Alle erkannten Lüfter ausgeblendet
overview-fans-a11y-fan-item = { $label } { $rpm } RPM
overview-fans-a11y-fan-overflow = +{ $count } weitere (max. { $max_rpm } RPM)
overview-fans-a11y-fans-list = Lüfter: { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp } Warnung
overview-fans-a11y-thermal-item-critical = { $label } { $temp } Kritisch
overview-fans-a11y-thermals-list = Temperaturen: { $items }
overview-fans-a11y-open-tab = Detaillierten Lüfter- und Sensoren-Reiter öffnen
overview-fans-a11y-open-tab-warn = Temperatur-Warnschwelle überschritten; Lüfter- und Sensoren-Reiter öffnen
overview-fans-a11y-open-tab-critical = Kritische Temperaturschwelle überschritten; Lüfter- und Sensoren-Reiter öffnen

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Netzwerk
tab-net-empty-no-interfaces-title = Keine Netzwerkschnittstellen
tab-net-empty-no-interfaces-subtitle = Auf diesem System wurden keine Netzwerkschnittstellen erkannt.
tab-net-empty-filtered-title = Alle Schnittstellen ausgeblendet
tab-net-empty-filtered-both = { $virtual_count } virtuelle und { $vpn_count } VPN-Schnittstellen sind ausgeblendet. Verwenden Sie die Filtertasten oben, um sie anzuzeigen.
tab-net-empty-filtered-virtual = { $count ->
    [one] { $count } virtuelle/Container-Schnittstelle ist ausgeblendet. Aktivieren Sie oben den Filter „Virtuell“, um sie anzuzeigen.
   *[other] { $count } virtuelle/Container-Schnittstellen sind ausgeblendet. Aktivieren Sie oben den Filter „Virtuell“, um sie anzuzeigen.
}
tab-net-empty-filtered-vpn = { $count ->
    [one] { $count } VPN-Schnittstelle ist ausgeblendet. Aktivieren Sie oben den Filter „VPN“, um sie anzuzeigen.
   *[other] { $count } VPN-Schnittstellen sind ausgeblendet. Aktivieren Sie oben den Filter „VPN“, um sie anzuzeigen.
}
tab-net-empty-filtered-generic = Alle Schnittstellen sind derzeit durch aktive Filter ausgeblendet.
tab-net-link-up = Aktiv
tab-net-link-lower-layer-down = Kein Signal
tab-net-link-dormant = Ruhend
tab-net-link-down = Inaktiv
tab-net-link-unknown = Unbekannt
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = WLAN
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Brücke
tab-net-kind-virtual = Virtuell
tab-net-kind-loopback = Loopback
tab-net-kind-other = Sonstige
tab-net-summary-primary = Primär: { $name }
tab-net-summary-physical-up = { $active }/{ $total } physisch aktiv
tab-net-summary-no-physical = Keine physischen NICs
tab-net-summary-phys-count = { $count } phys.
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } virt.
tab-net-filter-virtual-count = Virtuell ({ $count })
tab-net-filter-virtual-hidden = Virtuell ({ $count } ausgebl.)
tab-net-filter-virtual-a11y-empty = Virtuelle und Container-Schnittstellen umschalten (0 erkannt)
tab-net-filter-virtual-a11y-hide = { $count ->
    [one] { $count } virtuelle oder Container-Schnittstelle ausblenden (lo, docker, Brücken, veth)
   *[other] { $count } virtuelle und Container-Schnittstellen ausblenden (lo, docker, Brücken, veth)
}
tab-net-filter-virtual-a11y-show = { $count ->
    [one] { $count } ausgeblendete virtuelle oder Container-Schnittstelle anzeigen (lo, docker, Brücken, veth)
   *[other] { $count } ausgeblendete virtuelle und Container-Schnittstellen anzeigen (lo, docker, Brücken, veth)
}
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN ({ $count } ausgebl.)
tab-net-filter-vpn-a11y-empty = VPN- und Tailscale-Tunnelschnittstellen umschalten (0 erkannt)
tab-net-filter-vpn-a11y-hide = { $count ->
    [one] { $count } VPN- oder Tailscale-Tunnelschnittstelle ausblenden
   *[other] { $count } VPN- und Tailscale-Tunnelschnittstellen ausblenden
}
tab-net-filter-vpn-a11y-show = { $count ->
    [one] { $count } ausgeblendete VPN- oder Tailscale-Tunnelschnittstelle anzeigen
   *[other] { $count } ausgeblendete VPN- und Tailscale-Tunnelschnittstellen anzeigen
}
tab-net-sparkline-max = max. { $ceiling }
tab-net-label-session = Sitzung
tab-net-label-since-boot = Seit Start
tab-net-errors-and-drops = Fehler / Verluste
tab-net-errors = Fehler
tab-net-drops = Verluste
tab-net-errors-drops-summary = Fehl. ↓{ $rx_err } ↑{ $tx_err } · Verl. ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Getrennt
tab-net-wifi-hidden = Verborgenes Netzwerk

### Power Tab
tab-power-desktop-empty-title = Netzbetrieb · Kein Akku erkannt
tab-power-desktop-empty-online = Netzstrom aktiv — Betrieb über externe Stromversorgung. Energieprofil und Grafikstatus werden unten angezeigt.
tab-power-desktop-empty-on-battery = Netzstrom getrennt gemeldet, aber kein Akku erkannt. Energieprofil und Grafikstatus werden unten angezeigt.
tab-power-desktop-empty-unknown = Netzstatus unbekannt — kein Systemakku erkannt. Energieprofil und Grafikstatus werden unten angezeigt.
tab-power-ac-online = Netzstrom
tab-power-ac-on-battery = Akkubetrieb
tab-power-ac-unknown = Netzstatus unbekannt
tab-power-battery-numbered = Akku { $index }
tab-power-battery-named = Akku · { $name }
tab-power-status-charging = Lädt
tab-power-status-discharging = Entlädt
tab-power-status-full = Voll
tab-power-status-not-charging = Lädt nicht
tab-power-status-unknown = Unbekannt
tab-power-alert-critical = Kritischer Akkustand (≤ { $percent } %)
tab-power-alert-critical-charging = Kritischer Akkustand (≤ { $percent } %) · Lädt
tab-power-alert-low = Warnung: Niedriger Akkustand (≤ { $percent } %)
tab-power-alert-low-charging = Warnung: Niedriger Akkustand (≤ { $percent } %) · Lädt
tab-power-duration-under-min = <1 min
tab-power-duration-over-99h = 99 h+
tab-power-duration-hours-mins = { $hours } h { $mins } min
tab-power-duration-mins = { $mins } min
tab-power-eta-remaining = { $duration } verbleibend
tab-power-eta-until-full = { $duration } bis voll
tab-power-eta-fully-charged = Vollständig geladen
tab-power-eta-not-charging-ac = Lädt nicht (Netzstrom)
tab-power-label-voltage-current = Spannung / Stromstärke
tab-power-label-stored-full = Geladen / Voll
tab-power-label-design-capacity = Nennkapazität
tab-power-label-battery-health = Akkuzustand
tab-power-label-cycle-count = Ladezyklen
tab-power-label-charge-thresholds = Ladeschwellen
tab-power-unavailable = Nicht verfügbar
tab-power-cycles-not-reported = Nicht gemeldet
tab-power-cycles-not-reported-zero = Nicht gemeldet (0)
tab-power-cycles-count = { $count ->
    [one] { $count } Zyklus
   *[other] { $count } Zyklen
}
tab-power-thresholds-start-stop = Start { $start } % · Stopp { $stop } %
tab-power-thresholds-start-only = Start { $start } %
tab-power-thresholds-stop-only = Stopp { $stop } %
tab-power-thresholds-unsupported = Standard / Nicht unterstützt
tab-power-section-system-power = Systemenergie & Grafik
tab-power-badge-read-only = Nur Lesen
tab-power-label-power-profile = Energieprofil
tab-power-label-cpu-governor = CPU-Governor
tab-power-label-cpu-epp = Energiepräferenz
tab-power-label-gpu-power = GPU-Leistungsaufnahme
tab-power-label-graphics-mode = Grafikmodus
tab-power-label-discrete-gpu = Dedizierte GPU
tab-power-profile-performance = Leistung
tab-power-profile-balanced = Ausgeglichen
tab-power-profile-battery = Akku
tab-power-profile-power-saver = Energiesparen
tab-power-gfx-integrated = Integriert
tab-power-gfx-hybrid = Hybrid
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Compute
tab-power-dgpu-powered-off = Ausgeschaltet
tab-power-dgpu-active = Aktiv
tab-power-dgpu-suspended-d3cold = Ruhezustand (D3cold)
tab-power-dgpu-transitioning = Im Übergang
tab-power-dgpu-none-detected = Keine erkannt
tab-power-dgpu-nvidia-fallback = NVIDIA-GPU · { $bdf }
tab-power-dgpu-vendor-fallback = { $vendor }-GPU · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = Keine Hardware-Sensoren
tab-sensors-empty-no-sensors-subtitle = Auf diesem System wurden keine lesbaren Linux-hwmon-Lüfter- oder Sensorkanäle erkannt.
tab-sensors-empty-all-hidden-title = Alle Sensoren ausgeblendet
tab-sensors-empty-all-hidden-subtitle = { $count ->
    [one] Der eine erkannte hwmon-Sensor ist derzeit in Ihrer Konfiguration ausgeblendet.
   *[other] Alle { $count } erkannten hwmon-Sensoren sind derzeit in Ihrer Konfiguration ausgeblendet.
}
tab-sensors-hidden-count = { $count ->
    [one] { $count } Sensor durch Konfiguration ausgeblendet
   *[other] { $count } Sensoren durch Konfiguration ausgeblendet
}
tab-sensors-section-fans = Lüfter
tab-sensors-fans-count = { $count ->
    [one] { $count } Lüfter
   *[other] { $count } Lüfter
}
tab-sensors-fan-numbered = Lüfter { $index }
tab-sensors-fan-pwm = PWM { $percent } %
tab-sensors-fan-max = max. { $rpm }
tab-sensors-fan-target = Ziel { $rpm } U/min
tab-sensors-fan-tachometer = Drehzahlmesser
tab-sensors-chip-sensor-count = { $count ->
    [one] { $count } Sensor
   *[other] { $count } Sensoren
}
tab-sensors-badge-crit = Krit.
tab-sensors-badge-warn = Warn.
tab-sensors-badge-fault = Fehler
tab-sensors-pin = Anheften
tab-sensors-pinned = Angeheftet
tab-sensors-pin-a11y = { $label } an die obere Leiste anheften
tab-sensors-unpin-a11y = { $label } von der oberen Leiste lösen
tab-sensors-tag-fan = Lüfter
tab-sensors-tag-cpu = CPU
tab-sensors-tag-gpu = GPU
tab-sensors-tag-ddr5 = DDR5
tab-sensors-tag-ram = RAM
tab-sensors-tag-nvme = NVMe
tab-sensors-tag-drive = Laufwerk
tab-sensors-tag-wifi = WLAN
tab-sensors-tag-nic = NIC
tab-sensors-tag-acpi = ACPI
tab-sensors-tag-board = Platine
tab-sensors-tag-usbc = USB-C
tab-sensors-tag-power = Strom
tab-sensors-fault-reported = Sensorfehler gemeldet
tab-sensors-bound-min = min. { $value }
tab-sensors-bound-max = max. { $value }
tab-sensors-bound-crit = krit. { $value }
tab-sensors-bound-range = Bereich { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = Host-Dateisystem-Einhängepunkte sind in der Flatpak-Sandbox verborgen; es wird die UDisks2-Laufwerksdiagnose angezeigt.
tab-storage-empty-title = Keine Datenträger
tab-storage-empty-subtitle = Keine Blockgeräte oder eingehängten Dateisysteme erkannt.
tab-storage-section-smart = SMART-Diagnose
tab-storage-smart-empty = UDisks2-SMART-Telemetrie nicht verfügbar oder wartet auf ersten Abruf
tab-storage-smart-virtual-note = SMART-Zustandsdiagnose ist auf virtuellen Laufwerken nicht verfügbar.
tab-storage-smart-refreshing-msg = UDisks2-SMART-Diagnose wird abgefragt…
tab-storage-refreshing = Wird aktualisiert…
tab-storage-refresh-a11y = Sofortige schreibgeschützte Aktualisierung der UDisks2-SMART-Diagnose erzwingen
tab-storage-smart-badge-ok = SMART OK
tab-storage-smart-badge-warn = SMART WARN
tab-storage-smart-badge-na = SMART N/V
tab-storage-smart-warning = Warnung: { $details }
tab-storage-smart-no-counters = Keine detaillierten SMART-Zähler gemeldet
tab-storage-drive-fallback = Laufwerk
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Virt
tab-storage-metric-temp = Temp.
tab-storage-metric-wear = Verschleiß
tab-storage-metric-avail-spare = Verfügb. Reserve
tab-storage-metric-data-written = Geschrieben
tab-storage-metric-power-on = Betriebszeit
tab-storage-metric-media-errors = Medienfehler
tab-storage-metric-data-read = Gelesen
tab-storage-metric-unsafe-off = Unsanfte Absch.
tab-storage-metric-power-cycles = Einschaltzyklen
tab-storage-metric-bad-sectors = Defekte Sektoren
tab-storage-smart-cache-ttl = { $ttl } s Cache
tab-storage-smart-cache-secs-ago = { $ttl } s Cache · vor { $age } s
tab-storage-smart-cache-mins-ago = { $ttl } s Cache · vor { $age } min
tab-storage-smart-cache-hours-ago = { $ttl } s Cache · vor { $age } h
tab-storage-power-on-hours = { $hours } h
tab-storage-section-block-io = Block-E/A
tab-storage-io-read-rate = L: { $rate }
tab-storage-io-write-rate = S: { $rate }
tab-storage-io-busy = { $percent } belegt
tab-storage-section-mounts = Eingehängte Dateisysteme
tab-storage-mounts-count = { $count ->
    [one] { $count } Volume
   *[other] { $count } Volumes
}
tab-storage-mounts-empty = Keine lokal eingehängten Dateisysteme gemeldet.
tab-storage-badge-ro = RO
tab-storage-mount-free = { $size } frei

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60 s
tabs-history-range-5m = 5 m
tabs-history-range-60s-desc = 60-Sekunden-Telemetrieverlauf anzeigen
tabs-history-range-5m-desc = Heruntergetakteten 5-Minuten-Telemetrieverlauf anzeigen

### CPU Tab
tab-cpu-title = CPU
tab-cpu-default-model = Prozessor
tab-cpu-freq-max = Max.
tab-cpu-freq-avg = Ø
tab-cpu-core-count =
    { $count ->
        [one] { $count } Kern
       *[other] { $count } Kerne
    }
tab-cpu-cores-online = { $online }/{ $total } online
tab-cpu-history-sampling = Verlauf wird erfasst…
tab-cpu-history-60s = 60-s-Verlauf · 0–100 %
tab-cpu-history-5m-downsampled = 5-m-Verlauf (heruntergetaktet) · 0–100 %
tab-cpu-history-5m-warming-up = 5-m-Verlauf (läuft an) · 0–100 %
tab-cpu-breakdown-user = Benutzer
tab-cpu-breakdown-sys = System
tab-cpu-breakdown-iowait = E/A-Warten
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Steal
tab-cpu-section-scheduler = System & Scheduler
tab-cpu-label-governor = Governor
tab-cpu-label-scaling-driver = Skalierungstreiber
tab-cpu-label-epp = Energie-Leistungs-Präf.
tab-cpu-label-load-avg = Durchschn. Last (1m / 5m / 15m)
tab-cpu-label-scheduler-entities = Scheduler-Entitäten
tab-cpu-scheduler-entities-value = { $runnable } lauffähig / { $total } gesamt
tab-cpu-label-tasks = Tasks (Aktiv / Blockiert)
tab-cpu-tasks-value = { $running } aktiv / { $blocked } blockiert
tab-cpu-label-context-switches = Kontextwechsel
tab-cpu-label-interrupts = Interrupts
tab-cpu-section-per-core = Auslastung pro Kern
tab-cpu-sampling-per-core = Kern-Telemetrie wird erfasst…
tab-cpu-core-offline = offline
tab-cpu-core-temps-title = Kern- / Die-Temperaturen
tab-cpu-core-temps-peak = Kern- / Die-Temperaturen · Spitze { $peak }
tab-cpu-core-temps-unavailable = Temperatursensoren pro Kern nicht verfügbar (--)
tab-cpu-core-temps-unavailable-pkg = Temperatursensoren pro Kern nicht verfügbar · Paket { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [one] { $cores } · { $count } Sensor
       *[other] { $cores } · { $count } Sensoren
    }
tab-cpu-per-core-summary-pkg = { $cores } · Paket { $temp }
tab-cpu-section-top-processes = Top-CPU-Prozesse
tab-cpu-sampling-processes = Aktive Host-Prozesse werden erfasst…
tab-cpu-top-count = Top { $count }
tab-cpu-col-process = Prozess
tab-cpu-col-pid-threads-state = PID · Thr. · Status
tab-cpu-col-cpu = CPU
tab-cpu-process-unknown = <unbekannt>
tab-cpu-process-meta = PID { $pid } · { $threads } Thr. · { $state }
tab-cpu-flatpak-process-detail = Die Host-Prozessliste ist in Flatpak isoliert.

### GPU Tab
tab-gpu-empty-title = Keine GPUs erkannt
tab-gpu-empty-subtitle = Auf diesem System wurden keine NVIDIA-NVML- oder Linux-DRM-Grafikadapter erkannt.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Wacht auf
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = aktiv
tab-gpu-state-sleeping-d3 = ruht in D3
tab-gpu-state-waking-d3 = wacht aus D3 auf
tab-gpu-selector-selected-desc = { $name } ({ $state }), ausgewählt
tab-gpu-selector-select-desc = { $name } ({ $state }) auswählen
tab-gpu-hero-core = Kern
tab-gpu-hero-busy = Auslast.
tab-gpu-hero-clock = Takt
tab-gpu-hero-state = Status
tab-gpu-mem-util-inline = Speich. { $percent }
tab-gpu-badge-throttled = Gedrosselt
tab-gpu-subtitle-driver = Treiber { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Belegt
tab-gpu-vram-free = Frei
tab-gpu-vram-total = Gesamt
tab-gpu-label-memory-controller = Speichercontroller
tab-gpu-label-gtt-memory = GTT-Speicher
tab-gpu-section-power-cooling = Energie & Kühlung
tab-gpu-power-pending-after-wake = Leistungsaufnahme ausstehend oder nach dem Aufwachen gefiltert.
tab-gpu-label-power-draw = Leistungsaufnahme
tab-gpu-label-power-limit = Leistungsgrenze
tab-gpu-label-die-temp = Die-Temperatur
tab-gpu-label-hotspot-temp = Hotspot-Temperatur
tab-gpu-label-memory-temp = Speichertemperatur
tab-gpu-label-fan-speed = Lüfterdrehzahl
tab-gpu-section-clocks-pcie-media = Taktraten, PCIe & Medien
tab-gpu-label-graphics-clock = Grafiktakt
tab-gpu-label-memory-clock = Speichertakt
tab-gpu-label-sm-clock = SM-Takt
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Encoder (NVENC)
tab-gpu-label-decoder-nvdec = Decoder (NVDEC)
tab-gpu-section-clocks-device = Taktraten & Gerät
tab-gpu-label-actual-clock = Ist-Takt
tab-gpu-label-current-clock = Aktueller Takt
tab-gpu-label-min-max-clock = Min. / Max. Takt
tab-gpu-label-min-clock = Min. Takt
tab-gpu-label-max-clock = Max. Takt
tab-gpu-gt0-render = GT0 (Render)
tab-gpu-gt1-media = GT1 (Medien)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Temperatur
tab-gpu-label-vendor = Hersteller
tab-gpu-label-driver = Treiber
tab-gpu-label-drm-card = DRM-Karte
tab-gpu-label-pci-address = PCI-Adresse
tab-gpu-label-gpu = GPU
tab-gpu-label-vram-capacity = VRAM-Kapazität
tab-gpu-label-rtd3-guard = RTD3-Ruhezustandsschutz
tab-gpu-label-runtime-pm = Laufzeit-PM
tab-gpu-pm-transitioning = Im Übergang
tab-gpu-pm-suspended-d3 = Ruhezustand (D3)
tab-gpu-status-waking = Wacht auf…
tab-gpu-status-sleeping-d3 = Ruht (D3)
tab-gpu-status-standby = Bereitschaft
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = Die GPU wechselt zwischen D0 und D3; es werden keine NVML-Abfragen gesendet, bis sich der Energiezustand stabilisiert, um den Akku zu schonen und Aufwach-Verzögerungen zu vermeiden.
tab-gpu-nvidia-d3-note = Während diese GPU in D3cold ruht, werden keine NVML-Abfragen ausgeführt — so wird Akkulaufzeit geschont, ohne die dedizierte GPU aufzuwecken.
tab-gpu-drm-waking-note = Die GPU wechselt den Energiezustand; DRM-Frequenz- und hwmon-sysfs-Abfragen sind pausiert, bis sich das Gerät stabilisiert.
tab-gpu-drm-d3-note = Während des Ruhezustands in D3cold erfolgen keine DRM-Frequenz- oder hwmon-sysfs-Lesevorgänge, um Akkulaufzeit zu schonen, ohne die GPU aufzuwecken.
tab-gpu-section-fdinfo = Engine-Auslastung (fdinfo)
tab-gpu-fdinfo-on = fdinfo: Ein
tab-gpu-fdinfo-off = fdinfo: Aus
tab-gpu-fdinfo-disable-desc = Optionales GPU-Engine-Profiling über /proc/<pid>/fdinfo derselben UID deaktivieren
tab-gpu-fdinfo-enable-desc = Optionales GPU-Engine-Profiling über /proc/<pid>/fdinfo derselben UID aktivieren, solange der GPU-Reiter geöffnet ist
tab-gpu-fdinfo-disabled-note = Option deaktiviert. Bei Aktivierung scannt fdinfo /proc/<pid>/fdinfo derselben UID NUR bei geöffnetem GPU-Reiter, um die Auslastung pro Engine anzuzeigen (Render, Video, Compute, Kopieren).
tab-gpu-fdinfo-idle = Leerlauf / keine aktiven DRM-Clients
tab-gpu-flatpak-fdinfo-detail = Prozessübergreifende GPU-fdinfo-Einsicht ist in Flatpak isoliert.
tab-gpu-throttle-hw-thermal = HW-Thermisch
tab-gpu-throttle-power-brake = Leistungsbremse
tab-gpu-throttle-hw-slowdown = HW-Drosselung
tab-gpu-throttle-sw-thermal = SW-Thermisch
tab-gpu-throttle-power-cap = Leistungsgrenze
tab-gpu-throttle-sync-boost = Sync-Boost
tab-gpu-throttle-app-clocks = App-Takte
tab-gpu-throttle-display-clock = Display-Takt
tab-gpu-throttle-flags = Flags 0x{ $hex }
tab-gpu-nvidia-default-title = NVIDIA-GPU
tab-gpu-pill-nvidia-dgpu = NVIDIA-dGPU
tab-gpu-drm-title-intel-igpu = Integrierte Intel-GPU
tab-gpu-drm-title-intel = Intel-Grafik
tab-gpu-drm-title-amd-dgpu = AMD-Radeon-dGPU
tab-gpu-drm-title-amd = AMD-Grafik
tab-gpu-drm-title-amd-apu = AMD Radeon-Grafik
tab-gpu-drm-title-nvidia = NVIDIA-DRM-GPU
tab-gpu-drm-title-generic = DRM-Grafik
tab-gpu-drm-title-driver = DRM-GPU ({ $driver })
tab-gpu-pill-intel-igpu = Intel-iGPU
tab-gpu-pill-intel-dgpu = Intel-dGPU
tab-gpu-pill-amd-dgpu = AMD-dGPU
tab-gpu-pill-amd-igpu = AMD-iGPU
tab-gpu-pill-amd = AMD-GPU
tab-gpu-pill-nvidia-drm = NVIDIA-DRM
tab-gpu-pill-drm-generic = DRM-GPU
tab-gpu-engine-render = Render
tab-gpu-engine-graphics = Grafik
tab-gpu-engine-compute = Compute
tab-gpu-engine-video = Video
tab-gpu-engine-video-enhance = Videoverbesserung
tab-gpu-engine-copy = Kopieren
tab-gpu-engine-dma-copy = DMA-Kopie
tab-gpu-engine-encode = Kodierung
tab-gpu-engine-decode = Dekodierung
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Video (VCN)
tab-gpu-engine-video-uvd = Video (UVD)
tab-gpu-engine-encode-vce = Kodierung (VCE)
tab-gpu-engine-generic = Engine

### Memory Tab
tab-memory-title = Arbeitsspeicher
tab-memory-status-high = Hoch
tab-memory-status-critical = Kritisch
tab-memory-status-idle = Leerlauf
tab-memory-legend-used = Belegt
tab-memory-legend-cache = Cache
tab-memory-legend-free = Frei
tab-memory-label-active = Aktiv
tab-memory-label-inactive = Inaktiv
tab-memory-label-cached = Gecacht
tab-memory-label-buffers = Puffer
tab-memory-label-available = Verfügbar
tab-memory-label-usable-total = Nutzbar / Gesamt
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Geteilt
tab-memory-label-dirty = Geändert (Dirty)
tab-memory-slab-with-recl = { $total } ({ $recl } freig.)
tab-memory-slab-recl-only = { $recl } freig.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } Rückschr.)
tab-memory-section-history = RAM-Verlauf
tab-memory-history-peak = Spitze { $percent }
tab-memory-sampling-history = RAM-Verlauf wird erfasst…
tab-memory-section-zram = ZRAM-Komprimierung
tab-memory-zram-device-count =
    { $count ->
        [one] { $count } Gerät
       *[other] { $count } Geräte
    }
tab-memory-zram-disksize = Gerätegröße
tab-memory-zram-priority = Priorität
tab-memory-zram-uncompressed = Unkomprimiert
tab-memory-zram-compressed = Komprimiert
tab-memory-zram-allocator = Allokator
tab-memory-zram-ram-saved = Eingesparter RAM
tab-memory-zram-not-configured = ZRAM: Nicht konfiguriert
tab-memory-section-swap-and-zram = Swap & ZRAM
tab-memory-section-disk-swap = Festplatten-Swap
tab-memory-swap-total = Swap gesamt
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Datenträger
tab-memory-swap-not-configured = Nicht konfiguriert
tab-memory-swap-zram-only = Nur ZRAM
tab-memory-swap-empty-none = Auf diesem System sind weder Festplatten-Swap noch ZRAM-Geräte konfiguriert.
tab-memory-swap-empty-disk = Keine Swap-Datei oder Swap-Partition konfiguriert.
tab-memory-swap-priority-value = Prio { $priority }
tab-memory-system-swap = System-Swap
tab-memory-swap-kind-file = Datei
tab-memory-swap-kind-partition = Partition
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Swap
tab-memory-section-top-processes = Top-Speicherprozesse
tab-memory-processes-col-rss-ram = RSS / RAM
tab-memory-sampling-processes = Prozessspeicher wird erfasst…
tab-memory-process-unknown = [unbekannt]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = Die Host-Prozessspeicherliste ist in Flatpak isoliert.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Leiste
settings-tab-colors = Farben
settings-tab-sensors = Sensoren
settings-tab-alerts = Warnungen
settings-tab-general = Allgemein
settings-tab-top-bar-desc = Leistenelemente, Vorlagen und Klickverhalten der Leiste anpassen
settings-tab-colors-desc = Farbpaletten, modulspezifische RGBA-Farben und WCAG-Kontrast anpassen
settings-tab-sensors-desc = hwmon-Sensoraliase, ausgeblendete Sensoren, NICs und GPU-Abfragen konfigurieren
settings-tab-alerts-desc = Schwellenwert-Warnungen und Desktop-Benachrichtigungen konfigurieren
settings-tab-general-desc = Abfrageintervalle, Einheiten, Systemmonitor-Befehl und Konfigurationssicherung einstellen
settings-tab-selected-desc = Einstellungsbereich „{ $section }“, ausgewählt
settings-seconds-short = { $value } s

### Color & Hex Studio Widget
color-studio-default-theme-name = Eigenes Pulse-Design
color-studio-element-icon = Symbol
color-studio-element-primary-text = Primärtext
color-studio-element-secondary-text = Sekundärtext
color-studio-element-graph-stroke = Diagramm- / Ringlinie
color-studio-element-graph-fill = Diagrammfüllung + Deckkraft
color-studio-element-pill-bg = Element-Hintergrund
color-studio-element-pill-border = Element-Rahmen
color-studio-element-warn = Warnschwelle
color-studio-element-critical = Kritische Schwelle
color-studio-element-short-icon = Symbol
color-studio-element-short-primary-text = Primärtext
color-studio-element-short-secondary-text = Sekundärtext
color-studio-element-short-graph-stroke = Diagrammlinie
color-studio-element-short-graph-fill = Füllung
color-studio-element-short-pill-bg = Elem.-HG
color-studio-element-short-pill-border = Elem.-Rahmen
color-studio-element-short-warn = Warn.
color-studio-element-short-critical = Kritisch
color-studio-target-global = Global · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = CPU
color-studio-module-gpu = GPU
color-studio-module-memory = RAM
color-studio-module-thermal = Temperatur
color-studio-module-fan = Lüfter
color-studio-module-storage = Datenträger
color-studio-module-network = Netzwerk
color-studio-module-battery = Akku
color-studio-stop-normal = Normal
color-studio-stop-warn = Warn.
color-studio-stop-critical = Kritisch
color-studio-stop-sub = Stufe { $stop } · { $hex }
color-studio-stop-name = Schwellenstufe „{ $stop }“
color-studio-stop-desc = Farbe der Stufe „{ $stop }“ für HSVA- und HEX-Bearbeitung auswählen
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Kontrast unter { $ratio }:1 auf dem aktiven COSMIC-Panel
color-studio-fix-contrast = Kontrast korrigieren
color-studio-fix-contrast-desc = Helligkeit oder Deckkraft anpassen, um den angestrebten WCAG-Kontrast zu erreichen
color-studio-fill-opacity-sub = Fülldeckkraft { $percent } % (übernimmt Linienfarbton)
color-studio-area-fill-opacity = Flächen-Deckkraft
color-studio-graph-fill-opacity-a11y = Diagramm-Fülldeckkraft
color-studio-graph-fill-opacity-desc = Deckkraft der Sparkline-Flächenfüllung in Prozent anpassen
color-studio-hex-placeholder = #RRGGBB oder #RRGGBBAA
color-studio-hex-hint = #RGB, #RGBA, #RRGGBB oder #RRGGBBAA eingeben
color-studio-hex-err-empty = HEX-Farbwert ist leer
color-studio-hex-err-prefix = HEX-Farbwert enthält unerwartete Leerzeichen oder doppeltes '#'
color-studio-hex-err-length = Ungültige HEX-Farblänge { $actual }; 3, 4, 6 oder 8 HEX-Ziffern erwartet
color-studio-hex-err-digit = Ungültige HEX-Ziffer '{ $ch }' an Position { $index }
color-studio-hex-apply-desc = Eingegebenen HEX-Farbwert anwenden
color-studio-hex-copy-desc = Aktiven HEX-Farbwert in die Zwischenablage kopieren
color-studio-paste = Einfügen
color-studio-hex-paste-desc = HEX-Farbwert aus der Zwischenablage einfügen
color-studio-channel-hue = Farbton
color-studio-channel-hue-desc = Farbtonwinkel in Grad
color-studio-channel-saturation = Sättigung
color-studio-channel-saturation-desc = Farbsättigung in Prozent
color-studio-channel-value = Helligkeit
color-studio-channel-value-desc = Farbhelligkeit in Prozent
color-studio-channel-alpha = Alpha
color-studio-channel-alpha-desc = Alpha-Deckkraft von 0 bis 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Farbmodus
color-studio-mode-solid = Einfarbig
color-studio-mode-solid-desc = Eine einzelne RGBA-Volltonfarbe bearbeiten
color-studio-mode-threshold = Schwellenwert
color-studio-mode-threshold-desc = Dynamische Farbstufen für Normal / Warnung / Kritisch bearbeiten
color-studio-transition = Übergang
color-studio-transition-step = Stufig
color-studio-transition-step-desc = Hart an Warn- und kritischen Schwellenwerten umschalten
color-studio-transition-smooth = Sanfter Verlauf
color-studio-transition-smooth-desc = Sanft zwischen den Stufen Normal, Warnung und Kritisch überblenden
color-studio-curated-swatches = Kuratierte Farbfelder
color-studio-recent-colors = Zuletzt verwendete Farben
color-studio-recent-empty = Übernommene HEX- oder Farbfeld-Farben erscheinen hier (max. 8)
color-studio-recent-swatch-name = Zuletzt { $index } ({ $hex })
color-studio-swatch-apply-desc = Farbfeld „{ $name }“ ({ $hex }) anwenden
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = COSMIC-Cyan
color-studio-swatch-teal = Petrol
color-studio-swatch-sapphire = Saphir
color-studio-swatch-indigo = Indigo
color-studio-swatch-amethyst = Amethyst
color-studio-swatch-rose = Rosé
color-studio-swatch-coral = Koralle
color-studio-swatch-amber = Bernstein
color-studio-swatch-emerald = Smaragd
color-studio-swatch-mint = Minze
color-studio-swatch-sky = Himmelblau
color-studio-swatch-lavender = Lavendel
color-studio-swatch-crimson = Karminrot
color-studio-swatch-gold = Gold
color-studio-swatch-lime = Limette
color-studio-swatch-cobalt = Kobalt
color-studio-swatch-slate = Schiefer
color-studio-swatch-graphite = Graphit
color-studio-swatch-charcoal = Anthrazit
color-studio-swatch-ink = Tinte
color-studio-swatch-frost = Frost
color-studio-swatch-cloud = Wolke
color-studio-swatch-glass-dark = Dunkelglas
color-studio-swatch-glass-light = Hellglas

### Settings: Colors Sub-Tab
settings-colors-palette-title = Farbpalette
settings-colors-live-dark-sync = Live-Dunkel-Sync
settings-colors-live-light-sync = Live-Hell-Sync
settings-colors-palette-apply-desc = Farbpalette „{ $palette }“ anwenden
settings-colors-contrast-title = Lesbarkeit & Kontrastschutz
settings-colors-contrast-auto-adjust = Automatisch für Hell/Dunkel-Lesbarkeit anpassen
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Min. Kontrast { $ratio }:1
settings-colors-min-contrast-preset-desc = Minimalen WCAG-Zielkontrast auf { $ratio }:1 festlegen
settings-colors-min-contrast-slider-name = Minimales WCAG-Kontrastverhältnis
settings-colors-min-contrast-slider-desc = Minimalen Zielkontrast von 1,0 bis 10,0 einstellen
settings-colors-overrides-active = Eigene globale oder Modul-Überschreibungen aktiv
settings-colors-overrides-clean = Alle Module nutzen unveränderte Palettenstandards
settings-colors-reset-all = Alle auf Palette zurücksetzen
settings-colors-reset-all-desc = Alle globalen und modulspezifischen Farb-Überschreibungen löschen
settings-colors-global-overrides-title = Globale Überschreibungen
settings-colors-custom-count = { $count } angepasst
settings-colors-module-overrides-title = Modul-Überschreibungen
settings-colors-modules-count = { $count ->
    [one] { $count } Modul
   *[other] { $count } Module
    }
settings-colors-module-overrides-name = Farb-Überschreibungen für { $module }
settings-colors-module-overrides-desc = Element-Farbüberschreibungen für { $module } ein- oder ausklappen
settings-colors-select-target-desc = { $target } zur Bearbeitung im Farbstudio auswählen
settings-colors-graph-fill-opacity = Diagramm-Fülldeckkraft
settings-colors-reset-global = Global zurücksetzen
settings-colors-reset-global-desc = Alle globalen Element-Überschreibungen löschen
settings-colors-reset-module = Auf Palette zurücksetzen
settings-colors-reset-module-desc = Farb-Überschreibungen für das Modul { $module } löschen
settings-colors-apply-all = { $element } auf alle anwenden
settings-colors-apply-all-desc = Aktive Elementfarbe global auf alle 8 Module anwenden
settings-colors-theme-share-title = Design teilen (RON / JSON)
settings-colors-theme-name-placeholder = Designname
settings-colors-bundle-format-desc = Designpaket-Format { $format } auswählen
settings-colors-bundle-export = Exportieren
settings-colors-bundle-export-desc = Teilbares RON- oder JSON-Designpaket erzeugen
settings-colors-bundle-copy-desc = Designpaket-Text in die Zwischenablage kopieren
settings-colors-bundle-paste-desc = Designpaket aus der Zwischenablage einfügen
settings-colors-bundle-import = Importieren
settings-colors-bundle-import-desc = Eingefügtes Designpaket prüfen und anwenden
settings-colors-bundle-payload-placeholder = RON- oder JSON-Designpaket einfügen…
settings-colors-bundle-hint = Export erzeugt portable RON- oder kompakte JSON-Pakete

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = Fehler
settings-top-bar-val-rpm = { $value } RPM
settings-top-bar-val-volts = { $value } V
settings-top-bar-val-amps = { $value } A
settings-top-bar-val-watts = { $value } W
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = { $enabled }/{ $total } ein
settings-top-bar-preview-title = Live-Vorschau der oberen Leiste
settings-top-bar-preview-hint = Interaktionsfreie Live-Vorschau im aktiven COSMIC-Paneldesign (scrollt bei Überbreite)
settings-top-bar-budget-title = Leistenplatz
settings-top-bar-budget-fits = { $used } / { $budget } px · Passt
settings-top-bar-budget-shed = { $requested } / { $budget } px · { $count } wegen Platzmangel ausgeblendet
settings-top-bar-budget-icon-fallback = Symbol-Fallback
settings-top-bar-budget-fallback-notice = Der verfügbare Leistenplatz ({ $budget } px) ist schmaler als das erste Element — Pulse zeigt eine kompakte Symbol-Schaltfläche.
settings-top-bar-budget-compact-tip = Leistenplatz voll — verschieben Sie wichtigere Module nach oben, nutzen Sie „Klein“ oder reduzieren Sie Zusatzwerte.
settings-top-bar-presets-title = Ein-Klick-Layoutvorlagen
settings-top-bar-preset-apply-desc = Leisten-Vorlage „{ $preset }“ anwenden
settings-top-bar-modules-title = Geordnete Leistenmodule
settings-top-bar-priority-hint = Reihenfolge bestimmt Priorität: obere Elemente behalten bei schmalem Panel zuerst Platz.
settings-top-bar-hidden-no-space = Ausgeblendet — kein Platz
settings-top-bar-items-count = { $count ->
    [one] { $count } Element
   *[other] { $count } Elemente
    }
settings-top-bar-close-module-picker = − Modulauswahl schließen
settings-top-bar-add-module = + Modul hinzufügen
settings-top-bar-add-module-desc = Inline-Auswahl zum Hinzufügen eines Telemetriemoduls ein-/ausblenden
settings-top-bar-close-sensor-picker = − Sensorauswahl schließen
settings-top-bar-add-sensor = + Eigener hwmon-Sensor
settings-top-bar-add-sensor-desc = Live-hwmon-Sensorauswahl zum Anheften eines eigenen Sensorelements ein-/ausblenden
settings-top-bar-add-separator = Trennzeichen hinzufügen:
settings-top-bar-sep-pipe = | Strich
settings-top-bar-sep-dot = · Punkt
settings-top-bar-sep-gap = Abstand
settings-top-bar-sep-pipe-append-desc = Senkrechten Trennstrich anfügen
settings-top-bar-sep-dot-append-desc = Zentrierten Trennpunkt anfügen
settings-top-bar-sep-gap-append-desc = Transparenten Abstand anfügen
settings-top-bar-modules-empty = Keine Module oder Trennzeichen konfiguriert. Wählen Sie eine Vorlage oder klicken Sie oben auf „+ Modul hinzufügen“.
settings-top-bar-pick-module-hint = Klicken Sie auf ein Modul oder Trennzeichen, um es anzufügen:
settings-top-bar-pick-cpu = + CPU
settings-top-bar-pick-cpu-desc = CPU-Telemetrieelement hinzufügen
settings-top-bar-pick-gpu = + GPU
settings-top-bar-pick-gpu-desc = GPU-Telemetrieelement hinzufügen
settings-top-bar-pick-memory = + RAM
settings-top-bar-pick-memory-desc = Arbeitsspeicher-Telemetrieelement hinzufügen
settings-top-bar-pick-fan = + Lüfter
settings-top-bar-pick-fan-desc = Lüfter-/Sensorelement hinzufügen
settings-top-bar-pick-storage = + Datenträger
settings-top-bar-pick-storage-desc = Datenträger-E/A-Element hinzufügen
settings-top-bar-pick-network = + Netzwerk
settings-top-bar-pick-network-desc = Netzwerkdurchsatz-Element hinzufügen
settings-top-bar-pick-battery = + Akku
settings-top-bar-pick-battery-desc = Akku-/Energieelement hinzufügen
settings-top-bar-pick-pipe = + | Strich
settings-top-bar-pick-pipe-desc = Senkrechten Trennstrich hinzufügen
settings-top-bar-pick-dot = + · Punkt
settings-top-bar-pick-dot-desc = Zentrierten Trennpunkt hinzufügen
settings-top-bar-pick-gap = + Abstand
settings-top-bar-pick-gap-desc = Transparenten Abstand hinzufügen
settings-top-bar-sensor-picker-title = Verfügbare hwmon-Sensoren
settings-top-bar-sensor-picker-sampling = hwmon-Chips werden erfasst… Langsame Bus-Sensoren (NVMe, SPD5118 DDR5, Lüfter) erscheinen in Kürze.
settings-common-not-detected = Nicht erkannt
settings-top-bar-sensor-picker-empty = Auf diesem System wurden keine hwmon-Sensoren erkannt.
settings-top-bar-sensor-picker-hint = Wählen Sie einen erkannten hwmon-Kanal als eigenes Element:
settings-top-bar-sensor-pinned = Angeheftet
settings-top-bar-sensor-add = + Hinzufügen
settings-top-bar-sensor-pin-desc = { $sensor } an die obere Leiste anheften
settings-top-bar-move-up-desc = Element in der oberen Leiste nach links / oben verschieben
settings-top-bar-move-down-desc = Element in der oberen Leiste nach rechts / unten verschieben
settings-top-bar-item-done = Fertig
settings-top-bar-item-edit = Bearbeiten
settings-top-bar-item-edit-desc = Detaillierte Teilfeld-Optionen ein- oder ausklappen
settings-top-bar-item-remove-desc = Dieses Element aus der oberen Leiste entfernen
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Pkg°
settings-top-bar-sub-max-temp = Max°
settings-top-bar-sub-ghz = GHz
settings-top-bar-sub-load = Last
settings-top-bar-sub-icon-only = Nur Symbol
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = W
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:Ausbl.
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Grafik
settings-top-bar-sub-avail = Verfügb.
settings-top-bar-sub-fastest-fan-pwm = Schnellster Lüfter · PWM %
settings-top-bar-sub-fastest-fan-rpm = Schnellster Lüfter RPM
settings-top-bar-sub-all-fans = Alle Lüfter
settings-top-bar-sub-two-line = 2-zeilig
settings-top-bar-sub-hide-below = { $parts } · Ausbl. <{ $kbs }K
settings-top-bar-sub-hide-below-only = Ausbl. <{ $kbs }K
settings-top-bar-sub-auto-hide-ac = Auto-Ausbl. Netz
settings-top-bar-sep-pipe-sub = Senkrechter Strich (|)
settings-top-bar-sep-dot-sub = Zentrierter Punkt (·)
settings-top-bar-sep-gap-sub = Transparenter Abstand
settings-top-bar-title-sensor-named = Sensor · { $label }
settings-top-bar-title-fan-max = Lüfter · Max. RPM
settings-top-bar-title-fan-all = Lüfter · Alle Lüfter
settings-top-bar-title-sep-pipe = Trennzeichen · Strich
settings-top-bar-title-sep-dot = Trennzeichen · Punkt
settings-top-bar-title-sep-gap = Trennzeichen · Abstand
settings-top-bar-visual-area = Fläche
settings-top-bar-visual-line = Linie
settings-top-bar-visual-ring = Ring
settings-top-bar-visual-bar = Balken
settings-top-bar-visual-cores = Kerne
settings-top-bar-visual-style = Inline-Grafikstil:
settings-top-bar-visual-set-desc = Inline-Grafik auf „{ $style }“ setzen
settings-top-bar-decimals = Dezimalstellen:
settings-top-bar-decimals-desc = { $count ->
    [one] { $count } Nachkommastelle anzeigen
   *[other] { $count } Nachkommastellen anzeigen
    }
settings-top-bar-field-label = Bezeichnung
settings-top-bar-field-prefix = { $label }:
settings-top-bar-clear = Leeren
settings-top-bar-clear-field-desc = { $label } leeren
settings-top-bar-toggle-icon = Symbol
settings-top-bar-toggle-usage = Auslastung %
settings-top-bar-toggle-percent = Prozent %
settings-top-bar-toggle-power = Leistung W
settings-top-bar-toggle-two-line = 2-zeilig
settings-top-bar-toggle-two-line-stack = 2-zeilig stapeln
settings-top-bar-quick-combos = Schnellkombis:
settings-top-bar-cpu-usage-only = Nur Auslastung
settings-top-bar-cpu-usage-only-desc = CPU-Auslastung in % ohne Temperatur oder Diagramm anzeigen
settings-top-bar-cpu-usage-temp = Auslastung + °C
settings-top-bar-cpu-usage-temp-desc = CPU-Auslastung in % und Package-Temperatur anzeigen
settings-top-bar-cpu-ghz-spark = GHz + Sparkline
settings-top-bar-cpu-ghz-spark-desc = CPU-Auslastung in %, Takt in GHz und Flächen-Sparkline anzeigen
settings-top-bar-cpu-icon-desc = CPU-Symbol umschalten
settings-top-bar-cpu-usage-desc = CPU-Auslastung in % umschalten
settings-top-bar-cpu-clock = Takt GHz
settings-top-bar-cpu-clock-desc = CPU-Taktfrequenz umschalten
settings-top-bar-cpu-load = Durchschn. Last
settings-top-bar-cpu-load-desc = 1-Minuten-Kernel-Last umschalten
settings-top-bar-cpu-stack-desc = Sekundäre CPU-Werte auf 2 Zeilen stapeln
settings-top-bar-cpu-temp-source = Temperaturquelle:
settings-top-bar-cpu-temp-off = Temp.: Aus
settings-top-bar-cpu-temp-off-desc = CPU-Temperatur ausblenden
settings-top-bar-cpu-temp-pkg = Paket
settings-top-bar-cpu-temp-pkg-desc = CPU-Package-Temperatur anzeigen (Hot-Tier-FD)
settings-top-bar-cpu-temp-max = Max. Kern
settings-top-bar-cpu-temp-max-desc = Wärmste einzelne Kerntemperatur anzeigen
settings-top-bar-cpu-label-placeholder = Optionales Präfix (z. B. CPU)
settings-top-bar-gpu-icon-desc = GPU-Symbol umschalten
settings-top-bar-gpu-usage-desc = GPU-Auslastung in % umschalten
settings-top-bar-gpu-temp = Temp.
settings-top-bar-gpu-temp-desc = GPU-Temperatur umschalten
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = VRAM-Belegung umschalten
settings-top-bar-gpu-power-desc = GPU-Leistungsaufnahme umschalten
settings-top-bar-gpu-clock = Takt
settings-top-bar-gpu-clock-desc = GPU-Grafiktakt umschalten
settings-top-bar-gpu-stack-desc = Sekundäre GPU-Werte stapeln
settings-top-bar-gpu-selector = GPU-Auswahl:
settings-top-bar-gpu-auto = Auto
settings-top-bar-gpu-auto-desc = Aktive dGPU bevorzugen, sonst auf iGPU zurückfallen
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Dedizierte GPU fixieren
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Integrierte GPU fixieren
settings-top-bar-gpu-both = Beide
settings-top-bar-gpu-both-desc = Sowohl dGPU als auch iGPU anzeigen
settings-top-bar-gpu-d3-label = D3cold-Ruheverhalten:
settings-top-bar-gpu-d3-zzz = Gedimmtes Zzz
settings-top-bar-gpu-d3-zzz-desc = Gedimmtes Zzz anzeigen, während die dGPU in D3cold ruht
settings-top-bar-gpu-d3-hide = Element ausblenden
settings-top-bar-gpu-d3-hide-desc = GPU-Element ausblenden, während die dGPU in D3cold ruht
settings-top-bar-gpu-d3-igpu = iGPU anzeigen
settings-top-bar-gpu-d3-igpu-desc = Auf iGPU-Telemetrie ausweichen, während die dGPU in D3cold ruht
settings-top-bar-gpu-label-placeholder = Optionales Präfix (z. B. GPU)
settings-top-bar-mem-format = RAM-Anzeigeformat:
settings-top-bar-mem-percent-desc = Belegten RAM in Prozent anzeigen
settings-top-bar-mem-used = Belegt
settings-top-bar-mem-used-desc = Belegte RAM-Menge anzeigen
settings-top-bar-mem-used-total = Belegt/Gesamt
settings-top-bar-mem-used-total-desc = Belegten/gesamten RAM anzeigen
settings-top-bar-mem-available = Verfügbar
settings-top-bar-mem-available-desc = Verfügbaren RAM anzeigen
settings-top-bar-mem-text-off = Text aus
settings-top-bar-mem-text-off-desc = Nur Symbol/Grafik ohne RAM-Text darstellen
settings-top-bar-mem-icon-desc = Arbeitsspeicher-Symbol umschalten
settings-top-bar-mem-swap = Swap
settings-top-bar-mem-swap-desc = Aktive Swap-Auslastung anzeigen
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = ZRAM-Komprimierungsverhältnis anzeigen
settings-top-bar-mem-stack-desc = Sekundäre Speicherwerte stapeln
settings-top-bar-mem-label-placeholder = Optionales Präfix (z. B. RAM)
settings-top-bar-fan-target = Sensorziel:
settings-top-bar-fan-fastest = Schnellster Lüfter
settings-top-bar-fan-fastest-desc = Drehzahl (RPM) des schnellsten erkannten Lüfters anzeigen
settings-top-bar-fan-all = Alle Lüfter
settings-top-bar-fan-all-desc = Alle erkannten Lüfterdrehzahlen anzeigen
settings-top-bar-fan-pick-sensor = Sensor wählen
settings-top-bar-fan-pick-sensor-desc = hwmon-Sensorauswahl zum Hinzufügen eines bestimmten Sensorelements öffnen
settings-top-bar-fan-bound-key = Gebundener Schlüssel: { $key } ({ $label })
settings-top-bar-fan-icon-desc = Lüfter-/Sensorsymbol umschalten
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = PWM-Tastgrad in Prozent anzeigen
settings-top-bar-fan-hide-zero = 0 RPM ausblenden
settings-top-bar-fan-hide-zero-desc = Element ausblenden, wenn die Lüfterdrehzahl 0 RPM beträgt
settings-top-bar-fan-stack-desc = Sekundären Messwert stapeln
settings-top-bar-fan-label-placeholder = Eigene Beschriftung (z. B. DIMM)
settings-top-bar-storage-icon-desc = Datenträger-Symbol umschalten
settings-top-bar-storage-read = Lesen
settings-top-bar-storage-read-desc = Lesedurchsatz des Datenträgers anzeigen
settings-top-bar-storage-write = Schreiben
settings-top-bar-storage-write-desc = Schreibdurchsatz des Datenträgers anzeigen
settings-top-bar-storage-mount-pct = Einhängepunkt %
settings-top-bar-storage-mount-pct-desc = Dateisystem-Belegung in % anzeigen
settings-top-bar-storage-stack = 2-zeilig L/S stapeln
settings-top-bar-storage-stack-desc = Lese- und Schreibraten untereinander stapeln
settings-top-bar-storage-mount = Einhängepunkt
settings-top-bar-storage-mount-placeholder = Einhängepfad (z. B. / oder /home)
settings-top-bar-storage-device = Gerät
settings-top-bar-storage-device-placeholder = Laufwerksfilter (leer = alle physischen)
settings-top-bar-storage-all-disks = Alle Laufwerke
settings-top-bar-storage-all-disks-desc = Alle physischen Laufwerke zusammenfassen
settings-top-bar-storage-filter-disk-desc = Datenträgerelement auf { $disk } filtern
settings-top-bar-storage-label-placeholder = Optionales Präfix (z. B. SSD)
settings-top-bar-net-layout = Richtungs-Layout:
settings-top-bar-net-two-line = ↓/↑ 2-zeilig
settings-top-bar-net-two-line-desc = Gestapelte 2-zeilige Download- und Upload-Raten anzeigen
settings-top-bar-net-down-only = Nur Download
settings-top-bar-net-down-only-desc = Nur Download-Rate (RX) anzeigen
settings-top-bar-net-up-only = Nur Upload
settings-top-bar-net-up-only-desc = Nur Upload-Rate (TX) anzeigen
settings-top-bar-net-icon-desc = Netzwerk-Symbol umschalten
settings-top-bar-net-down = Down ↓
settings-top-bar-net-down-desc = Download-Rate anzeigen
settings-top-bar-net-up = Up ↑
settings-top-bar-net-up-desc = Upload-Rate anzeigen
settings-top-bar-net-stack-desc = ↓- und ↑-Raten untereinander stapeln
settings-top-bar-net-wifi = WLAN-Signal %
settings-top-bar-net-wifi-desc = WLAN-Signalstärke in Prozent anzeigen (aktiviert WLAN-D-Bus-Abfrage)
settings-top-bar-net-auto-hide = Bei Leerlauf ausblenden
settings-top-bar-net-auto-hide-threshold = < { $kbs } KB/s
settings-top-bar-net-interface = Schnittstelle
settings-top-bar-net-interface-placeholder = NIC-Filter (leer = alle physischen)
settings-top-bar-net-all-phys = Alle phys.
settings-top-bar-net-all-phys-desc = Alle physischen NICs zusammenfassen
settings-top-bar-net-pin-nic-desc = NIC { $nic } anheften
settings-top-bar-net-label-placeholder = Optionales Präfix (z. B. NETZ)
settings-top-bar-battery-icon-desc = Akku-Symbol umschalten
settings-top-bar-battery-percent-desc = Ladestand in Prozent anzeigen
settings-top-bar-battery-power-desc = Lade-/Entladeleistung in Watt anzeigen
settings-top-bar-battery-eta = Restzeit
settings-top-bar-battery-eta-desc = Verbleibende Zeit bis voll/leer anzeigen
settings-top-bar-battery-hide-full = Bei vollem Netz ausblenden
settings-top-bar-battery-hide-full-desc = Akku-Element ausblenden, wenn voll geladen am Netzstrom
settings-top-bar-battery-stack-desc = Sekundären Akkuwert stapeln
settings-top-bar-battery-label-placeholder = Optionales Präfix (z. B. AKKU)
settings-top-bar-sep-style = Trennzeichen-Stil:
settings-top-bar-sep-pipe-desc = Dezente senkrechte Trennlinie anzeigen
settings-top-bar-sep-dot-desc = Dezenten zentrierten Punkt anzeigen
settings-top-bar-sep-gap-desc = Transparenten Abstand anzeigen
settings-top-bar-global-title = Globale Leistensteuerung
settings-top-bar-container-style = Container-Stil:
settings-top-bar-container-unified = Einheitlich
settings-top-bar-container-unified-desc = Eine gemeinsame Kapsel hinter allen Leistenelementen
settings-top-bar-container-individual = Einzeln
settings-top-bar-container-individual-desc = Eigene Kapsel um jedes Leistenelement
settings-top-bar-container-borderless = Rahmenlos
settings-top-bar-container-borderless-desc = Transparente Werte direkt auf dem COSMIC-Panel
settings-top-bar-corner-radius = Eckenradius
settings-top-bar-pill-padding = Innenabstand der Elemente
settings-top-bar-font-scale = Schriftgröße:
settings-top-bar-font-compact = Klein (0,88×)
settings-top-bar-font-compact-desc = Kompakte Typografie für die obere Leiste
settings-top-bar-font-default = Normal (1,0×)
settings-top-bar-font-default-desc = Standard-Typografie des COSMIC-Panels
settings-top-bar-font-large = Groß (1,15×)
settings-top-bar-font-large-desc = Gut lesbare vergrößerte Typografie
settings-top-bar-click-behavior = Klickverhalten auf der Leiste:
settings-top-bar-click-overview = Überblick öffnen
settings-top-bar-click-overview-desc = Ein Klick auf ein beliebiges Element öffnet das Überblick-Bento-Dashboard
settings-top-bar-click-jump = Zum Reiter springen
settings-top-bar-click-jump-desc = Ein Klick auf ein Element öffnet den zugehörigen Telemetrie-Reiter
settings-top-bar-click-jump-hint = Ein Klick auf ein Element springt direkt zum passenden Reiter (CPU, GPU, RAM usw.)
settings-top-bar-click-overview-hint = Ein Klick auf ein beliebiges Element öffnet das einheitliche Überblick-Bento-Dashboard

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Sensoren oder NICs filtern…
settings-sensors-clear = Leeren
settings-sensors-clear-search-desc = Sensor-Suchfilter leeren
settings-sensors-search-summary = Anzeige: { $matching } von { $total } { $total ->
    [one] hwmon-Sensor
   *[other] hwmon-Sensoren
    } · { $nics } { $nics ->
    [one] Schnittstelle
   *[other] Schnittstellen
    }
settings-sensors-probes-title = Hardware- & GPU-Telemetrie
settings-sensors-rtd3-title = NVIDIA-RTD3-D3cold-Ruhezustandsschutz
settings-sensors-rtd3-desc = Prüft PCI-runtime_status vor NVML-Aufrufen und drosselt Leerlauf-Abfragen nach 3× 0 %-Messungen auf 15 s.
settings-sensors-fdinfo-title = DRM-GPU-Engine-Auslastung (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Optionales Engine-Profiling über /proc/<pid>/fdinfo derselben UID bei geöffnetem GPU-Reiter.
settings-sensors-fdinfo-desc-native = Optionale Intel/DRM-Engine-Aufschlüsselung über /proc/<pid>/fdinfo derselben UID (nur bei geöffnetem GPU-Reiter aktiv; Flatpak-Sandboxes isolieren Host-PIDs).
settings-sensors-flatpak-fdinfo-warning = Flatpak-Sandbox erkannt: Host-PID-Namensräume sind isoliert, sodass fdinfo nur Prozesse innerhalb dieser Sandbox prüft.
settings-sensors-nics-title = Netzwerkschnittstellen
settings-sensors-nics-empty = Keine Netzwerkschnittstellen erkannt.
settings-sensors-nics-detected = { $count } erkannt
settings-sensors-show-virtual-nics = Virtuelle & Container-NICs anzeigen (lo, docker, veth)
settings-sensors-show-vpn-nics = VPN-Tunnel anzeigen (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = Warte auf erste Telemetrie-Momentaufnahme zur Auflistung der Schnittstellen…
settings-sensors-nics-no-match = Keine Netzwerkschnittstellen entsprechen dem aktuellen Filter.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Virtuell
settings-sensors-nic-cat-physical = Physisch
settings-sensors-nic-cat-saved = Gespeichert
settings-sensors-link-up = Aktiv
settings-sensors-link-down = Inaktiv
settings-sensors-link-dormant = Ruhend
settings-sensors-link-offline = Offline
settings-sensors-hidden = Ausgeblendet
settings-sensors-visible = Sichtbar
settings-sensors-nic-show-desc = { $nic } in der Netzwerkdiagnose anzeigen
settings-sensors-nic-hide-desc = { $nic } in der Netzwerkdiagnose ausblenden
settings-sensors-hwmon-title = Hardware-Sensoren (hwmon)
settings-sensors-hwmon-sampling = hwmon-Sensorbaum wird erfasst… Sensoren erscheinen in Kürze.
settings-sensors-hwmon-empty = Auf diesem System wurden keine hwmon-Sensorkanäle erkannt.
settings-sensors-hwmon-no-match = Keine hwmon-Sensoren entsprechen dem aktuellen Suchfilter.
settings-sensors-channel-count = { $count } Kan.
settings-sensors-fault = Fehler
settings-sensors-badge-aliased = Alias
settings-sensors-val-rpm = { $value } RPM
settings-sensors-val-volts = { $value } V
settings-sensors-val-amps = { $value } A
settings-sensors-val-watts = { $value } W
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Eigener Alias…
settings-sensors-alias-save-desc = Eigenen Sensor-Alias speichern
settings-sensors-alias-clear-desc = Sensor-Alias auf Hardware-Bezeichnung zurücksetzen
settings-sensors-action-alias = Alias
settings-sensors-action-alias-desc = { $sensor } umbenennen
settings-sensors-action-reset-alias = Alias zurücksetzen
settings-sensors-action-reset-alias-desc = Eigenen Alias für { $sensor } entfernen
settings-sensors-action-show = Einblenden
settings-sensors-action-hide = Ausblenden
settings-sensors-action-show-desc = { $sensor } im Sensoren-Reiter einblenden
settings-sensors-action-hide-desc = { $sensor } im Sensoren-Reiter ausblenden
settings-sensors-action-pinned = Angeheftet
settings-sensors-action-pin = An Leiste anheften
settings-sensors-action-unpin-desc = { $sensor } von der oberen COSMIC-Leiste lösen
settings-sensors-action-pin-desc = { $sensor } an die obere COSMIC-Leiste anheften
settings-sensors-offline-title = Gespeicherte Offline-Sensoren
settings-sensors-action-unhide = Einblenden
settings-sensors-action-unhide-key-desc = { $sensor } einblenden

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Desktop-Warnungen
settings-alerts-status-off = Aus
settings-alerts-enable-title = Desktop-Warnbenachrichtigungen aktivieren
settings-alerts-enable-desc = Versand über das berechtigungsfreie XDG-Portal (org.freedesktop.portal.Notification) mit sauberem Fallback auf org.freedesktop.Notifications.
settings-alerts-test-prompt = Live-Zustellung über COSMIC-Portal / Benachrichtigungen prüfen:
settings-alerts-send-test = Testwarnung senden
settings-alerts-send-test-desc = Jetzt eine Test-Desktopbenachrichtigung senden
settings-alerts-cooldown = Abklingzeit für Benachrichtigungen
settings-alerts-builtin-title = Schwellenwert-Regeln pro Messgröße
settings-alerts-rule-cpu-usage = CPU-Auslastung
settings-alerts-rule-cpu-temp = CPU-Package-Temperatur
settings-alerts-rule-gpu-usage = GPU-Auslastung
settings-alerts-rule-gpu-temp = GPU-Temperatur
settings-alerts-rule-memory-usage = Arbeitsspeicher-Auslastung
settings-alerts-rule-swap-usage = Swap-Auslastung
settings-alerts-rule-disk-usage = Datenträger-Belegung
settings-alerts-rule-battery-low = Niedriger Akkustand (Entladen)
settings-alerts-custom-title = Eigene Sensorschwellen (NVMe / DIMM / hwmon)
settings-alerts-rule-count = { $count ->
    [one] { $count } Regel
   *[other] { $count } Regeln
    }
settings-alerts-waiting-snapshot = Warte auf hwmon-Momentaufnahme zur Erkennung von NVMe-, DIMM- und Lüftersensoren…
settings-alerts-no-hwmon-detected = Auf diesem System wurden keine hwmon-Sensoren erkannt.
settings-alerts-all-configured = Alle erkannten sichtbaren hwmon-Sensoren haben bereits eigene Warnregeln.
settings-alerts-no-custom-rules = Noch keine eigenen hwmon-Sensorregeln konfiguriert.
settings-alerts-quick-select-label = Schnellauswahl für NVMe- & DIMM-Temperatursensoren:
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = { $sensor } für eigene Warnregel auswählen
settings-alerts-add-sensor-rule = Sensorregel hinzufügen
settings-alerts-add-sensor-rule-desc = Schwellenwert-Warnregel für { $sensor } hinzufügen
settings-alerts-remove = Entfernen
settings-alerts-remove-desc = Warnregel für { $rule } entfernen
settings-alerts-bound-warn = Warn.
settings-alerts-bound-crit = Krit.
settings-alerts-decrease-desc = Schwellenwert „{ $bound }“ verringern
settings-alerts-increase-desc = Schwellenwert „{ $bound }“ erhöhen
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } RPM
settings-alerts-val-watts = { $value } W

### Settings: General Sub-Tab
settings-general-polling-title = Abfrage- & Cache-Intervalle
settings-general-closed-poll = Geschlossenes Popup (Obere Leiste)
settings-general-open-poll = Geöffnetes Popup (Dashboard)
settings-general-smart-ttl = SMART-Zustands-Cache (TTL)
settings-general-polling-hint = Längere Intervalle im geschlossenen Zustand reduzieren Aufwachvorgänge; SMART-Abfragen über UDisks2 laufen nur bei geöffneter Übersicht oder aktivem Laufw.-Reiter.
settings-general-units-title = Anzeigeeinheiten
settings-general-units-temp = Temperatur
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Grad Celsius verwenden
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Grad Fahrenheit verwenden
settings-general-units-size = Datenträger & Speicher
settings-general-unit-iec = IEC GiB
settings-general-unit-iec-desc = Binäre IEC-Präfixe verwenden (KiB, MiB, GiB)
settings-general-unit-si = SI GB
settings-general-unit-si-desc = Dezimale SI-Präfixe verwenden (kB, MB, GB)
settings-general-units-net = Netzwerkdurchsatz
settings-general-unit-bytes-per-sec = B/s (MB/s)
settings-general-unit-bytes-per-sec-desc = Netzwerkdurchsatz in Bytes pro Sekunde anzeigen
settings-general-unit-bits-per-sec = bit/s (Mbit/s)
settings-general-unit-bits-per-sec-desc = Netzwerkdurchsatz in Bits pro Sekunde anzeigen
settings-general-unit-compact = Kompakt
settings-general-unit-compact-desc = Ultrakompakte Einheit für Netzwerkraten anzeigen
settings-general-sysmon-title = Externer Systemmonitor
settings-general-sysmon-apply-desc = Eigenen Systemmonitor-Befehl speichern
settings-general-sysmon-default-desc = Entwurf leeren, um Befehl auf cosmic-monitor zurückzusetzen
settings-general-sysmon-active = Aktiver Befehl: { $command }
settings-general-sysmon-draft = Aktiv: { $command } (ungespeicherter Entwurf — „Anwenden“ klicken)
settings-general-sysmon-hint-flatpak = Wird beim Klick in der Fußzeile via flatpak-spawn --host gestartet. Leer lassen und „Anwenden“ klicken, um cosmic-monitor wiederherzustellen.
settings-general-sysmon-hint-native = Wird beim Klick in der Fußzeile gestartet (durch Leerzeichen getrennte Argumente, ohne Shell). Leer lassen und „Anwenden“ klicken, um cosmic-monitor wiederherzustellen.
settings-general-backup-title = Konfigurationssicherung & Zurücksetzen
settings-general-schema-badge = v1 RON
settings-general-export-config = Vollständige Konfig. exportieren (RON)
settings-general-export-config-desc = Gesamte PulseConfig als lesbaren RON-Text serialisieren
settings-general-copy-config-desc = Exportierte RON-Konfiguration in die Zwischenablage kopieren
settings-general-reset-confirm-prompt = Alle Pulse-Einstellungen, Paletten und Warnungen zurücksetzen?
settings-general-reset-confirm = Zurücksetzen bestätigen
settings-general-reset-confirm-desc = Zurücksetzen aller Pulse-Einstellungen auf Werkseinstellungen bestätigen
settings-general-reset-cancel-desc = Zurücksetzen auf Standardwerte abbrechen
settings-general-reset-hint = Werkseinstellungen wiederherstellen (fragt zuvor nach Bestätigung).
settings-general-reset-defaults = Auf Standard zurücksetzen
settings-general-reset-defaults-desc = Bestätigung zum Zurücksetzen aller Pulse-Einstellungen aktivieren

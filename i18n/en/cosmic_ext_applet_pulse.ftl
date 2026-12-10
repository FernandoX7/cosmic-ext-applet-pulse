# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-na = N/A
common-unknown = Unknown
common-none = None
common-enabled = Enabled
common-disabled = Disabled
common-active = Active
common-paused = Paused
common-pause = Pause
common-resume = Resume
common-close = Close
common-reset = Reset
common-apply = Apply
common-cancel = Cancel
common-save = Save
common-refresh = Refresh
common-copy = Copy
common-default = Default
common-custom = Custom

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA Large
contrast-low = Low

### Color Palettes
palette-system-native = System Native (Live Accent)
palette-teal-amber = Teal & Amber
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Thermal Heatmap
palette-monochrome = Monochrome
palette-cyberpunk-neon = Cyberpunk Neon

### Top-Bar Item Categories
item-category-cpu = CPU
item-category-gpu = GPU
item-category-memory = Memory
item-category-fan-sensor = Fan / Sensor
item-category-storage = Storage
item-category-network = Network
item-category-battery = Battery
item-category-separator = Separator

### Top-Bar Layout Presets
preset-minimalist = Minimalist
preset-performance-pro = Performance Pro
preset-thermal-watcher = Thermal Watcher
preset-power-bar = Power Bar
preset-micro-rings-only = Micro Rings Only

### Flatpak Sandbox Notice
sandbox-flatpak-headline = Isolated inside Flatpak — use System Monitor or the native `.deb` for full host process/mount inspection
sandbox-open-system-monitor = Open System Monitor
sandbox-open-system-monitor-desc = Launch COSMIC System Monitor on the host for full process and mount inspection

### Popover Shell, Header & Footer
popup-sampling-telemetry = Sampling telemetry…

header-tab-overview = Overview
header-tab-cpu = CPU
header-tab-gpu = GPU
header-tab-fans = Fans
header-tab-storage = Storage
header-tab-memory = Memory
header-tab-net = Net
header-tab-power = Power
header-tab-desc-selected = { $label } tab, selected
header-tab-desc-switch = Switch to { $label } tab

header-power-profile-performance = Performance
header-power-profile-balanced = Balanced
header-power-profile-battery = Battery

header-pause-name = Pause live telemetry
header-pause-desc = Freeze live telemetry updates and graphs in the popover
header-pause-tooltip = Pause live telemetry updates
header-pause-resume-name = Resume live telemetry
header-pause-resume-desc = Telemetry updates are frozen; activate to resume live polling
header-pause-resume-tooltip = Telemetry paused — click to resume

header-settings-name = Settings
header-settings-desc = Open Pulse settings
header-settings-desc-active = Pulse settings, selected
header-settings-tooltip = Pulse settings
header-settings-tooltip-active = Settings (active)

header-close-name = Close Pulse
header-close-desc = Close Pulse popover
header-close-tooltip = Close popover

footer-customize-top-bar = Customize Top Bar
footer-customize-top-bar-desc = Open Pulse Settings to customize top-bar pills and layout presets
footer-system-monitor = System Monitor
footer-system-monitor-desc = Launch COSMIC System Monitor

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (all pills hidden)
panel-fallback-name = Pulse hardware monitor
panel-pill-desc-selected = Selected; press to close Pulse popover
panel-pill-desc-open-close = Pulse popover open; press to close
panel-pill-desc-switch-tab = Switch Pulse popover tab
panel-pill-desc-open = Open Pulse popover
panel-a11y-telemetry = { $prefix } telemetry
panel-a11y-disabled = { $prefix } disabled
panel-pill-cpu = CPU
panel-pill-gpu = GPU
panel-pill-memory = Memory
panel-pill-sensor = Sensor
panel-pill-fan = Fan
panel-pill-storage = Storage
panel-pill-network = Network
panel-pill-battery = Battery
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Pasted theme bundle — click Import to apply
applet-clipboard-empty = Clipboard is empty or unavailable
applet-copied-hex = Copied { $hex } to clipboard
applet-custom-theme-name = Custom Pulse Theme
applet-exported-theme-bundle = Exported theme bundle
applet-copied-theme-bundle = Copied theme bundle to clipboard
applet-imported-theme-bundle = Imported and applied theme bundle
applet-sent-test-alert = Sent test alert via { $backend }
applet-sysmon-invalid-chars = System monitor command cannot contain NUL or newline characters
applet-sysmon-set = System monitor command set to { $command }
applet-exported-config = Exported full v1 RON configuration
applet-export-config-failed = Failed to export configuration: { $error }
applet-copied-config = Copied full RON configuration to clipboard
applet-reset-defaults-done = Reset all Pulse settings to defaults

### Desktop Alerts & Notifications
alerts-backend-portal = XDG Portal (org.freedesktop.portal.Notification)
alerts-backend-fdo = Desktop Notifications (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse: High CPU Usage
alerts-cpu-usage-warn-body = CPU utilization reached { $usage }% (warning ≥ { $threshold }%)
alerts-cpu-usage-critical-title = Pulse: Critical CPU Usage
alerts-cpu-usage-critical-body = CPU utilization reached { $usage }% (critical ≥ { $threshold }%)
alerts-cpu-temp-warn-title = Pulse: High CPU Temperature
alerts-cpu-temp-critical-title = Pulse: Critical CPU Temperature
alerts-cpu-temp-body = CPU package temperature is { $current } (threshold ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse: High GPU Usage
alerts-gpu-usage-warn-body = GPU utilization reached { $usage }% (warning ≥ { $threshold }%)
alerts-gpu-usage-critical-title = Pulse: Critical GPU Usage
alerts-gpu-usage-critical-body = GPU utilization reached { $usage }% (critical ≥ { $threshold }%)
alerts-gpu-temp-warn-title = Pulse: High GPU Temperature
alerts-gpu-temp-critical-title = Pulse: Critical GPU Temperature
alerts-gpu-temp-body = GPU temperature is { $current } (threshold ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse: High Memory Usage
alerts-memory-usage-warn-body = RAM usage reached { $usage }% (warning ≥ { $threshold }%)
alerts-memory-usage-critical-title = Pulse: Critical Memory Usage
alerts-memory-usage-critical-body = RAM usage reached { $usage }% (critical ≥ { $threshold }%)
alerts-swap-usage-warn-title = Pulse: High Swap Usage
alerts-swap-usage-warn-body = Swap usage reached { $usage }% (warning ≥ { $threshold }%)
alerts-swap-usage-critical-title = Pulse: Critical Swap Usage
alerts-swap-usage-critical-body = Swap usage reached { $usage }% (critical ≥ { $threshold }%)
alerts-disk-usage-warn-title = Pulse: High Disk Usage
alerts-disk-usage-warn-body = Filesystem { $mount } is { $usage }% full (warning ≥ { $threshold }%)
alerts-disk-usage-critical-title = Pulse: Critical Disk Usage
alerts-disk-usage-critical-body = Filesystem { $mount } is { $usage }% full (critical ≥ { $threshold }%)
alerts-battery-low-warn-title = Pulse: Low Battery
alerts-battery-low-warn-body = Battery { $battery } at { $percent }% remaining (warning ≤ { $threshold }%)
alerts-battery-low-critical-title = Pulse: Critical Battery Level
alerts-battery-low-critical-body = Battery { $battery } at { $percent }% remaining (critical ≤ { $threshold }%)
alerts-sensor-warn-title = Pulse: High Sensor Alert — { $label }
alerts-sensor-critical-title = Pulse: Critical Sensor Alert — { $label }
alerts-sensor-default-title = Pulse: Alert Sensor Alert — { $label }
alerts-sensor-body = { $label } reached { $current } (threshold ≥ { $threshold })
alerts-test-title = Pulse Test Alert
alerts-test-mode-enabled = enabled
alerts-test-mode-preview = preview
alerts-test-body = Desktop alerts { $mode } · { $count } active rule(s) · Cooldown { $cooldown }s
alerts-err-both-failed = Portal failed ({ $portal }); desktop notifications failed ({ $fdo })
alerts-err-dbus-timeout = Session D-Bus connect timed out
alerts-err-dbus-connect = Session D-Bus connect error: { $error }
alerts-err-portal-timeout = Portal notification call timed out
alerts-err-fdo-timeout = Desktop notification call timed out

# === Overview Cards ===
overview-severity-warn = warning
overview-severity-critical = critical

## Overview: CPU Card
overview-cpu-title = CPU
overview-cpu-sampling-cores = Sampling cores…
overview-cpu-fallback-model = Processor
overview-cpu-avg-freq = avg { $freq }
overview-cpu-load-avg = load { $load }
overview-cpu-sampling = sampling…
overview-cpu-cores-compact = { $total }c
overview-cpu-cores-online-compact = { $online }/{ $total }c
overview-cpu-a11y-name = CPU summary card
overview-cpu-a11y-utilization = { $model }, { $usage } utilization
overview-cpu-a11y-package-temp = { $temp } package
overview-cpu-a11y-peak-freq = peak { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [one] { $count } core
       *[other] { $count } cores
    }
overview-cpu-a11y-cores-online = { $online } of { $total } cores online
overview-cpu-a11y-desc = { $summary }. Open detailed CPU tab.

## Overview: GPU Card
overview-gpu-title = GPU
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Waking…
overview-gpu-status-sleeping-d3 = Sleeping (D3)
overview-gpu-status-standby = Standby
overview-gpu-status-resuming = Resuming…
overview-gpu-runtime-pm = Runtime PM
overview-gpu-no-supported = No supported GPU
overview-gpu-none-detected = None detected
overview-gpu-unavailable = Unavailable
overview-gpu-drm-title = { $vendor } GPU
overview-gpu-drm-title-driver = { $vendor } GPU · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = { $vendor } iGPU
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = max { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Clocks
overview-gpu-footer-clock-range = Clock range
overview-gpu-footer-max-clock = Max clock
overview-gpu-footer-driver = Driver
overview-gpu-a11y-name = GPU summary card
overview-gpu-a11y-name-named = GPU summary: { $name }
overview-gpu-a11y-none = No supported GPUs detected. Open GPU tab.
overview-gpu-a11y-active-nvidia = { $name } active at { $usage }, { $temp }, { $power }, VRAM { $vram }. Open GPU tab.
overview-gpu-a11y-active-nvidia-hybrid = { $name } active at { $usage }, { $temp }, { $power }, VRAM { $vram }; { $companion } { $companion_status }. Open GPU tab.
overview-gpu-a11y-state-waking-d3 = waking from D3
overview-gpu-a11y-state-sleeping-d3 = sleeping in D3
overview-gpu-a11y-dormant = { $name } { $state }. Open GPU tab.
overview-gpu-a11y-dormant-hybrid = { $name } { $state }; { $igpu } at { $value }. Open GPU tab.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state }; { $igpu } at { $value }, { $detail }. Open GPU tab.
overview-gpu-a11y-active-drm = { $name } active at { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. Open GPU tab.

## Overview: Memory Card
overview-memory-title = Memory
overview-memory-zram = ZRAM
overview-memory-swap = Swap
overview-memory-swapfile = Swapfile
overview-memory-swap-partition = Swap Part
overview-memory-disk-swap = Disk Swap
overview-memory-legend-active = Active
overview-memory-legend-cache = Cache
overview-memory-legend-free = Free
overview-memory-status-off = Off
overview-memory-status-idle = Idle
overview-memory-status-no-swap = No swap
overview-memory-status-zram-only = ZRAM only
overview-memory-status-high = High
overview-memory-status-crit = Crit
overview-memory-a11y-name = Memory summary card
overview-memory-a11y-sampling = Memory telemetry sampling. Open detailed Memory tab.
overview-memory-a11y-ram = RAM { $percent }, { $used_of_total } active, { $cache } cache, { $free } free.
overview-memory-a11y-zram-compressed = ZRAM { $orig } ({ $compr } compressed, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM idle.
overview-memory-a11y-no-swap = No swap configured.
overview-memory-a11y-zram-only = ZRAM only, no disk swap.
overview-memory-a11y-disk-swap-idle = { $label } idle ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Open detailed Memory tab.

## Overview: Storage Card
overview-storage-title = Storage
overview-storage-flatpak-sandbox-note = Host mount capacity hidden in Flatpak sandbox
overview-storage-mounts-unavailable-note = Mounted filesystem capacities unavailable
overview-storage-smart-ok = SMART OK
overview-storage-smart-warn = SMART WARN
overview-storage-read-only-badge = RO
overview-storage-wear = Wear { $percent }%
overview-storage-fallback-drive = Drive
overview-storage-empty = No storage devices or mounts detected
overview-storage-empty-flatpak = No UDisks2 or block drives detected
overview-storage-more-mounts =
    { $count ->
        [one] +{ $count } more mount in Storage tab
       *[other] +{ $count } more mounts in Storage tab
    }
overview-storage-a11y-name = Storage
overview-storage-a11y-io = Aggregate I/O { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [one] { $count } mounted filesystem, highest { $percent } on { $mount }.
       *[other] { $count } mounted filesystems, highest { $percent } on { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [one] { $count } drive via UDisks2.
       *[other] { $count } drives via UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Warning threshold active.
overview-storage-a11y-critical = Critical storage alert active.
overview-storage-a11y-open-tab = Open Storage tab.

## Overview: Fans & Thermals Card
overview-fans-title = Fans & Thermals
overview-fans-badge-crit = Crit
overview-fans-badge-warn = Warn
overview-fans-unit-rpm = RPM
overview-fans-passive-no-fans = Passive / No fans
overview-fans-all-hidden = All fans hidden
overview-fans-overflow = +{ $count } more · max { $max_rpm } RPM
overview-fans-no-board-thermals = No board thermals
overview-fans-thermals-hidden = Thermals hidden
overview-fans-fallback-fan = Fan { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = Wi-Fi
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Board
overview-fans-thermal-battery = Battery
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Fans and Thermals summary card
overview-fans-a11y-passive = Passive cooling, no fans detected
overview-fans-a11y-all-hidden = All detected fans hidden
overview-fans-a11y-fan-item = { $label } { $rpm } RPM
overview-fans-a11y-fan-overflow = +{ $count } more (max { $max_rpm } RPM)
overview-fans-a11y-fans-list = Fans: { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp } warning
overview-fans-a11y-thermal-item-critical = { $label } { $temp } critical
overview-fans-a11y-thermals-list = Thermals: { $items }
overview-fans-a11y-open-tab = Open detailed Fans and Sensors tab
overview-fans-a11y-open-tab-warn = Warning thermal threshold exceeded; open Fans and Sensors tab
overview-fans-a11y-open-tab-critical = Critical thermal threshold exceeded; open Fans and Sensors tab

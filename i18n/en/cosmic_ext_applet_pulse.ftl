# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Unknown
common-none = None
common-enabled = Enabled
common-disabled = Disabled
common-active = Active
common-paused = Paused
common-pause = Pause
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
header-tab-fans = Sensors
header-tab-storage = Storage
header-tab-memory = Memory
header-tab-net = Net
header-tab-power = Power
header-tab-desc-selected = { $label } tab, selected
header-tab-desc-switch = Switch to { $label } tab

header-power-profile-performance = Performance
header-power-profile-balanced = Balanced
header-power-profile-battery = Battery
header-power-profile-power-saver = Power Saver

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
footer-system-monitor-custom-desc = Launch { $cmd }
footer-back-overview-desc = Return to the Overview dashboard
footer-net-offline = Offline
footer-net-strip-desc = Open the Network detail tab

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
applet-theme-bundle-err-too-large = Theme bundle size { $bytes } bytes exceeds maximum { $max } bytes
applet-theme-bundle-err-schema = Unsupported theme bundle schema version { $version } (supported: { $supported })
applet-theme-bundle-err-invalid-name = Invalid theme bundle name: { $reason }
applet-theme-bundle-err-invalid-author = Invalid theme bundle author: { $reason }
applet-theme-bundle-err-invalid-contrast = Invalid minimum contrast ratio { $value }; expected finite value in [1.0, 21.0]
applet-theme-bundle-err-invalid-alpha = Invalid alpha for '{ $field }': { $value }; expected finite value in [0.0, 1.0]
applet-theme-bundle-err-ron-encode = Failed to encode RON theme bundle: { $error }
applet-theme-bundle-err-ron-decode = Failed to decode RON theme bundle: { $error }
applet-theme-bundle-err-json-encode = Failed to encode JSON theme bundle: { $error }
applet-theme-bundle-err-json-decode = Failed to decode JSON theme bundle: { $error }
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
overview-cpu-load-5m = 5m { $load }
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
overview-gpu-software-display = Software Display
overview-gpu-wakes-on-demand = Wakes on demand
overview-gpu-clock-bar-label = GT Clock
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
overview-memory-zswap = Zswap
overview-memory-swap = Swap
overview-memory-swapfile = Swapfile
overview-memory-swap-partition = Swap Part
overview-memory-disk-swap = Disk Swap
overview-memory-legend-active = Used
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
overview-fans-passive-no-fans = No fan sensors
overview-fans-vm-empty-title = No thermal or fan sensors
overview-fans-vm-empty-sub = Hardware sensors unavailable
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

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Network
tab-net-empty-no-interfaces-title = No Network Interfaces
tab-net-empty-no-interfaces-subtitle = No network interfaces were detected on this host.
tab-net-empty-filtered-title = All Interfaces Hidden
tab-net-empty-filtered-both = { $virtual_count } virtual and { $vpn_count } VPN interfaces are hidden. Use the filter buttons above to display them.
tab-net-empty-filtered-virtual = { $count ->
    [one] 1 virtual/container interface is hidden. Enable the Virtual filter above to display it.
   *[other] { $count } virtual/container interfaces are hidden. Enable the Virtual filter above to display them.
}
tab-net-empty-filtered-vpn = { $count ->
    [one] 1 VPN interface is hidden. Enable the VPN filter above to display it.
   *[other] { $count } VPN interfaces are hidden. Enable the VPN filter above to display them.
}
tab-net-empty-filtered-generic = All interfaces are currently hidden by active filters.
tab-net-link-up = Up
tab-net-link-lower-layer-down = No Carrier
tab-net-link-dormant = Dormant
tab-net-link-down = Down
tab-net-link-unknown = Unknown
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = Wi-Fi
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Bridge
tab-net-kind-virtual = Virtual
tab-net-kind-loopback = Loopback
tab-net-kind-other = Other
tab-net-summary-primary = Primary: { $name }
tab-net-summary-physical-up = { $active }/{ $total } physical up
tab-net-summary-no-physical = No physical NICs
tab-net-summary-phys-count = { $count } phys
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } virtual
tab-net-filter-virtual-count = Virtual ({ $count })
tab-net-filter-virtual-hidden = Virtual ({ $count } hidden)
tab-net-filter-virtual-a11y-empty = Toggle virtual and container interfaces (0 detected)
tab-net-filter-virtual-a11y-hide = { $count ->
    [one] Hide 1 virtual or container interface (lo, docker, bridges, veth)
   *[other] Hide { $count } virtual and container interfaces (lo, docker, bridges, veth)
}
tab-net-filter-virtual-a11y-show = { $count ->
    [one] Show 1 hidden virtual or container interface (lo, docker, bridges, veth)
   *[other] Show { $count } hidden virtual and container interfaces (lo, docker, bridges, veth)
}
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN ({ $count } hidden)
tab-net-filter-vpn-a11y-empty = Toggle VPN and Tailscale tunnel interfaces (0 detected)
tab-net-filter-vpn-a11y-hide = { $count ->
    [one] Hide 1 VPN and Tailscale tunnel interface
   *[other] Hide { $count } VPN and Tailscale tunnel interfaces
}
tab-net-filter-vpn-a11y-show = { $count ->
    [one] Show 1 hidden VPN and Tailscale tunnel interface
   *[other] Show { $count } hidden VPN and Tailscale tunnel interfaces
}
tab-net-sparkline-max = max { $ceiling }
tab-net-label-session = Session
tab-net-label-since-boot = Since boot
tab-net-errors-and-drops = Errors / Drops
tab-net-errors = Errors
tab-net-drops = Drops
tab-net-errors-drops-summary = Err ↓{ $rx_err } ↑{ $tx_err } · Drop ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Disconnected
tab-net-wifi-hidden = Hidden Network

### Power Tab
tab-power-desktop-empty-title = Desktop Power · No Battery Detected
tab-power-desktop-empty-online = AC Online — running on external mains power. System power profile and graphics status are shown below.
tab-power-desktop-empty-on-battery = Mains offline reported with no present battery detected. System power profile and graphics status are shown below.
tab-power-desktop-empty-unknown = AC Unknown — no system battery detected. System power profile and graphics status are shown below.
tab-power-ac-online = AC Online
tab-power-ac-on-battery = On Battery
tab-power-ac-unknown = AC Unknown
tab-power-battery-numbered = Battery { $index }
tab-power-battery-named = Battery · { $name }
tab-power-status-charging = Charging
tab-power-status-discharging = Discharging
tab-power-status-full = Full
tab-power-status-not-charging = Not Charging
tab-power-status-unknown = Unknown
tab-power-alert-critical = Critical battery level (≤ { $percent }%)
tab-power-alert-critical-charging = Critical battery level (≤ { $percent }%) · Charging
tab-power-alert-low = Low battery warning (≤ { $percent }%)
tab-power-alert-low-charging = Low battery warning (≤ { $percent }%) · Charging
tab-power-duration-under-min = <1m
tab-power-duration-over-99h = 99h+
tab-power-duration-hours-mins = { $hours }h { $mins }m
tab-power-duration-mins = { $mins }m
tab-power-eta-remaining = { $duration } remaining
tab-power-eta-until-full = { $duration } until full
tab-power-eta-fully-charged = Fully charged
tab-power-eta-not-charging-ac = Not charging (on AC)
tab-power-label-voltage-current = Voltage / Current
tab-power-label-stored-full = Stored / Full
tab-power-label-design-capacity = Design Capacity
tab-power-label-battery-health = Battery Health
tab-power-label-cycle-count = Cycle Count
tab-power-label-charge-thresholds = Charge Thresholds
tab-power-unavailable = Unavailable
tab-power-cycles-not-reported = Not reported
tab-power-cycles-not-reported-zero = Not reported (0)
tab-power-cycles-count = { $count ->
    [one] 1 cycle
   *[other] { $count } cycles
}
tab-power-thresholds-start-stop = Start { $start }% · Stop { $stop }%
tab-power-thresholds-start-only = Start { $start }%
tab-power-thresholds-stop-only = Stop { $stop }%
tab-power-thresholds-unsupported = Default / Unsupported
tab-power-section-system-power = System Power & Graphics
tab-power-badge-read-only = Read-only
tab-power-label-power-profile = Power Profile
tab-power-label-cpu-governor = CPU Governor
tab-power-label-cpu-epp = Energy Preference
tab-power-label-gpu-power = GPU Power Draw
tab-power-label-graphics-mode = Graphics Mode
tab-power-label-discrete-gpu = Discrete GPU
tab-power-profile-performance = Performance
tab-power-profile-balanced = Balanced
tab-power-profile-battery = Battery
tab-power-profile-power-saver = Power Saver
tab-power-gfx-integrated = Integrated
tab-power-gfx-hybrid = Hybrid
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Compute
tab-power-dgpu-powered-off = Powered Off
tab-power-dgpu-active = Active
tab-power-dgpu-suspended-d3cold = Suspended (D3cold)
tab-power-dgpu-transitioning = Transitioning
tab-power-dgpu-none-detected = None detected
tab-power-dgpu-nvidia-fallback = NVIDIA GPU · { $bdf }
tab-power-dgpu-vendor-fallback = { $vendor } GPU · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = No Hardware Sensors
tab-sensors-empty-no-sensors-subtitle = No readable Linux hwmon fan or sensor channels were detected on this system.
tab-sensors-empty-all-hidden-title = All Sensors Hidden
tab-sensors-empty-all-hidden-subtitle = { $count ->
    [one] The 1 detected hwmon sensor is currently hidden in your configuration.
   *[other] All { $count } detected hwmon sensors are currently hidden in your configuration.
}
tab-sensors-hidden-count = { $count ->
    [one] 1 sensor hidden by configuration
   *[other] { $count } sensors hidden by configuration
}
tab-sensors-section-fans = Fans
tab-sensors-fans-count = { $count ->
    [one] 1 fan
   *[other] { $count } fans
}
tab-sensors-fan-numbered = Fan { $index }
tab-sensors-fan-pwm = PWM { $percent }%
tab-sensors-fan-max = max { $rpm }
tab-sensors-fan-target = target { $rpm } RPM
tab-sensors-fan-tachometer = Tachometer
tab-sensors-chip-sensor-count = { $count ->
    [one] 1 sensor
   *[other] { $count } sensors
}
tab-sensors-badge-crit = Crit
tab-sensors-badge-warn = Warn
tab-sensors-badge-fault = Fault
tab-sensors-pin = Pin
tab-sensors-pinned = Pinned
tab-sensors-pin-a11y = Pin { $label } to top bar
tab-sensors-unpin-a11y = Unpin { $label } from top bar
tab-sensors-tag-fan = Fan
tab-sensors-tag-cpu = CPU
tab-sensors-tag-gpu = GPU
tab-sensors-tag-ddr5 = DDR5
tab-sensors-tag-ram = RAM
tab-sensors-tag-nvme = NVMe
tab-sensors-tag-drive = Drive
tab-sensors-tag-wifi = Wi-Fi
tab-sensors-tag-nic = NIC
tab-sensors-tag-acpi = ACPI
tab-sensors-tag-board = Board
tab-sensors-tag-usbc = USB-C
tab-sensors-tag-power = Power
tab-sensors-fault-reported = Sensor fault reported
tab-sensors-bound-min = min { $value }
tab-sensors-bound-max = max { $value }
tab-sensors-bound-crit = crit { $value }
tab-sensors-bound-range = range { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = Host filesystem mounts are hidden inside the Flatpak sandbox; showing UDisks2 drive diagnostics.
tab-storage-empty-title = No Storage Devices
tab-storage-empty-subtitle = No block devices or mounted filesystems detected.
tab-storage-section-smart = SMART Diagnostics
tab-storage-smart-empty = UDisks2 SMART telemetry unavailable or awaiting first scan
tab-storage-smart-virtual-note = SMART health diagnostics are unavailable on virtual disks.
tab-storage-smart-refreshing-msg = Querying UDisks2 SMART diagnostics…
tab-storage-refreshing = Refreshing…
tab-storage-refresh-a11y = Force an immediate read-only UDisks2 SMART diagnostics refresh
tab-storage-smart-badge-ok = SMART OK
tab-storage-smart-badge-warn = SMART WARN
tab-storage-smart-badge-na = SMART N/A
tab-storage-smart-warning = Warning: { $details }
tab-storage-smart-no-counters = No detailed SMART counters reported
tab-storage-drive-fallback = Drive
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Virt
tab-storage-metric-temp = Temp
tab-storage-metric-wear = Wear
tab-storage-metric-avail-spare = Avail. Spare
tab-storage-metric-data-written = Data Written
tab-storage-metric-power-on = Power-On
tab-storage-metric-media-errors = Media Errors
tab-storage-metric-data-read = Data Read
tab-storage-metric-unsafe-off = Unsafe Off
tab-storage-metric-power-cycles = Power Cycles
tab-storage-metric-bad-sectors = Bad Sectors
tab-storage-smart-cache-ttl = { $ttl }s cached
tab-storage-smart-cache-secs-ago = { $ttl }s cached · { $age }s ago
tab-storage-smart-cache-mins-ago = { $ttl }s cached · { $age }m ago
tab-storage-smart-cache-hours-ago = { $ttl }s cached · { $age }h ago
tab-storage-power-on-hours = { $hours } h
tab-storage-section-block-io = Block I/O
tab-storage-io-read-rate = R: { $rate }
tab-storage-io-write-rate = W: { $rate }
tab-storage-io-busy = { $percent } busy
tab-storage-section-mounts = Mounted Filesystems
tab-storage-mounts-count = { $count ->
    [one] 1 volume
   *[other] { $count } volumes
}
tab-storage-mounts-empty = No local mounted filesystems reported.
tab-storage-badge-ro = RO
tab-storage-mount-free = { $size } free

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60s
tabs-history-range-5m = 5m
tabs-history-range-60s-desc = Show 60-second telemetry history
tabs-history-range-5m-desc = Show 5-minute downsampled telemetry history

### CPU Tab
tab-cpu-title = CPU
tab-cpu-default-model = Processor
tab-cpu-freq-max = Max
tab-cpu-freq-avg = Avg
tab-cpu-core-count =
    { $count ->
        [one] { $count } core
       *[other] { $count } cores
    }
tab-cpu-cores-online = { $online }/{ $total } online
tab-cpu-history-sampling = Sampling history…
tab-cpu-history-60s = 60s history · 0–100%
tab-cpu-history-5m-downsampled = 5m history (downsampled) · 0–100%
tab-cpu-history-5m-warming-up = 5m history (warming up) · 0–100%
tab-cpu-breakdown-user = User
tab-cpu-breakdown-sys = Sys
tab-cpu-breakdown-iowait = I/O Wait
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Steal
tab-cpu-section-scheduler = System & Scheduler
tab-cpu-label-governor = Governor
tab-cpu-label-scaling-driver = Scaling Driver
tab-cpu-label-epp = Energy Perf. Pref.
tab-cpu-label-load-avg = Load Avg (1m / 5m / 15m)
tab-cpu-label-scheduler-entities = Scheduler Entities
tab-cpu-scheduler-entities-value = { $runnable } runnable / { $total } total
tab-cpu-label-tasks = Tasks (Run / Blocked)
tab-cpu-tasks-value = { $running } running / { $blocked } blocked
tab-cpu-label-context-switches = Context Switches
tab-cpu-label-interrupts = Interrupts
tab-cpu-section-per-core = Per-Core Utilization
tab-cpu-sampling-per-core = Sampling per-core telemetry…
tab-cpu-core-offline = offline
tab-cpu-core-temps-title = Core / Die Temperatures
tab-cpu-core-temps-peak = Core / Die Temperatures · peak { $peak }
tab-cpu-core-temps-unavailable = Per-core thermal sensors unavailable (--)
tab-cpu-core-temps-unavailable-pkg = Per-core thermal sensors unavailable · Package { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [one] { $cores } · { $count } sensor
       *[other] { $cores } · { $count } sensors
    }
tab-cpu-per-core-summary-pkg = { $cores } · Pkg { $temp }
tab-cpu-section-top-processes = Top CPU Processes
tab-cpu-sampling-processes = Sampling active host processes…
tab-cpu-top-count = Top { $count }
tab-cpu-col-process = Process
tab-cpu-col-pid-threads-state = PID · Thr · State
tab-cpu-col-cpu = CPU
tab-cpu-process-unknown = <unknown>
tab-cpu-process-meta = PID { $pid } · { $threads }t · { $state }
tab-cpu-flatpak-process-detail = Host process list is isolated inside Flatpak.

### GPU Tab
tab-gpu-empty-title = No GPUs Detected
tab-gpu-empty-subtitle = No NVIDIA NVML or Linux DRM graphics adapters were detected on this system.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Waking
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = active
tab-gpu-state-sleeping-d3 = sleeping in D3
tab-gpu-state-waking-d3 = waking from D3
tab-gpu-selector-selected-desc = { $name } ({ $state }), selected
tab-gpu-selector-select-desc = Select { $name } ({ $state })
tab-gpu-hero-core = Core
tab-gpu-hero-busy = Busy
tab-gpu-hero-clock = Clock
tab-gpu-hero-state = State
tab-gpu-mem-util-inline = Mem { $percent }
tab-gpu-badge-throttled = Throttled
tab-gpu-subtitle-driver = Driver { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Used
tab-gpu-vram-free = Free
tab-gpu-vram-total = Total
tab-gpu-label-memory-controller = Memory Controller
tab-gpu-label-gtt-memory = GTT Memory
tab-gpu-section-power-cooling = Power & Cooling
tab-gpu-power-pending-after-wake = Power draw pending or filtered after wake.
tab-gpu-label-power-draw = Power Draw
tab-gpu-label-power-limit = Power Limit
tab-gpu-label-die-temp = Die Temperature
tab-gpu-label-hotspot-temp = Hotspot Temperature
tab-gpu-label-memory-temp = Memory Temp
tab-gpu-label-fan-speed = Fan Speed
tab-gpu-section-clocks-pcie-media = Clocks, PCIe & Media
tab-gpu-label-graphics-clock = Graphics Clock
tab-gpu-label-memory-clock = Memory Clock
tab-gpu-label-sm-clock = SM Clock
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Encoder (NVENC)
tab-gpu-label-decoder-nvdec = Decoder (NVDEC)
tab-gpu-section-clocks-device = Clocks & Device
tab-gpu-label-actual-clock = Actual Clock
tab-gpu-label-current-clock = Current Clock
tab-gpu-label-min-max-clock = Min / Max Clock
tab-gpu-label-min-clock = Min Clock
tab-gpu-label-max-clock = Max Clock
tab-gpu-gt0-render = GT0 (Render)
tab-gpu-gt1-media = GT1 (Media)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Temperature
tab-gpu-label-vendor = Vendor
tab-gpu-label-driver = Driver
tab-gpu-label-drm-card = DRM Card
tab-gpu-label-pci-address = PCI Address
tab-gpu-label-gpu = GPU
tab-gpu-label-vram-capacity = VRAM Capacity
tab-gpu-label-rtd3-guard = RTD3 Sleep Guard
tab-gpu-label-runtime-pm = Runtime PM
tab-gpu-pm-transitioning = Transitioning
tab-gpu-pm-suspended-d3 = Suspended (D3)
tab-gpu-status-waking = Waking…
tab-gpu-status-sleeping-d3 = Sleeping (D3)
tab-gpu-status-standby = Standby
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = GPU is transitioning between D0 and D3; zero NVML queries are issued until the power state settles to protect battery and avoid wake stalls.
tab-gpu-nvidia-d3-note = Zero NVML queries are made while this GPU is suspended in D3cold, preserving battery life without waking the discrete GPU.
tab-gpu-drm-waking-note = GPU is transitioning power states; DRM frequency and hwmon sysfs queries are paused until the device settles.
tab-gpu-drm-d3-note = Zero DRM frequency or hwmon sysfs reads are made while suspended in D3cold to preserve battery life without waking the GPU.
tab-gpu-section-fdinfo = Engine Utilization (fdinfo)
tab-gpu-fdinfo-on = fdinfo: On
tab-gpu-fdinfo-off = fdinfo: Off
tab-gpu-fdinfo-disable-desc = Disable opt-in same-UID /proc/<pid>/fdinfo GPU engine profiling
tab-gpu-fdinfo-enable-desc = Enable opt-in same-UID /proc/<pid>/fdinfo GPU engine profiling while the GPU tab is open
tab-gpu-fdinfo-disabled-note = Opt-in disabled. Enabling fdinfo scans same-UID /proc/<pid>/fdinfo ONLY while the GPU tab is open to show per-engine utilization (Render, Video, Compute, Copy).
tab-gpu-fdinfo-idle = Idle / no active DRM clients
tab-gpu-flatpak-fdinfo-detail = Cross-process GPU fdinfo inspection is isolated inside Flatpak.
tab-gpu-throttle-hw-thermal = HW Thermal
tab-gpu-throttle-power-brake = Power Brake
tab-gpu-throttle-hw-slowdown = HW Slowdown
tab-gpu-throttle-sw-thermal = SW Thermal
tab-gpu-throttle-power-cap = Power Cap
tab-gpu-throttle-sync-boost = Sync Boost
tab-gpu-throttle-app-clocks = App Clocks
tab-gpu-throttle-display-clock = Display Clock
tab-gpu-throttle-flags = Flags 0x{ $hex }
tab-gpu-nvidia-default-title = NVIDIA GPU
tab-gpu-pill-nvidia-dgpu = NVIDIA dGPU
tab-gpu-drm-title-intel-igpu = Intel Integrated GPU
tab-gpu-drm-title-intel = Intel Graphics
tab-gpu-drm-title-amd-dgpu = AMD Radeon dGPU
tab-gpu-drm-title-amd = AMD Graphics
tab-gpu-drm-title-amd-apu = AMD Radeon Graphics
tab-gpu-drm-title-nvidia = NVIDIA DRM GPU
tab-gpu-drm-title-generic = DRM Graphics
tab-gpu-drm-title-driver = DRM GPU ({ $driver })
tab-gpu-pill-intel-igpu = Intel iGPU
tab-gpu-pill-intel-dgpu = Intel dGPU
tab-gpu-pill-amd-dgpu = AMD dGPU
tab-gpu-pill-amd-igpu = AMD iGPU
tab-gpu-pill-amd = AMD GPU
tab-gpu-pill-nvidia-drm = NVIDIA DRM
tab-gpu-pill-drm-generic = DRM GPU
tab-gpu-engine-render = Render
tab-gpu-engine-graphics = Graphics
tab-gpu-engine-compute = Compute
tab-gpu-engine-video = Video
tab-gpu-engine-video-enhance = Video Enhance
tab-gpu-engine-copy = Copy
tab-gpu-engine-dma-copy = DMA Copy
tab-gpu-engine-encode = Encode
tab-gpu-engine-decode = Decode
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Video (VCN)
tab-gpu-engine-video-uvd = Video (UVD)
tab-gpu-engine-encode-vce = Encode (VCE)
tab-gpu-engine-generic = Engine

### Memory Tab
tab-memory-title = Memory
tab-memory-status-high = High
tab-memory-status-critical = Critical
tab-memory-status-idle = Idle
tab-memory-legend-used = Used
tab-memory-legend-cache = Cache
tab-memory-legend-free = Free
tab-memory-label-active = Active
tab-memory-label-inactive = Inactive
tab-memory-label-cached = Cached
tab-memory-label-buffers = Buffers
tab-memory-label-available = Available
tab-memory-label-usable-total = Usable / Total
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Shared
tab-memory-label-dirty = Dirty
tab-memory-slab-with-recl = { $total } ({ $recl } recl.)
tab-memory-slab-recl-only = { $recl } recl.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } wb)
tab-memory-section-history = RAM History
tab-memory-history-peak = Peak { $percent }
tab-memory-sampling-history = Sampling RAM history…
tab-memory-section-zram = ZRAM Compression
tab-memory-zram-device-count =
    { $count ->
        [one] { $count } device
       *[other] { $count } devices
    }
tab-memory-zram-disksize = Disksize
tab-memory-zram-priority = Priority
tab-memory-zram-uncompressed = Uncompressed
tab-memory-zram-compressed = Compressed
tab-memory-zram-allocator = Allocator
tab-memory-zram-ram-saved = RAM Saved
tab-memory-zram-not-configured = ZRAM: Not configured
tab-memory-section-swap-and-zram = Swap & ZRAM
tab-memory-section-disk-swap = Disk Swap
tab-memory-swap-total = Total Swap
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Disk
tab-memory-swap-not-configured = Not configured
tab-memory-swap-zram-only = ZRAM only
tab-memory-swap-empty-none = No disk swap or ZRAM devices configured on this host.
tab-memory-swap-empty-disk = No disk swapfile or swap partition configured.
tab-memory-swap-priority-value = pri { $priority }
tab-memory-system-swap = System Swap
tab-memory-swap-kind-file = File
tab-memory-swap-kind-partition = Partition
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Swap
tab-memory-section-top-processes = Top Memory Processes
tab-memory-processes-col-rss-ram = RSS / RAM
tab-memory-sampling-processes = Sampling process memory…
tab-memory-process-unknown = [unknown]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = Host process memory list is isolated inside Flatpak.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Top Bar
settings-tab-colors = Colors
settings-tab-sensors = Sensors
settings-tab-alerts = Alerts
settings-tab-general = General
settings-tab-top-bar-desc = Customize top-bar pills, presets, and panel click behavior
settings-tab-colors-desc = Customize color palettes, per-module RGBA colors, and WCAG contrast
settings-tab-sensors-desc = Configure hwmon sensor aliases, hidden sensors, NICs, and GPU probes
settings-tab-alerts-desc = Configure threshold alerts and desktop notifications
settings-tab-general-desc = Configure polling intervals, units, system monitor command, and config backup
settings-tab-selected-desc = { $section } settings section, selected
settings-seconds-short = { $value } s

### Color & Hex Studio Widget
color-studio-default-theme-name = Custom Pulse Theme
color-studio-element-icon = Icon
color-studio-element-primary-text = Primary Text
color-studio-element-secondary-text = Secondary Text
color-studio-element-graph-stroke = Graph / Ring Stroke
color-studio-element-graph-fill = Graph Fill + Opacity
color-studio-element-pill-bg = Pill Background
color-studio-element-pill-border = Pill Border
color-studio-element-warn = Warning Threshold
color-studio-element-critical = Critical Threshold
color-studio-element-short-icon = Icon
color-studio-element-short-primary-text = Primary Text
color-studio-element-short-secondary-text = Secondary Text
color-studio-element-short-graph-stroke = Graph Stroke
color-studio-element-short-graph-fill = Graph Fill
color-studio-element-short-pill-bg = Pill Bg
color-studio-element-short-pill-border = Pill Border
color-studio-element-short-warn = Warn
color-studio-element-short-critical = Critical
color-studio-target-global = Global · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = CPU
color-studio-module-gpu = GPU
color-studio-module-memory = Memory
color-studio-module-thermal = Thermal
color-studio-module-fan = Fan
color-studio-module-storage = Storage
color-studio-module-network = Network
color-studio-module-battery = Battery
color-studio-stop-normal = Normal
color-studio-stop-warn = Warn
color-studio-stop-critical = Critical
color-studio-stop-sub = { $stop } stop · { $hex }
color-studio-stop-name = { $stop } threshold stop
color-studio-stop-desc = Select { $stop } stop color for HSVA and hex editing
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Contrast below { $ratio }:1 on active COSMIC panel
color-studio-fix-contrast = Fix Contrast
color-studio-fix-contrast-desc = Nudge lightness or opacity to meet target WCAG contrast ratio
color-studio-fill-opacity-sub = Fill opacity { $percent }% (inherits stroke hue)
color-studio-area-fill-opacity = Area Fill Opacity
color-studio-graph-fill-opacity-a11y = Graph fill opacity
color-studio-graph-fill-opacity-desc = Adjust sparkline area fill opacity percentage
color-studio-hex-placeholder = #RRGGBB or #RRGGBBAA
color-studio-hex-hint = Enter #RGB, #RGBA, #RRGGBB, or #RRGGBBAA
color-studio-hex-err-empty = Hex color string is empty
color-studio-hex-err-prefix = Hex color contains unexpected whitespace or duplicate '#' prefix
color-studio-hex-err-length = Invalid hex color length { $actual }; expected 3, 4, 6, or 8 hex digits
color-studio-hex-err-digit = Invalid hex digit '{ $ch }' at index { $index }
color-studio-hex-apply-desc = Apply typed hex color
color-studio-hex-copy-desc = Copy active hex color to clipboard
color-studio-paste = Paste
color-studio-hex-paste-desc = Paste hex color from clipboard
color-studio-channel-hue = Hue
color-studio-channel-hue-desc = Hue angle in degrees
color-studio-channel-saturation = Saturation
color-studio-channel-saturation-desc = Color saturation percentage
color-studio-channel-value = Value
color-studio-channel-value-desc = Color brightness value percentage
color-studio-channel-alpha = Alpha
color-studio-channel-alpha-desc = Color alpha opacity 0 to 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Color Mode
color-studio-mode-solid = Solid
color-studio-mode-solid-desc = Edit a single solid RGBA color
color-studio-mode-threshold = Threshold
color-studio-mode-threshold-desc = Edit dynamic Normal / Warn / Critical threshold color stops
color-studio-transition = Transition
color-studio-transition-step = Step
color-studio-transition-step-desc = Snap cleanly at warning and critical thresholds
color-studio-transition-smooth = Smooth Gradient
color-studio-transition-smooth-desc = Interpolate smoothly across Normal, Warn, and Critical stops
color-studio-curated-swatches = Curated Swatches
color-studio-recent-colors = Recent Custom Colors
color-studio-recent-empty = Committed hex or swatch colors appear here (max 8)
color-studio-recent-swatch-name = Recent { $index } ({ $hex })
color-studio-swatch-apply-desc = Apply swatch { $name } ({ $hex })
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = COSMIC Cyan
color-studio-swatch-teal = Teal
color-studio-swatch-sapphire = Sapphire
color-studio-swatch-indigo = Indigo
color-studio-swatch-amethyst = Amethyst
color-studio-swatch-rose = Rose
color-studio-swatch-coral = Coral
color-studio-swatch-amber = Amber
color-studio-swatch-emerald = Emerald
color-studio-swatch-mint = Mint
color-studio-swatch-sky = Sky
color-studio-swatch-lavender = Lavender
color-studio-swatch-crimson = Crimson
color-studio-swatch-gold = Gold
color-studio-swatch-lime = Lime
color-studio-swatch-cobalt = Cobalt
color-studio-swatch-slate = Slate
color-studio-swatch-graphite = Graphite
color-studio-swatch-charcoal = Charcoal
color-studio-swatch-ink = Ink
color-studio-swatch-frost = Frost
color-studio-swatch-cloud = Cloud
color-studio-swatch-glass-dark = Glass Dark
color-studio-swatch-glass-light = Glass Light

### Settings: Colors Sub-Tab
settings-colors-palette-title = Color Palette
settings-colors-live-dark-sync = Live Dark Sync
settings-colors-live-light-sync = Live Light Sync
settings-colors-palette-apply-desc = Apply { $palette } color palette
settings-colors-contrast-title = Readability & Contrast Guard
settings-colors-contrast-auto-adjust = Auto-adjust for Light/Dark readability
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Min Contrast { $ratio }:1
settings-colors-min-contrast-preset-desc = Set minimum WCAG contrast target to { $ratio }:1
settings-colors-min-contrast-slider-name = Minimum WCAG contrast ratio
settings-colors-min-contrast-slider-desc = Adjust minimum target contrast ratio from 1.0 to 10.0
settings-colors-overrides-active = Custom global or module overrides active
settings-colors-overrides-clean = All modules using clean palette defaults
settings-colors-reset-all = Reset All to Palette
settings-colors-reset-all-desc = Clear all global and per-module color overrides
settings-colors-global-overrides-title = Global Overrides
settings-colors-custom-count = { $count } custom
settings-colors-module-overrides-title = Per-Module Overrides
settings-colors-modules-count = { $count ->
    [one] { $count } module
   *[other] { $count } modules
    }
settings-colors-module-overrides-name = { $module } color overrides
settings-colors-module-overrides-desc = Expand or collapse { $module } per-element color overrides
settings-colors-select-target-desc = Select { $target } for editing in Color Studio
settings-colors-graph-fill-opacity = Graph Fill Opacity
settings-colors-reset-global = Reset Global
settings-colors-reset-global-desc = Clear all global element overrides
settings-colors-reset-module = Reset to Palette
settings-colors-reset-module-desc = Clear { $module } module color overrides
settings-colors-apply-all = Apply { $element } to All
settings-colors-apply-all-desc = Apply the active element color globally across all 8 modules
settings-colors-theme-share-title = Theme Share (RON / JSON)
settings-colors-theme-name-placeholder = Theme name
settings-colors-bundle-format-desc = Select { $format } theme bundle format
settings-colors-bundle-export = Export
settings-colors-bundle-export-desc = Generate shareable RON or JSON theme bundle
settings-colors-bundle-copy-desc = Copy theme bundle text to clipboard
settings-colors-bundle-paste-desc = Paste theme bundle from clipboard
settings-colors-bundle-import = Import
settings-colors-bundle-import-desc = Validate and apply pasted theme bundle
settings-colors-bundle-payload-placeholder = Paste RON or JSON theme bundle…
settings-colors-bundle-hint = Export generates portable RON or compact JSON bundles

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = fault
settings-top-bar-val-rpm = { $value } RPM
settings-top-bar-val-volts = { $value } V
settings-top-bar-val-amps = { $value } A
settings-top-bar-val-watts = { $value } W
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = { $enabled }/{ $total } on
settings-top-bar-preview-title = Live Top-Bar Preview
settings-top-bar-preview-hint = Inert live preview on your active COSMIC panel theme (scrolls if wide)
settings-top-bar-budget-title = Panel Space
settings-top-bar-budget-fits = { $used } / { $budget } px · Fits
settings-top-bar-budget-shed = { $requested } / { $budget } px · { $count } hidden for space
settings-top-bar-budget-icon-fallback = Icon fallback
settings-top-bar-budget-fallback-notice = Available panel space ({ $budget } px) is narrower than the first pill — Pulse shows a compact icon button.
settings-top-bar-budget-compact-tip = Panel space full — move higher-priority modules to the top, use Compact font, or trim extra metrics.
settings-top-bar-presets-title = One-Click Layout Presets
settings-top-bar-preset-apply-desc = Apply { $preset } top-bar preset
settings-top-bar-modules-title = Ordered Top-Bar Modules
settings-top-bar-priority-hint = Order sets priority: top items keep panel space first when the panel narrows.
settings-top-bar-hidden-no-space = Hidden — no space
settings-top-bar-items-count = { $count ->
    [one] { $count } item
   *[other] { $count } items
    }
settings-top-bar-close-module-picker = − Close Module Picker
settings-top-bar-add-module = + Add Module
settings-top-bar-add-module-desc = Toggle inline picker to add a top-bar telemetry module
settings-top-bar-close-sensor-picker = − Close Sensor Picker
settings-top-bar-add-sensor = + Custom hwmon Sensor
settings-top-bar-add-sensor-desc = Toggle live hwmon sensor picker to pin a custom sensor pill
settings-top-bar-add-separator = Add Separator:
settings-top-bar-sep-pipe = | Pipe
settings-top-bar-sep-dot = · Dot
settings-top-bar-sep-gap = Gap
settings-top-bar-sep-pipe-append-desc = Append a vertical pipe separator
settings-top-bar-sep-dot-append-desc = Append a centered dot separator
settings-top-bar-sep-gap-append-desc = Append a spacing gap separator
settings-top-bar-modules-empty = No modules or separators configured. Pick a preset or click '+ Add Module' above.
settings-top-bar-pick-module-hint = Click a module or separator to append it:
settings-top-bar-pick-cpu = + CPU
settings-top-bar-pick-cpu-desc = Add CPU telemetry pill
settings-top-bar-pick-gpu = + GPU
settings-top-bar-pick-gpu-desc = Add GPU telemetry pill
settings-top-bar-pick-memory = + Memory
settings-top-bar-pick-memory-desc = Add Memory telemetry pill
settings-top-bar-pick-fan = + Fan
settings-top-bar-pick-fan-desc = Add Fan / Sensor pill
settings-top-bar-pick-storage = + Storage
settings-top-bar-pick-storage-desc = Add Storage I/O pill
settings-top-bar-pick-network = + Network
settings-top-bar-pick-network-desc = Add Network throughput pill
settings-top-bar-pick-battery = + Battery
settings-top-bar-pick-battery-desc = Add Battery / Power pill
settings-top-bar-pick-pipe = + | Pipe
settings-top-bar-pick-pipe-desc = Add vertical pipe separator
settings-top-bar-pick-dot = + · Dot
settings-top-bar-pick-dot-desc = Add centered dot separator
settings-top-bar-pick-gap = + Gap
settings-top-bar-pick-gap-desc = Add transparent spacing gap
settings-top-bar-sensor-picker-title = Available hwmon Sensors
settings-top-bar-sensor-picker-sampling = Sampling hwmon chips… slow-bus sensors (NVMe, SPD5118 DDR5, fans) appear shortly.
settings-common-not-detected = Not detected
settings-top-bar-sensor-picker-empty = No hwmon sensors detected on this system.
settings-top-bar-sensor-picker-hint = Pick any detected hwmon channel to add as a custom pill:
settings-top-bar-sensor-pinned = Pinned
settings-top-bar-sensor-add = + Add
settings-top-bar-sensor-pin-desc = Pin { $sensor } to top bar
settings-top-bar-move-up-desc = Move item left / up on top bar
settings-top-bar-move-down-desc = Move item right / down on top bar
settings-top-bar-item-done = Done
settings-top-bar-item-edit = Edit
settings-top-bar-item-edit-desc = Expand or collapse granular sub-field options
settings-top-bar-item-remove-desc = Remove this item from top bar
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Pkg°
settings-top-bar-sub-max-temp = Max°
settings-top-bar-sub-ghz = GHz
settings-top-bar-sub-load = Load
settings-top-bar-sub-icon-only = Icon only
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = W
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:Hide
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Visual
settings-top-bar-sub-avail = Avail
settings-top-bar-sub-fastest-fan-pwm = Fastest fan · PWM %
settings-top-bar-sub-fastest-fan-rpm = Fastest fan RPM
settings-top-bar-sub-all-fans = All fans
settings-top-bar-sub-two-line = 2-line
settings-top-bar-sub-hide-below = { $parts } · Hide <{ $kbs }K
settings-top-bar-sub-hide-below-only = Hide <{ $kbs }K
settings-top-bar-sub-auto-hide-ac = Auto-hide AC
settings-top-bar-sep-pipe-sub = Vertical Pipe (|)
settings-top-bar-sep-dot-sub = Centered Dot (·)
settings-top-bar-sep-gap-sub = Transparent Gap
settings-top-bar-title-sensor-named = Sensor · { $label }
settings-top-bar-title-fan-max = Fan · Max RPM
settings-top-bar-title-fan-all = Fan · All Fans
settings-top-bar-title-sep-pipe = Separator · Pipe
settings-top-bar-title-sep-dot = Separator · Dot
settings-top-bar-title-sep-gap = Separator · Gap
settings-top-bar-visual-area = Area
settings-top-bar-visual-line = Line
settings-top-bar-visual-ring = Ring
settings-top-bar-visual-bar = Bar
settings-top-bar-visual-cores = Cores
settings-top-bar-visual-style = Inline visual style:
settings-top-bar-visual-set-desc = Set inline visual to { $style }
settings-top-bar-decimals = Decimals:
settings-top-bar-decimals-desc = { $count ->
    [one] Display { $count } decimal place
   *[other] Display { $count } decimal places
    }
settings-top-bar-field-label = Label
settings-top-bar-field-prefix = { $label }:
settings-top-bar-clear = Clear
settings-top-bar-clear-field-desc = Clear { $label }
settings-top-bar-toggle-icon = Icon
settings-top-bar-toggle-usage = Usage %
settings-top-bar-toggle-percent = Percent %
settings-top-bar-toggle-power = Power W
settings-top-bar-toggle-two-line = 2-Line
settings-top-bar-toggle-two-line-stack = 2-Line Stack
settings-top-bar-quick-combos = Quick combos:
settings-top-bar-cpu-usage-only = Usage Only
settings-top-bar-cpu-usage-only-desc = Show CPU usage % without temperature or graph
settings-top-bar-cpu-usage-temp = Usage + °C
settings-top-bar-cpu-usage-temp-desc = Show CPU usage % and package temperature
settings-top-bar-cpu-ghz-spark = GHz + Spark
settings-top-bar-cpu-ghz-spark-desc = Show CPU usage %, frequency in GHz, and area sparkline
settings-top-bar-cpu-icon-desc = Toggle CPU icon
settings-top-bar-cpu-usage-desc = Toggle CPU usage %
settings-top-bar-cpu-clock = Clock GHz
settings-top-bar-cpu-clock-desc = Toggle CPU clock frequency
settings-top-bar-cpu-load = Load Avg
settings-top-bar-cpu-load-desc = Toggle 1-min kernel load
settings-top-bar-cpu-stack-desc = Stack secondary CPU readouts on 2 lines
settings-top-bar-cpu-temp-source = Temperature source:
settings-top-bar-cpu-temp-off = Temp: Off
settings-top-bar-cpu-temp-off-desc = Hide CPU temperature
settings-top-bar-cpu-temp-pkg = Package
settings-top-bar-cpu-temp-pkg-desc = Show CPU package temperature (Hot-Tier FD)
settings-top-bar-cpu-temp-max = Max Core
settings-top-bar-cpu-temp-max-desc = Show hottest individual core temperature
settings-top-bar-cpu-label-placeholder = Optional prefix (e.g. CPU)
settings-top-bar-gpu-icon-desc = Toggle GPU icon
settings-top-bar-gpu-usage-desc = Toggle GPU utilization %
settings-top-bar-gpu-temp = Temp
settings-top-bar-gpu-temp-desc = Toggle GPU temperature
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = Toggle VRAM usage
settings-top-bar-gpu-power-desc = Toggle GPU wattage
settings-top-bar-gpu-clock = Clock
settings-top-bar-gpu-clock-desc = Toggle GPU graphics clock
settings-top-bar-gpu-stack-desc = Stack secondary GPU readouts
settings-top-bar-gpu-selector = GPU selector:
settings-top-bar-gpu-auto = Auto
settings-top-bar-gpu-auto-desc = Prefer active dGPU, fall back to iGPU
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Pin discrete GPU
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Pin integrated GPU
settings-top-bar-gpu-both = Both
settings-top-bar-gpu-both-desc = Display both dGPU and iGPU
settings-top-bar-gpu-d3-label = D3cold sleep behavior:
settings-top-bar-gpu-d3-zzz = Dim Zzz
settings-top-bar-gpu-d3-zzz-desc = Show dimmed Zzz while dGPU sleeps in D3cold
settings-top-bar-gpu-d3-hide = Hide Pill
settings-top-bar-gpu-d3-hide-desc = Hide GPU pill while dGPU sleeps in D3cold
settings-top-bar-gpu-d3-igpu = Show iGPU
settings-top-bar-gpu-d3-igpu-desc = Fall back to iGPU telemetry while dGPU sleeps in D3cold
settings-top-bar-gpu-label-placeholder = Optional prefix (e.g. GPU)
settings-top-bar-mem-format = RAM display format:
settings-top-bar-mem-percent-desc = Show used RAM percentage
settings-top-bar-mem-used = Used
settings-top-bar-mem-used-desc = Show used RAM amount
settings-top-bar-mem-used-total = Used/Total
settings-top-bar-mem-used-total-desc = Show used/total RAM
settings-top-bar-mem-available = Available
settings-top-bar-mem-available-desc = Show available RAM
settings-top-bar-mem-text-off = Text Off
settings-top-bar-mem-text-off-desc = Render icon/visual only without RAM text
settings-top-bar-mem-icon-desc = Toggle memory icon
settings-top-bar-mem-swap = Swap
settings-top-bar-mem-swap-desc = Show active swap usage
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = Show ZRAM compression ratio
settings-top-bar-mem-stack-desc = Stack secondary memory metrics
settings-top-bar-mem-label-placeholder = Optional prefix (e.g. RAM)
settings-top-bar-fan-target = Sensor target:
settings-top-bar-fan-fastest = Fastest Fan
settings-top-bar-fan-fastest-desc = Show fastest detected fan tachometer RPM
settings-top-bar-fan-all = All Fans
settings-top-bar-fan-all-desc = Show all detected fan tachometers
settings-top-bar-fan-pick-sensor = Pick Sensor
settings-top-bar-fan-pick-sensor-desc = Open hwmon sensor picker to add a specific sensor pill
settings-top-bar-fan-bound-key = Bound key: { $key } ({ $label })
settings-top-bar-fan-icon-desc = Toggle fan/sensor icon
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = Show PWM duty percentage
settings-top-bar-fan-hide-zero = Hide 0 RPM
settings-top-bar-fan-hide-zero-desc = Hide pill when fan speed is 0 RPM
settings-top-bar-fan-stack-desc = Stack secondary reading
settings-top-bar-fan-label-placeholder = Custom pill label (e.g. DIMM)
settings-top-bar-storage-icon-desc = Toggle storage icon
settings-top-bar-storage-read = Read
settings-top-bar-storage-read-desc = Show disk read throughput
settings-top-bar-storage-write = Write
settings-top-bar-storage-write-desc = Show disk write throughput
settings-top-bar-storage-mount-pct = Mount %
settings-top-bar-storage-mount-pct-desc = Show filesystem capacity %
settings-top-bar-storage-stack = 2-Line R/W Stack
settings-top-bar-storage-stack-desc = Stack read and write rates vertically
settings-top-bar-storage-mount = Mount
settings-top-bar-storage-mount-placeholder = Mount path (e.g. / or /home)
settings-top-bar-storage-device = Device
settings-top-bar-storage-device-placeholder = Disk filter (blank = all physical)
settings-top-bar-storage-all-disks = All Disks
settings-top-bar-storage-all-disks-desc = Aggregate all physical disks
settings-top-bar-storage-filter-disk-desc = Filter storage pill to { $disk }
settings-top-bar-storage-label-placeholder = Optional prefix (e.g. SSD)
settings-top-bar-net-layout = Direction layout:
settings-top-bar-net-two-line = ↓/↑ 2-Line
settings-top-bar-net-two-line-desc = Show stacked 2-line download and upload rates
settings-top-bar-net-down-only = Download Only
settings-top-bar-net-down-only-desc = Show download (RX) rate only
settings-top-bar-net-up-only = Upload Only
settings-top-bar-net-up-only-desc = Show upload (TX) rate only
settings-top-bar-net-icon-desc = Toggle network icon
settings-top-bar-net-down = Down ↓
settings-top-bar-net-down-desc = Show download rate
settings-top-bar-net-up = Up ↑
settings-top-bar-net-up-desc = Show upload rate
settings-top-bar-net-stack-desc = Stack ↓ and ↑ rates vertically
settings-top-bar-net-wifi = Wi-Fi Signal %
settings-top-bar-net-wifi-desc = Show Wi-Fi signal percentage (enables Wi-Fi D-Bus polling)
settings-top-bar-net-auto-hide = Auto-hide when idle
settings-top-bar-net-auto-hide-threshold = < { $kbs } KB/s
settings-top-bar-net-interface = Interface
settings-top-bar-net-interface-placeholder = NIC filter (blank = physical aggregate)
settings-top-bar-net-all-phys = All Phys
settings-top-bar-net-all-phys-desc = Aggregate all physical NICs
settings-top-bar-net-pin-nic-desc = Pin NIC { $nic }
settings-top-bar-net-label-placeholder = Optional prefix (e.g. NET)
settings-top-bar-battery-icon-desc = Toggle battery icon
settings-top-bar-battery-percent-desc = Show charge percentage
settings-top-bar-battery-power-desc = Show charge/discharge watts
settings-top-bar-battery-eta = ETA
settings-top-bar-battery-eta-desc = Show time remaining to full/empty
settings-top-bar-battery-hide-full = Hide Full on AC
settings-top-bar-battery-hide-full-desc = Hide battery pill when full and on AC
settings-top-bar-battery-stack-desc = Stack secondary battery metric
settings-top-bar-battery-label-placeholder = Optional prefix (e.g. BAT)
settings-top-bar-sep-style = Separator style:
settings-top-bar-sep-pipe-desc = Render subtle vertical divider line
settings-top-bar-sep-dot-desc = Render subtle centered dot
settings-top-bar-sep-gap-desc = Render transparent spacing gap
settings-top-bar-global-title = Global Panel Controls
settings-top-bar-container-style = Container style:
settings-top-bar-container-unified = Unified
settings-top-bar-container-unified-desc = Single shared capsule behind all top-bar items
settings-top-bar-container-individual = Individual
settings-top-bar-container-individual-desc = Separate capsule around each top-bar pill
settings-top-bar-container-borderless = Borderless
settings-top-bar-container-borderless-desc = Transparent readouts directly on the COSMIC panel
settings-top-bar-corner-radius = Corner Radius
settings-top-bar-pill-padding = Inner Pill Padding
settings-top-bar-font-scale = Font scale:
settings-top-bar-font-compact = Small (0.88×)
settings-top-bar-font-compact-desc = Compact top-bar typography
settings-top-bar-font-default = Normal (1.0×)
settings-top-bar-font-default-desc = Default COSMIC panel typography
settings-top-bar-font-large = Large (1.15×)
settings-top-bar-font-large-desc = High-legibility enlarged typography
settings-top-bar-click-behavior = Panel click behavior:
settings-top-bar-click-overview = Open Overview
settings-top-bar-click-overview-desc = Clicking any panel pill opens the Overview Bento dashboard
settings-top-bar-click-jump = Jump to Tab
settings-top-bar-click-jump-desc = Clicking a pill opens that module's dedicated telemetry tab
settings-top-bar-click-jump-hint = Clicking a pill jumps straight to its matching tab (CPU, GPU, Memory, etc.)
settings-top-bar-click-overview-hint = Clicking any top-bar pill opens the unified Overview Bento dashboard

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Filter sensors or NICs…
settings-sensors-clear = Clear
settings-sensors-clear-search-desc = Clear sensor search filter
settings-sensors-search-summary = Showing { $matching } of { $total } { $total ->
    [one] hwmon sensor
   *[other] hwmon sensors
    } · { $nics } { $nics ->
    [one] NIC
   *[other] NICs
    }
settings-sensors-probes-title = Hardware & GPU Telemetry
settings-sensors-rtd3-title = NVIDIA RTD3 D3cold Sleep Guard
settings-sensors-rtd3-desc = Checks PCI runtime_status before NVML calls and throttles idle awake checks to 15 s after 3× 0% samples.
settings-sensors-fdinfo-title = DRM GPU Engine Utilization (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Opt-in same-UID /proc/<pid>/fdinfo engine profiling while the GPU tab is open.
settings-sensors-fdinfo-desc-native = Opt-in same-UID /proc/<pid>/fdinfo Intel/DRM engine breakdown (active only while GPU tab is open; Flatpak sandboxes isolate host PIDs).
settings-sensors-flatpak-fdinfo-warning = Flatpak sandbox detected: host PID namespaces are isolated, so fdinfo only inspects processes inside this sandbox.
settings-sensors-nics-title = Network Interfaces
settings-sensors-nics-empty = No network interfaces detected.
settings-sensors-nics-detected = { $count } detected
settings-sensors-show-virtual-nics = Show Virtual & Container NICs (lo, docker, veth)
settings-sensors-show-vpn-nics = Show VPN Tunnels (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = Waiting for initial telemetry snapshot to list interfaces…
settings-sensors-nics-no-match = No network interfaces match the current filter.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Virtual
settings-sensors-nic-cat-physical = Physical
settings-sensors-nic-cat-saved = Saved
settings-sensors-link-up = Up
settings-sensors-link-down = Down
settings-sensors-link-dormant = Dormant
settings-sensors-link-offline = Offline
settings-sensors-hidden = Hidden
settings-sensors-visible = Visible
settings-sensors-nic-show-desc = Show { $nic } in Network diagnostics
settings-sensors-nic-hide-desc = Hide { $nic } from Network diagnostics
settings-sensors-hwmon-title = Hardware Sensors (hwmon)
settings-sensors-hwmon-sampling = Sampling hwmon sensor tree… Sensors will appear here shortly.
settings-sensors-hwmon-empty = No hwmon sensor channels were detected on this host.
settings-sensors-hwmon-no-match = No hwmon sensors match the current search filter.
settings-sensors-channel-count = { $count } ch
settings-sensors-fault = Fault
settings-sensors-badge-aliased = Aliased
settings-sensors-val-rpm = { $value } RPM
settings-sensors-val-volts = { $value } V
settings-sensors-val-amps = { $value } A
settings-sensors-val-watts = { $value } W
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Custom alias…
settings-sensors-alias-save-desc = Save custom sensor alias
settings-sensors-alias-clear-desc = Reset sensor alias to hardware label
settings-sensors-action-alias = Alias
settings-sensors-action-alias-desc = Rename { $sensor }
settings-sensors-action-reset-alias = Reset Alias
settings-sensors-action-reset-alias-desc = Clear custom alias for { $sensor }
settings-sensors-action-show = Show
settings-sensors-action-hide = Hide
settings-sensors-action-show-desc = Unhide { $sensor } in Sensors tab
settings-sensors-action-hide-desc = Hide { $sensor } from Sensors tab
settings-sensors-action-pinned = Pinned
settings-sensors-action-pin = Pin to Top Bar
settings-sensors-action-unpin-desc = Unpin { $sensor } from COSMIC top bar
settings-sensors-action-pin-desc = Pin { $sensor } to COSMIC top bar
settings-sensors-offline-title = Saved Offline Sensors
settings-sensors-action-unhide = Unhide
settings-sensors-action-unhide-key-desc = Unhide { $sensor }

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Desktop Alerts
settings-alerts-status-off = Off
settings-alerts-enable-title = Enable Desktop Alert Notifications
settings-alerts-enable-desc = Delivered over zero-permission XDG Portal (org.freedesktop.portal.Notification) with graceful org.freedesktop.Notifications fallback.
settings-alerts-test-prompt = Verify live COSMIC portal / notification delivery:
settings-alerts-send-test = Send Test Alert
settings-alerts-send-test-desc = Dispatch a test desktop notification now
settings-alerts-cooldown = Notification Cooldown
settings-alerts-builtin-title = Per-Metric Threshold Rules
settings-alerts-rule-cpu-usage = CPU Usage
settings-alerts-rule-cpu-temp = CPU Package Temp
settings-alerts-rule-gpu-usage = GPU Usage
settings-alerts-rule-gpu-temp = GPU Temp
settings-alerts-rule-memory-usage = Memory Usage
settings-alerts-rule-swap-usage = Swap Usage
settings-alerts-rule-disk-usage = Disk Mount Usage
settings-alerts-rule-battery-low = Battery Low (Discharging)
settings-alerts-custom-title = Custom Sensor Thresholds (NVMe / DIMM / hwmon)
settings-alerts-rule-count = { $count ->
    [one] { $count } rule
   *[other] { $count } rules
    }
settings-alerts-waiting-snapshot = Waiting for hwmon snapshot to discover NVMe, DIMM, and fan sensors…
settings-alerts-no-hwmon-detected = No hwmon sensors detected on this system.
settings-alerts-all-configured = All detected visible hwmon sensors already have custom alert rules.
settings-alerts-no-custom-rules = No custom hwmon sensor rules configured yet.
settings-alerts-quick-select-label = Quick-select NVMe & DIMM thermal sensors:
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = Select { $sensor } for custom alert rule
settings-alerts-add-sensor-rule = Add Sensor Rule
settings-alerts-add-sensor-rule-desc = Add alert threshold rule for { $sensor }
settings-alerts-remove = Remove
settings-alerts-remove-desc = Remove alert rule for { $rule }
settings-alerts-bound-warn = Warn
settings-alerts-bound-crit = Crit
settings-alerts-decrease-desc = Decrease { $bound } threshold
settings-alerts-increase-desc = Increase { $bound } threshold
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } RPM
settings-alerts-val-watts = { $value } W

### Settings: General Sub-Tab
settings-general-polling-title = Polling & Cache Intervals
settings-general-closed-poll = Closed Popover Poll (Top Bar)
settings-general-open-poll = Open Popover Poll (Dashboard)
settings-general-smart-ttl = SMART Health Cache TTL
settings-general-polling-hint = Longer closed intervals reduce wakeups; SMART queries run over UDisks2 only when Overview or the Storage tab is open.
settings-general-units-title = Display Units
settings-general-units-temp = Temperature
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Use degrees Celsius
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Use degrees Fahrenheit
settings-general-units-size = Storage & Memory
settings-general-unit-iec = IEC GiB
settings-general-unit-iec-desc = Use binary IEC prefixes (KiB, MiB, GiB)
settings-general-unit-si = SI GB
settings-general-unit-si-desc = Use decimal SI prefixes (kB, MB, GB)
settings-general-units-net = Network Throughput
settings-general-unit-bytes-per-sec = B/s (MB/s)
settings-general-unit-bytes-per-sec-desc = Display network throughput in bytes per second
settings-general-unit-bits-per-sec = bps (Mbps)
settings-general-unit-bits-per-sec-desc = Display network throughput in bits per second
settings-general-unit-compact = Compact
settings-general-unit-compact-desc = Display ultra-compact network rate suffix
settings-general-sysmon-title = External System Monitor
settings-general-sysmon-apply-desc = Save custom system monitor command
settings-general-sysmon-default-desc = Clear draft to reset command to cosmic-monitor
settings-general-sysmon-active = Active command: { $command }
settings-general-sysmon-draft = Active: { $command } (unsaved draft — click Apply)
settings-general-sysmon-hint-flatpak = Runs via flatpak-spawn --host on footer click. Leave blank and click Apply to restore cosmic-monitor.
settings-general-sysmon-hint-native = Launched on footer click (whitespace-split args, no shell). Leave blank and click Apply to restore cosmic-monitor.
settings-general-backup-title = Configuration Backup & Reset
settings-general-schema-badge = v1 RON
settings-general-export-config = Export Full Config (RON)
settings-general-export-config-desc = Serialize complete PulseConfig into readable RON text
settings-general-copy-config-desc = Copy exported RON configuration to clipboard
settings-general-reset-confirm-prompt = Reset all Pulse settings, palettes, and alerts?
settings-general-reset-confirm = Confirm Reset
settings-general-reset-confirm-desc = Confirm resetting all Pulse settings to factory defaults
settings-general-reset-cancel-desc = Cancel reset to defaults
settings-general-reset-hint = Restore factory defaults (asks confirmation first).
settings-general-reset-defaults = Reset to Defaults
settings-general-reset-defaults-desc = Arm confirmation to reset all Pulse settings to defaults

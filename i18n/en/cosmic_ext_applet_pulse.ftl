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
tab-net-link-lower-layer-down = LowerLayerDown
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
tab-power-label-graphics-mode = Graphics Mode
tab-power-label-discrete-gpu = Discrete GPU
tab-power-profile-performance = Performance
tab-power-profile-balanced = Balanced
tab-power-profile-battery = Battery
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
tab-gpu-label-clock = Clock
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
tab-gpu-drm-title-nvidia = NVIDIA DRM GPU
tab-gpu-drm-title-generic = DRM Graphics
tab-gpu-drm-title-driver = DRM GPU ({ $driver })
tab-gpu-pill-intel-igpu = Intel iGPU
tab-gpu-pill-intel-dgpu = Intel dGPU
tab-gpu-pill-amd-dgpu = AMD dGPU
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

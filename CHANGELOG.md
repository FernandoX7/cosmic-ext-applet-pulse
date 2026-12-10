# Changelog

All notable changes to **Pulse** (`cosmic-ext-applet-pulse`) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-09

Initial public release of **Pulse** — a strictly read-only hardware telemetry and sensor monitor applet built natively for the Pop!_OS COSMIC™ 26.04+ desktop.

### Added

#### Telemetry Engine (`crates/pulse-telemetry`, `MPL-2.0`)
- **Bus-aware 3-tier telemetry architecture (`TelemetryEngine` + `PollMask`):**
  - **Hot Tier:** Sub-millisecond persistent `OwnedFd` + `pread64` reads for `/proc/stat`, `/proc/loadavg`, `/proc/meminfo`, `/proc/swaps`, `/proc/diskstats`, `/proc/net/dev`, `coretemp` package sensor, and `/sys/class/power_supply/*`.
  - **Warm Tier:** Open-on-demand scanning for slow/removable `hwmon` buses (`spd5118` DDR5 DIMMs, `nvme`, `acpi_fan`, `iwlwifi`, `acpitz`, USB-C `ucsi`), per-core `cpufreq`, `/proc/mounts` + `statvfs`, top-5 CPU/RAM `/proc/<pid>` processes, and decoupled `GPU_NVML_PCIE` byte counters.
  - **Cold / Push Tier:** Tokio-only `zbus 6` read-only D-Bus integrations for `UDisks2` NVMe/ATA SMART health (60 s `TtlCache` with manual refresh), `com.system76.PowerDaemon` / `org.freedesktop.UPower.PowerProfiles` / `net.hadess.PowerProfiles` power profiles & graphics mode, and `org.freedesktop.NetworkManager` Wi-Fi SSID/signal metadata.
- **RTD3-Safe NVIDIA NVML & Multi-GPU DRM Support:**
  - Strict PCI `power/runtime_status` gating prior to `Nvml::init()` and every query so Pulse never wakes a D3cold-suspended discrete GPU.
  - ADR 0003 15-second idle backoff after 3 consecutive 0% GPU samples, post-wake power spike filtering, and safe D3cold `mem::forget` drop semantics when all NVIDIA GPUs are suspended.
  - Intel & AMD DRM sysfs GPU telemetry (frequencies, VRAM/GTT, utilization, embedded `hwmon`) plus opt-in same-UID `/proc/<pid>/fdinfo` engine utilization.
- **Bounded Rolling History:** Fixed-capacity `60s` and `300s` `RingBuffer` histories with zero unbounded heap growth.

#### Configuration & Theming Engine (`crates/pulse-config`, `MPL-2.0`)
- **Versioned `cosmic-config` v1 (RON) Schema:** Forward-compatible `#[serde(default)]` schema with safe fallback on corrupt/partial files, per-pill `enabled` toggles, NIC visibility filters (`hidden_nics`, `show_virtual_nics`, `show_vpn_nics`), sensor aliases/hiding, units, polling intervals, and configurable `system_monitor_command`.
- **3-Tier RGBA & WCAG 2.1 Theming Engine:**
  - 13 curated color palettes (`System Native`, `Teal & Amber`, `Catppuccin Mocha`, `Catppuccin Latte`, `Nord Frost`, `Tokyo Night`, `Dracula`, `Gruvbox`, `Rosé Pine`, `Solarized`, `Thermal Heatmap`, `Monochrome`, `Cyberpunk Neon`).
  - Automatic WCAG 2.1 contrast guard (`AA` / `AAA` auto-adjustment) and deterministic RON / compact JSON shareable theme bundle export & import (capped at 64 KiB).
- **Composable Top-Bar & Minimal Poll Planner:** 5 one-click layout presets (`Minimalist`, `Performance Pro`, `Thermal Watcher`, `Power Bar`, `Micro Rings Only`), fixed-width `estimate_slot_width_px` zero-wobble slot sizing, and active-tab-aware `PollPlan` gating so closed panels never wake slow buses.

#### COSMIC Applet UI & Runtime (`crates/cosmic-ext-applet-pulse`, `GPL-3.0-only`)
- **Zero-Wobble COSMIC Panel Bar:** Horizontal and vertical panel support via `suggested_size(bool)` / `suggested_padding(bool)`, `PanelRenderKey` dirty-gating, cached `tiny-skia` sparklines/radial rings/bars/per-core mini bars, and hover tooltips.
- **440 px Frosted-Glass Bento Overview:** Native COSMIC Frosted Glass popup blur (`app_popup` / `destroy_popup`) featuring 5 interactive summary cards (CPU, Multi-GPU with D3 badge, Fans & Thermals with semicircle RPM gauges, Memory Active/Cache/Free donut + ZRAM/Swap, and full-width Storage I/O + SMART).
- **7 Deep-Dive Diagnostic Tabs:** Dedicated scrollable tabs for **CPU** (`60s`/`5m` sparkline, per-core matrix, cpufreq, top-5 processes), **GPU** (multi-GPU selector, clocks, PCIe TX/RX, power/D3 state, opt-in DRM `fdinfo`), **Memory** (donut, ZRAM ratio, swap devices, top-5 RAM), **Sensors** (fan gauges with pin-to-top-bar + full grouped `hwmon` chip tree), **Storage** (per-device R/W sparklines, SMART diagnostics, manual refresh, mounts), **Network** (physical/virtual/VPN filters, per-NIC dual-series sparklines, Wi-Fi metadata), and **Power** (AC/battery wattage, time remaining, health/cycles, charge thresholds, power profile & graphics mode).
- **Inline Settings & Customization Studio:** 5 integrated sub-tabs (`Top Bar`, `Colors`, `Sensors`, `Alerts`, `General`) with live inert top-bar preview, popover-native 3-tier RGBA/HSVA/Hex/WCAG Color Studio, threshold rule editor, and full RON config export/import.
- **Zero-Permission Desktop Alerts:** Threshold alert evaluator with severity escalation & cooldown hysteresis dispatching over XDG Desktop Portal (`org.freedesktop.portal.Notification`) with graceful `org.freedesktop.Notifications` fallback.
- **Flatpak Sandbox Awareness & Safe System Monitor Launch:** Cached `OnceLock` sandbox detection with contextual inline notice banners and one-click `cosmic-monitor` / `flatpak-spawn --host` launch using XDG activation tokens and zero-zombie `pidfd_open` + `AsyncFd` reaping.
- **Runtime Efficiency:** `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, popover-close `malloc_trim(0)` heap trimming, transient cache clearing on close, and zero `wgpu` runtime initialization.
- **Localization (`i18n/`):** Project Fluent localization (`i18n-embed` / `rust-embed`) with a complete 1,268-key English catalog (`i18n/en/cosmic_ext_applet_pulse.ftl`).

#### Artwork, Packaging & Documentation
- Clean-room 128×128 full-color COSMIC-styled application icon (`io.github.fernandox7.CosmicExtAppletPulse.svg`) alongside the monochrome symbolic panel icon (`io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg`).
- Validated AppStream `metainfo.xml`, least-privilege `.desktop` entry (zero `X-HostWaylandDisplay`), native Debian `.deb` packaging (`cargo-deb`), least-privilege `pop-os/cosmic-flatpak` JSON manifest + offline `cargo-sources.json`, and COSMIC Orbit catalog JSON.
- Comprehensive documentation: `README.md`, `docs/PERFORMANCE.md`, `docs/PUBLISHING.md`, `CONTRIBUTING.md`, `SECURITY.md`, and upgraded GitHub Actions CI.

[0.1.0]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases/tag/v0.1.0

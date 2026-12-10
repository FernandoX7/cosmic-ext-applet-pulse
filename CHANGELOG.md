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
- **Composable Top-Bar, Space-Budget Engine & Minimal Poll Planner:** 5 ergonomic one-click layout presets (`Minimalist`, `Performance Pro`, `Thermal Watcher`, `Power Bar`, `Micro Rings Only`, all fitting `<= 500 px`), fixed-width `estimate_slot_width_px` zero-wobble slot sizing, deterministic `TopBarFitPlan` (`fit_top_bar_to_budget` / `fit_top_bar_to_budget_with_cross` with priority shedding, separator pruning, and guaranteed clickable icon fallback), and fit-aware `required_poll_mask_for_fit` gating so closed panels and space-shed pills never wake slow buses or NVIDIA NVML.

#### COSMIC Applet UI & Runtime (`crates/cosmic-ext-applet-pulse`, `GPL-3.0-only`)
- **Zero-Wobble COSMIC Panel Bar:** Horizontal and vertical panel support via `suggested_size(bool)` / `suggested_padding(bool)`, `PanelRenderKey` dirty-gating, cached `tiny-skia` sparklines/radial rings/bars/per-core mini bars, and hover tooltips.
- **440 px Frosted-Glass Bento Overview:** Native COSMIC Frosted Glass popup blur (`app_popup` / `destroy_popup`) featuring 5 interactive summary cards (CPU, Multi-GPU with D3 badge, Fans & Thermals with semicircle RPM gauges, Memory Active/Cache/Free donut + ZRAM/Swap, and full-width Storage I/O + SMART).
- **7 Deep-Dive Diagnostic Tabs:** Dedicated scrollable tabs for **CPU** (`60s`/`5m` sparkline, per-core matrix, cpufreq, top-5 processes), **GPU** (multi-GPU selector, clocks, PCIe TX/RX, power/D3 state, opt-in DRM `fdinfo`), **Memory** (donut, ZRAM ratio, swap devices, top-5 RAM), **Sensors** (fan gauges with pin-to-top-bar + full grouped `hwmon` chip tree), **Storage** (per-device R/W sparklines, SMART diagnostics, manual refresh, mounts), **Network** (physical/virtual/VPN filters, per-NIC dual-series sparklines, Wi-Fi metadata), and **Power** (AC/battery wattage, time remaining, health/cycles, charge thresholds, power profile & graphics mode).
- **Inline Settings & Customization Studio:** 5 integrated sub-tabs (`Top Bar`, `Colors`, `Sensors`, `Alerts`, `General`) with live inert top-bar preview, popover-native 3-tier RGBA/HSVA/Hex/WCAG Color Studio, threshold rule editor, and full RON config export/import.
- **Zero-Permission Desktop Alerts:** Threshold alert evaluator with severity escalation & cooldown hysteresis dispatching over XDG Desktop Portal (`org.freedesktop.portal.Notification`) with graceful `org.freedesktop.Notifications` fallback.
- **Flatpak Sandbox Awareness & Safe System Monitor Launch:** Cached `OnceLock` sandbox detection with contextual inline notice banners and one-click `cosmic-monitor` / `flatpak-spawn --host` launch using XDG activation tokens and zero-zombie `pidfd_open` + `AsyncFd` reaping.
- **Runtime Efficiency:** `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, popover-close `malloc_trim(0)` heap trimming, transient cache clearing on close, and zero `wgpu` runtime initialization.
- **Localization (`i18n/`):** Project Fluent localization (`i18n-embed` / `rust-embed`) with a complete 1,276-key English catalog (`i18n/en/cosmic_ext_applet_pulse.ftl`).

#### Artwork, Packaging & Documentation
- Clean-room 128×128 full-color COSMIC-styled application icon (`io.github.fernandox7.CosmicExtAppletPulse.svg`) alongside the monochrome symbolic panel icon (`io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg`).
- Validated AppStream `metainfo.xml`, least-privilege shrinkable `.desktop` entry (`X-OverflowMinSize=1`, zero `X-HostWaylandDisplay`), native Debian `.deb` packaging (`cargo-deb`), least-privilege `pop-os/cosmic-flatpak` JSON manifest + offline `cargo-sources.json`, and COSMIC Orbit catalog JSON.
- Comprehensive documentation: `README.md`, `docs/PERFORMANCE.md`, `docs/PUBLISHING.md`, `CONTRIBUTING.md`, `SECURITY.md`, and upgraded GitHub Actions CI.

### Hardened (v0.1.0 Pre-Launch Audit)
- **P0 Panel Space-Budget Safety & Popup Resize Guard:** Added `X-OverflowMinSize=1` so `cosmic-panel` classifies Pulse as shrinkable and supplies live `SuggestedBounds` rather than evicting the parent surface while a popover is open; implemented `pulse-config::budget` (`TopBarFitPlan`, horizontal/vertical major-axis fitting, orphaned separator pruning, guaranteed compact icon fallback), safe wing ceilings (`540/500 px` Panel, `720/640 px` Dock), monotonic open-popup width ceiling (`popup_safe_budget_px`), ergonomic preset tuning (`PowerBar` `892 -> 498 px`), and fit-aware `PollMask` pruning (verified `0 kB` NVML / `8` threads when a trailing GPU pill is shed for space).
- **Space-Budget Settings Studio & UI Craftsmanship:** Decomposed `views/settings/top_bar` into 7 focused sub-modules wired to live `SettingsContext::panel_fit()` with a real-time Space Budget progress bar, `Fits` / `N hidden for space` / `Icon fallback` status pill, orientation-aware preset width indicators, priority guidance, and amber `Hidden — no space` badges; fixed header `Pause`/`Settings`/`Close` tooltip placement (`Position::Left`, `6 px` gap, `300 ms` delay) so tooltips never collide with the 8-tab bar; resolved `colors.rs` popover chrome against `popup_theme_ctx` with WCAG 2.1 contrast guard, aligned tabular `60 px` alert readouts for `10000 RPM`, centered equal-portion segmented controls, and hardened High-Contrast surface/border clarity.
- **Shared COSMIC UI Primitive Kit & Architecture Cleanup:** Extracted concrete non-generic Frosted-Glass primitives (`src/widgets/primitives.rs`), decomposed `src/applet/` into focused domain reducers (`navigation`, `popup`, `settings`, `telemetry`), decomposed `src/model/`, `src/widgets/charts/`, all 5 Overview cards, and all 7 diagnostic tabs into modular packages (`< 900` prod LOC/file), and eliminated duplicate style closures and `core::slice::sort` bloat (final release binary `21,491,552` B / `20.50 MiB`, net delta `+36.9 KiB` / `+0.18%`, `.bss` `11,476` B).
- **Selective Active-Tab Cache Invalidation & Zero-Alloc Hot Paths:** Added quantized active-tab selective invalidation (`TabChartCaches::invalidate_for_active_tab`), eliminated per-tick Fluent `RwLock`/String churn in `build_panel_frame` via `OnceLock`-cached strings, eliminated per-tick disk/NIC key clones in `TabUiState::record_snapshot`, unified `Canvas` programs into `ChartProgram`, batched per-core bar rendering, and reconciled `TelemetryEngine` modes & post-close per-core `coretemp` FD teardown immediately without waiting for the next sweep.
- **Live Pop!_OS 26.04 Verification (`docs/PERFORMANCE.md`):** Passed 100% of P0 overflow/orientation torture tests (`Top→Left→Bottom→Right→Top`, 8 modules @ Large font `1,511/540 px · 6 hidden`, `0` panel errors), 20/20 open/close zero-leak cycles (`9↔10` thr, `464↔10,976 kB` SHM, `83↔114` FDs, `~12.2 MiB` trimmed/close), reduced 120 s closed-idle CPU to **`0.083%`** non-GPU (`-23.1%`, `29.16 MiB` RSS / `24.91 MiB` PSS, `8` thr) and **`0.108%`** active-D0 RTX 5090 (`-13.4%`, `49.24 MiB` RSS, `9` thr), and cut open-popover CPU across Overview (`2.53%`, `-11.8%`), GPU (`1.08%`, `-31.6%`), Storage (`0.67%`, `-46.4%`), Power (`0.58%`, `-30.1%`), and Memory (`1.67%`, `-13.0%`).

[0.1.0]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases/tag/v0.1.0

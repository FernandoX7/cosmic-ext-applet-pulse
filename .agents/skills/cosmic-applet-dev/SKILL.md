---
name: cosmic-applet-dev
description: >-
  Develop and maintain Pulse's Pop!_OS COSMIC 26.04+ panel applet using libcosmic
  and cosmic-config. Use when implementing applet views, popups, subscriptions,
  panel sizing, or libcosmic integrations in crates/cosmic-ext-applet-pulse or
  crates/pulse-config.
---

# COSMIC Applet Development (`libcosmic` 26.04+)

Use this runbook whenever editing `crates/cosmic-ext-applet-pulse` or `crates/pulse-config`.

## 1. Locked Dependency & Runtime Invariants

- **Pinned revision:** `libcosmic` and `cosmic-config` are pinned to Pop!_OS 26.04 rev `3479b2fdd44c91d573628afd28888beefbb62ddc` in root `Cargo.toml`.
- **Feature set:** Keep `default-features = false` and strictly `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. Never add `"wgpu"` or a nonexistent `"no-wgpu"` feature.
- **`TOKIO_WORKER_THREADS` & glibc allocator:** `libcosmic`'s `cosmic::applet::run` calls `iced::daemon` without `.executor::<App::Executor>()`, spawning one Tokio worker per logical core. Keep early single-threaded `mallopt(M_ARENA_MAX, 2)` and `TOKIO_WORKER_THREADS=1` at the top of `main()` before `cosmic::applet::run`. On popover close, call `crate::trim_heap()` (`malloc_trim(0)` — `libcosmic@3479b2fd`'s `src/malloc.rs` is `pub(crate)`). Measured live in `cosmic-panel` (60s closed idle): `TOKIO_WORKER_THREADS=1` (`8` threads, `25.4 MB` VmRSS / `5.0 MB` RssAnon, `0.033%` CPU, `3.98` ctx-sw/s) beats `=2` (`9` threads, `25.9 MB` VmRSS, `0.033%` CPU, `5.08` ctx-sw/s) and beats `mimalloc` (`52.0 MB` VmRSS / `32.1 MB` RssAnon) by `-26.6 MB`; 30s live `strace -f -c` verified **1** `timerfd_settime` call total (zero 10–30 ms `timerfd` polling loops).
- **Dedicated `pulse-poller` OS thread & Dirty-Gate:** Run all blocking `/proc`, `/sys`, and NVML sweeps on ONE OS thread (`pulse-poller`) in `src/bridge.rs` using `mpsc::Receiver::recv_timeout` (zero busy loops, zero extra timer threads). Compute quantized `PanelRenderKey` + per-pill `VisualRenderKey` in `src/model.rs`; when the popover is closed and `PanelRenderKey` is unchanged, emit NO UI message and clear NO `canvas::Cache`s. Connect `zbus::Connection::system()` lazily on Tokio only when `PollMask` requests `STORAGE_SMART | NETWORK_WIFI | POWER_PROFILES`.
- **Upstream runtime caveats:** `libcosmic` `"a11y"` pulls `wash2/accesskit@6c20249` (`accesskit_unix`), which hardcodes `zbus 5` with `features = ["async-io"]` (contributing 1 `async-io` + 1 `blocking-1` thread even though all workspace crates use Tokio-only `zbus 6`). When a discrete NVIDIA GPU is active (D0) and a GPU pill is pinned, `libnvidia-ml.so.595` maps ~`14.9 MB` `.bss` + `5.3 MB` `.so` + 1 `cuda*` thread (0 MB / 0 threads in D3cold or without GPU pill). Launch inside `cosmic-panel` (not tiled standalone `cosmic-comp`) when measuring steady-state idle CPU/RSS so `iced_winit`'s standalone `autosize` configure-loop does not distort measurements. Verified live on Bonobo WS (Slice 5, active-D0 RTX 5090): 10× open/close showed `0`-thread/`0`-FD/`0`-shmem leaks (`10`/`114`/`10.97 MB` open ↔ `9`/`83`/`488 kB` closed), live `1 Hz` open Overview = `3.33%` single core (`62.1 MB` RSS), settled closed active-D0 = `0.067%` single core (`50.0 MB` RSS).
- **Single `APP_ID` constant:** Import `pulse_config::APP_ID` (`"io.github.fernandox7.CosmicExtAppletPulse"`). Never hardcode duplicate IDs.

## 2. Panel Sizing, Frosted Glass Popover & External App Lifecycle

- Query panel icon dimensions via `self.core.applet.suggested_size(true)` (for symbolic icons) or `suggested_size(false)` (full-color), and padding via `self.core.applet.suggested_padding(bool)`.
- Wrap panel elements with `self.core.applet.button_from_element(...)` or `icon_button_from_handle(...)` and top-level `self.core.applet.autosize_window(...)`.
- **Frosted Glass compositor blur & corner clipping (`Action::Surface`):** ALWAYS open/close popovers via `cosmic::task::message(cosmic::Action::Surface(app_popup::<Self>(|_| LiveSettings::default(), move |app| { ... }, None)))` and `cosmic::task::message(cosmic::Action::Surface(destroy_popup(id)))` (FIFO-ordered). **NEVER** call raw `iced::platform_specific::shell::commands::popup::get_popup` directly — raw `get_popup` bypasses `Cosmic::surface_views`, breaking Wayland compositor blur (`frosted_applets`), `radius_m` corner clipping, and live theme/frosted toggles. Passing `view: None` keeps rendering through `PulseApplet::view_window(id)`.
- **440 px Popover Width Override:** `libcosmic@3479b2fd` hard-clamps `get_popup_settings()` and `popup_container()` to `360.0 px`. Override BOTH `popup_settings.positioner.size_limits = popup_positioner_limits()` and `core.applet.popup_container(content).limits(popup_container_limits())` consistently (`min_width(420.0).max_width(460.0)`, `440.0 px` target width) so the 2-column Bento grid and Slice 7's RGBA Color Studio never clip.
- **Zero-leak `activation_token_subscription`, Flatpak helper & System Monitor launch:** Strictly gate `activation_token_subscription((TypeId::of::<Self>(), popup_id))` to `self.nav.popup.is_some()`. In `finish_popup_close()`, clear `self.token_tx = None`, clear `overview_caches`, `tab_ui` (`TabChartCaches`, per-disk/NIC histories, NIC session baselines, `smart_refreshing`), and `settings_ui.clear_transient_on_close()`, drop/shrink `popup_snapshot`/`popup_history`/`popup_history_300s`, revert poll plan, and call `crate::trim_heap()`. Drop any stale `TokenUpdate::Init(tx)` arriving while closed so `wayland_handler` exits cleanly with zero thread/FD leaks. Use `src/sandbox.rs` (`OnceLock<bool>` `is_flatpak()` + reusable `flatpak_banner`) for sandbox detection and inline host-inspection notices; spawn user-clicked external System Monitor (`config.effective_system_monitor_command()`, default `"cosmic-monitor"`, or `flatpak-spawn --host ...` inside Flatpak) with `XDG_ACTIVATION_TOKEN` and `pidfd_open` + Tokio `AsyncFd` (`0` zombies).
- **Live Theme & Frosted Appearance Tracking:** `libcosmic` calls `system_theme_mode_update` and `system_theme_update` before updating `cosmic::theme::active()`. Track `ThemeAppearance { panel, popup, is_high_contrast, frosted_applets }` explicitly so toggling Light/Dark, accent, High-Contrast, or Frosted Glass always bumps `render_generation` and clears `visual_caches` and `overview_caches`.
- Clear `self.nav.popup` in `on_close_requested` -> `Message::PopupClosed(id)` so repeated panel clicks never wedge popup state.
- Return `Some(cosmic::applet::style())` from `Application::style` so panel backgrounds stay transparent and theme-coherent.

## 3. Configuration (`cosmic-config`), Theming, Alerts & Composable Top Bar

- Keep `crates/pulse-config` free of GUI/`libcosmic`/`iced` dependencies: strictly `cosmic-config` (`default-features = false, features = ["macro"]`), `serde`, `ron`, and `pulse-telemetry` (for `PollMask`, `CoretempMode`, `SensorId`).
- Derive `CosmicConfigEntry` with `#[version = 1]` and annotate every config struct with `#[serde(default)]` for forward/backward RON compatibility (`enabled` per pill, `system_monitor_command` override, `hidden_nics`/`show_virtual_nics`/`show_vpn_nics`); watch live updates via `self.core.watch_config::<PulseConfig>(Self::APP_ID)` in `Application::subscription`.
- Route Settings Studio mutations through `apply_config_mutation` (`PersistMode::Immediate` for discrete actions or `PersistMode::Debounced250ms` for continuous sliders/hex edits) so `PanelFrame` (`rebuild_panel_frame_sync()`) and `PollPlan` (`sync_schedule(true)`) update synchronously without waiting on disk/debounced writes.
- Clamp untrusted persisted values (`effective_closed_poll_ms`, `effective_open_poll_ms`, `effective_smart_cache_secs`, `effective_pill_radius`, `effective_min_contrast_ratio`) before scheduling timers or rendering.
- Resolve panel/popup colors through `ColorResolver` (3-tier palette -> global override -> per-module override + WCAG 2.1 `auto_adjust_contrast`), reserve fixed horizontal slot widths with `estimate_slot_width_px` (zero-wobble), and compute minimal active-tab-only sweeps with `required_poll_plan` / `required_poll_mask(popover_open, active_tab)` (`GPU_NVML_PCIE` on `TabId::Gpu` without `HWMON_SLOW`; `GPU_DRM_FDINFO` opt-in on `TabId::Gpu`; `TOP_PROCS` on `Cpu`/`Memory`; `CoretempMode::AllCores` on `Cpu`/`Sensors` unless pinned `MaxCore`; all Tier-2 stopped when closed).
- Dispatch threshold alerts in `src/alerts.rs` via lazy Tokio-only `zbus 6` (`org.freedesktop.portal.Notification` with `org.freedesktop.Notifications` fallback, zero `notify-rust`) and per-key cooldown hysteresis.

## 4. Verification Checklist

1. Run `just check` and `just test`.
2. Run `just lint` (`rustfmt`, `clippy --all-targets -D warnings`, `cargo deny check`).
3. Verify `cargo tree -p pulse-config` and `cargo tree -p pulse-telemetry` contain zero `libcosmic` or `wgpu` crates.
4. Confirm every new `.rs` file starts with the exact `// SPDX-License-Identifier:` and copyright header.

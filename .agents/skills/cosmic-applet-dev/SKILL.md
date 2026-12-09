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
- **Upstream runtime caveats:** `libcosmic` `"a11y"` pulls `wash2/accesskit@6c20249` (`accesskit_unix`), which hardcodes `zbus 5` with `features = ["async-io"]` (contributing 1 `async-io` + 1 `blocking-1` thread even though all workspace crates use Tokio-only `zbus 6`). When a discrete NVIDIA GPU is active (D0) and a GPU pill is pinned, `libnvidia-ml.so.595` maps ~`14.9 MB` `.bss` + `5.3 MB` `.so` + 1 `cuda*` thread (0 MB / 0 threads in D3cold or without GPU pill). Launch inside `cosmic-panel` (not tiled standalone `cosmic-comp`) when measuring steady-state idle CPU/RSS so `iced_winit`'s standalone `autosize` configure-loop does not distort measurements.
- **Single `APP_ID` constant:** Import `pulse_config::APP_ID` (`"io.github.fernandox7.CosmicExtAppletPulse"`). Never hardcode duplicate IDs.

## 2. Panel Sizing & Popup Lifecycle

- Query panel icon dimensions via `self.core.applet.suggested_size(true)` (for symbolic icons) or `suggested_size(false)` (full-color), and padding via `self.core.applet.suggested_padding(bool)`.
- Wrap panel elements with `self.core.applet.button_from_element(...)` or `icon_button_from_handle(...)` and top-level `self.core.applet.autosize_window(...)`.
- Manage popups with `self.core.applet.get_popup_settings(...)`, `self.core.applet.popup_container(...)`, and `cosmic::iced::platform_specific::shell::commands::popup::{get_popup, destroy_popup}`.
- Clear `self.popup` in `on_close_requested` -> `Message::PopupClosed(id)` so repeated panel clicks never wedge popup state.
- Return `Some(cosmic::applet::style())` from `Application::style` so panel backgrounds stay transparent and theme-coherent.

## 3. Configuration (`cosmic-config`), Theming & Composable Top Bar

- Keep `crates/pulse-config` free of GUI/`libcosmic`/`iced` dependencies: strictly `cosmic-config` (`default-features = false, features = ["macro"]`), `serde`, `ron`, and `pulse-telemetry` (for `PollMask`, `CoretempMode`, `SensorId`).
- Derive `CosmicConfigEntry` with `#[version = 1]` and annotate every config struct with `#[serde(default)]` for forward/backward RON compatibility; watch live updates via `self.core.watch_config::<PulseConfig>(Self::APP_ID)` in `Application::subscription`.
- Clamp untrusted persisted values (`effective_closed_poll_ms`, `effective_open_poll_ms`, `effective_smart_cache_secs`, `effective_pill_radius`, `effective_min_contrast_ratio`) before scheduling timers or rendering.
- Resolve panel/popup colors through `ColorResolver` (3-tier palette -> global override -> per-module override + WCAG 2.1 `auto_adjust_contrast`), reserve fixed horizontal slot widths with `estimate_slot_width_px` (zero-wobble), and compute minimal sweeps with `required_poll_mask(popover_open, active_tab)`.

## 4. Verification Checklist

1. Run `just check` and `just test`.
2. Run `just lint` (`rustfmt`, `clippy --all-targets -D warnings`, `cargo deny check`).
3. Verify `cargo tree -p pulse-config` and `cargo tree -p pulse-telemetry` contain zero `libcosmic` or `wgpu` crates.
4. Confirm every new `.rs` file starts with the exact `// SPDX-License-Identifier:` and copyright header.

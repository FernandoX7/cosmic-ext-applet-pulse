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
- **`TOKIO_WORKER_THREADS` workaround:** `libcosmic`'s `cosmic::applet::run` passes control to `iced::daemon` and ignores `App::Executor`, spawning one Tokio worker per logical CPU core. Always keep the early single-threaded `TOKIO_WORKER_THREADS=1` default at the top of `main()` before `cosmic::applet::run`.
- **Single `APP_ID` constant:** Import `pulse_config::APP_ID` (`"io.github.fernandox7.CosmicExtAppletPulse"`). Never hardcode duplicate IDs.

## 2. Panel Sizing & Popup Lifecycle

- Query panel icon dimensions via `self.core.applet.suggested_size(true)` (for symbolic icons) or `suggested_size(false)` (full-color), and padding via `self.core.applet.suggested_padding(bool)`.
- Wrap panel elements with `self.core.applet.button_from_element(...)` or `icon_button_from_handle(...)` and top-level `self.core.applet.autosize_window(...)`.
- Manage popups with `self.core.applet.get_popup_settings(...)`, `self.core.applet.popup_container(...)`, and `cosmic::iced::platform_specific::shell::commands::popup::{get_popup, destroy_popup}`.
- Clear `self.popup` in `on_close_requested` -> `Message::PopupClosed(id)` so repeated panel clicks never wedge popup state.
- Return `Some(cosmic::applet::style())` from `Application::style` so panel backgrounds stay transparent and theme-coherent.

## 3. Configuration (`cosmic-config`)

- Keep `crates/pulse-config` free of GUI/`libcosmic` dependencies: only `cosmic-config`, `serde`, and `ron`.
- Derive `CosmicConfigEntry` with `#[version = 1]` and watch live updates via `self.core.watch_config::<PulseConfig>(Self::APP_ID)` in `Application::subscription`.
- Clamp untrusted persisted values (e.g., `poll_interval_ms`) before scheduling timers.

## 4. Verification Checklist

1. Run `just check` and `just test`.
2. Run `just lint` (`rustfmt`, `clippy --all-targets -D warnings`, `cargo deny check`).
3. Verify `cargo tree -p pulse-config` and `cargo tree -p pulse-telemetry` contain zero `libcosmic` or `wgpu` crates.
4. Confirm every new `.rs` file starts with the exact `// SPDX-License-Identifier:` and copyright header.

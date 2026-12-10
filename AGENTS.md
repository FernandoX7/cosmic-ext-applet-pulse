# Pulse (`cosmic-ext-applet-pulse`) — Agent Instructions

Pulse is a strictly read-only hardware telemetry & sensor monitor applet for the COSMIC™ desktop, targeting **Pop!_OS COSMIC 26.04+ exclusively** (no GNOME/GTK/X11 fallback).

- **Display Name:** `Pulse`
- **Summary:** `Hardware telemetry and sensor monitor for the COSMIC™ desktop`
- **Package & Binary:** `cosmic-ext-applet-pulse`
- **App ID:** `io.github.fernandox7.CosmicExtAppletPulse` (`pulse_config::APP_ID`)
- **Repository:** `https://github.com/FernandoX7/cosmic-ext-applet-pulse`
- **Copyright:** `2026 Fernando Ramirez`

> **Single-source rule:** Sole root instruction file for `agy`, Claude Code (`>=2.1.277`), Codex, Grok Build, OpenCode, DeepSeek. **Never create `CLAUDE.md`** (Grok double-load); keep **<10 KB** (<10,000 bytes).

---

## Locked Architectural & Policy Invariants

1. **Zero `wgpu` & Exact `libcosmic` Pin**
   - Pin `libcosmic` & `cosmic-config` in `[workspace.dependencies]` to Pop!_OS 26.04 rev `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` features: `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]` (`default-features = false`). **NEVER** enable `"wgpu"` or `"no-wgpu"`.
2. **`TOKIO_WORKER_THREADS` Workaround (`App::Executor` Ignored)**
   - `cosmic::applet::run` ignores `App::Executor`, spawning a core-scaled Tokio runtime.
   - Before `run`, `main()` MUST default `TOKIO_WORKER_THREADS="1"` (single-threaded) and cap `M_ARENA_MAX=2` to minimize idle threads/RSS.
3. **`zbus` Tokio-Only Rule**
   - Depend on `zbus` with `default-features = false, features = ["tokio"]`; **NEVER** enable default features (`async-io` + `blocking`).
4. **COSMIC Panel Sizing & Frosted Glass Popover (`suggested_size(bool)`)**
   - Size panel icons/widgets via `suggested_size(bool)` & `suggested_padding(bool)` (horizontal/vertical).
   - Widen popover to `440 px` (`420–460 px`) in `popup_positioner_limits()` & `popup_container(content).limits(...)`; open/close via `Action::Surface(app_popup / destroy_popup)` (never raw `get_popup`) for Frosted Glass blur & `radius_m` clipping.
5. **Least-Privilege Desktop Entry (Zero `X-HostWaylandDisplay`)**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` MUST set `Name=Pulse`, `Exec=cosmic-ext-applet-pulse`, `Icon=io.github.fernandox7.CosmicExtAppletPulse`, `Categories=COSMIC;System;Monitor;`, `NoDisplay=true`, `X-CosmicApplet=true`, `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, `X-OverflowPriority=10`, `X-OverflowMinSize=1` (shrinkable `SuggestedBounds` classification). **NEVER** add `X-HostWaylandDisplay`.
6. **Strictly Read-Only Telemetry, Zero Telemetry Subprocesses, Zero Privilege Escalation**
   - **NEVER** spawn telemetry subprocesses (`std/tokio::process::Command`, shells), request root/`sudo`/Polkit, or write `/sys`/hardware nodes.
   - Read `/proc`, `/sys`, RTD3-gated `libnvidia-ml.so.1` (check PCI `power/runtime_status` pre-`Nvml::init()`, ADR 0003 15s backoff after 3× 0% samples, post-wake spike filter, safe D3cold `mem::forget` drop when all NVIDIA GPUs are `SuspendedD3`), and Tokio-only `zbus 6` D-Bus (incl. `src/alerts.rs`: `org.freedesktop.portal.Notification` w/ `org.freedesktop.Notifications` fallback, zero `notify-rust`).
   - User-clicked System Monitor launch (`system_monitor_command`, default `cosmic-monitor`, or `flatpak-spawn --host` under `FLATPAK_ID`) uses popover-gated `activation_token_subscription` + `pidfd_open`/`AsyncFd` zero-zombie reaping.
7. **Strict Crate Boundaries & Bus-Aware 3-Tier Telemetry**
   - `crates/pulse-telemetry`: **ZERO** GUI/`libcosmic`/`iced`/`sysinfo`/`regex` deps. `TelemetryEngine` + `PollMask` (`Hot` `OwnedFd`+`pread` / `Warm` open-on-demand incl. `GPU_NVML_PCIE` decoupled from `HWMON_SLOW` / `ColdPush` D-Bus + 60s SMART `TtlCache` w/ manual refresh) & 60s/300s `RingBuffer`s; no persistent FDs on slow I2C/NVMe/EC `hwmon` buses.
   - `crates/pulse-config`: **ZERO** GUI/`libcosmic`/`iced` deps; **ONLY** `cosmic-config` (`macro`), `serde`, `ron`, `pulse-telemetry`. v1 RON schema (`#[serde(default)]`, per-pill `enabled`, `system_monitor_command`, NIC filters), 3-tier RGBA/WCAG theming (13 palettes + RON/JSON), `capabilities.rs` (`DeviceCapabilities`), & `budget.rs` space-budget/poll planner (`TopBarFitPlan`, `fit_top_bar_to_budget_with_visibility`, shed-pill/active-tab gating).
   - `crates/cosmic-ext-applet-pulse`: Modular COSMIC applet (`src/applet/{mod,update/*}` domain reducers + open-popup width guard, `pulse-poller` OS thread, `src/model/*` `PanelRenderKey` dirty-gate, `src/top_bar.rs` zero-wobble bar, `440 px` Frosted-Glass Bento `src/views/{header,footer,overview/*}`, 7 tabs `src/views/tabs/{mod,tab_*}`, Settings & Space-Budget Studio `src/views/settings/{mod,top_bar/*,colors,sensors,alerts,general}`, `src/widgets/{primitives,charts/*,color_studio}`, `src/alerts.rs`, `src/sandbox.rs`, `src/localize.rs`, `a11y`).
8. **Clean-Room Originality, Licensing & Trademark (`TRADEMARK.md` §5)**
   - Clean-room original code/assets only; **NEVER** copy System76 repos or GNOME extensions.
   - Licenses: `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`pulse-telemetry`, `pulse-config`). Every `.rs` starts with `// SPDX-License-Identifier: <id>` and `// Copyright (C) 2026 Fernando Ramirez`.
   - Preserve `LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`, `deny.toml`. Keep display name `Pulse` (no `COSMIC`), `cosmic-ext-` prefix, `"for the COSMIC™ desktop"`.

---

## Workspace & Repository Map

```text
.
├── Cargo.toml                 # Workspace (resolver="3", edition="2024", fat LTO release)
├── .cargo/config.toml         # Portable Cargo config (justfile auto-enables clang+mold)
├── deny.toml                  # cargo-deny SPDX license & source policy
├── justfile                   # Dev, packaging & CI runner (rootdir/DESTDIR/prefix)
├── NOTICE / LICENSE-{GPL-3.0,MPL-2.0}
├── opencode.jsonc             # Generated OpenCode config (DeepSeek V4 Pro / Flash)
├── i18n/                      # 11 Fluent locales (14,289 keys; 1,299/locale)
├── crates/
│   ├── pulse-telemetry/       # MPL-2.0 3-tier telemetry (8 domains + examples/dump.rs)
│   ├── pulse-config/          # MPL-2.0 v1 schema, RGBA/WCAG theming & budget/poll planner
│   └── cosmic-ext-applet-pulse/# GPL-3.0-only modular applet (applet/, model/, widgets/, views/)
├── data/                      # .desktop, .metainfo.xml, screenshots/, full-color & symbolic SVGs
├── packaging/                 # flatpak/ (.json + cargo-sources.json), cosmic-orbit/
├── docs/                      # PERFORMANCE.md, PUBLISHING.md, i18n/ (10 localized doc suites)
├── .agents/                   # Canonical source: skills/ (5), agents/ (4), hooks/
├── .{claude,codex,opencode}/  # Generated harness adapters
└── scripts/                   # check-{i18n,docs-i18n,flatpak-sources}.py, vendor-offline.py, sync-agents.sh, test-guard.py
```

> **Grok hook rule:** Never create `.grok/hooks/`; Grok loads `.claude/settings.json` natively (avoid double hooks).

---

## `just` Recipes

| Command | Purpose |
| :--- | :--- |
| `just` / `build-release` | Fat-LTO stripped release binary (default); `just help`/`list` lists recipes |
| `just check` / `build` | `cargo check --workspace --all-targets` / debug workspace build |
| `just test` | Workspace + `pulse-telemetry --all-features` tests, `guard.py`, `check-i18n` & `check-docs-i18n` |
| `just check-i18n` / `check-docs-i18n` | 11-locale Fluent (`.ftl`) catalog & Markdown docs parity audits (`--require-all`) |
| `just lint` | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check` |
| `just vendor` / `build-vendored` | Offline distro `vendor.tar` (`vendor/config.toml`) & `--frozen --offline` release build |
| `just install` / `uninstall` | Stage/remove binary, `.desktop`, both SVGs & `metainfo.xml` (`rootdir`/`DESTDIR`/`prefix`) |
| `just deb` / `check-metainfo` | Build `.deb` (`cargo-deb`) / validate `.desktop` & `metainfo.xml` (`--pedantic --no-net`) |
| `just flatpak-sources` / `check-flatpak-sources` | Regenerate/verify `Cargo.lock`↔Flatpak parity, manifest hardening & COSMIC Orbit schema |
| `just sync-agents` / `verify-agents` | Sync `.claude`/`.codex`/`.opencode`/`opencode.jsonc` & verify zero drift |

---

## Verified Live Budget (Pop!_OS 26.04 `cosmic-panel`, `docs/PERFORMANCE.md`)

Measured live on Bonobo WS (`5e87307`/`86c0533`, `M_ARENA_MAX=2` + `malloc_trim(0)`, `TOKIO_WORKER_THREADS=1`):
- **Closed Idle (120s):** Non-GPU/RTD3 `8` thr / `29.16 MiB` RSS (`24.91 MiB` PSS) / `0.083%` core; Active-D0 RTX 5090 `9` thr (`+1` `cuda*`) / `49.24 MiB` RSS / `0.108%` core; Space-Shed GPU `0 kB` NVML / `8` thr; `0` telemetry `execve`, `0` `timerfd_settime`, `2` NVML `ioctl`s/30s.
- **20× Leak Proof, P0 Torture & Open Popover (200% HiDPI):** `20/20` cycles hit `0` leaks (`9↔10` thr, `464↔10,976 kB` SHM, instant `114→83` FDs `<= 0.3 s` on `86c0533`, `~12.2 MiB` trim); P0 overflow/orientation torture PASS (`0` panel errors); Overview `1 Hz` `2.53%` (Paused `1.00%`), tabs `0.58–3.00%`, Settings `0.60%`.
- **11-Locale Release Footprint:** Binary `21.38 MiB` (`22,417,632` B, `+4.31%`), `.deb` `6.23 MiB` (`6,537,296` B, `+2.63%`); `de_DE.UTF-8` Active-D0 idle `51.07 MiB` RSS / `46.68 MiB` PSS (`+844 kB` Anon, `0 kB` SHM delta, `9` thr, `74` FDs).

---

## Living Context Rule (Mandatory)

1. Update `AGENTS.md` & canonical `.agents/` in the same commit when architecture, deps, invariants, recipes, or harness configs change.
2. Edit canonical `.agents/` only — **never hand-edit** `.claude/`, `.codex/`, `.opencode/`, or `opencode.jsonc`.
3. After editing `.agents/` or `scripts/sync-agents.sh`, run `just sync-agents` & `just verify-agents`.
4. Keep `AGENTS.md` <10 KB; put detailed procedures in `.agents/skills/<name>/SKILL.md`.

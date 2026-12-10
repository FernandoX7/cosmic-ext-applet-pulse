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
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` MUST set `Name=Pulse`, `Exec=cosmic-ext-applet-pulse`, `NoDisplay=true`, `X-CosmicApplet=true`, `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, `X-OverflowPriority=10`. **NEVER** add `X-HostWaylandDisplay`.
6. **Strictly Read-Only Telemetry, Zero Telemetry Subprocesses, Zero Privilege Escalation**
   - **NEVER** spawn telemetry subprocesses (`std/tokio::process::Command`, shells), request root/`sudo`/Polkit, or write `/sys`/hardware nodes.
   - Read `/proc`, `/sys`, RTD3-gated `libnvidia-ml.so.1` (check PCI `power/runtime_status` pre-`Nvml::init()`, ADR 0003 15s backoff after 3× 0% samples, post-wake spike filter, safe D3cold `mem::forget` drop when all NVIDIA GPUs are `SuspendedD3`), and Tokio-only `zbus 6` D-Bus (incl. `src/alerts.rs`: `org.freedesktop.portal.Notification` w/ `org.freedesktop.Notifications` fallback, zero `notify-rust`).
   - User-clicked System Monitor launch (`system_monitor_command`, default `cosmic-monitor`, or `flatpak-spawn --host` under `FLATPAK_ID`) uses popover-gated `activation_token_subscription` + `pidfd_open`/`AsyncFd` zero-zombie reaping.
7. **Strict Crate Boundaries & Bus-Aware 3-Tier Telemetry**
   - `crates/pulse-telemetry`: **ZERO** GUI/`libcosmic`/`iced`/`sysinfo`/`regex` deps. `TelemetryEngine` + `PollMask` (`Hot` `OwnedFd`+`pread` / `Warm` open-on-demand incl. `GPU_NVML_PCIE` decoupled from `HWMON_SLOW` / `ColdPush` D-Bus + 60s SMART `TtlCache` w/ manual refresh) & 60s/300s `RingBuffer`s; no persistent FDs on slow I2C/NVMe/EC `hwmon` buses.
   - `crates/pulse-config`: **ZERO** GUI/`libcosmic`/`iced` deps; **ONLY** `cosmic-config` (`macro`), `serde`, `ron`, `pulse-telemetry`. v1 RON schema (`#[serde(default)]`, per-pill `enabled`, `system_monitor_command`, `hidden_nics`/`show_virtual_nics`/`show_vpn_nics`), 3-tier RGBA/WCAG 2.1 theming (13 palettes + RON/JSON bundles), and top-bar/poll planner (`estimate_slot_width_px`, `required_poll_plan`/`required_poll_mask` w/ active-tab Tier-2 gating).
   - `crates/cosmic-ext-applet-pulse`: Thin COSMIC applet (`pulse-poller` OS thread, `PanelRenderKey` dirty-gate, zero-wobble bar, debounced/live `cosmic-config` v1 persistence + sync `PanelFrame`/`PollPlan` updates, `440 px` Frosted-Glass Bento `src/views/{header,footer,overview/*}`, 7 tabs `src/views/tabs/tab_{cpu,gpu,sensors,storage,memory,net,power}.rs`, inline Settings & Customization Studio `src/views/settings/{mod,top_bar,colors,sensors,alerts,general}.rs`, `src/widgets/color_studio.rs` 3-tier popover-native RGBA/Hex/WCAG studio w/ zero `ColorPickerModel`, `src/alerts.rs`, `src/sandbox.rs` Flatpak banner, `OverviewChartCaches`/`TabChartCaches` in `src/widgets/charts.rs`, `a11y`).
8. **Clean-Room Originality, Licensing & Trademark (`TRADEMARK.md` §5)**
   - Clean-room original code/assets only; **NEVER** copy System76 repos or GNOME extensions.
   - Licenses: `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`pulse-telemetry`, `pulse-config`). Every `.rs` starts with `// SPDX-License-Identifier: <id>` and `// Copyright (C) 2026 Fernando Ramirez`.
   - Preserve `LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`, `deny.toml`. Keep display name `Pulse` (no `COSMIC`), `cosmic-ext-` prefix, `"for the COSMIC™ desktop"`.

---

## Workspace & Repository Map

```text
.
├── Cargo.toml                  # Workspace (resolver="3", edition="2024", fat LTO release)
├── .cargo/config.toml          # clang + mold linker (x86_64-unknown-linux-gnu)
├── deny.toml                   # cargo-deny SPDX license & source policy
├── justfile                    # Developer & CI task runner
├── NOTICE                      # COSMIC™ trademark attribution & license summary
├── LICENSE-GPL-3.0             # GNU GPL v3.0 (applet binary)
├── LICENSE-MPL-2.0             # MPL 2.0 (library crates)
├── opencode.jsonc              # Generated OpenCode config (DeepSeek V4 Pro / Flash)
├── crates/
│   ├── pulse-telemetry/        # MPL-2.0 3-tier telemetry (8 domains + examples/dump.rs)
│   ├── pulse-config/           # MPL-2.0 v1 schema, RGBA/WCAG theming & top-bar model
│   └── cosmic-ext-applet-pulse/# GPL-3.0-only applet (src/alerts.rs, src/widgets/color_studio.rs,
│                               #   src/views/settings/{mod,top_bar,colors,sensors,alerts,general}.rs)
├── data/
│   ├── io.github.fernandox7.CosmicExtAppletPulse.desktop
│   └── icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg
├── .agents/                    # Canonical source of truth for all AI harnesses
│   ├── skills/<name>/SKILL.md  # Domain runbooks (5 skills)
│   ├── agents/<name>.md        # Specialist subagents (4 agents, snake_case tools)
│   ├── hooks.json              # Antigravity lifecycle hooks (CWD = .agents/)
│   └── hooks/{guard.py,post-edit-fmt.sh}
├── .claude/                    # Generated adapter (settings.json, skills symlinks, agents)
├── .codex/                     # Generated adapter (config.toml, hooks.json, agents/*.toml)
├── .opencode/                  # Generated adapter (agents/*.md)
└── scripts/sync-agents.sh      # Syncs .agents/ -> .claude/, .codex/, .opencode/, opencode.jsonc
```

> **Grok hook rule:** Never create `.grok/hooks/`; Grok loads `.claude/settings.json` natively, so duplicating hooks causes double execution.

---

## `just` Recipes

| Command | Purpose |
| :--- | :--- |
| `just check` | `cargo check --workspace --all-targets` |
| `just test` | `cargo test --workspace` & `.agents/hooks/guard.py` unit tests |
| `just lint` | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check` |
| `just build` | Debug workspace binary |
| `just build-release` | Fat-LTO stripped release binary |
| `just install` | Install release binary, `.desktop`, & symbolic SVG into `~/.local` (or `PREFIX`) |
| `just uninstall` | Remove installed binary, `.desktop`, & symbolic SVG |
| `just sync-agents` | Regenerate `.claude/`, `.codex/`, `.opencode/`, `opencode.jsonc` from `.agents/` |
| `just verify-agents` | Verify zero drift (`scripts/sync-agents.sh --check`), forbid `CLAUDE.md` / `.grok/hooks/` |

---

## Verified Live Budget (Pop!_OS 26.04 `cosmic-panel`)

Measured live in `cosmic-panel` (`M_ARENA_MAX=2` + `malloc_trim(0)`, `TOKIO_WORKER_THREADS=1`):
- **Closed Idle (60s):** `8` threads (vs. `28–34` stock; `accesskit_unix` adds 2 `zbus 5` threads; active-D0 NVIDIA adds 1 `cuda*` thread + `~21 MB` `.bss`/`.so`), `25.4 MB` RSS (`5.0 MB` anon, `128 kB` shmem; `-26.6 MB` vs. `mimalloc`), `0.033%` single core (`3.98` ctx-sw/s; `1` `timerfd_settime` in 30s `strace`).
- **Slice 5 Popover & 10× Leak Proof (Bonobo WS, active-D0 RTX 5090):** `10×` open/close hit identical `10` thr / `114` FDs / `10.97 MB` shmem open ↔ `9` thr / `83` FDs / `488 kB` shmem closed (`0` leaks); live `1 Hz` Overview = `3.33%` core (`62.1 MB` RSS), settled closed active-D0 = `0.067%` (`50.0 MB` RSS).

---

## Living Context Rule (Mandatory)

1. Update `AGENTS.md` & canonical `.agents/` in the same commit when architecture, deps, invariants, recipes, or harness configs change.
2. Edit canonical `.agents/` only — **never hand-edit** `.claude/`, `.codex/`, `.opencode/`, or `opencode.jsonc`.
3. After editing `.agents/` or `scripts/sync-agents.sh`, run `just sync-agents` & `just verify-agents`.
4. Keep `AGENTS.md` <10 KB; put detailed procedures in `.agents/skills/<name>/SKILL.md`.

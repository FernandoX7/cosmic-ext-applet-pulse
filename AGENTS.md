# Pulse (`cosmic-ext-applet-pulse`) — Agent Instructions

Pulse is a strictly read-only hardware telemetry and sensor monitor applet for the COSMIC™ desktop, targeting **Pop!_OS COSMIC 26.04+ exclusively** (no legacy GNOME, GTK, or X11 fallback support).

- **Display Name:** `Pulse`
- **Summary:** `Hardware telemetry and sensor monitor for the COSMIC™ desktop`
- **Package & Binary:** `cosmic-ext-applet-pulse`
- **App ID:** `io.github.fernandox7.CosmicExtAppletPulse` (single shared constant `pulse_config::APP_ID`)
- **Repository:** `https://github.com/FernandoX7/cosmic-ext-applet-pulse`
- **Copyright:** `2026 Fernando Ramirez`

> **Single-source rule:** This file (`AGENTS.md`) is the sole root instruction file across `agy`, Claude Code (`>= 2.1.277`), Codex, Grok Build, OpenCode, and DeepSeek. **Never create a `CLAUDE.md` shim** (causes double-loading in Grok) and keep `AGENTS.md` strictly **under 10 KB** (<10,000 chars).

---

## Locked Architectural & Policy Invariants

1. **Zero `wgpu` & Exact `libcosmic` Pin**
   - Pin `libcosmic` and `cosmic-config` in `[workspace.dependencies]` to Pop!_OS 26.04 rev `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` features: strictly `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]` (`default-features = false`). **NEVER** enable `"wgpu"` or add nonexistent `"no-wgpu"`.
2. **`TOKIO_WORKER_THREADS` Workaround (`App::Executor` Ignored)**
   - `cosmic::applet::run` ignores custom `App::Executor` and spawns a core-scaled Tokio runtime.
   - Before `cosmic::applet::run`, `main()` MUST default `TOKIO_WORKER_THREADS="1"` (while single-threaded) and cap glibc arenas (`M_ARENA_MAX=2`) to keep idle threads/RSS minimal.
3. **`zbus` Tokio-Only Rule**
   - Always depend on `zbus` with `default-features = false, features = ["tokio"]`; **NEVER** enable default features (`async-io` + `blocking`).
4. **COSMIC Panel Sizing (`suggested_size(bool)`)**
   - Always size icons/widgets with `self.core.applet.suggested_size(bool)` and `suggested_padding(bool)` across horizontal/vertical panels and panel sizes.
5. **Least-Privilege Desktop Entry (Zero `X-HostWaylandDisplay`)**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` MUST set `Name=Pulse`, `Exec=cosmic-ext-applet-pulse`, `NoDisplay=true`, `X-CosmicApplet=true`, `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, `X-OverflowPriority=10`. **NEVER** add `X-HostWaylandDisplay`.
6. **Strictly Read-Only Telemetry, Zero Telemetry Subprocesses, Zero Privilege Escalation**
   - **NEVER** spawn subprocesses (`std::process::Command`, `tokio::process::Command`, shell outs) for telemetry collection, request root/`sudo`/Polkit, or write to `/sys`/hardware nodes.
   - Read telemetry directly in Rust from `/proc`, `/sys`, RTD3-gated `libnvidia-ml.so.1` (check PCI `power/runtime_status` BEFORE `Nvml::init()`), and read-only Tokio-only `zbus 6` D-Bus.
   - User-clicked external System Monitor launch in `crates/cosmic-ext-applet-pulse` is explicitly permitted (`cosmic-monitor` natively, or `flatpak-spawn --host` when `FLATPAK_ID` is set).
7. **Strict Crate Boundaries & Bus-Aware 3-Tier Telemetry**
   - `crates/pulse-telemetry`: **ZERO** GUI/`libcosmic`/`iced`/`sysinfo`/`regex` deps. `TelemetryEngine` + `PollMask` (`Hot` persistent `OwnedFd`+`pread` / `Warm` open-on-demand / `ColdPush` D-Bus + 60s SMART `TtlCache`) and fixed-capacity 60s/300s `RingBuffer`s. Never hold persistent FDs on slow I2C/NVMe/EC `hwmon` buses.
   - `crates/pulse-config`: **ZERO** GUI/`libcosmic`/`iced` deps; **ONLY** `cosmic-config` (`macro`), `serde`, `ron`, and `pulse-telemetry`. Houses v1 RON schema (`#[serde(default)]`), 3-tier RGBA/WCAG 2.1 theming (13 palettes + RON/JSON bundles), and top-bar model (`estimate_slot_width_px`, `required_poll_mask`).
   - `crates/cosmic-ext-applet-pulse`: Thin COSMIC applet (`pulse-poller` OS thread, `PanelRenderKey` dirty-gate, zero-wobble horizontal/vertical top bar, cached `canvas` visuals, `popup_container` shell, `a11y` metadata).
8. **Clean-Room Originality, Licensing & Trademark (`TRADEMARK.md` §5)**
   - Clean-room original code/assets only; **NEVER** copy from System76 repos or GNOME extensions.
   - Licenses: `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`pulse-telemetry`, `pulse-config`). Every `.rs` starts with `// SPDX-License-Identifier: <id>` and `// Copyright (C) 2026 Fernando Ramirez`.
   - Preserve `LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`, `deny.toml`. Keep display name `Pulse` (no `COSMIC`), `cosmic-ext-` prefix, and `"for the COSMIC™ desktop"`.

---

## Workspace & Repository Map

```text
.
├── Cargo.toml                  # Workspace (resolver = "3", edition = "2024", fat LTO release)
├── .cargo/config.toml          # clang + mold linker for x86_64-unknown-linux-gnu
├── deny.toml                   # cargo-deny SPDX license & source policy
├── justfile                    # Developer & CI task runner
├── NOTICE                      # System76 COSMIC™ trademark attribution & license summary
├── LICENSE-GPL-3.0             # Official GNU GPL v3.0 text (applet binary)
├── LICENSE-MPL-2.0             # Official MPL 2.0 text (library crates)
├── opencode.jsonc              # Generated OpenCode config (DeepSeek V4 Pro / Flash)
├── crates/
│   ├── pulse-telemetry/        # MPL-2.0 bare-metal 3-tier telemetry (8 domains + examples/dump.rs)
│   ├── pulse-config/           # MPL-2.0 v1 schema, 3-tier RGBA/WCAG theming & top-bar model
│   └── cosmic-ext-applet-pulse/# GPL-3.0-only libcosmic panel applet binary
├── data/
│   ├── io.github.fernandox7.CosmicExtAppletPulse.desktop
│   └── icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg
├── .agents/                    # Canonical source of truth for all AI harnesses
│   ├── skills/<name>/SKILL.md  # Domain runbooks (5 skills)
│   ├── agents/<name>.md        # Specialist subagents (4 agents, snake_case tools for agy)
│   ├── hooks.json              # Antigravity lifecycle hooks (CWD = .agents/)
│   └── hooks/{guard.py,post-edit-fmt.sh}
├── .claude/                    # Generated thin adapter (settings.json, skills symlinks, agents)
├── .codex/                     # Generated thin adapter (config.toml, hooks.json, agents/*.toml)
├── .opencode/                  # Generated thin adapter (agents/*.md)
└── scripts/sync-agents.sh      # Syncs .agents/ -> .claude/, .codex/, .opencode/, opencode.jsonc
```

> **Grok hook rule:** Never create `.grok/hooks/`; Grok natively loads `.claude/settings.json` via vendor compatibility, so duplicating hooks causes double execution.

---

## `just` Recipes

| Command | Purpose |
| :--- | :--- |
| `just check` | Run `cargo check --workspace --all-targets` |
| `just test` | Run `cargo test --workspace` and `.agents/hooks/guard.py` unit tests |
| `just lint` | Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo deny check` |
| `just build` | Build debug workspace binary |
| `just build-release` | Build fat-LTO stripped release binary |
| `just install` | Install release binary, `.desktop` file, and symbolic SVG icon into `~/.local` (or `PREFIX`) |
| `just uninstall` | Remove installed binary, `.desktop` file, and symbolic SVG icon |
| `just sync-agents` | Regenerate `.claude/`, `.codex/`, `.opencode/`, and `opencode.jsonc` from canonical `.agents/` |
| `just verify-agents` | Verify zero drift (`scripts/sync-agents.sh --check`) and forbid `CLAUDE.md` / `.grok/hooks/` |

---

## Verified Live Budget (Pop!_OS 26.04 `cosmic-panel`)

Measured live inside `cosmic-panel` (60s closed idle, glibc `M_ARENA_MAX=2` + `malloc_trim(0)`):
- **Threads:** `8` at `TOKIO_WORKER_THREADS=1` vs. `9` at `=2` and `28–34` in stock COSMIC applets (0 `zbus 6` `async-io`/`blocking` threads — upstream `libcosmic` `a11y`/`accesskit_unix@6c20249` still pulls `zbus 5/async-io` for 1 `async-io` + 1 `blocking-1`; active-D0 NVIDIA adds 1 `cuda*` thread).
- **Closed RSS:** `25.4 MB` (`5.0 MB` anon, `128 kB` shmem) at `=1` vs. `25.9 MB` at `=2` and `52.0 MB` with `mimalloc` (glibc wins `-26.6 MB`); active-D0 `libnvidia-ml.so` adds `~21 MB` driver `.bss`/`.so`.
- **Closed Idle CPU & Wakeups:** `0.033%` single core (2 ticks/60s; 3.98 ctx-sw/s at `=1` vs. 5.08/s at `=2`; `PerformancePro` active-D0 `0.43%`); 30s live `strace -f -c` confirmed **1** `timerfd_settime` call total (zero 10–30 ms `timerfd` loops).

---

## Living Context Rule (Mandatory)

1. Update `AGENTS.md` and canonical `.agents/` files in the same commit whenever architecture, deps, invariants, recipes, or harness configs change.
2. Edit canonical `.agents/` sources only — **never hand-edit** `.claude/`, `.codex/`, `.opencode/`, or `opencode.jsonc`.
3. After editing `.agents/` or `scripts/sync-agents.sh`, run `just sync-agents` and `just verify-agents`.
4. Keep `AGENTS.md` under 10 KB; put detailed procedures in `.agents/skills/<name>/SKILL.md`.

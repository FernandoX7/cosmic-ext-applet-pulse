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
   - `libcosmic` features are strictly: `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]` with `default-features = false`.
   - **NEVER** enable `"wgpu"` (avoids GPU/VRAM/startup overhead in a lightweight panel applet) and **NEVER** add a nonexistent `"no-wgpu"` feature.
2. **`TOKIO_WORKER_THREADS` Workaround (`App::Executor` Ignored)**
   - `libcosmic`'s applet runner ignores custom `App::Executor` implementations and spawns a multi-threaded Tokio runtime scaled to host core count.
   - Before invoking `cosmic::applet::run`, `main()` MUST default `TOKIO_WORKER_THREADS` (e.g., `"1"` when unset, while no other threads exist yet) to cap idle thread count and RSS.
3. **`zbus` Tokio-Only Rule**
   - Always configure `zbus` via workspace dependency with `default-features = false, features = ["tokio"]`.
   - **NEVER** depend on `zbus` with default features; doing so pulls in `async-io` + `blocking` and creates a redundant executor thread pool alongside Tokio.
4. **COSMIC Panel Sizing (`suggested_size(bool)`)**
   - Always size applet icons and panel widgets using `self.core.applet.suggested_size(true)` (symbolic icons) / `suggested_size(bool)` and `suggested_padding(bool)` so Pulse scales across horizontal/vertical panels and panel sizes.
5. **Least-Privilege Desktop Entry (Zero `X-HostWaylandDisplay`)**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` MUST set `Name=Pulse`, `Exec=cosmic-ext-applet-pulse`, `NoDisplay=true`, `X-CosmicApplet=true`, `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, `X-OverflowPriority=10`.
   - **NEVER** add `X-HostWaylandDisplay` to any `.desktop` file.
6. **Strictly Read-Only, Zero Subprocesses, Zero Privilege Escalation**
   - **NEVER** spawn subprocesses (`std::process::Command`, `tokio::process::Command`, shell outs like `sensors`, `nvidia-smi`, `lsblk`, `dmidecode`).
   - **NEVER** request root, `sudo`, or Polkit prompts, and never write to `/sys` or hardware control nodes.
   - Read kernel telemetry directly in Rust from `/proc`, `/sys`, dynamic `libnvidia-ml.so.1` (RTD3-gated via PCI `power/runtime_status` BEFORE `Nvml::init()`), and read-only Tokio-only `zbus 6` D-Bus endpoints.
7. **Strict Crate Boundaries & Bus-Aware 3-Tier Telemetry**
   - `crates/pulse-telemetry`: **ZERO** GUI / `libcosmic` / `iced` / `sysinfo` / `regex` dependencies. Uses `TelemetryEngine` + `PollMask` (`Hot` persistent `OwnedFd` + `rustix::io::pread` / `Warm` open-on-demand / `ColdPush` D-Bus + 60s SMART `TtlCache`) and fixed-capacity zero-reallocation 60s/300s `RingBuffer`s. Never hold persistent FDs on slow I2C/NVMe/EC `hwmon` buses.
   - `crates/pulse-config`: **ZERO** GUI / `libcosmic` dependencies; depends **ONLY** on `cosmic-config`, `serde`, and `ron`.
   - `crates/cosmic-ext-applet-pulse`: Thin COSMIC applet UI consuming `pulse-config` and `pulse-telemetry`.
8. **Clean-Room Originality, Licensing & Trademark (`TRADEMARK.md` §5)**
   - Write clean-room original code and assets only; **NEVER** copy code or icons from System76 repositories or GNOME extensions.
   - Licenses: `GPL-3.0-only` for `crates/cosmic-ext-applet-pulse`; `MPL-2.0` for `crates/pulse-telemetry` and `crates/pulse-config`.
   - Every `.rs` source file MUST start with `// SPDX-License-Identifier: <id>` and `// Copyright (C) 2026 Fernando Ramirez`.
   - Preserve root `LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`, and `deny.toml` (only GPL-3.0/MPL-2.0-compatible licenses allowed).
   - Never include `COSMIC` in the display name (`Pulse`); always keep the `cosmic-ext-` community prefix and `"for the COSMIC™ desktop"` phrasing.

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
│   ├── pulse-config/           # MPL-2.0 APP_ID & CosmicConfigEntry (cosmic-config+serde+ron)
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

## Living Context Rule (Mandatory)

Documentation and harness configs are part of the build contract:

1. Whenever you change workspace structure, crate dependencies, architectural invariants, `just` recipes, skills, subagents, or hook guardrails, **update `AGENTS.md` and the canonical files under `.agents/` in the same commit**.
2. Always edit canonical sources under `.agents/` — **never hand-edit generated files** in `.claude/`, `.codex/`, `.opencode/`, or `opencode.jsonc`.
3. After any edit to `.agents/` or `scripts/sync-agents.sh`, run `just sync-agents` followed by `just verify-agents`.
4. Keep `AGENTS.md` concise and strictly under 10 KB; move detailed procedures into `.agents/skills/<name>/SKILL.md` (see `.agents/skills/maintain-agent-docs/SKILL.md`).

# Contributing to Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <strong>English</strong> |
  <a href="docs/i18n/de/CONTRIBUTING.md">Deutsch</a> |
  <a href="docs/i18n/es/CONTRIBUTING.md">Español</a> |
  <a href="docs/i18n/fr/CONTRIBUTING.md">Français</a> |
  <a href="docs/i18n/it/CONTRIBUTING.md">Italiano</a> |
  <a href="docs/i18n/ja/CONTRIBUTING.md">日本語</a> |
  <a href="docs/i18n/ko/CONTRIBUTING.md">한국어</a> |
  <a href="docs/i18n/pl/CONTRIBUTING.md">Polski</a> |
  <a href="docs/i18n/pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="docs/i18n/ru/CONTRIBUTING.md">Русский</a> |
  <a href="docs/i18n/zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Thank you for your interest in contributing to **Pulse**, a strictly read-only hardware telemetry and sensor monitor applet for the COSMIC™ desktop (Pop!_OS 26.04+ exclusively).

---

## Prerequisites

- **Target OS / Desktop:** Pop!_OS COSMIC 26.04+ (Wayland-native `cosmic-panel`; no GNOME, GTK, or X11 fallback).
- **Rust Toolchain:** Stable Rust `>= 1.93` (`edition = "2024"`, `resolver = "3"`) with `rustfmt` and `clippy`.
- **System Build Libraries (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Recommended Developer Tools:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, optional for `.deb` builds)
  - Optional faster linking on `x86_64`: installing `clang` and `mold` is auto-detected locally by `justfile` without hardcoding them in `.cargo/config.toml`.

---

## Workspace Architecture & Crate Boundaries

Pulse enforces strict crate isolation so telemetry and configuration logic stay completely decoupled from GUI toolkits:

| Crate | License | Responsibility & Dependency Boundary |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Headless, strictly read-only Linux hardware telemetry across 8 domains (CPU, Memory/ZRAM, `hwmon`, NVIDIA RTD3-gated NVML, Intel/AMD DRM, Storage/SMART, Network/Wi-Fi, Power/Battery). **Zero** `libcosmic`, `iced`, `wgpu`, `sysinfo`, or `regex` dependencies. Optional `dbus` feature uses Tokio-only `zbus 6`. |
| `crates/pulse-config` | `MPL-2.0` | Versioned `cosmic-config` v1 (RON) schema, 3-tier RGBA/WCAG 2.1 theming engine (13 curated palettes + RON/JSON theme bundles), zero-syscall `DeviceCapabilities` model, and visibility-aware `TopBarFitPlan` space-budget / poll-plan planner. **Only** depends on `cosmic-config` (`macro`), `serde`, `ron`, and `pulse-telemetry`. **Zero** GUI/`libcosmic`/`iced` dependencies. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Thin COSMIC panel applet binary (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): `pulse-poller` OS thread, zero-wobble top-bar pills, 440 px Frosted-Glass Bento Overview, 7 deep-dive diagnostic tabs, inline Settings & Color Studio, D-Bus Portal notifications, and Fluent localization (`i18n/`). |

---

## Locked Architectural & Policy Invariants

Pull requests that violate any of these invariants will be rejected:

1. **Exact `libcosmic` Pin & Zero `wgpu` Feature:**
   - `libcosmic` and `cosmic-config` are pinned in `[workspace.dependencies]` to Pop!_OS 26.04 rev `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` uses `default-features = false` with `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. **Never** enable `"wgpu"` or `"no-wgpu"`.
2. **Single-Threaded Tokio & Bounded Glibc Arenas:**
   - `main()` sets `TOKIO_WORKER_THREADS="1"` (unless explicitly overridden by the user) and `M_ARENA_MAX=2` before invoking `cosmic::applet::run`, and calls `malloc_trim(0)` on popover close. Do not spawn unbounded background thread pools.
3. **Tokio-Only `zbus 6`:**
   - `zbus` must stay `default-features = false, features = ["tokio"]`. Never pull in `async-io` or `blocking`.
4. **Strictly Read-Only Telemetry & Zero Privilege Escalation:**
   - **Never** spawn subprocesses (`Command`, shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) for telemetry.
   - **Never** request `sudo`, Polkit, or write to `/sys` / hardware control nodes (no fan-curve writing, no overclocking, no power-profile mutation).
   - **Never** wake an RTD3-suspended NVIDIA GPU (`power/runtime_status != "active"` must skip NVML; preserve ADR 0003 idle backoff and safe D3cold drop semantics).
   - Never open persistent FDs on slow I2C/NVMe/ACPI `hwmon` buses; keep `Hot` (`OwnedFd` + `pread`) vs. `Warm` (open-on-demand) vs. `ColdPush` (D-Bus / TTL cache) tiers clean.
5. **Least-Privilege Desktop Entry & Flatpak Permissions:**
   - **Never** add `X-HostWaylandDisplay` to `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`.
   - Keep Flatpak permissions minimal (`--device=dri`, never `--device=all` or `--filesystem=/sys/*`).
6. **Trademark Compliance (`NOTICE`):**
   - Keep the display name `Pulse` (never `COSMIC Pulse`), package/binary prefix `cosmic-ext-`, summary `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"`, and permanent `APP_ID = io.github.fernandox7.CosmicExtAppletPulse`.

---

## Clean-Room Originality & SPDX Headers

- All code, shaders/canvases, icons, and documentation must be **clean-room original work**. Do **not** copy code or assets from System76 repositories, GNOME extensions (such as Astra Monitor), or third-party applets.
- Every `.rs` source file **must** begin with the matching SPDX identifier and copyright header:
  - In `crates/cosmic-ext-applet-pulse/`:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - In `crates/pulse-telemetry/` and `crates/pulse-config/`:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- All new third-party crates must pass `cargo deny check` against `deny.toml`'s GPL-3.0-only / MPL-2.0 compatible license allowlist.

---

## Localization Contributions (`i18n/` & `docs/i18n/`)

### UI Localization (`i18n/`)

Pulse uses [Project Fluent](https://projectfluent.org/) via `i18n-embed` and `rust-embed` with 11 Wave-1 LTR translation catalogs stored in `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; `14,289` total keys; `1,299` keys per locale).

To add or improve a UI translation:

1. Copy `i18n/en/cosmic_ext_applet_pulse.ftl` to `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (or edit an existing catalog under `i18n/`).
2. Translate the message values while preserving Fluent message keys, `{ $variable }` placeholders, and trademark/brand tokens (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`) verbatim.
3. Keep short panel labels, tab titles, and badge labels concise so they satisfy `PanelStr` (`<= 32` B), `A11yStr` (`<= 64` B), and `440 px` popover width budgets.
4. Run `just check-i18n` and `just test` to verify all FTL catalogs parse cleanly with 100% key/variable parity and zero formatting errors.

When adding new user-facing UI strings in `crates/cosmic-ext-applet-pulse/src/`, always add the key to `i18n/en/cosmic_ext_applet_pulse.ftl` (and keep all 11 locales synchronized) and reference it through the `fl!()` macro rather than hardcoding English literals.

### Documentation Translations (`docs/i18n/`)

Canonical English documentation lives at the repository root (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) and `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). Translated documentation mirrors live under `docs/i18n/<locale>/` for all 10 non-English Wave-1 locales (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

To contribute or update a documentation translation:

1. Use the corresponding canonical English file as the authoritative source of truth.
2. Preserve all code blocks, shell commands, CLI flags, empirical benchmark figures, Mermaid diagrams, and trademark/brand names (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`) verbatim.
3. Keep relative links valid from `docs/i18n/<locale>/` (for example, `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md`, and sibling `../<other-locale>/...` language switcher links).
4. Submit focused DCO-signed `docs(i18n): ...` commits.

---

## Verification Workflow

Run the full verification suite before opening a pull request:

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests, and check-i18n
just check-i18n            # Strict 11-locale Fluent catalog audit (--require-all)
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just verify-agents         # Confirm zero drift across generated AI harness adapters
just check-metainfo        # Validate .desktop entry and AppStream metainfo.xml (--pedantic --no-net)
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

### Offline Packaging & Staged Install Verification

For distro packagers and release testing, `justfile` supports offline Cargo vendoring (`vendor.tar` with `vendor/config.toml`, leaving `.cargo/config.toml` untouched) and staged installs via `rootdir`, `DESTDIR`, and `prefix`:

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

If you modify architecture, invariants, recipes, or `.agents/` definitions, update `AGENTS.md` (keeping it under 10 KB) and `.agents/` only — never hand-edit `.claude/`, `.codex/`, `.opencode/`, or `opencode.jsonc` — then run `just sync-agents && just verify-agents`.

---

## Commit Conventions & Developer Certificate of Origin (DCO)

1. **Conventional Commits:** Prefix commit titles with a clear type and optional scope:
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **DCO Sign-Off (Required):** Every commit must include a `Signed-off-by:` trailer certifying you have the legal right to contribute the work under Pulse's licenses (`GPL-3.0-only` / `MPL-2.0`):

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Keep pull requests focused on a single concern, include unit tests for parsers/config/UI state changes, and document any performance impact on idle threads, RSS, or CPU wakeups.

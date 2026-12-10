# Pulse

**Hardware telemetry and sensor monitor for the COSMIC™ desktop**

[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![License: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-blue.svg)](NOTICE)
[![Target: Pop!_OS COSMIC 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7.svg)](https://system76.com/cosmic)

Pulse (`cosmic-ext-applet-pulse`, App ID `io.github.fernandox7.CosmicExtAppletPulse`) is a clean-room, strictly read-only hardware telemetry and sensor monitor panel applet built natively for **Pop!_OS COSMIC™ 26.04+** using `libcosmic` and `cosmic-config`.

It pairs a zero-wobble, composable top-bar monitor with a **440 px Frosted-Glass Bento Overview**, **7 deep-dive diagnostic tabs**, an **inline Settings & Customization Studio**, and a **bus-aware 3-tier Linux telemetry engine** engineered to keep closed-panel idle threads, RAM, and CPU wakeups near zero — without ever waking a D3cold-suspended discrete GPU or spawning telemetry subprocesses.

---

## Screenshots

| Dark Theme — Frosted-Glass Bento Overview | Light Theme — Frosted-Glass Bento Overview |
| :---: | :---: |
| ![Pulse Frosted-Glass Bento Overview — Dark Theme](data/screenshots/pulse-dark-overview.png) | ![Pulse Frosted-Glass Bento Overview — Light Theme](data/screenshots/pulse-light-overview.png) |

| Multi-GPU Diagnostic Tab | Sensors & Fans Deep Dive |
| :---: | :---: |
| ![Pulse Multi-GPU Diagnostic Tab](data/screenshots/pulse-dark-gpu-tab.png) | ![Pulse Sensors & Fans Diagnostic Tab](data/screenshots/pulse-dark-sensors-tab.png) |

| Top-Bar Space-Budget Studio | 3-Tier RGBA & WCAG 2.1 Color Studio |
| :---: | :---: |
| ![Pulse Inline Settings & Top-Bar Space-Budget Studio](data/screenshots/pulse-dark-settings.png) | ![Pulse 3-Tier RGBA & WCAG 2.1 Color Studio](data/screenshots/pulse-dark-color-studio.png) |

---

## Features

- **Zero-Wobble Composable Top Bar:**
  - Adapts seamlessly to horizontal and vertical COSMIC panels (`suggested_size(bool)` / `suggested_padding(bool)`).
  - Deterministic fixed-width slot sizing (`estimate_slot_width_px`) and priority-aware **Panel Space Budgeting** (`TopBarFitPlan` + `X-OverflowMinSize=1`) eliminate horizontal jitter, gracefully shed trailing pills when the panel narrows, and prevent `cosmic-panel` overflow freezes.
  - **5 one-click layout presets** (*Minimalist*, *Performance Pro*, *Thermal Watcher*, *Power Bar*, *Micro Rings Only*), per-pill enable/reorder toggles, separators (`Pipe`, `Dot`, `Gap`), inline `tiny-skia` sparklines, radial rings, bars, per-core mini bars, and custom `hwmon` sensor pinning.
  - `PanelRenderKey` dirty-gating skips redundant redraws when displayed values have not changed.
- **440 px Frosted-Glass Bento Overview:**
  - Opens natively via COSMIC `app_popup` / `destroy_popup` for authentic Frosted Glass blur and `radius_m` corner clipping.
  - **5 interactive summary cards** (click any card to jump straight to its diagnostic tab): **CPU** (60 s sparkline + per-core grid + package thermal badge), **Multi-GPU** (NVIDIA NVML + Intel/AMD DRM + PCI D3cold badge + VRAM bar), **Fans & Thermals** (semicircle RPM gauges + DDR5/NVMe/Wi-Fi/chipset thermal pills), **Memory** (Used/Cache/Free segmented donut + ZRAM ratio + Swap), and full-width **Storage** (R/W sparkline + mount capacity + SMART health).
- **7 Deep-Dive Diagnostic Tabs:**
  - **CPU:** `60s` / `5m` toggleable area sparkline, utilization breakdown, per-core matrix with sparse/hybrid `coretemp` correlation, `cpufreq` governor/frequencies, load average, and top-5 CPU processes.
  - **GPU:** Multi-GPU selector, RTD3 D3cold sleep guard, clocks, power draw, VRAM/GTT, decoupled `PCIe` TX/RX throughput, and opt-in same-UID DRM `/proc/<pid>/fdinfo` engine utilization.
  - **Memory:** Segmented RAM donut, `60s` / `5m` history, ZRAM compression ratio, disk swap devices, and top-5 RAM processes.
  - **Sensors:** Top Fans quick-strip with semicircle RPM gauges, PWM duty readouts, one-click Pin-to-Top-Bar toggles, and a full grouped Linux `hwmon` chip tree (`coretemp`, `acpi_fan`, `spd5118` DDR5 DIMMs, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, GPU `hwmon`).
  - **Storage:** Per-device dual-series Read/Write sparklines, `UDisks2` NVMe/ATA SMART health diagnostics (60 s `TtlCache` with one-click manual refresh), and mounted filesystem capacity bars.
  - **Network:** Physical aggregate RX/TX summary, Virtual/Container and VPN/Tailscale filters, per-NIC dual-series sparklines, session & boot byte totals, error/drop counters, and conditional `NetworkManager` Wi-Fi SSID/signal metadata.
  - **Power:** AC mains status, per-battery charge/discharge wattage, time remaining, battery health/cycle counts, read-only charge thresholds, and `system76-power` / `UPower.PowerProfiles` active profile & switchable graphics mode.
- **Inline Settings & Customization Studio (5 Sub-Tabs):**
  - **Top Bar** (live inert mini-preview strip, Panel Space Budget meter, presets with pixel widths, priority-ordered composer with live `Hidden — no space` shedding badges), **Colors** (3-tier RGBA/HSVA/Hex/WCAG 2.1 Color Studio), **Sensors** (search, aliases, hide/show sensors & NICs, hardware probes), **Alerts** (threshold rules & cooldown), and **General** (poll intervals, units, custom System Monitor command, full RON config backup/restore).
- **Zero-Permission Desktop Threshold Alerts:**
  - Hysteresis + cooldown alert evaluator dispatching over XDG Desktop Portal (`org.freedesktop.portal.Notification`) with graceful fallback to `org.freedesktop.Notifications` — zero `notify-rust` dependency and zero extra Flatpak D-Bus holes.
- **Flatpak Sandbox Awareness & Safe System Monitor Launch:**
  - Cached once via `OnceLock`, displays a Frosted-Glass-safe inline notice inside sandbox-restricted views (host PIDs / host mounts), and launches `cosmic-monitor` (or a user-configured command via `flatpak-spawn --host` under Flatpak) with Wayland XDG activation tokens and zero-zombie `pidfd_open` + `AsyncFd` reaping.
- **11-Language Localization (`i18n/`):**
  - Powered by [Project Fluent](https://projectfluent.org/) (`i18n-embed` / `rust-embed`) with 11 complete LTR locales (`14,036` total keys; `1,276` keys per locale), automatic COSMIC desktop locale negotiation, Slavic CLDR 4-form plurals, and localized `.desktop` metadata.

---

## Measured Performance Budget

All figures below were measured live inside Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` on a **System76 Bonobo WS** (Intel Core Ultra 9 275HX 24-core, NVIDIA GeForce RTX 5090 Laptop GPU driver `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`). Full methodology, `/proc/<pid>/task/*/comm` thread roster, `strace -c` syscall table, 20× leak proof, and reproducible commands are published in [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md).

| Metric | Target Budget | Live Measured Result | Notes |
| :--- | :--- | :--- | :--- |
| **Release Binary Size** | Compact, zero GPU libs | **`21.26 MiB`** (`22,297,312` B) | Fat LTO, stripped (incl. 11 Fluent locales / 14,036 keys, `+3.75%` vs. 1-locale baseline; `.deb` `6.19 MiB`); `ldd` links only `libxkbcommon`, `libgcc_s`, `libm`, `libc` (zero Vulkan/EGL/hard-linked NVML) |
| **Closed Idle Threads (non-GPU / RTD3)** | `<= 8` threads | **`8` threads** (`8` min / `8` max) | `TOKIO_WORKER_THREADS=1`, single `pulse-poller` OS thread; `0` NVIDIA/CUDA libs mapped |
| **Closed Idle Threads (active-D0 NVML)** | Document exact delta | **`9` threads** | `+1` `cuda0000b00002d` NVIDIA driver thread when dGPU is held in active PCI D0 |
| **Space-Shed GPU Zero-NVML** | Shed GPU skips NVML | **`0 kB` NVML / `8` threads** | Trailing enabled GPU pill shed for panel space maps `0` NVIDIA/CUDA `.so` files (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **Closed Idle RSS (non-GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FDs; glibc `M_ARENA_MAX=2` |
| **Closed Idle RSS (active-D0 NVML)** | Document exact delta | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | `+20.09 MiB` NVIDIA driver delta (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FDs |
| **Closed Idle CPU (120 s)** | `< 0.5%` of 1 core | **`0.083%`** non-GPU / **`0.108%`** active-D0 | **`-23.1%`** / **`-13.4%`** vs. pre-hardening baseline at `2 s` closed poll cadence |
| **`strace` Steady-State Hygiene** | `0` `execve`, `0` `timerfd` loops | **`0` telemetry `execve`**, **`0` `timerfd_settime`** | `48.19` syscalls/s non-GPU (`888` `pread64` vs. `10` `openat` in `62.7 s`); only **`2` NVML `ioctl`s in `32.6 s`** (ADR 0003 15 s backoff) |
| **20× Popover Open/Close Leak Proof** | `0` leaks | **`0` thread, SHM & FD leaks** (20/20) | `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` SHM, instant `114 → 83` FDs at `+0.3 s` (`5/5` verified on `86c0533`); `~12.2 MiB` trimmed/close |
| **Open Popover CPU (440 px @ 200% HiDPI)** | Honest live measurement | **`2.53%`** Overview (`1 Hz`, **`-11.8%`**) | Paused (`0 Hz`): `1.00%` (`0.25%` UI); 7 tabs: **`0.58%–3.00%`** (**GPU `-31.6%`**, **Storage `-46.4%`**, **Power `-30.1%`**); Settings: **`0.60%`** |
| **P0 Overflow & Resilience Stress Tests** | Zero freezes / crashes / panics | **All PASS** | All 5 presets + 8 modules @ Large font (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` w/ Settings open (`0` panel/popup errors), plus theme & corrupt RON stress |

> **Thread transparency:** Pulse's own D-Bus layer (`zbus 6.6.0`) is strictly Tokio-only with zero `async-io`/`blocking` dependencies; the lone `async-io` + `blocking-1` threads belong exclusively to upstream `libcosmic` `a11y` (`accesskit_unix@6c20249` → `zbus 5.19.0`). See [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) for the complete thread breakdown.

---

## How Pulse Compares

Each monitor below serves a distinct ecosystem or design goal. Here is an honest architectural comparison of where Pulse fits:

| Capability | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Existing COSMIC System Monitor Applets** *(e.g. `minimon`, `sysinfo`-based)* |
| :--- | :--- | :--- | :--- |
| **Target Desktop** | Pop!_OS COSMIC™ 26.04+ native (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | COSMIC™ Panel (`libcosmic`) |
| **Renderer / GPU Init** | `tiny-skia` software rendering (zero `wgpu` feature enabled) | GNOME Shell compositor (Clutter/Cogl) | Typically default `libcosmic` (`wgpu` / Vulkan init) or minimal text |
| **Runtime Thread & Heap Tuning** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Runs inside `gnome-shell` JS process | Typically default core-scaled Tokio runtime |
| **Telemetry Collection** | Bus-aware 3-tier Rust (`Hot` `OwnedFd`+`pread64` / `Warm` on-demand / `ColdPush` D-Bus) | GJS + `libgtop` + periodic CLI/sysfs probes | Typically `sysinfo` crate snapshots |
| **Zero Telemetry Subprocesses** | Yes — strictly zero shells / CLI tools | Partial (uses helper tools like `nvidia-smi` / `sensors` for some backends) | Usually yes (via `sysinfo`) |
| **NVIDIA RTD3 D3cold Protection** | Pre-init PCI `runtime_status` gate + ADR 0003 15 s idle backoff + safe D3cold drop | Configurable polling / external tool | Often absent or wakes dGPU on poll |
| **Deep Diagnostics & Sensors** | 440 px Frosted-Glass Bento Overview + 7 tabs (incl. full `hwmon`, SMART, ZRAM, Power) | Rich GNOME popup menus & graphs | Compact top-bar / lightweight popup summary |
| **Theming & Accessibility** | Inline 3-tier RGBA/WCAG 2.1 Color Studio, 13 palettes, RON/JSON bundles, `a11y` | Extensive GNOME style settings | Inherits basic COSMIC theme / accent |
| **Privilege Posture** | Strictly read-only, zero `sudo`/Polkit, zero `X-HostWaylandDisplay`, Flatpak `--device=dri` | GNOME Shell extension (in-process) | Varies by applet |

---

## Installation

### 1. COSMIC Store / Flatpak (Recommended for Sandboxed Installs)

Once published in [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak), search for **Pulse** in **COSMIC Store**, or install from the terminal:

```bash
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Inside the Flatpak sandbox, Linux PID namespace isolation restricts host `/proc/<pid>` process lists and host mounts. Pulse keeps its sandbox strictly least-privilege (`--device=dri` only, zero `--filesystem=host`) and displays a subtle one-click **Open System Monitor** helper in those views. If you want full un-sandboxed host process and mount inspection inside Pulse itself, install the native `.deb` package below.

### 2. Native `.deb` Package (Recommended for Full Host Telemetry)

Download the latest `.deb` and `SHA256SUMS` from [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases):

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Or build the `.deb` locally from source (requires [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Build from Source

Install the Rust stable toolchain (`edition = "2024"`), [`just`](https://github.com/casey/just), and native Pop!_OS build headers:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Clone and install into `~/.local` (default) or a custom prefix (both `prefix=...` and `PREFIX=...` are supported):

```bash
git clone https://github.com/FernandoX7/cosmic-ext-applet-pulse.git
cd cosmic-ext-applet-pulse

# User-local install (~/.local/bin, ~/.local/share/...)
just install

# Or system-wide / custom prefix
just prefix=/usr/local install
# PREFIX=/usr/local just install

# Uninstall
just uninstall
```

### Adding Pulse to Your COSMIC Panel

1. Open **COSMIC Settings** → **Desktop** → **Panel** (or **Dock**).
2. Click **Configure panel applets** → **Add applet**.
3. Select **Pulse** and place it in your preferred panel section (Start, Center, or End).

---

## Theming & Customization Studio

Open the **Settings** gear in Pulse's popover header and switch to **Colors** to customize every visual layer without leaving the panel:

- **Tier 1 — 13 Curated Palettes:** *System Native (Live Accent)* (tracks your COSMIC theme, accent, light/dark, and high-contrast mode live), *Teal & Amber*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Thermal Heatmap*, *Monochrome*, and *Cyberpunk Neon*.
- **Tier 2 — Per-Module & Per-Element Overrides:** Fine-tune colors and fill opacity independently across all 8 hardware domains (CPU, GPU, Memory, Sensors, Storage, Network, Power, Alerts).
- **Tier 3 — Popover-Native RGBA / HSVA / Hex Studio & WCAG 2.1 Contrast Guard:** Adjust RGBA/HSVA sliders, paste `#RRGGBB` / `#RRGGBBAA` hex codes, configure threshold color ramps (Normal → Warning → Critical), and enable automatic **WCAG 2.1 AA / AAA** contrast adjustment against the active COSMIC panel and popover surfaces.
- **Shareable Theme Bundles:** Export and import deterministic **RON** or compact **JSON** theme bundles (validated and size-capped at 64 KiB) directly inside the Colors tab.

---

## Supported Languages

Pulse ships with **11 complete LTR locales** (`14,036` total Fluent keys; `1,276` keys per locale) embedded via [`i18n-embed`](https://crates.io/crates/i18n-embed) and [Project Fluent](https://projectfluent.org/), alongside localized `.desktop` `Comment[]` and `Keywords[]` entries:

| Locale | Language | Catalog |
| :--- | :--- | :--- |
| `en` | English *(canonical fallback)* | `i18n/en/cosmic_ext_applet_pulse.ftl` |
| `de` | German (*Deutsch*) | `i18n/de/cosmic_ext_applet_pulse.ftl` |
| `es` | Spanish (*Español*) | `i18n/es/cosmic_ext_applet_pulse.ftl` |
| `fr` | French (*Français*) | `i18n/fr/cosmic_ext_applet_pulse.ftl` |
| `pt-BR` | Portuguese — Brazil (*Português (Brasil)*) | `i18n/pt-BR/cosmic_ext_applet_pulse.ftl` |
| `ru` | Russian (*Русский*) | `i18n/ru/cosmic_ext_applet_pulse.ftl` |
| `zh-Hans` | Simplified Chinese (*简体中文*) | `i18n/zh-Hans/cosmic_ext_applet_pulse.ftl` |
| `pl` | Polish (*Polski*) | `i18n/pl/cosmic_ext_applet_pulse.ftl` |
| `it` | Italian (*Italiano*) | `i18n/it/cosmic_ext_applet_pulse.ftl` |
| `ja` | Japanese (*日本語*) | `i18n/ja/cosmic_ext_applet_pulse.ftl` |
| `ko` | Korean (*한국어*) | `i18n/ko/cosmic_ext_applet_pulse.ftl` |

- **Automatic COSMIC Desktop Locale Negotiation:** Pulse automatically matches your COSMIC desktop language at startup (`i18n-embed` / Fluent), mapping regional desktop tags cleanly (`zh_CN` / `zh_SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) and loading only the active locale plus English fallback in memory.
- **Trademark-Safe Native Terminology & CI Validation:** Every catalog preserves brand/trademark terms verbatim (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`) and is strictly verified by `just check-i18n` (`scripts/check-i18n.py --require-all`) for 100% key/variable parity, Slavic 4-form CLDR plurals (`ru`, `pl`), `PanelStr`/`A11yStr` UTF-8 byte limits, and 440 px popover width budgets.

---

## Strictly Read-Only & Least-Privilege Guarantee

Pulse is engineered around verifiable least-privilege boundaries:

- **Strictly read-only telemetry:** Reads `/proc`, `/sys`, RTD3-gated `libnvidia-ml.so.1`, and read-only D-Bus endpoints only. Never writes to `/sys` or hardware control nodes.
- **Zero privilege escalation:** Never requests `root`, `sudo`, or Polkit authentication.
- **Zero telemetry subprocesses:** Never invokes shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, or `ps`.
- **Zero `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omits `X-HostWaylandDisplay` completely.
- **Minimal Flatpak sandbox:** Uses `--device=dri` only (never `--device=all`, never `--filesystem=/sys/*`, never `--filesystem=host`) and dispatches alerts through zero-permission `org.freedesktop.portal.Notification`.

See [`SECURITY.md`](SECURITY.md) for the complete threat model and private vulnerability reporting instructions.

---

## Workspace Layout & Documentation

- `crates/pulse-telemetry` (`MPL-2.0`): Headless, strictly read-only Linux hardware telemetry library (zero GUI / `libcosmic` / `iced` / `sysinfo` / `regex` dependencies).
- `crates/pulse-config` (`MPL-2.0`): Versioned `cosmic-config` v1 (RON) schema, 3-tier RGBA/WCAG theming engine, and composable top-bar / `PollPlan` model.
- `crates/cosmic-ext-applet-pulse` (`GPL-3.0-only`): COSMIC panel applet binary (`io.github.fernandox7.CosmicExtAppletPulse`).

Further reading:
- [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) — Live Pop!_OS 26.04 benchmarks, thread roster, `strace` audit, and 20× open/close leak proof
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — Development setup, crate boundaries, invariants, localization (`i18n/`), and DCO guidelines
- [`SECURITY.md`](SECURITY.md) — Threat model, sandbox guarantees, and vulnerability reporting
- [`docs/PUBLISHING.md`](docs/PUBLISHING.md) — Release & distribution checklist (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](CHANGELOG.md) — Release history

---

## Licensing & Trademark Attribution

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** is licensed under the **GNU General Public License v3.0 only (`GPL-3.0-only`)** — see [`LICENSE-GPL-3.0`](LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** and **`crates/pulse-config`** are licensed under the **Mozilla Public License 2.0 (`MPL-2.0`)** — see [`LICENSE-MPL-2.0`](LICENSE-MPL-2.0).

COSMIC™ is a trademark of System76, Inc. Pulse (`cosmic-ext-applet-pulse`) is an independent community project and is not affiliated with or endorsed by System76, Inc. See [`NOTICE`](NOTICE).

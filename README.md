<div align="center">

<img src="data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Pulse icon" />

# Pulse

**Hardware telemetry and sensor monitor for the COSMIC™ desktop**

*Zero-wobble top-bar pills · 440 px Frosted-Glass Bento dashboard · 7 diagnostic tabs · RTD3-safe NVML · Strictly read-only*

[![Version](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![License: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](NOTICE)
[![Target: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](Cargo.toml)
[![11 Languages · 14,289 Keys](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#supported-languages)
[![Zero wgpu · Strictly Read-Only](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#strictly-read-only--least-privilege-guarantee)
[![Idle 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](docs/PERFORMANCE.md)

<br />

**English** | [Deutsch](docs/i18n/de/README.md) | [Español](docs/i18n/es/README.md) | [Français](docs/i18n/fr/README.md) | [Italiano](docs/i18n/it/README.md) | [日本語](docs/i18n/ja/README.md) | [한국어](docs/i18n/ko/README.md) | [Polski](docs/i18n/pl/README.md) | [Português (Brasil)](docs/i18n/pt-BR/README.md) | [Русский](docs/i18n/ru/README.md) | [简体中文](docs/i18n/zh-Hans/README.md)

[Showcase](#visual-showcase) · [Why Pulse?](#why-pulse) · [Architecture](#architecture) · [Performance](#verified-live-performance-budget) · [Install](#installation--quick-start) · [Contributing](#contributing--development)

</div>

---

**Pulse** (`cosmic-ext-applet-pulse`, App ID `io.github.fernandox7.CosmicExtAppletPulse`) is a clean-room, strictly read-only hardware telemetry and sensor monitor panel applet built natively in Rust for **Pop!_OS COSMIC™ 26.04+** using `libcosmic` and `cosmic-config`.

It combines a **zero-wobble composable top bar**, a **440 px Frosted-Glass Bento Overview**, **7 deep-dive diagnostic tabs**, an **inline Settings & Color Studio**, and a **bus-aware 3-tier Linux telemetry engine** — engineered from the ground up to stay whisper-quiet when closed (`0.083%` idle CPU, `29.16 MiB` RSS, `8` threads) without ever initializing `wgpu`, spawning telemetry subprocesses, or waking a D3cold-suspended discrete GPU.

---

## Visual Showcase

<table>
  <tr>
    <th width="50%">Dark Theme — Frosted-Glass Bento Overview</th>
    <th width="50%">Light Theme — Native COSMIC™ Adaptation</th>
  </tr>
  <tr>
    <td align="center">
      <img src="data/screenshots/pulse-dark-overview.png" alt="Pulse Frosted-Glass Bento Overview in COSMIC dark theme" />
      <br />
      <sub>Live zero-wobble top-bar pills, 24-core per-core CPU grid, multi-GPU card, dual fan RPM gauges, DDR5/NVMe thermals, segmented RAM donut with ZRAM ratio, and SMART storage overview.</sub>
    </td>
    <td align="center">
      <img src="data/screenshots/pulse-light-overview.png" alt="Pulse Frosted-Glass Bento Overview in COSMIC light theme" />
      <br />
      <sub>Tracks COSMIC Light, Dark, High-Contrast, accent color, and Frosted-Glass compositor blur settings live via native <code>app_popup</code> surfaces.</sub>
    </td>
  </tr>
  <tr>
    <th>Multi-GPU Diagnostics &amp; RTD3 D3cold Protection</th>
    <th>Sensors &amp; Fans Deep Dive</th>
  </tr>
  <tr>
    <td align="center">
      <img src="data/screenshots/pulse-dark-gpu-tab.png" alt="Pulse Multi-GPU diagnostic tab" />
      <br />
      <sub>Instant NVIDIA NVML + Intel/AMD DRM switcher with VRAM breakdown, power draw/limit, clocks, decoupled PCIe TX/RX, and zero-wake PCI D3cold sleep guard.</sub>
    </td>
    <td align="center">
      <img src="data/screenshots/pulse-dark-sensors-tab.png" alt="Pulse Sensors and Fans diagnostic tab" />
      <br />
      <sub>Semicircle fan RPM gauges with one-click Pin-to-Top-Bar controls and a full grouped Linux <code>hwmon</code> tree covering fans, CPU cores, DDR5 DIMMs, NVMe drives, and Wi-Fi.</sub>
    </td>
  </tr>
  <tr>
    <th>Top-Bar Space-Budget Studio</th>
    <th>3-Tier RGBA / HSVA &amp; WCAG 2.1 Color Studio</th>
  </tr>
  <tr>
    <td align="center">
      <img src="data/screenshots/pulse-dark-settings.png" alt="Pulse Top-Bar Space-Budget Studio" />
      <br />
      <sub>Inert live top-bar preview, real-time pixel budget meter (<code>483 / 540 px · Fits</code>), 5 orientation-aware one-click presets, and priority module composer with automatic overflow shedding.</sub>
    </td>
    <td align="center">
      <img src="data/screenshots/pulse-dark-color-studio.png" alt="Pulse 3-Tier RGBA and WCAG 2.1 Color Studio" />
      <br />
      <sub>Popover-native HSVA/RGBA sliders, <code>#RRGGBB</code>/<code>#RRGGBBAA</code> hex editor, live WCAG 2.1 contrast badge (<code>AAA 7.1:1</code>), curated swatches, and shareable RON/JSON theme bundles.</sub>
    </td>
  </tr>
</table>

---

## Why Pulse?

### Zero-Wobble Composable Top Bar & Space Budgeting
- **Native Horizontal & Vertical Panels:** Sizes icons and spacing dynamically via `suggested_size(bool)` and `suggested_padding(bool)` across Top, Bottom, Left, and Right COSMIC panels and docks.
- **Deterministic Fixed-Width Slots:** `estimate_slot_width_px` reserves stable horizontal slots so live metrics never jitter neighboring applets, while `PanelRenderKey` dirty-gating skips Wayland redraws whenever displayed text and sparklines are unchanged.
- **Shrinkable Overflow Protection:** Declares `X-OverflowMinSize=1` and computes a priority-ordered `TopBarFitPlan` (`fit_top_bar_to_budget_with_visibility`), shedding trailing pills gracefully when panel space tightens — and pruning their collectors so a space-shed GPU pill maps **`0 kB`** of NVML.

### 440 px Frosted-Glass Bento Overview & Cross-Device Adaptation
- **Authentic COSMIC Frosted Glass:** Opens exclusively through `Action::Surface(app_popup / destroy_popup)` for genuine Wayland compositor blur and `radius_m` corner clipping, widened consistently to `440 px` so the 2-column Bento grid and Color Studio never clip.
- **Adapts to Real Hardware (`DeviceCapabilities`):** Automatically derives hardware capabilities from live snapshots with zero extra syscalls — adapting cleanly across multi-GPU workstations, hybrid laptops, fanless desktops, ARM64 boards, and VMs (gracefully handling `Zswap`, `Power Saver` profiles, `Software Display`, `>64`-core CPU bar bucketing, compact 5-digit fan RPM gauges, and absent-hardware pills that consume `0 px`).

### RTD3-Safe Multi-GPU & Zero-Subprocess Telemetry
- **Never Wakes Sleeping dGPUs:** Checks `/sys/bus/pci/devices/<bdf>/power/runtime_status` *before* `Nvml::init()` and before every query, throttles idle `0%` GPUs to a 15-second ADR 0003 backoff after 3 idle samples, filters post-wake power spikes, and uses safe D3cold teardown (`mem::forget`) so Pulse never wakes a suspended NVIDIA GPU on poll or exit.
- **Zero Telemetry Subprocesses:** Reads `/proc`, `/sys`, RTD3-gated `libnvidia-ml.so.1`, and Tokio-only `zbus 6` D-Bus directly in memory-safe Rust — zero `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps`, or shell forks.

### Zero-Permission Alerts, Sandbox Awareness & 11 Locales
- **Portal-First Threshold Notifications:** Evaluates CPU, GPU, memory, thermal, fan, disk, and battery rules with hysteresis deadbands and cooldowns, dispatching via zero-permission `org.freedesktop.portal.Notification` (falling back to `org.freedesktop.Notifications` natively).
- **Thoughtful Flatpak Integration:** Caches sandbox state once via `OnceLock`, displays clean Frosted-Glass notices on sandbox-restricted views (host PIDs / mounts), and launches `cosmic-monitor` (or a custom `system_monitor_command`, via `flatpak-spawn --host` in Flatpak) with Wayland XDG activation tokens and zero-zombie `pidfd_open` + `AsyncFd` reaping.

> [!TIP]
> Click any summary card in the **Overview** Bento grid to jump directly to its deep-dive diagnostic tab — or configure custom click behavior and per-pill visibility directly in **Settings → Top Bar**.

<details>
<summary><strong>Explore all 7 deep-dive diagnostic tabs</strong></summary>

1. **CPU:** `60s` / `5m` toggleable area sparkline, user/system/iowait utilization breakdown, per-core bar matrix (bucketing `>64`-core workstations cleanly into 64 bars) with sparse/hybrid `coretemp` and ARM64/platform thermal fallbacks, `cpufreq` governor/EPP/frequencies, load average, and top-5 CPU processes.
2. **GPU:** Multi-GPU switcher (NVIDIA NVML + Intel/AMD DRM), `Sleeping (D3)` RTD3 badge, `Software Display` detection (`simpledrm`, `virtio_gpu`, `vmwgfx`), clocks, power draw/limit, VRAM/GTT, hotspot/memory temperatures, decoupled `PCIe` TX/RX throughput, and opt-in same-UID DRM `/proc/<pid>/fdinfo` engine utilization.
3. **Sensors:** Top Fans quick-strip with semicircle RPM gauges (including target RPM/fault telemetry), PWM duty readouts, one-click **Pin to Top Bar** toggles, and a full grouped Linux `hwmon` chip tree (`coretemp`, `acpi_fan`, `spd5118` DDR5 DIMMs, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, GPU `hwmon`).
4. **Storage:** Per-device dual-series Read/Write sparklines, LUKS/LVM/RAID `dm_name` backing-disk correlation, `UDisks2` NVMe/ATA SMART health diagnostics (`60 s` `TtlCache` with one-click manual refresh), and local filesystem capacity bars (excluding remote/Flatpak bind noise).
5. **Memory:** Segmented Used/Cache/Free RAM donut, `60s` / `5m` history, `ZRAM` compression ratio & savings, Linux `Zswap`/`Zswapped` telemetry, disk swap devices, and top-5 RAM processes.
6. **Network:** Physical aggregate RX/TX summary, Virtual/Container and VPN/Tailscale filters, per-NIC dual-series sparklines, session & boot byte totals, error/drop counters, and conditional `NetworkManager` Wi-Fi SSID, signal, and negotiated bitrate metadata.
7. **Power:** AC mains status, single- and dual-battery charge/discharge wattage, time remaining, battery health/cycle counts (with nominal `voltage_min_design` Wh accuracy), read-only charge thresholds, GPU power draw readout, and live `system76-power` / `UPower.PowerProfiles` profile (`Performance`, `Balanced`, `Power Saver`) & switchable graphics mode.

</details>

<details>
<summary><strong>Explore the 5 one-click top-bar layout presets</strong></summary>

Every preset is tuned to fit comfortably within COSMIC's `<= 500 px` default panel wing ceiling:

| Preset | Default Width | Modules Included | Best For |
| :--- | :---: | :--- | :--- |
| **Minimalist** | `123 px` | CPU % + Memory % | Ultra-compact panels & narrow docks |
| **Performance Pro** *(Default)* | `483 px` | CPU sparkline + pkg °C · GPU % + °C · Memory bar + % · Network ↓/↑ | Workstations, gaming & daily driving |
| **Thermal Watcher** | `427 px` | CPU °C · GPU °C · Primary Fan RPM · Peak Thermal | Quiet cooling & thermal tuning |
| **Power Bar** | `498 px` | CPU % · GPU %/D3 · Battery % + W · Network ↓/↑ | Hybrid laptops on battery |
| **Micro Rings Only** | `146 px` | Radial rings for CPU · GPU · Memory | High-density icon-style top bars |

</details>

<details>
<summary><strong>Explore the 3-tier Color Studio &amp; all 13 curated palettes</strong></summary>

Open **Settings → Colors** to customize every visual layer directly inside the 440 px popover:

- **Tier 1 — 13 Curated Palettes:** *System Native (Live Accent)*, *Teal & Amber*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Thermal Heatmap*, *Monochrome*, and *Cyberpunk Neon*.
- **Tier 2 — Per-Module & Per-Element Overrides:** Fine-tune icons, values, charts, and fill opacity independently across all 8 domains (CPU, GPU, Memory, Sensors, Storage, Network, Power, Alerts).
- **Tier 3 — RGBA / HSVA / Hex Studio & WCAG 2.1 Guard:** Adjust Hue/Saturation/Value/Alpha sliders, paste `#RRGGBB` / `#RRGGBBAA` hex codes, switch between Solid and Normal→Warning→Critical threshold ramps, enable automatic **WCAG 2.1 AA / AAA** contrast guarding, and export/import validated **RON** or **JSON** theme bundles (capped at `64 KiB`).

</details>

---

## Architecture

Pulse enforces strict compile-time crate boundaries so hardware collectors and configuration models stay completely headless, testable, and isolated from GUI toolkits:

```mermaid
flowchart TB
    subgraph T["crates/pulse-telemetry (MPL-2.0 · Zero GUI / wgpu / sysinfo / regex)"]
        direction LR
        HOT["Hot Tier<br/>OwnedFd + pread64<br/>/proc/stat · meminfo · diskstats<br/>net/dev · coretemp pkg · BAT* · RTD3 NVML"]
        WARM["Warm Tier<br/>Open-on-Demand<br/>slow hwmon · cpufreq · AllCores<br/>/proc/&lt;pid&gt; · GPU_NVML_PCIE · DRM fdinfo"]
        COLD["Cold / Push Tier<br/>Tokio-Only zbus 6<br/>UDisks2 SMART 60s TTL<br/>PowerProfiles · NetworkManager Wi-Fi"]
        ENG["TelemetryEngine + PollMask<br/>60s / 300s RingBuffers → SystemSnapshot"]
        HOT --> ENG
        WARM --> ENG
        COLD --> ENG
    end

    subgraph C["crates/pulse-config (MPL-2.0 · cosmic-config + serde + ron only)"]
        CFG["PulseConfig v1 (RON)<br/>DeviceCapabilities · TopBarFitPlan<br/>PollPlan · 3-Tier RGBA/WCAG ColorResolver"]
    end

    subgraph A["crates/cosmic-ext-applet-pulse (GPL-3.0-only · Zero wgpu · TOKIO_WORKER_THREADS=1)"]
        POLLER["pulse-poller OS Thread<br/>mpsc::recv_timeout (Zero Busy Loops)"]
        GATE["PanelRenderKey Dirty-Gate<br/>Selective Active-Tab Chart Caches"]
        UI["libcosmic tiny-skia Wayland UI<br/>Zero-Wobble Bar · 440px Bento · 7 Tabs · Settings"]
        ALERTS["XDG Portal Alerts + pidfd System Monitor<br/>org.freedesktop.portal.Notification"]
        POLLER --> GATE --> UI
        POLLER --> ALERTS
    end

    ENG -->|"PollMask & SystemSnapshot"| CFG
    ENG -->|"Blocking Sweeps"| POLLER
    CFG -->|"Fit- & Capability-Aware PollPlan"| POLLER
    CFG -->|"Resolved Theme & Layout"| GATE
```

> [!NOTE]
> **Why zero `wgpu`?** Enabling Vulkan/Mesa `wgpu` inside a long-lived Wayland panel applet typically adds `~150–300 MiB` of resident driver/context RSS and wakes discrete GPUs. Pulse renders crisply with `iced_tiny_skia` software rasterization, keeping closed-panel memory under `30 MiB` RSS (`24.9 MiB` PSS) and releasing the full `10.27 MiB` HiDPI popup SHM buffer immediately on every close.

---

## Verified Live Performance Budget

All measurements below were recorded live inside Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` on a **System76 Bonobo WS** (Intel Core Ultra 9 275HX 24-core, NVIDIA GeForce RTX 5090 Laptop GPU driver `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`). Full methodology, `/proc/<pid>/task/*/comm` thread roster, `strace -c` syscall tables, 20× leak proof, and reproducible audit commands are documented in [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md).

| Metric | Target Budget | Live Measured Result | Notes |
| :--- | :--- | :--- | :--- |
| **Release Binary Size** | Compact, zero GPU libs | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, stripped (incl. 11 Fluent locales / `14,289` keys & `DeviceCapabilities`, `+4.31%` vs. 1-locale baseline; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` links only `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Closed Idle Threads (non-GPU / RTD3)** | `<= 8` threads | **`8` threads** (`8` min / `8` max) | `TOKIO_WORKER_THREADS=1`, single `pulse-poller` OS thread; `0` NVIDIA/CUDA libs mapped |
| **Closed Idle Threads (active-D0 NVML)** | Document exact delta | **`9` threads** | `+1` `cuda0000b00002d` NVIDIA driver thread when dGPU is held in active PCI D0 |
| **Space-Shed GPU Zero-NVML** | Shed GPU skips NVML | **`0 kB` NVML / `8` threads** | Trailing enabled GPU pill shed for panel space maps `0` NVIDIA/CUDA `.so` files (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **Closed Idle RSS (non-GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FDs; glibc `M_ARENA_MAX=2` |
| **Closed Idle RSS (active-D0 NVML)** | Document exact delta | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | `+20.09 MiB` NVIDIA driver delta (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FDs |
| **Closed Idle CPU (120 s)** | `< 0.5%` of 1 core | **`0.083%`** non-GPU / **`0.108%`** active-D0 | **`-23.1%`** / **`-13.4%`** vs. pre-hardening baseline at `2 s` closed poll cadence |
| **`strace` Steady-State Hygiene** | `0` `execve`, `0` `timerfd` loops | **`0` telemetry `execve`**, **`0` `timerfd_settime`** | `48.19` syscalls/s non-GPU (`888` `pread64` vs. `10` `openat` in `62.7 s`); only **`2` NVML `ioctl`s in `32.6 s`** (ADR 0003 15 s backoff) |
| **20× Popover Open/Close Leak Proof** | `0` leaks | **`0` thread, SHM & FD leaks** (20/20) | `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` SHM, instant `114 → 83` FDs at `+0.3 s` (`5/5` verified on `86c0533`); `~12.2 MiB` trimmed/close |
| **Open Popover CPU (440 px @ 200% HiDPI)** | Honest live measurement | **`2.53%`** Overview (`1 Hz`, **`-11.8%`**) | Paused (`0 Hz`): `1.00%` (`0.25%` UI); 7 tabs: **`0.58%–3.00%`** (**GPU `-31.6%`**, **Storage `-46.4%`**, **Power `-30.1%`**); Settings: **`0.60%`** |
| **P0 Overflow & Resilience Stress Tests** | Zero freezes / crashes / panics | **All PASS** | All 5 presets + 8 modules @ Large font (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` w/ Settings open (`0` panel/popup errors), plus 25 theme switches & corrupt RON recovery |

> [!NOTE]
> **Thread transparency:** Pulse's own D-Bus stack (`zbus 6.6.0`) is strictly Tokio-only with zero `async-io`/`blocking` dependencies; the lone `async-io` + `blocking-1` threads belong exclusively to upstream `libcosmic` `a11y` (`accesskit_unix@6c20249` → `zbus 5.19.0`). See [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) for the complete thread roster.

### Honest Ecosystem Comparison

Each monitor below targets a distinct desktop or design philosophy. Here is an honest architectural comparison of where Pulse fits:

| Capability | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Lightweight COSMIC Applets** *(e.g. `minimon`, `sysinfo`-based)* |
| :--- | :--- | :--- | :--- |
| **Target Desktop** | Pop!_OS COSMIC™ 26.04+ native (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | COSMIC™ Panel (`libcosmic`) |
| **Renderer / GPU Init** | `tiny-skia` software rendering (zero `wgpu` feature enabled) | GNOME Shell compositor (Clutter/Cogl) | Typically default `libcosmic` (`wgpu` / Vulkan init) or minimal text |
| **Runtime Thread & Heap Tuning** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Runs inside `gnome-shell` JS process | Typically default core-scaled Tokio runtime |
| **Telemetry Collection** | Bus-aware 3-tier Rust (`Hot` `OwnedFd`+`pread64` / `Warm` on-demand / `ColdPush` D-Bus) | GJS + `libgtop` + periodic CLI/sysfs probes | Typically `sysinfo` crate snapshots |
| **Zero Telemetry Subprocesses** | Yes — strictly zero shells / CLI tools | Partial (helper tools like `nvidia-smi` / `sensors` for some backends) | Usually yes (via `sysinfo`) |
| **NVIDIA RTD3 D3cold Protection** | Pre-init PCI `runtime_status` gate + ADR 0003 15 s idle backoff + safe D3cold drop | Configurable polling / external tool | Often absent or wakes dGPU on poll |
| **Deep Diagnostics & Sensors** | 440 px Frosted-Glass Bento Overview + 7 tabs (incl. full `hwmon`, SMART, ZRAM/Zswap, Power) | Rich GNOME popup menus & graphs | Compact top-bar / lightweight popup summary |
| **Theming & Accessibility** | Inline 3-tier RGBA/WCAG 2.1 Color Studio, 13 palettes, RON/JSON bundles, `a11y` | Extensive GNOME style settings | Inherits basic COSMIC theme / accent |
| **Privilege Posture** | Strictly read-only, zero `sudo`/Polkit, zero `X-HostWaylandDisplay`, Flatpak `--device=dri` | GNOME Shell extension (in-process) | Varies by applet |

---

## Installation & Quick Start

### 1. COSMIC Store / Flatpak (Sandboxed Install)

Once published in [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak), search for **Pulse** in **COSMIC Store**, or add the COSMIC Flatpak remote and install from the terminal:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Inside the Flatpak sandbox, Linux PID and mount namespace isolation restricts host `/proc/<pid>` process lists and host mounts. Pulse keeps its sandbox strictly least-privilege (`--device=dri` only, zero `--filesystem=host` or `--filesystem=/sys/*`) and displays a subtle one-click **Open System Monitor** helper in those views. If you want full un-sandboxed host process and mount inspection inside Pulse itself, install the native `.deb` package below.

### 2. Native `.deb` Package (Full Host Telemetry)

Download the latest `.deb` and `SHA256SUMS` from [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases), verify the checksum, and install:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Or build the `.deb` locally from source (requires [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Build from Source & Offline Distro Packaging

Install stable Rust `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just), and native Pop!_OS build headers:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Clone, build the fat-LTO release binary (`just`), and install into `~/.local` (default) or a custom prefix:

```bash
git clone https://github.com/FernandoX7/cosmic-ext-applet-pulse.git
cd cosmic-ext-applet-pulse

# Build optimized release binary and install to ~/.local
just
just prefix="$HOME/.local" install

# Or install system-wide / uninstall
just prefix=/usr/local install
just uninstall
```

**Distro packagers (`rootdir` / `DESTDIR` & offline vendoring):**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### Adding Pulse to COSMIC Panel / Dock

1. Open **COSMIC Settings** → **Desktop** → **Panel** (or **Dock**).
2. Click **Configure panel applets** → **Add applet**.
3. Select **Pulse** and place it in your preferred panel section (**Start**, **Center**, or **End**).

---

## Supported Languages

Pulse ships with **11 complete Wave-1 LTR locales** (**`14,289` total validated Fluent keys; `1,299` keys per locale**) embedded via [`i18n-embed`](https://crates.io/crates/i18n-embed) and [Project Fluent](https://projectfluent.org/), alongside 11-locale `.desktop` and AppStream `metainfo.xml` metadata and translated documentation under [`docs/i18n/`](docs/i18n/):

| Locale | Language | UI Catalog | Docs |
| :--- | :--- | :--- | :--- |
| `en` | English *(canonical fallback)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](README.md) |
| `de` | German (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](docs/i18n/de/README.md) |
| `es` | Spanish (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](docs/i18n/es/README.md) |
| `fr` | French (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](docs/i18n/fr/README.md) |
| `it` | Italian (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](docs/i18n/it/README.md) |
| `ja` | Japanese (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](docs/i18n/ja/README.md) |
| `ko` | Korean (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](docs/i18n/ko/README.md) |
| `pl` | Polish (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](docs/i18n/pl/README.md) |
| `pt-BR` | Portuguese — Brazil (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](docs/i18n/pt-BR/README.md) |
| `ru` | Russian (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](docs/i18n/ru/README.md) |
| `zh-Hans` | Simplified Chinese (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](docs/i18n/zh-Hans/README.md) |

- **Automatic COSMIC Desktop Locale Negotiation:** Maps regional desktop tags cleanly (`zh_CN` / `zh_SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) and loads only the active locale plus English fallback in memory (`+844 kB` `RssAnon` measured live in `de_DE.UTF-8`).
- **Strict CI Verification (`just check-i18n`):** Enforces 100% key/variable parity across all 11 locales, 4-form CLDR Slavic plurals (`ru`, `pl`), `PanelStr` (`<= 32` B) and `A11yStr` (`<= 64` B) UTF-8 byte caps, trademark preservation, and `440 px` popover width budgets.

---

## Strictly Read-Only & Least-Privilege Guarantee

Pulse is engineered around verifiable, CI-enforced security boundaries:

- **Strictly read-only telemetry:** Reads `/proc`, `/sys`, RTD3-gated `libnvidia-ml.so.1`, and read-only D-Bus endpoints only. Never writes to `/sys` or hardware control nodes.
- **Zero privilege escalation:** Never requests `root`, `sudo`, `CAP_SYS_RAWIO`, or Polkit authentication.
- **Zero telemetry subprocesses:** Never invokes shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, or `ps`.
- **Zero `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omits `X-HostWaylandDisplay` completely.
- **Minimal Flatpak sandbox:** Uses `--device=dri` only (never `--device=all`, `--filesystem=/sys/*`, or `--filesystem=host`), scopes `--share=network` strictly to `/proc/net/dev` host NIC visibility (zero outbound sockets), and dispatches alerts through zero-permission `org.freedesktop.portal.Notification`.

See [`SECURITY.md`](SECURITY.md) for the complete Flatpak `finish-args` audit table, threat model, and private vulnerability reporting SLA.

---

## Contributing & Development

Contributions are welcome! All pull requests must follow Pulse's clean-room originality rules, SPDX headers, architectural invariants, and **Developer Certificate of Origin (`git commit -s`)**.

### Quick-Start Verification Commands

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### Workspace Crate Boundaries

| Crate | License | Scope & Allowed Dependencies |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](crates/pulse-telemetry) | `MPL-2.0` | Headless 3-tier Linux telemetry engine (`Hot` / `Warm` / `ColdPush`, 8 hardware domains, `RingBuffer`). **Zero** `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io`, or `blocking`. |
| [`crates/pulse-config`](crates/pulse-config) | `MPL-2.0` | Versioned `cosmic-config` v1 (RON) schema, 3-tier RGBA/WCAG theming, `DeviceCapabilities`, and `TopBarFitPlan`/`PollPlan`. **Only** `cosmic-config` (`macro`), `serde`, `ron`, and `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | COSMIC panel applet binary: `pulse-poller`, zero-wobble top bar, 440 px Frosted-Glass Bento Overview, 7 tabs, Settings & Color Studio, Portal alerts, and 11-locale Fluent UI. |

### Adding a Sensor Collector or Translation

- **New hardware sensor / collector:** Implement a pure, unit-tested read-only parser in `crates/pulse-telemetry` (choosing the proper `Hot` vs. `Warm` vs. `ColdPush` tier and verifying zero subprocesses/writes), expose any capability flag via `pulse-config::capabilities::DeviceCapabilities`, wire the UI view with `fl!()` keys, and benchmark live with `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **New or improved translation:** Edit the Fluent catalogs in `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (or documentation mirrors in `docs/i18n/<locale>/`), keep brand/trademark terms verbatim, and run `just check-i18n && just test`.

### Documentation Index

- [`CONTRIBUTING.md`](CONTRIBUTING.md) — Development setup, crate boundaries, invariants, localization guide, and DCO policy
- [`SECURITY.md`](SECURITY.md) — Threat model, complete Flatpak `finish-args` audit, and vulnerability reporting
- [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) — Live Pop!_OS 26.04 benchmarks, thread roster, `strace` audit, and 20× leak proof
- [`docs/PUBLISHING.md`](docs/PUBLISHING.md) — Release & distribution checklist (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](CHANGELOG.md) — Full release history

---

## Licensing & Trademark Attribution

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** is licensed under the **GNU General Public License v3.0 only (`GPL-3.0-only`)** — see [`LICENSE-GPL-3.0`](LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** and **`crates/pulse-config`** are licensed under the **Mozilla Public License 2.0 (`MPL-2.0`)** — see [`LICENSE-MPL-2.0`](LICENSE-MPL-2.0).

COSMIC™ is a trademark of System76, Inc. Pulse (`cosmic-ext-applet-pulse`) is an independent community project and is not affiliated with or endorsed by System76, Inc. See [`NOTICE`](NOTICE).

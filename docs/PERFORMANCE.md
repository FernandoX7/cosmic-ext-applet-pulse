<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — Performance & Release Hardening Audit

<p align="center">
  <strong>English</strong> |
  <a href="i18n/de/PERFORMANCE.md">Deutsch</a> |
  <a href="i18n/es/PERFORMANCE.md">Español</a> |
  <a href="i18n/fr/PERFORMANCE.md">Français</a> |
  <a href="i18n/it/PERFORMANCE.md">Italiano</a> |
  <a href="i18n/ja/PERFORMANCE.md">日本語</a> |
  <a href="i18n/ko/PERFORMANCE.md">한국어</a> |
  <a href="i18n/pl/PERFORMANCE.md">Polski</a> |
  <a href="i18n/pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="i18n/ru/PERFORMANCE.md">Русский</a> |
  <a href="i18n/zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

This document records the live Pop!_OS COSMIC 26.04 production performance, syscall, memory/thread leak, and resilience audit for **Pulse v0.1.0** (`cosmic-ext-applet-pulse`). Every figure below is empirically measured on real hardware inside `cosmic-panel`; nothing is estimated or extrapolated.

---

## 1. Test Hardware, OS & Build Environment

| Component | Verified Value |
| :--- | :--- |
| **System** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24 cores / 24 threads) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, driver `595.104.02`, PCI runtime PM `active` / `control=on`) |
| **Memory** | 188 GiB DDR5 RAM + 91 GiB Swap / ZRAM (`zram0`) |
| **Display** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **200% HiDPI scale**) |
| **OS & Kernel** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **Panel** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **Toolchain** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **GUI / Runtime Pins** | `libcosmic 1.0.0` & `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (`tiny-skia` software renderer, zero `wgpu`), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (Tokio-only), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **Allocator / Runtime Guards** | `mallopt(M_ARENA_MAX, 2)` at startup, `malloc_trim(0)` on popover close, `TOKIO_WORKER_THREADS=1` |

### Release Binary Audit (`cargo build --release -p cosmic-ext-applet-pulse`)

Built with workspace `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (`clang + mold` on x86_64).

| Metric | Pre-Hardening Baseline (`99d013f`) | Final Release (`86c0533`) | Delta |
| :--- | :--- | :--- | :--- |
| **On-disk size (stripped, w/ Fluent i18n)** | `21,453,792` B (`20.46 MiB`, 1,268 keys) | **`21,491,552` B (`20.50 MiB`, 1,276 keys)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **Binary format (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | Identical |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **Native `.deb` (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | Verified (`dpkg-deb -I/-c`) |
| **Dynamic shared libraries (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (**zero** `libvulkan`, **zero** `libEGL`/`libGL`, **zero** hard-linked `libnvidia-ml`) | Zero new deps |

> **Binary footprint note:** Despite adding the full panel Space Budget engine (`pulse-config::budget`), Top-Bar Space Budget Studio UI (`Hidden — no space` badges, live budget meter, preset width cards), quantized selective `TabChartCaches` invalidation, instant `PackageOnly` per-core FD release (`86c0533`), and 8 new Fluent keys, shared style primitives (`widgets/primitives.rs`), unified `ChartProgram` dispatch, and `.sort_unstable_by` held net release growth to **`+36.9 KiB` (`+0.18%`)**. Full live idle/`strace`/20×/open-popover measurements below were recorded on `5e87307`, and the instant `114 → 83` post-close FD drop was spot-checked across 5 live cycles directly on `86c0533`. For the subsequent 11-locale Wave-1 internationalization and post-`DeviceCapabilities` release footprint (`22,417,632` B / `21.38 MiB` binary, `6,537,296` B / `6.23 MiB` `.deb`, `14,289` validated keys / `1,299` per locale) and live `de_DE.UTF-8` closed-idle audit, see [Section 9](#9-11-locale-internationalization--devicecapabilities-release-footprint).

---

## 2. Executive Summary — Budget Targets vs. Live Measured Results (`5e87307`)

| Audit Category | Target Budget | Live Measured Result (`5e87307`) | Status |
| :--- | :--- | :--- | :---: |
| **Closed Idle Threads (non-GPU / RTD3)** | `<= 8` threads (`TOKIO_WORKER_THREADS=1`) | **`8` threads** (`8` min / `8` max over 120 s) | PASS |
| **Closed Idle Threads (active-D0 NVML)** | Document exact active-D0 delta | **`9` threads** (`+1` `cuda0000b00002d` NVIDIA driver thread) | PASS |
| **Closed Idle RSS (non-GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS; **`24.91 MiB` PSS**; `6.06 MiB` Anon; `360 kB` Shmem; `55` FDs) | PASS |
| **Closed Idle RSS (active-D0 NVML)** | Document exact active-D0 delta | **`49.24 MiB`** (`50,424 kB` VmRSS; `44.78 MiB` PSS; `+20.09 MiB` NVIDIA driver delta; `464 kB` Shmem; `74` FDs) | PASS |
| **Space-Shed GPU Zero-NVML Proof** | Enabled shed GPU pill loads `0 kB` NVML | **`0` NVIDIA/CUDA `.so` mappings (`0 kB`)**, **`8` threads**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FDs | PASS |
| **Closed Idle CPU (120 s, non-GPU)** | `< 0.5%` of 1 core | **`0.0833%`** of 1 core (`10` ticks over `120.001 s` — **`-23.1%`** vs. `0.1083%` baseline) | PASS |
| **Closed Idle CPU (120 s, active-D0 NVML)** | `< 0.5%` of 1 core | **`0.1083%`** of 1 core (`13` ticks over `120.001 s` — **`-13.4%`** vs. `0.1250%` baseline) | PASS |
| **`zbus 6` Thread Policy** | Zero `zbus 6` `async-io` / `blocking` threads | **Verified via `Cargo.lock` + `strace`**: `zbus 6.6.0` is strictly Tokio-only; the lone `async-io` + `blocking-1` pair belongs to upstream `libcosmic` `a11y` (`accesskit_unix@6c20249` → `zbus 5.19.0`) | PASS |
| **Telemetry Subprocess `execve` Calls** | `0` telemetry subprocesses in `strace` | **`0`** in `62.67 s` Case A & `32.64 s` Case B steady-state (`0` telemetry subprocesses across full lifetime) | PASS |
| **High-Frequency `timerfd` Redraw Loops** | Zero 10–30 ms `timerfd` loops | **`0`** `timerfd_settime` calls in `62.67 s` Case A & `32.64 s` Case B steady-state | PASS |
| **20× Popover Open/Close Leak Proof** | `0` thread/SHM/FD leaks; instant FD drop & `malloc_trim(0)` | **20/20 verified (`5e87307`) + 5/5 instant FD spot-check (`86c0533`)**: `9 ↔ 10 ↔ 9` thr, `464 ↔ 10,976 ↔ 464 kB` SHM, **`114 → 83` FDs immediately at `+0.3 s`** (`0` transient `107` snapshots), `~12.2 MiB` trimmed/close | PASS |
| **Open Popover CPU (440 px @ 200% HiDPI)** | Honest live measurement across all views | **`2.53%`** Overview (`-11.8%` vs. `2.87%`), **`1.00%`** Paused (`0.25%` UI), **`0.58%–3.00%`** across 7 tabs (**GPU `-31.6%`**, **Storage `-46.4%`**, **Power `-30.1%`**, **Memory `-13.0%`**), **`0.60%`** Settings | PASS |
| **P0 Panel Overflow & Orientation Torture Test** | Zero `cosmic-panel` freezes, crashes, or popup errors | **100% PASS**: all 5 presets + 8 modules @ Large font (`1,511/540 px · 6 hidden`) + `Top→Left→Bottom→Right→Top` with Settings open; unchanged panel PID `3710690`, `0` popup log errors | PASS |
| **Stress: Rapid Theme / Orientation / Corrupt RON** | Zero crashes, zero panics, zero thread/FD leaks | **All PASS**: 25 COSMIC theme switches, 8 panel orientation switches, cold-start & hot-reload corrupt RON recovery | PASS |

---

## 3. Closed-Panel 120-Second Idle Audit

Two clean 120-second idle windows were recorded inside live `cosmic-panel` at the default `2000 ms` closed polling cadence (`closed_poll_ms = 2000`) with zero synthetic mouse/keyboard activity:

- **Case A (Non-GPU Top Bar):** `PerformancePro` with CPU (sparkline + package temp), Memory (% + bar), and Network pills active — GPU pill omitted so `PollMask` excludes `GPU_NVML` and `libnvidia-ml.so.1` is never `dlopen`ed. Represents systems without an active discrete NVIDIA GPU or hybrid laptops with the dGPU suspended in PCI D3cold.
- **Case B (Active-D0 NVIDIA GPU):** Default out-of-the-box `PulseConfig::default()` (`PerformancePro`: CPU + GPU + Memory + Network) on the Bonobo WS with the RTX 5090 Laptop GPU held in active PCI D0 (`runtime_status = active`).

### Memory, Thread, FD & 120s CPU Comparison (`5e87307`)

| Metric | Case A: Non-GPU (`PID 3885161`) | Case B: Active-D0 NVML (`PID 3886162`) | Active-D0 NVML Delta | Pre-Hardening Baseline (Case A / Case B) |
| :--- | :---: | :---: | :---: | :---: |
| **Audit Duration** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **120s Idle CPU (1 core)** | **`0.0833%`** (`10` ticks: `5u` + `5s`) | **`0.1083%`** (`13` ticks: `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **Main-Thread Context Switches / sec** | `2.22 /s` (`250` vol, `17` nonvol) | `2.22 /s` (`257` vol, `9` nonvol) | `0.00 /s` | *(prior baseline summed all threads: `10.86` / `11.22 /s`)* |
| **VmRSS (start → end)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (Proportional Set Size)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (private heap / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (shared code / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (`softbuffer` Wayland SHM)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (wider GPU pill) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **Threads (min / max / end)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **Open File Descriptors (min / max / end)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **Mapped NVIDIA/CUDA `.so` (`smaps`)** | `0 kB` (`0` mappings) | `5,628 kB` file RSS (`11` mappings: `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` `RssAnon` | Exact driver cost | Identical |

### Space-Shed GPU Zero-NVML Proof (`PID 3884294`)

To verify that `pulse_config::TopBarConfig::required_poll_plan_for_fit` excludes `PollMask::GPU_NVML` whenever an **enabled** trailing GPU pill is shed for panel space while closed, Pulse was launched fresh with a 5-module `Large`-font layout (`CPU | Memory | Network | Storage | GPU`, where `CPU` and `Memory` consume the `540 px` panel ceiling and the enabled `GPU` pill is hidden for space):

| Metric | Measured Result (`PID 3884294`, settled after 6 closed ticks) | Verdict |
| :--- | :--- | :---: |
| **`/proc/<pid>/smaps` NVIDIA / CUDA / NVML mappings** | **`0` mappings (`0 kB` virtual size, `0 kB` RSS)** | **PASS — Zero NVML `dlopen`** |
| **Threads** | **`8`** (zero `cuda0000b00002d` worker thread spawned) | **PASS** |
| **VmRSS / PSS / RssShmem / Open FDs** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FDs | **PASS** |

> **Why active-D0 NVML adds ~20 MiB RSS:** Even when Pulse itself allocates zero GPU buffers, NVIDIA's `libnvidia-ml.so.595.104.02` pulls in `libcuda.so.595.104.02`, which maps `5.50 MiB` of shared code plus `~16 MiB` of private driver `.bss`/heap and spawns one `cuda0000b00002d` event thread. When the GPU pill is disabled, shed for panel space, or all NVIDIA GPUs are runtime-suspended in PCI D3cold (`rtd3_sleep_guard = true`), Pulse skips `Nvml::init()` completely — zero NVIDIA libraries are mapped and closed idle stays at **`8` threads / `28.4–29.2 MiB` RSS (`24.1–24.9 MiB` PSS)**.
>
> **Honest RSS note vs. pre-i18n baseline:** Relative to the pre-i18n baseline (`27.38 MiB` Case A / `47.45 MiB` Case B), cold-started closed RSS rose by `~1.8 MiB` (`+0.86 MiB` `RssAnon` + `+0.95 MiB` `RssFile`) due to the embedded 1,276-key Fluent localization bundle and Space Budget / selective-cache state, while **120 s closed idle CPU dropped `-23.1%` (Case A) and `-13.4%` (Case B)** and closed Wayland SHM dropped **`-16` to `-24 kB`**.

---

## 4. Full `/proc/<pid>/task/*/comm` Thread Breakdown

Verified via `/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, `strace -f` `clone3`/`prctl(PR_SET_NAME)` startup trace, and `Cargo.lock` dependency graph:

| # | Thread `comm` | `wchan` (Idle) | Case A (120s CPU) | Case B (120s CPU) | Exact Provenance & Role |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` ticks) | `0.075%` (`9` ticks) | Main `winit`/`iced`/`tiny-skia` UI & Wayland event loop |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Single Tokio runtime worker (`TOKIO_WORKER_THREADS=1`); runs `cosmic-config` watcher & lazy Cold-Tier `zbus 6.6.0` |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | `libcosmic` / `sctk` `calloop` Wayland `cosmic_panel_applet` protocol thread (verified in `strace` receiving `cosmic_panel_applet` registry events) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | `smithay-clipboard 0.8.0` Wayland data-device thread spawned by `iced_winit` / `window_clipboard` |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` ticks) | `0.042%` (`5` ticks) | Pulse's sole dedicated OS telemetry thread (`mpsc::recv_timeout` sleeping cleanly between polls; zero extra timer threads) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Upstream `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`) AT-SPI2 adapter thread watching `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Upstream `zbus 5.19.0` blocking pool thread spawned strictly by #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Upstream `zbus 5.19.0` `async-io` reactor thread spawned strictly by #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(not present)* | `0.000%` (`0` ticks) | **Active-D0 NVIDIA only:** `libcuda.so.595.104.02` internal driver event thread for PCI bus `0000:02` |
| 10 | `tokio-rt-worker` *(transient, open popover only)* | `ep_poll` | *(not present)* | *(not present)* | **Open popover only:** `libcosmic` `activation_token_subscription` Wayland handler thread (inherits `tokio-rt-worker` `comm` via `std::thread::spawn` from Tokio); exits cleanly upon `token_tx = None` on every popover close |

### `zbus 6` Tokio-Only Verification (`Cargo.lock`)

Direct inspection of `Cargo.lock` confirms Pulse's own D-Bus stack has **zero** `async-io` or `blocking` dependencies:
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (depends ONLY on `zbus_macros`, `zbus_utils`; runs strictly on Pulse's single Tokio worker).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (depends on `async-io` + `blocking`). This upstream `libcosmic` `a11y` dependency is the sole source of threads #6–#8.

### Persistent Hot-Tier `OwnedFd` Verification (Case A, `55` FDs)

Inspecting `/proc/3885161/fd` during Case A confirms **zero** persistent FDs on slow `hwmon` buses (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`):
- Hot-Tier `/proc` & `/sys` persistent `OwnedFd`s: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — single package sensor only), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}`, and per-NIC `{operstate,carrier}` nodes.
- Runtime FDs: `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (all disarmed), `3` `pipe`, `5` SHM/memfd.

---

## 5. `strace` Steady-State Syscall Audit

Because Pop!_OS ships with `kernel.yama.ptrace_scope = 1`, `strace -f -ttt -T` was launched as the direct parent of `cosmic-ext-applet-pulse` inside `cosmic-panel` (100% YAMA-compliant without `sudo`, preserving the inherited `WAYLAND_SOCKET` FD) in dedicated runs separate from the un-traced 120s CPU measurements. The first `15.0 s` of startup/priming was excluded to isolate true steady-state closed-panel activity.

### Case A — Non-GPU Closed Idle (`62.67 s` steady-state window: `t = 15.0 s .. 77.67 s`)

- **Total syscalls:** `3,020` calls in `62.67 s` = **`48.19 syscalls/sec`** across all 8 threads (vs. `48.45/s` pre-hardening baseline)
- **Steady-state `execve` / `execveat`:** **`0`** (zero telemetry subprocesses across full lifetime; the only startup `execve`s were upstream `winit-wayland`/`sctk-adwaita` font/portal lookups `dbus-send`, `gsettings`, `fc-match`)
- **Steady-state `timerfd_settime`:** **`0`**
- **Steady-state NVML `ioctl`:** **`0`** (`0` `/dev/nvidia*` FDs opened)

| Syscall | Calls (`62.67 s`) | Calls / sec | Role |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Hot-Tier persistent `OwnedFd` telemetry reads |
| `futex` | 724 | 11.55 | `pulse-poller` `mpsc::recv_timeout(2s)` sleep + mutex handoffs |
| `read` | 313 | 4.99 | Eventfd/pipe wakeups (`EAGAIN` non-blocking drains) |
| `epoll_ctl` | 251 | 4.01 | `calloop` / `winit` event loop arming |
| `epoll_pwait` | 251 | 4.01 | Main UI + `sctk` + `smithay-clipboard` idle waits |
| `write` | 196 | 3.13 | Eventfd wake notifications |
| `epoll_wait` | 140 | 2.23 | Tokio worker + `accesskit_unix` idle waits |
| `recvmsg` | 126 | 2.01 | Wayland socket reads |
| `brk` | 60 | 0.96 | Minor glibc heap adjustments (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **Exact 2.0 s closed-panel Wayland frame commits (`31` in `62.67 s`)** |
| `madvise` | 18 | 0.29 | Heap page reclamation |
| `openat` | 10 | 0.16 | **Warm-tier `/sys/class/net/<nic>/speed` once every `6.0 s`** |
| `close` | 10 | 0.16 | Matching close for Warm-tier NIC speed check |
| `mprotect` | 2 | 0.03 | Allocator page protection updates |

### Case B — Active-D0 NVML Closed Idle (`32.64 s` steady-state window: `t = 15.0 s .. 47.64 s`)

- **Total syscalls:** `1,849` calls in `32.64 s` = **`56.64 syscalls/sec`** across all 9 threads (`602` `pread64`, `21` `openat`/`close`, `16` `sendmsg` = `0.49 /s`)
- **Steady-state `execve`:** **`0`** | **Steady-state `timerfd_settime`:** **`0`**
- **NVML `ioctl` cadence (ADR 0003 Proof):** **`2` calls in `32.64 s` (`0.061 /s`)** — empirically confirming that after `3` consecutive `0%` GPU utilization samples, **ADR 0003 15-second idle backoff** throttles active-D0 NVML queries from every `2 s` down to once every `15 s` so kernel PCI runtime PM can enter D3cold undisturbed.

---

## 6. 20× Popover Open/Close Leak Proof

### Methodology

Driven live on a fresh default-config `5e87307` Pulse instance (`PID 3886162`, active-D0 RTX 5090 enabled) using `/dev/uinput` (`python3-evdev` virtual absolute pointer under standard seat ACL, zero root/`sudo`) sending genuine Wayland pointer clicks through `cosmic-comp` → `cosmic-panel`, followed by a 5-cycle instant-FD spot-check on final `86c0533` (`PID 3917621`):
1. Move cursor to a neutral coordinate and click Pulse's CPU pill on the top panel to open the `440 px` Frosted-Glass Bento popover.
2. Machine-verify open state (`RssShmem > 4,000 kB` and `Threads >= 10`), sample Open (`+1.5 s`), and record `/proc/<pid>/{status,smaps_rollup,fd}`.
3. Click the popover header Close (`×`) button to close.
4. Machine-verify closed state (`RssShmem < 1,000 kB` and `Threads == 9`), sample immediately after Close (`+0.3 s` for `malloc_trim(0)`, Wayland thread teardown, and FD drop) and settled after Close (`+1.5 s`), recording `/proc/<pid>/{status,smaps_rollup,fd}`.
5. Repeat for **20 consecutive cycles** (`20/20` opens verified, `20/20` closes verified), then settle `+5.0 s` closed.

### Leak Proof Table (`PID 3886162`, Post-Hardening `5e87307`)

| Checkpoint | VmRSS | RssAnon | RssShmem | PSS | Threads | Open FDs (+0.3 s → +1.5 s) | Notes |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Baseline (0 opens, closed)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | Pre-popover cold closed state |
| **Cycle 1 — Open** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` token thread, `+10.27 MiB` 2× HiDPI SHM, lazy `zbus 6` + `AllCores` FDs |
| **Cycle 1 — Closed** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `-12,292 kB` reclaimed via `malloc_trim(0)` + SHM drop; `+9` one-time lazy `zbus 6` / Warm-tier FDs |
| **Cycle 5 — Open** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | Identical `10` threads, `10,976 kB` SHM, `114` FDs |
| **Cycle 5 — Closed** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | `0` thread/SHM/FD delta vs. Cycle 1 |
| **Cycle 10 — Open** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | Identical `10` threads, `10,976 kB` SHM, `114` FDs |
| **Cycle 10 — Closed** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | Decelerating RSS plateau (`+128 kB` over 5 cycles) |
| **Cycle 15 — Open** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | Identical `10` threads, `10,976 kB` SHM, `114` FDs |
| **Cycle 15 — Closed** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | Only `+32 kB` over Cycles 10–15 |
| **Cycle 20 — Open** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | Identical `10` threads, `10,976 kB` SHM, `114` FDs |
| **Cycle 20 — Closed** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **`0` thread leak, `0 kB` SHM leak, `0` FD leak across all 20 cycles** |
| **Settled Post-20× (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 cycles verified; `+552 kB` total Cycle 1→20 (`-88 kB` tighter than baseline `+640 kB`)** |

### Leak Analysis
- **Zero Thread Leaks (`9 → 10 → 9` on 20/20 cycles):** Proves `PulseApplet::subscription` gating `activation_token_subscription` on `self.nav.popup` plus dropping `self.token_tx = None` in `finish_popup_close()` cleanly shuts down `libcosmic`'s Wayland activation-token handler thread on every close.
- **Zero Wayland SHM Leaks (`464 → 10,976 → 464 kB` on 20/20 cycles):** The full `10.27 MiB` `softbuffer` popup buffer allocation is released on every `destroy_popup`.
- **Instant Post-Close FD Reconciliation (`114 → 83` immediately at `+0.3 s`, verified on `86c0533`):** On `5e87307`, Wayland surface FDs dropped immediately (`114 → 107` at `+0.3 s`) while `CpuCollector` closed its 24 per-core `coretemp` FDs on the next sweep (`107 → 83` by `+1.5 s`). Following `86c0533` (`CpuCollector::set_coretemp_mode(PackageOnly)` calling `close_core_fds()` immediately without waiting for the next poll), a live 5-cycle spot-check on `PID 3917621` confirmed **`114 → 83` FDs immediately at `+0.3 s` on `5/5` cycles** (`0` transient `107` snapshots, `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` SHM, unchanged `cosmic-panel` PID `3710690`, `0` popup log errors). Switching to non-thermal tabs (GPU, Storage, Memory, Network, Power, Settings) also drops `114 → 90` FDs instantaneously.
- **Asymptotic RSS Plateau via `malloc_trim(0)`:** Closed RSS drops **`~12.2 MiB`** immediately on every close. The residual `+552 kB` delta from Cycle 1 Closed (`52,300 kB`) to Cycle 20 Closed (`52,852 kB`) decelerates cleanly (`+300 kB` over Cycles 1–5 → `+128 kB` over 5–10 → `+32 kB` over 10–15 → `+92 kB` over 15–20) as history ring buffers and `cosmic-text` glyph caches stabilize.

---

## 7. Resilience Stress Tests

### 7.1 Rapid COSMIC Theme Switches
Toggled live desktop theme configs (`com.system76.CosmicTheme.{Mode,Dark,Light}`) across **Light**, **Dark**, **High-Contrast (`is_high_contrast = true`)**, **Frosted Glass Off/On (`frosted_applets = false/true`, `frosted = Low/High`)**, and **Custom Accent (`#FF9F1CFF` Amber / `#2EC4B6FF` Emerald)** on live panel `PID 3509237` (25 total rapid transitions across 2 verification runs, `0.7–0.8 s` apart):
- **Crash / respawn count:** `0` (`same_pid = true` across all 25 transitions)
- **Thread / FD / SHM stability:** Rock-solid `9` threads, `74` FDs, `488 kB` SHM throughout every switch
- **RSS envelope:** `48,916 kB` baseline → `49,016 kB` post-restore (`+100 kB` total over 25 full theme reloads)

### 7.2 Horizontal ↔ Vertical Panel Orientation Switches
Cycled `com.system76.CosmicPanel.Panel/v1/anchor` live through `Top → Left → Bottom → Right → Top` for 2 complete rounds (`8` transitions, `1.5 s` dwell each) on `PID 3509237`:
- **Crash / layout wedge count:** `0` (`same_pid = true` across all 8 transitions)
- **Resource stability:** Identical `48,972 kB` VmRSS, `21,944 kB` RssAnon, `488 kB` RssShmem, `9` threads, and `74` FDs across every horizontal and vertical orientation.

### 7.3 Corrupt & Partial RON Config Recovery
1. **Cold-start corruption test:** Stopped Pulse, then wrote broken RON files into `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/`:
   - `top_bar`: truncated mid-struct (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme`: malformed syntax (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms`: type mismatch (`"not_a_u64_interval"`)
   - `units`: **valid** partial key (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **Result:** Pulse cold-started cleanly (`PID 3540951`), fell back to `PerformancePro` defaults for corrupt keys while **preserving valid `units`** (visually verified rendering `°F` and `Kbps` on the live panel), and ran cleanly over a 10s check (`0.10%` CPU, `48,752 kB` RSS, `9` threads, `74` FDs, zero panics in `journalctl`).
2. **Live hot-reload corruption test:** While `PID 3540951` was running, wrote invalid `alerts` (`CORRUPT_HOT_WRITE(((`) and overflowing `open_poll_ms` (`42949672959999999999999999`) directly into `v1/`.
   - **Result:** Zero crash (`same_pid = true`), constant `9` threads & `74` FDs, `48,884 kB` RSS, zero panics in `journalctl`.

### 7.4 P0 Panel Overflow & Orientation Freeze Torture Test (`5e87307`)
With `X-OverflowMinSize=1` installed and `cosmic-panel` PID `3710690` live, opened Pulse's **Settings → Top Bar** popover and kept it open continuously across:
1. All **5 one-click presets** (*Minimalist*, *Performance Pro*, *Thermal Watcher*, *Power Bar*, *Micro Rings Only*) clicked live in sequence.
2. An **8-module `Large`-font stress layout** (`1,511 / 540 px · 6 hidden for space`), visually confirming active top-bar shedding (`2/8` fitting pills rendered cleanly within the `540 px` ceiling) and live amber `Hidden — no space` module badges inside Settings.
3. Full **4-orientation live panel cycling** (`Top → Left → Bottom → Right → Top`) while Settings remained open.
4. Post-torture responsiveness check: panel clock ticked cleanly (`03:48:59 → 03:49:01`) and clicking Pulse cleanly toggled the popover (`4,304 ↔ 14,816 kB` SHM).
- **Result: 100% PASS.** `cosmic-panel` PID `3710690` never changed, `journalctl --user` recorded **`0`** `No parent surface found for popup` and **`0`** `surface missing from known popups` messages, and zero freezes or applet crashes occurred.

---

## 8. Open-Popover CPU & `libcosmic` `Autosize` Analysis (`5e87307`)

Measured live on `PID 3886162` (`440 px` logical width = `880 px` physical @ 200% HiDPI scale, Frosted Glass enabled, active-D0 RTX 5090, `open_poll_ms = 1000`), holding the cursor neutral at `(40, 1200)` to eliminate hover chatter, compared directly against the pre-hardening `99d013f` baseline:

| Popover View | Window | Post-Hardening CPU (`5e87307`) | Pre-Hardening Baseline | Delta | Main UI / `pulse-poller` | VmRSS (`PSS`) | RssShmem | Thr / FDs |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **Overview (Live 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **Overview (Paused 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **CPU Tab (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **GPU Tab (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **Sensors / Fans Tab (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **Storage Tab (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **Memory Tab (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **Network Tab (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **Power Tab (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **Settings Studio** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **Post-Tabs Closed (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### Honest Analysis of Open-Popover CPU & `libcosmic` `Autosize`
1. **Substantial Selective-Cache Gains Across Detail Tabs & Overview:** Replacing blind `clear_all()` on every 1 Hz tick with quantized active-tab `TabChartCaches` invalidation, guarding `OverviewChartCaches` to `TabId::Overview`, batching per-core grid fills, and collapsing flat sparkline runs cut live CPU by **`-46.4%` on Storage (`1.25% → 0.67%`)**, **`-31.6%` on GPU (`1.58% → 1.08%`)**, **`-30.1%` on Power (`0.83% → 0.58%`)**, **`-13.0%` on Memory (`1.92% → 1.67%`)**, **`-11.8%` on Overview (`2.87% → 2.53%`, `-22.5%` UI thread)**, and **`-6.8%` on Sensors (`2.50% → 2.33%`)**, while keeping **Settings Studio completely flat at `0.60%`** despite adding the live Space Budget visualizer.
2. **Zero `Autosize` Runaway Redraw Loop When Idle:** In `libcosmic@3479b2fd`, `popup_container()` wraps the popover in `Autosize` (`src/widget/autosize.rs`), and `iced/winit/src/lib.rs:1423–1467` injects `Event::Wayland(RequestResize)` on every active window update pass, comparing `requested_size.cast::<u32>()` against physical surface dimensions. Pausing live Overview telemetry drops the main UI thread from `2.07%` down to **`0.25%`** (3 ticks in `12.0 s`), confirming Pulse's fixed `440 px` layout (`POPUP_TARGET_WIDTH`) never triggers a configure/resize feedback loop.
3. **Where the Remaining `~2.1%` Live Overview UI Cost Comes From:** Because Pulse deliberately disables `wgpu` to avoid `~150–300 MiB` of Vulkan/Mesa GPU context RSS inside a panel applet, every `1 Hz` telemetry update rasterizes the `440×~750` logical (`880×~1500` physical @ 200% HiDPI) translucent Frosted-Glass Bento dashboard on CPU via `iced_tiny_skia`, performs one `Autosize` layout pass, and blits via `softbuffer` SHM. Because `libcosmic` only keeps the popover alive while the user is actively inspecting it, total desktop impact returns to **`0.083%–0.108%`** the instant the popover closes.
4. **Active-Tab Resource Gating Works End-to-End:** Switching from Overview/CPU/Sensors (`114` FDs) to GPU, Storage, Memory, Network, Power, or Settings immediately releases all 24 `coretemp` `AllCores` FDs (`114 → 90` FDs), and `pulse-poller` drops to `0.08%` on tabs that don't scan `/proc/[pid]/stat` (`TOP_PROCS`).

---

## 9. 11-Locale Internationalization & `DeviceCapabilities` Release Footprint

Following the 1-locale baseline (`86c0533`), Pulse landed two final v0.1.0 milestones with **zero `Cargo.lock` dependency changes** (Flatpak `cargo-sources.json` unchanged):

1. **Wave-1 11-Locale Localization (`cf39170` / `176def4`):** Added 10 complete LTR Fluent catalogs (`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; historical milestone of `14,036` total embedded keys / `1,276` per locale), localized `.desktop` metadata, and live 440 px visual-audit refinements.
2. **Cross-Device `DeviceCapabilities` Hardening & 11-Locale AppStream Metainfo (`5505ec6`..`1e0aec7`):** Added zero-syscall `DeviceCapabilities` modeling, visibility-aware top-bar budgeting (`fit_top_bar_to_budget_with_visibility`), Zswap/dual-battery/DRM/ARM64 collector hardening, `Sensors` tab rename, `Power Saver` & `Software Display` adaptive states, 11-locale `metainfo.xml`, and `+23` net Fluent keys per locale (**`14,289` total validated keys; `1,299` per locale**).

### Release Binary & `.deb` Footprint Progression

| Metric | 1-Locale Baseline (`86c0533`) | Wave-1 11-Locale (`1,276` keys/locale) | Final v0.1.0 (`1,299` keys/locale, `1e0aec7`) | Delta vs. 1-Locale Baseline |
| :--- | :---: | :---: | :---: | :---: |
| **Stripped Binary (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | Embedded FTL catalogs live in `.rodata` |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **Binary SHA-256** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | Verified (`just build-release`) |
| **Native `.deb` (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **Dynamic shared libraries (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | Identical | **Identical (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | Zero new deps |

> **Post-`DeviceCapabilities` incremental cost:** Compared against the Wave-1 11-locale build (`22,297,312` B binary / `6,489,756` B `.deb`), the cross-device `DeviceCapabilities` engine, hardened collectors, adaptive UI states, `+253` Fluent keys across 11 locales (`14,036 → 14,289`), and 11-locale AppStream `metainfo.xml` added just **`+120,320` B (`+117.50 KiB`, `+0.54%`)** to the stripped release binary and **`+47,540` B (`+46.43 KiB`, `+0.73%`)** to the compressed `.deb` package.

### Live Non-English Closed-Idle Spot-Check (`de_DE.UTF-8`, Cold Start, 25 s Strictly Closed)

Measured live on the same Bonobo WS inside `cosmic-panel` (`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, default `PerformancePro` config with Active-D0 RTX 5090, `25 s` strictly closed):

| Metric | Live `de_DE.UTF-8` (`PID 1881378`) | 1-Locale Active-D0 Baseline (Case B) | Delta |
| :--- | :---: | :---: | :---: |
| **GPU State** | Active-D0 RTX 5090 (`0000:02:00.0`, `active`/`on`, 11 maps) | Active-D0 RTX 5090 (11 maps) | Identical |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **Threads / Open FDs** | **`9` threads / `74` FDs** | `9` threads / `74` FDs | **`0` / `0`** |

> **Single-locale heap confirmation:** The modest **`+844 kB`** `RssAnon` delta confirms `LANGUAGE_LOADER` parses only the single active non-English Fluent bundle plus the English fallback into heap — never all 11 embedded catalogs. Live visual audits across `de`, `ru`, `zh-Hans`, and `ja` inside `cosmic-panel` (unchanged panel PID `3710690`, `0` popup log errors, 12/12 views verified after `cf39170` and `176def4`) confirmed zero 440 px clipping or wrapping.

---

## 10. Reproducible Audit Commands

```bash
# 1. Build stripped fat-LTO release binary and inspect size / dynamic links
cargo build --release -p cosmic-ext-applet-pulse
ls -lh target/release/cosmic-ext-applet-pulse
size target/release/cosmic-ext-applet-pulse
file target/release/cosmic-ext-applet-pulse
ldd target/release/cosmic-ext-applet-pulse

# 2. Verify live PID, memory breakdown, thread roster, and open FDs in cosmic-panel
PID=$(pidof -s cosmic-ext-applet-pulse)
grep -E 'VmRSS|RssAnon|RssFile|RssShmem|Threads' /proc/$PID/status
grep -E '^(Rss|Pss):' /proc/$PID/smaps_rollup
for t in /proc/$PID/task/*; do echo "$(basename "$t") $(cat "$t/comm") $(cat "$t/wchan")"; done
ls -1 /proc/$PID/fd | wc -l

# 3. Compute exact 120-second idle CPU % from /proc/<pid>/stat (utime + stime)
HZ=$(getconf CLK_TCK)
T0=$(awk '{print $14+$15}' /proc/$PID/stat)
sleep 120
T1=$(awk '{print $14+$15}' /proc/$PID/stat)
awk -v d=$((T1-T0)) -v hz="$HZ" 'BEGIN { printf "120s CPU (1 core): %.4f%% (%d ticks)\n", (d/hz)/120*100, d }'

# 4. Verify zero zbus 6 async-io/blocking deps in Cargo.lock
cargo tree -e features -i zbus

# 5. Steady-state strace (YAMA ptrace_scope=1 compliant without sudo: trace as parent wrapper)
# Place a temporary wrapper at ~/.local/bin/cosmic-ext-applet-pulse executing:
#   exec strace -f -ttt -T -o /tmp/pulse-strace.log -- /path/to/target/release/cosmic-ext-applet-pulse "$@"
# Run for 75s in cosmic-panel, restore the real ELF binary, then verify zero steady-state
# execve and timerfd_settime calls after the first 15s startup window.
```

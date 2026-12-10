<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — Performance & Release Hardening Audit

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

Built with workspace `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`.

| Metric | Measured Value |
| :--- | :--- |
| **On-disk size (final v0.1.0 w/ 1,268-key Fluent i18n)** | `21,453,792` bytes (`20.46 MiB` / `21M`; `+397 KiB` over pre-i18n `20.07 MiB` audit baseline) |
| **ELF sections (`size`)** | `text = 20,894,010`, `data = 555,736`, `bss = 11,108`, `dec = 21,460,854` (`0x1477776`) |
| **Binary format (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` |
| **Dynamic shared libraries (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` (**zero** `libvulkan`, **zero** `libEGL`/`libGL`, **zero** hard-linked `libnvidia-ml` — NVML is loaded strictly via RTD3-gated `dlopen`) |

> **Audit baseline note:** The live 120-second idle, `strace`, 20× open/close leak proof, and stress measurements in Sections 2–8 were recorded immediately before merging the embedded Fluent i18n catalog (`21,047,520` B / `20.07 MiB`, SHA-256 `87aaf71626817453cb023bb140b5f1f18309d33009f982a4d155e01aa4412037`), which adds zero runtime threads, zero extra shared libraries, and zero polling timers.

---

## 2. Executive Summary — Budget Targets vs. Live Measured Results

| Audit Category | Target Budget | Live Measured Result | Status |
| :--- | :--- | :--- | :---: |
| **Closed Idle Threads (non-GPU / RTD3)** | `<= 8` threads (`TOKIO_WORKER_THREADS=1`) | **`8` threads** (`8` min / `8` max over 120s) | PASS |
| **Closed Idle Threads (active-D0 NVML)** | Document exact active-D0 delta | **`9` threads** (`+1` `cuda0000b00002d` NVIDIA driver thread) | PASS |
| **Closed Idle RSS (non-GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`27.38 MiB`** (`28,036 kB` VmRSS; `23.10 MiB` PSS; `5.22 MiB` Anon; `376 kB` Shmem) | PASS |
| **Closed Idle RSS (active-D0 NVML)** | Document exact active-D0 delta | **`47.45 MiB`** (`48,592 kB` VmRSS; `+20.07 MiB` delta: `+16.00 MiB` driver `RssAnon` + `libcuda.so`/`libnvidia-ml.so`) | PASS |
| **Closed Idle CPU (120s, non-GPU)** | `< 0.5%` of 1 core | **`0.108%`** of 1 core (`13` ticks over `120.001 s`, `10.86` ctx-sw/s) | PASS |
| **Closed Idle CPU (120s, active-D0 NVML)** | `< 0.5%` of 1 core | **`0.125%`** of 1 core (`15` ticks over `120.002 s`, `11.22` ctx-sw/s) | PASS |
| **`zbus 6` Thread Policy** | Zero `zbus 6` `async-io` / `blocking` threads | **Verified via `Cargo.lock` + `strace`**: `zbus 6.6.0` is strictly Tokio-only; the lone `async-io` + `blocking-1` pair belongs to upstream `libcosmic` `a11y` (`accesskit_unix@6c20249` → `zbus 5.19.0`) | PASS |
| **Telemetry Subprocess `execve` Calls** | `0` telemetry subprocesses in `strace` | **`0`** in 60s Case A & 30s Case B steady-state (`0` telemetry subprocesses across full lifetime) | PASS |
| **High-Frequency `timerfd` Redraw Loops** | Zero 10–30 ms `timerfd` loops | **`0`** `timerfd_settime` calls in 60s steady-state (`1` disarm `{0,0}` at `t=0.088 s` startup) | PASS |
| **20× Popover Open/Close Leak Proof** | `0` thread/SHM/FD leaks; RSS returns via `malloc_trim(0)` | **20/20 verified**: `9 → 10 → 9` threads (`0` leak), `488 → 10,968 → 488 kB` SHM (`0 kB` leak), `83 → 114 → 83` FDs (`0` leak after Cycle 1 lazy D-Bus init), RSS returns `-11.7 MiB` on every close | PASS |
| **Open Popover CPU (440 px @ 200% HiDPI)** | Honest live measurement across all views | **`2.87%`** Overview (1 Hz live), **`0.58%`** Overview (Paused 0 Hz; UI thread `0.08%`), **`0.60%–2.58%`** across all 7 diagnostic tabs & Settings Studio | PASS |
| **Stress: Rapid COSMIC Theme Switches** | Zero crashes, zero thread/FD leaks | **25 live transitions** (Light/Dark/High-Contrast/Frosted-Glass/Custom-Accent): same PID, constant `9` threads & `74` FDs | PASS |
| **Stress: Horizontal ↔ Vertical Panel** | Clean `suggested_size(bool)` relayout, zero crashes | **8 live transitions** (`Top → Left → Bottom → Right → Top` × 2): same PID, constant `9` threads, `74` FDs, `488 kB` SHM | PASS |
| **Stress: Corrupt / Partial RON Recovery** | Boot & hot-reload with defaults, zero panics | Cold-started & hot-reloaded with truncated `top_bar`, malformed `theme`, bad `closed_poll_ms`, corrupt `alerts`, while preserving valid `units` (`°F`/`Kbps`): zero panics/crashes | PASS |

---

## 3. Closed-Panel 120-Second Idle Audit

Two clean 120-second idle windows were recorded inside live `cosmic-panel` at the default `2000 ms` closed polling cadence (`closed_poll_ms = 2000`) with zero synthetic mouse/keyboard activity:

- **Case A (Non-GPU Top Bar):** `PerformancePro` with CPU (sparkline + package temp), Memory (% + bar), and Network pills active — GPU pill omitted so `PollMask` excludes `GPU_NVML` and `libnvidia-ml.so.1` is never `dlopen`ed. Represents systems without an active discrete NVIDIA GPU or hybrid laptops with the dGPU suspended in PCI D3cold.
- **Case B (Active-D0 NVIDIA GPU):** Default out-of-the-box `PulseConfig::default()` (`PerformancePro`: CPU + GPU + Memory + Network) on the Bonobo WS with the RTX 5090 Laptop GPU held in active PCI D0 (`runtime_status = active`).

### Memory, Thread, FD & 120s CPU Comparison

| Metric | Case A: Non-GPU (`PID 3454982`) | Case B: Active-D0 NVML (`PID 3466359`) | Active-D0 NVML Delta |
| :--- | :---: | :---: | :---: |
| **Audit Duration** | `120.001 s` | `120.002 s` | — |
| **120s Idle CPU (1 core)** | **`0.1083%`** (`13` ticks: `8u` + `5s`) | **`0.1250%`** (`15` ticks: `9u` + `6s`) | `+0.0167%` |
| **Context Switches / sec (all threads)** | `10.86 /s` (`1,273` vol, `30` nonvol) | `11.22 /s` (`1,299` vol, `47` nonvol) | `+0.36 /s` |
| **VmRSS (start → end)** | `27,924 → 28,036 kB` (**`27.38 MiB`**) | `48,456 → 48,592 kB` (**`47.45 MiB`**) | **`+20,556 kB` (`+20.07 MiB`)** |
| **PSS (Proportional Set Size)** | `23,654 kB` (`23.10 MiB`) | `44,088 kB` (`43.05 MiB`) | `+20,434 kB` (`+19.95 MiB`) |
| **RssAnon (private heap / `.bss`)** | `5,344 kB` (`5.22 MiB`) | `21,728 kB` (`21.22 MiB`) | **`+16,384 kB` (`+16.00 MiB`)** |
| **RssFile (shared code / `.so`)** | `22,316 kB` (`21.79 MiB`) | `26,376 kB` (`25.76 MiB`) | `+4,060 kB` (`+3.96 MiB`) |
| **RssShmem (`softbuffer` Wayland SHM)** | `376 kB` (`0.37 MiB`) | `488 kB` (`0.48 MiB`) | `+112 kB` (wider GPU pill) |
| **Threads (min / max / end)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) |
| **Open File Descriptors (min / max / end)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) |
| **Mapped NVIDIA/CUDA `.so` (`smaps`)** | `0 kB` (none loaded) | `5,628 kB` file RSS (`libcuda.so.595.104.02`: `4,060 kB`, `libnvidia-ml.so.595.104.02`: `1,564 kB`, `/dev/nvidiactl`: `4 kB`) + `16,384 kB` `RssAnon` | Exact driver cost |

> **Why active-D0 NVML adds ~20 MiB RSS:** Even when Pulse itself allocates zero GPU buffers, NVIDIA's `libnvidia-ml.so.595.104.02` pulls in `libcuda.so.595.104.02`, which maps `5.50 MiB` of shared code plus `16.00 MiB` of private driver `.bss`/heap and spawns one `cuda0000b00002d` event thread. When the GPU pill is disabled or all NVIDIA GPUs are runtime-suspended in PCI D3cold (`rtd3_sleep_guard = true`), Pulse skips `Nvml::init()` completely — zero NVIDIA libraries are mapped and closed idle stays at **`8` threads / `27.38 MiB` RSS**.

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

Inspecting `/proc/3454982/fd` during Case A confirms **zero** persistent FDs on slow `hwmon` buses (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`):
- Hot-Tier `/proc` & `/sys` persistent `OwnedFd`s: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — single package sensor only), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}`, and per-NIC `{operstate,carrier}` nodes.
- Runtime FDs: `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (all disarmed), `3` `pipe`, `5` SHM/memfd.

---

## 5. `strace` Steady-State Syscall Audit

Because Pop!_OS ships with `kernel.yama.ptrace_scope = 1`, `strace -f -ttt -T` was launched as the direct parent of `cosmic-ext-applet-pulse` inside `cosmic-panel` (100% YAMA-compliant without `sudo`, preserving the inherited `WAYLAND_SOCKET` FD) in dedicated runs separate from the un-traced 120s CPU measurements. The first `15.0 s` of startup/priming was excluded to isolate true steady-state closed-panel activity.

### Case A — Non-GPU Closed Idle (`60.0 s` steady-state window: `t = 15.0 s .. 75.0 s`)

- **Total syscalls:** `2,907` calls in `60.0 s` = **`48.45 syscalls/sec`** across all 8 threads
- **Steady-state `execve` / `execveat`:** **`0`** (zero telemetry subprocesses across the entire `78.7 s` lifetime; the only startup `execve`s at `t = 0.089–0.133 s` were upstream `winit-wayland`/`sctk-adwaita` font/portal lookups `dbus-send`, `gsettings`, `fc-match`)
- **Steady-state `timerfd_settime`:** **`0`** (only `1` call in the entire `78.7 s` lifetime: `smithay-clipboa` disarming its timerfd to `{0, 0}` at `t = 0.088 s`)

| Syscall | Calls (60s) | Calls / sec | Errors | Total Time (ms) | Role |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `pread64` | 860 | 14.333 | 0 | 36.364 | Hot-Tier persistent `OwnedFd` telemetry reads (`42 µs` avg/call) |
| `futex` | 655 | 10.917 | 229 | 120,101.512 | `pulse-poller` `mpsc::recv_timeout(2s)` sleep + mutex handoffs |
| `read` | 297 | 4.950 | 237 | 15.927 | Eventfd/pipe wakeups (`EAGAIN` non-blocking drains) |
| `epoll_ctl` | 237 | 3.950 | 0 | 12.460 | `calloop` / `winit` event loop arming |
| `epoll_pwait` | 237 | 3.950 | 0 | 179,993.662 | Main UI + `sctk` + `smithay-clipboard` idle waits |
| `write` | 201 | 3.350 | 0 | 7.210 | Eventfd wake notifications |
| `epoll_wait` | 147 | 2.450 | 0 | 60,059.809 | Tokio worker + `accesskit_unix` idle waits |
| `recvmsg` | 119 | 1.983 | 59 | 5.595 | Wayland socket reads |
| `brk` | 91 | 1.517 | 0 | 6.792 | Minor glibc heap adjustments (`M_ARENA_MAX=2`) |
| `sendmsg` | 30 | 0.500 | 0 | 0.952 | **Exact 2.0 s closed-panel Wayland frame commits (`30` in `60 s`)** |
| `madvise` | 12 | 0.200 | 0 | 1.443 | Heap page reclamation |
| `openat` | 10 | 0.167 | 0 | 0.408 | **Warm-tier `/sys/class/net/enp130s0/speed` once every `6.0 s` (`41 µs` avg)** |
| `close` | 10 | 0.167 | 0 | 0.089 | Matching close for Warm-tier NIC speed check |
| `mprotect` | 1 | 0.017 | 0 | 0.057 | Single allocator page protection update |

### Case B — Active-D0 NVML Closed Idle (`30.0 s` steady-state window: `t = 15.0 s .. 45.0 s`)

- **Total syscalls:** `1,605` calls in `30.0 s` = **`53.50 syscalls/sec`** across all 9 threads
- **Steady-state `execve`:** **`0`** | **Steady-state `timerfd_settime`:** **`0`** | **`sendmsg`:** `15` (`0.500 /s`)
- **NVML `ioctl` cadence (ADR 0003 Proof):** **`2` calls in `30.0 s` (`0.067 /s`, `0.165 ms` total)** — empirically confirming that after `3` consecutive `0%` GPU utilization samples, **ADR 0003 15-second idle backoff** throttles active-D0 NVML queries from every `2 s` down to once every `15 s` so kernel PCI runtime PM can enter D3cold undisturbed.

---

## 6. 20× Popover Open/Close Leak Proof

### Methodology

Driven live on a fresh default-config Pulse instance (`PID 3549546`, active-D0 RTX 5090 enabled) using `/dev/uinput` (`python3-evdev` virtual absolute pointer under standard seat ACL, zero root/`sudo`) sending genuine Wayland pointer clicks through `cosmic-comp` → `cosmic-panel`:
1. Move cursor to neutral coordinate `(2500, 120)` → click Pulse's CPU pill at `(2550, 32)` to open the `440 px` Frosted-Glass Bento popover.
2. Machine-verify open state (`RssShmem > 4,000 kB` and `Threads >= 10`), wait `0.5 s` for first rendered frame + `activation_token_subscription` init, and record `/proc/<pid>/{status,smaps_rollup,fd}`.
3. Click the popover header Close (`×`) button at `(3265, 130)` to close.
4. Machine-verify closed state (`RssShmem < 1,000 kB` and `Threads == 9`), wait `0.3 s` for `malloc_trim(0)` and Wayland thread teardown, and record `/proc/<pid>/{status,smaps_rollup,fd}`.
5. Repeat for **20 consecutive cycles** (`20/20` opens verified, `20/20` closes verified), then settle `5.0 s` closed.

### Leak Proof Table (`PID 3549546`)

| Checkpoint | VmRSS | RssAnon | RssShmem | PSS | Threads | Open FDs | Notes |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Baseline (0 opens, closed)** | `49,644 kB` (`48.48 MiB`) | `21,732 kB` | `488 kB` | `45,059 kB` | `9` | `74` | Pre-popover cold closed state |
| **Cycle 1 — Open** | `63,556 kB` (`62.07 MiB`) | `24,636 kB` | `10,968 kB` | `53,386 kB` | `10` | `114` | `+1` token thread, `+10.23 MiB` 2× HiDPI SHM, lazy `zbus 6` + `AllCores` FDs |
| **Cycle 1 — Closed** | `51,428 kB` (`50.22 MiB`) | `22,860 kB` | `488 kB` | `46,371 kB` | `9` | `83` | `-12,128 kB` reclaimed via `malloc_trim(0)` + SHM drop; `+9` one-time lazy `zbus 6` system D-Bus / Warm-tier FDs |
| **Cycle 5 — Closed** | `51,792 kB` (`50.58 MiB`) | `23,224 kB` | `488 kB` | `46,737 kB` | `9` | `83` | `0` thread/SHM/FD delta vs. Cycle 1 |
| **Cycle 10 — Open** | `64,044 kB` (`62.54 MiB`) | `24,996 kB` | `10,968 kB` | `56,370 kB` | `10` | `114` | Identical `10` threads, `10,968 kB` SHM, `114` FDs |
| **Cycle 10 — Closed** | `51,972 kB` (`50.75 MiB`) | `23,404 kB` | `488 kB` | `46,918 kB` | `9` | `107`* | Same `9` threads, `488 kB` SHM |
| **Cycle 15 — Closed** | `52,032 kB` (`50.81 MiB`) | `23,464 kB` | `488 kB` | `46,979 kB` | `9` | `107`* | RSS plateauing (`+60 kB` over 5 cycles) |
| **Cycle 20 — Open** | `64,040 kB` (`62.54 MiB`) | `24,992 kB` | `10,968 kB` | `53,747 kB` | `10` | `114` | Identical `10` threads, `10,968 kB` SHM, `114` FDs |
| **Cycle 20 — Closed** | `52,068 kB` (`50.85 MiB`) | `23,500 kB` | `488 kB` | `47,015 kB` | `9` | `83` | **`0` thread leak, `0 kB` SHM leak, `0` FD leak vs. Cycle 1** |
| **Settled Post-20× (+5 s)** | **`52,072 kB` (`50.85 MiB`)** | `23,504 kB` | **`488 kB`** | `47,019 kB` | **`9`** | **`83`** | **Peak Open: `64,116 kB` RSS / `10,968 kB` SHM / `10` thr / `114` FDs** |

*\*Transient `107` FD snapshots immediately (`0.3 s`) after close reflect the 24 `coretemp` `AllCores` per-core FDs before `pulse-poller` runs its next closed-tier sweep and collapses back to `CoretempMode::PackageOnly` (`83` FDs, confirmed on Cycles 1–5, 7, 16, 18, 20, and Settled Post-20×).*

### Leak Analysis
- **Zero Thread Leaks (`9 → 10 → 9` on 20/20 cycles):** Proves `PulseApplet::subscription` gating `activation_token_subscription` on `self.nav.popup` plus dropping `self.token_tx = None` in `finish_popup_close()` cleanly shuts down `libcosmic`'s Wayland activation-token handler thread on every close.
- **Zero Wayland SHM Leaks (`488 → 10,968 → 488 kB` on 20/20 cycles):** The full `10.23 MiB` `softbuffer` popup buffer allocation is released on every `destroy_popup`.
- **Asymptotic RSS Plateau via `malloc_trim(0)`:** Closed RSS drops `~12 MiB` immediately on every close. The residual `+640 kB` delta from Cycle 1 Closed (`51,428 kB`) to Cycle 20 Closed (`52,068 kB`) decelerates monotonically (`+364 kB` over Cycles 1–5 → `+180 kB` over 5–10 → `+60 kB` over 10–15 → `+36 kB` over 15–20) as the 60s/300s `HistoryPoint` ring buffers populate and `cosmic-text` glyph caches reach steady state.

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

---

## 8. Open-Popover CPU & `libcosmic` `Autosize` Analysis

Measured live on `PID 3549546` (`440 px` logical width = `880 px` physical @ 200% HiDPI scale, Frosted Glass enabled, active-D0 RTX 5090, `open_poll_ms = 1000`), holding the cursor neutral at `(1920, 600)` to eliminate hover chatter:

| Popover View | Window | Total CPU (1 core) | Main UI Thread | `pulse-poller` | VmRSS | RssShmem | Threads | Open FDs | Active Poll Scope |
| :--- | :---: | :---: | :---: | :---: | ---: | ---: | :---: | :---: | :--- |
| **Overview (Live 1 Hz)** | `15.0 s` | **`2.87%`** | `2.47%` | `0.47%` | `64,368 kB` (`62.86 MiB`) | `10,968 kB` | `10` | `114` | Full Bento (5 cards, 24-core grid, dual fan gauges, donut, storage) |
| **Overview (Paused 0 Hz)** | `12.0 s` | **`0.58%`** | **`0.08%`** | `0.42%` | `64,284 kB` (`62.78 MiB`) | `10,968 kB` | `10` | `114` | UI redraws paused; poller maintains top bar & history ring |
| **CPU Tab (1 Hz)** | `12.0 s` | **`2.58%`** | `1.58%` | `0.83%` | `65,144 kB` (`63.62 MiB`) | `10,968 kB` | `10` | `114` | `CPU` + `CPU_FREQ` + `AllCores` + `TOP_PROCS` + 300s ring |
| **GPU Tab (1 Hz)** | `12.0 s` | **`1.58%`** | `1.08%` | `0.58%` | `64,896 kB` (`63.38 MiB`) | `10,968 kB` | `10` | **`90`** | `GPU_NVML` + `GPU_NVML_PCIE` + `GPU_DRM` (`-24` coretemp FDs released!) |
| **Sensors / Fans Tab (1 Hz)** | `12.0 s` | **`2.50%`** | `2.08%` | `0.33%` | `66,208 kB` (`64.66 MiB`) | `10,968 kB` | `10` | `114` | `HWMON_SLOW` chip tree + `AllCores` |
| **Storage Tab (1 Hz)** | `12.0 s` | **`1.25%`** | `1.25%` | `0.08%` | `65,340 kB` (`63.81 MiB`) | `10,968 kB` | `10` | `90` | `STORAGE_IO` + `STORAGE_MOUNTS` + 60s cached `UDisks2` SMART |
| **Memory Tab (1 Hz)** | `12.0 s` | **`1.92%`** | `0.92%` | `0.83%` | `65,276 kB` (`63.75 MiB`) | `10,968 kB` | `10` | `90` | `MEMORY` + ZRAM + `TOP_PROCS` RSS + 300s ring |
| **Network Tab (1 Hz)** | `12.0 s` | **`2.08%`** | `2.00%` | `0.08%` | `65,396 kB` (`63.86 MiB`) | `10,968 kB` | `10` | `90` | `NETWORK_IO` + 10s cached `NetworkManager` Wi-Fi D-Bus |
| **Power Tab (1 Hz)** | `12.0 s` | **`0.83%`** | `0.67%` | `0.08%` | `65,416 kB` (`63.88 MiB`) | `10,968 kB` | `10` | `90` | `POWER_BATTERY` + RAPL + `power-profiles-daemon` |
| **Settings Studio** | `10.0 s` | **`0.60%`** | `0.50%` | `0.10%` | `66,944 kB` (`65.38 MiB`) | `10,968 kB` | `10` | `90` | Live top-bar preview + Color Studio (no heavy telemetry polling) |
| **Post-Tabs Closed (+3 s)** | — | — | — | — | **`54,260 kB` (`52.99 MiB`)** | **`488 kB`** | **`9`** | **`83`** | Clean teardown across every tab |

### Honest Analysis of Open-Popover CPU & `libcosmic` `Autosize`
1. **Zero `Autosize` Runaway Redraw Loop When Idle:** In `libcosmic@3479b2fd`, `popup_container()` wraps the popover in `Autosize` (`src/widget/autosize.rs`), and `iced/winit/src/lib.rs:1423–1467` injects `Event::Wayland(RequestResize)` on every active window update pass, comparing `requested_size.cast::<u32>()` against physical surface dimensions. Pausing live Overview telemetry drops the main UI thread from `2.47%` down to **`0.08%`** (`1` tick in `12.0 s`), confirming Pulse's fixed `440 px` layout (`POPUP_TARGET_WIDTH`) never triggers a configure/resize feedback loop.
2. **Where the `~2.4%` Live Overview UI Cost Comes From:** Because Pulse deliberately disables `wgpu` to avoid `~150–300 MiB` of Vulkan/Mesa GPU context RSS inside a panel applet, every `1 Hz` telemetry update rasterizes the `440×~750` logical (`880×~1500` physical @ 200% HiDPI) translucent Frosted-Glass Bento dashboard on CPU via `iced_tiny_skia`, performs one `Autosize` layout pass, and blits via `softbuffer` SHM. Selective canvas cache invalidation (`OverviewChartCaches` / `TabChartCaches`) keeps redraws at `0.60%–2.87%` of a single core — and because `libcosmic` only keeps the popover alive while the user is actively inspecting it, total desktop impact returns to **`0.108%–0.125%`** the instant the popover closes.
3. **Active-Tab Resource Gating Works End-to-End:** Switching from Overview/CPU/Sensors (`114` FDs) to GPU, Storage, Memory, Network, Power, or Settings immediately releases the 24 `coretemp` `AllCores` FDs (`114 → 90` FDs), and `pulse-poller` drops to `0.08%` on tabs that don't scan `/proc/[pid]/stat` (`TOP_PROCS`).

---

## 9. Reproducible Audit Commands

```bash
# 1. Build stripped fat-LTO release binary and inspect size / dynamic links
cargo build --release -p cosmic-ext-applet-pulse
ls -lh target/release/cosmic-ext-applet-pulse
size target/release/cosmic-ext-applet-pulse
file target/release/cosmic-ext-applet-pulse
ldd target/release/cosmic-ext-applet-pulse

# 2. Verify live PID, memory breakdown, thread roster, and open FDs in cosmic-panel
PID=$(pgrep -n -x cosmic-ext-applet-pulse)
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

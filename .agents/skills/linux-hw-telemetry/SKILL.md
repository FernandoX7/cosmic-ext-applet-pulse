---
name: linux-hw-telemetry
description: >-
  Implement and test strictly read-only Linux hardware telemetry collectors in
  crates/pulse-telemetry using /proc, /sys, and optional tokio-only zbus D-Bus
  interfaces. Use when adding CPU, memory, thermal, fan, GPU, battery, or I/O
  sensor readers.
---

# Linux Hardware Telemetry Engineering (`pulse-telemetry`)

Use this runbook whenever modifying `crates/pulse-telemetry`.

## 1. Non-Negotiable Constraints

- **Strictly read-only:** Only read from Linux kernel pseudo-filesystems (`/proc`, `/sys`), dynamic `libnvidia-ml.so.1` (gated behind PCI RTD3 runtime PM), or read-only D-Bus properties/methods. Never write to `/sys`, never request root, and never invoke Polkit.
- **Zero subprocesses:** Never call `std::process::Command` or `tokio::process::Command` (no `sensors`, `nvidia-smi`, `intel_gpu_top`, `lsblk`, `dmidecode`, `ip`, etc.).
- **Zero GUI or bloated dependencies:** `crates/pulse-telemetry` (`MPL-2.0`) must never depend on `libcosmic`, `iced`, `wgpu`, `wayland`, `sysinfo`, or `regex`.
- **`zbus` tokio-only rule:** Always inherit `zbus = { workspace = true, optional = true }` (`default-features = false, features = ["tokio"]`). Verify `cargo tree -p pulse-telemetry --all-features -e normal` has **zero** `async-io` and **zero** `blocking` crates. Because `zbus::proxy` is disabled under minimal `zbus 6` features, use direct `conn.call_method(...)` + `zbus::OwnedVariant` (and `MatchRule::builder()...build()?` + `NonZeroUsize::new(...)`).
- **SPDX & Lint Cleanliness:** Start every `.rs` file with `// SPDX-License-Identifier: MPL-2.0` and `// Copyright (C) 2026 Fernando Ramirez`. Never use `unwrap()` or `expect()` in non-test code; pass `missing_debug_implementations` and `clippy::pedantic` (`-D warnings`).

## 2. Bus-Aware 3-Tier Engine Architecture

`TelemetryEngine` (`bus_tier.rs`) coordinates all 8 domain collectors (`cpu`, `mem_zram`, `hwmon`, `gpu_nvml`, `gpu_drm`, `storage_udisks`, `net`, `power`), compact `Copy` `HistoryPoint` rings (`RingBuffer<HistoryPoint>` with zero reallocation after init for 60s and 300s histories in `ring.rs`), and per-tier microsecond `SweepTimings`:

| Tier | Mechanism (`fd_reader.rs`) | Gating (`PollMask`) | Data Sources |
| :--- | :--- | :--- | :--- |
| **Hot** | `PersistentFile` (`OwnedFd` + `rustix::io::pread` offset 0, auto-reopen on `ENODEV`/`EIO`/`ESTALE`/`EBADF`/`ENOENT`/`ENXIO`). Use `read_single_into` for single-record sysfs attributes and `read_into`/`read_all_into` for multi-page procfs `seq_file`s. | `PollMask::panel_closed()` | `/proc/stat`, `/proc/loadavg`, `coretemp` `PackageOnly`, `/proc/meminfo`, `/proc/swaps`, `zram*/mm_stat`, `/proc/diskstats`, `/proc/net/dev` + persistent `operstate`/`carrier`, `BAT*` + throttled `AC/online`, D3-gated NVML (without PCIe RPC), cached DRM Tier-1. |
| **Warm** | Open-on-demand `read_file_into` / `read_sysfs_*` (NEVER hold persistent FDs on slow/removable bus nodes!). | `PollMask::popup_open()` (tab-scoped; `GPU_NVML_PCIE` decoupled from `HWMON_SLOW`; `GPU_DRM_FDINFO` opt-in) | `cpufreq`, `CoretempMode::AllCores`, `/proc/<pid>/{stat,statm}` top-5 CPU/RAM procs, slow `hwmon` (`spd5118`, `nvme`, `iwlwifi*`, `acpi_fan`), `/proc/self/mounts` + `rustix::fs::statvfs`, NVML PCIe counter RPC (`GPU_NVML_PCIE`), live `AC/online`, optional Tier-2 `/proc/<pid>/fdinfo`. |
| **Cold / Push** | Tokio-only `zbus 6` async refresh (`refresh_cold_dbus`) + `TtlCache` (60s SMART) + `watch_power_profile_signals`. | `STORAGE_SMART`, `NETWORK_WIFI`, `POWER_PROFILES` | `org.freedesktop.UDisks2` NVMe/ATA SMART (60s TTL), `org.freedesktop.NetworkManager` active Wi-Fi AP, `com.system76.PowerDaemon` + `org.freedesktop.UPower.PowerProfiles`. |

## 3. Verified Linux & Pop!_OS 26.04 (Bonobo WS) Hardware Quirks

Preserve all of these battle-tested hardware workarounds when modifying collectors:

- **CPU & `coretemp` (`cpu.rs`)**:
  - `/proc/stat` on 24+ core hosts exceeds 4096 B (~6 KiB due to trailing-zero `intr` columns); always read with `PersistentFile::read_all_into` into a reused `Vec<u8>` and parse only the first `intr` counter token.
  - Intel hybrid `coretemp` (e.g. Core Ultra 9 275HX) uses **sparse, non-contiguous** indices (`temp1`, `temp2`, `temp6`, `temp10..46`); sort numerically and NEVER open per-core FDs in `CoretempMode::PackageOnly`. Note `coretemp` caches MSR reads for 1 kernel jiffy (~4 ms at `HZ=250`), so cold MSR IPI reads cost ~90–140 µs vs ~5 µs warm.
  - Parse `/proc/<pid>/stat` `comm` from the first `(` to the **last** `)` to preserve spaces and nested parentheses; guard against PID reuse via `starttime`.
- **Memory, Swap, ZRAM & Zswap (`mem_zram.rs`)**:
  - `/proc/swaps` labels `/dev/zram0` as `partition`; classify `/dev/zram*` paths explicitly as `SwapDeviceKind::Zram`.
  - `/proc/meminfo` emits `KReclaimable` before `SReclaimable` and `WritebackTmp` after `Writeback`; use exact key matching (including `Zswap` / `Zswapped`).
  - `zram*/mm_stat` can have `mem_used_total > orig_data_size` at low utilization (`savings_bytes()` saturates at `0`) and `compr_data_size == 0` (`compression_ratio()` returns `None`).
  - Avoid `/proc/<pid>/smaps_rollup` (~25 ms `mmap_lock` page-table stall); use `/proc/<pid>/statm` × `rustix::param::page_size()`.
- **Hwmon & Fans (`hwmon.rs`)**:
  - `hwmonN` indices renumber across reboots and driver names duplicate (`4× spd5118`, `2× nvme`, `2× acpi_fan`); key sensors stably with `SensorId(chip_name, device_id, kind, channel)`.
  - `spd5118` DIMM sensors can return `ENXIO` on `temp1_max_alarm` while `temp1_input` succeeds; make every auxiliary attribute independently fallible.
  - NVMe `hwmon` nodes emit bogus unconfigured threshold sentinels (`-273150` / `65261850` m°C); discard bounds outside `[-50_000, 200_000]` m°C.
  - `iwlwifi_1` points at `/sys/devices/virtual/thermal/thermal_zone*` rather than `/i2c-`; classify `iwlwifi*` explicitly in `HwmonBusClass::SlowBus`. Ignore empty chips (`AC`) and `power/` PM subdirs.
- **NVIDIA NVML (`gpu_nvml.rs`)**:
  - Always check `/sys/bus/pci/devices/<bdf>/power/runtime_status` BEFORE `Nvml::init()` and before every device query; return `GpuPowerState::SuspendedD3` with **zero** NVML calls when `"suspended"`/`"suspending"`.
  - Filter PCI devices by `vendor == 0x10de` and base class `0x03` (`class >> 16 == 0x03`) to exclude companion HDA audio (`0x040300`, often suspended).
  - Do NOT use `InitFlags::NO_ATTACH` (breaks `device_count()` / `device_by_pci_bus_id()` on driver `595.104.02`); use `Nvml::init()` behind the RTD3 gate.
  - Never call `nvmlDeviceGetPcieThroughput` (blocks ~47.6 ms/poll inside NVML). Gate non-blocking `field_values_for(NVML_FI_DEV_PCIE_COUNT_*)` (~0.8–3.7 ms GSP RPC) behind `PollMask::GPU_NVML_PCIE` (`poll_with_pcie`, decoupled from `HWMON_SLOW`) so `TabId::Gpu` gets live PCIe TX/RX without waking slow `SMBus` `spd5118` sensors and closed-panel Hot Tier stays ~13–20 µs.
  - ADR 0003 idle backoff (`rtd3_sleep_guard`, wired via `TelemetryEngine::set_rtd3_sleep_guard` / `set_gpu_tab_active`): after `3` consecutive `0%` GPU util samples on an awake GPU, throttle NVML RPCs to `IDLE_BACKOFF_INTERVAL` (`15s`), serving the cached active snapshot while still reading sysfs `power/runtime_status` every sweep so `SuspendedD3`/`Transitioning` bypasses NVML immediately; resume normal cadence immediately on util `> 0%`, `TabId::Gpu` active, or `rtd3_sleep_guard == false`.
  - Filter implausible post-wake power spikes (`!finite`, `< 0.0`, `> 1000.0 W`, or `> 115%` of positive `power_limit_watts` via `POWER_LIMIT_HEADROOM_FACTOR`) to `None`, and latch `lib_missing` on `LibloadingError` to avoid repeated `dlopen` retries every 30 s. Note `nvml-wrapper 0.13`'s `device.memory_info()` already calls `nvmlDeviceGetMemoryInfo_v2` internally.
  - Safe Drop / reset: NEVER invoke `nvmlShutdown()` when all detected NVIDIA GPUs are in `SuspendedD3` (check sysfs `runtime_status` / last known D3 state and `std::mem::forget(nvml)` so exit/teardown never wakes a sleeping dGPU).
  - Fall back from `power_management_limit()` (`NotSupported` on RTX 5090 Laptop) to `enforced_power_limit()`, and skip `fan_speed(0)` when `num_fans() == Ok(0)`.
- **DRM Multi-GPU (`gpu_drm.rs`)**:
  - Skip proprietary `nvidia`/`nvidia-drm` cards and connector/renderD symlinks; classify integrated vs discrete GPUs and software/virtual displays (`simpledrm`, `virtio_gpu`, `vmwgfx`, etc.); gate on `device/power/runtime_status` before opening GPU sysfs files; cache static card topology and use `PersistentFile` (`read_single_into`) for live `i915` frequencies.
  - Intel Arrow/Meteor Lake `i915` can report `gt_act_freq_mhz == 0` while `gt/gt0/rps_act_freq_mhz` is active; compute `max(top_act, gt_act_peak)`.
  - Tier-2 `/proc/<pid>/fdinfo` is strictly opt-in (`include_fdinfo`), scans same-UID processes only (`fs::metadata("/proc/self").uid()`), deduplicates multi-FD clients by `(driver, pdev, drm-client-id)`, and checks `drm-engine-capacity-*` BEFORE `drm-engine-*`.
- **Storage & `UDisks2` (`storage_udisks.rs`)**:
  - Trim trailing spaces on `/sys/block/nvme*/device/model`; match exact `,ro,` mount option tokens alongside `StatVfsMountFlags::RDONLY` (avoid false positives on `errors=remount-ro`).
  - Skip `org.freedesktop.UDisks2.Partition` objects when correlating `UDisks2.Block` -> `UDisks2.Drive`; guard Kelvin `0` before subtracting `273.15`; cache SMART 60s via `TtlCache` with explicit `StorageCollector::invalidate_smart_cache()` for manual UI refresh.
- **Network & `NetworkManager` (`net.rs`)**:
  - `/proc/net/dev` invokes Intel `igc_get_stats64` PCIe MMIO (~96–180 µs depending on CPU P-state); keep `operstate`/`carrier` on persistent `read_single_into` FDs and throttle `speed` (`<= 0`, `65535`, `u32::MAX`, `EINVAL` -> `None`) to 5s + link transitions.
  - `/proc/net/wireless` is header-only on modern `iwlwifi`; query `org.freedesktop.NetworkManager` `ActiveAccessPoint` unprivileged. Sum aggregate throughput across `!is_virtual` physical interfaces only to avoid VPN double-counting.
- **Power & Profiles (`power.rs`)**:
  - Reading `/sys/class/power_supply/AC/online` executes synchronous ACPI EC `_PSR` AML (~160 µs); `poll_fast(false)` throttles `AC/online` to 5s while refreshing immediately on any `BAT*` status transition.
  - Laptop batteries like Bonobo WS `BAT0` expose only `charge_*`/`current_now`/`voltage_now` (no `energy_*`/`power_now`); compute `voltage_now * |current|` for instantaneous watts and `charge * voltage` for Wh preferring nominal `voltage_min_design` before `voltage_now` (matching UPower to avoid ~25% Wh drift). Exclude `type == "USB"`, `scope == "Device"`, and `hidpp_battery_*` peripheral entries.
  - `com.system76.PowerDaemon.GetChargeThresholds` has D-Bus signature `yy` and errors on firmware without threshold support (`None`); fall back to and watch `org.freedesktop.UPower.PowerProfiles` (`ActiveProfile` signals alongside `system76-power`).

## 4. Verification

1. Run `just check`, `just test`, and `just lint` (`cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`).
2. Run `cargo test -p pulse-telemetry --all-features` and `cargo clippy -p pulse-telemetry --all-targets --all-features -- -D warnings`.
3. Confirm `cargo tree -p pulse-telemetry --all-features -e normal` has zero `async-io`, `blocking`, `libcosmic`, `iced`, `wgpu`, `sysinfo`, or `regex`.
4. Benchmark live hardware read-only:
   ```bash
   cargo run --release -p pulse-telemetry --all-features --example dump -- --sleep-ms 300 --samples 10
   ```

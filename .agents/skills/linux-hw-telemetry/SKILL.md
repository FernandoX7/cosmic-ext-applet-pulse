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

- **Strictly read-only:** Only read from Linux kernel pseudo-filesystems (`/proc`, `/sys`) or read-only D-Bus properties. Never write to `/sys`, never request root, and never invoke Polkit.
- **Zero subprocesses:** Never call `std::process::Command` or `tokio::process::Command` (no `sensors`, `nvidia-smi`, `lsblk`, `dmidecode`, `ip`, etc.).
- **Zero GUI dependencies:** `crates/pulse-telemetry` (`MPL-2.0`) must never depend on `libcosmic`, `iced`, or Wayland crates.
- **`zbus` tokio-only rule:** Any D-Bus reader must use `zbus = { workspace = true, optional = true }` (which pins `default-features = false, features = ["tokio"]`). Never enable `zbus` default features, or it spawns a duplicate `async-io` + `blocking` thread pool.

## 2. Preferred Kernel Data Sources

| Domain | Read-Only Kernel Interface | Notes |
| :--- | :--- | :--- |
| CPU utilization & freq | `/proc/stat`, `/sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq` | Delta jiffies between ticks; handle offline cores gracefully. |
| Memory & swap | `/proc/meminfo` | Prefer `MemTotal` and `MemAvailable` (KiB). |
| Temperatures & fans | `/sys/class/hwmon/hwmon*/{name,temp*_input,temp*_label,fan*_input}` | Values in millidegrees Celsius (`÷ 1000.0`) or RPM. Fallback to `/sys/class/thermal/thermal_zone*` only when needed. |
| Battery / AC power | `/sys/class/power_supply/*` or read-only UPower D-Bus | Handle missing `power_now` vs `current_now * voltage_now`. |
| Network / Disk I/O | `/proc/net/dev`, `/proc/diskstats` | Compute per-second rates from monotonic elapsed duration. |
| GPU (AMD/Intel) | `/sys/class/drm/card*/device/{gpu_busy_percent,mem_info_vram_*,hwmon}` | Strictly optional; tolerate absent files across vendors. |

## 3. Performance & Testability

- Separate pure parsing functions (`parse_proc_stat_cpu`, `parse_proc_meminfo`, `parse_millidegrees_celsius`) from filesystem I/O so unit tests run deterministically without real hardware.
- Avoid per-tick heap churn where practical (reuse buffers, avoid unnecessary directory rescans when topology is static).
- Treat unreadable or vanishing sysfs files (hotplug, suspended devices, permissions) as graceful `None` / skipped sensors rather than panics.
- Never `unwrap()` on untrusted kernel text; return structured `TelemetryError` or `Option`.

## 4. Verification

1. Run `cargo test -p pulse-telemetry` and `cargo test -p pulse-telemetry --all-features`.
2. Confirm `cargo tree -p pulse-telemetry --all-features` has zero `async-io` / `blocking` crates from `zbus` and zero GUI crates.
3. Run `just lint` to verify `clippy` pedantic cleanliness and `cargo deny check`.

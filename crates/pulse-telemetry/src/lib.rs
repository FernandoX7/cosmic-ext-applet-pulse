// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Headless, strictly read-only Linux hardware telemetry library for Pulse.
//!
//! All data is collected directly from Linux pseudo-filesystems (`/proc`, `/sys`),
//! dynamic `libnvidia-ml.so.1` (gated on PCI D3cold runtime PM), and optional
//! Tokio-only `zbus` D-Bus endpoints without spawning subprocesses, requesting
//! elevated privileges, or mutating system state.

use std::fs;
use std::path::Path;

pub mod bus_tier;
pub mod cpu;
pub mod fd_reader;
pub mod gpu_drm;
pub mod gpu_nvml;
pub mod hwmon;
pub mod mem_zram;
pub mod net;
pub mod power;
pub mod ring;
pub mod snapshot;
pub mod storage_udisks;

pub use bus_tier::{BusTier, CoretempMode, DEFAULT_SMART_TTL, PollMask, TelemetryEngine, TtlCache};
#[cfg(feature = "dbus")]
pub use bus_tier::{ColdPushEvent, watch_power_profile_signals};
pub use cpu::CpuCollector;
pub use fd_reader::{DEFAULT_STACK_BUF_SIZE, PersistentFile};
pub use gpu_drm::DrmGpuCollector;
pub use gpu_nvml::NvmlGpuCollector;
pub use hwmon::HwmonCollector;
pub use mem_zram::MemZramCollector;
pub use net::NetCollector;
pub use power::PowerCollector;
pub use ring::{HISTORY_60S_CAPACITY, HISTORY_300S_CAPACITY, RingBuffer, RingIter};
pub use snapshot::{
    BatterySnapshot, BatteryStatus, CoreSnapshot, CoreTempReading, CoretempSnapshot, CpuBreakdown,
    CpuSnapshot, DiskIoSnapshot, DiskKind, DrmEngineUsage, DrmGpuSnapshot, DrmGtFreq, FanReading,
    GpuPowerState, GpuVendor, GraphicsMode, HistoryPoint, HwmonBusClass, HwmonChip, HwmonSensor,
    HwmonSnapshot, InterfaceKind, LinkState, LoadAverage, MemorySnapshot, MountSnapshot,
    NetworkInterfaceSnapshot, NetworkSnapshot, NvidiaGpuSnapshot, PowerProfile, PowerSnapshot,
    ProcessCpuUsage, ProcessMemoryUsage, SensorId, SensorKind, SmartHealthSnapshot, SmartProtocol,
    StorageSnapshot, SwapDeviceKind, SwapDeviceSnapshot, SweepTimings, SystemSnapshot, WifiInfo,
    ZramSnapshot,
};
pub use storage_udisks::StorageCollector;

/// Optional strictly read-only D-Bus connectivity backed by Tokio-only `zbus`.
#[cfg(feature = "dbus")]
pub mod dbus {
    /// Connects to the local D-Bus system bus for read-only telemetry queries.
    pub async fn system_bus() -> Result<zbus::Connection, zbus::Error> {
        zbus::Connection::system().await
    }
}

/// Errors returned while reading Linux kernel or D-Bus telemetry interfaces.
#[derive(Debug, thiserror::Error)]
pub enum TelemetryError {
    /// Failed to read a `/proc` or `/sys` file.
    #[error("failed to read telemetry path {path}: {source}")]
    Io {
        /// Path that failed to read.
        path: String,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// Unexpected file content format.
    #[error("failed to parse telemetry data from {path}: {reason}")]
    Parse {
        /// Path whose content failed to parse.
        path: String,
        /// Human-readable parse error reason.
        reason: &'static str,
    },
    /// Optional telemetry backend or hardware interface is unavailable on this host.
    #[error("telemetry source unavailable: {0}")]
    Unavailable(&'static str),
    /// Read-only D-Bus query or signal subscription failed.
    #[cfg(feature = "dbus")]
    #[error("D-Bus telemetry query failed: {0}")]
    Dbus(#[from] zbus::Error),
}

// ============================================================================
// Backwards-Compatible v0.1 Façade (used by `cosmic-ext-applet-pulse`)
// ============================================================================

/// Aggregate CPU jiffies parsed from the first `cpu ` line of `/proc/stat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTimes {
    /// Idle jiffies (`idle + iowait`).
    pub idle: u64,
    /// Total jiffies across all reported CPU states.
    pub total: u64,
}

impl CpuTimes {
    /// Computes CPU utilization percentage in `[0.0, 100.0]` between two samples.
    pub fn usage_percent(previous: Self, current: Self) -> Option<f32> {
        let total_delta = current.total.checked_sub(previous.total)?;
        if total_delta == 0 {
            return None;
        }
        let idle_delta = current.idle.saturating_sub(previous.idle);
        let active_delta = total_delta.saturating_sub(idle_delta);
        #[allow(clippy::cast_precision_loss)]
        let pct = (active_delta as f64 / total_delta as f64) * 100.0;
        #[allow(clippy::cast_possible_truncation)]
        Some((pct as f32).clamp(0.0, 100.0))
    }
}

/// Memory usage snapshot parsed from `/proc/meminfo` (in KiB).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryStats {
    /// Total usable RAM (`MemTotal`) in KiB.
    pub total_kib: u64,
    /// Available RAM (`MemAvailable`) in KiB.
    pub available_kib: u64,
}

impl MemoryStats {
    /// Derived used RAM in KiB (`total_kib - available_kib`).
    pub fn used_kib(&self) -> u64 {
        self.total_kib.saturating_sub(self.available_kib)
    }

    /// Derived memory utilization percentage in `[0.0, 100.0]`.
    pub fn usage_percent(&self) -> f32 {
        if self.total_kib == 0 {
            return 0.0;
        }
        #[allow(clippy::cast_precision_loss)]
        let pct = (self.used_kib() as f64 / self.total_kib as f64) * 100.0;
        #[allow(clippy::cast_possible_truncation)]
        (pct as f32).clamp(0.0, 100.0)
    }

    /// Used memory formatted in GiB (binary `1024^2` KiB).
    pub fn used_gib(&self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        {
            self.used_kib() as f64 / (1024.0 * 1024.0)
        }
    }

    /// Total memory formatted in GiB (binary `1024^2` KiB).
    pub fn total_gib(&self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        {
            self.total_kib as f64 / (1024.0 * 1024.0)
        }
    }
}

/// Single read-only temperature sensor sample from Linux `hwmon`.
#[derive(Debug, Clone, PartialEq)]
pub struct TemperatureReading {
    /// Human-readable sensor label (e.g. `"k10temp: Tctl"`).
    pub label: String,
    /// Temperature in degrees Celsius.
    pub celsius: f32,
}

/// Combined read-only hardware telemetry snapshot (backwards-compatible façade).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TelemetrySnapshot {
    /// Aggregate CPU utilization percentage (requires at least two samples).
    pub cpu_percent: Option<f32>,
    /// Memory utilization snapshot from `/proc/meminfo`.
    pub memory: Option<MemoryStats>,
    /// Temperature readings collected from `/sys/class/hwmon`.
    pub temperatures: Vec<TemperatureReading>,
}

/// Stateful, strictly read-only telemetry collector (backwards-compatible façade).
#[derive(Debug, Default)]
pub struct TelemetryCollector {
    last_cpu: Option<CpuTimes>,
}

impl TelemetryCollector {
    /// Creates a new collector with no prior CPU baseline.
    pub fn new() -> Self {
        Self::default()
    }

    /// Samples current CPU, memory, and hwmon temperature telemetry.
    pub fn sample(&mut self) -> TelemetrySnapshot {
        let cpu_percent = read_cpu_times().ok().and_then(|current| {
            let pct = self
                .last_cpu
                .and_then(|prev| CpuTimes::usage_percent(prev, current));
            self.last_cpu = Some(current);
            pct
        });

        let memory = read_memory_stats().ok();
        let temperatures = read_hwmon_temperatures(Path::new("/sys/class/hwmon"));

        TelemetrySnapshot {
            cpu_percent,
            memory,
            temperatures,
        }
    }
}

/// Reads aggregate CPU jiffies from `/proc/stat`.
pub fn read_cpu_times() -> Result<CpuTimes, TelemetryError> {
    const PATH: &str = "/proc/stat";
    let content = fs::read_to_string(PATH).map_err(|source| TelemetryError::Io {
        path: PATH.to_owned(),
        source,
    })?;
    parse_proc_stat_cpu(&content).ok_or_else(|| TelemetryError::Parse {
        path: PATH.to_owned(),
        reason: "missing or malformed aggregate `cpu` line",
    })
}

/// Parses the aggregate `cpu ` line from `/proc/stat` contents.
pub fn parse_proc_stat_cpu(content: &str) -> Option<CpuTimes> {
    let cpu_line = content.lines().find(|line| line.starts_with("cpu "))?;
    let mut fields = cpu_line.split_whitespace().skip(1).map(str::parse::<u64>);

    let user = fields.next()?.ok()?;
    let nice = fields.next()?.ok()?;
    let system = fields.next()?.ok()?;
    let idle = fields.next()?.ok()?;
    let iowait = fields.next().and_then(Result::ok).unwrap_or(0);

    let mut total = user
        .saturating_add(nice)
        .saturating_add(system)
        .saturating_add(idle)
        .saturating_add(iowait);

    for rest in fields.flatten() {
        total = total.saturating_add(rest);
    }

    Some(CpuTimes {
        idle: idle.saturating_add(iowait),
        total,
    })
}

/// Reads memory statistics from `/proc/meminfo`.
pub fn read_memory_stats() -> Result<MemoryStats, TelemetryError> {
    const PATH: &str = "/proc/meminfo";
    let content = fs::read_to_string(PATH).map_err(|source| TelemetryError::Io {
        path: PATH.to_owned(),
        source,
    })?;
    parse_proc_meminfo(&content).ok_or_else(|| TelemetryError::Parse {
        path: PATH.to_owned(),
        reason: "missing MemTotal or MemAvailable",
    })
}

/// Parses `MemTotal` and `MemAvailable` (in KiB) from `/proc/meminfo` contents.
pub fn parse_proc_meminfo(content: &str) -> Option<MemoryStats> {
    let mut total_kib = None;
    let mut available_kib = None;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kib = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available_kib = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        }
        if total_kib.is_some() && available_kib.is_some() {
            break;
        }
    }

    Some(MemoryStats {
        total_kib: total_kib?,
        available_kib: available_kib?,
    })
}

/// Parses Linux sysfs millidegrees Celsius text (e.g. `"45250\n"`) into Celsius.
pub fn parse_millidegrees_celsius(raw: &str) -> Option<f32> {
    let milli: i64 = raw.trim().parse().ok()?;
    #[allow(clippy::cast_precision_loss)]
    Some(milli as f32 / 1_000.0)
}

/// Collects read-only temperature readings from a Linux `hwmon` root directory.
pub fn read_hwmon_temperatures(hwmon_root: &Path) -> Vec<TemperatureReading> {
    let Ok(entries) = fs::read_dir(hwmon_root) else {
        return Vec::new();
    };

    let mut readings = Vec::new();

    for entry in entries.flatten() {
        let dir = entry.path();
        let chip_name = fs::read_to_string(dir.join("name")).ok().map_or_else(
            || entry.file_name().to_string_lossy().into_owned(),
            |s| s.trim().to_owned(),
        );

        let Ok(files) = fs::read_dir(&dir) else {
            continue;
        };

        for file in files.flatten() {
            let fname = file.file_name();
            let fname_str = fname.to_string_lossy();
            let Some(prefix) = fname_str.strip_suffix("_input") else {
                continue;
            };
            if !prefix.starts_with("temp") {
                continue;
            }

            let Ok(raw_val) = fs::read_to_string(file.path()) else {
                continue;
            };
            let Some(celsius) = parse_millidegrees_celsius(&raw_val) else {
                continue;
            };

            let sensor_label = fs::read_to_string(dir.join(format!("{prefix}_label")))
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());

            let label = match sensor_label {
                Some(sub) => format!("{chip_name}: {sub}"),
                None => format!("{chip_name}: {prefix}"),
            };

            readings.push(TemperatureReading { label, celsius });
        }
    }

    readings.sort_by(|a, b| a.label.cmp(&b.label));
    readings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_proc_stat_and_computes_usage() {
        let s1 = "cpu  100 0 50 850 0 0 0 0 0 0\ncpu0 50 0 25 425\n";
        let s2 = "cpu  150 0 75 875 0 0 0 0 0 0\ncpu0 75 0 35 440\n";

        let t1 = parse_proc_stat_cpu(s1).expect("sample 1 should parse");
        let t2 = parse_proc_stat_cpu(s2).expect("sample 2 should parse");

        assert_eq!(
            t1,
            CpuTimes {
                idle: 850,
                total: 1000
            }
        );
        assert_eq!(
            t2,
            CpuTimes {
                idle: 875,
                total: 1100
            }
        );

        let pct = CpuTimes::usage_percent(t1, t2).expect("usage should compute");
        assert!((pct - 75.0).abs() < 0.01, "expected ~75%, got {pct}");
    }

    #[test]
    fn parses_proc_meminfo_correctly() {
        let sample = "\
MemTotal:       16777216 kB
MemFree:         2000000 kB
MemAvailable:    8388608 kB
";
        let stats = parse_proc_meminfo(sample).expect("meminfo should parse");
        assert_eq!(stats.total_kib, 16_777_216);
        assert_eq!(stats.available_kib, 8_388_608);
        assert_eq!(stats.used_kib(), 8_388_608);
        assert!((stats.usage_percent() - 50.0).abs() < 0.01);
        assert!((stats.total_gib() - 16.0).abs() < 0.01);
    }

    #[test]
    fn parses_millidegrees() {
        let c = parse_millidegrees_celsius("48750\n").expect("valid millidegrees");
        assert!((c - 48.75).abs() < 0.001);
        assert!(parse_millidegrees_celsius("invalid").is_none());
    }
}

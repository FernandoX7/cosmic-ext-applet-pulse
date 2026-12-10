// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Public hardware telemetry data model across all 8 monitored Linux domains.
//!
//! Every type in this module is pure data (`Debug`, `Clone`, `PartialEq`) with zero
//! GUI dependencies and zero feature-gated struct layouts, so downstream consumers
//! and all 8 collectors share one stable, versioned schema.

use std::fmt;

/// Complete read-only hardware telemetry snapshot across all 8 domains plus sweep timings.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemSnapshot {
    /// Monotonic timestamp in microseconds elapsed since engine initialization.
    pub timestamp_us: u64,
    /// Domain 1: CPU utilization, per-core stats, load average, cpufreq, coretemp, top-5 procs.
    pub cpu: CpuSnapshot,
    /// Domain 2: RAM, swap devices, ZRAM compression stats, and top-5 RAM processes.
    pub memory: MemorySnapshot,
    /// Domain 3: Linux `hwmon` chip/sensor tree with stable cross-reboot [`SensorId`]s and fans.
    pub hwmon: HwmonSnapshot,
    /// Domain 4: NVIDIA GPU(s) collected via NVML with D3 runtime PM gating.
    pub nvidia_gpus: Vec<NvidiaGpuSnapshot>,
    /// Domain 5: DRM multi-GPU (Intel, AMD, etc.) collected via sysfs and optional fdinfo.
    pub drm_gpus: Vec<DrmGpuSnapshot>,
    /// Domain 6: Block device I/O rates, mounted filesystems, and `UDisks2` SMART health.
    pub storage: StorageSnapshot,
    /// Domain 7: Network interfaces, rates/totals, Wi-Fi metadata, and virtual/VPN classification.
    pub network: NetworkSnapshot,
    /// Domain 8: Battery/AC power supplies and `system76-power` / `UPower` profiles.
    pub power: PowerSnapshot,
    /// Microsecond wall-clock timings for the most recent telemetry sweep.
    pub timings: SweepTimings,
}

// ============================================================================
// Domain 1: CPU
// ============================================================================

/// Aggregate and per-core CPU telemetry snapshot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CpuSnapshot {
    /// Aggregate CPU utilization percentage in `[0.0, 100.0]` (available after 2nd sample).
    pub usage_percent: Option<f32>,
    /// Breakdown of aggregate CPU utilization into user/system/iowait/irq/steal percentages.
    pub breakdown: Option<CpuBreakdown>,
    /// Per-logical-CPU utilization and frequency metrics.
    pub cores: Vec<CoreSnapshot>,
    /// Mean current frequency across online cores with readable `scaling_cur_freq`, in MHz.
    pub avg_freq_mhz: Option<f32>,
    /// Maximum current frequency across online cores, in MHz.
    pub max_freq_mhz: Option<f32>,
    /// Active cpufreq scaling governor (e.g. `"powersave"`, `"performance"`).
    pub governor: Option<String>,
    /// Active cpufreq scaling driver (e.g. `"intel_pstate"`, `"amd-pstate-epp"`).
    pub scaling_driver: Option<String>,
    /// Active energy performance preference (e.g. `"balance_performance"`).
    pub energy_performance_preference: Option<String>,
    /// Kernel load averages from `/proc/loadavg`.
    pub load_avg: Option<LoadAverage>,
    /// CPU package and optional per-core temperatures from `coretemp` / `k10temp`.
    pub coretemp: CoretempSnapshot,
    /// Context switches per second computed from `/proc/stat` `ctxt` deltas.
    pub context_switches_per_sec: Option<f64>,
    /// Interrupts per second computed from `/proc/stat` `intr` deltas.
    pub interrupts_per_sec: Option<f64>,
    /// Currently runnable tasks reported by `/proc/stat` `procs_running`.
    pub procs_running: Option<u32>,
    /// Tasks currently blocked on I/O reported by `/proc/stat` `procs_blocked`.
    pub procs_blocked: Option<u32>,
    /// Top processes sorted descending by CPU usage (typically capped at 5).
    pub top_processes: Vec<ProcessCpuUsage>,
}

/// Percentage breakdown of aggregate CPU time over the last sampling interval.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CpuBreakdown {
    /// User-space (including `nice`) CPU percentage `[0.0, 100.0]`.
    pub user_percent: f32,
    /// Kernel-space (`system`) CPU percentage `[0.0, 100.0]`.
    pub system_percent: f32,
    /// Waiting for I/O (`iowait`) percentage `[0.0, 100.0]`.
    pub iowait_percent: f32,
    /// Hardware + software IRQ percentage `[0.0, 100.0]`.
    pub irq_percent: f32,
    /// Hypervisor steal time percentage `[0.0, 100.0]`.
    pub steal_percent: f32,
}

/// Per-logical-core CPU telemetry.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CoreSnapshot {
    /// Logical CPU index (`0` for `cpu0`, `23` for `cpu23`, etc.).
    pub core_id: u32,
    /// Core utilization percentage in `[0.0, 100.0]` (available after 2nd sample).
    pub usage_percent: Option<f32>,
    /// Current operating frequency in kHz from `cpufreq/scaling_cur_freq`.
    pub freq_khz: Option<u64>,
    /// Minimum scaling frequency in kHz from `cpufreq/scaling_min_freq`.
    pub min_freq_khz: Option<u64>,
    /// Maximum scaling frequency in kHz from `cpufreq/scaling_max_freq`.
    pub max_freq_khz: Option<u64>,
    /// Whether this logical core is currently online.
    pub online: bool,
}

impl CoreSnapshot {
    /// Current core frequency in MHz, if available.
    pub fn freq_mhz(&self) -> Option<f32> {
        #[allow(clippy::cast_precision_loss)]
        self.freq_khz.map(|khz| khz as f32 / 1_000.0)
    }
}

/// System load averages and scheduler entity counts parsed from `/proc/loadavg`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LoadAverage {
    /// 1-minute exponentially weighted load average.
    pub one: f32,
    /// 5-minute exponentially weighted load average.
    pub five: f32,
    /// 15-minute exponentially weighted load average.
    pub fifteen: f32,
    /// Currently runnable kernel scheduling entities.
    pub runnable_entities: u32,
    /// Total existing kernel scheduling entities.
    pub total_entities: u32,
}

/// CPU thermal telemetry from `coretemp` (Intel) or `k10temp` / `zenpower` (AMD).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CoretempSnapshot {
    /// Package / Tctl / Tdie temperature in degrees Celsius (Hot-Tier persistent FD).
    pub package_celsius: Option<f32>,
    /// Package thermal throttle threshold (`temp1_max`) in degrees Celsius.
    pub package_max_celsius: Option<f32>,
    /// Package critical threshold (`temp1_crit`) in degrees Celsius.
    pub package_crit_celsius: Option<f32>,
    /// Per-core temperatures populated in [`crate::CoretempMode::AllCores`] mode.
    /// Note that Intel hybrid CPUs use sparse `temp<N>` indices (e.g. `temp2`, `temp6`, `temp46`).
    pub core_temps: Vec<CoreTempReading>,
}

/// Single per-core temperature channel from `coretemp`.
#[derive(Debug, Clone, PartialEq)]
pub struct CoreTempReading {
    /// Kernel hwmon channel index (`N` in `temp<N>_input`).
    pub index: u32,
    /// Human-readable label (e.g. `"Core 0"`, `"Core 4"`, `"Core 44"`).
    pub label: String,
    /// Temperature in degrees Celsius.
    pub celsius: f32,
    /// Optional high/max threshold in degrees Celsius.
    pub max_celsius: Option<f32>,
    /// Optional critical threshold in degrees Celsius.
    pub crit_celsius: Option<f32>,
}

/// Process CPU usage entry for top-N CPU consumer lists.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessCpuUsage {
    /// Linux PID.
    pub pid: u32,
    /// Process `comm` name parsed safely from `/proc/<pid>/stat` (preserving spaces/parens).
    pub name: String,
    /// CPU usage as percentage of total host CPU capacity in `[0.0, 100.0]`.
    pub cpu_percent: f32,
    /// Cumulative user + system jiffies observed for this process.
    pub total_jiffies: u64,
    /// Thread count from `/proc/<pid>/stat`.
    pub threads: u32,
    /// Kernel process state character (`'R'`, `'S'`, `'D'`, `'Z'`, etc.).
    pub state: char,
}

// ============================================================================
// Domain 2: Memory, Swap & ZRAM
// ============================================================================

/// System RAM, swap devices, ZRAM compression, and top-5 RAM process telemetry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemorySnapshot {
    /// Total usable physical RAM (`MemTotal`) in KiB.
    pub total_kib: u64,
    /// Unallocated RAM (`MemFree`) in KiB.
    pub free_kib: u64,
    /// Kernel estimate of RAM available for new allocations (`MemAvailable`) in KiB.
    pub available_kib: u64,
    /// Derived used RAM (`total_kib.saturating_sub(available_kib)`) in KiB.
    pub used_kib: u64,
    /// Kernel block buffer memory (`Buffers`) in KiB.
    pub buffers_kib: u64,
    /// Page cache memory (`Cached`) in KiB.
    pub cached_kib: u64,
    /// Reclaimable kernel slab memory (`SReclaimable` / `KReclaimable`) in KiB.
    pub slab_reclaimable_kib: u64,
    /// Total kernel slab memory (`Slab`) in KiB.
    pub slab_kib: u64,
    /// Shared memory (`Shmem`) in KiB.
    pub shmem_kib: u64,
    /// Active memory (`Active`) in KiB.
    pub active_kib: u64,
    /// Inactive memory (`Inactive`) in KiB.
    pub inactive_kib: u64,
    /// Dirty pages awaiting writeback (`Dirty`) in KiB.
    pub dirty_kib: u64,
    /// Pages actively being written back (`Writeback`) in KiB.
    pub writeback_kib: u64,
    /// Derived RAM utilization percentage in `[0.0, 100.0]`.
    pub usage_percent: f32,
    /// Total configured swap (`SwapTotal`) in KiB.
    pub swap_total_kib: u64,
    /// Free swap (`SwapFree`) in KiB.
    pub swap_free_kib: u64,
    /// Used swap (`swap_total_kib.saturating_sub(swap_free_kib)`) in KiB.
    pub swap_used_kib: u64,
    /// Swap cache (`SwapCached`) in KiB.
    pub swap_cached_kib: u64,
    /// Compressed memory pool currently held by Linux `zswap` (`Zswap`), in KiB.
    pub zswap_kib: u64,
    /// Uncompressed swap pages currently stored inside Linux `zswap` (`Zswapped`), in KiB.
    pub zswapped_kib: u64,
    /// Derived swap utilization percentage in `[0.0, 100.0]`.
    pub swap_usage_percent: f32,
    /// Per-device swap usage parsed from `/proc/swaps`.
    pub swap_devices: Vec<SwapDeviceSnapshot>,
    /// Active ZRAM compressed RAM block devices from `/sys/block/zram*`.
    pub zram_devices: Vec<ZramSnapshot>,
    /// Top processes sorted descending by resident set size (typically capped at 5).
    pub top_processes: Vec<ProcessMemoryUsage>,
}

impl MemorySnapshot {
    /// Used RAM in GiB (`1024^2` KiB).
    pub fn used_gib(&self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        {
            self.used_kib as f64 / (1024.0 * 1024.0)
        }
    }

    /// Total RAM in GiB (`1024^2` KiB).
    pub fn total_gib(&self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        {
            self.total_kib as f64 / (1024.0 * 1024.0)
        }
    }
}

/// Classification of an active swap device from `/proc/swaps`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SwapDeviceKind {
    /// Block partition swap (e.g. `/dev/nvme0n1p4`).
    Partition,
    /// Regular swap file (e.g. `/swapfile`).
    File,
    /// Compressed in-RAM ZRAM swap device (e.g. `/dev/zram0`).
    Zram,
    /// Unrecognized swap type.
    #[default]
    Other,
}

/// Single active swap device entry parsed from `/proc/swaps`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SwapDeviceSnapshot {
    /// Device or file path (e.g. `"/swapfile"`, `"/dev/zram0"`).
    pub path: String,
    /// Device classification.
    pub kind: SwapDeviceKind,
    /// Total swap size in KiB.
    pub size_kib: u64,
    /// Currently used swap in KiB.
    pub used_kib: u64,
    /// Swap priority (`-2`..=`32767`; higher is preferred first).
    pub priority: i32,
}

/// ZRAM block device compression and memory statistics from `/sys/block/zram*`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZramSnapshot {
    /// Block device name (e.g. `"zram0"`).
    pub name: String,
    /// Configured virtual disk capacity in bytes (`/sys/block/zram*/disksize`).
    pub disksize_bytes: u64,
    /// Active compression algorithm extracted from `comp_algorithm` (e.g. `"zstd"`).
    pub algorithm: Option<String>,
    /// Uncompressed size of data stored in this ZRAM device (`mm_stat` field 0), in bytes.
    pub orig_data_size_bytes: u64,
    /// Compressed size of data stored in this ZRAM device (`mm_stat` field 1), in bytes.
    pub compr_data_size_bytes: u64,
    /// Total RAM consumed by ZRAM allocator including metadata (`mm_stat` field 2), in bytes.
    pub mem_used_total_bytes: u64,
    /// Configured RAM limit (`mm_stat` field 3; `0` means unlimited), in bytes.
    pub mem_limit_bytes: u64,
    /// Peak RAM consumed by this ZRAM device (`mm_stat` field 4), in bytes.
    pub mem_used_max_bytes: u64,
    /// Count of same-element filled pages (`mm_stat` field 5).
    pub same_pages: u64,
    /// Count of pages freed via compaction (`mm_stat` field 6).
    pub pages_compacted: u64,
    /// Count of incompressible huge pages (`mm_stat` field 7, kernel >= 4.18).
    pub huge_pages: Option<u64>,
    /// Count of huge pages allocated since boot (`mm_stat` field 8, kernel >= 5.15).
    pub huge_pages_since: Option<u64>,
}

impl ZramSnapshot {
    /// Effective compression ratio (`orig_data_size_bytes / compr_data_size_bytes`).
    /// Returns `None` when `compr_data_size_bytes == 0`.
    pub fn compression_ratio(&self) -> Option<f32> {
        if self.compr_data_size_bytes == 0 {
            return None;
        }
        #[allow(clippy::cast_precision_loss)]
        let ratio = self.orig_data_size_bytes as f64 / self.compr_data_size_bytes as f64;
        #[allow(clippy::cast_possible_truncation)]
        Some(ratio as f32)
    }

    /// Net RAM saved by ZRAM (`orig_data_size_bytes.saturating_sub(mem_used_total_bytes)`).
    pub fn savings_bytes(&self) -> u64 {
        self.orig_data_size_bytes
            .saturating_sub(self.mem_used_total_bytes)
    }
}

/// Process resident memory usage entry for top-N RAM consumer lists.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessMemoryUsage {
    /// Linux PID.
    pub pid: u32,
    /// Process `comm` name.
    pub name: String,
    /// Resident Set Size (`RSS`) in KiB.
    pub rss_kib: u64,
    /// Proportional Set Size (`PSS`) in KiB, when readable.
    pub pss_kib: Option<u64>,
    /// Shared resident pages in KiB from `/proc/<pid>/statm`.
    pub shared_kib: u64,
    /// Share of total host physical RAM in `[0.0, 100.0]`.
    pub memory_percent: f32,
}

// ============================================================================
// Domain 3: Hwmon Chip / Sensor Tree & Fans
// ============================================================================

/// Kind of Linux `hwmon` sensor channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SensorKind {
    /// Temperature (`temp*_input`, converted from millidegrees to °C).
    Temperature,
    /// Fan tachometer (`fan*_input`, in RPM).
    Fan,
    /// Voltage (`in*_input`, converted from millivolts to V).
    Voltage,
    /// Current (`curr*_input`, converted from milliamps to A).
    Current,
    /// Power (`power*_input` or `power*_average`, converted from microwatts to W).
    Power,
    /// PWM duty cycle (`pwm*`, normalized from `0..=255` to `[0.0, 100.0]` %).
    Pwm,
}

impl SensorKind {
    /// Short sysfs prefix corresponding to this sensor kind.
    pub const fn sysfs_prefix(self) -> &'static str {
        match self {
            Self::Temperature => "temp",
            Self::Fan => "fan",
            Self::Voltage => "in",
            Self::Current => "curr",
            Self::Power => "power",
            Self::Pwm => "pwm",
        }
    }
}

/// Stable cross-reboot identifier for an `hwmon` sensor channel.
///
/// Linux `hwmonN` indices are assigned dynamically at boot and can reorder after
/// module reloads or hotplug events. `SensorId` pairs the driver `chip_name` with
/// the canonical backing `device_id` (e.g. `"10-0050"`, `"nvme0"`, `"INTC1063:00"`,
/// `"coretemp.0"`), the [`SensorKind`], and the kernel channel index.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SensorId {
    /// Driver chip name from `hwmon*/name` (e.g. `"spd5118"`, `"nvme"`, `"acpi_fan"`).
    pub chip_name: String,
    /// Stable backing device identifier derived from `hwmon*/device` symlink target.
    pub device_id: String,
    /// Sensor measurement kind.
    pub kind: SensorKind,
    /// Kernel channel number (e.g. `1` for `temp1_input`, `46` for `temp46_input`).
    pub channel: u32,
}

impl SensorId {
    /// Returns a deterministic slash-delimited string key suitable for config persistence
    /// (e.g. `"spd5118/10-0050/temp1"` or `"acpi_fan/INTC1063:00/fan1"`).
    pub fn canonical_key(&self) -> String {
        format!(
            "{}/{}/{}{}",
            self.chip_name,
            self.device_id,
            self.kind.sysfs_prefix(),
            self.channel
        )
    }
}

impl fmt::Display for SensorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}/{}/{}{}",
            self.chip_name,
            self.device_id,
            self.kind.sysfs_prefix(),
            self.channel
        )
    }
}

/// Bus-latency classification for an `hwmon` chip so Hot-Tier sweeps never touch slow buses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum HwmonBusClass {
    /// Fast CPU/platform MSR or ACPI thermal zone (e.g. `coretemp`, `k10temp`, `zenpower`).
    FastPlatform,
    /// Slow or removable bus (I2C/SMBus `spd5118`, `NVMe` admin queue, Wi-Fi `iwlwifi*`, EC `acpi_fan`).
    SlowBus,
    /// Power supply class bridge (`BAT*`, `AC`, `ucsi_*`).
    PowerSupply,
    /// GPU embedded hwmon (`amdgpu`, `nouveau`, `i915`, `xe`).
    Gpu,
    /// Any other hwmon driver.
    #[default]
    Other,
}

/// Single `hwmon` sensor reading in engineering units (°C, RPM, V, A, W, or %).
#[derive(Debug, Clone, PartialEq)]
pub struct HwmonSensor {
    /// Stable cross-reboot sensor identifier.
    pub id: SensorId,
    /// Human-readable sensor label (`*_label` or sensible fallback).
    pub label: String,
    /// Current sensor reading in native engineering units.
    pub value: f32,
    /// Optional minimum threshold (`*_min`).
    pub min: Option<f32>,
    /// Optional maximum / high threshold (`*_max`, excluding bogus unconfigured sentinel values).
    pub max: Option<f32>,
    /// Optional critical threshold (`*_crit`).
    pub crit: Option<f32>,
    /// Whether the kernel reported a sensor fault (`*_fault == 1`).
    pub fault: bool,
}

/// Single `hwmon` device chip grouping all of its sensor channels.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HwmonChip {
    /// Current sysfs directory name (e.g. `"hwmon13"` — volatile across reboots).
    pub hwmon_dir: String,
    /// Driver chip name from `name` (e.g. `"coretemp"`, `"spd5118"`, `"nvme"`, `"acpi_fan"`).
    pub chip_name: String,
    /// Stable backing device identifier (e.g. `"coretemp.0"`, `"10-0050"`, `"nvme0"`, `"INTC1063:00"`).
    pub device_id: String,
    /// Resolved canonical sysfs device path, if available.
    pub device_path: Option<String>,
    /// Bus-latency class used by the 3-tier orchestrator.
    pub bus_class: HwmonBusClass,
    /// All discovered sensors belonging to this chip.
    pub sensors: Vec<HwmonSensor>,
}

/// Dedicated fan tachometer reading (captures multi-fan systems such as dual `acpi_fan`).
#[derive(Debug, Clone, PartialEq)]
pub struct FanReading {
    /// Stable cross-reboot identifier of the fan channel.
    pub id: SensorId,
    /// Owning chip name (e.g. `"acpi_fan"`).
    pub chip_name: String,
    /// Stable backing device identifier (e.g. `"INTC1063:00"`, `"INTC1063:01"`).
    pub device_id: String,
    /// Display label for the fan.
    pub label: String,
    /// Measured fan speed in revolutions per minute (RPM).
    pub rpm: u32,
    /// Optional minimum RPM threshold.
    pub min_rpm: Option<u32>,
    /// Optional maximum RPM threshold.
    pub max_rpm: Option<u32>,
    /// Optional target RPM requested by the controller (`fan*_target`).
    pub target_rpm: Option<u32>,
    /// Optional paired PWM duty cycle percentage `[0.0, 100.0]`.
    pub pwm_percent: Option<f32>,
    /// Whether the kernel reported a tachometer fault (`fan*_fault == 1`).
    pub fault: bool,
}

/// Complete `hwmon` sensor tree snapshot plus flattened fan summary.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HwmonSnapshot {
    /// Discovered `hwmon` chips with their sensor trees.
    pub chips: Vec<HwmonChip>,
    /// Flattened list of all detected fan RPM sensors across all chips.
    pub fans: Vec<FanReading>,
}

impl HwmonSnapshot {
    /// Iterates over every temperature sensor across all chips.
    pub fn all_temperatures(&self) -> impl Iterator<Item = (&HwmonChip, &HwmonSensor)> {
        self.chips.iter().flat_map(|chip| {
            chip.sensors
                .iter()
                .filter(|s| s.id.kind == SensorKind::Temperature)
                .map(move |s| (chip, s))
        })
    }
}

// ============================================================================
// Domain 4 & 5: GPUs (NVML & DRM Multi-GPU)
// ============================================================================

/// PCI runtime power management state of a GPU.
///
/// Checking `/sys/bus/pci/devices/<bdf>/power/runtime_status` before querying NVML
/// or DRM sysfs guarantees Pulse never wakes a runtime-suspended discrete GPU out of D3cold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum GpuPowerState {
    /// GPU is in D0 (`"active"`) and safe to query.
    Active,
    /// GPU is runtime-suspended in D3hot/D3cold (`"suspended"`); queries are skipped.
    SuspendedD3,
    /// GPU is mid-transition (`"suspending"` or `"resuming"`).
    Transitioning,
    /// Runtime PM status unavailable or unsupported.
    #[default]
    Unknown,
}

impl GpuPowerState {
    /// Parses a Linux PCI `power/runtime_status` string into [`GpuPowerState`].
    pub fn parse_runtime_status(raw: &str) -> Self {
        match raw.trim() {
            "active" => Self::Active,
            "suspended" => Self::SuspendedD3,
            "suspending" | "resuming" => Self::Transitioning,
            _ => Self::Unknown,
        }
    }
}

/// Telemetry snapshot for a single NVIDIA GPU queried via NVML (with D3cold gating).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NvidiaGpuSnapshot {
    /// Zero-based NVML / PCI enumeration index.
    pub index: u32,
    /// Canonical lowercase PCI Bus-Device-Function address (e.g. `"0000:02:00.0"`).
    pub pci_bus_id: String,
    /// GPU marketing name (cached across D3 suspensions when previously queried).
    pub name: String,
    /// NVML UUID string, if available.
    pub uuid: Option<String>,
    /// Loaded NVIDIA driver version string, if available.
    pub driver_version: Option<String>,
    /// Current PCI runtime PM state (`SuspendedD3` means dynamic fields are intentionally `None`).
    pub power_state: GpuPowerState,
    /// GPU core utilization percentage `[0, 100]`.
    pub gpu_util_percent: Option<u32>,
    /// Memory controller utilization percentage `[0, 100]`.
    pub memory_util_percent: Option<u32>,
    /// Hardware video encoder (NVENC) utilization percentage `[0, 100]`.
    pub encoder_util_percent: Option<u32>,
    /// Hardware video decoder (NVDEC) utilization percentage `[0, 100]`.
    pub decoder_util_percent: Option<u32>,
    /// Used VRAM in bytes.
    pub vram_used_bytes: Option<u64>,
    /// Total VRAM in bytes.
    pub vram_total_bytes: Option<u64>,
    /// Free VRAM in bytes.
    pub vram_free_bytes: Option<u64>,
    /// Core GPU die temperature in degrees Celsius.
    pub temperature_celsius: Option<f32>,
    /// Optional hotspot / junction temperature in degrees Celsius.
    pub hotspot_temp_celsius: Option<f32>,
    /// Current board power draw in Watts.
    pub power_draw_watts: Option<f32>,
    /// Enforced power management limit in Watts.
    pub power_limit_watts: Option<f32>,
    /// Current graphics clock in MHz.
    pub graphics_clock_mhz: Option<u32>,
    /// Current memory clock in MHz.
    pub memory_clock_mhz: Option<u32>,
    /// Current SM clock in MHz.
    pub sm_clock_mhz: Option<u32>,
    /// Fan speed percentage `[0, 100]` (often `None` on laptop GPUs cooled by EC fans).
    pub fan_speed_percent: Option<u32>,
    /// Active performance state (`0` = P0 .. `15` = P15).
    pub pstate: Option<u8>,
    /// `PCIe` transmit throughput in KiB/s.
    pub pcie_tx_kib_per_sec: Option<u32>,
    /// `PCIe` receive throughput in KiB/s.
    pub pcie_rx_kib_per_sec: Option<u32>,
    /// Raw NVML clock throttle reason bitmask, if available.
    pub throttle_reasons: Option<u64>,
}

/// PCI GPU vendor classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuVendor {
    /// Intel (`0x8086`).
    Intel,
    /// AMD / ATI (`0x1002`).
    Amd,
    /// NVIDIA (`0x10de`).
    Nvidia,
    /// Other PCI vendor ID.
    Other(u16),
}

impl Default for GpuVendor {
    fn default() -> Self {
        Self::Other(0)
    }
}

impl GpuVendor {
    /// Classifies a 16-bit PCI vendor ID.
    pub const fn from_pci_id(vendor_id: u16) -> Self {
        match vendor_id {
            0x8086 => Self::Intel,
            0x1002 => Self::Amd,
            0x10de => Self::Nvidia,
            other => Self::Other(other),
        }
    }
}

/// Per-GT frequency reading for multi-tile / multi-GT Intel GPUs (`i915` `gt/gt*`, `xe` `tile*/gt*`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrmGtFreq {
    /// Graphics Technology (GT) engine index (`0` = primary render GT, `1` = media GT on Arrow/Meteor Lake).
    pub gt_index: u32,
    /// Actual hardware-granted frequency in MHz (`rps_act_freq_mhz` / `act_freq`).
    pub act_freq_mhz: Option<u32>,
    /// Requested/current frequency in MHz (`rps_cur_freq_mhz` / `cur_freq`).
    pub cur_freq_mhz: Option<u32>,
    /// Minimum scaling frequency in MHz.
    pub min_freq_mhz: Option<u32>,
    /// Maximum scaling frequency in MHz.
    pub max_freq_mhz: Option<u32>,
    /// Boost frequency in MHz (`rps_boost_freq_mhz`).
    pub boost_freq_mhz: Option<u32>,
}

/// Per-engine GPU busy percentage derived from Tier-2 `/proc/<pid>/fdinfo` DRM client stats.
#[derive(Debug, Clone, PartialEq)]
pub struct DrmEngineUsage {
    /// Engine name parsed from `drm-engine-<name>:` (e.g. `"render"`, `"video"`, `"gfx"`, `"compute"`).
    pub name: String,
    /// Computed engine busy percentage over the last delta window `[0.0, 100.0]`.
    pub busy_percent: f32,
}

/// Telemetry snapshot for a Linux DRM GPU (`/sys/class/drm/card*`), targeting AMD and Intel GPUs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrmGpuSnapshot {
    /// DRM card name (e.g. `"card1"`).
    pub card_name: String,
    /// Canonical lowercase PCI Bus-Device-Function address (e.g. `"0000:00:02.0"`).
    pub pci_bus_id: String,
    /// Vendor classification.
    pub vendor: GpuVendor,
    /// Raw 16-bit PCI vendor ID.
    pub vendor_id: u16,
    /// Raw 16-bit PCI device ID.
    pub device_id: u16,
    /// Active kernel DRM driver name (e.g. `"i915"`, `"xe"`, `"amdgpu"`).
    pub driver: String,
    /// Whether this DRM card is an integrated GPU/APU (`Some(true)`) or discrete GPU (`Some(false)`),
    /// determined from sysfs topology/VRAM attributes when available.
    pub is_integrated: Option<bool>,
    /// `true` for software, virtualized, USB display, or BMC framebuffers (`simpledrm`, `virtio_gpu`, `vmwgfx`, `ast`, etc.).
    pub is_software_or_virtual: bool,
    /// PCI runtime power state (`SuspendedD3` skips sysfs frequency/hwmon reads).
    pub power_state: GpuPowerState,
    /// Aggregate GPU busy percentage `[0.0, 100.0]` (`amdgpu` `gpu_busy_percent` or fdinfo-derived).
    pub gpu_busy_percent: Option<f32>,
    /// Top-level current/requested GPU frequency in MHz.
    pub cur_freq_mhz: Option<u32>,
    /// Top-level actual hardware GPU frequency in MHz.
    pub act_freq_mhz: Option<u32>,
    /// Minimum GPU frequency in MHz.
    pub min_freq_mhz: Option<u32>,
    /// Maximum GPU frequency in MHz.
    pub max_freq_mhz: Option<u32>,
    /// Current GPU memory clock in MHz (e.g. `amdgpu` `pp_dpm_mclk`), when available.
    pub memory_clock_mhz: Option<u32>,
    /// Per-GT frequencies for multi-GT GPUs (e.g. Intel `gt0` render + `gt1` media).
    pub gt_freqs: Vec<DrmGtFreq>,
    /// Used dedicated VRAM in bytes (`amdgpu` `mem_info_vram_used`).
    pub vram_used_bytes: Option<u64>,
    /// Total dedicated VRAM in bytes (`amdgpu` `mem_info_vram_total`, `xe` `physical_vram_size_bytes`).
    pub vram_total_bytes: Option<u64>,
    /// Used GTT (system-backed GPU) memory in bytes (`amdgpu` `mem_info_gtt_used`).
    pub gtt_used_bytes: Option<u64>,
    /// Total GTT memory in bytes (`amdgpu` `mem_info_gtt_total`).
    pub gtt_total_bytes: Option<u64>,
    /// GPU edge/die temperature from embedded DRM `hwmon` in degrees Celsius.
    pub temperature_celsius: Option<f32>,
    /// GPU junction/hotspot temperature from embedded DRM `hwmon` in degrees Celsius (e.g. `amdgpu` `junction`).
    pub hotspot_temp_celsius: Option<f32>,
    /// GPU VRAM/memory temperature from embedded DRM `hwmon` in degrees Celsius (e.g. `amdgpu` `mem`).
    pub memory_temp_celsius: Option<f32>,
    /// GPU power draw from embedded DRM `hwmon` in Watts.
    pub power_watts: Option<f32>,
    /// GPU board power cap/limit from embedded DRM `hwmon` (`power*_cap` / `power*_max`) in Watts.
    pub power_limit_watts: Option<f32>,
    /// GPU fan speed from embedded DRM `hwmon` in RPM.
    pub fan_rpm: Option<u32>,
    /// GPU fan PWM duty cycle `[0, 100]` % from embedded DRM `hwmon` (`pwm1`), when available.
    pub fan_pwm_percent: Option<u8>,
    /// Optional Tier-2 per-engine utilization from `/proc/<pid>/fdinfo`.
    pub fdinfo_engines: Vec<DrmEngineUsage>,
}

impl DrmGpuSnapshot {
    /// Returns `true` when this DRM GPU is classified as an integrated GPU / APU rather than
    /// a discrete graphics card.
    pub fn is_integrated_gpu(&self) -> bool {
        if let Some(integrated) = self.is_integrated {
            return integrated;
        }
        if matches!(
            self.driver.as_str(),
            "vc4"
                | "v3d"
                | "panfrost"
                | "panthor"
                | "msm"
                | "asahi"
                | "etnaviv"
                | "lima"
                | "freedreno"
                | "rockchip"
                | "meson"
                | "sun4i-drm"
                | "tegra"
        ) {
            return true;
        }
        if matches!(self.driver.as_str(), "i915" | "xe") {
            if self.vram_total_bytes.is_some_and(|v| v > 0) {
                return false;
            }
            if !self.pci_bus_id.is_empty() {
                return self.pci_bus_id.starts_with("0000:00:");
            }
            return true;
        }
        false
    }

    /// Returns `true` for software, virtualized, USB display, or BMC framebuffer cards that do not
    /// represent hardware-accelerated desktop/laptop GPUs.
    pub fn is_virtual_display(&self) -> bool {
        self.is_software_or_virtual
            || matches!(
                self.driver.as_str(),
                "simpledrm"
                    | "vkms"
                    | "virtio_gpu"
                    | "virtio-gpu"
                    | "vmwgfx"
                    | "qxl"
                    | "bochs"
                    | "bochs-drm"
                    | "cirrus"
                    | "evdi"
                    | "udl"
                    | "ast"
                    | "mgag200"
                    | "hyperv_drm"
                    | "vboxvideo"
            )
    }
}

// ============================================================================
// Domain 6: Storage, Mounts & UDisks2 SMART
// ============================================================================

/// Physical / virtual storage block device classification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum DiskKind {
    /// `NVMe` SSD (`/dev/nvme*`).
    Nvme,
    /// Non-rotational SATA/SAS/USB SSD (`queue/rotational == 0`).
    Ssd,
    /// Rotational spinning disk (`queue/rotational == 1`).
    Hdd,
    /// Virtual / dm / zram / loop block device.
    Virtual,
    /// Unclassified block device.
    #[default]
    Other,
}

/// Block device throughput and IOPS snapshot from `/proc/diskstats`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiskIoSnapshot {
    /// Kernel block device name (e.g. `"nvme1n1"`, `"nvme0n1"`, `"sda"`).
    pub name: String,
    /// Hardware model string from `/sys/block/<name>/device/model` (or eMMC `device/name`), if readable.
    pub model: Option<String>,
    /// Device-mapper volume name from `/sys/block/<name>/dm/name` (e.g. `"data-root"`, `"cryptdata"`).
    pub dm_name: Option<String>,
    /// Underlying physical whole-disk names resolved from `/sys/block/<name>/slaves/*`
    /// (e.g. `["nvme0n1"]` for stacked LUKS + LVM `dm-*` or MD RAID volumes).
    pub backing_disks: Vec<String>,
    /// Storage media classification.
    pub kind: DiskKind,
    /// Total device capacity in bytes (`size_sectors * 512`).
    pub size_bytes: u64,
    /// Read throughput in bytes/sec over the last delta interval.
    pub read_bytes_per_sec: f64,
    /// Write throughput in bytes/sec over the last delta interval.
    pub write_bytes_per_sec: f64,
    /// Completed read operations per second.
    pub read_iops: f64,
    /// Completed write operations per second.
    pub write_iops: f64,
    /// Number of I/Os currently in progress (`diskstats` field 12).
    pub io_in_progress: u64,
    /// Device busy percentage `[0.0, 100.0]` derived from `time_doing_io_ms` delta.
    pub busy_percent: Option<f32>,
    /// Cumulative bytes read since boot.
    pub total_bytes_read: u64,
    /// Cumulative bytes written since boot.
    pub total_bytes_written: u64,
}

/// Mounted filesystem capacity snapshot from `/proc/mounts` + `rustix::fs::statvfs`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MountSnapshot {
    /// Backing block device or source (e.g. `"/dev/nvme1n1p3"`).
    pub device: String,
    /// Mount point path (e.g. `"/"`, `"/mnt/data"`).
    pub mount_point: String,
    /// Filesystem type (e.g. `"ext4"`, `"vfat"`, `"btrfs"`).
    pub fs_type: String,
    /// Total filesystem capacity in bytes.
    pub total_bytes: u64,
    /// Used filesystem bytes.
    pub used_bytes: u64,
    /// Available space for unprivileged users in bytes.
    pub available_bytes: u64,
    /// Filesystem utilization percentage in `[0.0, 100.0]`.
    pub usage_percent: f32,
    /// Whether the filesystem is mounted read-only.
    pub read_only: bool,
}

/// SMART transport protocol reported by `UDisks2`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum SmartProtocol {
    /// `org.freedesktop.UDisks2.NVMe.Controller`.
    Nvme,
    /// `org.freedesktop.UDisks2.Drive.Ata`.
    Ata,
    /// Unknown or unsupported SMART transport.
    #[default]
    Unknown,
}

/// Read-only SMART drive health snapshot queried via `UDisks2` D-Bus (60s TTL cached).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmartHealthSnapshot {
    /// Correlated Linux block device name (e.g. `"nvme0n1"`, `"sda"`), if matched.
    pub device_name: String,
    /// `UDisks2` drive D-Bus object path.
    pub drive_path: String,
    /// Drive model reported by `UDisks2`.
    pub model: Option<String>,
    /// Drive serial number reported by `UDisks2`.
    pub serial: Option<String>,
    /// SMART protocol (`NVMe` or ATA).
    pub protocol: SmartProtocol,
    /// Overall health summary (`true` when no critical warnings and not failing).
    pub healthy: Option<bool>,
    /// Drive temperature in degrees Celsius (converted from Kelvin).
    pub temperature_celsius: Option<f32>,
    /// Cumulative power-on hours.
    pub power_on_hours: Option<u64>,
    /// `NVMe` percentage of rated endurance used (`0..=100+`).
    pub percentage_used: Option<u8>,
    /// `NVMe` available spare capacity percentage (`0..=100`).
    pub available_spare_percent: Option<u8>,
    /// `NVMe` spare capacity warning threshold percentage (`0..=100`).
    pub spare_threshold_percent: Option<u8>,
    /// `NVMe` total host bytes read.
    pub total_data_read_bytes: Option<u64>,
    /// `NVMe` total host bytes written.
    pub total_data_written_bytes: Option<u64>,
    /// `NVMe` media and data integrity error count.
    pub media_errors: Option<u64>,
    /// `NVMe` unsafe shutdown count.
    pub unsafe_shutdowns: Option<u64>,
    /// Drive power cycle count.
    pub power_cycles: Option<u64>,
    /// ATA reallocated/bad sector count.
    pub bad_sectors: Option<u64>,
    /// Active `NVMe` critical warning flags (empty when nominal).
    pub critical_warnings: Vec<String>,
    /// Unix timestamp in seconds when `UDisks2` last refreshed SMART data.
    pub updated_unix_secs: Option<u64>,
}

/// Combined storage telemetry snapshot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorageSnapshot {
    /// Physical block device I/O metrics.
    pub disks: Vec<DiskIoSnapshot>,
    /// Local mounted filesystem capacities.
    pub mounts: Vec<MountSnapshot>,
    /// Cached `UDisks2` `NVMe` / ATA SMART health entries.
    pub smart: Vec<SmartHealthSnapshot>,
}

// ============================================================================
// Domain 7: Network & Wi-Fi
// ============================================================================

/// Classification of a Linux network interface.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum InterfaceKind {
    /// Physical wired Ethernet NIC (`enp*`, `eth*`).
    Ethernet,
    /// Physical wireless LAN NIC (`wlp*`, `wlan*`, has `wireless`/`phy80211`).
    Wifi,
    /// VPN / tunnel interface (`tailscale*`, `wg*`, `tun*`, `tap*`, `type == 65534`).
    Vpn,
    /// Software bridge / container network (`docker*`, `br-*`, `virbr*`, `podman*`).
    Bridge,
    /// Other virtual interface (`veth*`, VLAN, dummy, no backing `/sys/class/net/<if>/device`).
    Virtual,
    /// Loopback interface (`lo`, `type == 772`).
    Loopback,
    /// Unclassified interface.
    #[default]
    Other,
}

/// Operational link state from `/sys/class/net/<iface>/operstate`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LinkState {
    /// Link is operationally up (`"up"`).
    Up,
    /// Link is down (`"down"`, `"notpresent"`, `"lowerlayerdown"`).
    Down,
    /// Link is dormant (`"dormant"`).
    Dormant,
    /// Operational state unknown (common on loopback and TUN/WireGuard devices).
    #[default]
    Unknown,
}

impl LinkState {
    /// Parses `/sys/class/net/<iface>/operstate` text into [`LinkState`].
    pub fn parse_operstate(raw: &str) -> Self {
        match raw.trim() {
            "up" => Self::Up,
            "down" | "notpresent" | "lowerlayerdown" => Self::Down,
            "dormant" => Self::Dormant,
            _ => Self::Unknown,
        }
    }
}

/// Active Wi-Fi association metadata from `NetworkManager` D-Bus or `/proc/net/wireless`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WifiInfo {
    /// Associated network SSID (UTF-8 lossy decoded from raw bytes).
    pub ssid: Option<String>,
    /// Signal quality percentage in `[0, 100]`.
    pub signal_percent: Option<u8>,
    /// Signal strength in dBm (e.g. `-58`), when available.
    pub signal_dbm: Option<i32>,
    /// Radio channel center frequency in MHz (e.g. `5320`).
    pub frequency_mhz: Option<u32>,
    /// Maximum/negotiated bitrate in kbps (e.g. `1_170_000`).
    pub bitrate_kbps: Option<u32>,
}

/// Telemetry snapshot for a single Linux network interface.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NetworkInterfaceSnapshot {
    /// Interface name (e.g. `"enp130s0"`, `"wlp131s0f0"`, `"tailscale0"`).
    pub name: String,
    /// Interface classification.
    pub kind: InterfaceKind,
    /// `true` for loopback, bridge, VPN, container, and other virtual interfaces.
    pub is_virtual: bool,
    /// `true` for VPN / `WireGuard` / Tailscale / `OpenVPN` tunnel interfaces.
    pub is_vpn: bool,
    /// Operational link state.
    pub link_state: LinkState,
    /// Physical carrier status from `/sys/class/net/<iface>/carrier`, if readable.
    pub carrier: Option<bool>,
    /// Negotiated link speed in Mbps (negative `-1` sysfs values map to `None`).
    pub speed_mbps: Option<u32>,
    /// Backing kernel driver name (e.g. `"igc"`, `"iwlwifi"`), if physical.
    pub driver: Option<String>,
    /// Receive throughput in bytes/sec over the last delta interval.
    pub rx_bytes_per_sec: f64,
    /// Transmit throughput in bytes/sec over the last delta interval.
    pub tx_bytes_per_sec: f64,
    /// Receive packets/sec over the last delta interval.
    pub rx_packets_per_sec: f64,
    /// Transmit packets/sec over the last delta interval.
    pub tx_packets_per_sec: f64,
    /// Cumulative received bytes since boot.
    pub rx_bytes_total: u64,
    /// Cumulative transmitted bytes since boot.
    pub tx_bytes_total: u64,
    /// Cumulative received packets since boot.
    pub rx_packets_total: u64,
    /// Cumulative transmitted packets since boot.
    pub tx_packets_total: u64,
    /// Cumulative receive errors.
    pub rx_errors: u64,
    /// Cumulative transmit errors.
    pub tx_errors: u64,
    /// Cumulative receive drops.
    pub rx_drops: u64,
    /// Cumulative transmit drops.
    pub tx_drops: u64,
    /// Wi-Fi metadata if this is an active wireless interface.
    pub wifi: Option<WifiInfo>,
}

/// Combined network telemetry snapshot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NetworkSnapshot {
    /// Per-interface metrics and classifications.
    pub interfaces: Vec<NetworkInterfaceSnapshot>,
    /// Aggregate receive throughput across non-virtual physical interfaces, in bytes/sec.
    pub total_rx_bytes_per_sec: f64,
    /// Aggregate transmit throughput across non-virtual physical interfaces, in bytes/sec.
    pub total_tx_bytes_per_sec: f64,
    /// Best active physical interface name (if any physical link is up).
    pub primary_interface: Option<String>,
}

// ============================================================================
// Domain 8: Power, Battery & Profiles
// ============================================================================

/// Battery charging status from `/sys/class/power_supply/BAT*/status`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum BatteryStatus {
    /// Battery is actively charging.
    Charging,
    /// Battery is discharging to power the host.
    Discharging,
    /// Battery is fully charged.
    Full,
    /// Connected to external power but neither charging nor discharging (e.g. threshold hold).
    NotCharging,
    /// Status unavailable or unrecognized.
    #[default]
    Unknown,
}

impl BatteryStatus {
    /// Parses a Linux `power_supply/BAT*/status` string into [`BatteryStatus`].
    pub fn parse_sysfs(raw: &str) -> Self {
        match raw.trim() {
            "Charging" => Self::Charging,
            "Discharging" => Self::Discharging,
            "Full" => Self::Full,
            "Not charging" => Self::NotCharging,
            _ => Self::Unknown,
        }
    }
}

/// System power profile reported by `com.system76.PowerDaemon` or `org.freedesktop.UPower.PowerProfiles`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PowerProfile {
    /// Power saving / battery life profile (`"Battery"` / `"power-saver"`).
    Battery,
    /// Balanced performance & efficiency profile (`"Balanced"` / `"balanced"`).
    Balanced,
    /// High-performance profile (`"Performance"` / `"performance"`).
    Performance,
    /// Custom or unrecognized profile string.
    Other(String),
}

impl PowerProfile {
    /// Parses either `system76-power` or `UPower.PowerProfiles` profile strings.
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        match trimmed.to_ascii_lowercase().as_str() {
            "battery" | "power-saver" | "powersaver" => Self::Battery,
            "balanced" => Self::Balanced,
            "performance" => Self::Performance,
            _ => Self::Other(trimmed.to_owned()),
        }
    }
}

/// Switchable graphics mode reported by `com.system76.PowerDaemon.GetGraphics()`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GraphicsMode {
    /// Integrated GPU only (`"integrated"`).
    Integrated,
    /// Discrete NVIDIA GPU primary (`"nvidia"`).
    Nvidia,
    /// Hybrid iGPU + offload dGPU (`"hybrid"`).
    Hybrid,
    /// Compute-only dGPU mode (`"compute"`).
    Compute,
    /// Other or custom graphics mode string.
    Other(String),
}

impl GraphicsMode {
    /// Parses a `system76-power` `GetGraphics()` string into [`GraphicsMode`].
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        match trimmed.to_ascii_lowercase().as_str() {
            "integrated" => Self::Integrated,
            "nvidia" => Self::Nvidia,
            "hybrid" => Self::Hybrid,
            "compute" => Self::Compute,
            _ => Self::Other(trimmed.to_owned()),
        }
    }
}

/// Telemetry snapshot for a single system battery (`/sys/class/power_supply/BAT*`).
///
/// Supports both energy-reporting batteries (`energy_now` / `power_now`) and
/// charge-reporting batteries (`charge_now` / `current_now` / `voltage_now`, as on
/// System76 Bonobo WS) via automatic `voltage * current` and `charge * voltage` fallbacks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BatterySnapshot {
    /// Power supply sysfs name (e.g. `"BAT0"`).
    pub name: String,
    /// Current charging/discharging status.
    pub status: BatteryStatus,
    /// Whether the battery is physically present.
    pub present: bool,
    /// State of charge percentage in `[0.0, 100.0]`.
    pub capacity_percent: Option<f32>,
    /// Power flow magnitude in Watts (`power_now`, or fallback `voltage_now * |current_now|`).
    pub power_watts: Option<f32>,
    /// Current stored energy in Wh (`energy_now`, or fallback `charge_now * voltage`).
    pub energy_now_wh: Option<f32>,
    /// Last full charge capacity in Wh (`energy_full`, or fallback `charge_full * voltage`).
    pub energy_full_wh: Option<f32>,
    /// Factory design capacity in Wh (`energy_full_design`, or fallback `charge_full_design * voltage`).
    pub energy_full_design_wh: Option<f32>,
    /// Battery health percentage (`full / design * 100.0`).
    pub health_percent: Option<f32>,
    /// Instantaneous terminal voltage in Volts.
    pub voltage_volts: Option<f32>,
    /// Instantaneous current magnitude in Amps.
    pub current_amps: Option<f32>,
    /// Battery charge cycle count, if reported (`0` may indicate firmware does not track cycles).
    pub cycle_count: Option<u32>,
    /// Estimated seconds until empty when discharging.
    pub time_to_empty_secs: Option<u64>,
    /// Estimated seconds until full when charging.
    pub time_to_full_secs: Option<u64>,
    /// Battery manufacturer string, if available.
    pub manufacturer: Option<String>,
    /// Battery model name string, if available.
    pub model_name: Option<String>,
    /// Battery chemistry (e.g. `"Li-ion"`), if available.
    pub technology: Option<String>,
    /// Charge start threshold percentage, if exposed by firmware.
    pub charge_start_threshold: Option<u8>,
    /// Charge end threshold percentage, if exposed by firmware.
    pub charge_end_threshold: Option<u8>,
}

/// Combined host power supply and power profile snapshot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerSnapshot {
    /// Whether mains/AC power is connected (`Mains` supply `online == 1`).
    pub ac_online: Option<bool>,
    /// Detected system batteries (`BAT*`).
    pub batteries: Vec<BatterySnapshot>,
    /// Active power profile from `system76-power` or `UPower.PowerProfiles`.
    pub active_profile: Option<PowerProfile>,
    /// Active graphics mode from `system76-power` (when available).
    pub graphics_mode: Option<GraphicsMode>,
    /// Whether discrete GPU power is enabled according to `system76-power`.
    pub dgpu_power_enabled: Option<bool>,
    /// Charge thresholds `(start_percent, end_percent)` if supported by firmware.
    pub charge_thresholds: Option<(u8, u8)>,
}

// ============================================================================
// Timings & Compact Ring History Sample
// ============================================================================

/// Wall-clock microsecond timings for the most recent telemetry sweep.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SweepTimings {
    /// End-to-end sweep duration in microseconds.
    pub total_us: u64,
    /// Aggregate Hot-Tier collection time in microseconds.
    pub hot_tier_us: u64,
    /// Aggregate Warm-Tier collection time in microseconds.
    pub warm_tier_us: u64,
    /// Aggregate Cold-Push / D-Bus refresh duration in microseconds.
    pub cold_tier_us: u64,
    /// CPU collector duration in microseconds (`0` if skipped).
    pub cpu_us: u64,
    /// Memory + ZRAM collector duration in microseconds (`0` if skipped).
    pub memory_us: u64,
    /// Hwmon collector duration in microseconds (`0` if skipped).
    pub hwmon_us: u64,
    /// NVIDIA NVML collector duration in microseconds (`0` if skipped).
    pub nvidia_gpu_us: u64,
    /// DRM multi-GPU collector duration in microseconds (`0` if skipped).
    pub drm_gpu_us: u64,
    /// Storage collector duration in microseconds (`0` if skipped).
    pub storage_us: u64,
    /// Network collector duration in microseconds (`0` if skipped).
    pub network_us: u64,
    /// Power collector duration in microseconds (`0` if skipped).
    pub power_us: u64,
}

/// Compact, `Copy` time-series sample stored in 60s and 300s [`crate::RingBuffer`]s.
///
/// Holds zero heap allocations so pushing into history rings on every tick is O(1)
/// and completely allocation-free.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HistoryPoint {
    /// Monotonic timestamp in microseconds since engine start.
    pub timestamp_us: u64,
    /// Aggregate CPU utilization percentage `[0.0, 100.0]`.
    pub cpu_percent: Option<f32>,
    /// CPU package temperature in degrees Celsius.
    pub cpu_temp_celsius: Option<f32>,
    /// RAM utilization percentage `[0.0, 100.0]`.
    pub memory_percent: Option<f32>,
    /// Swap utilization percentage `[0.0, 100.0]`.
    pub swap_percent: Option<f32>,
    /// Primary active GPU utilization percentage `[0.0, 100.0]`.
    pub gpu_percent: Option<f32>,
    /// Primary active GPU temperature in degrees Celsius.
    pub gpu_temp_celsius: Option<f32>,
    /// Aggregate physical network RX rate in bytes/sec.
    pub net_rx_bytes_per_sec: f64,
    /// Aggregate physical network TX rate in bytes/sec.
    pub net_tx_bytes_per_sec: f64,
    /// Aggregate physical disk read rate in bytes/sec.
    pub disk_read_bytes_per_sec: f64,
    /// Aggregate physical disk write rate in bytes/sec.
    pub disk_write_bytes_per_sec: f64,
    /// Primary battery state-of-charge percentage `[0.0, 100.0]`.
    pub battery_percent: Option<f32>,
    /// Primary battery power flow magnitude in Watts.
    pub battery_power_watts: Option<f32>,
}

impl HistoryPoint {
    /// Extracts a compact [`HistoryPoint`] from a full [`SystemSnapshot`].
    pub fn from_snapshot(snap: &SystemSnapshot) -> Self {
        let memory_percent = (snap.memory.total_kib > 0).then_some(snap.memory.usage_percent);
        let swap_percent =
            (snap.memory.swap_total_kib > 0).then_some(snap.memory.swap_usage_percent);

        // Prefer awake NVIDIA GPU metrics (skipping both `SuspendedD3` and `Transitioning` so a
        // mid-resume dGPU with `None` fields never shadows an awake DRM GPU), else fall back to
        // first awake hardware DRM GPU (preferring real hardware over virtual/software displays).
        let (gpu_percent, gpu_temp_celsius) = snap
            .nvidia_gpus
            .iter()
            .find(|g| {
                !matches!(
                    g.power_state,
                    GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning
                )
            })
            .map(|g| {
                #[allow(clippy::cast_precision_loss)]
                (g.gpu_util_percent.map(|v| v as f32), g.temperature_celsius)
            })
            .or_else(|| {
                snap.drm_gpus
                    .iter()
                    .find(|g| {
                        !g.is_virtual_display()
                            && !matches!(
                                g.power_state,
                                GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning
                            )
                    })
                    .or_else(|| {
                        snap.drm_gpus.iter().find(|g| {
                            !matches!(
                                g.power_state,
                                GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning
                            )
                        })
                    })
                    .map(|g| (g.gpu_busy_percent, g.temperature_celsius))
            })
            .unwrap_or((None, None));

        // Aggregate physical disks only when present so stacked LUKS/LVM/RAID (`dm-*`/`md*`)
        // virtual layers never double- or triple-count storage throughput.
        let has_physical_disks = snap
            .storage
            .disks
            .iter()
            .any(|d| d.kind != DiskKind::Virtual);
        let (disk_read_bytes_per_sec, disk_write_bytes_per_sec) = snap
            .storage
            .disks
            .iter()
            .filter(|d| !has_physical_disks || d.kind != DiskKind::Virtual)
            .fold((0.0_f64, 0.0_f64), |(r, w), d| {
                (r + d.read_bytes_per_sec, w + d.write_bytes_per_sec)
            });

        let (battery_percent, battery_power_watts) =
            aggregate_present_batteries(&snap.power.batteries);

        Self {
            timestamp_us: snap.timestamp_us,
            cpu_percent: snap.cpu.usage_percent,
            cpu_temp_celsius: snap.cpu.coretemp.package_celsius,
            memory_percent,
            swap_percent,
            gpu_percent,
            gpu_temp_celsius,
            net_rx_bytes_per_sec: snap.network.total_rx_bytes_per_sec,
            net_tx_bytes_per_sec: snap.network.total_tx_bytes_per_sec,
            disk_read_bytes_per_sec,
            disk_write_bytes_per_sec,
            battery_percent,
            battery_power_watts,
        }
    }
}

/// Combines state-of-charge percentage (energy-weighted when available) and total power flow
/// across all physically present system batteries (handles dual-battery laptops like `ThinkPad`
/// Power Bridge and detached removable bays cleanly).
fn aggregate_present_batteries(batteries: &[BatterySnapshot]) -> (Option<f32>, Option<f32>) {
    let mut present_count = 0_u32;
    let mut energy_now_sum = 0.0_f64;
    let mut energy_full_sum = 0.0_f64;
    let mut all_have_energy = true;
    let mut pct_sum = 0.0_f64;
    let mut pct_count = 0_u32;
    let mut power_sum = 0.0_f64;
    let mut any_power = false;

    for bat in batteries {
        if !bat.present {
            continue;
        }
        present_count = present_count.saturating_add(1);
        match (bat.energy_now_wh, bat.energy_full_wh) {
            (Some(now), Some(full)) if now.is_finite() && full.is_finite() && full > 0.0 => {
                energy_now_sum += f64::from(now.max(0.0));
                energy_full_sum += f64::from(full);
            }
            _ => {
                all_have_energy = false;
            }
        }
        if let Some(pct) = bat.capacity_percent
            && pct.is_finite()
        {
            pct_sum += f64::from(pct.clamp(0.0, 100.0));
            pct_count = pct_count.saturating_add(1);
        }
        if let Some(w) = bat.power_watts
            && w.is_finite()
        {
            power_sum += f64::from(w.max(0.0));
            any_power = true;
        }
    }

    if present_count == 0 {
        return (None, None);
    }

    #[allow(clippy::cast_possible_truncation)]
    let combined_pct = if all_have_energy && energy_full_sum > 0.0 {
        Some(((energy_now_sum / energy_full_sum) * 100.0).clamp(0.0, 100.0) as f32)
    } else if pct_count > 0 {
        Some((pct_sum / f64::from(pct_count)).clamp(0.0, 100.0) as f32)
    } else {
        None
    };

    #[allow(clippy::cast_possible_truncation)]
    let combined_power = any_power.then_some(power_sum as f32);

    (combined_pct, combined_power)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensor_id_canonical_key_is_stable_and_unique() {
        let id = SensorId {
            chip_name: String::from("spd5118"),
            device_id: String::from("10-0050"),
            kind: SensorKind::Temperature,
            channel: 1,
        };
        assert_eq!(id.canonical_key(), "spd5118/10-0050/temp1");
        assert_eq!(id.to_string(), "spd5118/10-0050/temp1");
    }

    #[test]
    fn zram_ratio_and_savings_handle_zero_safely() {
        let empty = ZramSnapshot::default();
        assert!(empty.compression_ratio().is_none());
        assert_eq!(empty.savings_bytes(), 0);

        let active = ZramSnapshot {
            name: String::from("zram0"),
            orig_data_size_bytes: 400_000,
            compr_data_size_bytes: 100_000,
            mem_used_total_bytes: 120_000,
            ..Default::default()
        };
        let ratio = active.compression_ratio().expect("ratio present");
        assert!((ratio - 4.0).abs() < 0.001);
        assert_eq!(active.savings_bytes(), 280_000);
    }

    #[test]
    fn parses_power_profiles_and_gpu_states() {
        assert_eq!(PowerProfile::parse("Balanced"), PowerProfile::Balanced);
        assert_eq!(PowerProfile::parse("power-saver"), PowerProfile::Battery);
        assert_eq!(
            PowerProfile::parse("Performance"),
            PowerProfile::Performance
        );
        assert_eq!(GraphicsMode::parse("nvidia"), GraphicsMode::Nvidia);
        assert_eq!(
            GpuPowerState::parse_runtime_status("suspended\n"),
            GpuPowerState::SuspendedD3
        );
        assert_eq!(
            GpuPowerState::parse_runtime_status("active"),
            GpuPowerState::Active
        );
        assert_eq!(GpuVendor::from_pci_id(0x8086), GpuVendor::Intel);
        assert_eq!(GpuVendor::from_pci_id(0x10de), GpuVendor::Nvidia);
        assert_eq!(GpuVendor::from_pci_id(0x1002), GpuVendor::Amd);
    }

    #[test]
    fn history_point_extracts_active_gpu_and_aggregates() {
        let mut snap = SystemSnapshot {
            timestamp_us: 1_000_000,
            ..Default::default()
        };
        snap.cpu.usage_percent = Some(25.5);
        snap.cpu.coretemp.package_celsius = Some(44.0);
        snap.memory.total_kib = 1024;
        snap.memory.usage_percent = 50.0;
        snap.nvidia_gpus.push(NvidiaGpuSnapshot {
            power_state: GpuPowerState::SuspendedD3,
            gpu_util_percent: None,
            ..Default::default()
        });
        snap.drm_gpus.push(DrmGpuSnapshot {
            power_state: GpuPowerState::Active,
            gpu_busy_percent: Some(12.5),
            temperature_celsius: Some(41.0),
            ..Default::default()
        });
        snap.storage.disks.push(DiskIoSnapshot {
            read_bytes_per_sec: 100.0,
            write_bytes_per_sec: 250.0,
            ..Default::default()
        });
        snap.network.total_rx_bytes_per_sec = 500.0;
        snap.network.total_tx_bytes_per_sec = 300.0;
        snap.power.batteries.push(BatterySnapshot {
            present: true,
            capacity_percent: Some(98.0),
            power_watts: Some(14.2),
            ..Default::default()
        });

        let pt = HistoryPoint::from_snapshot(&snap);
        assert_eq!(pt.timestamp_us, 1_000_000);
        assert_eq!(pt.cpu_percent, Some(25.5));
        assert_eq!(pt.cpu_temp_celsius, Some(44.0));
        assert_eq!(pt.memory_percent, Some(50.0));
        assert_eq!(pt.gpu_percent, Some(12.5));
        assert_eq!(pt.gpu_temp_celsius, Some(41.0));
        assert!((pt.disk_read_bytes_per_sec - 100.0).abs() < f64::EPSILON);
        assert!((pt.disk_write_bytes_per_sec - 250.0).abs() < f64::EPSILON);
        assert_eq!(pt.battery_percent, Some(98.0));
        assert_eq!(pt.battery_power_watts, Some(14.2));
    }

    #[test]
    fn history_point_excludes_virtual_luks_lvm_disks_and_combines_dual_batteries() {
        let mut snap = SystemSnapshot::default();
        // Pop!_OS default LUKS + LVM stack: physical nvme0n1 + dm-0 + dm-1
        snap.storage.disks.push(DiskIoSnapshot {
            name: String::from("nvme0n1"),
            kind: DiskKind::Nvme,
            read_bytes_per_sec: 120.0,
            write_bytes_per_sec: 80.0,
            ..Default::default()
        });
        snap.storage.disks.push(DiskIoSnapshot {
            name: String::from("dm-0"),
            kind: DiskKind::Virtual,
            read_bytes_per_sec: 120.0,
            write_bytes_per_sec: 80.0,
            ..Default::default()
        });
        snap.storage.disks.push(DiskIoSnapshot {
            name: String::from("dm-1"),
            kind: DiskKind::Virtual,
            read_bytes_per_sec: 120.0,
            write_bytes_per_sec: 80.0,
            ..Default::default()
        });

        // ThinkPad dual-battery: detached bay + internal 24Wh @ 100% + external 48Wh @ 50%
        snap.power.batteries.push(BatterySnapshot {
            name: String::from("BAT_EMPTY"),
            present: false,
            capacity_percent: None,
            power_watts: None,
            ..Default::default()
        });
        snap.power.batteries.push(BatterySnapshot {
            name: String::from("BAT0"),
            present: true,
            capacity_percent: Some(100.0),
            energy_now_wh: Some(24.0),
            energy_full_wh: Some(24.0),
            power_watts: Some(0.0),
            ..Default::default()
        });
        snap.power.batteries.push(BatterySnapshot {
            name: String::from("BAT1"),
            present: true,
            capacity_percent: Some(50.0),
            energy_now_wh: Some(24.0),
            energy_full_wh: Some(48.0),
            power_watts: Some(12.5),
            ..Default::default()
        });

        // Transitioning NVIDIA GPU + simpledrm virtual display + real AMD GPU
        snap.nvidia_gpus.push(NvidiaGpuSnapshot {
            power_state: GpuPowerState::Transitioning,
            ..Default::default()
        });
        snap.drm_gpus.push(DrmGpuSnapshot {
            driver: String::from("simpledrm"),
            is_software_or_virtual: true,
            power_state: GpuPowerState::Unknown,
            ..Default::default()
        });
        snap.drm_gpus.push(DrmGpuSnapshot {
            driver: String::from("amdgpu"),
            power_state: GpuPowerState::Active,
            gpu_busy_percent: Some(42.0),
            temperature_celsius: Some(55.0),
            ..Default::default()
        });

        let pt = HistoryPoint::from_snapshot(&snap);
        assert!((pt.disk_read_bytes_per_sec - 120.0).abs() < f64::EPSILON);
        assert!((pt.disk_write_bytes_per_sec - 80.0).abs() < f64::EPSILON);
        // (24 + 24) / (24 + 48) = 48 / 72 = 66.67%
        let bat_pct = pt.battery_percent.expect("combined battery pct");
        assert!((bat_pct - 66.666_664).abs() < 0.05);
        assert_eq!(pt.battery_power_watts, Some(12.5));
        assert_eq!(pt.gpu_percent, Some(42.0));
        assert_eq!(pt.gpu_temp_celsius, Some(55.0));
    }

    #[test]
    fn history_point_accepts_unknown_runtime_pm_desktop_gpus() {
        let mut snap = SystemSnapshot::default();
        snap.drm_gpus.push(DrmGpuSnapshot {
            power_state: GpuPowerState::Unknown,
            gpu_busy_percent: Some(33.0),
            temperature_celsius: Some(52.0),
            ..Default::default()
        });

        let pt = HistoryPoint::from_snapshot(&snap);
        assert_eq!(pt.gpu_percent, Some(33.0));
        assert_eq!(pt.gpu_temp_celsius, Some(52.0));

        // Desktop NVIDIA GPU with Unknown runtime_status takes precedence over DRM fallback.
        snap.nvidia_gpus.push(NvidiaGpuSnapshot {
            power_state: GpuPowerState::Unknown,
            gpu_util_percent: Some(67),
            temperature_celsius: Some(61.5),
            ..Default::default()
        });
        let pt2 = HistoryPoint::from_snapshot(&snap);
        assert_eq!(pt2.gpu_percent, Some(67.0));
        assert_eq!(pt2.gpu_temp_celsius, Some(61.5));
    }
}

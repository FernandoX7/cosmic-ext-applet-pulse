// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Bus-aware 3-tier telemetry orchestrator (`Hot`, `Warm`, `ColdPush`), fine-grained
//! [`PollMask`], [`TtlCache`], and [`TelemetryEngine`].

use std::fmt;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::cpu::CpuCollector;
use crate::gpu_drm::DrmGpuCollector;
use crate::gpu_nvml::NvmlGpuCollector;
use crate::hwmon::HwmonCollector;
use crate::mem_zram::MemZramCollector;
use crate::net::NetCollector;
use crate::power::PowerCollector;
use crate::ring::RingBuffer;
use crate::snapshot::{HistoryPoint, SweepTimings, SystemSnapshot};
use crate::storage_udisks::StorageCollector;

/// Default time-to-live for `UDisks2` `NVMe` / ATA SMART queries (60 seconds).
pub const DEFAULT_SMART_TTL: Duration = Duration::from_secs(60);

/// Classification of hardware telemetry sources by bus latency and wakeup cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BusTier {
    /// Sub-millisecond kernel memory/pseudo-files read via persistent FDs + `pread64`.
    Hot,
    /// Open-on-demand sysfs/procfs walks (I2C SPD, `NVMe` temp, ACPI fans, mounts, top procs).
    Warm,
    /// Event-driven D-Bus signals and long-TTL cached D-Bus queries (`UDisks2` SMART, NM, `UPower`).
    ColdPush,
}

/// Controls whether `coretemp` reads only the CPU package sensor (Hot Tier) or every core sensor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum CoretempMode {
    /// Read only `Package id 0` / `Tctl` via persistent FD (minimal latency).
    #[default]
    PackageOnly,
    /// Read package temperature plus every individual per-core sensor (handles sparse indices).
    AllCores,
}

/// Fine-grained bitmask controlling which collectors and sub-features execute during a sweep.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PollMask(u32);

impl PollMask {
    /// No collectors enabled.
    pub const EMPTY: Self = Self(0);
    /// Hot Tier: `/proc/stat` aggregate + per-core utilization, `/proc/loadavg`, coretemp package.
    pub const CPU: Self = Self(1 << 0);
    /// Warm/Detail: per-core `cpufreq/scaling_cur_freq` and governor metadata.
    pub const CPU_FREQ: Self = Self(1 << 1);
    /// Hot Tier: `/proc/meminfo`, `/proc/swaps`, and `/sys/block/zram*/mm_stat`.
    pub const MEMORY: Self = Self(1 << 2);
    /// Hot Tier: `/proc/diskstats` physical disk I/O throughput & IOPS.
    pub const DISK_IO: Self = Self(1 << 3);
    /// Hot Tier: `/proc/net/dev` per-NIC rates/totals and sysfs link state.
    pub const NETWORK_IO: Self = Self(1 << 4);
    /// Hot Tier: `/sys/class/power_supply/BAT*` & `AC` power metrics.
    pub const POWER_BATTERY: Self = Self(1 << 5);
    /// Hot Tier (D3-gated): NVIDIA GPU metrics via NVML (skipped cleanly when suspended in D3).
    pub const GPU_NVML: Self = Self(1 << 6);
    /// Hot/Warm Tier (D3-gated): Intel/AMD DRM sysfs frequencies, VRAM, busy %, and embedded hwmon.
    pub const GPU_DRM: Self = Self(1 << 7);
    /// Warm Tier: `/proc/<pid>/{stat,statm}` scan for top-5 CPU and top-5 RAM processes.
    pub const TOP_PROCS: Self = Self(1 << 8);
    /// Warm Tier: slow/removable `hwmon` buses (`spd5118`, `nvme`, `iwlwifi_1`, `acpi_fan`) + all-core temps.
    pub const HWMON_SLOW: Self = Self(1 << 9);
    /// Warm Tier: `/proc/mounts` + `rustix::fs::statvfs` mounted filesystem capacities.
    pub const STORAGE_MOUNTS: Self = Self(1 << 10);
    /// Tier-2 Opt-In: `/proc/<pid>/fdinfo` DRM engine utilization (higher overhead).
    pub const GPU_DRM_FDINFO: Self = Self(1 << 11);
    /// Cold/TTL Tier: `UDisks2` `NVMe`/ATA SMART health (60s TTL cached).
    pub const STORAGE_SMART: Self = Self(1 << 12);
    /// Cold/Push Tier: Wi-Fi SSID/signal via `NetworkManager` D-Bus or `/proc/net/wireless`.
    pub const NETWORK_WIFI: Self = Self(1 << 13);
    /// Cold/Push Tier: `system76-power` / `UPower.PowerProfiles` active profile & graphics mode.
    pub const POWER_PROFILES: Self = Self(1 << 14);
    /// Warm Tier (D3-gated): non-blocking NVML `PCIe` byte-counter RPCs (`field_values_for`).
    ///
    /// Decoupled from [`Self::HWMON_SLOW`] so the GPU detail tab gets live `PCIe` TX/RX
    /// throughput without waking slow `SMBus` (`spd5118`) or `NVMe`/`ACPI` `hwmon` buses.
    pub const GPU_NVML_PCIE: Self = Self(1 << 15);

    /// All defined bits mask.
    const ALL_BITS: u32 = (1 << 16) - 1;

    /// Returns an empty mask with no collectors enabled.
    pub const fn empty() -> Self {
        Self::EMPTY
    }

    /// Minimal Hot-Tier preset for when the COSMIC panel popup is closed.
    ///
    /// Avoids slow I2C/NVMe/EC hwmon reads, `/proc/<pid>` process walks, `statvfs` scans,
    /// and Tier-2 `fdinfo` scans so background panel rendering stays sub-millisecond.
    pub const fn panel_closed() -> Self {
        Self(
            Self::CPU.0
                | Self::MEMORY.0
                | Self::DISK_IO.0
                | Self::NETWORK_IO.0
                | Self::POWER_BATTERY.0
                | Self::GPU_NVML.0
                | Self::GPU_DRM.0,
        )
    }

    /// Rich interactive preset for when the Pulse popup window is open.
    ///
    /// Enables Hot + Warm + Cold-Tier domains while keeping expensive Tier-2 `GPU_DRM_FDINFO`
    /// opt-in unless [`Self::full`] or [`Self::GPU_DRM_FDINFO`] is explicitly requested.
    pub const fn popup_open() -> Self {
        Self(
            Self::panel_closed().0
                | Self::CPU_FREQ.0
                | Self::TOP_PROCS.0
                | Self::HWMON_SLOW.0
                | Self::STORAGE_MOUNTS.0
                | Self::STORAGE_SMART.0
                | Self::NETWORK_WIFI.0
                | Self::POWER_PROFILES.0
                | Self::GPU_NVML_PCIE.0,
        )
    }

    /// Every collector and opt-in Tier-2 feature enabled (including `GPU_DRM_FDINFO`).
    pub const fn full() -> Self {
        Self(Self::ALL_BITS)
    }

    /// Constructs a mask from raw bits, discarding undefined bits.
    pub const fn from_bits_truncate(bits: u32) -> Self {
        Self(bits & Self::ALL_BITS)
    }

    /// Returns the underlying bit representation.
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Returns `true` if no bits are set.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns `true` if all bits in `other` are set in `self`.
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Returns `true` if any bit in `other` is set in `self`.
    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    /// Returns the union of `self` and `other`.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns `self` with all bits from `other` cleared.
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
}

impl BitOr for PollMask {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for PollMask {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for PollMask {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitAndAssign for PollMask {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl Not for PollMask {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self(!self.0 & Self::ALL_BITS)
    }
}

impl fmt::Debug for PollMask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const NAMES: &[(PollMask, &str)] = &[
            (PollMask::CPU, "CPU"),
            (PollMask::CPU_FREQ, "CPU_FREQ"),
            (PollMask::MEMORY, "MEMORY"),
            (PollMask::DISK_IO, "DISK_IO"),
            (PollMask::NETWORK_IO, "NETWORK_IO"),
            (PollMask::POWER_BATTERY, "POWER_BATTERY"),
            (PollMask::GPU_NVML, "GPU_NVML"),
            (PollMask::GPU_DRM, "GPU_DRM"),
            (PollMask::TOP_PROCS, "TOP_PROCS"),
            (PollMask::HWMON_SLOW, "HWMON_SLOW"),
            (PollMask::STORAGE_MOUNTS, "STORAGE_MOUNTS"),
            (PollMask::GPU_DRM_FDINFO, "GPU_DRM_FDINFO"),
            (PollMask::STORAGE_SMART, "STORAGE_SMART"),
            (PollMask::NETWORK_WIFI, "NETWORK_WIFI"),
            (PollMask::POWER_PROFILES, "POWER_PROFILES"),
            (PollMask::GPU_NVML_PCIE, "GPU_NVML_PCIE"),
        ];

        f.write_str("PollMask(")?;
        let mut first = true;
        for &(flag, name) in NAMES {
            if self.contains(flag) {
                if !first {
                    f.write_str(" | ")?;
                }
                f.write_str(name)?;
                first = false;
            }
        }
        if first {
            f.write_str("EMPTY")?;
        }
        f.write_str(")")
    }
}

/// Monotonic time-to-live cache for Cold-Tier telemetry such as 60-second `UDisks2` SMART reads.
#[derive(Debug, Clone)]
pub struct TtlCache<T> {
    ttl: Duration,
    entry: Option<(Instant, T)>,
}

impl<T> TtlCache<T> {
    /// Creates an empty cache with the given `ttl`.
    pub const fn new(ttl: Duration) -> Self {
        Self { ttl, entry: None }
    }

    /// Returns the configured TTL duration.
    pub const fn ttl(&self) -> Duration {
        self.ttl
    }

    /// Returns a reference to the cached value if present and fresher than `ttl`.
    pub fn get(&self) -> Option<&T> {
        self.get_at(Instant::now())
    }

    /// Deterministic variant of [`Self::get`] evaluated at monotonic timestamp `now`.
    pub fn get_at(&self, now: Instant) -> Option<&T> {
        let (inserted_at, value) = self.entry.as_ref()?;
        if now.saturating_duration_since(*inserted_at) < self.ttl {
            Some(value)
        } else {
            None
        }
    }

    /// Returns a reference to the cached value even if it has expired (useful as stale fallback).
    pub fn get_stale(&self) -> Option<&T> {
        self.entry.as_ref().map(|(_, value)| value)
    }

    /// Returns `true` if the cache is empty or older than `ttl`.
    pub fn is_expired(&self) -> bool {
        self.is_expired_at(Instant::now())
    }

    /// Deterministic variant of [`Self::is_expired`] evaluated at monotonic timestamp `now`.
    pub fn is_expired_at(&self, now: Instant) -> bool {
        self.get_at(now).is_none()
    }

    /// Stores `value` timestamped with [`Instant::now`].
    pub fn set(&mut self, value: T) {
        self.set_at(value, Instant::now());
    }

    /// Stores `value` timestamped with explicit monotonic instant `now`.
    pub fn set_at(&mut self, value: T, now: Instant) {
        self.entry = Some((now, value));
    }

    /// Clears any cached entry so the next check sees it as expired.
    pub fn invalidate(&mut self) {
        self.entry = None;
    }

    /// Returns the fresh cached value or computes and caches a new one via `f`.
    pub fn get_or_insert_with<F: FnOnce() -> T>(&mut self, f: F) -> &T {
        let now = Instant::now();
        if self.is_expired_at(now) {
            self.set_at(f(), now);
        }
        &self.entry.as_ref().expect("entry populated above").1
    }
}

/// Event emitted by the Cold-Push D-Bus signal watcher.
#[cfg(feature = "dbus")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColdPushEvent {
    /// Active system power profile changed (`system76-power` or `UPower.PowerProfiles`).
    PowerProfileChanged(crate::snapshot::PowerProfile),
    /// A D-Bus property or device state changed requiring a cold refresh.
    RefreshRequested,
}

/// Bus-aware 3-tier hardware telemetry engine orchestrating all 8 domain collectors,
/// fixed-capacity 60s and 300s history ring buffers, and per-tier microsecond timings.
#[derive(Debug)]
pub struct TelemetryEngine {
    started_at: Instant,
    coretemp_mode: CoretempMode,
    cpu: CpuCollector,
    memory: MemZramCollector,
    hwmon: HwmonCollector,
    nvidia_gpu: NvmlGpuCollector,
    drm_gpu: DrmGpuCollector,
    storage: StorageCollector,
    network: NetCollector,
    power: PowerCollector,
    latest: SystemSnapshot,
    history_60s: RingBuffer<HistoryPoint>,
    history_300s: RingBuffer<HistoryPoint>,
}

impl Default for TelemetryEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryEngine {
    /// Creates a new telemetry engine pointing at standard Linux `/proc` and `/sys` roots.
    pub fn new() -> Self {
        Self::with_roots("/proc", "/sys")
    }

    /// Creates a new telemetry engine pointing at custom `proc_root` and `sys_root` directories
    /// for deterministic fixture-based integration testing.
    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        let proc_root = proc_root.into();
        let sys_root = sys_root.into();

        Self {
            started_at: Instant::now(),
            coretemp_mode: CoretempMode::PackageOnly,
            cpu: CpuCollector::with_roots(&proc_root, &sys_root),
            memory: MemZramCollector::with_roots(&proc_root, &sys_root),
            hwmon: HwmonCollector::with_sys_root(&sys_root),
            nvidia_gpu: NvmlGpuCollector::with_sys_root(&sys_root),
            drm_gpu: DrmGpuCollector::with_roots(&proc_root, &sys_root),
            storage: StorageCollector::with_roots(&proc_root, &sys_root),
            network: NetCollector::with_roots(&proc_root, &sys_root),
            power: PowerCollector::with_sys_root(&sys_root),
            latest: SystemSnapshot::default(),
            history_60s: RingBuffer::new_60s(),
            history_300s: RingBuffer::new_300s(),
        }
    }

    /// Returns the configured baseline [`CoretempMode`].
    pub const fn coretemp_mode(&self) -> CoretempMode {
        self.coretemp_mode
    }

    /// Sets the baseline [`CoretempMode`] (`PackageOnly` vs `AllCores`).
    pub fn set_coretemp_mode(&mut self, mode: CoretempMode) {
        self.coretemp_mode = mode;
        self.cpu.set_coretemp_mode(mode);
    }

    /// Returns whether the RTD3 sleep guard (ADR 0003 idle backoff) is enabled for NVIDIA GPUs.
    pub const fn rtd3_sleep_guard(&self) -> bool {
        self.nvidia_gpu.rtd3_sleep_guard()
    }

    /// Enables or disables the RTD3 sleep guard (ADR 0003 15s idle backoff) for NVIDIA GPUs.
    pub fn set_rtd3_sleep_guard(&mut self, enabled: bool) {
        self.nvidia_gpu.set_rtd3_sleep_guard(enabled);
    }

    /// Returns whether the interactive GPU detail tab is currently active.
    pub const fn gpu_tab_active(&self) -> bool {
        self.nvidia_gpu.gpu_tab_active()
    }

    /// Informs the NVIDIA GPU collector whether the interactive GPU tab is currently active.
    ///
    /// When `active` is `true`, ADR 0003 idle backoff pauses so the user sees live metrics
    /// immediately; when `false`, idle backoff resumes when `rtd3_sleep_guard` is enabled.
    pub fn set_gpu_tab_active(&mut self, active: bool) {
        self.nvidia_gpu.set_gpu_tab_active(active);
    }

    /// Executes a synchronous Hot + Warm Tier telemetry sweep filtered by `mask`,
    /// records microsecond [`SweepTimings`], pushes a zero-alloc [`HistoryPoint`] into
    /// both 60s and 300s ring buffers, and returns the updated [`SystemSnapshot`].
    pub fn sweep(&mut self, mask: PollMask) -> &SystemSnapshot {
        let sweep_start = Instant::now();
        let mut timings = SweepTimings {
            cold_tier_us: self.latest.timings.cold_tier_us,
            ..Default::default()
        };

        let include_top_procs = mask.contains(PollMask::TOP_PROCS);
        let include_slow_hwmon = mask.contains(PollMask::HWMON_SLOW);

        // Domain 1: CPU (Hot core + optional Warm cpufreq / top procs / configured coretemp mode)
        if mask.intersects(PollMask::CPU | PollMask::CPU_FREQ | PollMask::TOP_PROCS) {
            let t0 = Instant::now();
            let effective_coretemp = self.coretemp_mode;
            self.latest.cpu = self.cpu.poll(
                mask.contains(PollMask::CPU_FREQ),
                include_top_procs,
                effective_coretemp,
            );
            let us = elapsed_us(t0);
            timings.cpu_us = us;
            add_tier_timing(
                &mut timings,
                us,
                include_top_procs
                    || mask.contains(PollMask::CPU_FREQ)
                    || effective_coretemp == CoretempMode::AllCores,
            );
        }

        // Domain 2: Memory, Swap & ZRAM (Hot meminfo/zram + optional Warm top procs)
        if mask.intersects(PollMask::MEMORY | PollMask::TOP_PROCS) {
            let t0 = Instant::now();
            self.latest.memory = self.memory.poll(include_top_procs);
            let us = elapsed_us(t0);
            timings.memory_us = us;
            add_tier_timing(&mut timings, us, include_top_procs);
        }

        // Domain 3: Hwmon sensor tree & fan RPMs (Warm slow-bus gated)
        if include_slow_hwmon {
            let t0 = Instant::now();
            self.latest.hwmon = self.hwmon.poll(true);
            let us = elapsed_us(t0);
            timings.hwmon_us = us;
            add_tier_timing(&mut timings, us, true);
        }

        // Domain 4: NVIDIA GPU via NVML (D3cold gated; PCIe counter RPCs gated to GPU_NVML_PCIE)
        if mask.contains(PollMask::GPU_NVML) {
            let t0 = Instant::now();
            let include_pcie = mask.contains(PollMask::GPU_NVML_PCIE);
            self.latest.nvidia_gpus = self.nvidia_gpu.poll_with_pcie(include_pcie);
            let us = elapsed_us(t0);
            timings.nvidia_gpu_us = us;
            add_tier_timing(&mut timings, us, include_pcie);
        }

        // Domain 5: DRM Multi-GPU AMD/Intel (+ optional Tier-2 fdinfo)
        if mask.intersects(PollMask::GPU_DRM | PollMask::GPU_DRM_FDINFO) {
            let t0 = Instant::now();
            let include_fdinfo = mask.contains(PollMask::GPU_DRM_FDINFO);
            self.latest.drm_gpus = self.drm_gpu.poll(include_fdinfo);
            let us = elapsed_us(t0);
            timings.drm_gpu_us = us;
            add_tier_timing(&mut timings, us, include_fdinfo);
        }

        // Domain 6: Storage diskstats + optional statvfs mounts (preserves 60s cached SMART)
        if mask.intersects(PollMask::DISK_IO | PollMask::STORAGE_MOUNTS) {
            let t0 = Instant::now();
            let include_mounts = mask.contains(PollMask::STORAGE_MOUNTS);
            self.latest.storage = self.storage.poll(include_mounts);
            let us = elapsed_us(t0);
            timings.storage_us = us;
            add_tier_timing(&mut timings, us, include_mounts);
        }

        // Domain 7: Network I/O + link state + optional procfs/cached Wi-Fi
        if mask.intersects(PollMask::NETWORK_IO | PollMask::NETWORK_WIFI) {
            let t0 = Instant::now();
            self.latest.network = self.network.poll(mask.contains(PollMask::NETWORK_WIFI));
            let us = elapsed_us(t0);
            timings.network_us = us;
            add_tier_timing(&mut timings, us, false);
        }

        // Domain 8: Power supplies (BAT*/AC) + cached system76-power/UPower profiles
        if mask.contains(PollMask::POWER_BATTERY) {
            let t0 = Instant::now();
            let force_ac_refresh = include_slow_hwmon || mask.contains(PollMask::POWER_PROFILES);
            self.latest.power = self.power.poll_fast(force_ac_refresh);
            let us = elapsed_us(t0);
            timings.power_us = us;
            add_tier_timing(&mut timings, us, false);
        }

        timings.total_us = elapsed_us(sweep_start);
        self.latest.timestamp_us = elapsed_us(self.started_at);
        self.latest.timings = timings;

        let point = HistoryPoint::from_snapshot(&self.latest);
        self.history_60s.push(point);
        self.history_300s.push(point);

        &self.latest
    }

    /// Convenience wrapper running [`Self::sweep`] with [`PollMask::panel_closed`].
    pub fn sweep_panel_closed(&mut self) -> &SystemSnapshot {
        self.sweep(PollMask::panel_closed())
    }

    /// Convenience wrapper running [`Self::sweep`] with [`PollMask::popup_open`].
    pub fn sweep_popup_open(&mut self) -> &SystemSnapshot {
        self.sweep(PollMask::popup_open())
    }

    /// Refreshes Cold-Tier D-Bus collectors (`UDisks2` SMART with 60s TTL, `NetworkManager`
    /// Wi-Fi metadata, and `system76-power` / `UPower` profiles) over a shared Tokio-only
    /// `zbus::Connection`, updating the cached state inside [`Self::latest`].
    #[cfg(feature = "dbus")]
    pub async fn refresh_cold_dbus(
        &mut self,
        conn: &zbus::Connection,
        mask: PollMask,
    ) -> SweepTimings {
        let cold_start = Instant::now();

        if mask.contains(PollMask::STORAGE_SMART)
            && let Ok(smart) = self.storage.refresh_smart_dbus(conn).await
        {
            self.latest.storage.smart = smart.to_vec();
        }

        if mask.contains(PollMask::NETWORK_WIFI)
            && self.network.refresh_wifi_dbus(conn).await.is_ok()
        {
            self.network.sync_cached_wifi(&mut self.latest.network);
        }

        if mask.contains(PollMask::POWER_PROFILES)
            && self.power.refresh_profiles_dbus(conn).await.is_ok()
        {
            self.power.sync_cached_profiles(&mut self.latest.power);
        }

        self.latest.timings.cold_tier_us = elapsed_us(cold_start);
        self.latest.timings
    }

    /// Returns the most recent [`SystemSnapshot`] produced by [`Self::sweep`].
    pub const fn latest(&self) -> &SystemSnapshot {
        &self.latest
    }

    /// Returns the fixed-capacity 60-sample (1-minute @ 1 Hz) history ring buffer.
    pub const fn history_60s(&self) -> &RingBuffer<HistoryPoint> {
        &self.history_60s
    }

    /// Returns the fixed-capacity 300-sample (5-minute @ 1 Hz) history ring buffer.
    pub const fn history_300s(&self) -> &RingBuffer<HistoryPoint> {
        &self.history_300s
    }

    /// Mutable access to the CPU collector for topology rescan or test configuration.
    pub const fn cpu_mut(&mut self) -> &mut CpuCollector {
        &mut self.cpu
    }

    /// Mutable access to the memory & ZRAM collector for rescanning.
    pub const fn memory_mut(&mut self) -> &mut MemZramCollector {
        &mut self.memory
    }

    /// Mutable access to the hwmon collector for topology rescanning.
    pub const fn hwmon_mut(&mut self) -> &mut HwmonCollector {
        &mut self.hwmon
    }

    /// Mutable access to the NVIDIA NVML GPU collector.
    pub const fn nvidia_gpu_mut(&mut self) -> &mut NvmlGpuCollector {
        &mut self.nvidia_gpu
    }

    /// Mutable access to the DRM multi-GPU collector for topology rescanning.
    pub const fn drm_gpu_mut(&mut self) -> &mut DrmGpuCollector {
        &mut self.drm_gpu
    }

    /// Mutable access to the storage collector (e.g. SMART cache TTL or test injection).
    pub const fn storage_mut(&mut self) -> &mut StorageCollector {
        &mut self.storage
    }

    /// Mutable access to the network collector (e.g. Wi-Fi push injection).
    pub const fn network_mut(&mut self) -> &mut NetCollector {
        &mut self.network
    }

    /// Mutable access to the power collector (e.g. Cold-Push profile signal injection).
    pub const fn power_mut(&mut self) -> &mut PowerCollector {
        &mut self.power
    }

    /// Rescans hardware topology across all cached collectors (CPU/thermal, ZRAM, `hwmon`,
    /// NVIDIA PCI, DRM cards, and `power_supply`) to pick up hotplugged or resumed hardware.
    pub fn rescan_topology(&mut self) {
        self.cpu.rescan_topology();
        self.memory.rescan_zram();
        self.hwmon.rescan_topology();
        self.nvidia_gpu.rescan_devices();
        self.drm_gpu.rescan_topology();
        self.power.rescan_topology();
    }
}

/// Subscribes to `com.system76.PowerDaemon.PowerProfileSwitch` AND
/// `org.freedesktop.DBus.Properties.PropertiesChanged` on `UPower.PowerProfiles` /
/// `net.hadess.PowerProfiles` over a Tokio-only `zbus::Connection` and forwards
/// [`ColdPushEvent`]s to `tx` until the channel or bus closes.
#[cfg(feature = "dbus")]
pub async fn watch_power_profile_signals(
    conn: &zbus::Connection,
    tx: tokio::sync::mpsc::Sender<ColdPushEvent>,
) -> Result<(), crate::TelemetryError> {
    use std::collections::HashMap;

    use futures_util::StreamExt;

    let s76_rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("com.system76.PowerDaemon")
        .member("PowerProfileSwitch")
        .build()?;

    let upower_rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .path("/org/freedesktop/UPower/PowerProfiles")
        .build()?;

    let hadess_rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .path("/net/hadess/PowerProfiles")
        .build()?;

    let s76_stream =
        zbus::MessageStream::for_match_rule(s76_rule, conn, std::num::NonZeroUsize::new(16))
            .await?;
    let upower_stream =
        zbus::MessageStream::for_match_rule(upower_rule, conn, std::num::NonZeroUsize::new(16))
            .await?;
    let hadess_stream =
        zbus::MessageStream::for_match_rule(hadess_rule, conn, std::num::NonZeroUsize::new(16))
            .await?;

    let mut merged = futures_util::stream::select(
        s76_stream,
        futures_util::stream::select(upower_stream, hadess_stream),
    );

    while let Some(msg) = merged.next().await {
        let Ok(msg) = msg else {
            continue;
        };
        let event = if msg.header().member().map(zbus::names::MemberName::as_str)
            == Some("PowerProfileSwitch")
        {
            match msg.body().deserialize::<String>() {
                Ok(profile) => ColdPushEvent::PowerProfileChanged(
                    crate::snapshot::PowerProfile::parse(&profile),
                ),
                Err(_) => ColdPushEvent::RefreshRequested,
            }
        } else {
            match msg
                .body()
                .deserialize::<(String, HashMap<String, zbus::OwnedVariant>, Vec<String>)>()
            {
                Ok((_, mut changed, _)) => {
                    if let Some(val) = changed.remove("ActiveProfile")
                        && let Ok(profile) = String::try_from(val)
                        && !profile.trim().is_empty()
                    {
                        ColdPushEvent::PowerProfileChanged(crate::snapshot::PowerProfile::parse(
                            &profile,
                        ))
                    } else {
                        ColdPushEvent::RefreshRequested
                    }
                }
                Err(_) => ColdPushEvent::RefreshRequested,
            }
        };
        if tx.send(event).await.is_err() {
            break;
        }
    }
    Ok(())
}

fn add_tier_timing(timings: &mut SweepTimings, us: u64, is_warm: bool) {
    if is_warm {
        timings.warm_tier_us = timings.warm_tier_us.saturating_add(us);
    } else {
        timings.hot_tier_us = timings.hot_tier_us.saturating_add(us);
    }
}

fn elapsed_us(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_mask_presets_enforce_bus_tier_boundaries() {
        let closed = PollMask::panel_closed();
        assert!(closed.contains(PollMask::CPU));
        assert!(closed.contains(PollMask::MEMORY));
        assert!(closed.contains(PollMask::GPU_NVML));
        assert!(closed.contains(PollMask::POWER_BATTERY));
        // Closed panel must NEVER trigger slow Warm/Tier-2/Cold bus walks.
        assert!(!closed.contains(PollMask::HWMON_SLOW));
        assert!(!closed.contains(PollMask::TOP_PROCS));
        assert!(!closed.contains(PollMask::STORAGE_MOUNTS));
        assert!(!closed.contains(PollMask::GPU_DRM_FDINFO));
        assert!(!closed.contains(PollMask::GPU_NVML_PCIE));

        let open = PollMask::popup_open();
        assert!(open.contains(closed));
        assert!(open.contains(PollMask::HWMON_SLOW));
        assert!(open.contains(PollMask::TOP_PROCS));
        assert!(open.contains(PollMask::STORAGE_MOUNTS));
        assert!(open.contains(PollMask::STORAGE_SMART));
        assert!(open.contains(PollMask::NETWORK_WIFI));
        assert!(open.contains(PollMask::POWER_PROFILES));
        assert!(open.contains(PollMask::GPU_NVML_PCIE));
        // Expensive Tier-2 fdinfo stays opt-in even when popup is open.
        assert!(!open.contains(PollMask::GPU_DRM_FDINFO));

        let full = PollMask::full();
        assert!(full.contains(open));
        assert!(full.contains(PollMask::GPU_DRM_FDINFO));
        assert!(full.contains(PollMask::GPU_NVML_PCIE));

        let custom = PollMask::CPU | PollMask::MEMORY | PollMask::GPU_NVML_PCIE;
        assert!(custom.contains(PollMask::CPU));
        assert!(custom.contains(PollMask::GPU_NVML_PCIE));
        assert!(!custom.contains(PollMask::DISK_IO));
        assert_eq!(
            custom.difference(PollMask::CPU | PollMask::GPU_NVML_PCIE),
            PollMask::MEMORY
        );
        assert!(format!("{custom:?}").contains("CPU | MEMORY | GPU_NVML_PCIE"));
        assert_eq!(
            PollMask::from_bits_truncate(u32::MAX),
            PollMask::full(),
            "ALL_BITS must match PollMask::full()"
        );
    }

    #[test]
    fn ttl_cache_respects_expiration_and_stale_fallback() {
        let mut cache = TtlCache::new(Duration::from_secs(60));
        let t0 = Instant::now();
        assert!(cache.is_expired_at(t0));
        assert!(cache.get_stale().is_none());

        cache.set_at(vec![1_u32, 2, 3], t0);
        assert!(!cache.is_expired_at(t0 + Duration::from_secs(59)));
        assert_eq!(
            cache.get_at(t0 + Duration::from_secs(59)),
            Some(&vec![1, 2, 3])
        );

        let t_expired = t0 + Duration::from_secs(60);
        assert!(cache.is_expired_at(t_expired));
        assert!(cache.get_at(t_expired).is_none());
        assert_eq!(cache.get_stale(), Some(&vec![1, 2, 3]));

        cache.invalidate();
        assert!(cache.get_stale().is_none());
    }

    #[test]
    fn telemetry_engine_sweeps_and_populates_rings() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut engine = TelemetryEngine::with_roots(dir.path(), dir.path());
        assert!(engine.history_60s().is_empty());
        assert!(engine.history_300s().is_empty());

        let snap = engine.sweep_panel_closed();
        assert_eq!(snap.timings.hwmon_us, 0);
        assert_eq!(engine.history_60s().len(), 1);
        assert_eq!(engine.history_300s().len(), 1);

        let _ = engine.sweep_popup_open();
        assert_eq!(engine.history_60s().len(), 2);
        assert_eq!(engine.history_300s().len(), 2);
    }

    #[test]
    fn telemetry_engine_forwards_rtd3_flags_and_decouples_gpu_nvml_pcie_from_hwmon_slow() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut engine = TelemetryEngine::with_roots(dir.path(), dir.path());

        assert!(engine.rtd3_sleep_guard());
        assert!(!engine.gpu_tab_active());

        engine.set_rtd3_sleep_guard(false);
        engine.set_gpu_tab_active(true);
        assert!(!engine.rtd3_sleep_guard());
        assert!(engine.gpu_tab_active());
        assert!(!engine.nvidia_gpu_mut().rtd3_sleep_guard());
        assert!(engine.nvidia_gpu_mut().gpu_tab_active());

        // Sweeping with GPU_NVML | GPU_NVML_PCIE must NOT execute HWMON_SLOW.
        let snap = engine.sweep(PollMask::GPU_NVML | PollMask::GPU_NVML_PCIE);
        assert_eq!(snap.timings.hwmon_us, 0);
        assert_eq!(snap.hwmon.chips.len(), 0);
    }
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Quantized selective `canvas::Cache` invalidation for [`OverviewChartCaches`]
//! and [`TabChartCaches`], ensuring steady or off-tab 1 Hz ticks skip redundant
//! `tiny-skia` rasterization with zero heap allocations.

use std::collections::{BTreeMap, VecDeque};

use cosmic::iced::widget::canvas;
use pulse_config::{PulseConfig, TabId};
use pulse_telemetry::{
    DiskKind, FanReading, GpuPowerState, HistoryPoint, HwmonBusClass, HwmonChip, InterfaceKind,
    LinkState, NetworkInterfaceSnapshot, SystemSnapshot,
};

use crate::views::tabs::HistoryRange;

use super::{
    MAX_OVERVIEW_FAN_GAUGES, MAX_OVERVIEW_MOUNT_BARS, MAX_OVERVIEW_THERMAL_BARS,
    MAX_TAB_NET_SPARKLINES, MAX_TAB_SENSOR_FAN_GAUGES, MAX_TAB_STORAGE_MOUNT_BARS,
    MAX_TAB_STORAGE_SPARKLINES,
};

// ============================================================================
// Non-Inlined Cache Clear Helpers (Shrinks clear_all .text by ~12 KiB)
// ============================================================================

#[inline(never)]
fn clear_cache(cache: &canvas::Cache) {
    cache.clear();
}

#[inline(never)]
fn clear_cache_slice(caches: &[canvas::Cache]) {
    for cache in caches {
        cache.clear();
    }
}

// ============================================================================
// OverviewChartCaches & Selective Invalidation
// ============================================================================

/// Summary of which Overview Bento card caches were invalidated on a telemetry tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct OverviewInvalidation {
    pub(crate) cpu_sparkline: bool,
    pub(crate) cpu_core_grid: bool,
    pub(crate) gpu_sparkline: bool,
    pub(crate) gpu_vram_bar: bool,
    pub(crate) fan_gauges: [bool; MAX_OVERVIEW_FAN_GAUGES],
    pub(crate) thermal_bars: [bool; MAX_OVERVIEW_THERMAL_BARS],
    pub(crate) memory_donut: bool,
    pub(crate) memory_swap_bar: bool,
    pub(crate) storage_io_sparkline: bool,
    pub(crate) storage_mount_bars: [bool; MAX_OVERVIEW_MOUNT_BARS],
}

impl OverviewInvalidation {
    /// Returns `true` if any chart cache was cleared.
    #[allow(dead_code)]
    pub(crate) fn any(self) -> bool {
        self.cpu_sparkline
            || self.cpu_core_grid
            || self.gpu_sparkline
            || self.gpu_vram_bar
            || self.fan_gauges.iter().any(|&b| b)
            || self.thermal_bars.iter().any(|&b| b)
            || self.memory_donut
            || self.memory_swap_bar
            || self.storage_io_sparkline
            || self.storage_mount_bars.iter().any(|&b| b)
    }

    const fn all() -> Self {
        Self {
            cpu_sparkline: true,
            cpu_core_grid: true,
            gpu_sparkline: true,
            gpu_vram_bar: true,
            fan_gauges: [true; MAX_OVERVIEW_FAN_GAUGES],
            thermal_bars: [true; MAX_OVERVIEW_THERMAL_BARS],
            memory_donut: true,
            memory_swap_bar: true,
            storage_io_sparkline: true,
            storage_mount_bars: [true; MAX_OVERVIEW_MOUNT_BARS],
        }
    }
}

/// Quantized fan tachometer fingerprint `(id_hash, rpm, max_rpm, pwm_half_pct)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FanFingerprint {
    id_hash: u64,
    rpm: u32,
    max_rpm: Option<u32>,
    pwm_half: Option<u16>,
}

/// Quantized per-card telemetry fingerprint used to skip `Cache::clear()` on unchanged series.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OverviewSeriesFingerprint {
    generation: u64,
    cpu_spark_hash: u64,
    cpu_cores_hash: u64,
    gpu_spark_hash: u64,
    gpu_vram_hash: u64,
    fan_keys: [Option<FanFingerprint>; MAX_OVERVIEW_FAN_GAUGES],
    /// FNV-1a hash of overflow fans at raw index >= `MAX_OVERVIEW_FAN_GAUGES` so
    /// 7+ fan hosts with hidden earlier fans never serve stale gauge caches.
    fan_overflow_hash: u64,
    thermal_keys: [Option<(u64, i32)>; MAX_OVERVIEW_THERMAL_BARS],
    memory_donut_hash: u64,
    memory_swap_hash: u64,
    storage_io_hash: u64,
    storage_mount_keys: [Option<(u64, u16, bool)>; MAX_OVERVIEW_MOUNT_BARS],
    /// FNV-1a hash of overflow mounts at raw index >= `MAX_OVERVIEW_MOUNT_BARS` so
    /// prioritized mounts sorted from higher indices never serve stale capacity bars.
    storage_mount_overflow_hash: u64,
}

impl OverviewSeriesFingerprint {
    fn from_telemetry(
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        generation: u64,
    ) -> Self {
        let (gpu_spark_hash, gpu_vram_hash) = fingerprint_gpu(snap, history_60s);

        let mut fan_keys = [None; MAX_OVERVIEW_FAN_GAUGES];
        for (slot, fan) in fan_keys.iter_mut().zip(snap.hwmon.fans.iter()) {
            *slot = Some(fingerprint_fan(fan));
        }
        let fan_overflow_hash = fingerprint_fan_overflow(&snap.hwmon.fans, MAX_OVERVIEW_FAN_GAUGES);

        let mut storage_mount_keys = [None; MAX_OVERVIEW_MOUNT_BARS];
        for (slot, mount) in storage_mount_keys
            .iter_mut()
            .zip(snap.storage.mounts.iter())
        {
            *slot = Some(fingerprint_mount(mount));
        }
        let storage_mount_overflow_hash =
            fingerprint_mount_overflow(&snap.storage.mounts, MAX_OVERVIEW_MOUNT_BARS);

        Self {
            generation,
            cpu_spark_hash: fingerprint_cpu_spark(snap, history_60s),
            cpu_cores_hash: fingerprint_cpu_cores(snap),
            gpu_spark_hash,
            gpu_vram_hash,
            fan_keys,
            fan_overflow_hash,
            thermal_keys: fingerprint_thermals(snap),
            memory_donut_hash: fingerprint_memory_donut(snap),
            memory_swap_hash: fingerprint_memory_swap(snap),
            storage_io_hash: fingerprint_storage_io(snap, history_60s),
            storage_mount_keys,
            storage_mount_overflow_hash,
        }
    }
}

/// Per-card `iced::widget::canvas::Cache` bundle owned by [`crate::applet::PulseApplet`].
///
/// Selective invalidation via [`Self::invalidate_for_update`] clears ONLY the individual
/// caches whose underlying telemetry series mutated on a tick; [`Self::clear_all`] drops all
/// cached geometry on popup close or config/theme changes.
#[derive(Debug)]
pub(crate) struct OverviewChartCaches {
    /// CPU card 60s utilization area sparkline cache.
    pub(crate) cpu_sparkline: canvas::Cache,
    /// CPU card compact per-core bar grid cache.
    pub(crate) cpu_core_grid: canvas::Cache,
    /// GPU card 60s utilization area sparkline cache.
    pub(crate) gpu_sparkline: canvas::Cache,
    /// GPU card VRAM usage progress bar cache.
    pub(crate) gpu_vram_bar: canvas::Cache,
    /// Fans & Thermals card semicircle RPM gauge caches (slots 0..6).
    pub(crate) fan_gauges: [canvas::Cache; MAX_OVERVIEW_FAN_GAUGES],
    /// Fans & Thermals card thermal progress bar caches (slots 0..3).
    pub(crate) thermal_bars: [canvas::Cache; MAX_OVERVIEW_THERMAL_BARS],
    /// Memory card Active/Cache/Free segmented donut cache.
    pub(crate) memory_donut: canvas::Cache,
    /// Memory card swap/ZRAM thin progress bar cache.
    pub(crate) memory_swap_bar: canvas::Cache,
    /// Storage card 60s read/write I/O area sparkline cache.
    pub(crate) storage_io_sparkline: canvas::Cache,
    /// Storage card mounted filesystem capacity thin progress bar caches (slots 0..6).
    pub(crate) storage_mount_bars: [canvas::Cache; MAX_OVERVIEW_MOUNT_BARS],
    last_fingerprint: Option<OverviewSeriesFingerprint>,
}

impl Default for OverviewChartCaches {
    fn default() -> Self {
        Self::new()
    }
}

impl OverviewChartCaches {
    /// Creates a fresh empty set of Overview chart caches.
    pub(crate) fn new() -> Self {
        Self {
            cpu_sparkline: canvas::Cache::new(),
            cpu_core_grid: canvas::Cache::new(),
            gpu_sparkline: canvas::Cache::new(),
            gpu_vram_bar: canvas::Cache::new(),
            fan_gauges: std::array::from_fn(|_| canvas::Cache::new()),
            thermal_bars: std::array::from_fn(|_| canvas::Cache::new()),
            memory_donut: canvas::Cache::new(),
            memory_swap_bar: canvas::Cache::new(),
            storage_io_sparkline: canvas::Cache::new(),
            storage_mount_bars: std::array::from_fn(|_| canvas::Cache::new()),
            last_fingerprint: None,
        }
    }

    /// Clears every chart cache and resets fingerprint state (call on popup close or theme/config reload).
    pub(crate) fn clear_all(&mut self) {
        clear_cache(&self.cpu_sparkline);
        clear_cache(&self.cpu_core_grid);
        clear_cache(&self.gpu_sparkline);
        clear_cache(&self.gpu_vram_bar);
        clear_cache_slice(&self.fan_gauges);
        clear_cache_slice(&self.thermal_bars);
        clear_cache(&self.memory_donut);
        clear_cache(&self.memory_swap_bar);
        clear_cache(&self.storage_io_sparkline);
        clear_cache_slice(&self.storage_mount_bars);
        self.last_fingerprint = None;
    }

    /// Compares `(snap, history_60s, generation)` against the last rendered fingerprint and
    /// clears ONLY the individual caches whose series actually changed.
    pub(crate) fn invalidate_for_update(
        &mut self,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        generation: u64,
    ) -> OverviewInvalidation {
        let next = OverviewSeriesFingerprint::from_telemetry(snap, history_60s, generation);
        let Some(prev) = self.last_fingerprint.as_ref() else {
            self.clear_all();
            self.last_fingerprint = Some(next);
            return OverviewInvalidation::all();
        };

        if prev.generation != next.generation {
            self.clear_all();
            self.last_fingerprint = Some(next);
            return OverviewInvalidation::all();
        }

        let mut inv = OverviewInvalidation::default();

        if prev.cpu_spark_hash != next.cpu_spark_hash {
            clear_cache(&self.cpu_sparkline);
            inv.cpu_sparkline = true;
        }
        if prev.cpu_cores_hash != next.cpu_cores_hash {
            clear_cache(&self.cpu_core_grid);
            inv.cpu_core_grid = true;
        }
        if prev.gpu_spark_hash != next.gpu_spark_hash {
            clear_cache(&self.gpu_sparkline);
            inv.gpu_sparkline = true;
        }
        if prev.gpu_vram_hash != next.gpu_vram_hash {
            clear_cache(&self.gpu_vram_bar);
            inv.gpu_vram_bar = true;
        }
        let fan_overflow_dirty = prev.fan_overflow_hash != next.fan_overflow_hash;
        for i in 0..MAX_OVERVIEW_FAN_GAUGES {
            if fan_overflow_dirty || prev.fan_keys[i] != next.fan_keys[i] {
                clear_cache(&self.fan_gauges[i]);
                inv.fan_gauges[i] = true;
            }
        }
        for i in 0..MAX_OVERVIEW_THERMAL_BARS {
            if prev.thermal_keys[i] != next.thermal_keys[i] {
                clear_cache(&self.thermal_bars[i]);
                inv.thermal_bars[i] = true;
            }
        }
        if prev.memory_donut_hash != next.memory_donut_hash {
            clear_cache(&self.memory_donut);
            inv.memory_donut = true;
        }
        if prev.memory_swap_hash != next.memory_swap_hash {
            clear_cache(&self.memory_swap_bar);
            inv.memory_swap_bar = true;
        }
        if prev.storage_io_hash != next.storage_io_hash {
            clear_cache(&self.storage_io_sparkline);
            inv.storage_io_sparkline = true;
        }
        let mount_overflow_dirty =
            prev.storage_mount_overflow_hash != next.storage_mount_overflow_hash;
        for i in 0..MAX_OVERVIEW_MOUNT_BARS {
            if mount_overflow_dirty || prev.storage_mount_keys[i] != next.storage_mount_keys[i] {
                clear_cache(&self.storage_mount_bars[i]);
                inv.storage_mount_bars[i] = true;
            }
        }

        self.last_fingerprint = Some(next);
        inv
    }
}

// ============================================================================
// TabChartCaches & Selective Active-Tab Quantized Invalidation
// ============================================================================

/// Summary of which detail-tab chart caches were invalidated on a telemetry tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct TabInvalidation {
    pub(crate) cpu_sparkline: bool,
    pub(crate) cpu_core_bars: bool,
    pub(crate) gpu_sparkline: bool,
    pub(crate) gpu_power_bar: bool,
    pub(crate) gpu_vram_bar: bool,
    pub(crate) sensor_fan_gauges: [bool; MAX_TAB_SENSOR_FAN_GAUGES],
    pub(crate) memory_sparkline: bool,
    pub(crate) memory_donut: bool,
    pub(crate) memory_swap_bar: bool,
    pub(crate) storage_device_sparklines: [bool; MAX_TAB_STORAGE_SPARKLINES],
    pub(crate) storage_mount_bars: [bool; MAX_TAB_STORAGE_MOUNT_BARS],
    pub(crate) net_nic_sparklines: [bool; MAX_TAB_NET_SPARKLINES],
    pub(crate) power_battery_bar: bool,
    pub(crate) power_health_bar: bool,
}

impl TabInvalidation {
    /// Returns `true` if any detail-tab chart cache was cleared.
    #[allow(dead_code)]
    pub(crate) fn any(self) -> bool {
        self.cpu_sparkline
            || self.cpu_core_bars
            || self.gpu_sparkline
            || self.gpu_power_bar
            || self.gpu_vram_bar
            || self.sensor_fan_gauges.iter().any(|&b| b)
            || self.memory_sparkline
            || self.memory_donut
            || self.memory_swap_bar
            || self.storage_device_sparklines.iter().any(|&b| b)
            || self.storage_mount_bars.iter().any(|&b| b)
            || self.net_nic_sparklines.iter().any(|&b| b)
            || self.power_battery_bar
            || self.power_health_bar
    }

    const fn all() -> Self {
        Self {
            cpu_sparkline: true,
            cpu_core_bars: true,
            gpu_sparkline: true,
            gpu_power_bar: true,
            gpu_vram_bar: true,
            sensor_fan_gauges: [true; MAX_TAB_SENSOR_FAN_GAUGES],
            memory_sparkline: true,
            memory_donut: true,
            memory_swap_bar: true,
            storage_device_sparklines: [true; MAX_TAB_STORAGE_SPARKLINES],
            storage_mount_bars: [true; MAX_TAB_STORAGE_MOUNT_BARS],
            net_nic_sparklines: [true; MAX_TAB_NET_SPARKLINES],
            power_battery_bar: true,
            power_health_bar: true,
        }
    }
}

/// Borrowed transient tab-UI state and optional config needed for selective
/// [`TabChartCaches`] fingerprinting without aliasing `&mut TabUiState::caches`.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub(crate) struct TabCacheInputs<'a> {
    pub(crate) cpu_history_range: HistoryRange,
    pub(crate) memory_history_range: HistoryRange,
    pub(crate) selected_gpu_key: Option<&'a str>,
    pub(crate) disk_histories: &'a BTreeMap<String, VecDeque<(f64, f64)>>,
    pub(crate) nic_histories: &'a BTreeMap<String, VecDeque<(f64, f64)>>,
    /// Optional active [`PulseConfig`] used to align Sensors (`hidden_sensors`) and
    /// Network (`hidden_nics` / `show_virtual_nics` / `show_vpn_nics`) cache slots 1:1.
    pub(crate) config: Option<&'a PulseConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CpuTabFingerprint {
    spark_hash: u64,
    cores_hash: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GpuTabFingerprint {
    spark: u64,
    power: u64,
    vram: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SensorsTabFingerprint {
    fan_keys: [Option<FanFingerprint>; MAX_TAB_SENSOR_FAN_GAUGES],
    fan_overflow_hash: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StorageTabFingerprint {
    disk_keys: [Option<u64>; MAX_TAB_STORAGE_SPARKLINES],
    mount_keys: [Option<(u64, u16, bool)>; MAX_TAB_STORAGE_MOUNT_BARS],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MemoryTabFingerprint {
    spark: u64,
    donut: u64,
    swap: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NetTabFingerprint {
    nic_keys: [Option<u64>; MAX_TAB_NET_SPARKLINES],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PowerTabFingerprint {
    battery_hash: u64,
    health_hash: u64,
}

#[derive(Debug, Default)]
struct TabSeriesFingerprints {
    generation: Option<u64>,
    cpu: Option<CpuTabFingerprint>,
    gpu: Option<GpuTabFingerprint>,
    sensors: Option<SensorsTabFingerprint>,
    storage: Option<StorageTabFingerprint>,
    memory: Option<MemoryTabFingerprint>,
    net: Option<NetTabFingerprint>,
    power: Option<PowerTabFingerprint>,
}

impl TabSeriesFingerprints {
    fn reset(&mut self) {
        self.generation = None;
        self.cpu = None;
        self.gpu = None;
        self.sensors = None;
        self.storage = None;
        self.memory = None;
        self.net = None;
        self.power = None;
    }
}

/// Dedicated `iced::widget::canvas::Cache` bundle for the 7 detail tabs (`CPU`, `GPU`,
/// `Sensors`, `Storage`, `Memory`, `Network`, `Power`).
///
/// Owned by [`crate::views::tabs::TabUiState`]. Selective invalidation via
/// [`Self::invalidate_for_active_tab`] / [`Self::invalidate_for_update`] clears ONLY
/// the mutated caches belonging to the currently visible tab; [`Self::clear_all`] drops
/// all cached geometry on theme/config reloads, tab switches, and popup close.
#[derive(Debug)]
pub(crate) struct TabChartCaches {
    /// CPU tab aggregate utilization sparkline cache (60s or downsampled 5m).
    pub(crate) cpu_sparkline: canvas::Cache,
    /// CPU tab per-core utilization bar grid cache.
    pub(crate) cpu_core_bars: canvas::Cache,
    /// GPU tab utilization sparkline cache.
    pub(crate) gpu_sparkline: canvas::Cache,
    /// GPU tab board power draw vs power limit progress bar cache.
    pub(crate) gpu_power_bar: canvas::Cache,
    /// GPU tab VRAM / GTT utilization progress bar cache.
    pub(crate) gpu_vram_bar: canvas::Cache,
    /// Sensors tab fan RPM semicircle gauge caches (slots 0..8).
    pub(crate) sensor_fan_gauges: [canvas::Cache; MAX_TAB_SENSOR_FAN_GAUGES],
    /// Memory tab RAM utilization sparkline cache (60s or downsampled 5m).
    pub(crate) memory_sparkline: canvas::Cache,
    /// Memory tab Active/Cache/Free segmented donut cache.
    pub(crate) memory_donut: canvas::Cache,
    /// Memory tab swap/ZRAM utilization progress bar cache.
    pub(crate) memory_swap_bar: canvas::Cache,
    /// Storage tab per-disk dual-series R/W sparkline caches (slots 0..8).
    pub(crate) storage_device_sparklines: [canvas::Cache; MAX_TAB_STORAGE_SPARKLINES],
    /// Storage tab mounted filesystem capacity progress bar caches (slots 0..12).
    pub(crate) storage_mount_bars: [canvas::Cache; MAX_TAB_STORAGE_MOUNT_BARS],
    /// Network tab per-NIC dual-series RX/TX sparkline caches (slots 0..8).
    pub(crate) net_nic_sparklines: [canvas::Cache; MAX_TAB_NET_SPARKLINES],
    /// Power tab primary battery state-of-charge progress bar cache.
    pub(crate) power_battery_bar: canvas::Cache,
    /// Power tab battery health progress bar cache.
    pub(crate) power_health_bar: canvas::Cache,
    fingerprints: TabSeriesFingerprints,
}

impl Default for TabChartCaches {
    fn default() -> Self {
        Self::new()
    }
}

impl TabChartCaches {
    /// Creates a fresh empty set of detail-tab chart caches.
    pub(crate) fn new() -> Self {
        Self {
            cpu_sparkline: canvas::Cache::new(),
            cpu_core_bars: canvas::Cache::new(),
            gpu_sparkline: canvas::Cache::new(),
            gpu_power_bar: canvas::Cache::new(),
            gpu_vram_bar: canvas::Cache::new(),
            sensor_fan_gauges: std::array::from_fn(|_| canvas::Cache::new()),
            memory_sparkline: canvas::Cache::new(),
            memory_donut: canvas::Cache::new(),
            memory_swap_bar: canvas::Cache::new(),
            storage_device_sparklines: std::array::from_fn(|_| canvas::Cache::new()),
            storage_mount_bars: std::array::from_fn(|_| canvas::Cache::new()),
            net_nic_sparklines: std::array::from_fn(|_| canvas::Cache::new()),
            power_battery_bar: canvas::Cache::new(),
            power_health_bar: canvas::Cache::new(),
            fingerprints: TabSeriesFingerprints::default(),
        }
    }

    /// Clears every detail-tab chart cache and resets fingerprint state
    /// (call on tab switch, theme/config reload, or popup close).
    pub(crate) fn clear_all(&mut self) {
        clear_cache(&self.cpu_sparkline);
        clear_cache(&self.cpu_core_bars);
        clear_cache(&self.gpu_sparkline);
        clear_cache(&self.gpu_power_bar);
        clear_cache(&self.gpu_vram_bar);
        clear_cache_slice(&self.sensor_fan_gauges);
        clear_cache(&self.memory_sparkline);
        clear_cache(&self.memory_donut);
        clear_cache(&self.memory_swap_bar);
        clear_cache_slice(&self.storage_device_sparklines);
        clear_cache_slice(&self.storage_mount_bars);
        clear_cache_slice(&self.net_nic_sparklines);
        clear_cache(&self.power_battery_bar);
        clear_cache(&self.power_health_bar);
        self.fingerprints.reset();
    }

    /// Selectively invalidates ONLY the mutated chart caches belonging to `active_tab`.
    ///
    /// - When `active_tab` is [`TabId::Overview`] or [`TabId::Settings`], does O(1) work
    ///   and leaves all detail-tab caches untouched (unless `generation` changed).
    /// - When `generation` bumps (theme/config reload), clears all 7 tabs' caches and
    ///   primes the active tab's fingerprint so the next steady tick clears nothing.
    #[allow(dead_code)]
    pub(crate) fn invalidate_for_active_tab(
        &mut self,
        active_tab: TabId,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        history_300s: &[HistoryPoint],
        inputs: TabCacheInputs<'_>,
        generation: u64,
    ) -> TabInvalidation {
        if let Some(prev_gen) = self.fingerprints.generation
            && prev_gen != generation
        {
            self.clear_all();
            self.fingerprints.generation = Some(generation);
            self.prime_active_tab_fingerprint(active_tab, snap, history_60s, history_300s, inputs);
            return TabInvalidation::all();
        }
        self.fingerprints.generation = Some(generation);

        match active_tab {
            TabId::Overview | TabId::Settings => TabInvalidation::default(),
            TabId::Cpu => self.invalidate_cpu_tab(snap, history_60s, history_300s, inputs),
            TabId::Gpu => self.invalidate_gpu_tab(snap, history_60s, inputs),
            TabId::Sensors => self.invalidate_sensors_tab(snap, inputs),
            TabId::Storage => self.invalidate_storage_tab(snap, inputs),
            TabId::Memory => self.invalidate_memory_tab(snap, history_60s, history_300s, inputs),
            TabId::Network => self.invalidate_net_tab(snap, inputs),
            TabId::Power => self.invalidate_power_tab(snap),
        }
    }

    /// Alias for [`Self::invalidate_for_active_tab`] mirroring [`OverviewChartCaches::invalidate_for_update`].
    #[allow(dead_code)]
    pub(crate) fn invalidate_for_update(
        &mut self,
        active_tab: TabId,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        history_300s: &[HistoryPoint],
        inputs: TabCacheInputs<'_>,
        generation: u64,
    ) -> TabInvalidation {
        self.invalidate_for_active_tab(
            active_tab,
            snap,
            history_60s,
            history_300s,
            inputs,
            generation,
        )
    }

    fn prime_active_tab_fingerprint(
        &mut self,
        active_tab: TabId,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        history_300s: &[HistoryPoint],
        inputs: TabCacheInputs<'_>,
    ) {
        match active_tab {
            TabId::Overview | TabId::Settings => {}
            TabId::Cpu => {
                self.fingerprints.cpu = Some(fingerprint_tab_cpu(
                    snap,
                    history_60s,
                    history_300s,
                    inputs.cpu_history_range,
                ));
            }
            TabId::Gpu => {
                self.fingerprints.gpu = Some(fingerprint_tab_gpu(
                    snap,
                    history_60s,
                    inputs.selected_gpu_key,
                ));
            }
            TabId::Sensors => {
                self.fingerprints.sensors = Some(fingerprint_tab_sensors(snap, inputs.config));
            }
            TabId::Storage => {
                self.fingerprints.storage =
                    Some(fingerprint_tab_storage(snap, inputs.disk_histories));
            }
            TabId::Memory => {
                self.fingerprints.memory = Some(fingerprint_tab_memory(
                    snap,
                    history_60s,
                    history_300s,
                    inputs.memory_history_range,
                ));
            }
            TabId::Network => {
                self.fingerprints.net = Some(fingerprint_tab_net(
                    snap,
                    inputs.nic_histories,
                    inputs.config,
                ));
            }
            TabId::Power => {
                self.fingerprints.power = Some(fingerprint_tab_power(snap));
            }
        }
    }

    fn invalidate_cpu_tab(
        &mut self,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        history_300s: &[HistoryPoint],
        inputs: TabCacheInputs<'_>,
    ) -> TabInvalidation {
        let next = fingerprint_tab_cpu(snap, history_60s, history_300s, inputs.cpu_history_range);
        let mut inv = TabInvalidation::default();
        match self.fingerprints.cpu {
            None => {
                clear_cache(&self.cpu_sparkline);
                clear_cache(&self.cpu_core_bars);
                inv.cpu_sparkline = true;
                inv.cpu_core_bars = true;
            }
            Some(prev) => {
                if prev.spark_hash != next.spark_hash {
                    clear_cache(&self.cpu_sparkline);
                    inv.cpu_sparkline = true;
                }
                if prev.cores_hash != next.cores_hash {
                    clear_cache(&self.cpu_core_bars);
                    inv.cpu_core_bars = true;
                }
            }
        }
        self.fingerprints.cpu = Some(next);
        inv
    }

    fn invalidate_gpu_tab(
        &mut self,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        inputs: TabCacheInputs<'_>,
    ) -> TabInvalidation {
        let next = fingerprint_tab_gpu(snap, history_60s, inputs.selected_gpu_key);
        let mut inv = TabInvalidation::default();
        match self.fingerprints.gpu {
            None => {
                clear_cache(&self.gpu_sparkline);
                clear_cache(&self.gpu_power_bar);
                clear_cache(&self.gpu_vram_bar);
                inv.gpu_sparkline = true;
                inv.gpu_power_bar = true;
                inv.gpu_vram_bar = true;
            }
            Some(prev) => {
                if prev.spark != next.spark {
                    clear_cache(&self.gpu_sparkline);
                    inv.gpu_sparkline = true;
                }
                if prev.power != next.power {
                    clear_cache(&self.gpu_power_bar);
                    inv.gpu_power_bar = true;
                }
                if prev.vram != next.vram {
                    clear_cache(&self.gpu_vram_bar);
                    inv.gpu_vram_bar = true;
                }
            }
        }
        self.fingerprints.gpu = Some(next);
        inv
    }

    fn invalidate_sensors_tab(
        &mut self,
        snap: &SystemSnapshot,
        inputs: TabCacheInputs<'_>,
    ) -> TabInvalidation {
        let next = fingerprint_tab_sensors(snap, inputs.config);
        let mut inv = TabInvalidation::default();
        match self.fingerprints.sensors {
            None => {
                clear_cache_slice(&self.sensor_fan_gauges);
                inv.sensor_fan_gauges = [true; MAX_TAB_SENSOR_FAN_GAUGES];
            }
            Some(prev) => {
                let overflow_dirty = prev.fan_overflow_hash != next.fan_overflow_hash;
                for i in 0..MAX_TAB_SENSOR_FAN_GAUGES {
                    if overflow_dirty || prev.fan_keys[i] != next.fan_keys[i] {
                        clear_cache(&self.sensor_fan_gauges[i]);
                        inv.sensor_fan_gauges[i] = true;
                    }
                }
            }
        }
        self.fingerprints.sensors = Some(next);
        inv
    }

    fn invalidate_storage_tab(
        &mut self,
        snap: &SystemSnapshot,
        inputs: TabCacheInputs<'_>,
    ) -> TabInvalidation {
        let next = fingerprint_tab_storage(snap, inputs.disk_histories);
        let mut inv = TabInvalidation::default();
        match self.fingerprints.storage {
            None => {
                clear_cache_slice(&self.storage_device_sparklines);
                clear_cache_slice(&self.storage_mount_bars);
                inv.storage_device_sparklines = [true; MAX_TAB_STORAGE_SPARKLINES];
                inv.storage_mount_bars = [true; MAX_TAB_STORAGE_MOUNT_BARS];
            }
            Some(prev) => {
                for i in 0..MAX_TAB_STORAGE_SPARKLINES {
                    if prev.disk_keys[i] != next.disk_keys[i] {
                        clear_cache(&self.storage_device_sparklines[i]);
                        inv.storage_device_sparklines[i] = true;
                    }
                }
                for i in 0..MAX_TAB_STORAGE_MOUNT_BARS {
                    if prev.mount_keys[i] != next.mount_keys[i] {
                        clear_cache(&self.storage_mount_bars[i]);
                        inv.storage_mount_bars[i] = true;
                    }
                }
            }
        }
        self.fingerprints.storage = Some(next);
        inv
    }

    fn invalidate_memory_tab(
        &mut self,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        history_300s: &[HistoryPoint],
        inputs: TabCacheInputs<'_>,
    ) -> TabInvalidation {
        let next =
            fingerprint_tab_memory(snap, history_60s, history_300s, inputs.memory_history_range);
        let mut inv = TabInvalidation::default();
        match self.fingerprints.memory {
            None => {
                clear_cache(&self.memory_sparkline);
                clear_cache(&self.memory_donut);
                clear_cache(&self.memory_swap_bar);
                inv.memory_sparkline = true;
                inv.memory_donut = true;
                inv.memory_swap_bar = true;
            }
            Some(prev) => {
                if prev.spark != next.spark {
                    clear_cache(&self.memory_sparkline);
                    inv.memory_sparkline = true;
                }
                if prev.donut != next.donut {
                    clear_cache(&self.memory_donut);
                    inv.memory_donut = true;
                }
                if prev.swap != next.swap {
                    clear_cache(&self.memory_swap_bar);
                    inv.memory_swap_bar = true;
                }
            }
        }
        self.fingerprints.memory = Some(next);
        inv
    }

    fn invalidate_net_tab(
        &mut self,
        snap: &SystemSnapshot,
        inputs: TabCacheInputs<'_>,
    ) -> TabInvalidation {
        let next = fingerprint_tab_net(snap, inputs.nic_histories, inputs.config);
        let mut inv = TabInvalidation::default();
        match self.fingerprints.net {
            None => {
                clear_cache_slice(&self.net_nic_sparklines);
                inv.net_nic_sparklines = [true; MAX_TAB_NET_SPARKLINES];
            }
            Some(prev) => {
                for i in 0..MAX_TAB_NET_SPARKLINES {
                    if prev.nic_keys[i] != next.nic_keys[i] {
                        clear_cache(&self.net_nic_sparklines[i]);
                        inv.net_nic_sparklines[i] = true;
                    }
                }
            }
        }
        self.fingerprints.net = Some(next);
        inv
    }

    fn invalidate_power_tab(&mut self, snap: &SystemSnapshot) -> TabInvalidation {
        let next = fingerprint_tab_power(snap);
        let mut inv = TabInvalidation::default();
        match self.fingerprints.power {
            None => {
                clear_cache(&self.power_battery_bar);
                clear_cache(&self.power_health_bar);
                inv.power_battery_bar = true;
                inv.power_health_bar = true;
            }
            Some(prev) => {
                if prev.battery_hash != next.battery_hash {
                    clear_cache(&self.power_battery_bar);
                    inv.power_battery_bar = true;
                }
                if prev.health_hash != next.health_hash {
                    clear_cache(&self.power_health_bar);
                    inv.power_health_bar = true;
                }
            }
        }
        self.fingerprints.power = Some(next);
        inv
    }
}

// ============================================================================
// Shared Quantized Telemetry Fingerprinting Helpers (Zero Heap Allocation)
// ============================================================================

fn fingerprint_fan(fan: &FanReading) -> FanFingerprint {
    let mut id_hash = FNV_OFFSET;
    fnv_str(&mut id_hash, &fan.id.chip_name);
    fnv_str(&mut id_hash, &fan.id.device_id);
    fnv_u64(&mut id_hash, u64::from(fan.id.channel));
    FanFingerprint {
        id_hash,
        rpm: fan.rpm,
        max_rpm: fan.max_rpm,
        pwm_half: fan.pwm_percent.map(quantize_half_u16),
    }
}

fn fingerprint_fan_overflow(fans: &[FanReading], start_idx: usize) -> u64 {
    let mut hash = FNV_OFFSET;
    let overflow = fans.get(start_idx..).unwrap_or(&[]);
    fnv_u64(&mut hash, overflow.len() as u64);
    for fan in overflow {
        let fp = fingerprint_fan(fan);
        fnv_u64(&mut hash, fp.id_hash);
        fnv_u64(&mut hash, u64::from(fp.rpm));
        fnv_u64(&mut hash, u64::from(fp.max_rpm.unwrap_or(u32::MAX)));
        fnv_u64(&mut hash, u64::from(fp.pwm_half.unwrap_or(u16::MAX)));
    }
    hash
}

fn fingerprint_mount(mount: &pulse_telemetry::MountSnapshot) -> (u64, u16, bool) {
    let mut mp_hash = FNV_OFFSET;
    fnv_str(&mut mp_hash, &mount.mount_point);
    (
        mp_hash,
        quantize_half_u16(mount.usage_percent),
        mount.read_only,
    )
}

fn fingerprint_mount_overflow(mounts: &[pulse_telemetry::MountSnapshot], start_idx: usize) -> u64 {
    let mut hash = FNV_OFFSET;
    let overflow = mounts.get(start_idx..).unwrap_or(&[]);
    fnv_u64(&mut hash, overflow.len() as u64);
    for mount in overflow {
        let (mp_hash, usage_half, ro) = fingerprint_mount(mount);
        fnv_u64(&mut hash, mp_hash);
        fnv_u64(&mut hash, u64::from(usage_half));
        fnv_u64(&mut hash, u64::from(ro));
    }
    hash
}

/// CPU sparkline fingerprint (quantized to `0.5%`, excluding unrelated `coretemp` jitter).
fn fingerprint_cpu_spark(snap: &SystemSnapshot, history_60s: &[HistoryPoint]) -> u64 {
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, history_60s.len() as u64);
    for pt in history_60s {
        fnv_u64(&mut hash, u64::from(quantize_half_opt(pt.cpu_percent)));
    }
    fnv_u64(
        &mut hash,
        u64::from(quantize_half_opt(snap.cpu.usage_percent)),
    );
    hash
}

fn fingerprint_cpu_cores(snap: &SystemSnapshot) -> u64 {
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, snap.cpu.cores.len() as u64);
    for core in &snap.cpu.cores {
        fnv_u64(&mut hash, u64::from(core.core_id));
        fnv_u64(&mut hash, u64::from(core.online));
        fnv_u64(&mut hash, u64::from(quantize_half_opt(core.usage_percent)));
    }
    hash
}

fn fingerprint_gpu(snap: &SystemSnapshot, history_60s: &[HistoryPoint]) -> (u64, u64) {
    let mut spark_hash = FNV_OFFSET;
    let mut vram_hash = FNV_OFFSET;

    fnv_u64(&mut spark_hash, history_60s.len() as u64);
    for pt in history_60s {
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_half_opt(pt.gpu_percent)),
        );
    }

    // Hash all NVIDIA dGPUs (supports multi-GPU & D3cold promotion transitions cleanly).
    fnv_u64(&mut spark_hash, snap.nvidia_gpus.len() as u64);
    fnv_u64(&mut vram_hash, snap.nvidia_gpus.len() as u64);
    for nv in &snap.nvidia_gpus {
        let state_code = gpu_power_state_code(nv.power_state);
        fnv_u64(&mut spark_hash, u64::from(state_code));
        fnv_u64(
            &mut spark_hash,
            u64::from(nv.gpu_util_percent.unwrap_or(u32::MAX)),
        );
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_whole_temp_opt(nv.temperature_celsius)),
        );

        fnv_u64(&mut vram_hash, u64::from(state_code));
        fnv_u64(
            &mut vram_hash,
            u64::from(quantize_ratio_500(nv.vram_used_bytes, nv.vram_total_bytes)),
        );
        fnv_u64(&mut vram_hash, u64::from(nv.vram_total_bytes.is_some()));
    }

    // Hash all Intel/AMD DRM GPUs (including hybrid companion iGPU busy/temp & AMD GTT).
    fnv_u64(&mut spark_hash, snap.drm_gpus.len() as u64);
    fnv_u64(&mut vram_hash, snap.drm_gpus.len() as u64);
    for drm in &snap.drm_gpus {
        let state_code = gpu_power_state_code(drm.power_state);
        fnv_u64(&mut spark_hash, u64::from(state_code));
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_half_opt(drm.gpu_busy_percent)),
        );
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_whole_temp_opt(drm.temperature_celsius)),
        );
        // Track DRM GT clock changes so Intel iGPU clock-scale bars update live.
        let drm_clk = drm.act_freq_mhz.or(drm.cur_freq_mhz).unwrap_or(0) / 25;
        fnv_u64(&mut spark_hash, u64::from(drm_clk));
        fnv_u64(
            &mut spark_hash,
            u64::from(drm.max_freq_mhz.unwrap_or(0) / 25),
        );

        fnv_u64(&mut vram_hash, u64::from(state_code));
        fnv_u64(
            &mut vram_hash,
            u64::from(quantize_ratio_500(
                drm.vram_used_bytes,
                drm.vram_total_bytes,
            )),
        );
        fnv_u64(
            &mut vram_hash,
            u64::from(quantize_ratio_500(drm.gtt_used_bytes, drm.gtt_total_bytes)),
        );
        fnv_u64(&mut vram_hash, u64::from(drm.vram_total_bytes.is_some()));
        fnv_u64(&mut vram_hash, u64::from(drm.gtt_total_bytes.is_some()));
    }

    (spark_hash, vram_hash)
}

/// Quantized memory donut fingerprint mirroring the exact `Active / Cache / Free`
/// partition and center text (`"54%"` / `"17.3GiB"`), avoiding false-positive redraws
/// from routine 4–32 MiB Linux page-cache/free churn on 32–64 GiB systems.
fn fingerprint_memory_donut(snap: &SystemSnapshot) -> u64 {
    let mem = &snap.memory;
    let mut hash = FNV_OFFSET;
    let total_kib = mem.total_kib;
    fnv_u64(&mut hash, u64::from(total_kib > 0));
    if total_kib > 0 {
        let active_kib = mem.used_kib.min(total_kib);
        let remaining_kib = total_kib.saturating_sub(active_kib);
        let raw_cache_kib = mem
            .cached_kib
            .saturating_sub(mem.shmem_kib)
            .saturating_add(mem.buffers_kib)
            .saturating_add(mem.slab_reclaimable_kib);
        let reserved_free_kib = mem.free_kib.min(remaining_kib);
        let cache_ceiling_kib = remaining_kib.saturating_sub(reserved_free_kib);
        let cache_kib = raw_cache_kib.min(cache_ceiling_kib);

        fnv_u64(
            &mut hash,
            u64::from(quantize_ratio_500(Some(active_kib), Some(total_kib))),
        );
        fnv_u64(
            &mut hash,
            u64::from(quantize_ratio_500(Some(cache_kib), Some(total_kib))),
        );
        // Track center secondary readout precision (`0.1 GiB` IEC & `0.1 GB` SI).
        fnv_u64(&mut hash, active_kib.saturating_mul(10) / 1_048_576);
        fnv_u64(&mut hash, active_kib.saturating_mul(10) / 976_562);
    }
    fnv_u64(&mut hash, u64::from(quantize_half_u16(mem.usage_percent)));
    hash
}

fn fingerprint_memory_swap(snap: &SystemSnapshot) -> u64 {
    let mem = &snap.memory;
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, mem.swap_used_kib / 4_096);
    fnv_u64(&mut hash, mem.swap_total_kib / 4_096);
    fnv_u64(&mut hash, mem.swap_devices.len() as u64);
    for dev in &mem.swap_devices {
        let kind_code: u64 = match dev.kind {
            pulse_telemetry::SwapDeviceKind::Partition => 1,
            pulse_telemetry::SwapDeviceKind::File => 2,
            pulse_telemetry::SwapDeviceKind::Zram => 3,
            pulse_telemetry::SwapDeviceKind::Other => 4,
        };
        fnv_u64(&mut hash, kind_code);
        fnv_u64(&mut hash, dev.used_kib / 4_096);
        fnv_u64(&mut hash, dev.size_kib / 4_096);
    }
    fnv_u64(&mut hash, mem.zram_devices.len() as u64);
    for zram in &mem.zram_devices {
        fnv_u64(&mut hash, zram.disksize_bytes / (1024 * 1024));
        fnv_u64(&mut hash, zram.orig_data_size_bytes / (1024 * 1024));
        fnv_u64(&mut hash, zram.compr_data_size_bytes / (1024 * 1024));
        fnv_u64(&mut hash, zram.mem_used_total_bytes / (1024 * 1024));
    }
    hash
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThermalBucket {
    Ddr5Dimm,
    Nvme,
    Wifi,
    BoardFallback,
    ComputeFallback,
}

fn classify_thermal_bucket(chip: &HwmonChip) -> ThermalBucket {
    let name = chip.chip_name.trim();
    if name.eq_ignore_ascii_case("spd5118")
        || name.eq_ignore_ascii_case("jc42")
        || name.eq_ignore_ascii_case("ee1004")
    {
        return ThermalBucket::Ddr5Dimm;
    }
    if name.eq_ignore_ascii_case("nvme") || name.eq_ignore_ascii_case("drivetemp") {
        return ThermalBucket::Nvme;
    }
    if starts_with_ignore_ascii_case(name, "iwlwifi")
        || starts_with_ignore_ascii_case(name, "mt79")
        || starts_with_ignore_ascii_case(name, "ath")
        || starts_with_ignore_ascii_case(name, "rtw")
    {
        return ThermalBucket::Wifi;
    }
    if chip.bus_class == HwmonBusClass::Gpu
        || name.eq_ignore_ascii_case("coretemp")
        || name.eq_ignore_ascii_case("k10temp")
        || name.eq_ignore_ascii_case("k8temp")
        || name.eq_ignore_ascii_case("zenpower")
        || name.eq_ignore_ascii_case("fam15h_power")
        || name.eq_ignore_ascii_case("x86_pkg_temp")
        || name.eq_ignore_ascii_case("cpu_thermal")
        || name.eq_ignore_ascii_case("soc_thermal")
        || name.eq_ignore_ascii_case("amdgpu")
        || name.eq_ignore_ascii_case("radeon")
        || name.eq_ignore_ascii_case("nouveau")
        || name.eq_ignore_ascii_case("i915")
        || name.eq_ignore_ascii_case("xe")
        || name.eq_ignore_ascii_case("nvidia")
        || name.eq_ignore_ascii_case("panfrost")
        || name.eq_ignore_ascii_case("v3d")
        || name.eq_ignore_ascii_case("vc4")
    {
        return ThermalBucket::ComputeFallback;
    }
    ThermalBucket::BoardFallback
}

fn starts_with_ignore_ascii_case(haystack: &str, prefix: &str) -> bool {
    haystack
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn insert_top_thermal(
    slots: &mut [Option<(u64, i32)>; MAX_OVERVIEW_THERMAL_BARS],
    candidate: (u64, i32),
) {
    let mut pos = None;
    for (idx, existing) in slots.iter().enumerate() {
        let beats = match *existing {
            None => true,
            Some((id_hash, temp)) => {
                candidate.1 > temp || (candidate.1 == temp && candidate.0 < id_hash)
            }
        };
        if beats {
            pos = Some(idx);
            break;
        }
    }
    if let Some(idx) = pos {
        for shift in (idx + 1..MAX_OVERVIEW_THERMAL_BARS).rev() {
            slots[shift] = slots[shift - 1];
        }
        slots[idx] = Some(candidate);
    }
}

fn update_max_thermal(slot: &mut Option<(u64, i32)>, candidate: (u64, i32)) {
    let beats = match *slot {
        None => true,
        Some((id_hash, temp)) => {
            candidate.1 > temp || (candidate.1 == temp && candidate.0 < id_hash)
        }
    };
    if beats {
        *slot = Some(candidate);
    }
}

/// Zero-allocation stack thermal fingerprint matching `fans_thermals_card`'s priority
/// (`DDR5 -> NVMe -> Wi-Fi -> Board -> ComputeFallback`), preventing `coretemp` jitter
/// from false-invalidating board/DIMM/NVMe thermal bars and dropping `Vec` + `slice::sort`.
fn fingerprint_thermals(snap: &SystemSnapshot) -> [Option<(u64, i32)>; MAX_OVERVIEW_THERMAL_BARS] {
    let mut ddr5: Option<(u64, i32)> = None;
    let mut nvme_drives: [Option<(u64, u64, i32)>; 2] = [None; 2];
    let mut nvme_drive_count = 0_usize;
    let mut nvme_all_max: Option<(u64, i32)> = None;
    let mut wifi: Option<(u64, i32)> = None;
    let mut board_top = [None; MAX_OVERVIEW_THERMAL_BARS];
    let mut compute_top = [None; MAX_OVERVIEW_THERMAL_BARS];

    for (chip, sensor) in snap.hwmon.all_temperatures() {
        if sensor.fault || !sensor.value.is_finite() {
            continue;
        }
        let mut id_hash = FNV_OFFSET;
        fnv_str(&mut id_hash, &chip.chip_name);
        fnv_str(&mut id_hash, &sensor.id.device_id);
        fnv_u64(&mut id_hash, u64::from(sensor.id.channel));
        let entry = (id_hash, quantize_half_temp_i32(sensor.value));

        match classify_thermal_bucket(chip) {
            ThermalBucket::Ddr5Dimm => update_max_thermal(&mut ddr5, entry),
            ThermalBucket::Nvme => {
                update_max_thermal(&mut nvme_all_max, entry);
                let mut dev_hash = FNV_OFFSET;
                fnv_str(&mut dev_hash, &chip.device_id);
                if let Some(slot) = nvme_drives
                    .iter_mut()
                    .find(|s| matches!(s, Some((d, _, _)) if *d == dev_hash))
                {
                    if let Some((_, cur_id, cur_t)) = *slot
                        && (entry.1 > cur_t || (entry.1 == cur_t && entry.0 < cur_id))
                    {
                        *slot = Some((dev_hash, entry.0, entry.1));
                    }
                } else {
                    nvme_drive_count += 1;
                    if let Some(empty) = nvme_drives.iter_mut().find(|s| s.is_none()) {
                        *empty = Some((dev_hash, entry.0, entry.1));
                    }
                }
            }
            ThermalBucket::Wifi => update_max_thermal(&mut wifi, entry),
            ThermalBucket::BoardFallback => insert_top_thermal(&mut board_top, entry),
            ThermalBucket::ComputeFallback => insert_top_thermal(&mut compute_top, entry),
        }
    }

    let mut thermal_keys = [None; MAX_OVERVIEW_THERMAL_BARS];
    let mut out_len = 0_usize;

    if let Some(k) = ddr5 {
        push_thermal_key(&mut thermal_keys, &mut out_len, k);
    }
    if nvme_drive_count == 1 || nvme_drive_count == 2 {
        for slot in nvme_drives.into_iter().flatten() {
            push_thermal_key(&mut thermal_keys, &mut out_len, (slot.1, slot.2));
        }
    } else if nvme_drive_count >= 3
        && let Some(k) = nvme_all_max
    {
        push_thermal_key(&mut thermal_keys, &mut out_len, k);
    }
    if let Some(k) = wifi {
        push_thermal_key(&mut thermal_keys, &mut out_len, k);
    }
    for k in board_top.into_iter().flatten() {
        push_thermal_key(&mut thermal_keys, &mut out_len, k);
    }
    if out_len == 0 {
        for k in compute_top.into_iter().flatten() {
            push_thermal_key(&mut thermal_keys, &mut out_len, k);
        }
    }

    thermal_keys
}

#[inline]
fn push_thermal_key(
    keys: &mut [Option<(u64, i32)>; MAX_OVERVIEW_THERMAL_BARS],
    out_len: &mut usize,
    k: (u64, i32),
) {
    if *out_len < MAX_OVERVIEW_THERMAL_BARS {
        keys[*out_len] = Some(k);
        *out_len += 1;
    }
}

fn fingerprint_storage_io(snap: &SystemSnapshot, history_60s: &[HistoryPoint]) -> u64 {
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, history_60s.len() as u64);
    for pt in history_60s {
        fnv_u64(&mut hash, quantize_rate_16kib(pt.disk_read_bytes_per_sec));
        fnv_u64(&mut hash, quantize_rate_16kib(pt.disk_write_bytes_per_sec));
    }
    // Include SMART health/warning & drive temperature state because storage_card may tint the
    // sparkline stroke when SMART alerts or drive thermal thresholds trip.
    fnv_u64(&mut hash, snap.storage.smart.len() as u64);
    for s in &snap.storage.smart {
        let healthy_code: u64 = match s.healthy {
            Some(true) => 1,
            Some(false) => 2,
            None => 0,
        };
        fnv_u64(&mut hash, healthy_code);
        fnv_u64(&mut hash, u64::from(s.percentage_used.unwrap_or(0)));
        fnv_u64(&mut hash, s.critical_warnings.len() as u64);
        fnv_u64(
            &mut hash,
            u64::from(quantize_whole_temp_opt(s.temperature_celsius)),
        );
    }
    hash
}

// ============================================================================
// Detail-Tab Fingerprinters (Active-Tab Only, Zero Heap Allocations)
// ============================================================================

fn fingerprint_tab_cpu(
    snap: &SystemSnapshot,
    history_60s: &[HistoryPoint],
    history_300s: &[HistoryPoint],
    range: HistoryRange,
) -> CpuTabFingerprint {
    let active_hist = match range {
        HistoryRange::Min5 if !history_300s.is_empty() => history_300s,
        HistoryRange::Sec60 | HistoryRange::Min5 => history_60s,
    };
    let mut spark_hash = FNV_OFFSET;
    fnv_u64(
        &mut spark_hash,
        u64::from(matches!(range, HistoryRange::Min5)),
    );
    fnv_u64(&mut spark_hash, active_hist.len() as u64);
    for pt in active_hist {
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_half_opt(pt.cpu_percent)),
        );
    }
    fnv_u64(
        &mut spark_hash,
        u64::from(quantize_half_opt(snap.cpu.usage_percent)),
    );

    CpuTabFingerprint {
        spark_hash,
        cores_hash: fingerprint_cpu_cores(snap),
    }
}

fn fingerprint_tab_gpu(
    snap: &SystemSnapshot,
    history_60s: &[HistoryPoint],
    selected_gpu_key: Option<&str>,
) -> GpuTabFingerprint {
    let (mut spark_hash, mut vram_hash) = fingerprint_gpu(snap, history_60s);
    let mut power_hash = FNV_OFFSET;

    if let Some(sel) = selected_gpu_key {
        fnv_str(&mut spark_hash, sel);
        fnv_str(&mut vram_hash, sel);
        fnv_str(&mut power_hash, sel);
    } else {
        fnv_u64(&mut spark_hash, 0);
        fnv_u64(&mut vram_hash, 0);
        fnv_u64(&mut power_hash, 0);
    }

    fnv_u64(&mut power_hash, snap.nvidia_gpus.len() as u64);
    for nv in &snap.nvidia_gpus {
        let state_code = gpu_power_state_code(nv.power_state);
        fnv_u64(&mut power_hash, u64::from(state_code));
        fnv_u64(
            &mut power_hash,
            u64::from(quantize_half_watts_opt(nv.power_draw_watts)),
        );
        fnv_u64(
            &mut power_hash,
            u64::from(quantize_half_watts_opt(nv.power_limit_watts)),
        );
    }

    GpuTabFingerprint {
        spark: spark_hash,
        power: power_hash,
        vram: vram_hash,
    }
}

fn fingerprint_tab_sensors(
    snap: &SystemSnapshot,
    config: Option<&PulseConfig>,
) -> SensorsTabFingerprint {
    let mut fan_keys = [None; MAX_TAB_SENSOR_FAN_GAUGES];
    let mut slot_idx = 0_usize;
    let mut overflow_hash = FNV_OFFSET;
    let mut overflow_count = 0_u64;

    for fan in &snap.hwmon.fans {
        if config.is_some_and(|cfg| cfg.is_sensor_id_hidden(&fan.id)) {
            continue;
        }
        let fp = fingerprint_fan(fan);
        if slot_idx < MAX_TAB_SENSOR_FAN_GAUGES {
            fan_keys[slot_idx] = Some(fp);
            slot_idx += 1;
        } else {
            overflow_count += 1;
            fnv_u64(&mut overflow_hash, fp.id_hash);
            fnv_u64(&mut overflow_hash, u64::from(fp.rpm));
            fnv_u64(
                &mut overflow_hash,
                u64::from(fp.max_rpm.unwrap_or(u32::MAX)),
            );
            fnv_u64(
                &mut overflow_hash,
                u64::from(fp.pwm_half.unwrap_or(u16::MAX)),
            );
        }
    }
    fnv_u64(&mut overflow_hash, overflow_count);

    SensorsTabFingerprint {
        fan_keys,
        fan_overflow_hash: overflow_hash,
    }
}

fn fingerprint_tab_storage(
    snap: &SystemSnapshot,
    disk_histories: &BTreeMap<String, VecDeque<(f64, f64)>>,
) -> StorageTabFingerprint {
    let has_physical = snap
        .storage
        .disks
        .iter()
        .any(|d| d.kind != DiskKind::Virtual);

    let mut disk_keys = [None; MAX_TAB_STORAGE_SPARKLINES];
    let mut slot = 0_usize;
    for disk in &snap.storage.disks {
        if has_physical && disk.kind == DiskKind::Virtual {
            continue;
        }
        if slot >= MAX_TAB_STORAGE_SPARKLINES {
            break;
        }
        let mut h = FNV_OFFSET;
        fnv_str(&mut h, &disk.name);
        if let Some(hist) = disk_histories.get(&disk.name)
            && !hist.is_empty()
        {
            fnv_u64(&mut h, hist.len() as u64);
            for &(r, w) in hist {
                fnv_u64(&mut h, quantize_rate_16kib(r));
                fnv_u64(&mut h, quantize_rate_16kib(w));
            }
        } else {
            fnv_u64(&mut h, 1);
            fnv_u64(&mut h, quantize_rate_16kib(disk.read_bytes_per_sec));
            fnv_u64(&mut h, quantize_rate_16kib(disk.write_bytes_per_sec));
        }
        disk_keys[slot] = Some(h);
        slot += 1;
    }

    let mut mount_keys = [None; MAX_TAB_STORAGE_MOUNT_BARS];
    for (slot_ref, mount) in mount_keys.iter_mut().zip(snap.storage.mounts.iter()) {
        *slot_ref = Some(fingerprint_mount(mount));
    }

    StorageTabFingerprint {
        disk_keys,
        mount_keys,
    }
}

fn fingerprint_tab_memory(
    snap: &SystemSnapshot,
    history_60s: &[HistoryPoint],
    history_300s: &[HistoryPoint],
    range: HistoryRange,
) -> MemoryTabFingerprint {
    let active_hist = match range {
        HistoryRange::Min5 if !history_300s.is_empty() => history_300s,
        HistoryRange::Sec60 | HistoryRange::Min5 => history_60s,
    };
    let mut spark_hash = FNV_OFFSET;
    fnv_u64(
        &mut spark_hash,
        u64::from(matches!(range, HistoryRange::Min5)),
    );
    fnv_u64(&mut spark_hash, active_hist.len() as u64);
    for pt in active_hist {
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_half_opt(pt.memory_percent)),
        );
    }
    fnv_u64(
        &mut spark_hash,
        u64::from(quantize_half_u16(snap.memory.usage_percent)),
    );

    MemoryTabFingerprint {
        spark: spark_hash,
        donut: fingerprint_memory_donut(snap),
        swap: fingerprint_memory_swap(snap),
    }
}

fn nic_is_visible(nic: &NetworkInterfaceSnapshot, config: Option<&PulseConfig>) -> bool {
    let Some(cfg) = config else {
        return true;
    };
    if cfg.hidden_nics.iter().any(|h| h == &nic.name) {
        return false;
    }
    if nic.is_vpn || nic.kind == InterfaceKind::Vpn {
        return cfg.show_vpn_nics;
    }
    if nic.is_virtual
        || matches!(
            nic.kind,
            InterfaceKind::Virtual | InterfaceKind::Bridge | InterfaceKind::Loopback
        )
    {
        return cfg.show_virtual_nics;
    }
    true
}

fn nic_smart_sort_key(nic: &NetworkInterfaceSnapshot, primary_name: Option<&str>) -> (u8, u8, u32) {
    let is_lower_layer_down =
        matches!(nic.link_state, LinkState::Up | LinkState::Unknown) && nic.carrier == Some(false);
    let is_up = !is_lower_layer_down
        && (nic.link_state == LinkState::Up
            || (nic.link_state == LinkState::Unknown
                && nic.carrier == Some(true)
                && (nic.is_vpn || matches!(nic.kind, InterfaceKind::Loopback))));
    let is_down = is_lower_layer_down || nic.link_state == LinkState::Down;

    let tier = if nic.is_vpn || nic.kind == InterfaceKind::Vpn {
        if is_down { 4 } else { 2 }
    } else if nic.is_virtual
        || matches!(
            nic.kind,
            InterfaceKind::Virtual | InterfaceKind::Bridge | InterfaceKind::Loopback
        )
    {
        if nic.kind == InterfaceKind::Loopback {
            7
        } else if is_down {
            6
        } else {
            5
        }
    } else if is_up && primary_name.is_some_and(|p| p == nic.name) {
        0
    } else if is_up {
        1
    } else {
        3
    };

    let kind_rank = match nic.kind {
        InterfaceKind::Ethernet => 0,
        InterfaceKind::Wifi => 1,
        InterfaceKind::Other => 2,
        InterfaceKind::Vpn => 3,
        InterfaceKind::Bridge => 4,
        InterfaceKind::Virtual => 5,
        InterfaceKind::Loopback => 6,
    };

    (tier, kind_rank, nic.speed_mbps.unwrap_or(0))
}

/// Zero-allocation top-8 NIC selection mirroring `tab_net::compare_nics_smart` without
/// stamping a `core::slice::sort` monomorphization.
fn fingerprint_tab_net(
    snap: &SystemSnapshot,
    nic_histories: &BTreeMap<String, VecDeque<(f64, f64)>>,
    config: Option<&PulseConfig>,
) -> NetTabFingerprint {
    let primary = snap.network.primary_interface.as_deref();
    let mut top: [Option<(usize, u8, u8, u32)>; MAX_TAB_NET_SPARKLINES] =
        [None; MAX_TAB_NET_SPARKLINES];

    for (idx, nic) in snap.network.interfaces.iter().enumerate() {
        if !nic_is_visible(nic, config) {
            continue;
        }
        let (tier, kind_rank, speed) = nic_smart_sort_key(nic, primary);

        let mut insert_at = None;
        for (slot_pos, existing) in top.iter().enumerate() {
            let beats = match *existing {
                None => true,
                Some((ex_idx, ex_tier, ex_kind, ex_speed)) => {
                    let ex_name = snap.network.interfaces[ex_idx].name.as_str();
                    (tier, kind_rank, std::cmp::Reverse(speed), nic.name.as_str())
                        < (ex_tier, ex_kind, std::cmp::Reverse(ex_speed), ex_name)
                }
            };
            if beats {
                insert_at = Some(slot_pos);
                break;
            }
        }
        if let Some(pos) = insert_at {
            for shift in (pos + 1..MAX_TAB_NET_SPARKLINES).rev() {
                top[shift] = top[shift - 1];
            }
            top[pos] = Some((idx, tier, kind_rank, speed));
        }
    }

    let mut nic_keys = [None; MAX_TAB_NET_SPARKLINES];
    for (slot_pos, entry) in top.into_iter().enumerate() {
        let Some((nic_idx, _, _, _)) = entry else {
            break;
        };
        let nic = &snap.network.interfaces[nic_idx];
        let mut h = FNV_OFFSET;
        fnv_str(&mut h, &nic.name);
        if let Some(hist) = nic_histories.get(&nic.name)
            && !hist.is_empty()
        {
            fnv_u64(&mut h, hist.len() as u64);
            for &(rx, tx) in hist {
                fnv_u64(&mut h, quantize_rate_2kib(rx));
                fnv_u64(&mut h, quantize_rate_2kib(tx));
            }
        } else {
            fnv_u64(&mut h, 1);
            fnv_u64(&mut h, quantize_rate_2kib(nic.rx_bytes_per_sec));
            fnv_u64(&mut h, quantize_rate_2kib(nic.tx_bytes_per_sec));
        }
        nic_keys[slot_pos] = Some(h);
    }

    NetTabFingerprint { nic_keys }
}

fn fingerprint_tab_power(snap: &SystemSnapshot) -> PowerTabFingerprint {
    let mut battery_hash = FNV_OFFSET;
    let mut health_hash = FNV_OFFSET;

    let ac_code: u64 = match snap.power.ac_online {
        Some(true) => 2,
        Some(false) => 1,
        None => 0,
    };
    fnv_u64(&mut battery_hash, ac_code);

    if let Some(bat) = snap.power.batteries.iter().find(|b| b.present) {
        fnv_u64(&mut battery_hash, 1);
        fnv_str(&mut battery_hash, &bat.name);
        let status_code: u64 = match bat.status {
            pulse_telemetry::BatteryStatus::Charging => 1,
            pulse_telemetry::BatteryStatus::Discharging => 2,
            pulse_telemetry::BatteryStatus::Full => 3,
            pulse_telemetry::BatteryStatus::NotCharging => 4,
            pulse_telemetry::BatteryStatus::Unknown => 5,
        };
        fnv_u64(&mut battery_hash, status_code);
        fnv_u64(
            &mut battery_hash,
            u64::from(quantize_half_opt(bat.capacity_percent)),
        );

        fnv_u64(&mut health_hash, 1);
        fnv_str(&mut health_hash, &bat.name);
        fnv_u64(
            &mut health_hash,
            u64::from(quantize_tenths_opt(bat.health_percent)),
        );
        fnv_u64(
            &mut health_hash,
            u64::from(quantize_tenths_opt(bat.energy_full_wh)),
        );
        fnv_u64(
            &mut health_hash,
            u64::from(quantize_tenths_opt(bat.energy_full_design_wh)),
        );
    } else {
        fnv_u64(&mut battery_hash, 0);
        fnv_u64(&mut health_hash, 0);
    }

    PowerTabFingerprint {
        battery_hash,
        health_hash,
    }
}

// ============================================================================
// Internal Quantization & FNV-1a Helpers
// ============================================================================

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

#[inline]
fn fnv_u64(hash: &mut u64, val: u64) {
    for b in val.to_le_bytes() {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}

#[inline]
fn fnv_str(hash: &mut u64, s: &str) {
    for &b in s.as_bytes() {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
    *hash ^= 0xFF;
    *hash = hash.wrapping_mul(FNV_PRIME);
}

#[inline]
fn quantize_tenths_u16(val: f32) -> u16 {
    if !val.is_finite() || val <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (val.min(6000.0) * 10.0).round() as u16
    }
}

#[inline]
fn quantize_tenths_opt(val: Option<f32>) -> u16 {
    val.map_or(u16::MAX, quantize_tenths_u16)
}

#[inline]
fn quantize_half_u16(val: f32) -> u16 {
    if !val.is_finite() || val <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (val.clamp(0.0, 100.0) * 2.0).round() as u16
    }
}

#[inline]
fn quantize_half_opt(val: Option<f32>) -> u16 {
    match val {
        Some(v) if v.is_finite() => quantize_half_u16(v),
        _ => u16::MAX,
    }
}

#[inline]
fn quantize_half_watts_opt(val: Option<f32>) -> u16 {
    match val {
        Some(v) if v.is_finite() && v >= 0.0 => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            {
                (v.min(2000.0) * 2.0).round() as u16
            }
        }
        _ => u16::MAX,
    }
}

#[inline]
fn quantize_whole_temp_opt(val: Option<f32>) -> u16 {
    match val {
        Some(v) if v.is_finite() => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            {
                (v.clamp(-100.0, 400.0) + 100.0).round() as u16
            }
        }
        _ => u16::MAX,
    }
}

#[inline]
fn quantize_half_temp_i32(val: f32) -> i32 {
    if !val.is_finite() {
        return i32::MIN;
    }
    #[allow(clippy::cast_possible_truncation)]
    {
        (val.clamp(-200.0, 500.0) * 2.0).round() as i32
    }
}

#[inline]
fn quantize_ratio_500(used: Option<u64>, total: Option<u64>) -> u16 {
    match (used, total) {
        (Some(u), Some(t)) if t > 0 => {
            #[allow(clippy::cast_possible_truncation)]
            let bucket = (u128::from(u.min(t)) * 500 / u128::from(t)) as u16;
            bucket
        }
        _ => u16::MAX,
    }
}

#[inline]
fn quantize_rate_16kib(bytes_per_sec: f64) -> u64 {
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (bytes_per_sec / 16_384.0).round() as u64
    }
}

#[inline]
fn quantize_rate_2kib(bytes_per_sec: f64) -> u64 {
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (bytes_per_sec / 2_048.0).round() as u64
    }
}

#[inline]
const fn gpu_power_state_code(state: GpuPowerState) -> u8 {
    match state {
        GpuPowerState::Active => 1,
        GpuPowerState::SuspendedD3 => 2,
        GpuPowerState::Transitioning => 3,
        GpuPowerState::Unknown => 4,
    }
}

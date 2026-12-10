// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 4 collector: NVIDIA GPU telemetry via `nvml-wrapper` with strict PCI D3cold
//! runtime power-management gating so Pulse NEVER wakes a suspended discrete GPU.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::{Clock, PerformanceState, TemperatureSensor};
use nvml_wrapper::enums::device::SampleValue;
use nvml_wrapper::error::NvmlError;
use nvml_wrapper::structs::device::FieldId;
use nvml_wrapper::sys_exports::field_id::{
    NVML_FI_DEV_PCIE_COUNT_RX_BYTES, NVML_FI_DEV_PCIE_COUNT_TX_BYTES,
};

use crate::fd_reader;
use crate::snapshot::{GpuPowerState, NvidiaGpuSnapshot};

/// NVIDIA PCI vendor ID (`0x10de`).
const PCI_VENDOR_NVIDIA: u64 = 0x10de;

/// PCI base class for display controllers (`0x03xxxx`: VGA `0x0300`, 3D `0x0302`, etc.).
const PCI_CLASS_DISPLAY: u64 = 0x03;

/// Cooldown after a failed `Nvml::init()` before retrying dynamic library load.
const INIT_RETRY_COOLDOWN: Duration = Duration::from_secs(30);

/// Number of consecutive 0% GPU utilization samples before ADR 0003 idle backoff activates.
pub const IDLE_BACKOFF_THRESHOLD: u8 = 3;

/// Reduced NVML query cadence while an active GPU remains idle at 0% utilization with
/// `rtd3_sleep_guard` enabled and the GPU tab inactive (allows kernel runtime PM to enter D3cold).
pub const IDLE_BACKOFF_INTERVAL: Duration = Duration::from_secs(15);

/// Maximum plausible single-GPU board power draw in Watts before discarding a post-wake spike.
const MAX_PLAUSIBLE_POWER_WATTS: f32 = 1000.0;

/// Minimum interval between uncached GSP `PCIe` byte-counter RPCs (`NVML_FI_DEV_PCIE_COUNT_*`).
///
/// Querying `PCIe` byte counters triggers a synchronous ~1–3 ms GSP/RM RPC (unlike core NVML
/// metrics served in ~20 µs), and sampling faster than 250 ms mostly measures NVML's own MMIO
/// traffic. Throttling to 4 Hz keeps Hot-Tier sweeps sub-100 µs while giving fresh KiB/s on
/// every 1 Hz tick.
const PCIE_COUNTER_MIN_INTERVAL: Duration = Duration::from_millis(250);

/// Fallback display name used when a GPU is already suspended in D3 before NVML has ever
/// queried its marketing name.
const DEFAULT_SUSPENDED_GPU_NAME: &str = "NVIDIA GPU";

/// Parses a PCI Bus-Device-Function string from either NVML's 8-hex-digit domain form
/// (`"00000000:02:00.0"`) or Linux sysfs's 4-hex-digit domain form (`"0000:02:00.0"`) into
/// `(domain, bus, device, function)`.
fn parse_pci_bdf_components(raw: &str) -> Option<(u32, u8, u8, u8)> {
    let trimmed = raw.trim();
    let (domain_str, rest) = trimmed.split_once(':')?;
    let (bus_str, dev_fn) = rest.split_once(':')?;
    let (dev_str, func_str) = dev_fn.split_once('.')?;

    if !(1..=8).contains(&domain_str.len())
        || !(1..=2).contains(&bus_str.len())
        || !(1..=2).contains(&dev_str.len())
        || func_str.len() != 1
    {
        return None;
    }

    if !domain_str.bytes().all(|b| b.is_ascii_hexdigit())
        || !bus_str.bytes().all(|b| b.is_ascii_hexdigit())
        || !dev_str.bytes().all(|b| b.is_ascii_hexdigit())
        || !func_str.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }

    let domain = u32::from_str_radix(domain_str, 16).ok()?;
    let bus = u8::from_str_radix(bus_str, 16).ok()?;
    let device = u8::from_str_radix(dev_str, 16).ok()?;
    let function = u8::from_str_radix(func_str, 16).ok()?;
    if device > 0x1f || function > 0x07 {
        return None;
    }

    Some((domain, bus, device, function))
}

/// Normalizes a PCI Bus-Device-Function string from NVML's 8-hex-digit domain format
/// (`"00000000:02:00.0"`) or Linux sysfs's 4-hex-digit domain format (`"0000:02:00.0"`)
/// into canonical lowercase Linux sysfs format (`"0000:02:00.0"`).
pub fn normalize_pci_bdf(raw: &str) -> Option<String> {
    let (domain, bus, device, function) = parse_pci_bdf_components(raw)?;
    Some(format!("{domain:04x}:{bus:02x}:{device:02x}.{function:x}"))
}

/// Formats a valid PCI BDF string into NVML's 8-hex-digit domain format (`"00000000:02:00.0"`).
fn format_nvml_pci_bdf(raw: &str) -> Option<String> {
    let (domain, bus, device, function) = parse_pci_bdf_components(raw)?;
    Some(format!("{domain:08x}:{bus:02x}:{device:02x}.{function:x}"))
}

/// Outcome of the pre-query PCI RTD3 runtime power-management check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rtd3Gate {
    /// Device is powered on (`"active"`) or runtime PM is unsupported/unavailable (`"unsupported"`).
    /// Safe to query NVML without waking a D3-suspended GPU.
    AllowQuery(GpuPowerState),
    /// Device is suspended (`"suspended"`), suspending (`"suspending"`), or resuming (`"resuming"`).
    /// All NVML calls MUST be skipped.
    SkipNvml(GpuPowerState),
}

/// Evaluates raw `/sys/bus/pci/devices/<bdf>/power/runtime_status` text for RTD3 gating.
fn evaluate_runtime_status(raw: &str) -> Rtd3Gate {
    match raw.trim() {
        "active" => Rtd3Gate::AllowQuery(GpuPowerState::Active),
        // Both "suspended" and "suspending" strictly bypass NVML and report SuspendedD3 so
        // Pulse never aborts an in-flight D3 transition or wakes a sleeping discrete GPU.
        "suspended" | "suspending" => Rtd3Gate::SkipNvml(GpuPowerState::SuspendedD3),
        "resuming" => Rtd3Gate::SkipNvml(GpuPowerState::Transitioning),
        _ => Rtd3Gate::AllowQuery(GpuPowerState::Unknown),
    }
}

/// Discovered NVIDIA display/3D PCI device entry under `<sys_root>/bus/pci/devices`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PciNvidiaDevice {
    /// Canonical lowercase Linux sysfs BDF (e.g. `"0000:02:00.0"`).
    pci_bus_id: String,
    /// Exact directory name under `<sys_root>/bus/pci/devices/`.
    sysfs_dir_name: String,
}

/// Per-GPU ADR 0003 idle backoff tracking state.
#[derive(Debug, Clone, Default)]
struct GpuIdleBackoffState {
    consecutive_zero_samples: u8,
    last_nvml_query_at: Option<Instant>,
    cached_snapshot: Option<NvidiaGpuSnapshot>,
}

/// Allowed transient boost headroom above `power_limit_watts` (15%) for desktop NVIDIA cards
/// and Dynamic Boost laptops, while still rejecting gross post-wake NVML power register spikes.
const POWER_LIMIT_HEADROOM_FACTOR: f32 = 1.15;

/// Filters implausible post-wake NVML board power readings.
///
/// Discards (`None`) values that are non-finite, negative, above `1000.0 W`, or exceed
/// `115%` of the GPU's positive `power_limit_watts`.
fn sanitize_power_draw_watts(
    power_draw_watts: Option<f32>,
    power_limit_watts: Option<f32>,
) -> Option<f32> {
    let watts = power_draw_watts?;
    if !watts.is_finite() || watts < 0.0 || watts > MAX_PLAUSIBLE_POWER_WATTS {
        return None;
    }
    if let Some(limit) = power_limit_watts
        && limit.is_finite()
        && limit > 0.0
        && watts > limit * POWER_LIMIT_HEADROOM_FACTOR
    {
        return None;
    }
    Some(watts)
}

/// Identity metadata cached across D3 runtime suspensions so suspended GPUs keep stable display info.
#[derive(Debug, Clone, Default)]
struct CachedGpuIdentity {
    index: Option<u32>,
    name: Option<String>,
    uuid: Option<String>,
    driver_version: Option<String>,
    vram_total_bytes: Option<u64>,
}

/// Raw cumulative `PCIe` byte counter value returned by NVML `field_values_for`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PcieByteCounter {
    U32(u32),
    U64(u64),
}

/// Timestamped cumulative `PCIe` byte counter reading from NVML (`timestamp_us` in µs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PcieCounterReading {
    bytes: PcieByteCounter,
    timestamp_us: i64,
}

/// Cached previous `PCIe` byte counters and last computed rates per GPU.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PcieCounterBaseline {
    tx: Option<PcieCounterReading>,
    rx: Option<PcieCounterReading>,
    last_tx_kib: Option<u32>,
    last_rx_kib: Option<u32>,
}

/// Computes `PCIe` throughput in KiB/s from two cumulative byte-counter readings without blocking.
///
/// Using `NVML_FI_DEV_PCIE_COUNT_{TX,RX}_BYTES` avoids `nvmlDeviceGetPcieThroughput`, which
/// sleeps 20 ms per direction (~48 ms per poll) inside the NVIDIA driver. Handles 32-bit and
/// 64-bit unsigned counter wraparound cleanly.
fn compute_pcie_kib_per_sec(prev: PcieCounterReading, curr: PcieCounterReading) -> Option<u32> {
    let dt_us = curr.timestamp_us.checked_sub(prev.timestamp_us)?;
    if dt_us <= 0 {
        return None;
    }

    let delta_bytes: u64 = match (prev.bytes, curr.bytes) {
        (PcieByteCounter::U32(p), PcieByteCounter::U32(c)) => u64::from(c.wrapping_sub(p)),
        (PcieByteCounter::U64(p), PcieByteCounter::U64(c)) => c.wrapping_sub(p),
        _ => return None,
    };

    #[allow(clippy::cast_precision_loss)]
    let bytes_per_sec = (delta_bytes as f64) * 1_000_000.0 / (dt_us as f64);
    let kib_per_sec = (bytes_per_sec / 1024.0).round();
    if !kib_per_sec.is_finite() || kib_per_sec < 0.0 {
        return None;
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let clamped = if kib_per_sec >= f64::from(u32::MAX) {
        u32::MAX
    } else {
        kib_per_sec as u32
    };
    Some(clamped)
}

/// Converts an NVML [`SampleValue`] into a [`PcieByteCounter`] when non-negative.
fn sample_value_to_pcie_counter(val: &SampleValue) -> Option<PcieByteCounter> {
    match *val {
        SampleValue::U32(v) => Some(PcieByteCounter::U32(v)),
        SampleValue::U64(v) => Some(PcieByteCounter::U64(v)),
        SampleValue::I64(v) => u64::try_from(v).ok().map(PcieByteCounter::U64),
        SampleValue::F64(_) => None,
    }
}

/// Telemetry payload returned by an [`NvmlBackend`] query for a single active GPU.
#[derive(Debug, Clone, Default)]
struct NvmlDeviceSample {
    index: Option<u32>,
    raw_pci_bus_id: Option<String>,
    name: Option<String>,
    uuid: Option<String>,
    driver_version: Option<String>,
    gpu_util_percent: Option<u32>,
    memory_util_percent: Option<u32>,
    encoder_util_percent: Option<u32>,
    decoder_util_percent: Option<u32>,
    vram_used_bytes: Option<u64>,
    vram_total_bytes: Option<u64>,
    vram_free_bytes: Option<u64>,
    temperature_celsius: Option<f32>,
    hotspot_temp_celsius: Option<f32>,
    power_draw_watts: Option<f32>,
    power_limit_watts: Option<f32>,
    graphics_clock_mhz: Option<u32>,
    memory_clock_mhz: Option<u32>,
    sm_clock_mhz: Option<u32>,
    fan_speed_percent: Option<u32>,
    pstate: Option<u8>,
    pcie_tx_counter: Option<PcieCounterReading>,
    pcie_rx_counter: Option<PcieCounterReading>,
    pcie_tx_kib_per_sec: Option<u32>,
    pcie_rx_kib_per_sec: Option<u32>,
    throttle_reasons: Option<u64>,
}

/// Error classification returned by [`NvmlBackend::query_device`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackendQueryError {
    /// Target PCI device is absent from NVML or inaccessible (e.g. bound to another driver).
    DeviceUnavailable,
    /// Underlying NVML session is invalid (driver reload, GPU lost, reset required).
    SessionInvalid,
}

/// Internal abstraction over NVML calls so unit tests can assert zero NVML invocations
/// during D3 suspension and test metric tolerance deterministically without real GPUs.
trait NvmlBackend: fmt::Debug + Send + Sync {
    /// Returns `true` when NVML is currently initialized.
    fn is_initialized(&self) -> bool;

    /// Lazily initializes NVML. Returns `true` if NVML is ready for device queries.
    fn ensure_init(&mut self) -> bool;

    /// Queries live metrics for the active GPU at canonical lowercase `pci_bus_id`.
    ///
    /// When `include_pcie` is `false` (Hot-Tier closed-panel path), uncached GSP `PCIe`
    /// byte-counter RPCs (`field_values_for`) MUST NOT be invoked.
    fn query_device(
        &mut self,
        pci_bus_id: &str,
        include_pcie: bool,
    ) -> Result<NvmlDeviceSample, BackendQueryError>;

    /// Drops any per-device runtime sampling state (e.g. `PCIe` throttle timer) when a GPU
    /// enters D3 suspension so waking up immediately re-establishes fresh baselines.
    fn clear_device_state(&mut self, _pci_bus_id: &str) {}

    /// Drops the active NVML session so a later active poll can re-initialize cleanly.
    ///
    /// When `allow_shutdown` is `false` (all detected NVIDIA GPUs are suspended in D3cold),
    /// implementations MUST NOT invoke `nvmlShutdown()` so sleeping GPUs are never woken.
    fn reset(&mut self, allow_shutdown: bool);

    /// Tears down the active NVML session during [`Drop`].
    ///
    /// When `allow_shutdown` is `false`, implementations MUST skip `nvmlShutdown()` (e.g.
    /// via `std::mem::forget`) so process exit never wakes a D3cold-suspended discrete GPU.
    fn shutdown_on_drop(&mut self, allow_shutdown: bool);
}

/// Cached static per-device NVML identity fields (immutable until driver reload / reset).
#[derive(Debug, Clone, Default)]
struct CachedNvmlStatic {
    index: Option<u32>,
    raw_pci_bus_id: Option<String>,
    name: Option<String>,
    uuid: Option<String>,
    /// `Some(false)` when `num_fans() == Ok(0)` (e.g. EC-cooled laptop GPUs).
    has_nvml_fan: Option<bool>,
}

/// Production NVML backend dynamically loading `libnvidia-ml.so.1` via `nvml-wrapper`.
struct RealNvmlBackend {
    nvml: Option<Nvml>,
    driver_version: Option<String>,
    last_init_failure: Option<Instant>,
    /// Latched when `libnvidia-ml.so.1` cannot be loaded (`LibloadingError`), avoiding
    /// repeated `dlopen` attempts every 30 s on systems without the proprietary NVML library.
    lib_missing: bool,
    static_cache: BTreeMap<String, CachedNvmlStatic>,
    last_pcie_sample: BTreeMap<String, Instant>,
}

impl RealNvmlBackend {
    const fn new() -> Self {
        Self {
            nvml: None,
            driver_version: None,
            last_init_failure: None,
            lib_missing: false,
            static_cache: BTreeMap::new(),
            last_pcie_sample: BTreeMap::new(),
        }
    }

    fn release_nvml(&mut self, allow_shutdown: bool) {
        if let Some(nvml) = self.nvml.take() {
            if allow_shutdown {
                drop(nvml);
            } else {
                // Intentionally skip `nvmlShutdown()` when all detected NVIDIA GPUs are
                // suspended in D3cold so teardown/exit never wakes a sleeping dGPU.
                std::mem::forget(nvml);
            }
        }
        self.driver_version = None;
        self.last_init_failure = None;
        self.lib_missing = false;
        self.static_cache.clear();
        self.last_pcie_sample.clear();
    }
}

impl fmt::Debug for RealNvmlBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RealNvmlBackend")
            .field("nvml_loaded", &self.nvml.is_some())
            .field("driver_version", &self.driver_version)
            .finish_non_exhaustive()
    }
}

impl NvmlBackend for RealNvmlBackend {
    fn is_initialized(&self) -> bool {
        self.nvml.is_some()
    }

    fn ensure_init(&mut self) -> bool {
        if self.nvml.is_some() {
            return true;
        }
        if self.lib_missing {
            return false;
        }
        if let Some(failed_at) = self.last_init_failure
            && failed_at.elapsed() < INIT_RETRY_COOLDOWN
        {
            return false;
        }

        // Standard `Nvml::init()` is required because `NVML_INIT_FLAG_NO_ATTACH` prevents
        // subsequent `device_by_pci_bus_id` lookups (returning `NotFound` with count 0 on
        // Linux NVIDIA drivers). The pre-init sysfs RTD3 guard ensures `ensure_init()` is
        // never called while all detected NVIDIA GPUs are suspended in D3cold.
        match Nvml::init() {
            Ok(nvml) => {
                self.driver_version = nvml.sys_driver_version().ok();
                self.nvml = Some(nvml);
                self.last_init_failure = None;
                self.lib_missing = false;
                true
            }
            Err(NvmlError::LibloadingError(_)) => {
                self.lib_missing = true;
                self.last_init_failure = Some(Instant::now());
                false
            }
            Err(_) => {
                self.last_init_failure = Some(Instant::now());
                false
            }
        }
    }

    fn query_device(
        &mut self,
        pci_bus_id: &str,
        include_pcie: bool,
    ) -> Result<NvmlDeviceSample, BackendQueryError> {
        let Some(nvml) = self.nvml.as_ref() else {
            return Err(BackendQueryError::SessionInvalid);
        };
        let device = resolve_nvml_device(nvml, pci_bus_id)?;
        let mut session_invalid = false;

        if !self.static_cache.contains_key(pci_bus_id) {
            let mut info = CachedNvmlStatic::default();
            populate_static_nvml_info(&device, &mut info, &mut session_invalid);
            self.static_cache.insert(pci_bus_id.to_owned(), info);
        } else if let Some(static_info) = self.static_cache.get_mut(pci_bus_id) {
            populate_static_nvml_info(&device, static_info, &mut session_invalid);
        }
        let static_info = self.static_cache.get(pci_bus_id);

        let (gpu_util_percent, memory_util_percent) =
            tolerate_metric(device.utilization_rates(), &mut session_invalid)
                .map_or((None, None), |u| (Some(u.gpu), Some(u.memory)));
        // `nvml-wrapper` 0.13's `Device::memory_info()` already calls `nvmlDeviceGetMemoryInfo_v2`
        // (`nvmlMemory_v2_t` with `NVML_STRUCT_VERSION(Memory, 2)`) internally.
        let (vram_used_bytes, vram_total_bytes, vram_free_bytes) =
            tolerate_metric(device.memory_info(), &mut session_invalid)
                .map_or((None, None, None), |m| {
                    (Some(m.used), Some(m.total), Some(m.free))
                });

        #[allow(clippy::cast_precision_loss)]
        let temperature_celsius = tolerate_metric(
            device.temperature(TemperatureSensor::Gpu),
            &mut session_invalid,
        )
        .map(|c| c as f32);

        let power_limit_watts = tolerate_metric(
            device
                .enforced_power_limit()
                .or_else(|_| device.power_management_limit()),
            &mut session_invalid,
        )
        .map(milliwatts_to_watts);

        let fan_speed_percent = if static_info.and_then(|s| s.has_nvml_fan).unwrap_or(true) {
            tolerate_metric(device.fan_speed(0), &mut session_invalid)
        } else {
            None
        };

        let (pcie_send_counter, pcie_recv_counter) = sample_pcie_if_due(
            &mut self.last_pcie_sample,
            &device,
            pci_bus_id,
            include_pcie,
            &mut session_invalid,
        );

        let sample = NvmlDeviceSample {
            index: static_info.and_then(|s| s.index),
            raw_pci_bus_id: static_info.and_then(|s| s.raw_pci_bus_id.clone()),
            name: static_info.and_then(|s| s.name.clone()),
            uuid: static_info.and_then(|s| s.uuid.clone()),
            driver_version: self.driver_version.clone(),
            gpu_util_percent,
            memory_util_percent,
            encoder_util_percent: tolerate_metric(
                device.encoder_utilization(),
                &mut session_invalid,
            )
            .map(|u| u.utilization),
            decoder_util_percent: tolerate_metric(
                device.decoder_utilization(),
                &mut session_invalid,
            )
            .map(|u| u.utilization),
            vram_used_bytes,
            vram_total_bytes,
            vram_free_bytes,
            temperature_celsius,
            hotspot_temp_celsius: None,
            power_draw_watts: tolerate_metric(device.power_usage(), &mut session_invalid)
                .map(milliwatts_to_watts),
            power_limit_watts,
            graphics_clock_mhz: tolerate_metric(
                device.clock_info(Clock::Graphics),
                &mut session_invalid,
            ),
            memory_clock_mhz: tolerate_metric(
                device.clock_info(Clock::Memory),
                &mut session_invalid,
            ),
            sm_clock_mhz: tolerate_metric(device.clock_info(Clock::SM), &mut session_invalid),
            fan_speed_percent,
            pstate: tolerate_metric(device.performance_state(), &mut session_invalid)
                .and_then(performance_state_to_u8),
            pcie_tx_counter: pcie_send_counter,
            pcie_rx_counter: pcie_recv_counter,
            pcie_tx_kib_per_sec: None,
            pcie_rx_kib_per_sec: None,
            throttle_reasons: tolerate_metric(
                device.current_throttle_reasons(),
                &mut session_invalid,
            )
            .map(|reasons| reasons.bits()),
        };

        if session_invalid {
            return Err(BackendQueryError::SessionInvalid);
        }

        Ok(sample)
    }

    fn clear_device_state(&mut self, pci_bus_id: &str) {
        self.last_pcie_sample.remove(pci_bus_id);
    }

    fn reset(&mut self, allow_shutdown: bool) {
        self.release_nvml(allow_shutdown);
    }

    fn shutdown_on_drop(&mut self, allow_shutdown: bool) {
        self.release_nvml(allow_shutdown);
    }
}

/// Resolves an NVML [`nvml_wrapper::Device`] handle by canonical sysfs BDF, falling back to
/// NVML's 8-hex-digit domain form (`"00000000:02:00.0"`) when required.
fn resolve_nvml_device<'a>(
    nvml: &'a Nvml,
    pci_bus_id: &str,
) -> Result<nvml_wrapper::Device<'a>, BackendQueryError> {
    match nvml.device_by_pci_bus_id(pci_bus_id) {
        Ok(dev) => Ok(dev),
        Err(NvmlError::NotFound | NvmlError::InvalidArg) => {
            let Some(nvml_bdf) = format_nvml_pci_bdf(pci_bus_id) else {
                return Err(BackendQueryError::DeviceUnavailable);
            };
            nvml.device_by_pci_bus_id(nvml_bdf)
                .map_err(|err| classify_nvml_handle_error(&err))
        }
        Err(err) => Err(classify_nvml_handle_error(&err)),
    }
}

/// Lazily populates immutable per-session NVML identity fields on first query.
fn populate_static_nvml_info(
    device: &nvml_wrapper::Device<'_>,
    static_info: &mut CachedNvmlStatic,
    session_invalid: &mut bool,
) {
    if static_info.index.is_none() {
        static_info.index = tolerate_metric(device.index(), session_invalid);
    }
    if static_info.raw_pci_bus_id.is_none() {
        static_info.raw_pci_bus_id =
            tolerate_metric(device.pci_info(), session_invalid).map(|info| info.bus_id);
    }
    if static_info.name.is_none() {
        static_info.name = tolerate_metric(device.name(), session_invalid);
    }
    if static_info.uuid.is_none() {
        static_info.uuid = tolerate_metric(device.uuid(), session_invalid);
    }
    if static_info.has_nvml_fan.is_none() {
        // Laptop GPUs cooled by the host EC report `num_fans() == Ok(0)` (and `fan_speed(0)`
        // returns `InvalidArg` or `NotSupported`); skip `fan_speed(0)` when zero fans exist.
        static_info.has_nvml_fan = Some(!matches!(device.num_fans(), Ok(0)));
    }
}

/// Samples non-blocking `PCIe` byte counters only when `include_pcie` is enabled and the
/// 250 ms minimum window has elapsed; clears the timer when `include_pcie` is `false`.
fn sample_pcie_if_due(
    last_pcie_sample: &mut BTreeMap<String, Instant>,
    device: &nvml_wrapper::Device<'_>,
    pci_bus_id: &str,
    include_pcie: bool,
    session_invalid: &mut bool,
) -> (Option<PcieCounterReading>, Option<PcieCounterReading>) {
    if !include_pcie {
        last_pcie_sample.remove(pci_bus_id);
        return (None, None);
    }

    let now = Instant::now();
    let should_sample = last_pcie_sample
        .get(pci_bus_id)
        .is_none_or(|prev| now.saturating_duration_since(*prev) >= PCIE_COUNTER_MIN_INTERVAL);
    if !should_sample {
        return (None, None);
    }

    if let Some(slot) = last_pcie_sample.get_mut(pci_bus_id) {
        *slot = now;
    } else {
        last_pcie_sample.insert(pci_bus_id.to_owned(), now);
    }
    read_nonblocking_pcie_counters(device, session_invalid)
}

/// Queries cumulative `PCIe` TX/RX byte counters via non-blocking `nvmlDeviceGetFieldValues`.
fn read_nonblocking_pcie_counters(
    device: &nvml_wrapper::Device<'_>,
    session_invalid: &mut bool,
) -> (Option<PcieCounterReading>, Option<PcieCounterReading>) {
    const FIELDS: [FieldId; 2] = [
        FieldId(NVML_FI_DEV_PCIE_COUNT_TX_BYTES),
        FieldId(NVML_FI_DEV_PCIE_COUNT_RX_BYTES),
    ];

    let Some(samples) = tolerate_metric(device.field_values_for(&FIELDS), session_invalid) else {
        return (None, None);
    };

    let mut tx_counter = None;
    let mut rx_counter = None;

    for sample_res in samples {
        let Ok(sample) = sample_res else {
            continue;
        };
        let Ok(value) = sample.value else {
            continue;
        };
        let Some(bytes) = sample_value_to_pcie_counter(&value) else {
            continue;
        };
        let reading = PcieCounterReading {
            bytes,
            timestamp_us: sample.timestamp,
        };
        if sample.field.0 == NVML_FI_DEV_PCIE_COUNT_TX_BYTES {
            tx_counter = Some(reading);
        } else if sample.field.0 == NVML_FI_DEV_PCIE_COUNT_RX_BYTES {
            rx_counter = Some(reading);
        }
    }

    (tx_counter, rx_counter)
}

/// Converts an individual NVML metric call into `Option<T>`, tolerating `NotSupported` and
/// other per-metric failures while flagging session-fatal errors (driver reload / GPU lost).
fn tolerate_metric<T>(res: Result<T, NvmlError>, session_invalid: &mut bool) -> Option<T> {
    match res {
        Ok(val) => Some(val),
        Err(err) => {
            if is_session_fatal_nvml_error(&err) {
                *session_invalid = true;
            }
            None
        }
    }
}

/// Returns `true` for NVML errors indicating the session/driver needs teardown and re-init.
const fn is_session_fatal_nvml_error(err: &NvmlError) -> bool {
    matches!(
        err,
        NvmlError::Uninitialized
            | NvmlError::DriverNotLoaded
            | NvmlError::LibRmVersionMismatch
            | NvmlError::GpuLost
            | NvmlError::ResetRequired
    )
}

/// Maps NVML device-handle acquisition errors to session invalidation vs per-device skip.
const fn classify_nvml_handle_error(err: &NvmlError) -> BackendQueryError {
    if is_session_fatal_nvml_error(err) || matches!(err, NvmlError::OperatingSystem) {
        BackendQueryError::SessionInvalid
    } else {
        BackendQueryError::DeviceUnavailable
    }
}

/// Converts NVML milliwatts (`u32`) into Watts (`f32`).
fn milliwatts_to_watts(milliwatts: u32) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    {
        (f64::from(milliwatts) / 1_000.0) as f32
    }
}

/// Converts NVML [`PerformanceState`] (`P0`..=`P15`) to `u8`, returning `None` for `Unknown`.
const fn performance_state_to_u8(state: PerformanceState) -> Option<u8> {
    match state {
        PerformanceState::Zero => Some(0),
        PerformanceState::One => Some(1),
        PerformanceState::Two => Some(2),
        PerformanceState::Three => Some(3),
        PerformanceState::Four => Some(4),
        PerformanceState::Five => Some(5),
        PerformanceState::Six => Some(6),
        PerformanceState::Seven => Some(7),
        PerformanceState::Eight => Some(8),
        PerformanceState::Nine => Some(9),
        PerformanceState::Ten => Some(10),
        PerformanceState::Eleven => Some(11),
        PerformanceState::Twelve => Some(12),
        PerformanceState::Thirteen => Some(13),
        PerformanceState::Fourteen => Some(14),
        PerformanceState::Fifteen => Some(15),
        PerformanceState::Unknown => None,
    }
}

/// Stateful read-only NVIDIA GPU collector backed by dynamic `libnvidia-ml.so.1` loading.
///
/// Always checks `/sys/bus/pci/devices/<bdf>/power/runtime_status` BEFORE calling NVML;
/// any GPU reporting `"suspended"` or `"suspending"` returns cached identity metadata with
/// [`GpuPowerState::SuspendedD3`] without touching NVML. If all detected NVIDIA PCI GPUs
/// are suspended before initial `Nvml::init()`, NVML initialization itself is deferred so
/// Pulse never wakes a sleeping discrete GPU out of D3cold.
#[allow(clippy::struct_excessive_bools)]
pub struct NvmlGpuCollector {
    sys_root: PathBuf,
    backend: Box<dyn NvmlBackend>,
    pci_scanned: bool,
    pci_devices: Vec<PciNvidiaDevice>,
    cached_identities: BTreeMap<String, CachedGpuIdentity>,
    pcie_baselines: BTreeMap<String, PcieCounterBaseline>,
    rtd3_sleep_guard: bool,
    gpu_tab_active: bool,
    idle_backoff: BTreeMap<String, GpuIdleBackoffState>,
    last_all_suspended_d3: bool,
}

impl Drop for NvmlGpuCollector {
    fn drop(&mut self) {
        if self.backend.is_initialized() {
            let allow_shutdown = !self.all_detected_gpus_suspended_d3();
            self.backend.shutdown_on_drop(allow_shutdown);
        }
    }
}

impl fmt::Debug for NvmlGpuCollector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NvmlGpuCollector")
            .field("sys_root", &self.sys_root)
            .field("nvml_loaded", &self.backend.is_initialized())
            .field("pci_scanned", &self.pci_scanned)
            .field("pci_device_count", &self.pci_devices.len())
            .field("cached_identities_count", &self.cached_identities.len())
            .field("pcie_baselines_count", &self.pcie_baselines.len())
            .field("rtd3_sleep_guard", &self.rtd3_sleep_guard)
            .field("gpu_tab_active", &self.gpu_tab_active)
            .field("idle_backoff_count", &self.idle_backoff.len())
            .field("last_all_suspended_d3", &self.last_all_suspended_d3)
            .finish_non_exhaustive()
    }
}

impl Default for NvmlGpuCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl NvmlGpuCollector {
    /// Creates an NVML GPU collector targeting standard Linux `/sys`.
    pub fn new() -> Self {
        Self::with_sys_root("/sys")
    }

    /// Creates an NVML GPU collector targeting a custom `sys_root` directory for testing
    /// D3cold suspension gating without touching host `/sys`.
    pub fn with_sys_root(sys_root: impl Into<PathBuf>) -> Self {
        Self::with_backend(sys_root, Box::new(RealNvmlBackend::new()))
    }

    /// Internal constructor accepting a custom [`NvmlBackend`] (used by unit tests).
    fn with_backend(sys_root: impl Into<PathBuf>, backend: Box<dyn NvmlBackend>) -> Self {
        Self {
            sys_root: sys_root.into(),
            backend,
            pci_scanned: false,
            pci_devices: Vec::new(),
            cached_identities: BTreeMap::new(),
            pcie_baselines: BTreeMap::new(),
            rtd3_sleep_guard: true,
            gpu_tab_active: false,
            idle_backoff: BTreeMap::new(),
            last_all_suspended_d3: false,
        }
    }

    /// Forces a fresh scan of `<sys_root>/bus/pci/devices` on the next [`Self::poll`].
    pub fn rescan_devices(&mut self) {
        self.pci_scanned = false;
    }

    /// Returns whether the ADR 0003 RTD3 sleep guard (15s idle backoff) is enabled.
    pub const fn rtd3_sleep_guard(&self) -> bool {
        self.rtd3_sleep_guard
    }

    /// Enables or disables the ADR 0003 RTD3 sleep guard (15s idle backoff).
    pub fn set_rtd3_sleep_guard(&mut self, enabled: bool) {
        self.rtd3_sleep_guard = enabled;
        if !enabled {
            self.idle_backoff.clear();
        }
    }

    /// Returns whether the interactive GPU detail tab is currently active.
    pub const fn gpu_tab_active(&self) -> bool {
        self.gpu_tab_active
    }

    /// Updates whether the interactive GPU detail tab is currently active.
    ///
    /// Setting `active = true` immediately exits idle backoff so the GPU tab receives live
    /// NVML samples on the very next sweep.
    pub fn set_gpu_tab_active(&mut self, active: bool) {
        self.gpu_tab_active = active;
        if active {
            self.idle_backoff.clear();
        }
    }

    /// Returns `true` when at least one NVIDIA GPU is tracked and EVERY detected NVIDIA GPU
    /// is currently suspended/suspending in PCI D3 (checked live in sysfs, falling back to the
    /// last known D3 state if sysfs is momentarily gone).
    fn all_detected_gpus_suspended_d3(&self) -> bool {
        if self.pci_devices.is_empty() {
            return self.last_all_suspended_d3;
        }
        let mut saw_any = false;
        for dev in &self.pci_devices {
            match read_pci_runtime_status(&self.sys_root, &dev.sysfs_dir_name) {
                Ok(Rtd3Gate::SkipNvml(GpuPowerState::SuspendedD3)) => {
                    saw_any = true;
                }
                Ok(_) => return false,
                Err(DeviceGone) => return self.last_all_suspended_d3,
            }
        }
        saw_any
    }

    /// Polls all detected NVIDIA GPUs while strictly respecting PCI D3 runtime suspension.
    ///
    /// Skips uncached GSP `PCIe` byte-counter RPCs (`field_values_for`) so Hot-Tier closed-panel
    /// sweeps stay sub-100 µs even at 1 Hz. Call [`Self::poll_with_pcie`] with `true` when the
    /// GPU detail tab is open to include live `PCIe` TX/RX KiB/s throughput.
    pub fn poll(&mut self) -> Vec<NvidiaGpuSnapshot> {
        self.poll_with_pcie(false)
    }

    /// Polls all detected NVIDIA GPUs while respecting PCI D3 runtime suspension, optionally
    /// querying non-blocking `PCIe` byte-counter deltas (`NVML_FI_DEV_PCIE_COUNT_{TX,RX}_BYTES`)
    /// when `include_pcie` is `true`.
    pub fn poll_with_pcie(&mut self, include_pcie: bool) -> Vec<NvidiaGpuSnapshot> {
        self.poll_at(include_pcie, Instant::now())
    }

    /// Deterministic internal polling entry point parameterized by monotonic `now` for zero-sleep
    /// unit tests of ADR 0003 15-second idle backoff.
    pub(crate) fn poll_at(&mut self, include_pcie: bool, now: Instant) -> Vec<NvidiaGpuSnapshot> {
        if !self.pci_scanned {
            self.pci_devices = scan_pci_nvidia_gpus(&self.sys_root);
            self.pci_scanned = true;
        }

        if self.pci_devices.is_empty() {
            self.last_all_suspended_d3 = false;
            self.idle_backoff.clear();
            return Vec::new();
        }

        // Phase 1: Check PCI `power/runtime_status` for every discovered NVIDIA GPU using
        // stack-buffer `fd_reader::read_file_into` BEFORE touching NVML or calling `Nvml::init()`.
        let gates = collect_rtd3_gates(
            &self.sys_root,
            &mut self.pci_devices,
            &mut self.pcie_baselines,
            &mut self.idle_backoff,
        );
        if self.pci_devices.is_empty() {
            self.last_all_suspended_d3 = false;
            return Vec::new();
        }

        self.last_all_suspended_d3 = gates
            .iter()
            .all(|gate| matches!(gate, Rtd3Gate::SkipNvml(GpuPowerState::SuspendedD3)));

        let any_active = gates
            .iter()
            .any(|gate| matches!(gate, Rtd3Gate::AllowQuery(_)));

        // Pre-init RTD3 sleep guard: if EVERY detected NVIDIA GPU is suspended/transitioning,
        // emit SuspendedD3/Transitioning snapshots immediately WITHOUT calling `Nvml::init()`.
        if !any_active {
            return self.handle_all_suspended(&gates);
        }

        let backoff_enabled = self.rtd3_sleep_guard && !self.gpu_tab_active;
        if !backoff_enabled {
            self.idle_backoff.clear();
        }

        let needs_nvml_query = self
            .pci_devices
            .iter()
            .zip(gates.iter())
            .any(|(dev, gate)| match *gate {
                // Only apply ADR 0003 15s idle backoff to GPUs with active PCI runtime PM
                // (`power_state == Active`); desktop PCIe GPUs with `runtime_status == "unsupported"`
                // (`Unknown`) never enter D3cold and should always poll live.
                Rtd3Gate::AllowQuery(power_state) => {
                    let device_backoff = backoff_enabled && power_state == GpuPowerState::Active;
                    !should_serve_idle_cached(
                        &self.idle_backoff,
                        &dev.pci_bus_id,
                        device_backoff,
                        now,
                    )
                }
                Rtd3Gate::SkipNvml(_) => false,
            });

        // Lazily initialize NVML only when at least one active GPU actually needs a live query.
        if needs_nvml_query && !self.backend.ensure_init() {
            return Vec::new();
        }

        if !include_pcie {
            self.pcie_baselines.clear();
        }

        // Phase 2: Query NVML ONLY for active GPUs not currently in ADR 0003 idle backoff.
        let mut snapshots = Vec::with_capacity(self.pci_devices.len());
        let mut session_invalidated = false;

        for (pci_idx, gate) in gates.into_iter().enumerate() {
            let pci_bus_id = self.pci_devices[pci_idx].pci_bus_id.clone();
            match gate {
                Rtd3Gate::SkipNvml(state) => {
                    self.backend.clear_device_state(&pci_bus_id);
                    self.pcie_baselines.remove(&pci_bus_id);
                    self.idle_backoff.remove(&pci_bus_id);
                    snapshots.push(build_skipped_snapshot(
                        &self.cached_identities,
                        pci_idx,
                        &pci_bus_id,
                        state,
                    ));
                }
                Rtd3Gate::AllowQuery(power_state) => {
                    let device_backoff = backoff_enabled && power_state == GpuPowerState::Active;
                    if let Some(snap) = self.poll_active_device(
                        pci_idx,
                        &pci_bus_id,
                        power_state,
                        include_pcie,
                        device_backoff,
                        now,
                        &mut session_invalidated,
                    ) {
                        snapshots.push(snap);
                    }
                }
            }
        }

        if session_invalidated {
            self.pci_scanned = false;
        }

        snapshots
    }

    #[allow(clippy::too_many_arguments)]
    fn poll_active_device(
        &mut self,
        pci_idx: usize,
        pci_bus_id: &str,
        power_state: GpuPowerState,
        include_pcie: bool,
        backoff_enabled: bool,
        now: Instant,
        session_invalidated: &mut bool,
    ) -> Option<NvidiaGpuSnapshot> {
        if let Some(cached) =
            self.cached_idle_snapshot(pci_bus_id, power_state, include_pcie, backoff_enabled, now)
        {
            return Some(cached);
        }

        if *session_invalidated {
            return None;
        }
        match self.backend.query_device(pci_bus_id, include_pcie) {
            Ok(sample) => {
                let snap = merge_active_sample(
                    &mut self.cached_identities,
                    &mut self.pcie_baselines,
                    pci_idx,
                    pci_bus_id,
                    power_state,
                    include_pcie,
                    sample,
                );
                if backoff_enabled {
                    record_idle_backoff_sample(&mut self.idle_backoff, pci_bus_id, &snap, now);
                }
                Some(snap)
            }
            Err(BackendQueryError::SessionInvalid) => {
                let allow_shutdown = !self.all_detected_gpus_suspended_d3();
                self.backend.reset(allow_shutdown);
                self.pcie_baselines.clear();
                self.idle_backoff.clear();
                *session_invalidated = true;
                None
            }
            Err(BackendQueryError::DeviceUnavailable) => {
                self.idle_backoff.remove(pci_bus_id);
                None
            }
        }
    }

    fn handle_all_suspended(&mut self, gates: &[Rtd3Gate]) -> Vec<NvidiaGpuSnapshot> {
        for dev in &self.pci_devices {
            self.backend.clear_device_state(&dev.pci_bus_id);
        }
        self.pcie_baselines.clear();
        self.idle_backoff.clear();
        self.pci_devices
            .iter()
            .zip(gates.iter().copied())
            .enumerate()
            .map(|(pci_idx, (dev, gate))| {
                let state = match gate {
                    Rtd3Gate::SkipNvml(state) | Rtd3Gate::AllowQuery(state) => state,
                };
                build_skipped_snapshot(&self.cached_identities, pci_idx, &dev.pci_bus_id, state)
            })
            .collect()
    }

    fn cached_idle_snapshot(
        &self,
        pci_bus_id: &str,
        power_state: GpuPowerState,
        include_pcie: bool,
        backoff_enabled: bool,
        now: Instant,
    ) -> Option<NvidiaGpuSnapshot> {
        if !should_serve_idle_cached(&self.idle_backoff, pci_bus_id, backoff_enabled, now) {
            return None;
        }
        let mut cached = self.idle_backoff.get(pci_bus_id)?.cached_snapshot.clone()?;
        cached.power_state = power_state;
        if !include_pcie {
            cached.pcie_tx_kib_per_sec = None;
            cached.pcie_rx_kib_per_sec = None;
        }
        Some(cached)
    }
}

fn record_idle_backoff_sample(
    idle_backoff: &mut BTreeMap<String, GpuIdleBackoffState>,
    pci_bus_id: &str,
    snap: &NvidiaGpuSnapshot,
    now: Instant,
) {
    let state = idle_backoff.entry(pci_bus_id.to_owned()).or_default();
    if snap.gpu_util_percent == Some(0) {
        state.consecutive_zero_samples = state
            .consecutive_zero_samples
            .saturating_add(1)
            .min(IDLE_BACKOFF_THRESHOLD);
        state.last_nvml_query_at = Some(now);
        state.cached_snapshot = Some(snap.clone());
    } else {
        state.consecutive_zero_samples = 0;
        state.last_nvml_query_at = Some(now);
        state.cached_snapshot = None;
    }
}

/// Returns `true` when `pci_bus_id` is in ADR 0003 idle backoff and can serve its cached active
/// snapshot without issuing an NVML RPC at `now`.
fn should_serve_idle_cached(
    idle_backoff: &BTreeMap<String, GpuIdleBackoffState>,
    pci_bus_id: &str,
    backoff_enabled: bool,
    now: Instant,
) -> bool {
    if !backoff_enabled {
        return false;
    }
    let Some(state) = idle_backoff.get(pci_bus_id) else {
        return false;
    };
    state.consecutive_zero_samples >= IDLE_BACKOFF_THRESHOLD
        && state.cached_snapshot.is_some()
        && state
            .last_nvml_query_at
            .is_some_and(|last| now.saturating_duration_since(last) < IDLE_BACKOFF_INTERVAL)
}

/// Evaluates PCI `power/runtime_status` for all cached NVIDIA GPUs, rescanning PCI topology
/// once if any cached device directory disappeared (e.g. eGPU hot-unplug).
fn collect_rtd3_gates(
    sys_root: &Path,
    pci_devices: &mut Vec<PciNvidiaDevice>,
    pcie_baselines: &mut BTreeMap<String, PcieCounterBaseline>,
    idle_backoff: &mut BTreeMap<String, GpuIdleBackoffState>,
) -> Vec<Rtd3Gate> {
    let mut gates = Vec::with_capacity(pci_devices.len());
    let mut needs_rescan = false;

    for dev in pci_devices.iter() {
        if let Ok(gate) = read_pci_runtime_status(sys_root, &dev.sysfs_dir_name) {
            gates.push(gate);
        } else {
            needs_rescan = true;
            break;
        }
    }

    if needs_rescan {
        *pci_devices = scan_pci_nvidia_gpus(sys_root);
        pcie_baselines.clear();
        idle_backoff.clear();
        gates.clear();
        for dev in pci_devices.iter() {
            let gate = read_pci_runtime_status(sys_root, &dev.sysfs_dir_name)
                .unwrap_or(Rtd3Gate::AllowQuery(GpuPowerState::Unknown));
            gates.push(gate);
        }
    }

    gates
}

fn build_skipped_snapshot(
    cached_identities: &BTreeMap<String, CachedGpuIdentity>,
    pci_idx: usize,
    pci_bus_id: &str,
    power_state: GpuPowerState,
) -> NvidiaGpuSnapshot {
    let fallback_index = u32::try_from(pci_idx).unwrap_or(u32::MAX);
    let cached = cached_identities.get(pci_bus_id);

    NvidiaGpuSnapshot {
        index: cached.and_then(|c| c.index).unwrap_or(fallback_index),
        pci_bus_id: pci_bus_id.to_owned(),
        name: cached
            .and_then(|c| c.name.clone())
            .unwrap_or_else(|| DEFAULT_SUSPENDED_GPU_NAME.to_owned()),
        uuid: cached.and_then(|c| c.uuid.clone()),
        driver_version: cached.and_then(|c| c.driver_version.clone()),
        power_state,
        vram_total_bytes: cached.and_then(|c| c.vram_total_bytes),
        ..NvidiaGpuSnapshot::default()
    }
}

fn merge_active_sample(
    cached_identities: &mut BTreeMap<String, CachedGpuIdentity>,
    pcie_baselines: &mut BTreeMap<String, PcieCounterBaseline>,
    pci_idx: usize,
    sysfs_pci_bus_id: &str,
    power_state: GpuPowerState,
    include_pcie: bool,
    sample: NvmlDeviceSample,
) -> NvidiaGpuSnapshot {
    let fallback_index = u32::try_from(pci_idx).unwrap_or(u32::MAX);
    let canonical_bdf = sample
        .raw_pci_bus_id
        .as_deref()
        .and_then(normalize_pci_bdf)
        .unwrap_or_else(|| sysfs_pci_bus_id.to_owned());

    if !cached_identities.contains_key(sysfs_pci_bus_id) {
        cached_identities.insert(sysfs_pci_bus_id.to_owned(), CachedGpuIdentity::default());
    }
    if let Some(cached) = cached_identities.get_mut(sysfs_pci_bus_id) {
        if let Some(idx) = sample.index {
            cached.index = Some(idx);
        }
        if let Some(ref name) = sample.name
            && !name.is_empty()
        {
            cached.name = Some(name.clone());
        }
        if let Some(ref uuid) = sample.uuid
            && !uuid.is_empty()
        {
            cached.uuid = Some(uuid.clone());
        }
        if let Some(ref drv) = sample.driver_version
            && !drv.is_empty()
        {
            cached.driver_version = Some(drv.clone());
        }
        if let Some(total) = sample.vram_total_bytes {
            cached.vram_total_bytes = Some(total);
        }
    }
    let cached = cached_identities.get(sysfs_pci_bus_id);

    let (pcie_send_kib, pcie_recv_kib) =
        update_pcie_rates(pcie_baselines, sysfs_pci_bus_id, include_pcie, &sample);

    NvidiaGpuSnapshot {
        index: sample
            .index
            .or_else(|| cached.and_then(|c| c.index))
            .unwrap_or(fallback_index),
        pci_bus_id: canonical_bdf,
        name: sample
            .name
            .filter(|n| !n.is_empty())
            .or_else(|| cached.and_then(|c| c.name.clone()))
            .unwrap_or_else(|| DEFAULT_SUSPENDED_GPU_NAME.to_owned()),
        uuid: sample.uuid.or_else(|| cached.and_then(|c| c.uuid.clone())),
        driver_version: sample
            .driver_version
            .or_else(|| cached.and_then(|c| c.driver_version.clone())),
        power_state,
        gpu_util_percent: sample.gpu_util_percent,
        memory_util_percent: sample.memory_util_percent,
        encoder_util_percent: sample.encoder_util_percent,
        decoder_util_percent: sample.decoder_util_percent,
        vram_used_bytes: sample.vram_used_bytes,
        vram_total_bytes: sample
            .vram_total_bytes
            .or_else(|| cached.and_then(|c| c.vram_total_bytes)),
        vram_free_bytes: sample.vram_free_bytes,
        temperature_celsius: sample.temperature_celsius,
        hotspot_temp_celsius: sample.hotspot_temp_celsius,
        power_draw_watts: sanitize_power_draw_watts(
            sample.power_draw_watts,
            sample.power_limit_watts,
        ),
        power_limit_watts: sample.power_limit_watts,
        graphics_clock_mhz: sample.graphics_clock_mhz,
        memory_clock_mhz: sample.memory_clock_mhz,
        sm_clock_mhz: sample.sm_clock_mhz,
        fan_speed_percent: sample.fan_speed_percent,
        pstate: sample.pstate,
        pcie_tx_kib_per_sec: pcie_send_kib,
        pcie_rx_kib_per_sec: pcie_recv_kib,
        throttle_reasons: sample.throttle_reasons,
    }
}

/// Computes and caches non-blocking `PCIe` TX/RX KiB/s rates without steady-state map allocations.
fn update_pcie_rates(
    pcie_baselines: &mut BTreeMap<String, PcieCounterBaseline>,
    sysfs_pci_bus_id: &str,
    include_pcie: bool,
    sample: &NvmlDeviceSample,
) -> (Option<u32>, Option<u32>) {
    if !include_pcie {
        return (sample.pcie_tx_kib_per_sec, sample.pcie_rx_kib_per_sec);
    }
    if !pcie_baselines.contains_key(sysfs_pci_bus_id) {
        pcie_baselines.insert(sysfs_pci_bus_id.to_owned(), PcieCounterBaseline::default());
    }
    let Some(baseline) = pcie_baselines.get_mut(sysfs_pci_bus_id) else {
        return (sample.pcie_tx_kib_per_sec, sample.pcie_rx_kib_per_sec);
    };

    let send = sample.pcie_tx_kib_per_sec.or_else(|| {
        if let Some(curr) = sample.pcie_tx_counter {
            let rate = baseline
                .tx
                .and_then(|prev| compute_pcie_kib_per_sec(prev, curr));
            baseline.tx = Some(curr);
            baseline.last_tx_kib = rate;
            rate
        } else {
            baseline.last_tx_kib
        }
    });
    let recv = sample.pcie_rx_kib_per_sec.or_else(|| {
        if let Some(curr) = sample.pcie_rx_counter {
            let rate = baseline
                .rx
                .and_then(|prev| compute_pcie_kib_per_sec(prev, curr));
            baseline.rx = Some(curr);
            baseline.last_rx_kib = rate;
            rate
        } else {
            baseline.last_rx_kib
        }
    });
    (send, recv)
}

/// Sentinel indicating a cached PCI device directory disappeared (e.g. eGPU hot-unplug).
#[derive(Debug, Clone, Copy)]
struct DeviceGone;

/// Reads `<sys_root>/bus/pci/devices/<dir>/power/runtime_status` via a stack-buffered
/// `fd_reader::read_file_into` call (zero per-tick heap allocations for file content).
fn read_pci_runtime_status(sys_root: &Path, sysfs_dir_name: &str) -> Result<Rtd3Gate, DeviceGone> {
    let dev_dir = sys_root.join("bus/pci/devices").join(sysfs_dir_name);
    let status_path = dev_dir.join("power/runtime_status");
    let mut buf = [0_u8; 64];

    match fd_reader::read_file_into(&status_path, &mut buf) {
        Ok(bytes) => match std::str::from_utf8(bytes) {
            Ok(raw) => Ok(evaluate_runtime_status(raw)),
            Err(_) => Ok(Rtd3Gate::AllowQuery(GpuPowerState::Unknown)),
        },
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            if dev_dir.exists() {
                // PCI device exists, but kernel/platform exposes no runtime PM status file.
                Ok(Rtd3Gate::AllowQuery(GpuPowerState::Unknown))
            } else {
                Err(DeviceGone)
            }
        }
        Err(_) => Ok(Rtd3Gate::AllowQuery(GpuPowerState::Unknown)),
    }
}

/// Reads a hexadecimal sysfs integer (such as PCI `vendor` or `class`) into a caller stack buffer.
fn read_sysfs_hex_u64(path: &Path, buf: &mut [u8]) -> Option<u64> {
    let bytes = fd_reader::read_file_into(path, buf).ok()?;
    fd_reader::parse_hex_u64_ascii(bytes)
}

/// Scans `<sys_root>/bus/pci/devices/*` for NVIDIA display/3D PCI controllers
/// (`vendor == 0x10de`, PCI base class `0x03xxxx`), returning them sorted by canonical BDF.
fn scan_pci_nvidia_gpus(sys_root: &Path) -> Vec<PciNvidiaDevice> {
    let devices_dir = sys_root.join("bus/pci/devices");
    let Ok(entries) = fs::read_dir(&devices_dir) else {
        return Vec::new();
    };

    let mut found = Vec::new();
    let mut buf = [0_u8; 64];

    for entry in entries.flatten() {
        let raw_name = entry.file_name();
        let Some(dir_name) = raw_name.to_str() else {
            continue;
        };
        let Some(pci_bus_id) = normalize_pci_bdf(dir_name) else {
            continue;
        };

        let dev_path = entry.path();
        let Some(vendor) = read_sysfs_hex_u64(&dev_path.join("vendor"), &mut buf) else {
            continue;
        };
        if vendor != PCI_VENDOR_NVIDIA {
            continue;
        }

        let Some(class_code) = read_sysfs_hex_u64(&dev_path.join("class"), &mut buf) else {
            continue;
        };
        if (class_code >> 16) != PCI_CLASS_DISPLAY {
            continue;
        }

        // If a driver symlink exists and explicitly points to a non-NVIDIA kernel driver
        // (e.g. `nouveau`, `vfio-pci`), skip it so DRM/other subsystems own that device.
        if let Ok(driver_target) = fs::read_link(dev_path.join("driver"))
            && let Some(driver_name) = driver_target.file_name().and_then(|n| n.to_str())
            && driver_name != "nvidia"
        {
            continue;
        }

        found.push(PciNvidiaDevice {
            pci_bus_id,
            sysfs_dir_name: dir_name.to_owned(),
        });
    }

    found.sort_by(|a, b| a.pci_bus_id.cmp(&b.pci_bus_id));
    found
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::*;

    #[derive(Debug, Default)]
    struct MockCounters {
        init_calls: AtomicUsize,
        query_calls: AtomicUsize,
        pcie_query_calls: AtomicUsize,
        reset_calls: AtomicUsize,
        nvml_shutdown_calls: AtomicUsize,
        safe_forget_calls: AtomicUsize,
        fail_init: AtomicBool,
        fail_session_once: AtomicBool,
    }

    #[derive(Debug)]
    struct MockNvmlBackend {
        initialized: bool,
        counters: Arc<MockCounters>,
        samples: BTreeMap<String, Vec<NvmlDeviceSample>>,
        sample_cursors: BTreeMap<String, usize>,
    }

    impl MockNvmlBackend {
        fn new(counters: Arc<MockCounters>) -> Self {
            Self {
                initialized: false,
                counters,
                samples: BTreeMap::new(),
                sample_cursors: BTreeMap::new(),
            }
        }

        fn with_sample(mut self, bdf: &str, sample: NvmlDeviceSample) -> Self {
            self.samples.insert(bdf.to_owned(), vec![sample]);
            self
        }

        fn with_sample_sequence(mut self, bdf: &str, samples: Vec<NvmlDeviceSample>) -> Self {
            self.samples.insert(bdf.to_owned(), samples);
            self
        }
    }

    impl NvmlBackend for MockNvmlBackend {
        fn is_initialized(&self) -> bool {
            self.initialized
        }

        fn ensure_init(&mut self) -> bool {
            if self.initialized {
                return true;
            }
            self.counters.init_calls.fetch_add(1, Ordering::SeqCst);
            if self.counters.fail_init.load(Ordering::SeqCst) {
                return false;
            }
            self.initialized = true;
            true
        }

        fn query_device(
            &mut self,
            pci_bus_id: &str,
            include_pcie: bool,
        ) -> Result<NvmlDeviceSample, BackendQueryError> {
            self.counters.query_calls.fetch_add(1, Ordering::SeqCst);
            if include_pcie {
                self.counters
                    .pcie_query_calls
                    .fetch_add(1, Ordering::SeqCst);
            }
            if self
                .counters
                .fail_session_once
                .swap(false, Ordering::SeqCst)
            {
                return Err(BackendQueryError::SessionInvalid);
            }
            let Some(seq) = self.samples.get(pci_bus_id) else {
                return Err(BackendQueryError::DeviceUnavailable);
            };
            if seq.is_empty() {
                return Err(BackendQueryError::DeviceUnavailable);
            }
            let cursor = self
                .sample_cursors
                .entry(pci_bus_id.to_owned())
                .or_insert(0);
            let idx = (*cursor).min(seq.len() - 1);
            *cursor = cursor.saturating_add(1);
            let mut sample = seq[idx].clone();
            if !include_pcie {
                sample.pcie_tx_counter = None;
                sample.pcie_rx_counter = None;
            }
            Ok(sample)
        }

        fn reset(&mut self, allow_shutdown: bool) {
            self.counters.reset_calls.fetch_add(1, Ordering::SeqCst);
            if self.initialized {
                if allow_shutdown {
                    self.counters
                        .nvml_shutdown_calls
                        .fetch_add(1, Ordering::SeqCst);
                } else {
                    self.counters
                        .safe_forget_calls
                        .fetch_add(1, Ordering::SeqCst);
                }
            }
            self.initialized = false;
        }

        fn shutdown_on_drop(&mut self, allow_shutdown: bool) {
            if self.initialized {
                if allow_shutdown {
                    self.counters
                        .nvml_shutdown_calls
                        .fetch_add(1, Ordering::SeqCst);
                } else {
                    self.counters
                        .safe_forget_calls
                        .fetch_add(1, Ordering::SeqCst);
                }
            }
            self.initialized = false;
        }
    }

    fn write_mock_pci_device(
        sys_root: &Path,
        bdf: &str,
        vendor: &str,
        class: &str,
        runtime_status: Option<&str>,
    ) {
        let dev_dir = sys_root.join("bus/pci/devices").join(bdf);
        fs::create_dir_all(&dev_dir).expect("create pci device dir");
        fs::write(dev_dir.join("vendor"), vendor).expect("write vendor");
        fs::write(dev_dir.join("class"), class).expect("write class");
        if let Some(status) = runtime_status {
            let power_dir = dev_dir.join("power");
            fs::create_dir_all(&power_dir).expect("create power dir");
            fs::write(power_dir.join("runtime_status"), status).expect("write runtime_status");
        }
    }

    fn set_mock_runtime_status(sys_root: &Path, bdf: &str, status: &str) {
        let power_dir = sys_root.join("bus/pci/devices").join(bdf).join("power");
        fs::create_dir_all(&power_dir).expect("create power dir");
        fs::write(power_dir.join("runtime_status"), status).expect("update runtime_status");
    }

    fn sample_rtx_5090_laptop() -> NvmlDeviceSample {
        NvmlDeviceSample {
            index: Some(0),
            raw_pci_bus_id: Some("00000000:02:00.0".to_owned()),
            name: Some("NVIDIA GeForce RTX 5090 Laptop GPU".to_owned()),
            uuid: Some("GPU-12345678-aaaa-bbbb-cccc-1234567890ab".to_owned()),
            driver_version: Some("595.104.02".to_owned()),
            gpu_util_percent: Some(37),
            memory_util_percent: Some(19),
            encoder_util_percent: Some(4),
            decoder_util_percent: Some(0),
            vram_used_bytes: Some(2_147_483_648),
            vram_total_bytes: Some(25_651_314_688),
            vram_free_bytes: Some(23_503_831_040),
            temperature_celsius: Some(54.0),
            hotspot_temp_celsius: None,
            power_draw_watts: Some(42.5),
            power_limit_watts: Some(150.0),
            graphics_clock_mhz: Some(2115),
            memory_clock_mhz: Some(14001),
            sm_clock_mhz: Some(2115),
            fan_speed_percent: None, // Laptop EC fans -> unsupported on NVML
            pstate: Some(0),
            pcie_tx_counter: None,
            pcie_rx_counter: None,
            pcie_tx_kib_per_sec: Some(12_800),
            pcie_rx_kib_per_sec: Some(6_400),
            throttle_reasons: Some(0x0000_0000_0000_0001),
        }
    }

    #[test]
    fn normalizes_nvml_and_sysfs_pci_bdfs_including_nonzero_domains() {
        assert_eq!(
            normalize_pci_bdf("00000000:02:00.0"),
            Some("0000:02:00.0".to_owned())
        );
        assert_eq!(
            normalize_pci_bdf("0000:02:00.0\n"),
            Some("0000:02:00.0".to_owned())
        );
        assert_eq!(
            normalize_pci_bdf("00000001:0A:1F.3"),
            Some("0001:0a:1f.3".to_owned())
        );
        assert_eq!(
            normalize_pci_bdf("0000ABCD:FF:00.7"),
            Some("abcd:ff:00.7".to_owned())
        );
        // Extended 32-bit PCI domains (> 0xffff) preserve significant upper hex digits.
        assert_eq!(
            normalize_pci_bdf("00010000:02:00.0"),
            Some("10000:02:00.0".to_owned())
        );
        assert_eq!(
            format_nvml_pci_bdf("0000:02:00.0"),
            Some("00000000:02:00.0".to_owned())
        );
        assert_eq!(
            format_nvml_pci_bdf("0001:0a:1f.3"),
            Some("00000001:0a:1f.3".to_owned())
        );

        // Malformed or out-of-range PCI BDFs return None without panicking.
        assert_eq!(normalize_pci_bdf(""), None);
        assert_eq!(normalize_pci_bdf("0000:02:00"), None);
        assert_eq!(normalize_pci_bdf("0000:02:00.8"), None); // function > 7
        assert_eq!(normalize_pci_bdf("0000:02:20.0"), None); // device > 31
        assert_eq!(normalize_pci_bdf("000000000:02:00.0"), None); // 9-digit domain
        assert_eq!(normalize_pci_bdf("zzzz:02:00.0"), None);
        assert_eq!(normalize_pci_bdf("0000:02:00.0:extra"), None);
    }

    #[test]
    fn rtd3_suspended_before_init_invokes_zero_nvml_calls() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("suspended\n"),
        );
        // Companion NVIDIA HDA audio function (class 0x040300) must be ignored.
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.1",
            "0x10de\n",
            "0x040300\n",
            Some("active\n"),
        );

        let counters = Arc::new(MockCounters::default());
        let backend = MockNvmlBackend::new(Arc::clone(&counters));
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        let gpus = collector.poll();
        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].index, 0);
        assert_eq!(gpus[0].pci_bus_id, "0000:02:00.0");
        assert_eq!(gpus[0].power_state, GpuPowerState::SuspendedD3);
        assert_eq!(gpus[0].name, DEFAULT_SUSPENDED_GPU_NAME);
        assert!(gpus[0].temperature_celsius.is_none());
        assert!(gpus[0].gpu_util_percent.is_none());
        assert!(gpus[0].power_draw_watts.is_none());
        assert!(gpus[0].vram_used_bytes.is_none());

        // Strictly ZERO NVML init or device query calls!
        assert_eq!(counters.init_calls.load(Ordering::SeqCst), 0);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn rtd3_suspending_returns_suspended_d3_with_zero_nvml_calls() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030200\n", // 3D controller (common for Optimus dGPUs)
            Some("suspending\n"),
        );

        let counters = Arc::new(MockCounters::default());
        let backend = MockNvmlBackend::new(Arc::clone(&counters));
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        let gpus = collector.poll();
        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].pci_bus_id, "0000:02:00.0");
        assert_eq!(gpus[0].power_state, GpuPowerState::SuspendedD3);
        assert_eq!(counters.init_calls.load(Ordering::SeqCst), 0);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn active_to_suspended_transition_preserves_cached_identity_and_stops_nvml_queries() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );

        let counters = Arc::new(MockCounters::default());
        let backend = MockNvmlBackend::new(Arc::clone(&counters))
            .with_sample("0000:02:00.0", sample_rtx_5090_laptop());
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        // Poll 1: GPU is active -> initializes NVML and collects full telemetry.
        let active = collector.poll();
        assert_eq!(active.len(), 1);
        assert_eq!(counters.init_calls.load(Ordering::SeqCst), 1);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 1);
        assert_eq!(active[0].power_state, GpuPowerState::Active);
        assert_eq!(active[0].pci_bus_id, "0000:02:00.0");
        assert_eq!(active[0].name, "NVIDIA GeForce RTX 5090 Laptop GPU");
        assert_eq!(active[0].gpu_util_percent, Some(37));
        assert_eq!(active[0].memory_util_percent, Some(19));
        assert_eq!(active[0].encoder_util_percent, Some(4));
        assert_eq!(active[0].decoder_util_percent, Some(0));
        assert_eq!(active[0].vram_total_bytes, Some(25_651_314_688));
        assert_eq!(active[0].temperature_celsius, Some(54.0));
        assert_eq!(active[0].power_draw_watts, Some(42.5));
        assert_eq!(active[0].power_limit_watts, Some(150.0));
        assert_eq!(active[0].graphics_clock_mhz, Some(2115));
        assert_eq!(active[0].memory_clock_mhz, Some(14001));
        assert_eq!(active[0].sm_clock_mhz, Some(2115));
        assert_eq!(active[0].fan_speed_percent, None);
        assert_eq!(active[0].pstate, Some(0));
        assert_eq!(active[0].pcie_tx_kib_per_sec, Some(12_800));
        assert_eq!(active[0].pcie_rx_kib_per_sec, Some(6_400));
        assert_eq!(active[0].throttle_reasons, Some(1));

        // Poll 2: GPU enters D3cold -> ZERO additional NVML queries, cached identity preserved!
        set_mock_runtime_status(dir.path(), "0000:02:00.0", "suspended\n");
        let suspended = collector.poll();
        assert_eq!(suspended.len(), 1);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 1);
        assert_eq!(suspended[0].index, 0);
        assert_eq!(suspended[0].pci_bus_id, "0000:02:00.0");
        assert_eq!(suspended[0].name, "NVIDIA GeForce RTX 5090 Laptop GPU");
        assert_eq!(
            suspended[0].uuid.as_deref(),
            Some("GPU-12345678-aaaa-bbbb-cccc-1234567890ab")
        );
        assert_eq!(suspended[0].driver_version.as_deref(), Some("595.104.02"));
        assert_eq!(suspended[0].vram_total_bytes, Some(25_651_314_688));
        assert_eq!(suspended[0].power_state, GpuPowerState::SuspendedD3);
        // All dynamic fields must be cleared to None while suspended.
        assert!(suspended[0].gpu_util_percent.is_none());
        assert!(suspended[0].memory_util_percent.is_none());
        assert!(suspended[0].vram_used_bytes.is_none());
        assert!(suspended[0].vram_free_bytes.is_none());
        assert!(suspended[0].temperature_celsius.is_none());
        assert!(suspended[0].power_draw_watts.is_none());
        assert!(suspended[0].graphics_clock_mhz.is_none());
        assert!(suspended[0].pstate.is_none());
    }

    #[test]
    fn active_vs_unsupported_and_missing_runtime_status_parsing() {
        assert_eq!(
            evaluate_runtime_status("active\n"),
            Rtd3Gate::AllowQuery(GpuPowerState::Active)
        );
        assert_eq!(
            evaluate_runtime_status("suspended\n"),
            Rtd3Gate::SkipNvml(GpuPowerState::SuspendedD3)
        );
        assert_eq!(
            evaluate_runtime_status("suspending\n"),
            Rtd3Gate::SkipNvml(GpuPowerState::SuspendedD3)
        );
        assert_eq!(
            evaluate_runtime_status("resuming\n"),
            Rtd3Gate::SkipNvml(GpuPowerState::Transitioning)
        );
        assert_eq!(
            evaluate_runtime_status("unsupported\n"),
            Rtd3Gate::AllowQuery(GpuPowerState::Unknown)
        );
        assert_eq!(
            evaluate_runtime_status("  \n"),
            Rtd3Gate::AllowQuery(GpuPowerState::Unknown)
        );

        // End-to-end: desktop GPU with runtime_status == "unsupported" still queries NVML.
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:01:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("unsupported\n"),
        );
        let counters = Arc::new(MockCounters::default());
        let mut desktop_sample = sample_rtx_5090_laptop();
        desktop_sample.raw_pci_bus_id = Some("00000000:01:00.0".to_owned());
        desktop_sample.fan_speed_percent = Some(45);
        let backend =
            MockNvmlBackend::new(Arc::clone(&counters)).with_sample("0000:01:00.0", desktop_sample);
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        let gpus = collector.poll();
        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].power_state, GpuPowerState::Unknown);
        assert_eq!(gpus[0].fan_speed_percent, Some(45));
        assert_eq!(gpus[0].temperature_celsius, Some(54.0));
        assert_eq!(counters.init_calls.load(Ordering::SeqCst), 1);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn multi_gpu_queries_only_active_gpu_and_skips_suspended_sibling() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:01:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030200\n",
            Some("suspended\n"),
        );

        let counters = Arc::new(MockCounters::default());
        let mut active_sample = sample_rtx_5090_laptop();
        active_sample.raw_pci_bus_id = Some("00000000:01:00.0".to_owned());
        let backend =
            MockNvmlBackend::new(Arc::clone(&counters)).with_sample("0000:01:00.0", active_sample);
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        let gpus = collector.poll();
        assert_eq!(gpus.len(), 2);
        assert_eq!(gpus[0].pci_bus_id, "0000:01:00.0");
        assert_eq!(gpus[0].power_state, GpuPowerState::Active);
        assert_eq!(gpus[0].temperature_celsius, Some(54.0));
        assert_eq!(gpus[1].pci_bus_id, "0000:02:00.0");
        assert_eq!(gpus[1].power_state, GpuPowerState::SuspendedD3);
        assert!(gpus[1].temperature_celsius.is_none());
        // Only the active GPU was queried via NVML!
        assert_eq!(counters.init_calls.load(Ordering::SeqCst), 1);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn missing_or_non_nvidia_pci_devices_return_empty_without_nvml_init() {
        // Case 1: Completely empty sys_root (no bus/pci/devices directory).
        let empty_dir = tempfile::tempdir().expect("tempdir");
        let counters = Arc::new(MockCounters::default());
        let mut collector = NvmlGpuCollector::with_backend(
            empty_dir.path(),
            Box::new(MockNvmlBackend::new(Arc::clone(&counters))),
        );
        assert_eq!(collector.poll(), Vec::new());
        assert_eq!(counters.init_calls.load(Ordering::SeqCst), 0);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 0);

        // Case 2: Intel + AMD GPUs only + NVIDIA bound to `nouveau` (zero NVML devices).
        let non_nv_dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            non_nv_dir.path(),
            "0000:00:02.0",
            "0x8086\n",
            "0x030000\n",
            Some("active\n"),
        );
        write_mock_pci_device(
            non_nv_dir.path(),
            "0000:03:00.0",
            "0x1002\n",
            "0x030000\n",
            Some("active\n"),
        );
        write_mock_pci_device(
            non_nv_dir.path(),
            "0000:04:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );
        symlink(
            "../../../../bus/pci/drivers/nouveau",
            non_nv_dir
                .path()
                .join("bus/pci/devices/0000:04:00.0/driver"),
        )
        .expect("create nouveau driver symlink");

        let counters2 = Arc::new(MockCounters::default());
        let mut collector2 = NvmlGpuCollector::with_backend(
            non_nv_dir.path(),
            Box::new(MockNvmlBackend::new(Arc::clone(&counters2))),
        );
        assert_eq!(collector2.poll(), Vec::new());
        assert_eq!(counters2.init_calls.load(Ordering::SeqCst), 0);
        assert_eq!(counters2.query_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn missing_nvml_library_and_driver_reload_recover_gracefully() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );

        let counters = Arc::new(MockCounters::default());
        counters.fail_init.store(true, Ordering::SeqCst);
        let backend = MockNvmlBackend::new(Arc::clone(&counters))
            .with_sample("0000:02:00.0", sample_rtx_5090_laptop());
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        // Init fails (missing libnvidia-ml.so.1 / driver not loaded) -> empty Vec, no panic.
        assert_eq!(collector.poll(), Vec::new());
        assert_eq!(counters.init_calls.load(Ordering::SeqCst), 1);

        // Driver loads -> next poll succeeds.
        counters.fail_init.store(false, Ordering::SeqCst);
        let gpus = collector.poll();
        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].gpu_util_percent, Some(37));

        // Simulate driver reload / GPU lost -> session resets cleanly and recovers next poll.
        counters.fail_session_once.store(true, Ordering::SeqCst);
        assert_eq!(collector.poll(), Vec::new());
        assert_eq!(counters.reset_calls.load(Ordering::SeqCst), 1);

        let recovered = collector.poll();
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].name, "NVIDIA GeForce RTX 5090 Laptop GPU");
    }

    #[test]
    fn tolerates_partial_unsupported_metrics_and_hot_unplug() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );

        let partial = NvmlDeviceSample {
            index: Some(0),
            raw_pci_bus_id: Some("00000000:02:00.0".to_owned()),
            name: Some("NVIDIA Minimal GPU".to_owned()),
            temperature_celsius: Some(47.0),
            ..NvmlDeviceSample::default()
        };
        let counters = Arc::new(MockCounters::default());
        let backend =
            MockNvmlBackend::new(Arc::clone(&counters)).with_sample("0000:02:00.0", partial);
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        let gpus = collector.poll();
        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].name, "NVIDIA Minimal GPU");
        assert_eq!(gpus[0].temperature_celsius, Some(47.0));
        assert!(gpus[0].fan_speed_percent.is_none());
        assert!(gpus[0].power_draw_watts.is_none());
        assert!(gpus[0].encoder_util_percent.is_none());

        // Simulate eGPU hot-unplug: removing the PCI device directory triggers clean rescan.
        fs::remove_dir_all(dir.path().join("bus/pci/devices/0000:02:00.0"))
            .expect("remove unplugged pci device");
        assert_eq!(collector.poll(), Vec::new());
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn nonblocking_pcie_counter_deltas_handle_u32_wrap_and_d3_reset() {
        // Direct counter math including u32 wraparound across u32::MAX.
        let prev_u32 = PcieCounterReading {
            bytes: PcieByteCounter::U32(u32::MAX - 511),
            timestamp_us: 1_000_000,
        };
        let curr_u32 = PcieCounterReading {
            bytes: PcieByteCounter::U32(512),
            timestamp_us: 2_000_000,
        };
        // Delta = 1024 bytes in 1.0s => 1 KiB/s.
        assert_eq!(compute_pcie_kib_per_sec(prev_u32, curr_u32), Some(1));
        // Non-positive dt returns None.
        assert_eq!(compute_pcie_kib_per_sec(curr_u32, prev_u32), None);
        assert_eq!(compute_pcie_kib_per_sec(curr_u32, curr_u32), None);

        // End-to-end collector flow: poll 1 establishes baseline, poll 2 yields KiB/s,
        // D3 suspension clears baseline so poll after wake-up re-establishes cleanly.
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );
        let mk = |tx: u32, rx: u32, ts: i64| NvmlDeviceSample {
            index: Some(0),
            raw_pci_bus_id: Some("00000000:02:00.0".to_owned()),
            name: Some("RTX".to_owned()),
            pcie_tx_counter: Some(PcieCounterReading {
                bytes: PcieByteCounter::U32(tx),
                timestamp_us: ts,
            }),
            pcie_rx_counter: Some(PcieCounterReading {
                bytes: PcieByteCounter::U32(rx),
                timestamp_us: ts,
            }),
            ..NvmlDeviceSample::default()
        };

        let counters = Arc::new(MockCounters::default());
        let backend = MockNvmlBackend::new(Arc::clone(&counters)).with_sample_sequence(
            "0000:02:00.0",
            vec![
                mk(10_000, 20_000, 1_000_000),
                mk(10_000 + 204_800, 20_000 + 102_400, 2_000_000),
                mk(0, 0, 5_000_000),
                mk(51_200, 25_600, 6_000_000),
            ],
        );
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        // Hot-tier `poll()` (include_pcie == false) MUST NOT invoke PCIe byte-counter queries!
        let p_hot = collector.poll();
        assert_eq!(p_hot[0].pcie_tx_kib_per_sec, None);
        assert_eq!(p_hot[0].pcie_rx_kib_per_sec, None);
        assert_eq!(counters.pcie_query_calls.load(Ordering::SeqCst), 0);

        // Reset cursor-like sequence with a fresh collector for full include_pcie == true delta test.
        let counters2 = Arc::new(MockCounters::default());
        let backend2 = MockNvmlBackend::new(Arc::clone(&counters2)).with_sample_sequence(
            "0000:02:00.0",
            vec![
                mk(10_000, 20_000, 1_000_000),
                mk(10_000 + 204_800, 20_000 + 102_400, 2_000_000),
                mk(0, 0, 5_000_000),
                mk(51_200, 25_600, 6_000_000),
            ],
        );
        let mut collector2 = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend2));

        let p1 = collector2.poll_with_pcie(true);
        assert_eq!(p1[0].pcie_tx_kib_per_sec, None);
        assert_eq!(p1[0].pcie_rx_kib_per_sec, None);
        assert_eq!(counters2.pcie_query_calls.load(Ordering::SeqCst), 1);

        let p2 = collector2.poll_with_pcie(true);
        assert_eq!(p2[0].pcie_tx_kib_per_sec, Some(200));
        assert_eq!(p2[0].pcie_rx_kib_per_sec, Some(100));
        assert_eq!(counters2.pcie_query_calls.load(Ordering::SeqCst), 2);

        // D3 suspension clears PCIe counter baseline.
        set_mock_runtime_status(dir.path(), "0000:02:00.0", "suspended\n");
        let p_susp = collector2.poll_with_pcie(true);
        assert_eq!(p_susp[0].power_state, GpuPowerState::SuspendedD3);

        // Resume: first poll re-baselines (None), second poll computes fresh delta.
        set_mock_runtime_status(dir.path(), "0000:02:00.0", "active\n");
        let p3 = collector2.poll_with_pcie(true);
        assert_eq!(p3[0].pcie_tx_kib_per_sec, None);
        assert_eq!(p3[0].pcie_rx_kib_per_sec, None);

        let p4 = collector2.poll_with_pcie(true);
        assert_eq!(p4[0].pcie_tx_kib_per_sec, Some(50));
        assert_eq!(p4[0].pcie_rx_kib_per_sec, Some(25));

        // Dropping back to Hot-Tier `poll()` (include_pcie == false) clears baseline & skips PCIe RPCs.
        let p5 = collector2.poll();
        assert_eq!(p5[0].pcie_tx_kib_per_sec, None);
        assert_eq!(p5[0].pcie_rx_kib_per_sec, None);
        assert_eq!(counters2.pcie_query_calls.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn converts_milliwatts_and_performance_states_accurately() {
        assert!((milliwatts_to_watts(42_500) - 42.5).abs() < 1e-4);
        assert!((milliwatts_to_watts(0) - 0.0).abs() < 1e-6);
        assert_eq!(performance_state_to_u8(PerformanceState::Zero), Some(0));
        assert_eq!(performance_state_to_u8(PerformanceState::Eight), Some(8));
        assert_eq!(performance_state_to_u8(PerformanceState::Fifteen), Some(15));
        assert_eq!(performance_state_to_u8(PerformanceState::Unknown), None);
    }

    #[test]
    fn adr_0003_idle_backoff_throttles_after_three_zero_samples_and_resumes_immediately() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );

        let mk_util = |util: u32, temp: f32| NvmlDeviceSample {
            index: Some(0),
            raw_pci_bus_id: Some("00000000:02:00.0".to_owned()),
            name: Some("NVIDIA GeForce RTX 5090 Laptop GPU".to_owned()),
            gpu_util_percent: Some(util),
            temperature_celsius: Some(temp),
            power_draw_watts: Some(12.0),
            power_limit_watts: Some(150.0),
            ..NvmlDeviceSample::default()
        };

        let counters = Arc::new(MockCounters::default());
        let backend = MockNvmlBackend::new(Arc::clone(&counters)).with_sample_sequence(
            "0000:02:00.0",
            vec![
                mk_util(0, 41.0),  // #1 (t=0s): 1st zero sample
                mk_util(0, 40.0),  // #2 (t=1s): 2nd zero sample
                mk_util(0, 39.0),  // #3 (t=2s): 3rd zero sample -> enters 15s backoff
                mk_util(0, 38.0),  // #4 (t=17s): after 15s backoff, still 0%
                mk_util(24, 46.0), // #5 (t=32s): load > 0% -> exits backoff
                mk_util(15, 48.0), // #6 (t=33s): normal cadence resumed immediately!
                mk_util(0, 42.0),  // #7 (t=34s): 1st zero sample
                mk_util(0, 41.0),  // #8 (t=35s): 2nd zero sample
                mk_util(0, 40.0),  // #9 (t=36s): 3rd zero sample -> re-enters backoff
                mk_util(0, 39.5),  // #10 (t=37s): gpu_tab_active = true bypasses backoff
                mk_util(0, 39.0),  // #11 (t=38s): still active on GPU tab
                mk_util(0, 38.5),  // #12 (t=39s): gpu_tab_active = false, 1st zero
                mk_util(0, 38.0),  // #13 (t=40s): 2nd zero
                mk_util(0, 37.5),  // #14 (t=41s): 3rd zero -> back into backoff
                mk_util(0, 37.0),  // #15 (t=42s): rtd3_sleep_guard = false bypasses backoff
            ],
        );
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));
        assert!(collector.rtd3_sleep_guard());
        assert!(!collector.gpu_tab_active());

        let t0 = Instant::now();
        let s1 = collector.poll_at(false, t0);
        assert_eq!(s1[0].temperature_celsius, Some(41.0));
        let s2 = collector.poll_at(false, t0 + Duration::from_secs(1));
        assert_eq!(s2[0].temperature_celsius, Some(40.0));
        let s3 = collector.poll_at(false, t0 + Duration::from_secs(2));
        assert_eq!(s3[0].temperature_celsius, Some(39.0));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 3);

        // During the 15s backoff window (t=3s and t=16s), zero NVML queries occur and the
        // cached active snapshot (39.0 °C) is served.
        let s_cached_1 = collector.poll_at(false, t0 + Duration::from_secs(3));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 3);
        assert_eq!(s_cached_1[0].power_state, GpuPowerState::Active);
        assert_eq!(s_cached_1[0].temperature_celsius, Some(39.0));

        let s_cached_2 = collector.poll_at(false, t0 + Duration::from_secs(16));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 3);
        assert_eq!(s_cached_2[0].temperature_celsius, Some(39.0));

        // At t=17s (15s after t=2s): backoff expires -> queries NVML (#4), still 0% -> re-backs off.
        let s4 = collector.poll_at(false, t0 + Duration::from_secs(17));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 4);
        assert_eq!(s4[0].temperature_celsius, Some(38.0));

        let s_cached_3 = collector.poll_at(false, t0 + Duration::from_secs(31));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 4);
        assert_eq!(s_cached_3[0].temperature_celsius, Some(38.0));

        // At t=32s: NVML reports 24% load (#5) -> exits backoff immediately; t=33s queries (#6)!
        let s5 = collector.poll_at(false, t0 + Duration::from_secs(32));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 5);
        assert_eq!(s5[0].gpu_util_percent, Some(24));

        let s6 = collector.poll_at(false, t0 + Duration::from_secs(33));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 6);
        assert_eq!(s6[0].gpu_util_percent, Some(15));

        // Re-enter backoff after 3 consecutive 0% samples (#7, #8, #9).
        let _ = collector.poll_at(false, t0 + Duration::from_secs(34));
        let _ = collector.poll_at(false, t0 + Duration::from_secs(35));
        let _ = collector.poll_at(false, t0 + Duration::from_secs(36));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 9);

        // Activating the GPU tab immediately returns to normal cadence (#10, #11).
        collector.set_gpu_tab_active(true);
        let s10 = collector.poll_at(false, t0 + Duration::from_secs(37));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 10);
        assert_eq!(s10[0].temperature_celsius, Some(39.5));
        let _ = collector.poll_at(false, t0 + Duration::from_secs(38));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 11);

        // Leaving GPU tab re-enables backoff after 3 zero samples (#12, #13, #14).
        collector.set_gpu_tab_active(false);
        let _ = collector.poll_at(false, t0 + Duration::from_secs(39));
        let _ = collector.poll_at(false, t0 + Duration::from_secs(40));
        let _ = collector.poll_at(false, t0 + Duration::from_secs(41));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 14);

        // Disabling `rtd3_sleep_guard` immediately bypasses backoff (#15).
        collector.set_rtd3_sleep_guard(false);
        let s15 = collector.poll_at(false, t0 + Duration::from_secs(42));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 15);
        assert_eq!(s15[0].temperature_celsius, Some(37.0));
    }

    #[test]
    fn adr_0003_idle_backoff_still_detects_sysfs_d3_transitions_immediately() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );

        let idle_sample = NvmlDeviceSample {
            index: Some(0),
            raw_pci_bus_id: Some("00000000:02:00.0".to_owned()),
            name: Some("RTX 5090 Laptop".to_owned()),
            gpu_util_percent: Some(0),
            temperature_celsius: Some(40.0),
            ..NvmlDeviceSample::default()
        };
        let counters = Arc::new(MockCounters::default());
        let backend =
            MockNvmlBackend::new(Arc::clone(&counters)).with_sample("0000:02:00.0", idle_sample);
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        let t0 = Instant::now();
        for sec in 0..3 {
            let _ = collector.poll_at(false, t0 + Duration::from_secs(sec));
        }
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 3);

        // While backed off, kernel suspends GPU to D3cold -> sysfs check detects immediately!
        set_mock_runtime_status(dir.path(), "0000:02:00.0", "suspended\n");
        let susp = collector.poll_at(false, t0 + Duration::from_secs(4));
        assert_eq!(susp[0].power_state, GpuPowerState::SuspendedD3);
        assert!(susp[0].temperature_celsius.is_none());
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 3);

        // Transitioning ("resuming") also bypasses NVML immediately.
        set_mock_runtime_status(dir.path(), "0000:02:00.0", "resuming\n");
        let resuming = collector.poll_at(false, t0 + Duration::from_secs(5));
        assert_eq!(resuming[0].power_state, GpuPowerState::Transitioning);
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 3);

        // Once active again after D3 wake, fresh NVML query runs immediately (cache was cleared).
        set_mock_runtime_status(dir.path(), "0000:02:00.0", "active\n");
        let awake = collector.poll_at(false, t0 + Duration::from_secs(6));
        assert_eq!(awake[0].power_state, GpuPowerState::Active);
        assert_eq!(awake[0].temperature_celsius, Some(40.0));
        assert_eq!(counters.query_calls.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn power_spike_filter_discards_implausible_post_wake_readings() {
        assert_eq!(sanitize_power_draw_watts(None, Some(150.0)), None);
        assert_eq!(sanitize_power_draw_watts(Some(f32::NAN), Some(150.0)), None);
        assert_eq!(
            sanitize_power_draw_watts(Some(f32::INFINITY), Some(150.0)),
            None
        );
        assert_eq!(sanitize_power_draw_watts(Some(-0.1), Some(150.0)), None);
        assert_eq!(sanitize_power_draw_watts(Some(1000.1), None), None);
        assert_eq!(sanitize_power_draw_watts(Some(1000.0), None), Some(1000.0));
        assert_eq!(sanitize_power_draw_watts(Some(0.0), Some(150.0)), Some(0.0));
        assert_eq!(
            sanitize_power_draw_watts(Some(150.0), Some(150.0)),
            Some(150.0)
        );
        // Transient desktop / Dynamic Boost excursions up to 115% of TGP are preserved.
        assert_eq!(
            sanitize_power_draw_watts(Some(172.5), Some(150.0)),
            Some(172.5)
        );
        assert_eq!(sanitize_power_draw_watts(Some(172.6), Some(150.0)), None);
        // Zero/negative/NaN power limits are ignored (do not discard valid power draw).
        assert_eq!(sanitize_power_draw_watts(Some(42.5), Some(0.0)), Some(42.5));
        assert_eq!(
            sanitize_power_draw_watts(Some(42.5), Some(-10.0)),
            Some(42.5)
        );
        assert_eq!(
            sanitize_power_draw_watts(Some(42.5), Some(f32::NAN)),
            Some(42.5)
        );

        // End-to-end check via NvmlGpuCollector::poll().
        let dir = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );
        let mut spike_sample = sample_rtx_5090_laptop();
        spike_sample.power_draw_watts = Some(890.0); // exceeds 150.0 W limit
        spike_sample.power_limit_watts = Some(150.0);
        let counters = Arc::new(MockCounters::default());
        let backend =
            MockNvmlBackend::new(Arc::clone(&counters)).with_sample("0000:02:00.0", spike_sample);
        let mut collector = NvmlGpuCollector::with_backend(dir.path(), Box::new(backend));

        let gpus = collector.poll();
        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].power_draw_watts, None);
        assert_eq!(gpus[0].power_limit_watts, Some(150.0));
    }

    #[test]
    fn safe_drop_never_invokes_nvml_shutdown_when_all_gpus_suspended_d3() {
        // Case 1: Active GPU dropped while active -> normal `nvmlShutdown()`.
        let dir_active = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir_active.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );
        let counters_active = Arc::new(MockCounters::default());
        {
            let backend = MockNvmlBackend::new(Arc::clone(&counters_active))
                .with_sample("0000:02:00.0", sample_rtx_5090_laptop());
            let mut collector =
                NvmlGpuCollector::with_backend(dir_active.path(), Box::new(backend));
            let _ = collector.poll();
        }
        assert_eq!(
            counters_active.nvml_shutdown_calls.load(Ordering::SeqCst),
            1
        );
        assert_eq!(counters_active.safe_forget_calls.load(Ordering::SeqCst), 0);

        // Case 2: Active GPU transitions to D3cold in sysfs before Drop (even without re-polling)
        // -> MUST skip `nvmlShutdown()` via safe forget so sleeping dGPU is never woken on exit!
        let dir_d3 = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir_d3.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );
        let counters_d3 = Arc::new(MockCounters::default());
        {
            let backend = MockNvmlBackend::new(Arc::clone(&counters_d3))
                .with_sample("0000:02:00.0", sample_rtx_5090_laptop());
            let mut collector = NvmlGpuCollector::with_backend(dir_d3.path(), Box::new(backend));
            let _ = collector.poll();
            set_mock_runtime_status(dir_d3.path(), "0000:02:00.0", "suspended\n");
        }
        assert_eq!(counters_d3.nvml_shutdown_calls.load(Ordering::SeqCst), 0);
        assert_eq!(counters_d3.safe_forget_calls.load(Ordering::SeqCst), 1);

        // Case 3: Multi-GPU: one active + one suspended -> shutdown allowed; BOTH suspended -> forget!
        let dir_multi = tempfile::tempdir().expect("tempdir");
        write_mock_pci_device(
            dir_multi.path(),
            "0000:01:00.0",
            "0x10de\n",
            "0x030000\n",
            Some("active\n"),
        );
        write_mock_pci_device(
            dir_multi.path(),
            "0000:02:00.0",
            "0x10de\n",
            "0x030200\n",
            Some("suspended\n"),
        );
        let counters_partial = Arc::new(MockCounters::default());
        {
            let mut s0 = sample_rtx_5090_laptop();
            s0.raw_pci_bus_id = Some("00000000:01:00.0".to_owned());
            let backend =
                MockNvmlBackend::new(Arc::clone(&counters_partial)).with_sample("0000:01:00.0", s0);
            let mut collector = NvmlGpuCollector::with_backend(dir_multi.path(), Box::new(backend));
            let _ = collector.poll();
        }
        assert_eq!(
            counters_partial.nvml_shutdown_calls.load(Ordering::SeqCst),
            1
        );
        assert_eq!(counters_partial.safe_forget_calls.load(Ordering::SeqCst), 0);

        let counters_both_d3 = Arc::new(MockCounters::default());
        {
            let mut s0 = sample_rtx_5090_laptop();
            s0.raw_pci_bus_id = Some("00000000:01:00.0".to_owned());
            let backend =
                MockNvmlBackend::new(Arc::clone(&counters_both_d3)).with_sample("0000:01:00.0", s0);
            let mut collector = NvmlGpuCollector::with_backend(dir_multi.path(), Box::new(backend));
            let _ = collector.poll();
            set_mock_runtime_status(dir_multi.path(), "0000:01:00.0", "suspended\n");
            let _ = collector.poll();
        }
        assert_eq!(
            counters_both_d3.nvml_shutdown_calls.load(Ordering::SeqCst),
            0
        );
        assert_eq!(counters_both_d3.safe_forget_calls.load(Ordering::SeqCst), 1);

        // Case 4: Uninitialized collector (suspended from startup) invokes neither shutdown nor forget.
        let counters_uninit = Arc::new(MockCounters::default());
        {
            let backend = MockNvmlBackend::new(Arc::clone(&counters_uninit));
            let mut collector = NvmlGpuCollector::with_backend(dir_d3.path(), Box::new(backend));
            let _ = collector.poll();
        }
        assert_eq!(counters_uninit.init_calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            counters_uninit.nvml_shutdown_calls.load(Ordering::SeqCst),
            0
        );
        assert_eq!(counters_uninit.safe_forget_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn live_host_poll_respects_rtd3_and_normalizes_bdf() {
        // Safe on every host: returns empty on AMD/Intel-only hosts, SuspendedD3 without
        // waking a sleeping dGPU, or live normalized telemetry on active NVIDIA GPUs.
        let mut collector = NvmlGpuCollector::new();
        let gpus = collector.poll();
        for gpu in &gpus {
            assert_eq!(
                normalize_pci_bdf(&gpu.pci_bus_id).as_deref(),
                Some(gpu.pci_bus_id.as_str())
            );
            assert_ne!(gpu.name, "");
            if gpu.power_state == GpuPowerState::SuspendedD3 {
                assert!(gpu.temperature_celsius.is_none());
                assert!(gpu.gpu_util_percent.is_none());
            }
        }
    }
}

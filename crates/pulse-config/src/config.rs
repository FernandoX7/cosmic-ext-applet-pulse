// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Versioned `cosmic-config` v1 (RON) schema, core settings, units formatting,
//! alert thresholds, and [`PulseConfig`] persistence helpers.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use cosmic_config::cosmic_config_derive::CosmicConfigEntry;
use cosmic_config::{Config, CosmicConfigEntry};
use pulse_telemetry::{PollMask, SensorId};
use serde::{Deserialize, Serialize};

use crate::budget::TopBarFitPlan;
use crate::palettes::ThemeConfig;
use crate::top_bar::{MAX_DECIMAL_PLACES, PollPlan, TabId, TopBarConfig};

/// Canonical reverse-DNS COSMIC application ID for Pulse (single shared constant).
pub const APP_ID: &str = "io.github.fernandox7.CosmicExtAppletPulse";

/// Current `cosmic-config` schema version.
pub const CONFIG_VERSION: u64 = 1;

/// Default background telemetry polling interval while the popup is closed (ms).
pub const DEFAULT_CLOSED_POLL_MS: u64 = 2_000;

/// Default interactive telemetry polling interval while the popup is open (ms).
pub const DEFAULT_OPEN_POLL_MS: u64 = 1_000;

/// Minimum allowed telemetry polling interval in milliseconds.
pub const MIN_POLL_MS: u64 = 500;

/// Maximum allowed telemetry polling interval in milliseconds.
pub const MAX_POLL_MS: u64 = 60_000;

/// Default `UDisks2` SMART cache TTL in seconds.
pub const DEFAULT_SMART_CACHE_SECS: u64 = 60;

/// Minimum allowed `UDisks2` SMART cache TTL in seconds.
pub const MIN_SMART_CACHE_SECS: u64 = 30;

/// Maximum allowed `UDisks2` SMART cache TTL in seconds.
pub const MAX_SMART_CACHE_SECS: u64 = 3_600;

/// Default cooldown window between repeated desktop alert notifications (seconds).
pub const DEFAULT_ALERT_COOLDOWN_SECS: u64 = 60;

/// Minimum allowed alert notification cooldown (seconds).
pub const MIN_ALERT_COOLDOWN_SECS: u64 = 5;

/// Maximum allowed alert notification cooldown (seconds).
pub const MAX_ALERT_COOLDOWN_SECS: u64 = 86_400;

/// Behavior when left-clicking a Pulse top-bar pill or fallback panel button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClickBehavior {
    /// Opens the popover on the Overview summary dashboard and treats the bar as one toggle.
    OpenOverview,
    /// Opens the clicked pill's dedicated telemetry tab (switching tabs in-place when clicking
    /// a different pill while open), falling back to the carried [`TabId`] for the icon fallback.
    JumpToTab(TabId),
}

impl Default for ClickBehavior {
    fn default() -> Self {
        Self::JumpToTab(TabId::Overview)
    }
}

/// Display unit for temperature readings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TempUnit {
    /// Degrees Celsius (`°C`).
    #[default]
    Celsius,
    /// Degrees Fahrenheit (`°F`).
    Fahrenheit,
}

/// Backwards-compatible alias for [`TempUnit`].
pub type TemperatureUnit = TempUnit;

impl TempUnit {
    /// Converts a temperature in degrees Celsius into this unit.
    pub fn convert_celsius(self, celsius: f32) -> f32 {
        match self {
            Self::Celsius => celsius,
            Self::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        }
    }

    /// Short unit symbol (`"°C"` or `"°F"`).
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Celsius => "°C",
            Self::Fahrenheit => "°F",
        }
    }

    /// Formats a Celsius reading in this unit with `decimal_places` (clamped to `0..=2`).
    ///
    /// Non-finite inputs (`NaN` / `±inf`) render gracefully as `"-- °C"` / `"-- °F"`,
    /// and `-0.0` is canonicalized to `0.0`.
    pub fn format_celsius(self, celsius: f32, decimal_places: u8) -> String {
        if !celsius.is_finite() {
            return format!("-- {}", self.symbol());
        }
        let converted = self.convert_celsius(celsius);
        if !converted.is_finite() {
            return format!("-- {}", self.symbol());
        }
        let val = if converted == 0.0 { 0.0 } else { converted };
        let prec = usize::from(decimal_places.min(MAX_DECIMAL_PLACES));
        format!("{val:.prec$} {}", self.symbol())
    }
}

/// Byte size and data-rate prefix standard.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SizeStandard {
    /// Binary IEC prefixes (base 1024: `KiB`, `MiB`, `GiB`, `TiB`).
    #[default]
    Iec,
    /// Decimal SI prefixes (base 1000: `kB`, `MB`, `GB`, `TB`).
    Si,
}

impl SizeStandard {
    /// Numeric prefix base (`1024.0` for IEC, `1000.0` for SI).
    pub const fn base(self) -> f64 {
        match self {
            Self::Iec => 1024.0,
            Self::Si => 1000.0,
        }
    }

    /// Unit suffixes for byte magnitudes (`B` through `TiB` / `TB`).
    pub const fn byte_units(self) -> [&'static str; 5] {
        match self {
            Self::Iec => ["B", "KiB", "MiB", "GiB", "TiB"],
            Self::Si => ["B", "kB", "MB", "GB", "TB"],
        }
    }

    /// Formats a byte count cleanly using this standard.
    pub fn format_bytes(self, bytes: u64, decimal_places: u8) -> String {
        #[allow(clippy::cast_precision_loss)]
        let mut value = bytes as f64;
        let base = self.base();
        let units = self.byte_units();
        let mut idx = 0_usize;

        while value >= base && idx + 1 < units.len() {
            value /= base;
            idx += 1;
        }

        if idx == 0 {
            format!("{bytes} B")
        } else {
            let prec = usize::from(decimal_places.min(MAX_DECIMAL_PLACES));
            format!("{value:.prec$} {}", units[idx])
        }
    }

    /// Formats a bytes-per-second throughput rate (e.g. disk I/O) using this standard.
    pub fn format_bytes_per_sec(self, bytes_per_sec: f64, decimal_places: u8) -> String {
        let mut value = if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
            bytes_per_sec
        } else {
            0.0
        };
        let base = self.base();
        let units = self.byte_units();
        let mut idx = 0_usize;

        while value >= base && idx + 1 < units.len() {
            value /= base;
            idx += 1;
        }

        let prec = if idx == 0 {
            0
        } else {
            usize::from(decimal_places.min(MAX_DECIMAL_PLACES))
        };
        format!("{value:.prec$} {}/s", units[idx])
    }
}

/// Display unit for network throughput readouts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NetUnit {
    /// Bytes per second (`B/s`, `KiB/s`/`kB/s`, `MiB/s`/`MB/s`, `GiB/s`/`GB/s`).
    #[default]
    BytesPerSec,
    /// Decimal SI bits per second (`bps`, `Kbps`, `Mbps`, `Gbps`).
    BitsPerSec,
    /// Ultra-compact single-letter panel suffix (`B`, `K`, `M`, `G`).
    AutoCompact,
}

impl NetUnit {
    /// Formats a network rate given in bytes/sec according to this unit and [`SizeStandard`].
    pub fn format_rate(
        self,
        bytes_per_sec: f64,
        size_standard: SizeStandard,
        decimal_places: u8,
    ) -> String {
        let safe_bps = if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
            bytes_per_sec
        } else {
            0.0
        };

        match self {
            Self::BytesPerSec => size_standard.format_bytes_per_sec(safe_bps, decimal_places),
            Self::BitsPerSec => {
                const UNITS: [&str; 4] = ["bps", "Kbps", "Mbps", "Gbps"];
                let mut value = safe_bps;
                let mut idx = 0_usize;
                // Divide before multiplying by 8 when near f64::MAX to prevent overflow to inf.
                if (value * 8.0).is_finite() {
                    value *= 8.0;
                } else {
                    value = (value / 1000.0) * 8.0;
                    idx = 1;
                }
                while value >= 1000.0 && idx + 1 < UNITS.len() {
                    value /= 1000.0;
                    idx += 1;
                }
                let prec = if idx == 0 {
                    0
                } else {
                    usize::from(decimal_places.min(MAX_DECIMAL_PLACES))
                };
                format!("{value:.prec$} {}", UNITS[idx])
            }
            Self::AutoCompact => {
                const UNITS: [&str; 4] = ["B", "K", "M", "G"];
                let base = size_standard.base();
                let mut value = safe_bps;
                let mut idx = 0_usize;
                while value >= base && idx + 1 < UNITS.len() {
                    value /= base;
                    idx += 1;
                }
                let prec = if idx == 0 {
                    0
                } else {
                    usize::from(decimal_places.min(MAX_DECIMAL_PLACES))
                };
                format!("{value:.prec$}{}", UNITS[idx])
            }
        }
    }
}

/// Measurement unit preferences grouped for `cosmic-config` persistence.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct UnitsConfig {
    /// Temperature display unit (`Celsius | Fahrenheit`).
    pub temp: TempUnit,
    /// Byte prefix standard (`Iec | Si`).
    pub size_standard: SizeStandard,
    /// Network rate unit (`BytesPerSec | BitsPerSec | AutoCompact`).
    pub net: NetUnit,
}

/// Severity state produced by evaluating a metric against [`AlertThreshold`].
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum AlertSeverity {
    /// Metric is within nominal operating range.
    #[default]
    Normal,
    /// Metric crossed the warning threshold.
    Warn,
    /// Metric crossed the critical threshold.
    Critical,
}

/// Per-metric warning and critical threshold pair with optional desktop notification opt-in.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertThreshold {
    /// Warning threshold value.
    pub warn: f32,
    /// Critical threshold value.
    pub critical: f32,
    /// Whether crossing this metric's thresholds emits a desktop notification when
    /// [`AlertsConfig::desktop_notifications`] is enabled.
    pub notify: bool,
}

impl Default for AlertThreshold {
    fn default() -> Self {
        Self::new(75.0, 90.0, false)
    }
}

impl AlertThreshold {
    /// Constructs a new [`AlertThreshold`].
    pub const fn new(warn: f32, critical: f32, notify: bool) -> Self {
        Self {
            warn,
            critical,
            notify,
        }
    }

    /// Evaluates a high-is-bad metric (e.g., utilization %, temperature °C).
    pub fn evaluate_high(&self, value: f32) -> AlertSeverity {
        if !value.is_finite() || !self.warn.is_finite() || !self.critical.is_finite() {
            return AlertSeverity::Normal;
        }
        if value >= self.critical {
            AlertSeverity::Critical
        } else if value >= self.warn {
            AlertSeverity::Warn
        } else {
            AlertSeverity::Normal
        }
    }

    /// Evaluates a low-is-bad metric (e.g., remaining battery %).
    pub fn evaluate_low(&self, value: f32) -> AlertSeverity {
        if !value.is_finite() || !self.warn.is_finite() || !self.critical.is_finite() {
            return AlertSeverity::Normal;
        }
        if value <= self.critical {
            AlertSeverity::Critical
        } else if value <= self.warn {
            AlertSeverity::Warn
        } else {
            AlertSeverity::Normal
        }
    }
}

/// Per-metric alert thresholds, optional desktop notifications, and notification cooldown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertsConfig {
    /// Master opt-in switch for desktop notifications on alert transitions.
    pub desktop_notifications: bool,
    /// Minimum cooldown duration in seconds between repeated notifications for the same alert key.
    pub cooldown_secs: u64,
    /// Aggregate CPU utilization percentage thresholds.
    pub cpu_usage: AlertThreshold,
    /// CPU package/core temperature thresholds in degrees Celsius.
    pub cpu_temp_c: AlertThreshold,
    /// GPU core utilization percentage thresholds.
    pub gpu_usage: AlertThreshold,
    /// GPU die temperature thresholds in degrees Celsius.
    pub gpu_temp_c: AlertThreshold,
    /// Physical RAM utilization percentage thresholds.
    pub memory_usage: AlertThreshold,
    /// Swap utilization percentage thresholds.
    pub swap_usage: AlertThreshold,
    /// Mounted filesystem capacity percentage thresholds.
    pub disk_usage: AlertThreshold,
    /// Low battery remaining percentage thresholds (inverted: lower is worse).
    pub battery_low: AlertThreshold,
    /// Optional custom alert thresholds keyed by canonical `hwmon` [`SensorId`] string.
    pub sensor_overrides: BTreeMap<String, AlertThreshold>,
}

impl Default for AlertsConfig {
    fn default() -> Self {
        Self {
            desktop_notifications: false,
            cooldown_secs: DEFAULT_ALERT_COOLDOWN_SECS,
            cpu_usage: AlertThreshold::new(75.0, 90.0, false),
            cpu_temp_c: AlertThreshold::new(75.0, 90.0, true),
            gpu_usage: AlertThreshold::new(85.0, 95.0, false),
            gpu_temp_c: AlertThreshold::new(75.0, 88.0, true),
            memory_usage: AlertThreshold::new(80.0, 92.0, false),
            swap_usage: AlertThreshold::new(70.0, 90.0, false),
            disk_usage: AlertThreshold::new(85.0, 95.0, false),
            battery_low: AlertThreshold::new(20.0, 10.0, true),
            sensor_overrides: BTreeMap::new(),
        }
    }
}

impl AlertsConfig {
    /// Returns `cooldown_secs` clamped to `[5, 86_400]`.
    pub fn effective_cooldown_secs(&self) -> u64 {
        self.cooldown_secs
            .clamp(MIN_ALERT_COOLDOWN_SECS, MAX_ALERT_COOLDOWN_SECS)
    }

    /// Returns `effective_cooldown_secs` as a [`Duration`].
    pub fn effective_cooldown(&self) -> Duration {
        Duration::from_secs(self.effective_cooldown_secs())
    }

    /// Additional [`PollMask`] bits required solely to evaluate enabled desktop notification rules.
    pub(crate) fn notification_poll_mask(&self) -> PollMask {
        self.notification_poll_mask_for_caps(None)
    }

    /// Capability-aware variant of [`Self::notification_poll_mask`] that skips background
    /// notification polling for hardware subsystems confirmed absent on this host.
    pub(crate) fn notification_poll_mask_for_caps(
        &self,
        caps: Option<&crate::capabilities::DeviceCapabilities>,
    ) -> PollMask {
        if !self.desktop_notifications {
            return PollMask::EMPTY;
        }
        let mut mask = PollMask::EMPTY;
        if self.cpu_usage.notify || (self.cpu_temp_c.notify && caps.is_none_or(|c| c.has_cpu_temp))
        {
            mask |= PollMask::CPU;
        }
        if (self.gpu_usage.notify || self.gpu_temp_c.notify)
            && caps.is_none_or(|c| c.has_any_gpu_metrics)
        {
            if caps.is_none_or(|c| c.has_nvidia_gpu) {
                mask |= PollMask::GPU_NVML;
            }
            if caps.is_none_or(|c| c.has_hardware_drm_gpu) {
                mask |= PollMask::GPU_DRM;
            }
        }
        if self.memory_usage.notify || (self.swap_usage.notify && caps.is_none_or(|c| c.has_swap)) {
            mask |= PollMask::MEMORY;
        }
        if self.disk_usage.notify {
            mask |= PollMask::STORAGE_MOUNTS;
        }
        if self.battery_low.notify && caps.is_none_or(|c| c.has_battery) {
            mask |= PollMask::POWER_BATTERY;
        }
        if self.sensor_overrides.values().any(|rule| rule.notify)
            && caps.is_none_or(|c| c.has_hwmon_sensors)
        {
            mask |= PollMask::HWMON_SLOW;
        }
        mask
    }
}

/// Default helper for serde boolean fields whose default is `true`.
const fn default_true() -> bool {
    true
}

/// Root persisted user configuration for Pulse stored via `cosmic-config` v1 (RON).
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, CosmicConfigEntry)]
#[version = 1]
#[serde(default)]
pub struct PulseConfig {
    /// Left-click behavior on the COSMIC panel bar (`JumpToTab` default, or `OpenOverview`).
    pub click_behavior: ClickBehavior,
    /// Optional external system monitor command override (default `"cosmic-monitor"`).
    #[serde(default)]
    pub system_monitor_command: Option<String>,
    /// Telemetry polling interval in milliseconds while the popover is closed (default `2000`).
    pub closed_poll_ms: u64,
    /// Telemetry polling interval in milliseconds while the popover is open (default `1000`).
    pub open_poll_ms: u64,
    /// `UDisks2` SMART cache time-to-live in seconds (default `60`).
    pub smart_cache_secs: u64,
    /// Guard discrete NVIDIA/DRM GPUs against waking from PCI D3cold runtime suspend (default `true`).
    pub rtd3_sleep_guard: bool,
    /// Opt-in Tier-2 `/proc/<pid>/fdinfo` DRM engine utilization polling when GPU tab is open (default `false`).
    pub enable_gpu_fdinfo: bool,
    /// Unit display preferences (temperature, IEC/SI sizes, network throughput).
    pub units: UnitsConfig,
    /// User-defined friendly names keyed by canonical [`SensorId::canonical_key`] string.
    pub sensor_aliases: BTreeMap<String, String>,
    /// Canonical [`SensorId::canonical_key`] strings hidden from sensor trees and summaries.
    pub hidden_sensors: BTreeSet<String>,
    /// Network interface names hidden from Settings/Network diagnostics.
    #[serde(default)]
    pub hidden_nics: BTreeSet<String>,
    /// Persist showing non-VPN virtual/container interfaces on the Network tab (default `false`).
    #[serde(default)]
    pub show_virtual_nics: bool,
    /// Persist showing VPN tunnel interfaces on the Network tab (default `true`).
    #[serde(default = "default_true")]
    pub show_vpn_nics: bool,
    /// Per-metric warning/critical thresholds, optional desktop notifications, and cooldown.
    pub alerts: AlertsConfig,
    /// 3-tier RGBA theme palette, WCAG contrast guard, and per-module overrides.
    pub theme: ThemeConfig,
    /// Composable top-bar layout items, panel styling, and recent custom hex colors.
    pub top_bar: TopBarConfig,
}

impl Default for PulseConfig {
    fn default() -> Self {
        Self {
            click_behavior: ClickBehavior::default(),
            system_monitor_command: None,
            closed_poll_ms: DEFAULT_CLOSED_POLL_MS,
            open_poll_ms: DEFAULT_OPEN_POLL_MS,
            smart_cache_secs: DEFAULT_SMART_CACHE_SECS,
            rtd3_sleep_guard: true,
            enable_gpu_fdinfo: false,
            units: UnitsConfig::default(),
            sensor_aliases: BTreeMap::new(),
            hidden_sensors: BTreeSet::new(),
            hidden_nics: BTreeSet::new(),
            show_virtual_nics: false,
            show_vpn_nics: true,
            alerts: AlertsConfig::default(),
            theme: ThemeConfig::default(),
            top_bar: TopBarConfig::default(),
        }
    }
}

impl PulseConfig {
    /// Returns `closed_poll_ms` clamped to safe operational bounds `[500, 60_000]`.
    pub fn effective_closed_poll_ms(&self) -> u64 {
        self.closed_poll_ms.clamp(MIN_POLL_MS, MAX_POLL_MS)
    }

    /// Returns `open_poll_ms` clamped to safe operational bounds `[500, 60_000]`.
    pub fn effective_open_poll_ms(&self) -> u64 {
        self.open_poll_ms.clamp(MIN_POLL_MS, MAX_POLL_MS)
    }

    /// Returns the active polling interval in milliseconds for the current popover state.
    pub fn effective_poll_ms(&self, popover_open: bool) -> u64 {
        if popover_open {
            self.effective_open_poll_ms()
        } else {
            self.effective_closed_poll_ms()
        }
    }

    /// Returns `smart_cache_secs` clamped to `[30, 3_600]`.
    pub fn effective_smart_cache_secs(&self) -> u64 {
        self.smart_cache_secs
            .clamp(MIN_SMART_CACHE_SECS, MAX_SMART_CACHE_SECS)
    }

    /// Returns `effective_smart_cache_secs` as a [`Duration`].
    pub fn effective_smart_cache_duration(&self) -> Duration {
        Duration::from_secs(self.effective_smart_cache_secs())
    }

    /// Computes the minimal [`PollPlan`] (`PollMask` + `CoretempMode`) for only the
    /// space-fitted visible items in `fit`, popover state, opt-in GPU `fdinfo`, and enabled
    /// desktop alert rules.
    pub fn required_poll_mask_for_fit(
        &self,
        fit: &TopBarFitPlan,
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        let mut plan = self
            .top_bar
            .required_poll_mask_for_fit(fit, popover_open, active_tab);

        if self.enable_gpu_fdinfo && popover_open && matches!(active_tab, None | Some(TabId::Gpu)) {
            plan.mask |= PollMask::GPU_DRM_FDINFO;
        }

        plan.mask |= self.alerts.notification_poll_mask();
        plan
    }

    /// Computes the minimal [`PollPlan`] (`PollMask` + `CoretempMode`) for only the
    /// space-fitted visible items in `fit`, popover state, opt-in GPU `fdinfo`, and enabled
    /// desktop alert rules.
    ///
    /// Delegates to [`Self::required_poll_mask_for_fit`].
    pub fn required_poll_plan_for_fit(
        &self,
        fit: &TopBarFitPlan,
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        self.required_poll_mask_for_fit(fit, popover_open, active_tab)
    }

    /// Capability-aware [`PollPlan`] for `fit`, preserving lightweight background polling for
    /// transiently hidden pills (`transient_hidden_indices`, e.g. `D3SleepMode::HidePill` or idle
    /// auto-hidden Network) while omitting permanently unsupported hardware and space-shed pills.
    pub fn required_poll_plan_for_fit_with_context(
        &self,
        fit: &TopBarFitPlan,
        transient_hidden_indices: &[usize],
        caps: Option<&crate::capabilities::DeviceCapabilities>,
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        let mut plan = self.top_bar.required_poll_mask_for_fit_with_transient(
            fit,
            transient_hidden_indices,
            popover_open,
            active_tab,
        );

        if self.enable_gpu_fdinfo
            && popover_open
            && matches!(active_tab, None | Some(TabId::Gpu))
            && caps.is_none_or(|c| c.has_hardware_drm_gpu)
        {
            plan.mask |= PollMask::GPU_DRM_FDINFO;
        }

        plan.mask |= self.alerts.notification_poll_mask_for_caps(caps);
        plan
    }

    /// Computes the minimal [`PollPlan`] (`PollMask` + `CoretempMode`) needed for the active
    /// top-bar layout, popover state, opt-in GPU `fdinfo`, and enabled desktop alert rules.
    pub fn required_poll_mask(&self, popover_open: bool, active_tab: Option<TabId>) -> PollPlan {
        let mut plan = self.top_bar.required_poll_mask(popover_open, active_tab);

        if self.enable_gpu_fdinfo && popover_open && matches!(active_tab, None | Some(TabId::Gpu)) {
            plan.mask |= PollMask::GPU_DRM_FDINFO;
        }

        plan.mask |= self.alerts.notification_poll_mask();
        plan
    }

    /// Computes the minimal [`PollPlan`] (`PollMask` + `CoretempMode`) for the active
    /// top-bar layout, popover state, opt-in GPU `fdinfo`, and enabled desktop alert rules.
    ///
    /// Delegates to [`Self::required_poll_mask`].
    pub fn required_poll_plan(&self, popover_open: bool, active_tab: Option<TabId>) -> PollPlan {
        self.required_poll_mask(popover_open, active_tab)
    }

    /// Resolves a user-configured alias for `sensor_key`, falling back to `fallback_label`
    /// if no non-empty alias exists.
    pub fn resolve_sensor_label<'a>(
        &'a self,
        sensor_key: &str,
        fallback_label: &'a str,
    ) -> &'a str {
        self.sensor_aliases
            .get(sensor_key)
            .map(String::as_str)
            .map(str::trim)
            .filter(|alias| !alias.is_empty())
            .unwrap_or(fallback_label)
    }

    /// Convenience helper resolving an alias for a [`SensorId`].
    pub fn resolve_sensor_id_label<'a>(
        &'a self,
        sensor_id: &SensorId,
        fallback_label: &'a str,
    ) -> &'a str {
        let key = sensor_id.canonical_key();
        self.sensor_aliases
            .get(&key)
            .map(String::as_str)
            .map(str::trim)
            .filter(|alias| !alias.is_empty())
            .unwrap_or(fallback_label)
    }

    /// Returns `true` if `sensor_key` is hidden by the user.
    pub fn is_sensor_hidden(&self, sensor_key: &str) -> bool {
        self.hidden_sensors.contains(sensor_key)
    }

    /// Returns `true` if `sensor_id` is hidden by the user.
    pub fn is_sensor_id_hidden(&self, sensor_id: &SensorId) -> bool {
        self.hidden_sensors.contains(&sensor_id.canonical_key())
    }

    /// Returns the effective external system monitor command, trimmed and sanitized.
    ///
    /// Rejects empty/whitespace-only strings or values containing NUL/newline bytes,
    /// falling back to `"cosmic-monitor"`.
    pub fn effective_system_monitor_command(&self) -> &str {
        self.system_monitor_command
            .as_deref()
            .map(str::trim)
            .filter(|cmd| !cmd.is_empty() && !cmd.contains(['\0', '\n', '\r']))
            .unwrap_or("cosmic-monitor")
    }

    /// Returns `true` if network interface `iface` is hidden in user settings.
    pub fn is_nic_hidden(&self, iface: &str) -> bool {
        self.hidden_nics.contains(iface)
    }

    /// Opens the standard `cosmic-config` v1 handler for Pulse.
    pub fn config_handler() -> Result<Config, cosmic_config::Error> {
        Config::new(APP_ID, CONFIG_VERSION)
    }

    /// Loads configuration from an explicit `cosmic-config` handler, falling back gracefully
    /// to defaults while preserving all valid partial keys on partial read/parse errors.
    pub fn load_from_config(handler: &Config) -> Self {
        let mut cfg = Self::get_entry(handler).unwrap_or_else(|(_errs, partial)| partial);
        cfg.top_bar.normalize_recent_hex_colors();
        cfg
    }

    /// Loads configuration from `cosmic-config` v1, falling back gracefully to defaults
    /// (preserving valid partial keys on partial errors).
    pub fn load() -> Self {
        Self::config_handler()
            .ok()
            .map_or_else(Self::default, |handler| Self::load_from_config(&handler))
    }

    /// Persists this configuration atomically via `cosmic-config` v1.
    pub fn save(&self) -> Result<(), cosmic_config::Error> {
        let handler = Self::config_handler()?;
        self.write_entry(&handler)
    }

    /// Serializes this configuration into compact RON text.
    pub fn to_ron_string(&self) -> Result<String, ron::Error> {
        ron::to_string(self)
    }

    /// Serializes this configuration into formatted, human-readable RON text.
    pub fn to_ron_pretty(&self) -> Result<String, ron::Error> {
        let pretty = ron::ser::PrettyConfig::new()
            .depth_limit(16)
            .new_line("\n")
            .indentor("  ")
            .struct_names(false);
        ron::ser::to_string_pretty(self, pretty)
    }

    /// Deserializes configuration from RON text (missing fields default cleanly via `#[serde(default)]`).
    pub fn from_ron_str(input: &str) -> Result<Self, ron::error::SpannedError> {
        let mut cfg: Self = ron::from_str(input)?;
        cfg.top_bar.normalize_recent_hex_colors();
        Ok(cfg)
    }
}

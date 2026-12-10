// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Declarative composable top-bar layout model, global panel styling, 5 one-click
//! presets, zero-wobble slot width calculator, and minimal bus-aware [`PollMask`] planner.

use pulse_telemetry::{CoretempMode, PollMask, SensorId};
use serde::{Deserialize, Deserializer, Serialize};

use crate::budget::{
    PanelOrientation, TopBarFitPlan, fit_top_bar_to_budget, fit_top_bar_to_budget_with_cross,
    fit_top_bar_to_budget_with_visibility,
};
use crate::color::Rgba8;
use crate::config::{NetUnit, SizeStandard, TempUnit, UnitsConfig};
use crate::palettes::ModuleId;

/// Default helper for serde boolean fields whose default is `true`.
const fn default_true() -> bool {
    true
}

/// Maximum number of deduplicated MRU custom hex colors retained in [`TopBarConfig`].
pub const MAX_RECENT_HEX_COLORS: usize = 8;

/// Default pill corner radius in logical pixels.
pub const DEFAULT_PILL_RADIUS: f32 = 8.0;

/// Maximum clamped pill corner radius in logical pixels.
pub const MAX_PILL_RADIUS: f32 = 24.0;

/// Default horizontal pill padding in logical pixels.
pub const DEFAULT_PILL_PADDING: u16 = 6;

/// Maximum clamped horizontal pill padding in logical pixels.
pub const MAX_PILL_PADDING: u16 = 24;

/// Maximum supported decimal places in compact panel readouts.
pub const MAX_DECIMAL_PLACES: u8 = 2;

/// Navigation tab inside the Pulse popover window.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum TabId {
    /// Unified hardware summary dashboard.
    #[default]
    Overview,
    /// Detailed per-core CPU utilization, frequencies, load, and top processes.
    Cpu,
    /// Discrete & integrated GPU telemetry, clocks, VRAM, and power state.
    Gpu,
    /// RAM, Swap, ZRAM compression ratio, and top RAM processes.
    Memory,
    /// Full `hwmon` chip tree, temperatures, fans, voltages, and power rails.
    Sensors,
    /// Block device throughput, mounted filesystems, and 60s cached SMART health.
    Storage,
    /// Per-interface network rates, link state, and Wi-Fi SSID/signal metadata.
    Network,
    /// Battery health, charge/discharge wattage, and system power profiles.
    Power,
    /// Top-bar customization, theme/palette editor, alerts, and preferences.
    Settings,
}

/// Minimal telemetry polling plan derived from the top-bar layout and popup state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PollPlan {
    /// Minimal [`PollMask`] required to populate every visible element without waking
    /// unpinned slow buses (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`, `statvfs`, `UDisks2`).
    pub mask: PollMask,
    /// Required [`CoretempMode`] (`PackageOnly` hot-tier FD vs `AllCores` scan).
    pub coretemp_mode: CoretempMode,
}

impl PollPlan {
    /// Empty polling plan with Hot-Tier `PackageOnly` coretemp baseline.
    pub const EMPTY: Self = Self {
        mask: PollMask::EMPTY,
        coretemp_mode: CoretempMode::PackageOnly,
    };
}

/// Visual separator placed between top-bar telemetry items.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SeparatorStyle {
    /// Subtle vertical divider pipe (`|`).
    #[default]
    Pipe,
    /// Subtle centered dot (`·`).
    Dot,
    /// Clean transparent spacing gap.
    Gap,
}

/// Inline graphical telemetry visualizer rendered inside a top-bar pill.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PillVisual {
    /// Text and/or icon only.
    #[default]
    None,
    /// Filled area sparkline graph.
    SparklineArea,
    /// Crisp stroke-only sparkline graph.
    SparklineLine,
    /// Compact circular radial progress ring.
    RadialRing,
    /// Compact horizontal/vertical level bar.
    Bar,
    /// Compact per-core mini bar equalizer (for CPU pills).
    PerCoreMiniBars,
}

/// Temperature readout strategy for [`CpuPillConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CpuTempDisplay {
    /// Omit CPU temperature from the top-bar pill.
    Off,
    /// Display CPU package (`Package id 0` / `Tctl`) using Hot-Tier [`CoretempMode::PackageOnly`].
    #[default]
    Package,
    /// Display hottest individual core temperature using [`CoretempMode::AllCores`].
    MaxCore,
}

/// Declarative configuration for a CPU telemetry pill on the top bar.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CpuPillConfig {
    /// Whether this pill is enabled on the top bar without deleting its configuration.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Show symbolic CPU icon.
    pub show_icon: bool,
    /// Optional short text prefix (e.g. `Some("CPU")`).
    pub label: Option<String>,
    /// Show aggregate CPU utilization percentage.
    pub show_usage: bool,
    /// CPU temperature display mode (`Off | Package | MaxCore`).
    pub temp_mode: CpuTempDisplay,
    /// Show mean/boost CPU frequency (enables `PollMask::CPU_FREQ`).
    pub show_freq: bool,
    /// Show 1-minute kernel load average.
    pub show_load: bool,
    /// Inline graphical widget rendered alongside text.
    pub visual: PillVisual,
    /// Stack secondary metric below primary metric in a compact 2-line layout.
    pub stacked_two_line: bool,
    /// Decimal places for numeric readouts (clamped to `0..=2`).
    pub decimal_places: u8,
}

impl Default for CpuPillConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_icon: true,
            label: None,
            show_usage: true,
            temp_mode: CpuTempDisplay::Package,
            show_freq: false,
            show_load: false,
            visual: PillVisual::SparklineArea,
            stacked_two_line: false,
            decimal_places: 0,
        }
    }
}

/// GPU selection strategy for hybrid / multi-GPU systems.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GpuSelector {
    /// Automatically choose the active primary GPU (prefers active dGPU, falls back to iGPU).
    #[default]
    Auto,
    /// Pin specifically to the discrete GPU (NVIDIA NVML / discrete DRM).
    Dgpu,
    /// Pin specifically to the integrated GPU (Intel/AMD DRM).
    Igpu,
    /// Display both dGPU and iGPU side-by-side.
    Both,
}

/// Presentation behavior when a discrete GPU is runtime-suspended in PCI D3cold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum D3SleepMode {
    /// Keep pill visible in a dimmed `"Zzz"` suspended state without waking the GPU.
    #[default]
    DimZzz,
    /// Hide the GPU pill entirely while suspended in D3cold.
    HidePill,
    /// Automatically display iGPU telemetry while the dGPU sleeps in D3cold.
    ShowIgpu,
}

/// Declarative configuration for a GPU telemetry pill on the top bar.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuPillConfig {
    /// Whether this pill is enabled on the top bar without deleting its configuration.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Show symbolic GPU icon.
    pub show_icon: bool,
    /// Optional short text prefix (e.g. `Some("GPU")`).
    pub label: Option<String>,
    /// Multi-GPU selection strategy (`Auto | Dgpu | Igpu | Both`).
    pub selector: GpuSelector,
    /// Display behavior while dGPU is suspended in PCI D3cold (`DimZzz | HidePill | ShowIgpu`).
    pub d3_sleep_mode: D3SleepMode,
    /// Show GPU core utilization percentage.
    pub show_usage: bool,
    /// Show GPU core temperature.
    pub show_temp: bool,
    /// Show dedicated VRAM usage.
    pub show_vram: bool,
    /// Show GPU board power draw in Watts.
    pub show_power: bool,
    /// Show active graphics clock frequency.
    pub show_freq: bool,
    /// Inline graphical visualizer.
    pub visual: PillVisual,
    /// Stack secondary GPU metric on a compact second line.
    pub stacked_two_line: bool,
    /// Decimal places for numeric readouts (clamped to `0..=2`).
    pub decimal_places: u8,
}

impl Default for GpuPillConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_icon: true,
            label: None,
            selector: GpuSelector::Auto,
            d3_sleep_mode: D3SleepMode::DimZzz,
            show_usage: true,
            show_temp: true,
            show_vram: false,
            show_power: false,
            show_freq: false,
            visual: PillVisual::None,
            stacked_two_line: false,
            decimal_places: 0,
        }
    }
}

/// Primary numeric format for [`MemoryPillConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MemoryDisplayMode {
    /// Hide numeric RAM text (render icon and/or graphical visual only).
    Off,
    /// Show used RAM percentage (`"54%"`).
    #[default]
    Percent,
    /// Show used RAM size (`"17.3 GiB"`).
    UsedAmount,
    /// Show used and total RAM (`"17.3/32 GiB"`).
    UsedOfTotal,
    /// Show available RAM size (`"14.7 GiB"`).
    AvailableAmount,
}

/// Declarative configuration for a Memory / Swap / ZRAM pill on the top bar.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MemoryPillConfig {
    /// Whether this pill is enabled on the top bar without deleting its configuration.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Show symbolic memory icon.
    pub show_icon: bool,
    /// Optional short text prefix (e.g. `Some("RAM")`).
    pub label: Option<String>,
    /// Primary RAM readout format.
    pub display_mode: MemoryDisplayMode,
    /// Also display swap usage when swap is active.
    pub show_swap: bool,
    /// Also display ZRAM compression savings/ratio when ZRAM is active.
    pub show_zram: bool,
    /// Inline graphical visualizer.
    pub visual: PillVisual,
    /// Stack secondary memory metric on a compact second line.
    pub stacked_two_line: bool,
    /// Decimal places for numeric readouts (clamped to `0..=2`).
    pub decimal_places: u8,
}

impl Default for MemoryPillConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_icon: true,
            label: None,
            display_mode: MemoryDisplayMode::Percent,
            show_swap: false,
            show_zram: false,
            visual: PillVisual::Bar,
            stacked_two_line: false,
            decimal_places: 0,
        }
    }
}

/// Sensor source target for [`FanSensorPillConfig`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FanSensorTarget {
    /// Display the fastest active fan tachometer RPM across detected fans.
    #[default]
    MaxFan,
    /// Display all detected fan tachometers (e.g. dual `acpi_fan` channels).
    AllFans,
    /// Display a specific cross-reboot canonical `hwmon` sensor key
    /// (see [`pulse_telemetry::SensorId::canonical_key`], e.g. `"spd5118/10-0050/temp1"`).
    SpecificSensor(String),
}

impl FanSensorTarget {
    /// Constructs a [`Self::SpecificSensor`] target from a [`SensorId`].
    pub fn from_sensor_id(id: &SensorId) -> Self {
        Self::SpecificSensor(id.canonical_key())
    }
}

/// Declarative configuration for a Fan RPM or custom `hwmon` sensor pill on the top bar.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FanSensorPillConfig {
    /// Whether this pill is enabled on the top bar without deleting its configuration.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Show symbolic fan/sensor icon.
    pub show_icon: bool,
    /// Optional short text prefix (e.g. `Some("FAN")` or `Some("DIMM")`).
    pub label: Option<String>,
    /// Fan aggregation mode or specific canonical `hwmon` sensor key.
    pub target: FanSensorTarget,
    /// Also show paired PWM duty-cycle percentage when available.
    pub show_pwm_percent: bool,
    /// Hide the pill when fan RPM is `0` (silent/zero-RPM mode).
    pub hide_when_zero: bool,
    /// Inline graphical visualizer.
    pub visual: PillVisual,
    /// Stack secondary reading on a compact second line.
    pub stacked_two_line: bool,
    /// Decimal places for non-RPM sensor values (clamped to `0..=2`).
    pub decimal_places: u8,
}

impl Default for FanSensorPillConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_icon: true,
            label: None,
            target: FanSensorTarget::MaxFan,
            show_pwm_percent: false,
            hide_when_zero: false,
            visual: PillVisual::None,
            stacked_two_line: false,
            decimal_places: 0,
        }
    }
}

/// Declarative configuration for a Storage / Disk I/O pill on the top bar.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StoragePillConfig {
    /// Whether this pill is enabled on the top bar without deleting its configuration.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Show symbolic storage icon.
    pub show_icon: bool,
    /// Optional short text prefix (e.g. `Some("SSD")`).
    pub label: Option<String>,
    /// Show live disk read throughput.
    pub show_read: bool,
    /// Show live disk write throughput.
    pub show_write: bool,
    /// Show mounted filesystem capacity percentage (enables `PollMask::STORAGE_MOUNTS`).
    pub show_mount_usage: bool,
    /// Optional specific mount point path (e.g. `Some("/")`) when `show_mount_usage` is enabled.
    pub mount_point: Option<String>,
    /// Optional block device name filter (e.g. `Some("nvme0n1")`; `None` aggregates physical disks).
    pub device_filter: Option<String>,
    /// Inline graphical visualizer.
    pub visual: PillVisual,
    /// Stack read/write throughput on two compact lines.
    pub stacked_two_line: bool,
    /// Decimal places for throughput readouts (clamped to `0..=2`).
    pub decimal_places: u8,
}

impl Default for StoragePillConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_icon: true,
            label: None,
            show_read: true,
            show_write: true,
            show_mount_usage: false,
            mount_point: None,
            device_filter: None,
            visual: PillVisual::None,
            stacked_two_line: false,
            decimal_places: 1,
        }
    }
}

/// Declarative configuration for a Network throughput / Wi-Fi pill on the top bar.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkPillConfig {
    /// Whether this pill is enabled on the top bar without deleting its configuration.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Show symbolic network icon.
    pub show_icon: bool,
    /// Optional short text prefix (e.g. `Some("NET")`).
    pub label: Option<String>,
    /// Show download (RX) rate.
    pub show_down: bool,
    /// Show upload (TX) rate.
    pub show_up: bool,
    /// Stack `↓` and `↑` rates vertically on two compact lines.
    pub stacked_two_line: bool,
    /// Optional idle auto-hide threshold in KB/s (hides pill when `rx + tx < threshold`).
    pub auto_hide_below_kbs: Option<f32>,
    /// Optional interface name filter (e.g. `Some("wlp0s20f3")`; `None` aggregates physical NICs).
    pub nic_filter: Option<String>,
    /// Show Wi-Fi signal strength percentage (enables `PollMask::NETWORK_WIFI`).
    pub show_wifi_signal: bool,
    /// Inline graphical visualizer.
    pub visual: PillVisual,
    /// Decimal places for rate readouts (clamped to `0..=2`).
    pub decimal_places: u8,
}

impl Default for NetworkPillConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_icon: true,
            label: None,
            show_down: true,
            show_up: true,
            stacked_two_line: true,
            auto_hide_below_kbs: None,
            nic_filter: None,
            show_wifi_signal: false,
            visual: PillVisual::None,
            decimal_places: 1,
        }
    }
}

impl NetworkPillConfig {
    /// Returns a sanitized positive idle auto-hide threshold in KB/s, ignoring `NaN`,
    /// infinite, or non-positive (`<= 0.0`) persisted values.
    pub fn effective_auto_hide_below_kbs(&self) -> Option<f32> {
        self.auto_hide_below_kbs
            .filter(|v| v.is_finite() && *v > 0.0)
    }
}

/// Declarative configuration for a Battery / Power pill on the top bar.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BatteryPillConfig {
    /// Whether this pill is enabled on the top bar without deleting its configuration.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Show symbolic battery/power icon.
    pub show_icon: bool,
    /// Optional short text prefix (e.g. `Some("BAT")`).
    pub label: Option<String>,
    /// Show battery state-of-charge percentage.
    pub show_percent: bool,
    /// Show live charge/discharge power draw in Watts.
    pub show_watts: bool,
    /// Show estimated time remaining to empty/full.
    pub show_time_remaining: bool,
    /// Hide the pill when battery is full and AC power is connected.
    pub hide_when_full_on_ac: bool,
    /// Inline graphical visualizer.
    pub visual: PillVisual,
    /// Stack secondary power readout on a compact second line.
    pub stacked_two_line: bool,
    /// Decimal places for wattage readouts (clamped to `0..=2`).
    pub decimal_places: u8,
}

impl Default for BatteryPillConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_icon: true,
            label: None,
            show_percent: true,
            show_watts: true,
            show_time_remaining: false,
            hide_when_full_on_ac: false,
            visual: PillVisual::None,
            stacked_two_line: false,
            decimal_places: 0,
        }
    }
}

/// Composable element inside [`TopBarConfig::items`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TopBarItem {
    /// CPU utilization / temperature / frequency / load / sparkline pill.
    Cpu(CpuPillConfig),
    /// Discrete / integrated GPU telemetry pill with RTD3 sleep handling.
    Gpu(GpuPillConfig),
    /// RAM / Swap / ZRAM pill.
    Memory(MemoryPillConfig),
    /// Fan RPM or specific canonical `hwmon` sensor pill.
    FanSensor(FanSensorPillConfig),
    /// Storage disk I/O & optional mount usage pill.
    Storage(StoragePillConfig),
    /// Network download/upload throughput & optional Wi-Fi signal pill.
    Network(NetworkPillConfig),
    /// Battery charge & wattage pill.
    Battery(BatteryPillConfig),
    /// Visual divider or gap between adjacent pills.
    Separator(SeparatorStyle),
}

const fn bytes_contains(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if haystack.len() < needle.len() {
        return false;
    }
    let mut i = 0;
    while i <= haystack.len() - needle.len() {
        let mut j = 0;
        while j < needle.len() && haystack[i + j] == needle[j] {
            j += 1;
        }
        if j == needle.len() {
            return true;
        }
        i += 1;
    }
    false
}

impl TopBarItem {
    /// Returns `true` if this item is enabled (separators are always enabled).
    pub const fn is_enabled(&self) -> bool {
        match self {
            Self::Cpu(cfg) => cfg.enabled,
            Self::Gpu(cfg) => cfg.enabled,
            Self::Memory(cfg) => cfg.enabled,
            Self::FanSensor(cfg) => cfg.enabled,
            Self::Storage(cfg) => cfg.enabled,
            Self::Network(cfg) => cfg.enabled,
            Self::Battery(cfg) => cfg.enabled,
            Self::Separator(_) => true,
        }
    }

    /// Sets `enabled` on pill variants (no-op for [`Self::Separator`]).
    pub fn set_enabled(&mut self, enabled: bool) {
        match self {
            Self::Cpu(cfg) => cfg.enabled = enabled,
            Self::Gpu(cfg) => cfg.enabled = enabled,
            Self::Memory(cfg) => cfg.enabled = enabled,
            Self::FanSensor(cfg) => cfg.enabled = enabled,
            Self::Storage(cfg) => cfg.enabled = enabled,
            Self::Network(cfg) => cfg.enabled = enabled,
            Self::Battery(cfg) => cfg.enabled = enabled,
            Self::Separator(_) => {}
        }
    }

    /// Returns the theming [`ModuleId`] associated with this item, or `None` for separators.
    pub const fn module_id(&self) -> Option<ModuleId> {
        match self {
            Self::Cpu(_) => Some(ModuleId::Cpu),
            Self::Gpu(_) => Some(ModuleId::Gpu),
            Self::Memory(_) => Some(ModuleId::Memory),
            Self::FanSensor(cfg) => match &cfg.target {
                FanSensorTarget::SpecificSensor(key)
                    if bytes_contains(key.as_bytes(), b"/temp") =>
                {
                    Some(ModuleId::Thermal)
                }
                _ => Some(ModuleId::Fan),
            },
            Self::Storage(_) => Some(ModuleId::Storage),
            Self::Network(_) => Some(ModuleId::Network),
            Self::Battery(_) => Some(ModuleId::Battery),
            Self::Separator(_) => None,
        }
    }

    /// Human-readable category name for this top-bar item.
    pub const fn display_name(&self) -> &'static str {
        match self {
            Self::Cpu(_) => "CPU",
            Self::Gpu(_) => "GPU",
            Self::Memory(_) => "Memory",
            Self::FanSensor(_) => "Fan / Sensor",
            Self::Storage(_) => "Storage",
            Self::Network(_) => "Network",
            Self::Battery(_) => "Battery",
            Self::Separator(_) => "Separator",
        }
    }
}

/// Global container surface style for top-bar pills.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PillContainerStyle {
    /// All items share a single unified pill capsule on the panel.
    #[default]
    Unified,
    /// Each telemetry item renders inside its own bordered pill capsule.
    Individual,
    /// Transparent borderless readouts directly on the COSMIC panel surface.
    Borderless,
}

/// Global typography scale for top-bar numeric readouts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontScale {
    /// Compact dense typography (`0.875×`).
    Compact,
    /// Standard COSMIC panel typography (`1.0×`).
    #[default]
    Default,
    /// High-legibility enlarged typography (`1.15×`).
    Large,
}

impl FontScale {
    /// Multiplicative layout scale factor relative to [`Self::Default`].
    pub const fn scale_factor(self) -> f32 {
        match self {
            Self::Compact => 0.875,
            Self::Default => 1.0,
            Self::Large => 1.15,
        }
    }

    /// Estimated tabular-numeral character advance width in logical pixels.
    pub const fn char_width_px(self) -> f32 {
        match self {
            Self::Compact => 6.5,
            Self::Default => 7.5,
            Self::Large => 8.75,
        }
    }
}

/// One-click curated top-bar layout presets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LayoutPreset {
    /// Clean minimal CPU + Memory readout (lowest panel footprint).
    Minimalist,
    /// Default balanced workstation layout: CPU (sparkline + pkg temp), GPU, Memory, Network.
    #[default]
    PerformancePro,
    /// Thermal-focused layout: CPU temp, GPU temp, Max Fan RPM, Storage I/O.
    ThermalWatcher,
    /// Full telemetry power bar across CPU, GPU, Memory, Storage, Network, and Battery.
    PowerBar,
    /// Ultra-compact radial rings for CPU, GPU, Memory, and Battery.
    MicroRingsOnly,
}

impl LayoutPreset {
    /// All 5 one-click layout presets in UI presentation order.
    pub const ALL: [Self; 5] = [
        Self::Minimalist,
        Self::PerformancePro,
        Self::ThermalWatcher,
        Self::PowerBar,
        Self::MicroRingsOnly,
    ];

    /// Human-readable display name shown in the Pulse layout preset picker.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Minimalist => "Minimalist",
            Self::PerformancePro => "Performance Pro",
            Self::ThermalWatcher => "Thermal Watcher",
            Self::PowerBar => "Power Bar",
            Self::MicroRingsOnly => "Micro Rings Only",
        }
    }

    /// Recommended [`PillContainerStyle`] paired with this preset.
    pub const fn container_style(self) -> PillContainerStyle {
        match self {
            Self::Minimalist => PillContainerStyle::Borderless,
            Self::PerformancePro | Self::PowerBar | Self::MicroRingsOnly => {
                PillContainerStyle::Unified
            }
            Self::ThermalWatcher => PillContainerStyle::Individual,
        }
    }

    /// Recommended [`FontScale`] paired with this preset.
    pub const fn font_scale(self) -> FontScale {
        match self {
            Self::PowerBar => FontScale::Compact,
            Self::Minimalist
            | Self::PerformancePro
            | Self::ThermalWatcher
            | Self::MicroRingsOnly => FontScale::Default,
        }
    }

    /// Builds the declarative `Vec<TopBarItem>` for this layout preset.
    pub fn items(self) -> Vec<TopBarItem> {
        match self {
            Self::Minimalist => preset_minimalist(),
            Self::PerformancePro => preset_performance_pro(),
            Self::ThermalWatcher => preset_thermal_watcher(),
            Self::PowerBar => preset_power_bar(),
            Self::MicroRingsOnly => preset_micro_rings_only(),
        }
    }

    /// Applies this preset's items, container style, and recommended font scale onto `top_bar`
    /// while preserving pill radius, padding, and recent hex color history.
    pub fn apply(self, top_bar: &mut TopBarConfig) {
        top_bar.items = self.items();
        top_bar.container_style = self.container_style();
        top_bar.font_scale = self.font_scale();
    }
}

fn preset_minimalist() -> Vec<TopBarItem> {
    vec![
        TopBarItem::Cpu(CpuPillConfig {
            enabled: true,
            show_icon: true,
            label: None,
            show_usage: true,
            temp_mode: CpuTempDisplay::Off,
            show_freq: false,
            show_load: false,
            visual: PillVisual::None,
            stacked_two_line: false,
            decimal_places: 0,
        }),
        TopBarItem::Separator(SeparatorStyle::Dot),
        TopBarItem::Memory(MemoryPillConfig {
            enabled: true,
            show_icon: true,
            label: None,
            display_mode: MemoryDisplayMode::Percent,
            show_swap: false,
            show_zram: false,
            visual: PillVisual::None,
            stacked_two_line: false,
            decimal_places: 0,
        }),
    ]
}

fn preset_performance_pro() -> Vec<TopBarItem> {
    vec![
        TopBarItem::Cpu(CpuPillConfig::default()),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Gpu(GpuPillConfig::default()),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Memory(MemoryPillConfig::default()),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Network(NetworkPillConfig::default()),
    ]
}

fn preset_thermal_watcher() -> Vec<TopBarItem> {
    vec![
        TopBarItem::Cpu(CpuPillConfig {
            label: Some(String::from("CPU")),
            visual: PillVisual::None,
            stacked_two_line: true,
            ..CpuPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Gap),
        TopBarItem::Gpu(GpuPillConfig {
            label: Some(String::from("GPU")),
            show_usage: false,
            show_power: true,
            stacked_two_line: true,
            ..GpuPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Gap),
        TopBarItem::FanSensor(FanSensorPillConfig::default()),
        TopBarItem::Separator(SeparatorStyle::Gap),
        TopBarItem::Storage(StoragePillConfig {
            stacked_two_line: true,
            decimal_places: 0,
            ..StoragePillConfig::default()
        }),
    ]
}

fn preset_power_bar() -> Vec<TopBarItem> {
    vec![
        TopBarItem::Cpu(CpuPillConfig {
            stacked_two_line: true,
            ..CpuPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Gpu(GpuPillConfig {
            d3_sleep_mode: D3SleepMode::ShowIgpu,
            stacked_two_line: true,
            ..GpuPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Memory(MemoryPillConfig::default()),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Storage(StoragePillConfig {
            stacked_two_line: true,
            decimal_places: 0,
            ..StoragePillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Network(NetworkPillConfig {
            stacked_two_line: true,
            decimal_places: 0,
            ..NetworkPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Pipe),
        TopBarItem::Battery(BatteryPillConfig {
            stacked_two_line: true,
            ..BatteryPillConfig::default()
        }),
    ]
}

fn preset_micro_rings_only() -> Vec<TopBarItem> {
    vec![
        TopBarItem::Cpu(CpuPillConfig {
            show_icon: false,
            show_usage: false,
            temp_mode: CpuTempDisplay::Off,
            visual: PillVisual::RadialRing,
            ..CpuPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Gap),
        TopBarItem::Gpu(GpuPillConfig {
            show_icon: false,
            show_usage: false,
            show_temp: false,
            visual: PillVisual::RadialRing,
            ..GpuPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Gap),
        TopBarItem::Memory(MemoryPillConfig {
            show_icon: false,
            display_mode: MemoryDisplayMode::Off,
            visual: PillVisual::RadialRing,
            ..MemoryPillConfig::default()
        }),
        TopBarItem::Separator(SeparatorStyle::Gap),
        TopBarItem::Battery(BatteryPillConfig {
            show_icon: false,
            show_percent: false,
            show_watts: false,
            visual: PillVisual::RadialRing,
            ..BatteryPillConfig::default()
        }),
    ]
}

/// Complete top-bar composition and panel styling settings persisted in `PulseConfig`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TopBarConfig {
    /// Ordered list of top-bar pills and separators (supports arbitrary user reordering).
    pub items: Vec<TopBarItem>,
    /// Container pill framing style (`Unified | Individual | Borderless`).
    pub container_style: PillContainerStyle,
    /// Pill corner radius in logical pixels (clamped to `[0.0, 24.0]`).
    pub pill_radius: f32,
    /// Horizontal inner pill padding in logical pixels (clamped to `[0, 24]`).
    pub pill_padding: u16,
    /// Global panel font scale (`Compact | Default | Large`).
    pub font_scale: FontScale,
    /// Recently picked custom RGBA hex colors (deduplicated MRU, max 8 entries).
    #[serde(default, deserialize_with = "deserialize_recent_hex_colors")]
    pub recent_hex_colors: Vec<Rgba8>,
}

fn deserialize_recent_hex_colors<'de, D>(deserializer: D) -> Result<Vec<Rgba8>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Vec::<Rgba8>::deserialize(deserializer)?;
    Ok(dedup_recent_hex_colors(&raw))
}

fn dedup_recent_hex_colors(raw: &[Rgba8]) -> Vec<Rgba8> {
    let mut deduped = Vec::with_capacity(raw.len().min(MAX_RECENT_HEX_COLORS));
    for &color in raw {
        if !deduped.contains(&color) {
            deduped.push(color);
            if deduped.len() == MAX_RECENT_HEX_COLORS {
                break;
            }
        }
    }
    deduped
}

impl Default for TopBarConfig {
    fn default() -> Self {
        Self {
            items: LayoutPreset::PerformancePro.items(),
            container_style: LayoutPreset::PerformancePro.container_style(),
            pill_radius: DEFAULT_PILL_RADIUS,
            pill_padding: DEFAULT_PILL_PADDING,
            font_scale: FontScale::Default,
            recent_hex_colors: Vec::new(),
        }
    }
}

impl TopBarConfig {
    /// Returns `pill_radius` clamped to `[0.0, 24.0]`, falling back on non-finite floats.
    pub fn effective_pill_radius(&self) -> f32 {
        if self.pill_radius.is_finite() {
            self.pill_radius.clamp(0.0, MAX_PILL_RADIUS)
        } else {
            DEFAULT_PILL_RADIUS
        }
    }

    /// Returns `pill_padding` clamped to `[0, 24]`.
    pub fn effective_pill_padding(&self) -> u16 {
        self.pill_padding.min(MAX_PILL_PADDING)
    }

    /// Records `color` as the most recently used custom hex color (deduplicated, capped at 8).
    pub fn record_recent_hex_color(&mut self, color: Rgba8) {
        self.recent_hex_colors.retain(|existing| *existing != color);
        self.recent_hex_colors.insert(0, color);
        self.recent_hex_colors.truncate(MAX_RECENT_HEX_COLORS);
    }

    /// Deduplicates `recent_hex_colors` in MRU order and truncates to [`MAX_RECENT_HEX_COLORS`].
    pub fn normalize_recent_hex_colors(&mut self) {
        self.recent_hex_colors = dedup_recent_hex_colors(&self.recent_hex_colors);
    }

    /// Applies one of the 5 curated [`LayoutPreset`]s onto this configuration.
    pub fn apply_preset(&mut self, preset: LayoutPreset) {
        preset.apply(self);
    }

    /// Fits this top-bar configuration into `budget_px` logical pixels along `orientation`
    /// using the default vertical cross-axis width.
    pub fn fit_to_budget(
        &self,
        units: &UnitsConfig,
        budget_px: f32,
        orientation: PanelOrientation,
    ) -> TopBarFitPlan {
        fit_top_bar_to_budget(self, units, budget_px, orientation)
    }

    /// Fits this top-bar configuration into `budget_px` logical pixels along `orientation`
    /// using an explicit `cross_axis_px` for vertical side-panel height modeling.
    pub fn fit_to_budget_with_cross(
        &self,
        units: &UnitsConfig,
        budget_px: f32,
        orientation: PanelOrientation,
        cross_axis_px: f32,
    ) -> TopBarFitPlan {
        fit_top_bar_to_budget_with_cross(self, units, budget_px, orientation, cross_axis_px)
    }

    /// Fits this top-bar configuration into `budget_px` logical pixels along `orientation`,
    /// ignoring pills currently hidden at runtime (`runtime_hidden[idx] == true`).
    pub fn fit_to_budget_with_visibility(
        &self,
        units: &UnitsConfig,
        budget_px: f32,
        orientation: PanelOrientation,
        cross_axis_px: f32,
        runtime_hidden: &[bool],
    ) -> TopBarFitPlan {
        fit_top_bar_to_budget_with_visibility(
            self,
            units,
            budget_px,
            orientation,
            cross_axis_px,
            runtime_hidden,
        )
    }

    /// Computes the minimal [`PollPlan`] (`PollMask` + `CoretempMode`) required for only the
    /// space-fitted visible items in `fit` and the active popover state.
    ///
    /// When `popover_open == false`, ONLY items referenced by `fit.visible_indices` contribute
    /// to the resulting [`PollPlan`] — any space-shed pill (such as a shed GPU or slow `hwmon`
    /// sensor pill) is strictly excluded from background polling.
    pub fn required_poll_mask_for_fit(
        &self,
        fit: &TopBarFitPlan,
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        self.required_poll_mask_for_fit_with_transient(fit, &[], popover_open, active_tab)
    }

    /// Like [`Self::required_poll_mask_for_fit`], additionally preserving lightweight background
    /// polling for enabled pills in `transient_hidden_indices` (e.g., `D3SleepMode::HidePill`,
    /// `auto_hide_below_kbs` idle Network, or `hide_when_zero` on an existing fan) so they wake
    /// back up automatically when activity resumes, without waking space-shed pills.
    pub fn required_poll_mask_for_fit_with_transient(
        &self,
        fit: &TopBarFitPlan,
        transient_hidden_indices: &[usize],
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        let mut plan = PollPlan::EMPTY;

        if !fit.uses_icon_fallback {
            for &idx in &fit.visible_indices {
                if let Some(item) = self.items.get(idx) {
                    accumulate_item_poll_plan(&mut plan, item);
                }
            }
            for &idx in transient_hidden_indices {
                if !fit.is_shed(idx)
                    && let Some(item) = self.items.get(idx)
                {
                    accumulate_item_poll_plan(&mut plan, item);
                }
            }
        }

        if popover_open {
            accumulate_tab_poll_plan(&mut plan, active_tab);
        }

        plan
    }

    /// Computes the minimal [`PollPlan`] (`PollMask` + `CoretempMode`) required for this
    /// top-bar layout and current popup state.
    ///
    /// Invariants guaranteed when `popover_open == false`:
    /// - Unpinned slow buses (`HWMON_SLOW`: `SMBus` `spd5118`, `nvme`, `iwlwifi`, `acpi_fan`),
    ///   `TOP_PROCS`, `STORAGE_MOUNTS`, `STORAGE_SMART`, `NETWORK_WIFI`, `POWER_PROFILES`,
    ///   and Tier-2 `GPU_DRM_FDINFO` are strictly excluded unless explicitly pinned on the bar.
    /// - [`CpuTempDisplay::Package`] selects [`CoretempMode::PackageOnly`] (Hot-Tier persistent FD).
    /// - [`CpuTempDisplay::MaxCore`] selects [`CoretempMode::AllCores`] without pulling in
    ///   unrelated slow `hwmon` buses.
    pub fn required_poll_mask(&self, popover_open: bool, active_tab: Option<TabId>) -> PollPlan {
        let mut plan = PollPlan::EMPTY;

        for item in &self.items {
            accumulate_item_poll_plan(&mut plan, item);
        }

        if popover_open {
            accumulate_tab_poll_plan(&mut plan, active_tab);
        }

        plan
    }

    /// Estimates the fixed worst-case total width in logical pixels of the entire top bar
    /// for zero-wobble panel layout sizing.
    ///
    /// Disabled pills (`!item.is_enabled()`) and orphaned (leading, trailing, or consecutive)
    /// separators are collapsed identically to the live top-bar renderer.
    pub fn estimate_bar_width_px(&self, units: &UnitsConfig) -> f32 {
        let padding = self.effective_pill_padding();
        let item_padding = match self.container_style {
            PillContainerStyle::Individual => padding,
            PillContainerStyle::Unified => padding / 2,
            PillContainerStyle::Borderless => 2,
        };

        let mut items_sum = 0.0_f32;
        let mut has_visible_pill = false;
        let mut pending_sep: Option<&TopBarItem> = None;

        for item in &self.items {
            match item {
                TopBarItem::Separator(_) => {
                    if has_visible_pill && pending_sep.is_none() {
                        pending_sep = Some(item);
                    }
                }
                pill if pill.is_enabled() => {
                    if let Some(sep) = pending_sep.take() {
                        items_sum +=
                            estimate_slot_width_px(sep, self.font_scale, units, item_padding);
                    }
                    items_sum += estimate_slot_width_px(pill, self.font_scale, units, item_padding);
                    has_visible_pill = true;
                }
                _ => {}
            }
        }

        if !has_visible_pill {
            return 0.0;
        }

        let outer_chrome = match self.container_style {
            PillContainerStyle::Unified => f32::from(padding) * 2.0,
            _ => 0.0,
        };

        (items_sum + outer_chrome).ceil()
    }
}

fn accumulate_item_poll_plan(plan: &mut PollPlan, item: &TopBarItem) {
    if !item.is_enabled() {
        return;
    }
    match item {
        TopBarItem::Cpu(cfg) => {
            if cfg.show_usage
                || cfg.show_load
                || cfg.temp_mode != CpuTempDisplay::Off
                || cfg.visual != PillVisual::None
            {
                plan.mask |= PollMask::CPU;
            }
            if cfg.show_freq {
                plan.mask |= PollMask::CPU_FREQ;
            }
            if cfg.temp_mode == CpuTempDisplay::MaxCore {
                plan.coretemp_mode = CoretempMode::AllCores;
            }
        }
        TopBarItem::Gpu(cfg) => match cfg.selector {
            GpuSelector::Igpu => {
                // Integrated GPUs are always Intel/AMD DRM (never NVIDIA NVML).
                plan.mask |= PollMask::GPU_DRM;
            }
            GpuSelector::Dgpu | GpuSelector::Auto | GpuSelector::Both => {
                // Discrete GPUs may be NVIDIA (NVML) or AMD Radeon / Intel Arc (DRM);
                // both collectors are Hot-Tier and PCI D3-gated.
                plan.mask |= PollMask::GPU_NVML | PollMask::GPU_DRM;
            }
        },
        TopBarItem::Memory(_) => {
            plan.mask |= PollMask::MEMORY;
        }
        TopBarItem::FanSensor(_) => {
            // Explicitly pinned fan or custom hwmon sensor opts into Warm hwmon polling.
            plan.mask |= PollMask::HWMON_SLOW;
        }
        TopBarItem::Storage(cfg) => {
            if cfg.show_read || cfg.show_write || cfg.visual != PillVisual::None {
                plan.mask |= PollMask::DISK_IO;
            }
            if cfg.show_mount_usage {
                plan.mask |= PollMask::STORAGE_MOUNTS;
            }
        }
        TopBarItem::Network(cfg) => {
            if cfg.show_down || cfg.show_up || cfg.visual != PillVisual::None {
                plan.mask |= PollMask::NETWORK_IO;
            }
            if cfg.show_wifi_signal {
                plan.mask |= PollMask::NETWORK_WIFI;
            }
        }
        TopBarItem::Battery(_) => {
            plan.mask |= PollMask::POWER_BATTERY;
        }
        TopBarItem::Separator(_) => {}
    }
}

fn accumulate_tab_poll_plan(plan: &mut PollPlan, active_tab: Option<TabId>) {
    match active_tab {
        None => {
            plan.mask |= PollMask::popup_open();
            plan.coretemp_mode = CoretempMode::AllCores;
        }
        Some(TabId::Overview) => {
            plan.mask |= PollMask::CPU
                | PollMask::CPU_FREQ
                | PollMask::MEMORY
                | PollMask::DISK_IO
                | PollMask::NETWORK_IO
                | PollMask::POWER_BATTERY
                | PollMask::GPU_NVML
                | PollMask::GPU_DRM
                | PollMask::HWMON_SLOW
                | PollMask::STORAGE_MOUNTS
                | PollMask::STORAGE_SMART
                | PollMask::POWER_PROFILES;
        }
        Some(TabId::Cpu) => {
            plan.mask |=
                PollMask::CPU | PollMask::CPU_FREQ | PollMask::TOP_PROCS | PollMask::POWER_PROFILES;
            plan.coretemp_mode = CoretempMode::AllCores;
        }
        Some(TabId::Gpu) => {
            plan.mask |= PollMask::GPU_NVML
                | PollMask::GPU_NVML_PCIE
                | PollMask::GPU_DRM
                | PollMask::POWER_PROFILES;
        }
        Some(TabId::Memory) => {
            plan.mask |= PollMask::MEMORY | PollMask::TOP_PROCS | PollMask::POWER_PROFILES;
        }
        Some(TabId::Sensors) => {
            plan.mask |= PollMask::CPU | PollMask::HWMON_SLOW | PollMask::POWER_PROFILES;
            plan.coretemp_mode = CoretempMode::AllCores;
        }
        Some(TabId::Storage) => {
            plan.mask |= PollMask::DISK_IO
                | PollMask::STORAGE_MOUNTS
                | PollMask::STORAGE_SMART
                | PollMask::POWER_PROFILES;
        }
        Some(TabId::Network) => {
            plan.mask |= PollMask::NETWORK_IO | PollMask::NETWORK_WIFI | PollMask::POWER_PROFILES;
        }
        Some(TabId::Power) => {
            plan.mask |= PollMask::POWER_BATTERY
                | PollMask::POWER_PROFILES
                | PollMask::CPU_FREQ
                | PollMask::GPU_NVML
                | PollMask::GPU_DRM;
        }
        Some(TabId::Settings) => {
            // Editing settings only refreshes what is actively pinned on the panel bar.
        }
    }
}

/// Internal layout metrics passed to slot width estimators.
#[derive(Clone, Copy)]
struct SlotMetrics {
    scale: f32,
    char_w: f32,
    gap: f32,
    pad: f32,
}

/// Estimates the fixed worst-case horizontal slot width in logical pixels for a single
/// [`TopBarItem`] so live numeric telemetry updates (e.g., `9% -> 100%`, `9.5 KB/s -> 999.9 MB/s`)
/// never cause horizontal panel jitter ("zero-wobble").
pub fn estimate_slot_width_px(
    item: &TopBarItem,
    font_scale: FontScale,
    units: &UnitsConfig,
    pill_padding: u16,
) -> f32 {
    let scale = font_scale.scale_factor();
    let m = SlotMetrics {
        scale,
        char_w: font_scale.char_width_px(),
        gap: 4.0 * scale,
        pad: f32::from(pill_padding.min(MAX_PILL_PADDING)) * 2.0,
    };

    match item {
        TopBarItem::Separator(style) => {
            let base = match style {
                SeparatorStyle::Pipe => 9.0,
                SeparatorStyle::Dot => 7.0,
                SeparatorStyle::Gap => 8.0,
            };
            (base * m.scale).ceil()
        }
        TopBarItem::Cpu(cfg) => estimate_cpu_width(cfg, *units, m),
        TopBarItem::Gpu(cfg) => estimate_gpu_width(cfg, *units, m),
        TopBarItem::Memory(cfg) => estimate_memory_width(cfg, *units, m),
        TopBarItem::FanSensor(cfg) => estimate_fan_sensor_width(cfg, m),
        TopBarItem::Storage(cfg) => estimate_storage_width(cfg, *units, m),
        TopBarItem::Network(cfg) => estimate_network_width(cfg, *units, m),
        TopBarItem::Battery(cfg) => estimate_battery_width(cfg, m),
    }
}

fn temp_chars(temp_unit: TempUnit, dp: usize) -> usize {
    // Celsius: `"100°C"` (5) + dp; Fahrenheit routinely crosses 100°F (`"212 °F"`, 6 + dp).
    let base = match temp_unit {
        TempUnit::Celsius => 5,
        TempUnit::Fahrenheit => 6,
    };
    base + dp
}

fn estimate_cpu_width(cfg: &CpuPillConfig, units: UnitsConfig, m: SlotMetrics) -> f32 {
    let dp = decimal_extra_chars(cfg.decimal_places);
    let mut segments = Vec::with_capacity(4);
    if cfg.show_usage {
        segments.push(chars_px(4 + dp, m.char_w));
    }
    if cfg.temp_mode != CpuTempDisplay::Off {
        segments.push(chars_px(temp_chars(units.temp, dp), m.char_w));
    }
    if cfg.show_freq {
        segments.push(chars_px(6, m.char_w));
    }
    if cfg.show_load {
        segments.push(chars_px(5, m.char_w));
    }
    compose_pill_width(
        cfg.show_icon,
        cfg.label.as_deref(),
        cfg.visual,
        &segments,
        cfg.stacked_two_line,
        m,
    )
}

fn estimate_gpu_width(cfg: &GpuPillConfig, units: UnitsConfig, m: SlotMetrics) -> f32 {
    let dp = decimal_extra_chars(cfg.decimal_places);
    let mut segments = Vec::with_capacity(5);
    if cfg.show_usage {
        segments.push(chars_px(4 + dp, m.char_w));
    }
    if cfg.show_temp {
        segments.push(chars_px(temp_chars(units.temp, dp), m.char_w));
    }
    if cfg.show_vram {
        let unit_chars = if units.size_standard == SizeStandard::Iec {
            7
        } else {
            6
        };
        segments.push(chars_px(unit_chars + dp, m.char_w));
    }
    if cfg.show_power {
        segments.push(chars_px(4 + dp, m.char_w));
    }
    if cfg.show_freq {
        segments.push(chars_px(5, m.char_w));
    }
    if cfg.selector == GpuSelector::Both && !segments.is_empty() {
        let single_len = segments.len();
        for i in 0..single_len {
            segments.push(segments[i]);
        }
    }
    compose_pill_width(
        cfg.show_icon,
        cfg.label.as_deref(),
        cfg.visual,
        &segments,
        cfg.stacked_two_line,
        m,
    )
}

fn estimate_memory_width(cfg: &MemoryPillConfig, units: UnitsConfig, m: SlotMetrics) -> f32 {
    let dp = decimal_extra_chars(cfg.decimal_places);
    let unit_extra = usize::from(units.size_standard == SizeStandard::Iec);
    let mut segments = Vec::with_capacity(3);
    match cfg.display_mode {
        MemoryDisplayMode::Off => {}
        MemoryDisplayMode::Percent => segments.push(chars_px(4 + dp, m.char_w)),
        MemoryDisplayMode::UsedAmount | MemoryDisplayMode::AvailableAmount => {
            segments.push(chars_px(6 + unit_extra + dp, m.char_w));
        }
        MemoryDisplayMode::UsedOfTotal => {
            segments.push(chars_px(10 + unit_extra + dp, m.char_w));
        }
    }
    if cfg.show_swap {
        segments.push(chars_px(6 + unit_extra, m.char_w));
    }
    if cfg.show_zram {
        segments.push(chars_px(5, m.char_w));
    }
    compose_pill_width(
        cfg.show_icon,
        cfg.label.as_deref(),
        cfg.visual,
        &segments,
        cfg.stacked_two_line,
        m,
    )
}

fn estimate_fan_sensor_width(cfg: &FanSensorPillConfig, m: SlotMetrics) -> f32 {
    let dp = decimal_extra_chars(cfg.decimal_places);
    let mut segments = Vec::with_capacity(2);
    let primary_chars = match cfg.target {
        FanSensorTarget::MaxFan => 7,
        FanSensorTarget::AllFans => 12,
        FanSensorTarget::SpecificSensor(_) => 7 + dp,
    };
    segments.push(chars_px(primary_chars, m.char_w));
    if cfg.show_pwm_percent {
        segments.push(chars_px(4, m.char_w));
    }
    compose_pill_width(
        cfg.show_icon,
        cfg.label.as_deref(),
        cfg.visual,
        &segments,
        cfg.stacked_two_line,
        m,
    )
}

fn estimate_storage_width(cfg: &StoragePillConfig, units: UnitsConfig, m: SlotMetrics) -> f32 {
    let dp = decimal_extra_chars(cfg.decimal_places);
    // Worst-case `"↓999.99 MiB/s"` (suffix `" MiB/s"` = 6) vs `"↓999.99 MB/s"` (`" MB/s"` = 5).
    let unit_chars = if units.size_standard == SizeStandard::Iec {
        6
    } else {
        5
    };
    let rate_chars = 4 + dp + unit_chars;
    let mut segments = Vec::with_capacity(3);
    if cfg.show_read {
        segments.push(chars_px(rate_chars, m.char_w));
    }
    if cfg.show_write {
        segments.push(chars_px(rate_chars, m.char_w));
    }
    if cfg.show_mount_usage {
        segments.push(chars_px(4, m.char_w));
    }
    compose_pill_width(
        cfg.show_icon,
        cfg.label.as_deref(),
        cfg.visual,
        &segments,
        cfg.stacked_two_line,
        m,
    )
}

fn estimate_network_width(cfg: &NetworkPillConfig, units: UnitsConfig, m: SlotMetrics) -> f32 {
    let dp = decimal_extra_chars(cfg.decimal_places);
    // Suffix lengths match NetUnit::format_rate: `"M"` (1), `" MiB/s"` (6), `" MB/s"` (5), `" Mbps"` (5).
    let rate_suffix_chars = match units.net {
        NetUnit::AutoCompact => 1,
        NetUnit::BytesPerSec => {
            if units.size_standard == SizeStandard::Iec {
                6
            } else {
                5
            }
        }
        NetUnit::BitsPerSec => 5,
    };
    let rate_chars = 4 + dp + rate_suffix_chars;
    let mut segments = Vec::with_capacity(3);
    if cfg.show_down {
        segments.push(chars_px(rate_chars, m.char_w));
    }
    if cfg.show_up {
        segments.push(chars_px(rate_chars, m.char_w));
    }
    if cfg.show_wifi_signal {
        segments.push(chars_px(4, m.char_w));
    }
    compose_pill_width(
        cfg.show_icon,
        cfg.label.as_deref(),
        cfg.visual,
        &segments,
        cfg.stacked_two_line,
        m,
    )
}

fn estimate_battery_width(cfg: &BatteryPillConfig, m: SlotMetrics) -> f32 {
    let dp = decimal_extra_chars(cfg.decimal_places);
    let mut segments = Vec::with_capacity(3);
    if cfg.show_percent {
        segments.push(chars_px(4, m.char_w));
    }
    if cfg.show_watts {
        segments.push(chars_px(4 + dp, m.char_w));
    }
    if cfg.show_time_remaining {
        segments.push(chars_px(6, m.char_w));
    }
    compose_pill_width(
        cfg.show_icon,
        cfg.label.as_deref(),
        cfg.visual,
        &segments,
        cfg.stacked_two_line,
        m,
    )
}

fn decimal_extra_chars(decimal_places: u8) -> usize {
    let clamped = decimal_places.min(MAX_DECIMAL_PLACES);
    if clamped == 0 {
        0
    } else {
        1 + usize::from(clamped)
    }
}

fn chars_px(char_count: usize, char_w: f32) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    {
        char_count as f32 * char_w
    }
}

fn visual_width_px(visual: PillVisual, scale: f32) -> f32 {
    let base = match visual {
        PillVisual::None => 0.0,
        PillVisual::SparklineArea | PillVisual::SparklineLine => 36.0,
        PillVisual::RadialRing => 18.0,
        PillVisual::Bar => 28.0,
        PillVisual::PerCoreMiniBars => 32.0,
    };
    base * scale
}

fn compose_pill_width(
    show_icon: bool,
    label: Option<&str>,
    visual: PillVisual,
    text_segments: &[f32],
    stacked_two_line: bool,
    m: SlotMetrics,
) -> f32 {
    let mut parts = Vec::with_capacity(4);

    if show_icon {
        parts.push(16.0 * m.scale);
    }

    if let Some(lbl) = label {
        let count = lbl.trim().chars().count();
        if count > 0 {
            parts.push(chars_px(count, m.char_w));
        }
    }

    let vis_w = visual_width_px(visual, m.scale);
    if vis_w > 0.0 {
        parts.push(vis_w);
    }

    if !text_segments.is_empty() {
        let text_w = if stacked_two_line && text_segments.len() >= 2 {
            // Two-line compact stack takes the widest line scaled slightly smaller (0.88x).
            let mid = text_segments.len().div_ceil(2);
            let line1 = join_segments(&text_segments[..mid], m.gap);
            let line2 = join_segments(&text_segments[mid..], m.gap);
            line1.max(line2) * 0.88
        } else {
            join_segments(text_segments, m.gap)
        };
        parts.push(text_w);
    }

    if parts.is_empty() {
        return 0.0;
    }

    let inner = join_segments(&parts, m.gap);
    (inner + m.pad).ceil()
}

fn join_segments(segments: &[f32], gap: f32) -> f32 {
    if segments.is_empty() {
        return 0.0;
    }
    let sum: f32 = segments.iter().copied().sum();
    #[allow(clippy::cast_precision_loss)]
    let gaps = (segments.len().saturating_sub(1)) as f32 * gap;
    sum + gaps
}

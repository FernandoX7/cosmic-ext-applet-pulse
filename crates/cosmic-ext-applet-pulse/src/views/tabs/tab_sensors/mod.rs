// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Fans & Sensors telemetry tab (`TabId::Sensors`).
//!
//! Renders:
//! 1. Top Fans quick-summary strip (when visible non-hidden fans exist) featuring cached
//!    `tiny-skia` semicircle RPM gauges (`sensor_fan_gauges[0..MAX_TAB_SENSOR_FAN_GAUGES]`),
//!    PWM duty percentages, and one-click Pin-to-Top-Bar toggles.
//! 2. Full grouped Linux `hwmon` chip tree (`coretemp`, `acpi_fan`, `spd5118` DDR5 DIMMs,
//!    `nvme` drives, `iwlwifi_1`, `acpitz`, USB-C `ucsi`, GPU `hwmon`, etc.) with friendly
//!    chip headers, sensor count badges, `hidden_sensors` filtering, and `sensor_aliases`.
//! 3. Lightweight container-based horizontal `min / cur / max / crit` range bars with
//!    semantic threshold coloring and tick indicators.
//! 4. Inline accessible **"Pin"** / **"Pinned"** pill button on every individual sensor
//!    wired to [`Message::PinSensorToTopBar`].

mod model;
mod range;
mod render;
#[cfg(test)]
mod tests;

use cosmic::Element;
use pulse_config::{AlertSeverity, ResolvedModuleColors, Rgba8};
use pulse_telemetry::SensorKind;

use crate::applet::Message;
use crate::icons::PulseIcon;
use crate::views::tabs::TabContext;

#[cfg(test)]
use model::*;
#[cfg(test)]
use range::*;

/// Fixed integer denominator used to convert `[0.0, 1.0]` ratios into `Length::FillPortion`.
const RANGE_BAR_SCALE_UNITS: u16 = 1_000;

/// Hardware category used to order `hwmon` chips deterministically and pick semantic icons/badges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum ChipCategory {
    Fan,
    Cpu,
    Gpu,
    Memory,
    Storage,
    Network,
    ThermalBoard,
    PowerSupply,
    Other,
}

impl ChipCategory {
    const fn icon(self) -> PulseIcon {
        match self {
            Self::Fan => PulseIcon::Fan,
            Self::Cpu => PulseIcon::Cpu,
            Self::Gpu => PulseIcon::Gpu,
            Self::Memory => PulseIcon::Memory,
            Self::Storage => PulseIcon::Storage,
            Self::Network => PulseIcon::Network,
            Self::ThermalBoard | Self::Other => PulseIcon::Thermal,
            Self::PowerSupply => PulseIcon::Battery,
        }
    }

    const fn default_temp_thresholds(self) -> (f32, f32) {
        match self {
            Self::Memory => (65.0, 80.0),
            Self::Storage => (65.0, 78.0),
            Self::Network | Self::ThermalBoard | Self::PowerSupply | Self::Other => (70.0, 85.0),
            Self::Cpu | Self::Gpu | Self::Fan => (75.0, 90.0),
        }
    }
}

/// Normalized horizontal `min / cur / max / crit` range bar model for a single `hwmon` sensor.
#[derive(Debug, Clone, PartialEq)]
struct SensorRangeModel {
    #[allow(dead_code)]
    scale_min: f32,
    #[allow(dead_code)]
    scale_max: f32,
    fill_ratio: f32,
    max_marker: Option<f32>,
    crit_marker: Option<f32>,
    #[allow(dead_code)]
    display_min: Option<f32>,
    #[allow(dead_code)]
    display_max: Option<f32>,
    #[allow(dead_code)]
    display_crit: Option<f32>,
    bounds_caption: String,
}

/// Prepared view model for one visible fan in the Top Fans quick-summary strip.
#[derive(Debug, Clone, PartialEq)]
struct FanSummaryModel {
    cache_slot: Option<usize>,
    canonical_key: String,
    label: String,
    display_label: String,
    subtitle: String,
    rpm: u32,
    pwm_percent: Option<f32>,
    ratio: f32,
    severity: AlertSeverity,
    stroke: Rgba8,
    value_color: Rgba8,
    label_color: Rgba8,
    pinned: bool,
    pin_a11y_description: String,
}

/// Prepared view model for a single visible sensor row inside a grouped `hwmon` chip card.
#[derive(Debug, Clone, PartialEq)]
struct SensorRowModel {
    canonical_key: String,
    #[allow(dead_code)]
    kind: SensorKind,
    channel_tag: String,
    label: String,
    display_label: String,
    formatted_value: String,
    fault: bool,
    range: SensorRangeModel,
    severity: AlertSeverity,
    bar_fill_color: Rgba8,
    bar_track_color: Rgba8,
    warn_tick_color: Rgba8,
    crit_tick_color: Rgba8,
    value_color: Rgba8,
    label_color: Rgba8,
    secondary_color: Rgba8,
    pinned: bool,
    pin_a11y_description: String,
}

/// Prepared view model for one visible grouped `hwmon` chip card.
#[derive(Debug, Clone, PartialEq)]
struct ChipGroupModel {
    #[allow(dead_code)]
    category: ChipCategory,
    #[allow(dead_code)]
    chip_name: String,
    #[allow(dead_code)]
    device_id: String,
    display_title: String,
    category_tag: Option<String>,
    icon: PulseIcon,
    icon_color: Rgba8,
    badge_color: Rgba8,
    accent_border: Option<Rgba8>,
    worst_severity: AlertSeverity,
    sensors: Vec<SensorRowModel>,
}

/// Complete pure view model backing [`view`].
#[derive(Debug, Clone, PartialEq)]
struct SensorsTabModel {
    fans: Vec<FanSummaryModel>,
    fans_worst_severity: AlertSeverity,
    fans_accent_border: Option<Rgba8>,
    chips: Vec<ChipGroupModel>,
    #[allow(dead_code)]
    total_visible_sensors: usize,
    total_raw_sensors: usize,
    hidden_sensor_count: usize,
    fan_colors: ResolvedModuleColors,
    thermal_colors: ResolvedModuleColors,
}

impl SensorsTabModel {
    fn is_empty(&self) -> bool {
        self.fans.is_empty() && self.chips.is_empty()
    }
}

/// Renders the detailed Fans & Sensors telemetry tab (`TabId::Sensors`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let tab_model = model::build_sensors_tab_model(ctx);
    render::render_sensors_tab(ctx, &tab_model)
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Fans & Sensors telemetry tab (`TabId::Sensors`).
//!
//! Renders:
//! 1. Top Fans quick-summary strip (when visible non-hidden fans exist) featuring cached
//!    `tiny-skia` semicircle RPM gauges (`sensor_fan_gauges[0..MAX_TAB_SENSOR_FAN_GAUGES]`),
//!    PWM duty percentages, and one-click Pin-to-Top-Bar toggles.
//! 2. Full grouped Linux `hwmon` chip tree (`coretemp`, `acpi_fan`, 4× `spd5118` DDR5 DIMMs,
//!    `nvme` drives, `iwlwifi_1`, `acpitz`, USB-C `ucsi`, GPU `hwmon`, etc.) with friendly
//!    chip headers, sensor count badges, `hidden_sensors` filtering, and `sensor_aliases`.
//! 3. Lightweight container-based horizontal `min / cur / max / crit` range bars with
//!    semantic threshold coloring and tick indicators (zero dynamic `canvas::Cache`
//!    allocations so 60+ sensors render smoothly at zero extra heap cost).
//! 4. Inline accessible **"Pin"** / **"Pinned"** pill button on every individual sensor
//!    wired to [`Message::PinSensorToTopBar`].

use std::collections::BTreeSet;

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, AlertThreshold, ColorSpec, MetricThresholdInput, ModuleColorOverride, ModuleId,
    ResolvedModuleColors, Rgba8, TempUnit, ThemeConfig,
};
use pulse_telemetry::{
    FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot, SensorKind,
};

use crate::applet::Message;
use crate::fl;
use crate::format::fmt_temp;
use crate::icons::PulseIcon;
use crate::views::tabs::{
    TabContext, empty_state_card, filter_pill_button, is_sensor_pinned, mono_text, section_card,
    section_card_with_accent, section_header, tab_scroll, truncate_ellipsis,
};
use crate::widgets::charts::{MAX_TAB_SENSOR_FAN_GAUGES, SemicircleGaugeConfig, semicircle_gauge};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

/// Default temperature bar floor in °C when hardware exposes no `min` bound.
const DEFAULT_TEMP_MIN_C: f32 = 0.0;

/// Default temperature bar ceiling in °C when hardware exposes no `max` / `crit` bounds.
const DEFAULT_TEMP_MAX_C: f32 = 100.0;

/// Default fan RPM ceiling used when hardware exposes neither `max` nor `pwm_percent`.
const DEFAULT_FAN_MAX_RPM: f32 = 6_000.0;

/// Default PWM duty cycle ceiling in percent.
const DEFAULT_PWM_MAX_PCT: f32 = 100.0;

/// Minimum plausible temperature `min` threshold in °C.
const MIN_PLAUSIBLE_TEMP_MIN_C: f32 = -50.0;

/// Minimum plausible high/critical temperature threshold in °C (filters `0°C` BIOS sentinels).
const MIN_PLAUSIBLE_TEMP_HIGH_C: f32 = 30.0;

/// Maximum plausible temperature threshold in °C (filters bogus unconfigured sentinels).
const MAX_PLAUSIBLE_TEMP_C: f32 = 160.0;

/// Maximum characters rendered for a chip card header title inside the 440 px popover.
const CHIP_HEADER_MAX_CHARS: usize = 26;

/// Maximum characters rendered for an individual sensor row label inside the 440 px popover.
const SENSOR_LABEL_MAX_CHARS: usize = 24;

/// Maximum characters rendered for a sensor row label when a Warn/Crit/Fault badge is inline.
const SENSOR_LABEL_BADGED_MAX_CHARS: usize = 20;

/// Maximum characters rendered for a fan label inside a 2-column Top Fans tile.
const FAN_TILE_LABEL_MAX_CHARS: usize = 18;

/// Maximum characters rendered for a chip-name fallback subtitle inside a 2-column Top Fans tile.
const FAN_TILE_SUBTITLE_MAX_CHARS: usize = 12;

/// Fixed integer denominator used to convert `[0.0, 1.0]` ratios into `Length::FillPortion`.
const RANGE_BAR_SCALE_UNITS: u16 = 1_000;

/// Logical pixel height of the horizontal sensor range bar track.
const RANGE_BAR_TRACK_HEIGHT_PX: f32 = 6.0;

/// Logical pixel height of the range bar wrapper (accommodating crisp vertical threshold ticks).
const RANGE_BAR_TOTAL_HEIGHT_PX: f32 = 8.0;

/// Minimum separation between `max` and `crit` tick ratios before suppressing the overlapping `max` tick.
const TICK_OVERLAP_EPSILON: f32 = 0.02;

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
    /// Effective scale floor in native sensor units.
    scale_min: f32,
    /// Effective scale ceiling in native sensor units (strictly greater than `scale_min`).
    scale_max: f32,
    /// Normalized fill ratio in `[0.0, 1.0]`.
    fill_ratio: f32,
    /// Optional normalized position in `[0.0, 1.0]` for the `max` / `warn` tick indicator.
    max_marker: Option<f32>,
    /// Optional normalized position in `[0.0, 1.0]` for the `crit` tick indicator.
    crit_marker: Option<f32>,
    /// Effective displayable `min` bound, when available.
    display_min: Option<f32>,
    /// Effective displayable `max` / `warn` bound, when available.
    display_max: Option<f32>,
    /// Effective displayable `crit` bound, when available.
    display_crit: Option<f32>,
    /// Compact formatted caption summarizing available bounds or effective bar scale.
    bounds_caption: String,
}

/// Prepared view model for one visible fan in the Top Fans quick-summary strip.
#[derive(Debug, Clone, PartialEq)]
struct FanSummaryModel {
    /// Dedicated slot in `ctx.ui_state.caches.sensor_fan_gauges` (`None` for 9th+ overflow fans).
    cache_slot: Option<usize>,
    /// Canonical `SensorId::canonical_key()` used for aliases, alerts, and top-bar pinning.
    canonical_key: String,
    /// Full resolved display label (honoring `sensor_aliases`) used for pinning and a11y.
    label: String,
    /// UTF-8-safe truncated label rendered inside the fan tile.
    display_label: String,
    /// Compact secondary line (e.g. `"PWM 48%"`, `"max 5400 RPM"`, or chip name).
    subtitle: String,
    /// Measured fan speed in RPM.
    rpm: u32,
    /// Optional PWM duty cycle percentage `[0.0, 100.0]`.
    pwm_percent: Option<f32>,
    /// Normalized semicircle gauge sweep ratio in `[0.0, 1.0]`.
    ratio: f32,
    /// Evaluated alert severity (from optional `alerts.sensor_overrides`).
    severity: AlertSeverity,
    /// Active arc sweep color.
    stroke: Rgba8,
    /// Centered RPM value text color.
    value_color: Rgba8,
    /// Tile label color.
    label_color: Rgba8,
    /// Whether this fan sensor is currently pinned to the COSMIC top bar.
    pinned: bool,
    /// Screen-reader description for the inline Pin/Unpin button.
    pin_a11y_description: String,
}

/// Prepared view model for a single visible sensor row inside a grouped `hwmon` chip card.
#[derive(Debug, Clone, PartialEq)]
struct SensorRowModel {
    /// Canonical `SensorId::canonical_key()`.
    canonical_key: String,
    /// Sensor measurement kind.
    kind: SensorKind,
    /// Compact kernel channel tag (e.g. `"temp1"`, `"fan1"`, `"in0"`, `"power1"`).
    channel_tag: String,
    /// Full resolved label honoring `sensor_aliases` (also sent in `PinSensorToTopBar`).
    label: String,
    /// UTF-8-safe truncated label rendered in the sensor row.
    display_label: String,
    /// Formatted current reading honoring `SensorKind` and `config.units.temp`.
    formatted_value: String,
    /// Whether the kernel reported a sensor fault (`*_fault == 1`).
    fault: bool,
    /// Normalized horizontal `min / cur / max / crit` range bar model.
    range: SensorRangeModel,
    /// Evaluated alert severity (`Normal`, `Warn`, or `Critical`).
    severity: AlertSeverity,
    /// Bar fill color.
    bar_fill_color: Rgba8,
    /// Bar background track tint base color.
    bar_track_color: Rgba8,
    /// Warning / `max` tick color.
    warn_tick_color: Rgba8,
    /// Critical / `crit` tick color.
    crit_tick_color: Rgba8,
    /// Current value text color.
    value_color: Rgba8,
    /// Sensor label color.
    label_color: Rgba8,
    /// Secondary muted caption color.
    secondary_color: Rgba8,
    /// Whether this sensor is currently pinned to the COSMIC top bar.
    pinned: bool,
    /// Screen-reader description for the inline Pin/Unpin button.
    pin_a11y_description: String,
}

/// Prepared view model for one visible grouped `hwmon` chip card.
#[derive(Debug, Clone, PartialEq)]
struct ChipGroupModel {
    /// Hardware category for ordering and iconography.
    category: ChipCategory,
    /// Raw driver chip name (e.g. `"spd5118"`, `"coretemp"`, `"acpi_fan"`, `"nvme"`).
    chip_name: String,
    /// Stable backing device identifier (e.g. `"10-0050"`, `"coretemp.0"`, `"nvme0"`).
    device_id: String,
    /// Friendly formatted header title (e.g. `"spd5118 · 10-0050"`, `"nvme0"`, `"iwlwifi_1"`).
    display_title: String,
    /// Optional concise hardware category badge (e.g. `"DDR5"`, `"CPU"`, `"NVMe"`, `"Wi-Fi"`, `"USB-C"`).
    category_tag: Option<String>,
    /// Semantic symbolic icon for the chip header.
    icon: PulseIcon,
    /// Resolved icon tint color (elevating to warn/critical when any sensor trips).
    icon_color: Rgba8,
    /// Sensor count badge color.
    badge_color: Rgba8,
    /// Optional card accent border when any sensor inside this chip is elevated.
    accent_border: Option<Rgba8>,
    /// Worst alert severity across all visible sensors in this chip.
    worst_severity: AlertSeverity,
    /// Visible (non-hidden) sensors belonging to this chip.
    sensors: Vec<SensorRowModel>,
}

/// Complete pure view model backing [`view`] so layout, grouping, range normalization,
/// aliases, hiding, and pin states remain cleanly unit-testable.
#[derive(Debug, Clone, PartialEq)]
struct SensorsTabModel {
    /// Visible (non-hidden) fans for the Top Fans quick-summary strip.
    fans: Vec<FanSummaryModel>,
    /// Worst severity across visible fans.
    fans_worst_severity: AlertSeverity,
    /// Optional accent border for the Top Fans summary card.
    fans_accent_border: Option<Rgba8>,
    /// Visible grouped `hwmon` chip cards (omitting any chip whose sensors are all hidden).
    chips: Vec<ChipGroupModel>,
    /// Total visible sensor channels displayed across chip cards.
    total_visible_sensors: usize,
    /// Total raw sensor channels present in `hwmon` before `hidden_sensors` filtering.
    total_raw_sensors: usize,
    /// Number of unique detected `hwmon` sensors hidden by `config.hidden_sensors`.
    hidden_sensor_count: usize,
    /// Base resolved fan module colors.
    fan_colors: ResolvedModuleColors,
    /// Base resolved thermal module colors.
    thermal_colors: ResolvedModuleColors,
}

impl SensorsTabModel {
    fn is_empty(&self) -> bool {
        self.fans.is_empty() && self.chips.is_empty()
    }
}

/// Renders the detailed Fans & Sensors telemetry tab (`TabId::Sensors`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = build_sensors_tab_model(ctx);

    if model.is_empty() {
        let (title, subtitle) = if model.total_raw_sensors == 0 {
            (
                fl!("tab-sensors-empty-no-sensors-title"),
                fl!("tab-sensors-empty-no-sensors-subtitle"),
            )
        } else {
            (
                fl!("tab-sensors-empty-all-hidden-title"),
                fl!(
                    "tab-sensors-empty-all-hidden-subtitle",
                    count = model.total_raw_sensors
                ),
            )
        };
        return tab_scroll(empty_state_card(
            PulseIcon::Fan,
            model.fan_colors.icon,
            title,
            subtitle,
            model.fan_colors.secondary_text,
        ));
    }

    let capacity = model.chips.len()
        + usize::from(!model.fans.is_empty())
        + usize::from(model.hidden_sensor_count > 0);
    let mut body = widget::column::with_capacity(capacity)
        .spacing(8)
        .width(Length::Fill);

    if !model.fans.is_empty() {
        body = body.push(render_fans_summary_card(&model, ctx));
    }

    for chip in &model.chips {
        body = body.push(render_chip_card(chip, &model));
    }

    if model.hidden_sensor_count > 0 {
        body = body.push(
            widget::container(muted_caption(
                fl!(
                    "tab-sensors-hidden-count",
                    count = model.hidden_sensor_count
                ),
                model.fan_colors.secondary_text,
            ))
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .padding(Padding::from([2, 0])),
        );
    }

    tab_scroll(body)
}

// ============================================================================
// UI Rendering (Frosted-Glass-Safe COSMIC Primitives)
// ============================================================================

fn render_fans_summary_card<'a>(
    model: &SensorsTabModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    let fan_count = model.fans.len();
    let count_label = fl!("tab-sensors-fans-count", count = fan_count);
    let header_icon_color = match model.fans_worst_severity {
        AlertSeverity::Normal => model.fan_colors.icon,
        AlertSeverity::Warn => model.fan_colors.warn,
        AlertSeverity::Critical => model.fan_colors.critical,
    };
    let badge_color = match model.fans_worst_severity {
        AlertSeverity::Normal => model.fan_colors.icon,
        AlertSeverity::Warn => model.fan_colors.warn,
        AlertSeverity::Critical => model.fan_colors.critical,
    };

    let gauge_fans: Vec<&FanSummaryModel> = model
        .fans
        .iter()
        .filter(|f| f.cache_slot.is_some())
        .collect();
    let overflow_fans: Vec<&FanSummaryModel> = model
        .fans
        .iter()
        .filter(|f| f.cache_slot.is_none())
        .collect();

    let gauge_count = gauge_fans.len();
    let gauge_height = if gauge_count <= 2 { 54.0 } else { 46.0 };
    let stroke_width = if gauge_count <= 2 { 5.5 } else { 5.0 };

    let mut content =
        widget::column::with_capacity(2 + gauge_count.div_ceil(2) + overflow_fans.len())
            .spacing(8)
            .width(Length::Fill)
            .push(section_header(
                PulseIcon::Fan,
                header_icon_color,
                fl!("tab-sensors-section-fans"),
                Some(status_badge(count_label, badge_color)),
            ));

    for pair in gauge_fans.chunks(2) {
        match pair {
            [left, right] => {
                let row = widget::row::with_capacity(2)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(render_fan_gauge_tile(
                        left,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                    ))
                    .push(render_fan_gauge_tile(
                        right,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                    ));
                content = content.push(row);
            }
            [only] => {
                content = content.push(render_fan_gauge_tile(
                    only,
                    &model.fan_colors,
                    ctx,
                    Length::Fill,
                    gauge_height,
                    stroke_width,
                ));
            }
            _ => {}
        }
    }

    for fan in overflow_fans {
        content = content.push(render_overflow_fan_row(fan));
    }

    section_card_with_accent(content, model.fans_accent_border)
}

fn render_fan_gauge_tile<'a>(
    fan: &FanSummaryModel,
    fan_colors: &ResolvedModuleColors,
    ctx: &TabContext<'a>,
    width: Length,
    gauge_height: f32,
    stroke_width: f32,
) -> Element<'a, Message> {
    let mut tile_col = widget::column::with_capacity(4)
        .align_x(Alignment::Center)
        .spacing(4)
        .width(Length::Fill);

    if let Some(slot) = fan.cache_slot
        && let Some(cache) = ctx.ui_state.caches.sensor_fan_gauges.get(slot)
    {
        tile_col = tile_col.push(semicircle_gauge(
            SemicircleGaugeConfig {
                ratio: fan.ratio,
                stroke: fan.stroke,
                track: fan_colors.secondary_text,
                value_text: fan.rpm.to_string(),
                value_color: fan.value_color,
                unit_text: Some(String::from("RPM")),
                unit_color: fan_colors.secondary_text,
                stroke_width,
            },
            cache,
            Length::Fill,
            gauge_height,
        ));
    }

    tile_col = tile_col.push(
        widget::text::caption(fan.display_label.clone())
            .size(11.0)
            .font(font::semibold())
            .wrapping(Wrapping::None)
            .class(theme::Text::Color(rgba8_to_color(fan.label_color))),
    );

    let meta_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(mono_text(
            fan.subtitle.clone(),
            10.0,
            fan_colors.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(render_pin_button(
            &fan.canonical_key,
            &fan.label,
            fan.pinned,
            &fan.pin_a11y_description,
        ));

    tile_col = tile_col.push(meta_row);

    widget::container(tile_col)
        .width(width)
        .padding(Padding::from([6, 8]))
        .class(theme::Container::custom(|theme| {
            let cosmic = theme.cosmic();
            let bg_layer = cosmic.background(theme.transparent);
            let base = Color::from(bg_layer.component.base);
            let fill = if theme.transparent {
                Color {
                    a: base.a.min(0.36),
                    ..base
                }
            } else {
                base.scale_alpha(0.55)
            };
            let border = if cosmic.is_high_contrast {
                Color::from(bg_layer.divider)
            } else {
                Color::from(bg_layer.divider).scale_alpha(0.35)
            };
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(fill)),
                text_color: Some(bg_layer.component.on.into()),
                border: Border {
                    color: border,
                    width: 1.0,
                    radius: cosmic.corner_radii.radius_xs.into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn render_overflow_fan_row<'a>(fan: &FanSummaryModel) -> Element<'a, Message> {
    let reading = fan.pwm_percent.filter(|p| p.is_finite()).map_or_else(
        || format!("{} RPM", fan.rpm),
        |pwm| format!("{} RPM · {:.0}%", fan.rpm, pwm.clamp(0.0, 100.0)),
    );

    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(fan.display_label.clone())
                .size(11.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(fan.label_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(reading, 11.0, fan.value_color))
        .push(render_pin_button(
            &fan.canonical_key,
            &fan.label,
            fan.pinned,
            &fan.pin_a11y_description,
        ))
        .into()
}

fn render_chip_card<'a>(chip: &ChipGroupModel, model: &SensorsTabModel) -> Element<'a, Message> {
    let sensor_count = chip.sensors.len();
    let count_text = fl!("tab-sensors-chip-sensor-count", count = sensor_count);

    let mut right_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4);

    if let Some(ref tag) = chip.category_tag {
        right_row = right_row.push(muted_caption(tag.clone(), model.fan_colors.secondary_text));
    }

    match chip.worst_severity {
        AlertSeverity::Critical => {
            right_row = right_row.push(status_badge(
                fl!("tab-sensors-badge-crit"),
                model.thermal_colors.critical,
            ));
        }
        AlertSeverity::Warn => {
            right_row = right_row.push(status_badge(
                fl!("tab-sensors-badge-warn"),
                model.thermal_colors.warn,
            ));
        }
        AlertSeverity::Normal => {}
    }

    right_row = right_row.push(status_badge(count_text, chip.badge_color));

    let mut col = widget::column::with_capacity(1 + chip.sensors.len() * 2)
        .spacing(6)
        .width(Length::Fill)
        .push(section_header(
            chip.icon,
            chip.icon_color,
            chip.display_title.clone(),
            Some(right_row.into()),
        ));

    for (idx, sensor) in chip.sensors.iter().enumerate() {
        if idx > 0 {
            col = col.push(widget::divider::horizontal::light());
        }
        col = col.push(render_sensor_row(sensor));
    }

    if chip.accent_border.is_some() {
        section_card_with_accent(col, chip.accent_border)
    } else {
        section_card(col)
    }
}

fn render_sensor_row<'a>(row: &SensorRowModel) -> Element<'a, Message> {
    let mut top_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(row.display_label.clone())
                .size(11.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(row.label_color))),
        );

    if row.fault {
        top_row = top_row.push(status_badge(
            fl!("tab-sensors-badge-fault"),
            row.crit_tick_color,
        ));
    } else {
        match row.severity {
            AlertSeverity::Critical => {
                top_row = top_row.push(status_badge(
                    fl!("tab-sensors-badge-crit"),
                    row.crit_tick_color,
                ));
            }
            AlertSeverity::Warn => {
                top_row = top_row.push(status_badge(
                    fl!("tab-sensors-badge-warn"),
                    row.warn_tick_color,
                ));
            }
            AlertSeverity::Normal => {}
        }
    }

    top_row = top_row
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            row.formatted_value.clone(),
            11.5,
            row.value_color,
        ))
        .push(render_pin_button(
            &row.canonical_key,
            &row.label,
            row.pinned,
            &row.pin_a11y_description,
        ));

    let bounds_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(mono_text(
            row.range.bounds_caption.clone(),
            9.5,
            row.secondary_color,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(row.channel_tag.clone(), 9.5, row.secondary_color));

    widget::column::with_capacity(3)
        .spacing(3)
        .width(Length::Fill)
        .push(top_row)
        .push(render_range_bar(row))
        .push(bounds_row)
        .into()
}

fn render_pin_button<'a>(
    sensor_key: &str,
    label: &str,
    pinned: bool,
    a11y_description: &str,
) -> Element<'a, Message> {
    let pill_label = if pinned {
        fl!("tab-sensors-pinned")
    } else {
        fl!("tab-sensors-pin")
    };
    filter_pill_button(
        pill_label,
        pinned,
        a11y_description,
        Message::PinSensorToTopBar {
            sensor_key: sensor_key.to_owned(),
            label: label.to_owned(),
        },
    )
}

/// Renders a lightweight container-based horizontal `min / cur / max / crit` range bar
/// with optional `max` (warn) and `crit` (critical) vertical tick indicators.
///
/// Allocates zero `canvas::Cache` handles so 60+ sensors render with minimal CPU/heap cost.
fn render_range_bar<'a>(row: &SensorRowModel) -> Element<'a, Message> {
    let fill_units = ratio_to_fill_units(row.range.fill_ratio);
    let fill_color = rgba8_to_color(row.bar_fill_color);
    let track_rgba = rgba8_to_color(row.bar_track_color);
    let track_color = Color {
        a: (track_rgba.a * 0.22).clamp(0.10, 0.30),
        ..track_rgba
    };

    let fill_bar: Element<'a, Message> = if fill_units == 0 {
        widget::space::horizontal().width(Length::Fill).into()
    } else if fill_units >= RANGE_BAR_SCALE_UNITS {
        widget::container(widget::space())
            .width(Length::Fill)
            .height(Length::Fill)
            .class(theme::Container::custom(move |_theme| {
                cosmic::iced::widget::container::Style {
                    background: Some(Background::Color(fill_color)),
                    border: Border {
                        radius: 3.0.into(),
                        ..Default::default()
                    },
                    snap: true,
                    ..Default::default()
                }
            }))
            .into()
    } else {
        let remainder = RANGE_BAR_SCALE_UNITS - fill_units;
        widget::row::with_capacity(2)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(
                widget::container(widget::space())
                    .width(Length::FillPortion(fill_units))
                    .height(Length::Fill)
                    .class(theme::Container::custom(move |_theme| {
                        cosmic::iced::widget::container::Style {
                            background: Some(Background::Color(fill_color)),
                            border: Border {
                                radius: 3.0.into(),
                                ..Default::default()
                            },
                            snap: true,
                            ..Default::default()
                        }
                    })),
            )
            .push(widget::space::horizontal().width(Length::FillPortion(remainder)))
            .into()
    };

    let track = widget::container(fill_bar)
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TRACK_HEIGHT_PX))
        .class(theme::Container::custom(move |_theme| {
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(track_color)),
                border: Border {
                    radius: 3.0.into(),
                    ..Default::default()
                },
                snap: true,
                ..Default::default()
            }
        }));

    let centered_track = widget::container(track)
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX))
        .align_y(Vertical::Center);

    let show_max_tick = match (row.range.max_marker, row.range.crit_marker) {
        (Some(m), Some(c)) => (c - m).abs() >= TICK_OVERLAP_EPSILON,
        (Some(_), None) => true,
        _ => false,
    };

    if !show_max_tick && row.range.crit_marker.is_none() {
        return centered_track.into();
    }

    let mut stack = cosmic::iced::widget::Stack::new()
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX))
        .push(centered_track);

    if show_max_tick && let Some(max_ratio) = row.range.max_marker {
        stack = stack.push(render_threshold_tick(max_ratio, row.warn_tick_color));
    }
    if let Some(crit_ratio) = row.range.crit_marker {
        stack = stack.push(render_threshold_tick(crit_ratio, row.crit_tick_color));
    }

    stack.into()
}

fn render_threshold_tick<'a>(ratio: f32, color: Rgba8) -> Element<'a, Message> {
    let left_units = ratio_to_fill_units(ratio);
    let tick_color = rgba8_to_color(color);

    let tick = widget::container(widget::space())
        .width(Length::Fixed(2.0))
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX))
        .class(theme::Container::custom(move |_theme| {
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(tick_color)),
                border: Border {
                    radius: 1.0.into(),
                    ..Default::default()
                },
                snap: true,
                ..Default::default()
            }
        }));

    let mut row = widget::row::with_capacity(3)
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX));

    if left_units > 0 {
        row = row.push(widget::space::horizontal().width(Length::FillPortion(left_units)));
    }
    row = row.push(tick);
    if left_units < RANGE_BAR_SCALE_UNITS {
        let right_units = RANGE_BAR_SCALE_UNITS - left_units;
        row = row.push(widget::space::horizontal().width(Length::FillPortion(right_units)));
    }

    row.into()
}

// ============================================================================
// Pure View-Model Construction & Range Math
// ============================================================================

fn build_sensors_tab_model(ctx: &TabContext<'_>) -> SensorsTabModel {
    let hwmon = &ctx.snapshot.hwmon;
    let fan_colors = ctx.module_colors(ModuleId::Fan, None);
    let thermal_colors = ctx.module_colors(ModuleId::Thermal, None);

    let fans = build_fan_summaries(hwmon, ctx, &fan_colors);
    let fans_worst_severity = fans
        .iter()
        .map(|f| f.severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);
    let fans_accent_border = match fans_worst_severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(fan_colors.warn),
        AlertSeverity::Critical => Some(fan_colors.critical),
    };

    let (chips, total_visible_sensors) =
        build_chip_groups(hwmon, ctx, &fan_colors, &thermal_colors);

    let mut all_raw_keys: BTreeSet<String> = BTreeSet::new();
    let mut hidden_keys: BTreeSet<String> = BTreeSet::new();
    for chip in &hwmon.chips {
        for sensor in &chip.sensors {
            let key = sensor.id.canonical_key();
            if ctx.config.is_sensor_id_hidden(&sensor.id) {
                hidden_keys.insert(key.clone());
            }
            all_raw_keys.insert(key);
        }
    }
    for fan in &hwmon.fans {
        let key = fan.id.canonical_key();
        if ctx.config.is_sensor_id_hidden(&fan.id) {
            hidden_keys.insert(key.clone());
        }
        all_raw_keys.insert(key);
    }

    SensorsTabModel {
        fans,
        fans_worst_severity,
        fans_accent_border,
        chips,
        total_visible_sensors,
        total_raw_sensors: all_raw_keys.len(),
        hidden_sensor_count: hidden_keys.len(),
        fan_colors,
        thermal_colors,
    }
}

fn build_fan_summaries(
    hwmon: &HwmonSnapshot,
    ctx: &TabContext<'_>,
    base_fan_colors: &ResolvedModuleColors,
) -> Vec<FanSummaryModel> {
    let visible: Vec<&FanReading> = hwmon
        .fans
        .iter()
        .filter(|fan| !ctx.config.is_sensor_id_hidden(&fan.id))
        .collect();

    if visible.is_empty() {
        return Vec::new();
    }

    let duplicate_generic = has_duplicate_generic_fan_labels(&visible);
    let ov = merged_override(&ctx.config.theme, ModuleId::Fan);
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let mut out = Vec::with_capacity(visible.len());
    for (vis_idx, fan) in visible.into_iter().enumerate() {
        let key = fan.id.canonical_key();
        let fallback = fallback_fan_label(fan, vis_idx, duplicate_generic);
        let label = ctx
            .config
            .resolve_sensor_id_label(&fan.id, &fallback)
            .to_owned();
        let display_label = truncate_ellipsis(&label, FAN_TILE_LABEL_MAX_CHARS);
        let ratio = compute_fan_gauge_ratio(fan);
        let subtitle = format_fan_subtitle(fan);

        let (severity, colors) = if let Some(rule) = ctx.config.alerts.sensor_overrides.get(&key) {
            #[allow(clippy::cast_precision_loss)]
            let rpm_f = fan.rpm as f32;
            let sev = evaluate_override_rule(*rule, rpm_f);
            let metric = MetricThresholdInput::new(rpm_f, rule.warn, rule.critical);
            (sev, ctx.module_colors(ModuleId::Fan, Some(metric)))
        } else if let Some(max_rpm) = fan.max_rpm.filter(|&m| m > 0)
            && fan.rpm >= max_rpm
        {
            (AlertSeverity::Warn, *base_fan_colors)
        } else {
            (AlertSeverity::Normal, *base_fan_colors)
        };

        let stroke = if stroke_threshold {
            colors.graph_stroke
        } else {
            match severity {
                AlertSeverity::Normal => colors.graph_stroke,
                AlertSeverity::Warn => colors.warn,
                AlertSeverity::Critical => colors.critical,
            }
        };
        let value_color = if text_threshold {
            colors.primary_text
        } else {
            match severity {
                AlertSeverity::Normal => colors.primary_text,
                AlertSeverity::Warn => colors.warn,
                AlertSeverity::Critical => colors.critical,
            }
        };
        let label_color = match severity {
            AlertSeverity::Normal => colors.primary_text,
            AlertSeverity::Warn => colors.warn,
            AlertSeverity::Critical => colors.critical,
        };

        let pinned = is_sensor_pinned(ctx.config, &key);
        let pin_a11y_description = pin_button_a11y_description(&label, pinned);

        out.push(FanSummaryModel {
            cache_slot: (vis_idx < MAX_TAB_SENSOR_FAN_GAUGES).then_some(vis_idx),
            canonical_key: key,
            label,
            display_label,
            subtitle,
            rpm: fan.rpm,
            pwm_percent: fan.pwm_percent.filter(|p| p.is_finite()),
            ratio,
            severity,
            stroke,
            value_color,
            label_color,
            pinned,
            pin_a11y_description,
        });
    }

    out
}

fn build_chip_groups(
    hwmon: &HwmonSnapshot,
    ctx: &TabContext<'_>,
    fan_colors: &ResolvedModuleColors,
    thermal_colors: &ResolvedModuleColors,
) -> (Vec<ChipGroupModel>, usize) {
    let mut chips_out: Vec<(ChipCategory, String, String, String, ChipGroupModel)> =
        Vec::with_capacity(hwmon.chips.len());
    let mut total_visible_sensors = 0_usize;

    for chip in &hwmon.chips {
        let visible_sensors: Vec<&HwmonSensor> = chip
            .sensors
            .iter()
            .filter(|sensor| !ctx.config.is_sensor_id_hidden(&sensor.id))
            .collect();

        if visible_sensors.is_empty() {
            continue;
        }

        let category = classify_chip_category(chip, &visible_sensors);
        let display_title =
            truncate_ellipsis(&format_chip_header_title(chip), CHIP_HEADER_MAX_CHARS);
        let category_tag = chip_category_tag(chip, category);

        let mut rows = Vec::with_capacity(visible_sensors.len());
        let mut worst_severity = AlertSeverity::Normal;

        for sensor in visible_sensors {
            let row = build_sensor_row(sensor, category, ctx, fan_colors, thermal_colors);
            if row.severity > worst_severity {
                worst_severity = row.severity;
            }
            rows.push(row);
        }

        total_visible_sensors += rows.len();

        let base_chip_accent = match category {
            ChipCategory::Fan | ChipCategory::PowerSupply => fan_colors.icon,
            ChipCategory::Cpu
            | ChipCategory::Gpu
            | ChipCategory::Memory
            | ChipCategory::Storage
            | ChipCategory::Network
            | ChipCategory::ThermalBoard
            | ChipCategory::Other => thermal_colors.icon,
        };

        let icon_color = match worst_severity {
            AlertSeverity::Normal => base_chip_accent,
            AlertSeverity::Warn => thermal_colors.warn,
            AlertSeverity::Critical => thermal_colors.critical,
        };
        let badge_color = match worst_severity {
            AlertSeverity::Normal => fan_colors.secondary_text,
            AlertSeverity::Warn => thermal_colors.warn,
            AlertSeverity::Critical => thermal_colors.critical,
        };
        let accent_border = match worst_severity {
            AlertSeverity::Normal => None,
            AlertSeverity::Warn => Some(thermal_colors.warn),
            AlertSeverity::Critical => Some(thermal_colors.critical),
        };

        let group = ChipGroupModel {
            category,
            chip_name: chip.chip_name.clone(),
            device_id: chip.device_id.clone(),
            display_title,
            category_tag,
            icon: category.icon(),
            icon_color,
            badge_color,
            accent_border,
            worst_severity,
            sensors: rows,
        };

        chips_out.push((
            category,
            chip.chip_name.to_ascii_lowercase(),
            chip.device_id.to_ascii_lowercase(),
            chip.hwmon_dir.to_ascii_lowercase(),
            group,
        ));
    }

    chips_out.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| a.3.cmp(&b.3))
    });

    (
        chips_out
            .into_iter()
            .map(|(_, _, _, _, group)| group)
            .collect(),
        total_visible_sensors,
    )
}

struct ResolvedRowPalette {
    bar_fill: Rgba8,
    bar_track: Rgba8,
    warn_tick: Rgba8,
    crit_tick: Rgba8,
    value: Rgba8,
    label: Rgba8,
    secondary: Rgba8,
}

fn resolve_sensor_row_palette(
    sensor: &HwmonSensor,
    severity: AlertSeverity,
    eval_thresholds: Option<(f32, f32)>,
    ctx: &TabContext<'_>,
    base_fan_colors: &ResolvedModuleColors,
    base_thermal_colors: &ResolvedModuleColors,
) -> ResolvedRowPalette {
    let module_id = match sensor.id.kind {
        SensorKind::Temperature => ModuleId::Thermal,
        SensorKind::Fan
        | SensorKind::Voltage
        | SensorKind::Current
        | SensorKind::Power
        | SensorKind::Pwm => ModuleId::Fan,
    };

    let base_colors = match module_id {
        ModuleId::Thermal => *base_thermal_colors,
        _ => *base_fan_colors,
    };

    let resolved = if !sensor.fault
        && sensor.value.is_finite()
        && let Some((warn, crit)) = eval_thresholds
    {
        let metric = MetricThresholdInput::new(sensor.value, warn, crit);
        ctx.module_colors(module_id, Some(metric))
    } else {
        base_colors
    };

    let ov = merged_override(&ctx.config.theme, module_id);
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let bar_fill = if stroke_threshold && !sensor.fault {
        resolved.graph_stroke
    } else {
        match severity {
            AlertSeverity::Normal => resolved.graph_stroke,
            AlertSeverity::Warn => resolved.warn,
            AlertSeverity::Critical => resolved.critical,
        }
    };

    let value = if text_threshold && !sensor.fault {
        resolved.primary_text
    } else {
        match severity {
            AlertSeverity::Normal => resolved.primary_text,
            AlertSeverity::Warn => resolved.warn,
            AlertSeverity::Critical => resolved.critical,
        }
    };

    let label = match severity {
        AlertSeverity::Normal => resolved.primary_text,
        AlertSeverity::Warn => resolved.warn,
        AlertSeverity::Critical => resolved.critical,
    };

    ResolvedRowPalette {
        bar_fill,
        bar_track: resolved.secondary_text,
        warn_tick: resolved.warn,
        crit_tick: resolved.critical,
        value,
        label,
        secondary: resolved.secondary_text,
    }
}

fn build_sensor_row(
    sensor: &HwmonSensor,
    category: ChipCategory,
    ctx: &TabContext<'_>,
    base_fan_colors: &ResolvedModuleColors,
    base_thermal_colors: &ResolvedModuleColors,
) -> SensorRowModel {
    let canonical_key = sensor.id.canonical_key();
    let channel_tag = format!("{}{}", sensor.id.kind.sysfs_prefix(), sensor.id.channel);
    let fallback_label = if sensor.label.trim().is_empty() {
        channel_tag.as_str()
    } else {
        sensor.label.trim()
    };
    let label = ctx
        .config
        .resolve_sensor_id_label(&sensor.id, fallback_label)
        .to_owned();

    let override_rule = ctx
        .config
        .alerts
        .sensor_overrides
        .get(&canonical_key)
        .copied()
        .filter(|r| r.warn.is_finite() && r.critical.is_finite());

    let (hw_min, hw_max, hw_crit) = sanitize_hw_bounds(sensor);
    let (severity, eval_thresholds) =
        evaluate_sensor_severity(sensor, category, hw_min, hw_max, hw_crit, override_rule);
    let label_max_chars = if sensor.fault || severity != AlertSeverity::Normal {
        SENSOR_LABEL_BADGED_MAX_CHARS
    } else {
        SENSOR_LABEL_MAX_CHARS
    };
    let display_label = truncate_ellipsis(&label, label_max_chars);

    let range = compute_sensor_range(
        sensor.id.kind,
        if sensor.fault { f32::NAN } else { sensor.value },
        hw_min,
        hw_max,
        hw_crit,
        override_rule,
        ctx.config.units.temp,
        sensor.fault,
    );

    let palette = resolve_sensor_row_palette(
        sensor,
        severity,
        eval_thresholds,
        ctx,
        base_fan_colors,
        base_thermal_colors,
    );

    let formatted_value = format_sensor_reading(sensor, ctx.config.units.temp);
    let pinned = is_sensor_pinned(ctx.config, &canonical_key);
    let pin_a11y_description = pin_button_a11y_description(&label, pinned);

    SensorRowModel {
        canonical_key,
        kind: sensor.id.kind,
        channel_tag,
        label,
        display_label,
        formatted_value,
        fault: sensor.fault,
        range,
        severity,
        bar_fill_color: palette.bar_fill,
        bar_track_color: palette.bar_track,
        warn_tick_color: palette.warn_tick,
        crit_tick_color: palette.crit_tick,
        value_color: palette.value,
        label_color: palette.label,
        secondary_color: palette.secondary,
        pinned,
        pin_a11y_description,
    }
}

// ============================================================================
// Chip Classification, Header Naming & Formatting Helpers
// ============================================================================

fn classify_chip_category(chip: &HwmonChip, visible_sensors: &[&HwmonSensor]) -> ChipCategory {
    let lower = chip.chip_name.trim().to_ascii_lowercase();

    if lower == "acpi_fan"
        || lower.ends_with("_fan")
        || (!visible_sensors.is_empty()
            && visible_sensors
                .iter()
                .all(|s| matches!(s.id.kind, SensorKind::Fan | SensorKind::Pwm)))
    {
        return ChipCategory::Fan;
    }

    if matches!(
        lower.as_str(),
        "coretemp"
            | "k10temp"
            | "k8temp"
            | "zenpower"
            | "fam15h_power"
            | "x86_pkg_temp"
            | "cpu_thermal"
            | "soc_thermal"
    ) {
        return ChipCategory::Cpu;
    }

    if chip.bus_class == HwmonBusClass::Gpu
        || matches!(
            lower.as_str(),
            "amdgpu" | "radeon" | "nouveau" | "i915" | "xe" | "nvidia" | "panfrost" | "v3d" | "vc4"
        )
    {
        return ChipCategory::Gpu;
    }

    if matches!(lower.as_str(), "spd5118" | "jc42" | "ee1004") {
        return ChipCategory::Memory;
    }

    if matches!(lower.as_str(), "nvme" | "drivetemp") {
        return ChipCategory::Storage;
    }

    if lower.starts_with("iwlwifi")
        || lower.starts_with("mt79")
        || lower.starts_with("ath")
        || lower.starts_with("rtw")
        || lower.starts_with("r8169")
        || lower.starts_with("igc")
        || lower.starts_with("e1000")
    {
        return ChipCategory::Network;
    }

    if chip.bus_class == HwmonBusClass::PowerSupply
        || lower.starts_with("ucsi")
        || lower.starts_with("bat")
        || lower.starts_with("sbs-")
        || lower.starts_with("hidpp_battery")
        || matches!(lower.as_str(), "ac" | "ac0" | "acad" | "adp0" | "adp1")
    {
        return ChipCategory::PowerSupply;
    }

    if lower == "acpitz"
        || lower.starts_with("pch_")
        || lower.starts_with("int340")
        || matches!(
            lower.as_str(),
            "system76"
                | "system76_acpi"
                | "thinkpad"
                | "dell_smm"
                | "dell_ddv"
                | "asus_ec_sensors"
                | "asus-ec-sensors"
                | "cros_ec"
                | "applesmc"
                | "hp_wmi"
                | "acer_wmi"
                | "msi_ec"
                | "gigabyte_wmi"
        )
    {
        return ChipCategory::ThermalBoard;
    }

    ChipCategory::Other
}

fn chip_category_tag(chip: &HwmonChip, category: ChipCategory) -> Option<String> {
    let lower = chip.chip_name.trim().to_ascii_lowercase();
    match category {
        ChipCategory::Fan => Some(fl!("tab-sensors-tag-fan")),
        ChipCategory::Cpu => Some(fl!("tab-sensors-tag-cpu")),
        ChipCategory::Gpu => Some(fl!("tab-sensors-tag-gpu")),
        ChipCategory::Memory => {
            if lower == "spd5118" {
                Some(fl!("tab-sensors-tag-ddr5"))
            } else {
                Some(fl!("tab-sensors-tag-ram"))
            }
        }
        ChipCategory::Storage => {
            if lower == "nvme" {
                Some(fl!("tab-sensors-tag-nvme"))
            } else {
                Some(fl!("tab-sensors-tag-drive"))
            }
        }
        ChipCategory::Network => {
            if lower.starts_with("iwlwifi")
                || lower.starts_with("mt79")
                || lower.starts_with("ath")
                || lower.starts_with("rtw")
            {
                Some(fl!("tab-sensors-tag-wifi"))
            } else {
                Some(fl!("tab-sensors-tag-nic"))
            }
        }
        ChipCategory::ThermalBoard => {
            if lower == "acpitz" {
                Some(fl!("tab-sensors-tag-acpi"))
            } else {
                Some(fl!("tab-sensors-tag-board"))
            }
        }
        ChipCategory::PowerSupply => {
            if lower.starts_with("ucsi") {
                Some(fl!("tab-sensors-tag-usbc"))
            } else {
                Some(fl!("tab-sensors-tag-power"))
            }
        }
        ChipCategory::Other => None,
    }
}

/// Formats a friendly chip header title combining driver name and stable `device_id`
/// (e.g. `"spd5118 · 10-0050"`, `"coretemp · coretemp.0"`, `"acpi_fan"`, `"nvme0"`,
/// `"iwlwifi_1"`, `"acpitz"`, `"ucsi · USBC000:001"`).
fn format_chip_header_title(chip: &HwmonChip) -> String {
    let raw_name = chip.chip_name.trim();
    let raw_dev = chip.device_id.trim();
    let lower_name = raw_name.to_ascii_lowercase();

    // Compact verbose kernel USB-C UCSI power-supply bridge names (`ucsi_source_psy_USBC000:001`).
    if let Some(port) = raw_name
        .strip_prefix("ucsi_source_psy_")
        .or_else(|| raw_name.strip_prefix("ucsi-source-psy-"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return format!("ucsi · {port}");
    }

    // `nvme` + `nvme0` -> concise `"nvme0"` (avoids redundant `"nvme · nvme0"`).
    if lower_name == "nvme"
        && let Some(rest) = raw_dev.strip_prefix("nvme")
        && !rest.is_empty()
        && rest.bytes().all(|b| b.is_ascii_digit())
    {
        return raw_dev.to_owned();
    }

    let base_name = if raw_name.is_empty() {
        if chip.hwmon_dir.trim().is_empty() {
            "hwmon"
        } else {
            chip.hwmon_dir.trim()
        }
    } else {
        raw_name
    };

    let dev_is_redundant = raw_dev.is_empty()
        || raw_dev.eq_ignore_ascii_case(base_name)
        || raw_dev.eq_ignore_ascii_case("virtual")
        || (!chip.hwmon_dir.is_empty() && raw_dev.eq_ignore_ascii_case(&chip.hwmon_dir));

    if dev_is_redundant {
        base_name.to_owned()
    } else {
        format!("{base_name} · {raw_dev}")
    }
}

fn format_sensor_reading(sensor: &HwmonSensor, temp_unit: TempUnit) -> String {
    if sensor.fault {
        return fl!("tab-sensors-badge-fault");
    }
    format_sensor_value(sensor.id.kind, sensor.value, temp_unit, false)
}

fn format_sensor_value(
    kind: SensorKind,
    value: f32,
    temp_unit: TempUnit,
    compact_bound: bool,
) -> String {
    if !value.is_finite() {
        return String::from("--");
    }
    let clean = if value == 0.0 { 0.0 } else { value };
    match kind {
        SensorKind::Temperature => {
            let prec = u8::from(!compact_bound);
            fmt_temp(Some(clean), temp_unit, prec).to_string()
        }
        SensorKind::Fan => {
            let rpm = if clean >= 0.0 {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                {
                    clean.round() as u32
                }
            } else {
                0
            };
            format!("{rpm} RPM")
        }
        SensorKind::Voltage => format!("{clean:.2} V"),
        SensorKind::Current => {
            if compact_bound {
                format!("{clean:.1} A")
            } else {
                format!("{clean:.2} A")
            }
        }
        SensorKind::Power => {
            if compact_bound && clean.abs() >= 10.0 && (clean - clean.round()).abs() < 0.05 {
                format!("{clean:.0} W")
            } else {
                format!("{clean:.1} W")
            }
        }
        SensorKind::Pwm => format!("{:.0}%", clean.clamp(0.0, 100.0)),
    }
}

fn format_fan_subtitle(fan: &FanReading) -> String {
    let pwm = fan.pwm_percent.filter(|p| p.is_finite());
    let max_rpm = fan.max_rpm.filter(|&m| m > 0);
    match (pwm, max_rpm) {
        (Some(p), _) => {
            let percent = format!("{:.0}", p.clamp(0.0, 100.0));
            fl!("tab-sensors-fan-pwm", percent = percent)
        }
        (None, Some(m)) => fl!("tab-sensors-fan-max", rpm = m),
        (None, None) => {
            let chip = fan.chip_name.trim();
            if chip.is_empty() {
                fl!("tab-sensors-fan-tachometer")
            } else {
                truncate_ellipsis(chip, FAN_TILE_SUBTITLE_MAX_CHARS)
            }
        }
    }
}

fn pin_button_a11y_description(label: &str, pinned: bool) -> String {
    if pinned {
        fl!("tab-sensors-unpin-a11y", label = label)
    } else {
        fl!("tab-sensors-pin-a11y", label = label)
    }
}

// ============================================================================
// Threshold Evaluation & Horizontal Range Normalization
// ============================================================================

fn sanitize_hw_bounds(sensor: &HwmonSensor) -> (Option<f32>, Option<f32>, Option<f32>) {
    let valid_min = |v: f32| -> bool {
        if !v.is_finite() {
            return false;
        }
        match sensor.id.kind {
            SensorKind::Temperature => {
                (MIN_PLAUSIBLE_TEMP_MIN_C..=MAX_PLAUSIBLE_TEMP_C).contains(&v)
            }
            SensorKind::Fan => (0.0..=25_000.0).contains(&v),
            SensorKind::Voltage | SensorKind::Pwm => (0.0..=100.0).contains(&v),
            SensorKind::Current => (0.0..=500.0).contains(&v),
            SensorKind::Power => (0.0..=2_000.0).contains(&v),
        }
    };

    let valid_high = |v: f32| -> bool {
        if !v.is_finite() {
            return false;
        }
        match sensor.id.kind {
            SensorKind::Temperature => {
                (MIN_PLAUSIBLE_TEMP_HIGH_C..=MAX_PLAUSIBLE_TEMP_C).contains(&v)
            }
            SensorKind::Fan => v > 0.0 && v <= 25_000.0,
            SensorKind::Voltage => v > 0.0 && v <= 100.0,
            SensorKind::Current => v > 0.0 && v <= 500.0,
            SensorKind::Power => v > 0.0 && v <= 2_000.0,
            SensorKind::Pwm => (0.0..=100.0).contains(&v),
        }
    };

    let mut min = sensor.min.filter(|&v| valid_min(v));
    let max = sensor.max.filter(|&v| valid_high(v));
    let crit = sensor.crit.filter(|&v| valid_high(v));

    // Drop inverted/corrupt `min` that exceeds reported `max` or `crit`.
    if let Some(lo) = min
        && (max.is_some_and(|hi| lo >= hi) || crit.is_some_and(|cr| lo >= cr))
    {
        min = None;
    }

    (min, max, crit)
}

fn evaluate_override_rule(rule: AlertThreshold, value: f32) -> AlertSeverity {
    if !value.is_finite() || !rule.warn.is_finite() || !rule.critical.is_finite() {
        return AlertSeverity::Normal;
    }
    if rule.critical < rule.warn {
        rule.evaluate_low(value)
    } else {
        rule.evaluate_high(value)
    }
}

fn evaluate_sensor_severity(
    sensor: &HwmonSensor,
    category: ChipCategory,
    hw_min: Option<f32>,
    hw_max: Option<f32>,
    hw_crit: Option<f32>,
    override_rule: Option<AlertThreshold>,
) -> (AlertSeverity, Option<(f32, f32)>) {
    if sensor.fault {
        return (AlertSeverity::Critical, None);
    }
    if !sensor.value.is_finite() {
        return (AlertSeverity::Normal, None);
    }

    if let Some(rule) = override_rule {
        let sev = evaluate_override_rule(rule, sensor.value);
        return (sev, Some((rule.warn, rule.critical)));
    }

    match sensor.id.kind {
        SensorKind::Temperature => {
            let (warn, crit) = match (hw_max, hw_crit) {
                (Some(h), Some(c)) if h < c => (h, c),
                (_, Some(c)) => ((c - 10.0).max(MIN_PLAUSIBLE_TEMP_HIGH_C), c),
                (Some(h), None) => (h, (h + 10.0).min(115.0)),
                (None, None) => category.default_temp_thresholds(),
            };
            let sev = AlertThreshold::new(warn, crit, false).evaluate_high(sensor.value);
            (sev, Some((warn, crit)))
        }
        SensorKind::Fan | SensorKind::Current | SensorKind::Power => {
            let sev = if hw_crit.is_some_and(|c| sensor.value >= c) {
                AlertSeverity::Critical
            } else if hw_max.is_some_and(|m| sensor.value >= m) {
                AlertSeverity::Warn
            } else {
                AlertSeverity::Normal
            };
            let thresholds = match (hw_max, hw_crit) {
                (Some(m), Some(c)) if m < c => Some((m, c)),
                (Some(m), None) => Some((m, m * 1.15)),
                (None, Some(c)) => Some((c * 0.85, c)),
                _ => None,
            };
            (sev, thresholds)
        }
        SensorKind::Voltage => {
            let sev = if hw_crit.is_some_and(|c| sensor.value >= c) {
                AlertSeverity::Critical
            } else if hw_max.is_some_and(|m| sensor.value > m)
                || hw_min.is_some_and(|lo| lo > 0.0 && sensor.value < lo)
            {
                AlertSeverity::Warn
            } else {
                AlertSeverity::Normal
            };
            let thresholds = match (hw_max, hw_crit) {
                (Some(m), Some(c)) if m < c => Some((m, c)),
                (Some(m), None) => Some((m, m * 1.1)),
                (None, Some(c)) => Some((c * 0.9, c)),
                _ => None,
            };
            (sev, thresholds)
        }
        SensorKind::Pwm => (AlertSeverity::Normal, None),
    }
}

/// Computes normalized `[0.0, 1.0]` range fill and optional `max`/`crit` threshold tick markers.
///
/// Guarantees finite outputs with `scale_max > scale_min` and never divides by zero or produces
/// `NaN` even when bounds are absent, equal, inverted, or non-finite.
#[allow(clippy::too_many_arguments)]
fn compute_sensor_range(
    kind: SensorKind,
    value: f32,
    hw_min: Option<f32>,
    hw_max: Option<f32>,
    hw_crit: Option<f32>,
    override_rule: Option<AlertThreshold>,
    temp_unit: TempUnit,
    fault: bool,
) -> SensorRangeModel {
    let (default_min, default_max) = default_domain_range(kind, value);

    // Override thresholds supersede hardware max/crit markers when configured for high-is-bad sensors.
    let (display_max, display_crit) = if let Some(rule) = override_rule {
        if rule.critical >= rule.warn {
            (Some(rule.warn), Some(rule.critical))
        } else {
            (hw_max, hw_crit)
        }
    } else {
        (hw_max, hw_crit)
    };
    let display_min = hw_min;

    let mut scale_min = display_min.unwrap_or(default_min);
    if value.is_finite() && value < scale_min {
        scale_min = value;
    }

    let mut scale_max = match (display_max, display_crit) {
        (Some(m), Some(c)) => m.max(c),
        (None, Some(c)) => c,
        (Some(m), None) => match kind {
            SensorKind::Temperature => m.max(default_max),
            SensorKind::Pwm => DEFAULT_PWM_MAX_PCT,
            _ => (m * 1.15).max(default_min + fallback_span(kind)),
        },
        (None, None) => default_max,
    };

    if value.is_finite() && value > scale_max {
        scale_max = value;
    }

    let mut span = scale_max - scale_min;
    if !span.is_finite() || span <= f32::EPSILON {
        scale_max = scale_min + fallback_span(kind);
        span = scale_max - scale_min;
    }

    let normalize = |v: f32| -> f32 {
        if !v.is_finite() {
            return 0.0;
        }
        let ratio = (v - scale_min) / span;
        if ratio.is_finite() {
            ratio.clamp(0.0, 1.0)
        } else {
            0.0
        }
    };

    let fill_ratio = if fault || !value.is_finite() {
        0.0
    } else {
        normalize(value)
    };
    let max_marker = display_max.map(normalize);
    let crit_marker = display_crit.map(normalize);

    let bounds_caption = format_bounds_caption(
        kind,
        display_min,
        display_max,
        display_crit,
        scale_min,
        scale_max,
        temp_unit,
        fault,
    );

    SensorRangeModel {
        scale_min,
        scale_max,
        fill_ratio,
        max_marker,
        crit_marker,
        display_min,
        display_max,
        display_crit,
        bounds_caption,
    }
}

fn default_domain_range(kind: SensorKind, value: f32) -> (f32, f32) {
    let v = if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    };
    match kind {
        SensorKind::Temperature => (DEFAULT_TEMP_MIN_C, DEFAULT_TEMP_MAX_C),
        SensorKind::Fan => (0.0, DEFAULT_FAN_MAX_RPM),
        SensorKind::Voltage => {
            let max_v = if v <= 2.0 {
                2.0
            } else if v <= 5.5 {
                5.5
            } else if v <= 15.0 {
                15.0
            } else if v <= 24.0 {
                24.0
            } else {
                (v * 1.25).ceil()
            };
            (0.0, max_v)
        }
        SensorKind::Current => {
            let max_a = if v <= 5.0 {
                5.0
            } else if v <= 20.0 {
                20.0
            } else {
                (v * 1.25).ceil()
            };
            (0.0, max_a)
        }
        SensorKind::Power => {
            let max_w = if v <= 25.0 {
                25.0
            } else if v <= 100.0 {
                100.0
            } else if v <= 300.0 {
                300.0
            } else {
                (v * 1.25).ceil()
            };
            (0.0, max_w)
        }
        SensorKind::Pwm => (0.0, DEFAULT_PWM_MAX_PCT),
    }
}

const fn fallback_span(kind: SensorKind) -> f32 {
    match kind {
        SensorKind::Temperature | SensorKind::Pwm | SensorKind::Power => 100.0,
        SensorKind::Fan => DEFAULT_FAN_MAX_RPM,
        SensorKind::Voltage => 5.0,
        SensorKind::Current => 10.0,
    }
}

#[allow(clippy::too_many_arguments)]
fn format_bounds_caption(
    kind: SensorKind,
    display_min: Option<f32>,
    display_max: Option<f32>,
    display_crit: Option<f32>,
    scale_min: f32,
    scale_max: f32,
    temp_unit: TempUnit,
    fault: bool,
) -> String {
    if fault {
        return fl!("tab-sensors-fault-reported");
    }

    let mut parts: Vec<String> = Vec::with_capacity(3);
    if let Some(lo) = display_min {
        let value = format_sensor_value(kind, lo, temp_unit, true);
        parts.push(fl!("tab-sensors-bound-min", value = value));
    }
    if let Some(hi) = display_max {
        let value = format_sensor_value(kind, hi, temp_unit, true);
        parts.push(fl!("tab-sensors-bound-max", value = value));
    }
    if let Some(cr) = display_crit {
        let value = format_sensor_value(kind, cr, temp_unit, true);
        parts.push(fl!("tab-sensors-bound-crit", value = value));
    }

    if !parts.is_empty() {
        return parts.join(" · ");
    }

    let lo_str = format_sensor_value(kind, scale_min, temp_unit, true);
    let hi_str = format_sensor_value(kind, scale_max, temp_unit, true);
    fl!("tab-sensors-bound-range", min = lo_str, max = hi_str)
}

fn ratio_to_fill_units(ratio: f32) -> u16 {
    if !ratio.is_finite() || ratio <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let raw = (ratio.clamp(0.0, 1.0) * f32::from(RANGE_BAR_SCALE_UNITS)).round() as u16;
    raw.min(RANGE_BAR_SCALE_UNITS)
}

fn compute_fan_gauge_ratio(fan: &FanReading) -> f32 {
    if let Some(pwm) = fan.pwm_percent.filter(|p| p.is_finite())
        && (pwm > 0.0 || fan.rpm == 0)
    {
        return (pwm / 100.0).clamp(0.0, 1.0);
    }

    #[allow(clippy::cast_precision_loss)]
    let max_rpm = fan
        .max_rpm
        .filter(|&m| m > 0)
        .map_or(DEFAULT_FAN_MAX_RPM, |m| m as f32);

    #[allow(clippy::cast_precision_loss)]
    (fan.rpm as f32 / max_rpm).clamp(0.0, 1.0)
}

fn has_duplicate_generic_fan_labels(fans: &[&FanReading]) -> bool {
    let mut seen: Vec<String> = Vec::with_capacity(fans.len());
    for fan in fans {
        if is_generic_fan_label(&fan.label) {
            let norm = fan.label.trim().to_ascii_lowercase();
            if seen.contains(&norm) {
                return true;
            }
            seen.push(norm);
        }
    }
    false
}

fn fallback_fan_label(fan: &FanReading, visible_pos: usize, duplicate_generic: bool) -> String {
    let trimmed = fan.label.trim();
    if is_generic_fan_label(trimmed) {
        if duplicate_generic {
            let index = visible_pos + 1;
            return fl!("tab-sensors-fan-numbered", index = index);
        }
        let num = trimmed
            .get(3..)
            .and_then(|digits| digits.parse::<u32>().ok())
            .filter(|&n| n > 0)
            .or_else(|| (fan.id.channel > 0).then_some(fan.id.channel))
            .unwrap_or_else(|| u32::try_from(visible_pos + 1).unwrap_or(1));
        return fl!("tab-sensors-fan-numbered", index = num);
    }
    trimmed.to_owned()
}

fn is_generic_fan_label(label: &str) -> bool {
    let trimmed = label.trim();
    if trimmed.is_empty() {
        return true;
    }
    let Some((head, tail)) = trimmed.split_at_checked(3) else {
        return false;
    };
    head.eq_ignore_ascii_case("fan") && !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit())
}

fn merged_override(theme: &ThemeConfig, module: ModuleId) -> ModuleColorOverride {
    theme.module_overrides.get(&module).map_or_else(
        || theme.global_override.clone(),
        |module_ov| module_ov.merge_over(&theme.global_override),
    )
}

const fn is_threshold_spec(spec: Option<&ColorSpec>) -> bool {
    matches!(spec, Some(ColorSpec::Threshold { .. }))
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use pulse_config::{
        AlertThreshold, FanSensorPillConfig, FanSensorTarget, PulseConfig, TempUnit, ThemeContext,
        TopBarItem,
    };
    use pulse_telemetry::{
        FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot, SensorId, SensorKind,
        SystemSnapshot,
    };

    use super::*;
    use crate::views::tabs::TabUiState;

    fn make_sensor(
        chip_name: &str,
        device_id: &str,
        kind: SensorKind,
        channel: u32,
        label: &str,
        value: f32,
        bounds: (Option<f32>, Option<f32>, Option<f32>),
    ) -> HwmonSensor {
        let (min, max, crit) = bounds;
        HwmonSensor {
            id: SensorId {
                chip_name: chip_name.to_owned(),
                device_id: device_id.to_owned(),
                kind,
                channel,
            },
            label: label.to_owned(),
            value,
            min,
            max,
            crit,
            fault: false,
        }
    }

    fn make_fan(
        chip_name: &str,
        device_id: &str,
        channel: u32,
        label: &str,
        rpm: u32,
        max_rpm: Option<u32>,
        pwm_percent: Option<f32>,
    ) -> FanReading {
        FanReading {
            id: SensorId {
                chip_name: chip_name.to_owned(),
                device_id: device_id.to_owned(),
                kind: SensorKind::Fan,
                channel,
            },
            chip_name: chip_name.to_owned(),
            device_id: device_id.to_owned(),
            label: label.to_owned(),
            rpm,
            min_rpm: Some(0),
            max_rpm,
            pwm_percent,
        }
    }

    fn cpu_and_fan_chips() -> Vec<HwmonChip> {
        vec![
            HwmonChip {
                hwmon_dir: String::from("hwmon3"),
                chip_name: String::from("coretemp"),
                device_id: String::from("coretemp.0"),
                device_path: None,
                bus_class: HwmonBusClass::FastPlatform,
                sensors: vec![
                    make_sensor(
                        "coretemp",
                        "coretemp.0",
                        SensorKind::Temperature,
                        1,
                        "Package id 0",
                        58.0,
                        (None, Some(85.0), Some(105.0)),
                    ),
                    make_sensor(
                        "coretemp",
                        "coretemp.0",
                        SensorKind::Temperature,
                        2,
                        "Core 0",
                        54.0,
                        (None, Some(85.0), Some(105.0)),
                    ),
                ],
            },
            HwmonChip {
                hwmon_dir: String::from("hwmon4"),
                chip_name: String::from("acpi_fan"),
                device_id: String::from("INTC1063:00"),
                device_path: None,
                bus_class: HwmonBusClass::SlowBus,
                sensors: vec![
                    make_sensor(
                        "acpi_fan",
                        "INTC1063:00",
                        SensorKind::Fan,
                        1,
                        "fan1",
                        2400.0,
                        (Some(0.0), Some(5200.0), None),
                    ),
                    make_sensor(
                        "acpi_fan",
                        "INTC1063:00",
                        SensorKind::Pwm,
                        1,
                        "pwm1",
                        46.0,
                        (Some(0.0), Some(100.0), None),
                    ),
                ],
            },
            HwmonChip {
                hwmon_dir: String::from("hwmon5"),
                chip_name: String::from("acpi_fan"),
                device_id: String::from("INTC1063:01"),
                device_path: None,
                bus_class: HwmonBusClass::SlowBus,
                sensors: vec![make_sensor(
                    "acpi_fan",
                    "INTC1063:01",
                    SensorKind::Fan,
                    1,
                    "fan1",
                    2200.0,
                    (Some(0.0), Some(5200.0), None),
                )],
            },
        ]
    }

    fn dimm_and_storage_chips() -> Vec<HwmonChip> {
        let mut chips = Vec::new();
        // 4× spd5118 DDR5 DIMMs inserted out of order to verify deterministic sorting.
        for (hwmon_idx, addr, temp) in [
            (9, "10-0053", 43.5),
            (6, "10-0050", 41.25),
            (8, "10-0052", 42.0),
            (7, "10-0051", 44.75),
        ] {
            chips.push(HwmonChip {
                hwmon_dir: format!("hwmon{hwmon_idx}"),
                chip_name: String::from("spd5118"),
                device_id: addr.to_owned(),
                device_path: None,
                bus_class: HwmonBusClass::SlowBus,
                sensors: vec![make_sensor(
                    "spd5118",
                    addr,
                    SensorKind::Temperature,
                    1,
                    "temp1",
                    temp,
                    (Some(0.0), Some(85.0), Some(95.0)),
                )],
            });
        }

        chips.push(HwmonChip {
            hwmon_dir: String::from("hwmon2"),
            chip_name: String::from("nvme"),
            device_id: String::from("nvme0"),
            device_path: None,
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![
                make_sensor(
                    "nvme",
                    "nvme0",
                    SensorKind::Temperature,
                    1,
                    "Composite",
                    46.0,
                    (Some(-10.0), Some(81.0), Some(85.0)),
                ),
                make_sensor(
                    "nvme",
                    "nvme0",
                    SensorKind::Temperature,
                    2,
                    "Sensor 1",
                    51.0,
                    (None, Some(81.0), Some(85.0)),
                ),
            ],
        });

        chips
    }

    fn board_and_gpu_chips() -> Vec<HwmonChip> {
        vec![
            HwmonChip {
                hwmon_dir: String::from("hwmon10"),
                chip_name: String::from("iwlwifi_1"),
                device_id: String::from("iwlwifi_1"),
                device_path: None,
                bus_class: HwmonBusClass::SlowBus,
                sensors: vec![make_sensor(
                    "iwlwifi_1",
                    "iwlwifi_1",
                    SensorKind::Temperature,
                    1,
                    "temp1",
                    49.0,
                    (None, None, None),
                )],
            },
            HwmonChip {
                hwmon_dir: String::from("hwmon0"),
                chip_name: String::from("acpitz"),
                device_id: String::from("acpitz"),
                device_path: None,
                bus_class: HwmonBusClass::FastPlatform,
                sensors: vec![make_sensor(
                    "acpitz",
                    "acpitz",
                    SensorKind::Temperature,
                    1,
                    "temp1",
                    40.0,
                    (None, None, Some(108.0)),
                )],
            },
            HwmonChip {
                hwmon_dir: String::from("hwmon11"),
                chip_name: String::from("ucsi_source_psy_USBC000:001"),
                device_id: String::from("USBC000:001"),
                device_path: None,
                bus_class: HwmonBusClass::PowerSupply,
                sensors: vec![
                    make_sensor(
                        "ucsi_source_psy_USBC000:001",
                        "USBC000:001",
                        SensorKind::Voltage,
                        0,
                        "in0",
                        20.0,
                        (Some(5.0), Some(20.5), None),
                    ),
                    make_sensor(
                        "ucsi_source_psy_USBC000:001",
                        "USBC000:001",
                        SensorKind::Current,
                        1,
                        "curr1",
                        3.25,
                        (None, Some(5.0), None),
                    ),
                ],
            },
            HwmonChip {
                hwmon_dir: String::from("hwmon12"),
                chip_name: String::from("amdgpu"),
                device_id: String::from("0000:03:00.0"),
                device_path: None,
                bus_class: HwmonBusClass::Gpu,
                sensors: vec![
                    make_sensor(
                        "amdgpu",
                        "0000:03:00.0",
                        SensorKind::Temperature,
                        1,
                        "edge",
                        52.0,
                        (None, Some(90.0), Some(100.0)),
                    ),
                    make_sensor(
                        "amdgpu",
                        "0000:03:00.0",
                        SensorKind::Power,
                        1,
                        "PPT",
                        28.5,
                        (None, Some(120.0), None),
                    ),
                ],
            },
        ]
    }

    /// Builds a realistic workstation snapshot with `coretemp`, dual `acpi_fan`,
    /// 4× `spd5118` DDR5 DIMMs, `nvme0`, `iwlwifi_1`, `acpitz`, USB-C `ucsi`, and GPU hwmon.
    fn rich_workstation_snapshot() -> SystemSnapshot {
        let mut chips = cpu_and_fan_chips();
        chips.extend(dimm_and_storage_chips());
        chips.extend(board_and_gpu_chips());

        let fans = vec![
            make_fan(
                "acpi_fan",
                "INTC1063:00",
                1,
                "fan1",
                2400,
                Some(5200),
                Some(46.0),
            ),
            make_fan(
                "acpi_fan",
                "INTC1063:01",
                1,
                "fan1",
                2200,
                Some(5200),
                Some(42.0),
            ),
        ];

        SystemSnapshot {
            hwmon: HwmonSnapshot { chips, fans },
            ..Default::default()
        }
    }

    fn build_ctx<'a>(
        config: &'a PulseConfig,
        snapshot: &'a SystemSnapshot,
        ui_state: &'a TabUiState,
    ) -> TabContext<'a> {
        TabContext::new(
            config,
            snapshot,
            &[],
            &[],
            ThemeContext::default(),
            ui_state,
            false,
            false,
        )
    }

    #[test]
    fn full_grouped_workstation_chip_tree_orders_labels_and_renders_cleanly() {
        let cfg = PulseConfig::default();
        let snap = rich_workstation_snapshot();
        let ui = TabUiState::new();
        let ctx = build_ctx(&cfg, &snap, &ui);

        let model = build_sensors_tab_model(&ctx);
        assert!(!model.is_empty());

        // Top Fans quick-summary strip shows both acpi_fan tachometers with unique cache slots & PWM.
        assert_eq!(model.fans.len(), 2);
        assert_eq!(model.fans[0].cache_slot, Some(0));
        assert_eq!(model.fans[1].cache_slot, Some(1));
        assert_eq!(model.fans[0].label, "Fan 1");
        assert_eq!(model.fans[1].label, "Fan 2");
        assert_eq!(model.fans[0].subtitle, "PWM 46%");
        assert!((model.fans[0].ratio - 0.46).abs() < 0.001);

        // Verify all 12 chips are present, grouped deterministically by category, and cleanly titled.
        let titles: Vec<&str> = model
            .chips
            .iter()
            .map(|c| c.display_title.as_str())
            .collect();
        assert_eq!(
            titles,
            vec![
                "acpi_fan · INTC1063:00",
                "acpi_fan · INTC1063:01",
                "coretemp · coretemp.0",
                "amdgpu · 0000:03:00.0",
                "spd5118 · 10-0050",
                "spd5118 · 10-0051",
                "spd5118 · 10-0052",
                "spd5118 · 10-0053",
                "nvme0",
                "iwlwifi_1",
                "acpitz",
                "ucsi · USBC000:001",
            ]
        );

        // Verify formatting across all 6 SensorKind variants.
        let ucsi = model
            .chips
            .iter()
            .find(|c| c.display_title == "ucsi · USBC000:001")
            .expect("ucsi chip present");
        assert_eq!(ucsi.sensors[0].formatted_value, "20.00 V");
        assert_eq!(ucsi.sensors[1].formatted_value, "3.25 A");

        let gpu = model
            .chips
            .iter()
            .find(|c| c.chip_name == "amdgpu")
            .expect("amdgpu chip present");
        assert_eq!(gpu.sensors[0].formatted_value, "52.0°C");
        assert_eq!(gpu.sensors[1].formatted_value, "28.5 W");

        let fan_chip = &model.chips[0];
        assert_eq!(fan_chip.sensors[0].formatted_value, "2400 RPM");
        assert_eq!(fan_chip.sensors[1].formatted_value, "46%");

        // Smoke-check full Element construction (must not panic).
        let _element = view(&ctx);
    }

    #[test]
    fn min_cur_max_crit_range_normalization_handles_bounds_defaults_and_edge_cases() {
        // Explicit hardware min/max/crit on DDR5 DIMM (0 / 47.5 / 85 / 95 °C).
        let r = compute_sensor_range(
            SensorKind::Temperature,
            47.5,
            Some(0.0),
            Some(85.0),
            Some(95.0),
            None,
            TempUnit::Celsius,
            false,
        );
        assert!((r.scale_min - 0.0).abs() < f32::EPSILON);
        assert!((r.scale_max - 95.0).abs() < f32::EPSILON);
        assert!((r.fill_ratio - 0.5).abs() < 1e-4);
        assert!((r.max_marker.unwrap() - (85.0 / 95.0)).abs() < 1e-4);
        assert!((r.crit_marker.unwrap() - 1.0).abs() < 1e-4);
        assert_eq!(r.bounds_caption, "min 0°C · max 85°C · crit 95°C");

        // Absent bounds fall back cleanly to 0..100°C for temperatures and 0..6000 RPM for fans.
        let temp_default = compute_sensor_range(
            SensorKind::Temperature,
            42.0,
            None,
            None,
            None,
            None,
            TempUnit::Celsius,
            false,
        );
        assert!((temp_default.fill_ratio - 0.42).abs() < 1e-4);
        assert!(temp_default.max_marker.is_none());
        assert!(temp_default.crit_marker.is_none());
        assert_eq!(temp_default.bounds_caption, "range 0°C–100°C");

        let fan_default = compute_sensor_range(
            SensorKind::Fan,
            3000.0,
            None,
            None,
            None,
            None,
            TempUnit::Celsius,
            false,
        );
        assert!((fan_default.fill_ratio - 0.5).abs() < 1e-4);
        assert_eq!(fan_default.bounds_caption, "range 0 RPM–6000 RPM");

        // Degenerate / zero-span / NaN / over-crit inputs must NEVER divide by zero or produce NaN.
        let nan_case = compute_sensor_range(
            SensorKind::Temperature,
            f32::NAN,
            Some(50.0),
            Some(50.0),
            Some(50.0),
            None,
            TempUnit::Celsius,
            false,
        );
        assert!(nan_case.fill_ratio.is_finite());
        assert_eq!(nan_case.fill_ratio, 0.0);
        assert!(nan_case.scale_max > nan_case.scale_min);

        // Reading above crit expands scale_max so crit_marker visibly sits below 1.0.
        let over_crit = compute_sensor_range(
            SensorKind::Temperature,
            110.0,
            Some(0.0),
            Some(85.0),
            Some(100.0),
            None,
            TempUnit::Celsius,
            false,
        );
        assert!((over_crit.fill_ratio - 1.0).abs() < 1e-4);
        assert!(over_crit.crit_marker.unwrap() < 0.95);
        assert!(over_crit.max_marker.unwrap() < over_crit.crit_marker.unwrap());

        // Fahrenheit unit conversion applies cleanly to bounds caption.
        let f_case = compute_sensor_range(
            SensorKind::Temperature,
            50.0,
            Some(0.0),
            Some(100.0),
            None,
            None,
            TempUnit::Fahrenheit,
            false,
        );
        assert_eq!(f_case.bounds_caption, "min 32°F · max 212°F");
    }

    #[test]
    fn sensor_aliases_and_hidden_sensors_filter_rows_and_omit_fully_hidden_chips() {
        let mut cfg = PulseConfig::default();
        // Hide the entire iwlwifi_1 chip's only sensor, one of coretemp's sensors, and Fan 2.
        cfg.hidden_sensors
            .insert(String::from("iwlwifi_1/iwlwifi_1/temp1"));
        cfg.hidden_sensors
            .insert(String::from("coretemp/coretemp.0/temp2"));
        cfg.hidden_sensors
            .insert(String::from("acpi_fan/INTC1063:01/fan1"));

        // Apply custom user aliases for DDR5 DIMM 0 and Fan 1.
        cfg.sensor_aliases.insert(
            String::from("spd5118/10-0050/temp1"),
            String::from("RAM Slot A1"),
        );
        cfg.sensor_aliases.insert(
            String::from("acpi_fan/INTC1063:00/fan1"),
            String::from("CPU Blower"),
        );

        let snap = rich_workstation_snapshot();
        let ui = TabUiState::new();
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);

        // Hidden Fan 2 is omitted from both Top Fans strip and chip tree.
        assert_eq!(model.fans.len(), 1);
        assert_eq!(model.fans[0].label, "CPU Blower");
        assert_eq!(
            model.fans[0].pin_a11y_description,
            "Pin CPU Blower to top bar"
        );
        assert!(
            !model.chips.iter().any(|c| c.device_id == "INTC1063:01"),
            "chip with all sensors hidden must be omitted"
        );

        // iwlwifi_1 was fully hidden and must be completely omitted.
        assert!(
            !model.chips.iter().any(|c| c.chip_name == "iwlwifi_1"),
            "fully hidden chip must be omitted"
        );

        // coretemp retains only temp1 (Package id 0); temp2 (Core 0) is hidden.
        let coretemp = model
            .chips
            .iter()
            .find(|c| c.chip_name == "coretemp")
            .expect("coretemp still visible");
        assert_eq!(coretemp.sensors.len(), 1);
        assert_eq!(coretemp.sensors[0].label, "Package id 0");

        // DDR5 DIMM 0 uses its configured alias for both display and Pin-to-Top-Bar a11y.
        let dimm0 = model
            .chips
            .iter()
            .find(|c| c.device_id == "10-0050")
            .expect("DIMM 0 visible");
        assert_eq!(dimm0.sensors[0].label, "RAM Slot A1");
        assert_eq!(
            dimm0.sensors[0].pin_a11y_description,
            "Pin RAM Slot A1 to top bar"
        );
        assert_eq!(model.hidden_sensor_count, 3);

        let _element = view(&ctx);
    }

    #[test]
    fn pinned_and_unpinned_sensor_button_states_sync_with_top_bar_config() {
        let mut cfg = PulseConfig::default();
        let dimm_key = "spd5118/10-0050/temp1";
        let fan_key = "acpi_fan/INTC1063:00/fan1";
        cfg.sensor_aliases
            .insert(dimm_key.to_owned(), String::from("DDR5 A1"));
        cfg.top_bar
            .items
            .push(TopBarItem::FanSensor(FanSensorPillConfig {
                target: FanSensorTarget::SpecificSensor(dimm_key.to_owned()),
                label: Some(String::from("DDR5 A1")),
                ..FanSensorPillConfig::default()
            }));
        cfg.top_bar
            .items
            .push(TopBarItem::FanSensor(FanSensorPillConfig {
                target: FanSensorTarget::SpecificSensor(fan_key.to_owned()),
                label: Some(String::from("Fan 1")),
                ..FanSensorPillConfig::default()
            }));

        let snap = rich_workstation_snapshot();
        let ui = TabUiState::new();
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);

        // Pinned fan is marked pinned in BOTH Top Fans strip and acpi_fan chip card.
        assert!(model.fans[0].pinned);
        assert_eq!(
            model.fans[0].pin_a11y_description,
            "Unpin Fan 1 from top bar"
        );
        assert!(!model.fans[1].pinned);
        assert_eq!(model.fans[1].pin_a11y_description, "Pin Fan 2 to top bar");

        let fan_chip = model
            .chips
            .iter()
            .find(|c| c.device_id == "INTC1063:00")
            .expect("fan chip");
        assert!(fan_chip.sensors[0].pinned);
        assert!(!fan_chip.sensors[1].pinned);

        // Pinned DDR5 DIMM 0 shows Unpin a11y with alias; DIMM 1 shows Pin.
        let dimm0 = model
            .chips
            .iter()
            .find(|c| c.device_id == "10-0050")
            .expect("DIMM 0");
        assert!(dimm0.sensors[0].pinned);
        assert_eq!(
            dimm0.sensors[0].pin_a11y_description,
            "Unpin DDR5 A1 from top bar"
        );

        let dimm1 = model
            .chips
            .iter()
            .find(|c| c.device_id == "10-0051")
            .expect("DIMM 1");
        assert!(!dimm1.sensors[0].pinned);
        assert_eq!(
            dimm1.sensors[0].pin_a11y_description,
            "Pin temp1 to top bar"
        );

        let _element = view(&ctx);
    }

    #[test]
    fn semantic_threshold_coloring_respects_hardware_bounds_overrides_and_faults() {
        let mut cfg = PulseConfig::default();
        // Custom override triggers Warn on DIMM 0 at 40°C / Crit at 60°C.
        cfg.alerts.sensor_overrides.insert(
            String::from("spd5118/10-0050/temp1"),
            AlertThreshold::new(40.0, 60.0, false),
        );

        let mut snap = rich_workstation_snapshot();
        // Push NVMe Composite over crit (85°C -> 88°C) and fault acpitz temp1.
        if let Some(nvme) = snap.hwmon.chips.iter_mut().find(|c| c.chip_name == "nvme") {
            nvme.sensors[0].value = 88.0;
        }
        if let Some(acpitz) = snap
            .hwmon
            .chips
            .iter_mut()
            .find(|c| c.chip_name == "acpitz")
        {
            acpitz.sensors[0].fault = true;
        }

        let ui = TabUiState::new();
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);

        let dimm0 = model
            .chips
            .iter()
            .find(|c| c.device_id == "10-0050")
            .expect("DIMM 0");
        assert_eq!(dimm0.sensors[0].severity, AlertSeverity::Warn);
        assert_eq!(dimm0.worst_severity, AlertSeverity::Warn);
        assert_eq!(dimm0.sensors[0].bar_fill_color, model.thermal_colors.warn);
        assert!(dimm0.accent_border.is_some());

        let nvme = model
            .chips
            .iter()
            .find(|c| c.chip_name == "nvme")
            .expect("nvme");
        assert_eq!(nvme.sensors[0].severity, AlertSeverity::Critical);
        assert_eq!(nvme.worst_severity, AlertSeverity::Critical);
        assert_eq!(
            nvme.sensors[0].bar_fill_color,
            model.thermal_colors.critical
        );

        let acpitz = model
            .chips
            .iter()
            .find(|c| c.chip_name == "acpitz")
            .expect("acpitz");
        assert!(acpitz.sensors[0].fault);
        assert_eq!(acpitz.sensors[0].formatted_value, "Fault");
        assert_eq!(acpitz.sensors[0].severity, AlertSeverity::Critical);
        assert_eq!(acpitz.sensors[0].range.fill_ratio, 0.0);

        let _element = view(&ctx);
    }

    #[test]
    fn empty_and_all_hidden_states_render_clean_empty_state_card() {
        let ui = TabUiState::new();

        // Case 1: completely empty HwmonSnapshot.
        let empty_cfg = PulseConfig::default();
        let empty_snap = SystemSnapshot::default();
        let empty_ctx = build_ctx(&empty_cfg, &empty_snap, &ui);
        let empty_model = build_sensors_tab_model(&empty_ctx);
        assert!(empty_model.is_empty());
        assert_eq!(empty_model.total_raw_sensors, 0);
        assert_eq!(empty_model.hidden_sensor_count, 0);
        let _el1 = view(&empty_ctx);

        // Case 2: sensors exist, but every single one is hidden via config.hidden_sensors.
        let snap = rich_workstation_snapshot();
        let mut all_hidden_cfg = PulseConfig::default();
        for chip in &snap.hwmon.chips {
            for sensor in &chip.sensors {
                all_hidden_cfg
                    .hidden_sensors
                    .insert(sensor.id.canonical_key());
            }
        }
        let hidden_ctx = build_ctx(&all_hidden_cfg, &snap, &ui);
        let hidden_model = build_sensors_tab_model(&hidden_ctx);
        assert!(hidden_model.is_empty());
        assert!(hidden_model.total_raw_sensors > 0);
        assert_eq!(
            hidden_model.hidden_sensor_count,
            hidden_model.total_raw_sensors
        );
        let _el2 = view(&hidden_ctx);
    }

    #[test]
    fn overflow_fans_beyond_max_gauge_slots_render_safely_without_oob() {
        let mut fans = Vec::new();
        for idx in 1..=10_u16 {
            fans.push(make_fan(
                "nct6775",
                "nct6775.656",
                u32::from(idx),
                &format!("fan{idx}"),
                1000 + u32::from(idx) * 150,
                Some(3500),
                Some(30.0 + f32::from(idx) * 5.0),
            ));
        }
        let snap = SystemSnapshot {
            hwmon: HwmonSnapshot {
                chips: Vec::new(),
                fans,
            },
            ..Default::default()
        };
        let cfg = PulseConfig::default();
        let ui = TabUiState::new();
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);

        assert_eq!(model.fans.len(), 10);
        for (i, fan) in model
            .fans
            .iter()
            .enumerate()
            .take(MAX_TAB_SENSOR_FAN_GAUGES)
        {
            assert_eq!(fan.cache_slot, Some(i));
        }
        for fan in model.fans.iter().skip(MAX_TAB_SENSOR_FAN_GAUGES) {
            assert_eq!(fan.cache_slot, None);
        }

        let _element = view(&ctx);
    }

    #[test]
    fn fahrenheit_unit_preference_formats_temperature_sensors_and_bounds() {
        let mut cfg = PulseConfig::default();
        cfg.units.temp = TempUnit::Fahrenheit;
        let snap = rich_workstation_snapshot();
        let ui = TabUiState::new();
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);

        let coretemp = model
            .chips
            .iter()
            .find(|c| c.chip_name == "coretemp")
            .expect("coretemp");
        // 58.0°C = 136.4°F
        assert_eq!(coretemp.sensors[0].formatted_value, "136.4°F");
        assert!(coretemp.sensors[0].range.bounds_caption.contains("°F"));
    }

    #[test]
    fn chip_header_naming_covers_compact_and_verbose_sysfs_identifiers() {
        let cases = [
            ("spd5118", "10-0050", "hwmon6", "spd5118 · 10-0050"),
            ("coretemp", "coretemp.0", "hwmon3", "coretemp · coretemp.0"),
            ("acpi_fan", "acpi_fan", "hwmon4", "acpi_fan"),
            (
                "acpi_fan",
                "INTC1063:00",
                "hwmon4",
                "acpi_fan · INTC1063:00",
            ),
            ("nvme", "nvme0", "hwmon2", "nvme0"),
            ("nvme", "0000:03:00.0", "hwmon2", "nvme · 0000:03:00.0"),
            ("iwlwifi_1", "virtual", "hwmon10", "iwlwifi_1"),
            ("acpitz", "hwmon0", "hwmon0", "acpitz"),
            (
                "ucsi_source_psy_USBC000:001",
                "USBC000:001",
                "hwmon11",
                "ucsi · USBC000:001",
            ),
            ("ucsi", "", "hwmon11", "ucsi"),
        ];

        for (chip_name, device_id, hwmon_dir, expected) in cases {
            let chip = HwmonChip {
                hwmon_dir: hwmon_dir.to_owned(),
                chip_name: chip_name.to_owned(),
                device_id: device_id.to_owned(),
                device_path: None,
                bus_class: HwmonBusClass::Other,
                sensors: Vec::new(),
            };
            assert_eq!(
                format_chip_header_title(&chip),
                expected,
                "chip_name={chip_name:?}, device_id={device_id:?}"
            );
        }
    }

    #[test]
    fn bogus_sentinels_and_non_finite_values_sanitize_safely() {
        let bogus_temp = make_sensor(
            "nvme",
            "nvme0",
            SensorKind::Temperature,
            1,
            "Composite",
            42.0,
            (Some(-273.15), Some(0.0), Some(65261.85)),
        );
        let (min, max, crit) = sanitize_hw_bounds(&bogus_temp);
        assert_eq!((min, max, crit), (None, None, None));

        // Inverted min >= max is discarded cleanly.
        let inverted = make_sensor(
            "coretemp",
            "coretemp.0",
            SensorKind::Temperature,
            1,
            "Package id 0",
            55.0,
            (Some(95.0), Some(85.0), Some(100.0)),
        );
        let (min, max, crit) = sanitize_hw_bounds(&inverted);
        assert_eq!(min, None);
        assert_eq!(max, Some(85.0));
        assert_eq!(crit, Some(100.0));

        // Non-finite current values render "--" and 0.0 fill ratio without NaN.
        let inf_sensor = make_sensor(
            "acpitz",
            "acpitz",
            SensorKind::Temperature,
            1,
            "temp1",
            f32::INFINITY,
            (None, None, None),
        );
        assert_eq!(format_sensor_reading(&inf_sensor, TempUnit::Celsius), "--");
        let range = compute_sensor_range(
            SensorKind::Temperature,
            f32::INFINITY,
            None,
            None,
            None,
            None,
            TempUnit::Celsius,
            false,
        );
        assert!(range.fill_ratio.is_finite());
        assert_eq!(range.fill_ratio, 0.0);
    }

    #[test]
    fn undervoltage_and_inverted_overrides_evaluate_severity_cleanly() {
        let mut cfg = PulseConfig::default();
        // Inverted low-is-bad override on +3.3V rail: warn <= 3.1V, crit <= 2.9V.
        cfg.alerts.sensor_overrides.insert(
            String::from("nct6775/nct6775.656/in0"),
            AlertThreshold::new(3.1, 2.9, false),
        );

        let snap = SystemSnapshot {
            hwmon: HwmonSnapshot {
                chips: vec![HwmonChip {
                    hwmon_dir: String::from("hwmon8"),
                    chip_name: String::from("nct6775"),
                    device_id: String::from("nct6775.656"),
                    device_path: None,
                    bus_class: HwmonBusClass::Other,
                    sensors: vec![
                        // Trips inverted override Critical (2.85 <= 2.9).
                        make_sensor(
                            "nct6775",
                            "nct6775.656",
                            SensorKind::Voltage,
                            0,
                            "+3.3V",
                            2.85,
                            (Some(3.0), Some(3.6), None),
                        ),
                        // Trips hardware undervoltage Warn (11.1 < min 11.4).
                        make_sensor(
                            "nct6775",
                            "nct6775.656",
                            SensorKind::Voltage,
                            1,
                            "+12V",
                            11.1,
                            (Some(11.4), Some(12.6), None),
                        ),
                    ],
                }],
                fans: Vec::new(),
            },
            ..Default::default()
        };

        let ui = TabUiState::new();
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);

        assert_eq!(model.chips.len(), 1);
        assert_eq!(model.chips[0].sensors[0].severity, AlertSeverity::Critical);
        assert_eq!(model.chips[0].sensors[1].severity, AlertSeverity::Warn);
        let _el = view(&ctx);
    }

    #[test]
    fn toggle_pin_sensor_item_round_trip_updates_view_model_with_alias() {
        use crate::views::tabs::toggle_pin_sensor_item;

        let mut cfg = PulseConfig::default();
        let key = "spd5118/10-0052/temp1";
        cfg.sensor_aliases
            .insert(key.to_owned(), String::from("DDR5 Slot B1"));

        let snap = rich_workstation_snapshot();
        let ui = TabUiState::new();

        // Initially unpinned; model resolves alias and uses it for a11y + pin label.
        let pin_label = {
            let ctx = build_ctx(&cfg, &snap, &ui);
            let model = build_sensors_tab_model(&ctx);
            let dimm = model
                .chips
                .iter()
                .find(|c| c.device_id == "10-0052")
                .expect("DIMM B1");
            assert!(!dimm.sensors[0].pinned);
            assert_eq!(dimm.sensors[0].label, "DDR5 Slot B1");
            dimm.sensors[0].label.clone()
        };

        // Pin via shared toggle helper.
        assert!(toggle_pin_sensor_item(
            &mut cfg.top_bar.items,
            key.to_owned(),
            &pin_label,
        ));
        {
            let ctx = build_ctx(&cfg, &snap, &ui);
            let model = build_sensors_tab_model(&ctx);
            let dimm = model
                .chips
                .iter()
                .find(|c| c.device_id == "10-0052")
                .expect("DIMM B1");
            assert!(dimm.sensors[0].pinned);
            assert_eq!(
                dimm.sensors[0].pin_a11y_description,
                "Unpin DDR5 Slot B1 from top bar"
            );
        }

        // Toggle again to unpin.
        assert!(!toggle_pin_sensor_item(
            &mut cfg.top_bar.items,
            key.to_owned(),
            &pin_label,
        ));
        {
            let ctx = build_ctx(&cfg, &snap, &ui);
            let model = build_sensors_tab_model(&ctx);
            let dimm = model
                .chips
                .iter()
                .find(|c| c.device_id == "10-0052")
                .expect("DIMM B1");
            assert!(!dimm.sensors[0].pinned);
        }
    }

    #[test]
    fn sixty_plus_sensors_render_lightweight_bars_cleanly_across_themes() {
        let mut snap = rich_workstation_snapshot();
        // Expand coretemp to 25 channels and add a 35-channel Super I/O chip (>70 total sensors).
        if let Some(coretemp) = snap
            .hwmon
            .chips
            .iter_mut()
            .find(|c| c.chip_name == "coretemp")
        {
            for idx in 3..=25_u16 {
                coretemp.sensors.push(make_sensor(
                    "coretemp",
                    "coretemp.0",
                    SensorKind::Temperature,
                    u32::from(idx),
                    &format!("Core {}", idx - 2),
                    48.0 + f32::from(idx % 15),
                    (None, Some(85.0), Some(105.0)),
                ));
            }
        }
        let mut sio_sensors = Vec::with_capacity(35);
        for idx in 1..=35_u16 {
            sio_sensors.push(make_sensor(
                "nct6798",
                "nct6798.656",
                if idx <= 15 {
                    SensorKind::Voltage
                } else if idx <= 25 {
                    SensorKind::Temperature
                } else {
                    SensorKind::Fan
                },
                u32::from(idx),
                &format!("ch{idx}"),
                if idx <= 15 {
                    1.0 + f32::from(idx) * 0.1
                } else if idx <= 25 {
                    35.0 + f32::from(idx)
                } else {
                    1200.0 + f32::from(idx) * 100.0
                },
                (Some(0.0), None, None),
            ));
        }
        snap.hwmon.chips.push(HwmonChip {
            hwmon_dir: String::from("hwmon15"),
            chip_name: String::from("nct6798"),
            device_id: String::from("nct6798.656"),
            device_path: None,
            bus_class: HwmonBusClass::Other,
            sensors: sio_sensors,
        });

        let cfg = PulseConfig::default();
        let ui = TabUiState::new();
        for theme_ctx in [
            ThemeContext::cosmic_dark(),
            ThemeContext::cosmic_light(),
            ThemeContext {
                bg_base: Rgba8::rgb(0, 0, 0),
                on_bg: Rgba8::rgb(255, 255, 255),
                ..ThemeContext::cosmic_dark()
            },
        ] {
            let ctx = TabContext::new(&cfg, &snap, &[], &[], theme_ctx, &ui, false, false);
            let model = build_sensors_tab_model(&ctx);
            assert!(model.total_visible_sensors >= 70);
            let _el = view(&ctx);
        }
    }
}

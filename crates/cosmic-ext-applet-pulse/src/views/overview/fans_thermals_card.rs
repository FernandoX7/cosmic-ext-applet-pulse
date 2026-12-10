// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Fan RPM semicircle gauges and grouped thermal summary pills.
//!
//! Renders every detected visible fan (up to [`MAX_OVERVIEW_FAN_GAUGES`] dedicated
//! `canvas::Cache` slots without aliasing, plus a compact overflow summary when more
//! than 6 visible fans exist) alongside Warn/Crit threshold-colored thermal pills for
//! DDR5 DIMMs (`spd5118`), `NVMe` drives (`nvme`), Wi-Fi (`iwlwifi*`, `mt79*`, `ath*`,
//! `rtw*`), and fallback board/chipset `hwmon` temperatures.

use std::collections::BTreeMap;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, AlertThreshold, ColorSpec, MetricThresholdInput, ModuleColorOverride, ModuleId,
    PulseConfig, ResolvedModuleColors, Rgba8, TabId, ThemeConfig,
};
use pulse_telemetry::{FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot};

use crate::applet::Message;
use crate::fl;
use crate::format::fmt_temp;
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{MAX_OVERVIEW_FAN_GAUGES, SemicircleGaugeConfig, semicircle_gauge};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, muted_caption, rgba8_to_color, status_badge,
    tinted_icon,
};

/// Default fan RPM ceiling used when hardware exposes neither `pwm_percent` nor `max_rpm`.
const DEFAULT_FAN_MAX_RPM: f32 = 5_000.0;

/// Maximum grouped thermal pills shown inside the 2-column Overview Bento card (`2 × 2`).
const MAX_OVERVIEW_THERMAL_PILLS: usize = 4;

/// Maximum label characters rendered inside a half-width (`~89 px`) thermal pill.
const HALF_PILL_MAX_LABEL_CHARS: usize = 8;

/// Maximum label characters rendered inside a full-width (`184 px`) thermal pill.
const FULL_PILL_MAX_LABEL_CHARS: usize = 18;

/// Maximum label characters rendered beneath a 2-column semicircle fan gauge.
const FAN_CELL_MAX_LABEL_CHARS: usize = 12;

/// Minimum plausible hardware thermal threshold in °C (filters bogus `0°C` BIOS sentinels).
const MIN_PLAUSIBLE_TEMP_THRESHOLD_C: f32 = 30.0;

/// Maximum plausible hardware thermal threshold in °C.
const MAX_PLAUSIBLE_TEMP_THRESHOLD_C: f32 = 150.0;

/// Semantic component grouping for Overview thermal summary pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum ThermalGroup {
    /// Memory module SPD thermal sensors (`spd5118`, `jc42`, `ee1004`).
    Ddr5Dimm,
    /// `NVMe` and storage drive thermal sensors (`nvme`, `drivetemp`).
    Nvme,
    /// Wireless NIC thermal sensors (`iwlwifi*`, `mt79*`, `ath*`, `rtw*`).
    Wifi,
    /// Motherboard, chipset, EC, or ambient fallback temperatures.
    BoardFallback,
    /// Last-resort CPU / GPU `hwmon` temperatures when no component/board temps exist.
    ComputeFallback,
}

/// Prepared view model for one visible fan tachometer semicircle gauge.
#[derive(Debug, Clone, PartialEq)]
struct FanGaugeModel {
    /// Dedicated index into [`crate::widgets::charts::OverviewChartCaches::fan_gauges`].
    cache_slot: usize,
    /// Canonical `SensorId` key used for aliases and alert overrides.
    canonical_key: String,
    /// Full resolved display label (honoring `sensor_aliases`) for accessibility.
    label: String,
    /// Compact UTF-8-safe truncated label for the 2-column gauge cell.
    display_label: String,
    /// Measured speed in RPM.
    rpm: u32,
    /// Optional PWM duty cycle percentage `[0.0, 100.0]`.
    pwm_percent: Option<f32>,
    /// Normalized fill ratio in `[0.0, 1.0]`.
    ratio: f32,
    /// Evaluated alert severity (from optional `alerts.sensor_overrides`).
    severity: AlertSeverity,
    /// Active arc sweep color.
    stroke: Rgba8,
    /// Centered RPM value color.
    value_color: Rgba8,
    /// Label caption color beneath the gauge.
    label_color: Rgba8,
}

/// Compact overflow summary when more than [`MAX_OVERVIEW_FAN_GAUGES`] visible fans exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FanOverflowSummary {
    /// Number of additional visible fans not shown as individual gauges.
    extra_count: usize,
    /// Peak RPM observed among the overflow fans.
    max_rpm: u32,
}

/// Prepared view model for one threshold-colored grouped thermal pill.
#[derive(Debug, Clone, PartialEq)]
struct ThermalPillModel {
    /// Component group classification.
    group: ThermalGroup,
    /// Canonical `SensorId` key of the representative sensor.
    canonical_key: String,
    /// Full resolved label (honoring `sensor_aliases`).
    label: String,
    /// Representative temperature in degrees Celsius.
    temp_celsius: f32,
    /// Formatted temperature honoring `config.units.temp` (e.g. `"44°C"`, `"111°F"`).
    formatted_temp: String,
    /// Effective warning threshold in degrees Celsius.
    warn_celsius: f32,
    /// Effective critical threshold in degrees Celsius.
    crit_celsius: f32,
    /// Evaluated thermal severity (`Normal` / `Warn` / `Critical`).
    severity: AlertSeverity,
    /// Number of visible sensors aggregated into this pill (e.g. `2` for dual DDR5 DIMMs).
    member_count: usize,
    /// Translucent pill accent/border tint color.
    accent_color: Rgba8,
    /// Pill label text color.
    label_color: Rgba8,
    /// Pill numeric temperature text color.
    value_color: Rgba8,
}

/// Complete pure view model backing [`view`] so layout and classification stay unit-testable.
#[derive(Debug, Clone, PartialEq)]
struct FansThermalsCardModel {
    /// Up to [`MAX_OVERVIEW_FAN_GAUGES`] visible fans rendered as semicircle gauges.
    fans: Vec<FanGaugeModel>,
    /// Overflow summary if more than [`MAX_OVERVIEW_FAN_GAUGES`] visible fans exist.
    fan_overflow: Option<FanOverflowSummary>,
    /// Total raw fans detected in `hwmon` prior to `hidden_sensors` filtering.
    raw_fan_count: usize,
    /// Up to [`MAX_OVERVIEW_THERMAL_PILLS`] grouped thermal pills.
    thermal_pills: Vec<ThermalPillModel>,
    /// Total raw finite temperature sensors prior to `hidden_sensors` filtering.
    raw_temp_count: usize,
    /// Worst severity across all displayed fans and thermal pills.
    worst_severity: AlertSeverity,
    /// Hottest displayed thermal pill reading formatted in `config.units.temp`.
    peak_temp_formatted: Option<String>,
    /// Optional status border accent passed to [`bento_card_button_with_accent`].
    accent_border: Option<Rgba8>,
    /// Resolved fan icon color (tinted to warn/critical when elevated).
    header_icon_color: Rgba8,
    /// Base fan colors for passive/overflow captions and gauge tracks.
    fan_colors: ResolvedModuleColors,
    /// Base thermal colors for empty states and status badges.
    thermal_colors: ResolvedModuleColors,
    /// Screen-reader accessible name for the card button.
    a11y_name: String,
    /// Screen-reader live telemetry summary description for the card button.
    a11y_description: String,
}

/// Internal candidate temperature sensor with evaluated thresholds and severity.
#[derive(Debug, Clone)]
struct TempCandidate<'a> {
    chip: &'a HwmonChip,
    sensor: &'a HwmonSensor,
    canonical_key: String,
    group: ThermalGroup,
    warn_c: f32,
    crit_c: f32,
    severity: AlertSeverity,
}

/// Renders the Overview Fans & Thermals Bento card (clicking navigates to [`TabId::Sensors`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let model = build_card_model(ctx);

    let header_badge = build_header_badge(&model);

    let mut content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Fan,
            model.header_icon_color,
            fl!("overview-fans-title"),
            header_badge,
        ));

    content = content.push(render_fans_section(&model, ctx));
    content = content.push(render_thermals_section(&model));

    bento_card_button_with_accent(
        content,
        model.a11y_name,
        model.a11y_description,
        model.accent_border,
        Message::SelectTab(TabId::Sensors),
    )
    .into()
}

fn build_header_badge<'a>(model: &FansThermalsCardModel) -> Option<Element<'a, Message>> {
    match model.worst_severity {
        AlertSeverity::Critical => Some(status_badge(
            fl!("overview-fans-badge-crit"),
            model.thermal_colors.critical,
        )),
        AlertSeverity::Warn => Some(status_badge(
            fl!("overview-fans-badge-warn"),
            model.thermal_colors.warn,
        )),
        AlertSeverity::Normal => model
            .peak_temp_formatted
            .as_ref()
            .map(|peak| status_badge(peak.clone(), model.thermal_colors.icon)),
    }
}

fn render_fans_section<'a>(
    model: &FansThermalsCardModel,
    ctx: &OverviewContext<'a>,
) -> Element<'a, Message> {
    if model.fans.is_empty() {
        let note = if model.raw_fan_count == 0 {
            fl!("overview-fans-passive-no-fans")
        } else {
            fl!("overview-fans-all-hidden")
        };
        return widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(5)
            .width(Length::Fill)
            .push(tinted_icon(
                PulseIcon::Fan,
                model.fan_colors.secondary_text,
                12.0,
            ))
            .push(muted_caption(note, model.fan_colors.secondary_text))
            .into();
    }

    let gauge_count = model.fans.len();
    let gauge_height = fan_gauge_height_px(gauge_count);
    let stroke_width = fan_gauge_stroke_width(gauge_count);
    let single_fan = gauge_count == 1;

    let row_cap = gauge_count.div_ceil(2) + usize::from(model.fan_overflow.is_some());
    let mut grid = widget::column::with_capacity(row_cap)
        .spacing(4)
        .width(Length::Fill);

    for pair in model.fans.chunks(2) {
        match pair {
            [left, right] => {
                let row = widget::row::with_capacity(2)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(render_fan_gauge_cell(
                        left,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                        false,
                    ))
                    .push(render_fan_gauge_cell(
                        right,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                        false,
                    ));
                grid = grid.push(row);
            }
            [only] => {
                grid = grid.push(render_fan_gauge_cell(
                    only,
                    &model.fan_colors,
                    ctx,
                    Length::Fill,
                    gauge_height,
                    stroke_width,
                    single_fan,
                ));
            }
            _ => {}
        }
    }

    if let Some(overflow) = model.fan_overflow {
        let summary = fl!(
            "overview-fans-overflow",
            count = overflow.extra_count,
            max_rpm = overflow.max_rpm
        );
        grid = grid.push(
            widget::container(muted_caption(summary, model.fan_colors.secondary_text))
                .width(Length::Fill)
                .align_x(cosmic::iced::alignment::Horizontal::Center),
        );
    }

    grid.into()
}

fn render_fan_gauge_cell<'a>(
    fan: &FanGaugeModel,
    fan_colors: &ResolvedModuleColors,
    ctx: &OverviewContext<'a>,
    width: Length,
    gauge_height: f32,
    stroke_width: f32,
    show_pwm_suffix: bool,
) -> Element<'a, Message> {
    let sub_label = if show_pwm_suffix {
        fan.pwm_percent.filter(|p| p.is_finite()).map_or_else(
            || fan.display_label.clone(),
            |pwm| format!("{} · {:.0}%", fan.display_label, pwm.clamp(0.0, 100.0)),
        )
    } else {
        fan.display_label.clone()
    };

    widget::column::with_capacity(2)
        .align_x(Alignment::Center)
        .spacing(3)
        .width(width)
        .push(semicircle_gauge(
            SemicircleGaugeConfig {
                ratio: fan.ratio,
                stroke: fan.stroke,
                track: fan_colors.secondary_text,
                value_text: fan.rpm.to_string(),
                value_color: fan.value_color,
                unit_text: Some(fl!("overview-fans-unit-rpm")),
                unit_color: fan_colors.secondary_text,
                stroke_width,
            },
            &ctx.caches.fan_gauges[fan.cache_slot],
            Length::Fill,
            gauge_height,
        ))
        .push(
            widget::text::caption(sub_label)
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(fan.label_color))),
        )
        .into()
}

fn render_thermals_section<'a>(model: &FansThermalsCardModel) -> Element<'a, Message> {
    if model.thermal_pills.is_empty() {
        let note = if model.raw_temp_count == 0 {
            fl!("overview-fans-no-board-thermals")
        } else {
            fl!("overview-fans-thermals-hidden")
        };
        return widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(5)
            .width(Length::Fill)
            .push(tinted_icon(
                PulseIcon::Thermal,
                model.thermal_colors.secondary_text,
                12.0,
            ))
            .push(muted_caption(note, model.thermal_colors.secondary_text))
            .into();
    }

    let row_cap = model.thermal_pills.len().div_ceil(2);
    let mut rows = widget::column::with_capacity(row_cap)
        .spacing(4)
        .width(Length::Fill);

    for pair in model.thermal_pills.chunks(2) {
        match pair {
            [left, right] => {
                let row = widget::row::with_capacity(2)
                    .spacing(5)
                    .width(Length::Fill)
                    .push(render_thermal_pill(
                        left,
                        Length::FillPortion(1),
                        HALF_PILL_MAX_LABEL_CHARS,
                    ))
                    .push(render_thermal_pill(
                        right,
                        Length::FillPortion(1),
                        HALF_PILL_MAX_LABEL_CHARS,
                    ));
                rows = rows.push(row);
            }
            [only] => {
                rows = rows.push(render_thermal_pill(
                    only,
                    Length::Fill,
                    FULL_PILL_MAX_LABEL_CHARS,
                ));
            }
            _ => {}
        }
    }

    rows.into()
}

fn render_thermal_pill<'a>(
    pill: &ThermalPillModel,
    width: Length,
    max_label_chars: usize,
) -> Element<'a, Message> {
    let tint = rgba8_to_color(pill.accent_color);
    let label_color = rgba8_to_color(pill.label_color);
    let value_color = rgba8_to_color(pill.value_color);
    let severity = pill.severity;

    let bg_alpha = match severity {
        AlertSeverity::Normal => 0.10_f32,
        AlertSeverity::Warn => 0.16_f32,
        AlertSeverity::Critical => 0.22_f32,
    };
    let border_alpha_normal = match severity {
        AlertSeverity::Normal => 0.26_f32,
        AlertSeverity::Warn => 0.54_f32,
        AlertSeverity::Critical => 0.72_f32,
    };

    let display_label = truncate_label(&pill.label, max_label_chars);

    let value_text = widget::text::caption(pill.formatted_temp.clone())
        .font(font::mono())
        .size(10.5)
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(value_color));

    let inner = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption(display_label)
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(label_color)),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(value_text);

    widget::container(inner)
        .padding(Padding::from([3, 6]))
        .width(width)
        .class(theme::Container::custom(move |theme| {
            let cosmic = theme.cosmic();
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(tint.scale_alpha(bg_alpha))),
                text_color: Some(value_color),
                border: Border {
                    color: tint.scale_alpha(if cosmic.is_high_contrast {
                        0.85
                    } else {
                        border_alpha_normal
                    }),
                    width: 1.0,
                    radius: cosmic.corner_radii.radius_xs.into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

// ============================================================================
// Pure Model Construction, Fan Layout & Thermal Classification
// ============================================================================

fn build_card_model(ctx: &OverviewContext<'_>) -> FansThermalsCardModel {
    let hwmon = &ctx.snapshot.hwmon;
    let fan_colors = ctx.module_colors(ModuleId::Fan, None);
    let thermal_colors = ctx.module_colors(ModuleId::Thermal, None);

    let (fans, fan_overflow) = build_fan_gauges(hwmon, ctx, &fan_colors);
    let thermal_pills = build_thermal_pills(hwmon, ctx);

    let raw_fan_count = hwmon.fans.len();
    let raw_temp_count = hwmon
        .all_temperatures()
        .filter(|(_, s)| !s.fault && s.value.is_finite())
        .count();

    let fan_worst = fans
        .iter()
        .map(|f| f.severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);
    let thermal_worst = thermal_pills
        .iter()
        .map(|p| p.severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);
    let worst_severity = fan_worst.max(thermal_worst);

    let peak_temp_formatted = thermal_pills
        .iter()
        .max_by(|a, b| a.temp_celsius.total_cmp(&b.temp_celsius))
        .map(|p| p.formatted_temp.clone());

    let accent_border = match worst_severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(thermal_colors.warn),
        AlertSeverity::Critical => Some(thermal_colors.critical),
    };

    let header_icon_color = match worst_severity {
        AlertSeverity::Normal => fan_colors.icon,
        AlertSeverity::Warn => thermal_colors.warn,
        AlertSeverity::Critical => thermal_colors.critical,
    };

    let a11y_name = fl!("overview-fans-a11y-name");
    let a11y_description = build_a11y_description(
        &fans,
        fan_overflow,
        raw_fan_count,
        &thermal_pills,
        worst_severity,
    );

    FansThermalsCardModel {
        fans,
        fan_overflow,
        raw_fan_count,
        thermal_pills,
        raw_temp_count,
        worst_severity,
        peak_temp_formatted,
        accent_border,
        header_icon_color,
        fan_colors,
        thermal_colors,
        a11y_name,
        a11y_description,
    }
}

/// Builds up to [`MAX_OVERVIEW_FAN_GAUGES`] visible fan gauge models with guaranteed
/// unique `cache_slot` indices (preserving `cache_slot == raw_idx` whenever possible so
/// `OverviewChartCaches::invalidate_for_update` aligns 1:1 with selective cache clearing).
fn build_fan_gauges(
    hwmon: &HwmonSnapshot,
    ctx: &OverviewContext<'_>,
    base_fan_colors: &ResolvedModuleColors,
) -> (Vec<FanGaugeModel>, Option<FanOverflowSummary>) {
    let visible: Vec<(usize, &FanReading)> = hwmon
        .fans
        .iter()
        .enumerate()
        .filter(|(_, fan)| !ctx.config.is_sensor_id_hidden(&fan.id))
        .collect();

    if visible.is_empty() {
        return (Vec::new(), None);
    }

    let duplicate_generic = has_duplicate_generic_fan_labels(&visible);
    let display_count = visible.len().min(MAX_OVERVIEW_FAN_GAUGES);
    let raw_indices: Vec<usize> = visible[..display_count].iter().map(|(i, _)| *i).collect();
    let cache_slots = assign_fan_cache_slots(&raw_indices);

    let ov = merged_override(&ctx.config.theme, ModuleId::Fan);
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let mut gauges = Vec::with_capacity(display_count);
    for (vis_pos, (&(_, fan), &cache_slot)) in visible[..display_count]
        .iter()
        .zip(cache_slots.iter())
        .enumerate()
    {
        let key = fan.id.canonical_key();
        let fallback = fallback_fan_label(fan, vis_pos, duplicate_generic);
        let label = ctx.config.resolve_sensor_label(&key, &fallback).to_owned();
        let display_label = truncate_label(&label, FAN_CELL_MAX_LABEL_CHARS);
        let ratio = compute_fan_gauge_ratio(fan);

        let (severity, colors) = if let Some(rule) = ctx.config.alerts.sensor_overrides.get(&key) {
            #[allow(clippy::cast_precision_loss)]
            let rpm_f = fan.rpm as f32;
            let sev = rule.evaluate_high(rpm_f);
            let metric = MetricThresholdInput::new(rpm_f, rule.warn, rule.critical);
            (sev, ctx.module_colors(ModuleId::Fan, Some(metric)))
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
            AlertSeverity::Normal => colors.secondary_text,
            AlertSeverity::Warn => colors.warn,
            AlertSeverity::Critical => colors.critical,
        };

        gauges.push(FanGaugeModel {
            cache_slot,
            canonical_key: key,
            label,
            display_label,
            rpm: fan.rpm,
            pwm_percent: fan.pwm_percent,
            ratio,
            severity,
            stroke,
            value_color,
            label_color,
        });
    }

    let overflow = if visible.len() > MAX_OVERVIEW_FAN_GAUGES {
        let extra = &visible[MAX_OVERVIEW_FAN_GAUGES..];
        let max_rpm = extra.iter().map(|(_, f)| f.rpm).max().unwrap_or(0);
        Some(FanOverflowSummary {
            extra_count: extra.len(),
            max_rpm,
        })
    } else {
        None
    };

    (gauges, overflow)
}

/// Assigns distinct cache slots in `0..MAX_OVERVIEW_FAN_GAUGES` for each displayed fan.
///
/// Any fan with `raw_idx < MAX_OVERVIEW_FAN_GAUGES` keeps `slot == raw_idx` so it stays
/// aligned with `OverviewChartCaches::invalidate_for_update`. Any remaining visible fan
/// (when earlier fans were hidden) receives the first unused slot, guaranteeing zero aliasing.
fn assign_fan_cache_slots(raw_indices: &[usize]) -> Vec<usize> {
    let count = raw_indices.len().min(MAX_OVERVIEW_FAN_GAUGES);
    let mut used = [false; MAX_OVERVIEW_FAN_GAUGES];
    let mut slots = vec![usize::MAX; count];

    for (pos, &raw_idx) in raw_indices.iter().take(count).enumerate() {
        if raw_idx < MAX_OVERVIEW_FAN_GAUGES && !used[raw_idx] {
            used[raw_idx] = true;
            slots[pos] = raw_idx;
        }
    }

    let mut next_free = 0_usize;
    for slot in &mut slots {
        if *slot == usize::MAX {
            while next_free < MAX_OVERVIEW_FAN_GAUGES && used[next_free] {
                next_free += 1;
            }
            if next_free < MAX_OVERVIEW_FAN_GAUGES {
                used[next_free] = true;
                *slot = next_free;
                next_free += 1;
            }
        }
    }

    slots
}

/// Computes the normalized `[0.0, 1.0]` semicircle gauge sweep ratio for a fan reading.
///
/// Prefers valid hardware `pwm_percent` (ignoring stuck `0%` PWM when the fan is actively
/// spinning), then `max_rpm`, and falls back to [`DEFAULT_FAN_MAX_RPM`] (`5000` RPM).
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

/// Returns `(rows, cols)` grid dimensions for `visible_gauge_count` fan gauges.
#[cfg(test)]
const fn fan_grid_dimensions(visible_gauge_count: usize) -> (usize, usize) {
    let clamped = if visible_gauge_count > MAX_OVERVIEW_FAN_GAUGES {
        MAX_OVERVIEW_FAN_GAUGES
    } else {
        visible_gauge_count
    };
    match clamped {
        0 => (0, 0),
        1 => (1, 1),
        n => (n.div_ceil(2), 2),
    }
}

/// Picks a balanced semicircle gauge height in logical pixels based on visible fan count.
const fn fan_gauge_height_px(gauge_count: usize) -> f32 {
    match gauge_count {
        0 | 1 => 56.0,
        2 => 52.0,
        3 | 4 => 46.0,
        _ => 42.0,
    }
}

/// Picks semicircle gauge stroke width in logical pixels based on visible fan count.
const fn fan_gauge_stroke_width(gauge_count: usize) -> f32 {
    match gauge_count {
        0..=2 => 5.5,
        3 | 4 => 5.0,
        _ => 4.5,
    }
}

fn has_duplicate_generic_fan_labels(fans: &[(usize, &FanReading)]) -> bool {
    let mut seen: Vec<String> = Vec::with_capacity(fans.len());
    for (_, fan) in fans {
        if is_generic_channel_label(&fan.label, "fan") {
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
    if is_generic_channel_label(trimmed, "fan") {
        if duplicate_generic {
            let number = visible_pos + 1;
            return fl!("overview-fans-fallback-fan", number = number);
        }
        let num = trimmed
            .get(3..)
            .and_then(|digits| digits.parse::<u32>().ok())
            .filter(|&n| n > 0)
            .or_else(|| (fan.id.channel > 0).then_some(fan.id.channel))
            .unwrap_or_else(|| u32::try_from(visible_pos + 1).unwrap_or(1));
        return fl!("overview-fans-fallback-fan", number = num);
    }
    trimmed.to_owned()
}

fn is_generic_channel_label(label: &str, prefix: &str) -> bool {
    let trimmed = label.trim();
    if trimmed.is_empty() {
        return true;
    }
    if trimmed.len() <= prefix.len() {
        return false;
    }
    let Some((head, tail)) = trimmed.split_at_checked(prefix.len()) else {
        return false;
    };
    head.eq_ignore_ascii_case(prefix)
        && !tail.is_empty()
        && tail.bytes().all(|b| b.is_ascii_digit())
}

// ============================================================================
// Thermal Grouping, Fallback & Threshold Evaluation
// ============================================================================

/// Classifies an `hwmon` chip into its Overview thermal pill group.
fn classify_thermal_group(chip: &HwmonChip) -> ThermalGroup {
    let name = chip.chip_name.trim().to_ascii_lowercase();

    if matches!(name.as_str(), "spd5118" | "jc42" | "ee1004") {
        return ThermalGroup::Ddr5Dimm;
    }

    if matches!(name.as_str(), "nvme" | "drivetemp") {
        return ThermalGroup::Nvme;
    }

    if name.starts_with("iwlwifi")
        || name.starts_with("mt79")
        || name.starts_with("ath")
        || name.starts_with("rtw")
    {
        return ThermalGroup::Wifi;
    }

    if chip.bus_class == HwmonBusClass::Gpu
        || matches!(
            name.as_str(),
            "coretemp"
                | "k10temp"
                | "k8temp"
                | "zenpower"
                | "fam15h_power"
                | "x86_pkg_temp"
                | "cpu_thermal"
                | "soc_thermal"
                | "amdgpu"
                | "radeon"
                | "nouveau"
                | "i915"
                | "xe"
                | "nvidia"
                | "panfrost"
                | "v3d"
                | "vc4"
        )
    {
        return ThermalGroup::ComputeFallback;
    }

    ThermalGroup::BoardFallback
}

/// Sensible default `(warn_celsius, crit_celsius)` thresholds per component group when
/// hardware does not expose valid `max` / `crit` limits.
const fn default_group_thresholds(group: ThermalGroup) -> (f32, f32) {
    match group {
        ThermalGroup::Ddr5Dimm => (65.0, 80.0),
        ThermalGroup::Nvme => (65.0, 78.0),
        ThermalGroup::Wifi | ThermalGroup::BoardFallback => (70.0, 85.0),
        ThermalGroup::ComputeFallback => (75.0, 90.0),
    }
}

fn plausible_temp_threshold(val: Option<f32>) -> Option<f32> {
    val.filter(|v| {
        v.is_finite()
            && (MIN_PLAUSIBLE_TEMP_THRESHOLD_C..=MAX_PLAUSIBLE_TEMP_THRESHOLD_C).contains(v)
    })
}

/// Resolves effective `(warn_c, crit_c)` thresholds for a temperature sensor:
/// 1. User `config.alerts.sensor_overrides[canonical_key]`
/// 2. Plausible hardware `sensor.max` (high) / `sensor.crit`
/// 3. Per-group defaults from [`default_group_thresholds`].
fn resolve_thermal_thresholds(
    sensor: &HwmonSensor,
    canonical_key: &str,
    group: ThermalGroup,
    config: &PulseConfig,
) -> (f32, f32) {
    if let Some(rule) = config.alerts.sensor_overrides.get(canonical_key)
        && rule.warn.is_finite()
        && rule.critical.is_finite()
    {
        return (rule.warn, rule.critical);
    }

    let hw_high = plausible_temp_threshold(sensor.max);
    let hw_crit = plausible_temp_threshold(sensor.crit);

    match (hw_high, hw_crit) {
        (Some(high), Some(crit)) if high < crit => (high, crit),
        (_, Some(crit)) => ((crit - 10.0).max(MIN_PLAUSIBLE_TEMP_THRESHOLD_C), crit),
        (Some(high), None) => (high, (high + 10.0).min(115.0)),
        (None, None) => default_group_thresholds(group),
    }
}

fn build_thermal_pills(hwmon: &HwmonSnapshot, ctx: &OverviewContext<'_>) -> Vec<ThermalPillModel> {
    let mut dimms: Vec<TempCandidate<'_>> = Vec::new();
    let mut nvmes: Vec<TempCandidate<'_>> = Vec::new();
    let mut wifis: Vec<TempCandidate<'_>> = Vec::new();
    let mut board_fallbacks: Vec<TempCandidate<'_>> = Vec::new();
    let mut compute_fallbacks: Vec<TempCandidate<'_>> = Vec::new();

    for (chip, sensor) in hwmon.all_temperatures() {
        if sensor.fault || !sensor.value.is_finite() || ctx.config.is_sensor_id_hidden(&sensor.id) {
            continue;
        }
        let canonical_key = sensor.id.canonical_key();
        let group = classify_thermal_group(chip);
        let (warn_c, crit_c) =
            resolve_thermal_thresholds(sensor, &canonical_key, group, ctx.config);
        let severity = AlertThreshold::new(warn_c, crit_c, false).evaluate_high(sensor.value);

        let candidate = TempCandidate {
            chip,
            sensor,
            canonical_key,
            group,
            warn_c,
            crit_c,
            severity,
        };

        match group {
            ThermalGroup::Ddr5Dimm => dimms.push(candidate),
            ThermalGroup::Nvme => nvmes.push(candidate),
            ThermalGroup::Wifi => wifis.push(candidate),
            ThermalGroup::BoardFallback => board_fallbacks.push(candidate),
            ThermalGroup::ComputeFallback => compute_fallbacks.push(candidate),
        }
    }

    let mut pills: Vec<ThermalPillModel> = Vec::with_capacity(MAX_OVERVIEW_THERMAL_PILLS);

    // 1. DDR5 / RAM DIMMs (`spd5118`, `jc42`, `ee1004`): grouped into 1 pill showing worst/hottest.
    if let Some(rep) = pick_hottest_candidate(&dimms) {
        let base = if rep.chip.chip_name.eq_ignore_ascii_case("spd5118") {
            fl!("overview-fans-thermal-ddr5")
        } else {
            fl!("overview-fans-thermal-dimm")
        };
        let fallback = if dimms.len() > 1 {
            fl!(
                "overview-fans-thermal-group-count",
                label = base,
                count = dimms.len()
            )
        } else {
            base
        };
        pills.push(finalize_thermal_pill(rep, &fallback, dimms.len(), ctx));
    }

    // 2. NVMe drives (`nvme`, `drivetemp`): group channels per drive (`device_id`).
    // Show individual pills for 1..=2 drives (fits cleanly with DDR5 + Wi-Fi in 2×2 grid);
    // collapse 3+ drives into a single grouped `"NVMe ×N"` pill.
    if !nvmes.is_empty() {
        append_nvme_thermal_pills(&mut pills, &nvmes, ctx);
    }

    // 3. Wi-Fi NIC (`iwlwifi*`, `mt79*`, `ath*`, `rtw*`): grouped into 1 pill.
    if let Some(rep) = pick_hottest_candidate(&wifis) {
        let fallback = fl!("overview-fans-thermal-wifi");
        pills.push(finalize_thermal_pill(rep, &fallback, wifis.len(), ctx));
    }

    // 4. Fallback to hottest visible board/chipset hwmon temps when slots remain.
    if pills.len() < MAX_OVERVIEW_THERMAL_PILLS && !board_fallbacks.is_empty() {
        append_fallback_pills(
            &mut pills,
            &board_fallbacks,
            MAX_OVERVIEW_THERMAL_PILLS,
            ctx,
        );
    }

    // 5. Last-resort fallback to visible CPU/GPU hwmon temps only when zero primary/board pills exist.
    if pills.is_empty() && !compute_fallbacks.is_empty() {
        append_fallback_pills(&mut pills, &compute_fallbacks, 2, ctx);
    }

    pills
}

fn append_nvme_thermal_pills(
    pills: &mut Vec<ThermalPillModel>,
    nvmes: &[TempCandidate<'_>],
    ctx: &OverviewContext<'_>,
) {
    let mut by_drive: BTreeMap<&str, Vec<&TempCandidate<'_>>> = BTreeMap::new();
    for cand in nvmes {
        by_drive
            .entry(cand.chip.device_id.as_str())
            .or_default()
            .push(cand);
    }

    let drive_count = by_drive.len();
    if drive_count == 1 {
        if let Some(group_cands) = by_drive.values().next()
            && let Some(rep) = pick_hottest_ref(group_cands)
        {
            let fallback = fl!("overview-fans-thermal-nvme");
            pills.push(finalize_thermal_pill(
                rep,
                &fallback,
                group_cands.len(),
                ctx,
            ));
        }
    } else if drive_count == 2 {
        for (idx, (&dev_id, group_cands)) in by_drive.iter().enumerate() {
            if let Some(rep) = pick_hottest_ref(group_cands) {
                let fallback = nvme_drive_fallback_label(dev_id, idx);
                pills.push(finalize_thermal_pill(
                    rep,
                    &fallback,
                    group_cands.len(),
                    ctx,
                ));
            }
        }
    } else if let Some(rep) = pick_hottest_candidate(nvmes) {
        let fallback = fl!(
            "overview-fans-thermal-group-count",
            label = fl!("overview-fans-thermal-nvme"),
            count = drive_count
        );
        pills.push(finalize_thermal_pill(rep, &fallback, drive_count, ctx));
    }
}

fn append_fallback_pills(
    pills: &mut Vec<ThermalPillModel>,
    candidates: &[TempCandidate<'_>],
    max_total: usize,
    ctx: &OverviewContext<'_>,
) {
    // First take the hottest sensor from each distinct (chip_name, device_id) so one multi-channel
    // Super I/O chip doesn't crowd out other board chips, then fill any remaining slots by heat.
    let mut best_per_chip: BTreeMap<(&str, &str), &TempCandidate<'_>> = BTreeMap::new();
    for cand in candidates {
        let chip_key = (cand.chip.chip_name.as_str(), cand.chip.device_id.as_str());
        match best_per_chip.get(&chip_key) {
            Some(existing) if !candidate_is_hotter(cand, existing) => {}
            _ => {
                best_per_chip.insert(chip_key, cand);
            }
        }
    }

    let mut per_chip: Vec<&TempCandidate<'_>> = best_per_chip.into_values().collect();
    per_chip.sort_by(|a, b| compare_candidates_desc(a, b));

    let mut chosen_keys: Vec<&str> = Vec::with_capacity(max_total);
    for cand in per_chip {
        if pills.len() >= max_total {
            break;
        }
        let fallback = clean_fallback_temp_label(&cand.chip.chip_name, &cand.sensor.label);
        chosen_keys.push(cand.canonical_key.as_str());
        pills.push(finalize_thermal_pill(cand, &fallback, 1, ctx));
    }

    if pills.len() < max_total {
        let mut remaining: Vec<&TempCandidate<'_>> = candidates
            .iter()
            .filter(|c| !chosen_keys.contains(&c.canonical_key.as_str()))
            .collect();
        remaining.sort_by(|a, b| compare_candidates_desc(a, b));
        for cand in remaining {
            if pills.len() >= max_total {
                break;
            }
            let fallback = clean_fallback_temp_label(&cand.chip.chip_name, &cand.sensor.label);
            pills.push(finalize_thermal_pill(cand, &fallback, 1, ctx));
        }
    }
}

fn finalize_thermal_pill(
    cand: &TempCandidate<'_>,
    fallback_label: &str,
    member_count: usize,
    ctx: &OverviewContext<'_>,
) -> ThermalPillModel {
    let label = ctx
        .config
        .resolve_sensor_label(&cand.canonical_key, fallback_label)
        .to_owned();
    let formatted_temp = fmt_temp(Some(cand.sensor.value), ctx.config.units.temp, 0).to_string();

    let metric = MetricThresholdInput::new(cand.sensor.value, cand.warn_c, cand.crit_c);
    let colors = ctx.module_colors(ModuleId::Thermal, Some(metric));

    let ov = merged_override(&ctx.config.theme, ModuleId::Thermal);
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let accent_color = if stroke_threshold {
        colors.graph_stroke
    } else {
        match cand.severity {
            AlertSeverity::Normal => colors.graph_stroke,
            AlertSeverity::Warn => colors.warn,
            AlertSeverity::Critical => colors.critical,
        }
    };

    let value_color = if text_threshold {
        colors.primary_text
    } else {
        match cand.severity {
            AlertSeverity::Normal => colors.primary_text,
            AlertSeverity::Warn => colors.warn,
            AlertSeverity::Critical => colors.critical,
        }
    };

    let label_color = match cand.severity {
        AlertSeverity::Normal => colors.secondary_text,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    };

    ThermalPillModel {
        group: cand.group,
        canonical_key: cand.canonical_key.clone(),
        label,
        temp_celsius: cand.sensor.value,
        formatted_temp,
        warn_celsius: cand.warn_c,
        crit_celsius: cand.crit_c,
        severity: cand.severity,
        member_count,
        accent_color,
        label_color,
        value_color,
    }
}

fn compare_candidates_desc(a: &TempCandidate<'_>, b: &TempCandidate<'_>) -> std::cmp::Ordering {
    b.severity
        .cmp(&a.severity)
        .then_with(|| b.sensor.value.total_cmp(&a.sensor.value))
        .then_with(|| a.canonical_key.cmp(&b.canonical_key))
}

fn candidate_is_hotter(a: &TempCandidate<'_>, b: &TempCandidate<'_>) -> bool {
    compare_candidates_desc(a, b) == std::cmp::Ordering::Less
}

fn pick_hottest_candidate<'a>(
    candidates: &'a [TempCandidate<'a>],
) -> Option<&'a TempCandidate<'a>> {
    candidates
        .iter()
        .min_by(|a, b| compare_candidates_desc(a, b))
}

fn pick_hottest_ref<'a>(candidates: &[&'a TempCandidate<'a>]) -> Option<&'a TempCandidate<'a>> {
    candidates
        .iter()
        .copied()
        .min_by(|a, b| compare_candidates_desc(a, b))
}

fn nvme_drive_fallback_label(device_id: &str, idx: usize) -> String {
    if let Some(rest) = device_id.strip_prefix("nvme")
        && !rest.is_empty()
        && rest.bytes().all(|b| b.is_ascii_digit())
    {
        return fl!("overview-fans-thermal-nvme-indexed", index = rest);
    }
    fl!("overview-fans-thermal-nvme-indexed", index = idx)
}

fn clean_fallback_temp_label(chip_name: &str, sensor_label: &str) -> String {
    let trimmed = sensor_label.trim();
    if !is_generic_channel_label(trimmed, "temp") {
        let stripped = trimmed
            .strip_suffix(" Temperature")
            .or_else(|| trimmed.strip_suffix(" Temp"))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(trimmed);
        return stripped.to_owned();
    }

    let lower = chip_name.trim().to_ascii_lowercase();
    if lower.starts_with("pch_") {
        return fl!("overview-fans-thermal-pch");
    }
    if lower == "acpitz" {
        return fl!("overview-fans-thermal-acpi");
    }
    if lower.starts_with("int340") {
        return fl!("overview-fans-thermal-board");
    }
    if matches!(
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
    ) {
        return fl!("overview-fans-thermal-ec");
    }
    if lower.starts_with("bat") || lower.starts_with("sbs-") {
        return fl!("overview-fans-thermal-battery");
    }
    if matches!(
        lower.as_str(),
        "coretemp" | "k10temp" | "k8temp" | "zenpower" | "cpu_thermal" | "x86_pkg_temp"
    ) {
        return fl!("overview-cpu-title");
    }
    if matches!(
        lower.as_str(),
        "amdgpu" | "radeon" | "nouveau" | "i915" | "xe" | "nvidia"
    ) {
        return fl!("overview-gpu-title");
    }

    let cleaned = chip_name
        .trim()
        .strip_suffix("_hwmon")
        .or_else(|| chip_name.trim().strip_suffix("_thermal"))
        .unwrap_or_else(|| chip_name.trim());
    if cleaned.is_empty() {
        fl!("overview-fans-thermal-board")
    } else {
        cleaned.to_owned()
    }
}

fn build_a11y_description(
    fans: &[FanGaugeModel],
    fan_overflow: Option<FanOverflowSummary>,
    raw_fan_count: usize,
    pills: &[ThermalPillModel],
    worst_severity: AlertSeverity,
) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(3);

    if fans.is_empty() {
        if raw_fan_count == 0 {
            parts.push(fl!("overview-fans-a11y-passive"));
        } else {
            parts.push(fl!("overview-fans-a11y-all-hidden"));
        }
    } else {
        let mut fan_items: Vec<String> = fans
            .iter()
            .map(|f| {
                fl!(
                    "overview-fans-a11y-fan-item",
                    label = f.label.as_str(),
                    rpm = f.rpm
                )
            })
            .collect();
        if let Some(ov) = fan_overflow {
            fan_items.push(fl!(
                "overview-fans-a11y-fan-overflow",
                count = ov.extra_count,
                max_rpm = ov.max_rpm
            ));
        }
        parts.push(fl!(
            "overview-fans-a11y-fans-list",
            items = fan_items.join(", ")
        ));
    }

    if !pills.is_empty() {
        let temp_items: Vec<String> = pills
            .iter()
            .map(|p| match p.severity {
                AlertSeverity::Normal => fl!(
                    "overview-fans-a11y-thermal-item",
                    label = p.label.as_str(),
                    temp = p.formatted_temp.as_str()
                ),
                AlertSeverity::Warn => fl!(
                    "overview-fans-a11y-thermal-item-warn",
                    label = p.label.as_str(),
                    temp = p.formatted_temp.as_str()
                ),
                AlertSeverity::Critical => fl!(
                    "overview-fans-a11y-thermal-item-critical",
                    label = p.label.as_str(),
                    temp = p.formatted_temp.as_str()
                ),
            })
            .collect();
        parts.push(fl!(
            "overview-fans-a11y-thermals-list",
            items = temp_items.join(", ")
        ));
    }

    let status = match worst_severity {
        AlertSeverity::Normal => fl!("overview-fans-a11y-open-tab"),
        AlertSeverity::Warn => fl!("overview-fans-a11y-open-tab-warn"),
        AlertSeverity::Critical => fl!("overview-fans-a11y-open-tab-critical"),
    };
    parts.push(status);

    parts.join(". ")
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

/// Truncates `text` cleanly to at most `max_chars` Unicode scalar values, appending `'…'`.
fn truncate_label(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if max_chars == 0 {
        return String::new();
    }
    let char_count = trimmed.chars().count();
    if char_count <= max_chars {
        return trimmed.to_owned();
    }
    if max_chars == 1 {
        return String::from("…");
    }
    let mut out: String = trimmed.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pulse_config::{AlertThreshold, PulseConfig, TempUnit, ThemeContext};
    use pulse_telemetry::{
        FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot, SensorId, SensorKind,
        SystemSnapshot,
    };

    use super::*;
    use crate::widgets::charts::OverviewChartCaches;

    fn make_fan(
        chip: &str,
        device_id: &str,
        channel: u32,
        label: &str,
        rpm: u32,
        max_rpm: Option<u32>,
        pwm_percent: Option<f32>,
    ) -> FanReading {
        FanReading {
            id: SensorId {
                chip_name: chip.to_owned(),
                device_id: device_id.to_owned(),
                kind: SensorKind::Fan,
                channel,
            },
            chip_name: chip.to_owned(),
            device_id: device_id.to_owned(),
            label: label.to_owned(),
            rpm,
            min_rpm: Some(0),
            max_rpm,
            pwm_percent,
        }
    }

    type TempSpec<'a> = (u32, &'a str, f32, Option<f32>, Option<f32>);

    fn make_temp_chip(
        chip: &str,
        device_id: &str,
        bus_class: HwmonBusClass,
        sensors: Vec<TempSpec<'_>>,
    ) -> HwmonChip {
        let built = sensors
            .into_iter()
            .map(|(ch, label, value, max, crit)| HwmonSensor {
                id: SensorId {
                    chip_name: chip.to_owned(),
                    device_id: device_id.to_owned(),
                    kind: SensorKind::Temperature,
                    channel: ch,
                },
                label: label.to_owned(),
                value,
                min: None,
                max,
                crit,
                fault: false,
            })
            .collect();
        HwmonChip {
            hwmon_dir: String::from("hwmon0"),
            chip_name: chip.to_owned(),
            device_id: device_id.to_owned(),
            device_path: None,
            bus_class,
            sensors: built,
        }
    }

    fn run_model(config: &PulseConfig, hwmon: HwmonSnapshot) -> FansThermalsCardModel {
        let snap = SystemSnapshot {
            hwmon,
            ..SystemSnapshot::default()
        };
        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        // Also exercise `view(&ctx)` to guarantee the widget tree constructs cleanly.
        let _el = view(&ctx);
        build_card_model(&ctx)
    }

    #[test]
    fn fan_layouts_zero_two_four_and_overflow_assign_unique_cache_slots() {
        let config = PulseConfig::default();

        // 0 fans -> passive fallback.
        let m0 = run_model(&config, HwmonSnapshot::default());
        assert_eq!(m0.fans, []);
        assert_eq!(m0.fan_overflow, None);
        assert_eq!(fan_grid_dimensions(0), (0, 0));
        assert!(m0.a11y_description.contains("Passive cooling"));

        // 2 fans -> single 1×2 row with disambiguated duplicate `"fan1"` labels.
        let hw2 = HwmonSnapshot {
            chips: Vec::new(),
            fans: vec![
                make_fan("acpi_fan", "INTC1063:00", 1, "fan1", 2_500, None, None),
                make_fan(
                    "acpi_fan",
                    "INTC1063:01",
                    1,
                    "fan1",
                    3_000,
                    Some(6_000),
                    None,
                ),
            ],
        };
        let m2 = run_model(&config, hw2);
        assert_eq!(m2.fans.len(), 2);
        assert_eq!(fan_grid_dimensions(m2.fans.len()), (1, 2));
        assert_eq!(m2.fans[0].label, "Fan 1");
        assert_eq!(m2.fans[1].label, "Fan 2");
        assert_eq!(m2.fans[0].cache_slot, 0);
        assert_eq!(m2.fans[1].cache_slot, 1);
        assert!((m2.fans[0].ratio - 0.5).abs() < 1e-5); // 2500 / 5000 default
        assert!((m2.fans[1].ratio - 0.5).abs() < 1e-5); // 3000 / 6000 max_rpm

        // 4 fans -> 2×2 grid, verifying PWM preference over max_rpm and stuck-0 PWM guard.
        let hw4 = HwmonSnapshot {
            chips: Vec::new(),
            fans: vec![
                make_fan(
                    "nct6798",
                    "nct6798.0",
                    1,
                    "CPU Fan",
                    1_800,
                    Some(3_600),
                    Some(75.0),
                ),
                make_fan(
                    "nct6798",
                    "nct6798.0",
                    2,
                    "Pump",
                    2_400,
                    Some(4_800),
                    Some(0.0),
                ),
                make_fan("nct6798", "nct6798.0", 3, "Front", 1_200, Some(2_400), None),
                make_fan("nct6798", "nct6798.0", 4, "Rear", 0, Some(2_000), Some(0.0)),
            ],
        };
        let m4 = run_model(&config, hw4);
        assert_eq!(m4.fans.len(), 4);
        assert_eq!(fan_grid_dimensions(m4.fans.len()), (2, 2));
        assert!((m4.fans[0].ratio - 0.75).abs() < 1e-5); // pwm_percent honored
        assert!((m4.fans[1].ratio - 0.50).abs() < 1e-5); // spinning fan ignores stuck 0% PWM
        assert!((m4.fans[2].ratio - 0.50).abs() < 1e-5); // max_rpm fallback
        assert!((m4.fans[3].ratio - 0.0).abs() < 1e-5); // stopped fan at 0 RPM
        let slots4: BTreeSet<usize> = m4.fans.iter().map(|f| f.cache_slot).collect();
        assert_eq!(slots4.len(), 4);

        // 8 visible fans -> capped at MAX_OVERVIEW_FAN_GAUGES (6) + overflow summary, zero aliasing.
        let hw8 = HwmonSnapshot {
            chips: Vec::new(),
            fans: (1..=8)
                .map(|ch| {
                    make_fan(
                        "nct6798",
                        "nct6798.0",
                        ch,
                        &format!("fan{ch}"),
                        ch * 400,
                        None,
                        None,
                    )
                })
                .collect(),
        };
        let m8 = run_model(&config, hw8);
        assert_eq!(m8.fans.len(), MAX_OVERVIEW_FAN_GAUGES);
        let slots8: BTreeSet<usize> = m8.fans.iter().map(|f| f.cache_slot).collect();
        assert_eq!(slots8.len(), MAX_OVERVIEW_FAN_GAUGES);
        assert_eq!(
            m8.fan_overflow,
            Some(FanOverflowSummary {
                extra_count: 2,
                max_rpm: 3_200,
            })
        );
    }

    #[test]
    fn sensor_aliases_and_hidden_sensors_apply_to_fans_and_thermals() {
        let mut config = PulseConfig::default();
        config.sensor_aliases.insert(
            String::from("acpi_fan/INTC1063:01/fan1"),
            String::from("GPU Blower"),
        );
        config.sensor_aliases.insert(
            String::from("spd5118/10-0052/temp1"),
            String::from("RAM Slot B"),
        );
        config
            .sensor_aliases
            .insert(String::from("nvme/nvme0/temp1"), String::from("Boot SSD"));
        config.sensor_aliases.insert(
            String::from("iwlwifi_1/0000:00:14.3/temp1"),
            String::from("Wi-Fi 7"),
        );

        // Hide fan 0 and DIMM 0 (10-0050).
        config
            .hidden_sensors
            .insert(String::from("acpi_fan/INTC1063:00/fan1"));
        config
            .hidden_sensors
            .insert(String::from("spd5118/10-0050/temp1"));

        let hwmon = HwmonSnapshot {
            chips: vec![
                make_temp_chip(
                    "spd5118",
                    "10-0050",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 55.0, Some(85.0), Some(95.0))],
                ),
                make_temp_chip(
                    "spd5118",
                    "10-0052",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 43.0, Some(85.0), Some(95.0))],
                ),
                make_temp_chip(
                    "nvme",
                    "nvme0",
                    HwmonBusClass::SlowBus,
                    vec![(1, "Composite", 48.0, Some(82.0), Some(85.0))],
                ),
                make_temp_chip(
                    "iwlwifi_1",
                    "0000:00:14.3",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 41.0, None, None)],
                ),
            ],
            fans: vec![
                make_fan("acpi_fan", "INTC1063:00", 1, "fan1", 2_000, None, None),
                make_fan("acpi_fan", "INTC1063:01", 1, "fan1", 2_600, None, None),
            ],
        };

        let model = run_model(&config, hwmon);

        // Fan 0 hidden -> only Fan 1 remains, aliased to "GPU Blower", retaining raw cache_slot 1.
        assert_eq!(model.fans.len(), 1);
        assert_eq!(model.fans[0].label, "GPU Blower");
        assert_eq!(model.fans[0].rpm, 2_600);
        assert_eq!(model.fans[0].cache_slot, 1);

        // DIMM 0 (55°C) hidden -> DIMM 1 (43°C) is the sole DDR5 sensor, aliased to "RAM Slot B".
        assert_eq!(model.thermal_pills.len(), 3);
        assert_eq!(model.thermal_pills[0].group, ThermalGroup::Ddr5Dimm);
        assert_eq!(model.thermal_pills[0].label, "RAM Slot B");
        assert_eq!(model.thermal_pills[0].formatted_temp, "43°C");
        assert_eq!(model.thermal_pills[0].member_count, 1);

        assert_eq!(model.thermal_pills[1].group, ThermalGroup::Nvme);
        assert_eq!(model.thermal_pills[1].label, "Boot SSD");
        assert_eq!(model.thermal_pills[1].formatted_temp, "48°C");

        assert_eq!(model.thermal_pills[2].group, ThermalGroup::Wifi);
        assert_eq!(model.thermal_pills[2].label, "Wi-Fi 7");
        assert_eq!(model.thermal_pills[2].formatted_temp, "41°C");
    }

    #[test]
    fn hidden_early_fan_with_more_than_six_raw_fans_avoids_cache_aliasing() {
        let mut config = PulseConfig::default();
        // Hide raw index 0 so raw index 6 becomes the 6th visible fan.
        config
            .hidden_sensors
            .insert(String::from("nct6798/nct6798.0/fan1"));

        let hwmon = HwmonSnapshot {
            chips: Vec::new(),
            fans: (1..=7)
                .map(|ch| {
                    make_fan(
                        "nct6798",
                        "nct6798.0",
                        ch,
                        &format!("Fan {ch}"),
                        1_000,
                        None,
                        None,
                    )
                })
                .collect(),
        };

        let model = run_model(&config, hwmon);
        assert_eq!(model.fans.len(), 6);
        assert_eq!(model.fan_overflow, None);
        // Raw indices 1..=5 keep slots 1..=5; raw index 6 claims the freed slot 0.
        let slots: Vec<usize> = model.fans.iter().map(|f| f.cache_slot).collect();
        assert_eq!(slots, vec![1, 2, 3, 4, 5, 0]);
        let unique: BTreeSet<usize> = slots.into_iter().collect();
        assert_eq!(unique.len(), 6);
    }

    #[test]
    fn grouped_spd5118_nvme_wifi_and_board_fallback_classification() {
        let config = PulseConfig::default();

        // Full modern laptop topology: 2× DDR5 DIMMs + 2× NVMe + iwlwifi.
        let laptop_hwmon = HwmonSnapshot {
            chips: vec![
                make_temp_chip(
                    "spd5118",
                    "10-0050",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 41.0, Some(85.0), Some(95.0))],
                ),
                make_temp_chip(
                    "spd5118",
                    "10-0052",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 46.0, Some(85.0), Some(95.0))],
                ),
                make_temp_chip(
                    "nvme",
                    "nvme0",
                    HwmonBusClass::SlowBus,
                    vec![
                        (1, "Composite", 44.0, Some(82.0), Some(85.0)),
                        (2, "Sensor 1", 51.0, Some(82.0), Some(85.0)),
                    ],
                ),
                make_temp_chip(
                    "nvme",
                    "nvme1",
                    HwmonBusClass::SlowBus,
                    vec![(1, "Composite", 39.0, Some(82.0), Some(85.0))],
                ),
                make_temp_chip(
                    "iwlwifi_1",
                    "0000:00:14.3",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 42.0, None, None)],
                ),
            ],
            fans: Vec::new(),
        };

        let model = run_model(&config, laptop_hwmon);
        assert_eq!(model.thermal_pills.len(), 4);
        assert_eq!(model.thermal_pills[0].group, ThermalGroup::Ddr5Dimm);
        assert_eq!(model.thermal_pills[0].label, "DDR5 ×2");
        assert_eq!(model.thermal_pills[0].formatted_temp, "46°C");
        assert_eq!(model.thermal_pills[0].member_count, 2);

        assert_eq!(model.thermal_pills[1].group, ThermalGroup::Nvme);
        assert_eq!(model.thermal_pills[1].label, "NVMe 0");
        assert_eq!(model.thermal_pills[1].formatted_temp, "51°C");

        assert_eq!(model.thermal_pills[2].group, ThermalGroup::Nvme);
        assert_eq!(model.thermal_pills[2].label, "NVMe 1");
        assert_eq!(model.thermal_pills[2].formatted_temp, "39°C");

        assert_eq!(model.thermal_pills[3].group, ThermalGroup::Wifi);
        assert_eq!(model.thermal_pills[3].label, "Wi-Fi");
        assert_eq!(model.thermal_pills[3].formatted_temp, "42°C");

        // Verify mt79 / ath / rtw Wi-Fi driver prefixes classify into ThermalGroup::Wifi.
        for drv in ["mt7921e", "ath11k_hwmon", "rtw89_8852be"] {
            let chip = make_temp_chip(drv, "pci0", HwmonBusClass::SlowBus, vec![]);
            assert_eq!(classify_thermal_group(&chip), ThermalGroup::Wifi);
        }

        // Fallback when DDR5/NVMe/Wi-Fi are absent: board/chipset sensors surface instead.
        let desktop_hwmon = HwmonSnapshot {
            chips: vec![
                make_temp_chip(
                    "coretemp",
                    "coretemp.0",
                    HwmonBusClass::FastPlatform,
                    vec![(1, "Package id 0", 58.0, Some(100.0), Some(105.0))],
                ),
                make_temp_chip(
                    "pch_cannonlake",
                    "pch.0",
                    HwmonBusClass::FastPlatform,
                    vec![(1, "temp1", 52.0, None, None)],
                ),
                make_temp_chip(
                    "nct6798",
                    "nct6798.0",
                    HwmonBusClass::SlowBus,
                    vec![
                        (1, "SYSTIN", 36.0, None, None),
                        (2, "VRM Temp", 49.0, None, None),
                    ],
                ),
            ],
            fans: Vec::new(),
        };

        let fb_model = run_model(&config, desktop_hwmon);
        assert_eq!(fb_model.thermal_pills.len(), 3);
        assert!(
            fb_model
                .thermal_pills
                .iter()
                .all(|p| p.group == ThermalGroup::BoardFallback)
        );
        assert_eq!(fb_model.thermal_pills[0].label, "PCH");
        assert_eq!(fb_model.thermal_pills[0].formatted_temp, "52°C");
        assert_eq!(fb_model.thermal_pills[1].label, "VRM");
        assert_eq!(fb_model.thermal_pills[1].formatted_temp, "49°C");
        assert_eq!(fb_model.thermal_pills[2].label, "SYSTIN");
    }

    #[test]
    fn warn_and_critical_threshold_coloring_and_fahrenheit_formatting() {
        let mut config = PulseConfig::default();
        config.units.temp = TempUnit::Fahrenheit;

        // Custom user override on Wi-Fi triggers Warn at 60°C, Critical at 70°C.
        config.alerts.sensor_overrides.insert(
            String::from("iwlwifi_1/0000:00:14.3/temp1"),
            AlertThreshold::new(60.0, 70.0, false),
        );

        let hwmon = HwmonSnapshot {
            chips: vec![
                // Normal: 45°C < 85°C hardware max.
                make_temp_chip(
                    "spd5118",
                    "10-0050",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 45.0, Some(85.0), Some(95.0))],
                ),
                // Warn: 72°C >= 70°C hardware max, < 85°C hardware crit.
                make_temp_chip(
                    "nvme",
                    "nvme0",
                    HwmonBusClass::SlowBus,
                    vec![(1, "Composite", 72.0, Some(70.0), Some(85.0))],
                ),
                // Critical: 75°C >= 70°C user override critical.
                make_temp_chip(
                    "iwlwifi_1",
                    "0000:00:14.3",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 75.0, None, None)],
                ),
            ],
            fans: Vec::new(),
        };

        let model = run_model(&config, hwmon);
        assert_eq!(model.thermal_pills.len(), 3);

        let dimm = &model.thermal_pills[0];
        let nvme = &model.thermal_pills[1];
        let wifi = &model.thermal_pills[2];

        assert_eq!(dimm.severity, AlertSeverity::Normal);
        assert_eq!(dimm.formatted_temp, "113°F");
        assert_eq!(dimm.accent_color, model.thermal_colors.graph_stroke);
        assert_eq!(dimm.value_color, model.thermal_colors.primary_text);

        assert_eq!(nvme.severity, AlertSeverity::Warn);
        assert_eq!(nvme.formatted_temp, "162°F");
        assert_eq!(nvme.accent_color, model.thermal_colors.warn);
        assert_eq!(nvme.value_color, model.thermal_colors.warn);

        assert_eq!(wifi.severity, AlertSeverity::Critical);
        assert_eq!(wifi.formatted_temp, "167°F");
        assert_eq!(wifi.accent_color, model.thermal_colors.critical);
        assert_eq!(wifi.value_color, model.thermal_colors.critical);

        // Card-level accent border and header icon reflect worst severity (Critical).
        assert_eq!(model.worst_severity, AlertSeverity::Critical);
        assert_eq!(model.accent_border, Some(model.thermal_colors.critical));
        assert_eq!(model.header_icon_color, model.thermal_colors.critical);
        assert!(model.a11y_description.contains("critical"));
    }

    #[test]
    fn bogus_zero_hw_threshold_falls_back_to_group_defaults() {
        let config = PulseConfig::default();
        let hwmon = HwmonSnapshot {
            chips: vec![make_temp_chip(
                "spd5118",
                "10-0050",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 40.0, Some(0.0), None)],
            )],
            fans: Vec::new(),
        };

        let model = run_model(&config, hwmon);
        assert_eq!(model.thermal_pills.len(), 1);
        assert_eq!(model.thermal_pills[0].severity, AlertSeverity::Normal);
        assert!((model.thermal_pills[0].warn_celsius - 65.0).abs() < 1e-5);
        assert!((model.thermal_pills[0].crit_celsius - 80.0).abs() < 1e-5);
    }

    #[test]
    fn three_plus_nvme_collapse_faulty_and_nan_skipped_and_compute_last_resort() {
        let config = PulseConfig::default();

        // 3 NVMe drives collapse to a single `"NVMe ×3"` pill showing the hottest drive.
        let mut faulty_chip = make_temp_chip(
            "spd5118",
            "10-0050",
            HwmonBusClass::SlowBus,
            vec![
                (1, "temp1", 99.0, Some(85.0), Some(95.0)),
                (2, "temp2", f32::NAN, Some(85.0), Some(95.0)),
            ],
        );
        faulty_chip.sensors[0].fault = true;

        let hwmon_nvme3 = HwmonSnapshot {
            chips: vec![
                faulty_chip,
                make_temp_chip(
                    "nvme",
                    "nvme0",
                    HwmonBusClass::SlowBus,
                    vec![(1, "Composite", 41.0, None, None)],
                ),
                make_temp_chip(
                    "nvme",
                    "nvme1",
                    HwmonBusClass::SlowBus,
                    vec![(1, "Composite", 53.0, None, None)],
                ),
                make_temp_chip(
                    "nvme",
                    "nvme2",
                    HwmonBusClass::SlowBus,
                    vec![(1, "Composite", 47.0, None, None)],
                ),
                make_temp_chip(
                    "iwlwifi_1",
                    "0000:00:14.3",
                    HwmonBusClass::SlowBus,
                    vec![(1, "temp1", 40.0, None, None)],
                ),
            ],
            fans: Vec::new(),
        };

        let m_nvme3 = run_model(&config, hwmon_nvme3);
        assert_eq!(m_nvme3.thermal_pills.len(), 2);
        assert_eq!(m_nvme3.thermal_pills[0].group, ThermalGroup::Nvme);
        assert_eq!(m_nvme3.thermal_pills[0].label, "NVMe ×3");
        assert_eq!(m_nvme3.thermal_pills[0].formatted_temp, "53°C");
        assert_eq!(m_nvme3.thermal_pills[1].group, ThermalGroup::Wifi);

        // When ONLY compute (`coretemp`) sensors exist, last-resort fallback surfaces them.
        let compute_only = HwmonSnapshot {
            chips: vec![make_temp_chip(
                "coretemp",
                "coretemp.0",
                HwmonBusClass::FastPlatform,
                vec![(1, "Package id 0", 54.0, Some(100.0), Some(105.0))],
            )],
            fans: Vec::new(),
        };
        let m_compute = run_model(&config, compute_only);
        assert_eq!(m_compute.thermal_pills.len(), 1);
        assert_eq!(
            m_compute.thermal_pills[0].group,
            ThermalGroup::ComputeFallback
        );
        assert_eq!(m_compute.thermal_pills[0].formatted_temp, "54°C");
    }

    #[test]
    fn custom_threshold_color_spec_and_all_fans_hidden_and_utf8_truncation() {
        let mut config = PulseConfig::default();
        config.theme.contrast_guard_enabled = false;
        let custom_normal = Rgba8::rgb(0x22, 0xCC, 0x88);
        let custom_warn = Rgba8::rgb(0xFF, 0xAA, 0x00);
        let custom_crit = Rgba8::rgb(0xEE, 0x22, 0x44);
        config.theme.module_overrides.insert(
            ModuleId::Thermal,
            ModuleColorOverride {
                graph_stroke: Some(ColorSpec::Threshold {
                    normal: custom_normal,
                    warn: custom_warn,
                    critical: custom_crit,
                    mode: pulse_config::ThresholdMode::Step,
                }),
                ..ModuleColorOverride::default()
            },
        );
        config
            .hidden_sensors
            .insert(String::from("acpi_fan/INTC1063:00/fan1"));

        let hwmon = HwmonSnapshot {
            chips: vec![make_temp_chip(
                "nvme",
                "nvme0",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 68.0, Some(65.0), Some(80.0))],
            )],
            fans: vec![make_fan(
                "acpi_fan",
                "INTC1063:00",
                1,
                "fan1",
                2_100,
                None,
                None,
            )],
        };

        let model = run_model(&config, hwmon);
        assert_eq!(model.fans, []);
        assert_eq!(model.raw_fan_count, 1);
        assert!(model.a11y_description.contains("All detected fans hidden"));
        assert_eq!(model.thermal_pills[0].severity, AlertSeverity::Warn);
        assert_eq!(model.thermal_pills[0].accent_color, custom_warn);

        // Multibyte UTF-8 truncation never panics and stays within char ceiling.
        assert_eq!(truncate_label("DDR5 ×2", 8), "DDR5 ×2");
        assert_eq!(truncate_label("DDR5 ×2 — Long Name", 8), "DDR5 ×2…");
        assert_eq!(truncate_label("DDR5 ×2 — Long Name", 8).chars().count(), 8);
    }
}

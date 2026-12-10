// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Hardware bound sanitization, threshold evaluation, sensor range normalization, and
//! unit formatting helpers for `TabId::Sensors`.

use pulse_config::{AlertSeverity, AlertThreshold, TempUnit};
use pulse_telemetry::{FanReading, HwmonSensor, SensorKind};

use crate::fl;
use crate::format::fmt_temp;

use super::{ChipCategory, RANGE_BAR_SCALE_UNITS, SensorRangeModel};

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

pub(super) fn format_sensor_value(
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

pub(super) fn sanitize_hw_bounds(sensor: &HwmonSensor) -> (Option<f32>, Option<f32>, Option<f32>) {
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

    if let Some(lo) = min
        && (max.is_some_and(|hi| lo >= hi) || crit.is_some_and(|cr| lo >= cr))
    {
        min = None;
    }

    (min, max, crit)
}

pub(super) fn evaluate_override_rule(rule: AlertThreshold, value: f32) -> AlertSeverity {
    if !value.is_finite() || !rule.warn.is_finite() || !rule.critical.is_finite() {
        return AlertSeverity::Normal;
    }
    if rule.critical < rule.warn {
        rule.evaluate_low(value)
    } else {
        rule.evaluate_high(value)
    }
}

pub(super) fn evaluate_sensor_severity(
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

#[allow(clippy::too_many_arguments)]
pub(super) fn compute_sensor_range(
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

pub(super) fn ratio_to_fill_units(ratio: f32) -> u16 {
    if !ratio.is_finite() || ratio <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let raw = (ratio.clamp(0.0, 1.0) * f32::from(RANGE_BAR_SCALE_UNITS)).round() as u16;
    raw.min(RANGE_BAR_SCALE_UNITS)
}

pub(super) fn compute_fan_gauge_ratio(fan: &FanReading) -> f32 {
    if let Some(pwm) = fan.pwm_percent.filter(|p| p.is_finite())
        && (pwm > 0.0 || fan.rpm == 0)
    {
        return (pwm / 100.0).clamp(0.0, 1.0);
    }

    #[allow(clippy::cast_precision_loss)]
    let max_rpm = fan.max_rpm.filter(|&m| m > 0).map_or_else(
        || {
            if fan.rpm <= 2_200 {
                2_500.0
            } else if fan.rpm <= 4_800 {
                5_000.0
            } else {
                (fan.rpm as f32) * 1.15
            }
        },
        |m| m as f32,
    );

    #[allow(clippy::cast_precision_loss)]
    (fan.rpm as f32 / max_rpm).clamp(0.0, 1.0)
}

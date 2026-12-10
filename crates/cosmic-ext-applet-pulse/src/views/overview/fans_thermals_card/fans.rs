// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Fan tachometer gauge models, cache-slot assignment, and shared fan RPM ratio/label helpers.

use pulse_config::{AlertSeverity, MetricThresholdInput, ModuleId, ResolvedModuleColors, Rgba8};
use pulse_telemetry::{FanReading, HwmonSnapshot};

use crate::fl;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::MAX_OVERVIEW_FAN_GAUGES;
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_color,
};

use super::thermals::truncate_label;

/// Default fan RPM ceiling used when hardware exposes neither `pwm_percent` nor `max_rpm`.
const DEFAULT_FAN_MAX_RPM: f32 = 5_000.0;

/// Maximum label characters rendered beneath a 2-column semicircle fan gauge.
const FAN_CELL_MAX_LABEL_CHARS: usize = 12;

/// Prepared view model for one visible fan tachometer semicircle gauge.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct FanGaugeModel {
    pub(super) cache_slot: usize,
    #[allow(dead_code)]
    pub(super) canonical_key: String,
    pub(super) label: String,
    pub(super) display_label: String,
    pub(super) rpm: u32,
    pub(super) pwm_percent: Option<f32>,
    pub(super) ratio: f32,
    pub(super) severity: AlertSeverity,
    pub(super) stroke: Rgba8,
    pub(super) value_color: Rgba8,
    pub(super) label_color: Rgba8,
}

/// Compact overflow summary when more than [`MAX_OVERVIEW_FAN_GAUGES`] visible fans exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FanOverflowSummary {
    pub(super) extra_count: usize,
    pub(super) max_rpm: u32,
}

/// Builds up to [`MAX_OVERVIEW_FAN_GAUGES`] visible fan gauge models with guaranteed
/// unique `cache_slot` indices (preserving `cache_slot == raw_idx` whenever possible so
/// `OverviewChartCaches::invalidate_for_update` aligns 1:1 with selective cache clearing).
pub(super) fn build_fan_gauges(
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

    let visible_refs: Vec<&FanReading> = visible.iter().map(|(_, f)| *f).collect();
    let duplicate_generic = has_duplicate_generic_fan_labels(&visible_refs);
    let display_count = visible.len().min(MAX_OVERVIEW_FAN_GAUGES);
    let raw_indices: Vec<usize> = visible[..display_count].iter().map(|(i, _)| *i).collect();
    let cache_slots = assign_fan_cache_slots(&raw_indices);

    let ov = merged_module_override(&ctx.config.theme, ModuleId::Fan);
    let stroke_threshold = is_threshold_override(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_override(ov.primary_text.as_ref());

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

        let stroke = resolve_severity_color(
            colors.graph_stroke,
            colors.warn,
            colors.critical,
            severity,
            stroke_threshold,
        );
        let value_color = resolve_severity_color(
            colors.primary_text,
            colors.warn,
            colors.critical,
            severity,
            text_threshold,
        );
        let label_color = severity_color(severity, colors, colors.secondary_text);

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
pub(super) fn assign_fan_cache_slots(raw_indices: &[usize]) -> Vec<usize> {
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
/// spinning), then `max_rpm`, and falls back to an adaptive RPM ceiling (`2_500 RPM` for quiet
/// desktop case fans `<= 2_200 RPM`, `5_000 RPM` for laptop/blower fans `<= 4_800 RPM`, and
/// `rpm * 1.15` for ultra-high-RPM server fans).
pub(crate) fn compute_fan_gauge_ratio(fan: &FanReading) -> f32 {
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
                DEFAULT_FAN_MAX_RPM
            } else {
                (fan.rpm as f32) * 1.15
            }
        },
        |m| m as f32,
    );

    #[allow(clippy::cast_precision_loss)]
    (fan.rpm as f32 / max_rpm).clamp(0.0, 1.0)
}

/// Returns `(rows, cols)` grid dimensions for `visible_gauge_count` fan gauges.
#[cfg(test)]
pub(super) const fn fan_grid_dimensions(visible_gauge_count: usize) -> (usize, usize) {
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
pub(super) const fn fan_gauge_height_px(gauge_count: usize) -> f32 {
    match gauge_count {
        0 | 1 => 56.0,
        2 => 52.0,
        3 | 4 => 46.0,
        _ => 42.0,
    }
}

/// Picks semicircle gauge stroke width in logical pixels based on visible fan count.
pub(super) const fn fan_gauge_stroke_width(gauge_count: usize) -> f32 {
    match gauge_count {
        0..=2 => 5.5,
        3 | 4 => 5.0,
        _ => 4.5,
    }
}

/// Returns `true` when two or more fans share the same generic `fan<N>` channel label.
pub(crate) fn has_duplicate_generic_fan_labels(fans: &[&FanReading]) -> bool {
    let mut seen: Vec<String> = Vec::with_capacity(fans.len());
    for fan in fans {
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

/// Synthesizes a clean localized fallback fan label (`"Fan 1"`, `"Fan 2"`, ...) for generic
/// raw sysfs channel names while preserving vendor-supplied descriptive labels.
pub(crate) fn fallback_fan_label(
    fan: &FanReading,
    visible_pos: usize,
    duplicate_generic: bool,
) -> String {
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

/// Returns `true` when `label` is empty or matches `<prefix><digits>` case-insensitively.
pub(crate) fn is_generic_channel_label(label: &str, prefix: &str) -> bool {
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

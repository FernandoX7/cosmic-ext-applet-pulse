// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Palette resolution, RAM breakdown adapter, ZRAM swap correlation, and spaced-unit
//! byte formatting helpers for the Memory detail tab.

use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, PresetSwatch, ResolvedModuleColors, Rgba8,
    SizeStandard, WCAG_AA, auto_adjust_contrast,
};
use pulse_telemetry::{MemorySnapshot, SwapDeviceKind, SwapDeviceSnapshot};

use crate::fl;
use crate::views::overview::memory_card::{
    compute_memory_breakdown as compute_overview_breakdown, pick_distinct_cache_color,
};
use crate::views::tabs::TabContext;
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
};

use super::model::{MemoryBreakdown, MemoryTabPalette};

/// Computes non-overlapping `Used` / `Cache` / `Free` RAM breakdown via the shared Overview
/// memory partition algorithm.
pub(super) fn compute_memory_breakdown(mem: &MemorySnapshot) -> MemoryBreakdown {
    let b = compute_overview_breakdown(mem);
    MemoryBreakdown {
        total_kib: b.total_kib,
        used_kib: b.active_kib,
        cache_kib: b.cache_kib,
        free_kib: b.free_kib,
        used_frac: b.active_frac,
        cache_frac: b.cache_frac,
        free_frac: b.free_frac,
        usage_percent: b.usage_percent,
    }
}

/// Correlates a ZRAM device name (e.g. `"zram0"`) with its `/proc/swaps` entry by matching
/// `/dev/<name>`, basename `<name>`, or unique [`SwapDeviceKind::Zram`] fallback.
pub(super) fn correlate_zram_swap<'a>(
    zram_name: &str,
    zram_count: usize,
    swap_devices: &'a [SwapDeviceSnapshot],
) -> Option<&'a SwapDeviceSnapshot> {
    if !zram_name.is_empty() {
        if let Some(exact) = swap_devices
            .iter()
            .find(|dev| dev.path.strip_prefix("/dev/") == Some(zram_name))
        {
            return Some(exact);
        }
        if let Some(by_base) = swap_devices
            .iter()
            .find(|dev| dev.path.rsplit('/').next() == Some(zram_name))
        {
            return Some(by_base);
        }
    }

    if zram_count == 1 {
        let mut zram_swaps = swap_devices
            .iter()
            .filter(|dev| dev.kind == SwapDeviceKind::Zram);
        if let Some(first) = zram_swaps.next()
            && zram_swaps.next().is_none()
        {
            return Some(first);
        }
    }

    None
}

pub(super) fn format_zram_ratio_exact(ratio: f32) -> String {
    if ratio >= 100.0 {
        format!("{ratio:.1}×")
    } else {
        format!("{ratio:.2}×")
    }
}

pub(super) fn resolve_memory_palette(
    ctx: &TabContext<'_>,
    breakdown: &MemoryBreakdown,
) -> (ResolvedModuleColors, AlertSeverity, MemoryTabPalette) {
    let severity = breakdown
        .usage_percent
        .map_or(AlertSeverity::Normal, |pct| {
            ctx.config.alerts.memory_usage.evaluate_high(pct)
        });
    let metric_input = breakdown.usage_percent.map(|pct| {
        MetricThresholdInput::new(
            pct,
            ctx.config.alerts.memory_usage.warn,
            ctx.config.alerts.memory_usage.critical,
        )
    });

    let colors = ctx.module_colors(ModuleId::Memory, metric_input);
    let ov = merged_module_override(&ctx.config.theme, ModuleId::Memory);
    let icon_threshold = is_threshold_override(ov.icon.as_ref());
    let stroke_threshold = is_threshold_override(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_override(ov.primary_text.as_ref());

    let icon = resolve_severity_color(
        colors.icon,
        colors.warn,
        colors.critical,
        severity,
        icon_threshold,
    );
    let used_arc = resolve_severity_color(
        colors.graph_stroke,
        colors.warn,
        colors.critical,
        severity,
        stroke_threshold,
    );
    let sparkline_stroke = used_arc;
    let hero_value_text = resolve_severity_color(
        colors.primary_text,
        colors.warn,
        colors.critical,
        severity,
        text_threshold,
    );
    let card_accent_border = severity_border(severity, colors);

    let effective_bg = colors.pill_bg.alpha_blend_over(ctx.theme_ctx.bg_base);
    let min_text_ratio = f64::from(ctx.config.theme.effective_min_contrast_ratio());
    let guard_enabled = ctx.config.theme.contrast_guard_enabled;

    let guard_color = |raw: Rgba8, target_ratio: f64| -> Rgba8 {
        if guard_enabled {
            auto_adjust_contrast(raw, effective_bg, target_ratio)
        } else {
            raw
        }
    };

    let cache_target = min_text_ratio.min(WCAG_AA);
    let cache_arc = pick_distinct_cache_color(ctx.resolver.palette(), used_arc, |swatch| {
        guard_color(swatch, cache_target)
    });
    let ok_badge = ctx.guarded_swatch(PresetSwatch::Ok);

    let palette = MemoryTabPalette {
        icon,
        used_arc,
        cache_arc,
        free_track: colors.secondary_text,
        primary_text: colors.primary_text,
        secondary_text: colors.secondary_text,
        hero_value_text,
        sparkline_stroke,
        ok_badge,
        warn: colors.warn,
        critical: colors.critical,
        card_accent_border,
    };

    (colors, severity, palette)
}

pub(super) const fn swap_severity_color(
    severity: AlertSeverity,
    is_idle: bool,
    palette: &MemoryTabPalette,
) -> Rgba8 {
    if is_idle {
        return palette.secondary_text;
    }
    match severity {
        AlertSeverity::Normal => palette.primary_text,
        AlertSeverity::Warn => palette.warn,
        AlertSeverity::Critical => palette.critical,
    }
}

pub(super) fn swap_kind_label(kind: SwapDeviceKind) -> String {
    match kind {
        SwapDeviceKind::File => fl!("tab-memory-swap-kind-file"),
        SwapDeviceKind::Partition => fl!("tab-memory-swap-kind-partition"),
        SwapDeviceKind::Zram => fl!("tab-memory-swap-kind-zram"),
        SwapDeviceKind::Other => fl!("tab-memory-swap-kind-other"),
    }
}

/// Scales `bytes` into `(scaled_value, unit_index)`, promoting before rounding would
/// reach the unit base (so `1023.96 MiB` formats cleanly as `1.0 GiB`, never `1024.0 MiB`).
fn scale_bytes(bytes: u64, size_standard: SizeStandard, decimal_places: u8) -> (f64, usize) {
    let base = size_standard.base();
    let unit_count = size_standard.byte_units().len();
    #[allow(clippy::cast_precision_loss)]
    let mut value = bytes as f64;
    let mut idx = 0_usize;

    while value >= base && idx + 1 < unit_count {
        value /= base;
        idx += 1;
    }

    if idx > 0 && idx + 1 < unit_count {
        let factor = match decimal_places {
            0 => 1.0_f64,
            1 => 10.0_f64,
            _ => 100.0_f64,
        };
        let rounded = (value * factor).round() / factor;
        if rounded >= base {
            value /= base;
            idx += 1;
        }
    }

    (value, idx)
}

/// Formats a byte count cleanly with a space before the unit (e.g. `"17.3 GiB"`, `"512.0 MiB"`, `"0 B"`).
pub(super) fn fmt_bytes_spaced(
    bytes: u64,
    size_standard: SizeStandard,
    decimal_places: u8,
) -> String {
    let units = size_standard.byte_units();
    let (value, idx) = scale_bytes(bytes, size_standard, decimal_places);
    if idx == 0 {
        format!("{bytes} B")
    } else {
        let prec = usize::from(decimal_places.min(2));
        format!("{value:.prec$} {}", units[idx])
    }
}

/// Formats `used / total` cleanly: shares the trailing unit when both scale to the same unit
/// (e.g. `"17.3 / 32.0 GiB"`), or shows explicit units when magnitudes differ (`"512.0 MiB / 4.0 GiB"`).
pub(super) fn fmt_used_of_total_spaced(
    used_bytes: u64,
    total_bytes: u64,
    size_standard: SizeStandard,
    decimal_places: u8,
) -> String {
    if total_bytes == 0 {
        return String::from("-- / --");
    }

    let units = size_standard.byte_units();
    let (used_val, used_idx) = scale_bytes(used_bytes, size_standard, decimal_places);
    let (total_val, total_idx) = scale_bytes(total_bytes, size_standard, decimal_places);
    let prec = usize::from(decimal_places.min(2));

    if used_idx == total_idx {
        if total_idx == 0 {
            format!("{used_bytes} / {total_bytes} B")
        } else {
            format!(
                "{used_val:.prec$} / {total_val:.prec$} {}",
                units[total_idx]
            )
        }
    } else {
        format!(
            "{} / {}",
            fmt_bytes_spaced(used_bytes, size_standard, decimal_places),
            fmt_bytes_spaced(total_bytes, size_standard, decimal_places),
        )
    }
}

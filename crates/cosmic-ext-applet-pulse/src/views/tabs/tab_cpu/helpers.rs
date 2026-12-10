// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Core temperature correlation, threshold-aware palette resolution, sparkline series
//! construction, and rate/frequency formatting helpers for `TabId::Cpu`.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, PresetSwatch, ResolvedModuleColors, Rgba8,
};
use pulse_telemetry::{CoreSnapshot, CoreTempReading, CpuSnapshot, HistoryPoint};

use crate::fl;
use crate::views::tabs::{HistoryRange, TabContext, truncate_ellipsis};
use crate::widgets::charts::SparklineSeries;
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
};

use super::{CoreThermalMode, CpuTabColors};

/// Maximum displayed characters for cpufreq / scheduler metadata strings.
const MAX_METADATA_VALUE_CHARS: usize = 28;

pub(super) fn parse_core_temp_label_id(label: &str) -> Option<u32> {
    let mut parts = label.split_whitespace();
    let prefix = parts.next()?;
    if !prefix.eq_ignore_ascii_case("core") {
        return None;
    }
    let digits = parts.next()?;
    if parts.next().is_some() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok()
}

fn compare_core_temp_readings(a: &CoreTempReading, b: &CoreTempReading) -> std::cmp::Ordering {
    let pa = parse_core_temp_label_id(&a.label);
    let pb = parse_core_temp_label_id(&b.label);
    pa.is_none()
        .cmp(&pb.is_none())
        .then_with(|| pa.unwrap_or(u32::MAX).cmp(&pb.unwrap_or(u32::MAX)))
        .then_with(|| a.index.cmp(&b.index))
        .then_with(|| a.label.cmp(&b.label))
}

pub(super) fn correlate_core_temps(
    cores: &[CoreSnapshot],
    core_temps: &[CoreTempReading],
) -> (CoreThermalMode, HashMap<u32, f32>, Vec<CoreTempReading>) {
    let mut finite: Vec<CoreTempReading> = core_temps
        .iter()
        .filter(|r| r.celsius.is_finite())
        .cloned()
        .collect();

    if finite.is_empty() {
        return (CoreThermalMode::PackageFallback, HashMap::new(), Vec::new());
    }

    if !cores.is_empty() && finite.len() == cores.len() {
        let logical_ids: HashSet<u32> = cores.iter().map(|c| c.core_id).collect();
        let mut matched = HashMap::with_capacity(cores.len());
        let mut exact_one_to_one = true;

        for reading in &finite {
            let Some(parsed_id) = parse_core_temp_label_id(&reading.label) else {
                exact_one_to_one = false;
                break;
            };
            if !logical_ids.contains(&parsed_id)
                || matched.insert(parsed_id, reading.celsius).is_some()
            {
                exact_one_to_one = false;
                break;
            }
        }

        if exact_one_to_one && matched.len() == cores.len() {
            return (CoreThermalMode::InlinePerCore, matched, Vec::new());
        }
    }

    finite.sort_unstable_by(compare_core_temp_readings);

    (CoreThermalMode::DedicatedSubGrid, HashMap::new(), finite)
}

pub(super) fn resolve_cpu_tab_colors(
    ctx: &TabContext<'_>,
    usage: Option<f32>,
    temp_c: Option<f32>,
    usage_severity: AlertSeverity,
    temp_severity: AlertSeverity,
    overall_severity: AlertSeverity,
) -> (ResolvedModuleColors, CpuTabColors) {
    let usage_metric = usage.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.cpu_usage.warn,
            ctx.config.alerts.cpu_usage.critical,
        )
    });
    let temp_metric = temp_c.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.cpu_temp_c.warn,
            ctx.config.alerts.cpu_temp_c.critical,
        )
    });

    let usage_colors = ctx.module_colors(ModuleId::Cpu, usage_metric);
    let temp_colors = ctx.module_colors(ModuleId::Cpu, temp_metric);
    let accent_text = ctx.guarded_swatch(PresetSwatch::Accent);
    let ov = merged_module_override(&ctx.config.theme, ModuleId::Cpu);

    let custom_icon_threshold = is_threshold_override(ov.icon.as_ref());
    let custom_text_threshold = is_threshold_override(ov.primary_text.as_ref());
    let custom_stroke_threshold = is_threshold_override(ov.graph_stroke.as_ref());

    let icon = resolve_severity_color(
        usage_colors.icon,
        usage_colors.warn,
        usage_colors.critical,
        overall_severity,
        custom_icon_threshold,
    );
    let usage_text = resolve_severity_color(
        usage_colors.primary_text,
        usage_colors.warn,
        usage_colors.critical,
        usage_severity,
        custom_text_threshold,
    );
    let sparkline_stroke = resolve_severity_color(
        usage_colors.graph_stroke,
        usage_colors.warn,
        usage_colors.critical,
        usage_severity,
        custom_stroke_threshold,
    );
    let temp_badge = if temp_c.is_none() {
        temp_colors.secondary_text
    } else if custom_text_threshold {
        temp_colors.primary_text
    } else if custom_icon_threshold {
        temp_colors.icon
    } else {
        resolve_severity_color(
            temp_colors.icon,
            temp_colors.warn,
            temp_colors.critical,
            temp_severity,
            false,
        )
    };
    let card_accent_border = severity_border(overall_severity, usage_colors);

    (
        usage_colors,
        CpuTabColors {
            icon,
            temp_badge,
            usage_text,
            primary_text: usage_colors.primary_text,
            secondary_text: usage_colors.secondary_text,
            accent_text,
            warn: usage_colors.warn,
            critical: usage_colors.critical,
            sparkline_stroke,
            card_accent_border,
        },
    )
}

pub(super) const fn color_for_severity(severity: AlertSeverity, colors: CpuTabColors) -> Rgba8 {
    match severity {
        AlertSeverity::Normal => colors.primary_text,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

pub(super) fn extract_avg_max_frequencies(cpu: &CpuSnapshot) -> (Option<f32>, Option<f32>) {
    let mut core_max_mhz: Option<f32> = None;
    let mut core_sum_mhz = 0.0_f64;
    let mut core_freq_count = 0_u32;

    for core in cpu.cores.iter().filter(|c| c.online) {
        if let Some(mhz) = core.freq_mhz().filter(|v| v.is_finite() && *v > 0.0) {
            core_max_mhz = Some(core_max_mhz.map_or(mhz, |cur| cur.max(mhz)));
            core_sum_mhz += f64::from(mhz);
            core_freq_count = core_freq_count.saturating_add(1);
        }
    }

    let derived_avg_mhz = if core_freq_count > 0 {
        #[allow(clippy::cast_possible_truncation)]
        Some((core_sum_mhz / f64::from(core_freq_count)) as f32)
    } else {
        None
    };

    let avg_mhz = cpu
        .avg_freq_mhz
        .filter(|v| v.is_finite() && *v > 0.0)
        .or(derived_avg_mhz);

    let explicit_max_mhz = cpu.max_freq_mhz.filter(|v| v.is_finite() && *v > 0.0);
    let max_mhz = match (explicit_max_mhz, core_max_mhz) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => avg_mhz,
    };

    (avg_mhz, max_mhz)
}

pub(super) fn build_cpu_sparkline_series(
    history: &[HistoryPoint],
    current_usage: Option<f32>,
) -> SparklineSeries {
    if let Some(first_valid) = history
        .iter()
        .position(|pt| pt.cpu_percent.is_some_and(f32::is_finite))
    {
        return SparklineSeries::from_slice_mapped_downsampled(
            &history[first_valid..],
            100.0,
            |pt| pt.cpu_percent.filter(|v| v.is_finite()).unwrap_or(0.0),
        );
    }

    if let Some(usage) = current_usage.filter(|v| v.is_finite()) {
        return SparklineSeries::from_slice_mapped_downsampled(&[usage], 100.0, |&v| v);
    }

    SparklineSeries::empty()
}

pub(super) fn build_sparkline_caption(
    range: HistoryRange,
    has_300s_history: bool,
    series_is_empty: bool,
) -> String {
    if series_is_empty {
        return fl!("tab-cpu-history-sampling");
    }
    match range {
        HistoryRange::Sec60 => fl!("tab-cpu-history-60s"),
        HistoryRange::Min5 if has_300s_history => fl!("tab-cpu-history-5m-downsampled"),
        HistoryRange::Min5 => fl!("tab-cpu-history-5m-warming-up"),
    }
}

pub(super) fn fmt_detail_freq_mhz(mhz: Option<f32>) -> String {
    match mhz.filter(|v| v.is_finite() && *v > 0.0) {
        Some(m) if m >= 999.5 => format!("{:.2} GHz", m / 1_000.0),
        Some(m) => format!("{m:.0} MHz"),
        None => String::from("-- GHz"),
    }
}

pub(super) fn fmt_rate_per_sec(rate: f64) -> String {
    let safe = if rate.is_finite() && rate > 0.0 {
        rate
    } else {
        0.0
    };
    let mut out = String::with_capacity(16);
    if safe >= 999_950.0 {
        let _ = write!(out, "{:.2} M/s", safe / 1_000_000.0);
    } else if safe >= 999.5 {
        let _ = write!(out, "{:.1} k/s", safe / 1_000.0);
    } else {
        let _ = write!(out, "{safe:.0} /s");
    }
    out
}

pub(super) fn format_core_count_badge(online_cores: usize, total_cores: usize) -> Option<String> {
    if total_cores == 0 {
        None
    } else if online_cores == total_cores {
        Some(fl!("tab-cpu-core-count", count = total_cores))
    } else {
        Some(fl!(
            "tab-cpu-cores-online",
            online = online_cores.to_string(),
            total = total_cores.to_string(),
        ))
    }
}

pub(super) fn finite_non_neg(val: f32) -> Option<f32> {
    if val.is_finite() {
        Some(val.max(0.0))
    } else {
        None
    }
}

pub(super) fn clean_meta_token(raw: Option<&str>) -> Option<String> {
    let cleaned = sanitize_inline_text(raw?.trim());
    if cleaned.is_empty() {
        None
    } else {
        Some(truncate_ellipsis(&cleaned, MAX_METADATA_VALUE_CHARS))
    }
}

pub(super) fn sanitize_inline_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if !ch.is_control() {
            out.push(ch);
        }
    }
    out
}

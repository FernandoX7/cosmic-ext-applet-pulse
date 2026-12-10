// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction, `/proc/cpuinfo` model parsing, and shared CPU telemetry
//! helpers for the Overview CPU card and detailed CPU tab.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use pulse_config::{
    AlertSeverity, AlertThreshold, MetricThresholdInput, ModuleId, ResolvedModuleColors, Rgba8,
};
use pulse_telemetry::{CpuSnapshot, HistoryPoint};

use crate::fl;
use crate::format::{fmt_load_avg, fmt_percent, fmt_temp};
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    AreaSparklineConfig, PerCoreBarGridConfig, PerCoreValues, SparklineSeries,
};
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
    truncate_ellipsis,
};

/// Maximum displayed characters for the single-line CPU model name when paired with
/// a right-aligned core count tag inside the 184 px inner card width.
pub(super) const MAX_MODEL_CHARS_WITH_CORES: usize = 24;

/// Maximum displayed characters for the single-line CPU model name without a core count tag.
pub(super) const MAX_MODEL_CHARS_SOLO: usize = 28;

/// Minimum spread (in MHz) between peak/boost frequency and average frequency before
/// displaying a dedicated secondary `avg ...` line below the boost clock.
pub(super) const DISTINCT_AVG_FREQ_DELTA_MHZ: f32 = 150.0;

/// Defensive cap on lines scanned from `/proc/cpuinfo` during one-time startup discovery.
const MAX_CPUINFO_LINES: usize = 4_096;

/// Process-lifetime cached raw host CPU model string read once from `/proc/cpuinfo`.
static HOST_CPU_MODEL: LazyLock<Option<String>> =
    LazyLock::new(|| read_proc_cpuinfo_model(Path::new("/proc/cpuinfo")));

/// Returns the process-lifetime cached raw host CPU model string read once from `/proc/cpuinfo`.
pub(crate) fn host_cpu_model() -> Option<&'static str> {
    HOST_CPU_MODEL.as_deref()
}

/// Extracted live CPU peak/boost and average frequency readings in MHz.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct CpuFreqSummary {
    /// Peak/boost frequency across online cores in MHz (prefers `max_freq_mhz` and
    /// per-core `freq_khz` maximum, falling back to `avg_freq_mhz`).
    pub(super) peak_mhz: Option<f32>,
    /// Mean current frequency across online cores in MHz.
    pub(super) avg_mhz: Option<f32>,
    /// `true` when both peak and average are known and differ by at least
    /// [`DISTINCT_AVG_FREQ_DELTA_MHZ`].
    pub(super) show_distinct_avg: bool,
}

/// Resolved semantic and threshold-aware colors for the Overview CPU Bento card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CpuCardColors {
    pub(super) icon: Rgba8,
    pub(super) temp_badge: Rgba8,
    pub(super) usage_text: Rgba8,
    pub(super) primary_text: Rgba8,
    pub(super) secondary_text: Rgba8,
    pub(super) sparkline_stroke: Rgba8,
    pub(super) card_accent_border: Option<Rgba8>,
}

/// Pure, testable view model for the Overview CPU Bento card.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct CpuCardModel {
    pub(super) model_display: String,
    #[allow(dead_code)]
    pub(super) model_full: String,
    pub(super) core_badge: Option<String>,
    pub(super) usage_text: String,
    pub(super) temp_text: Option<String>,
    pub(super) primary_freq_text: String,
    pub(super) secondary_meta_text: Option<String>,
    pub(super) has_live_freq: bool,
    #[allow(dead_code)]
    pub(super) usage_severity: AlertSeverity,
    #[allow(dead_code)]
    pub(super) temp_severity: AlertSeverity,
    #[allow(dead_code)]
    pub(super) overall_severity: AlertSeverity,
    pub(super) colors: CpuCardColors,
    pub(super) sparkline_series: SparklineSeries,
    pub(super) sparkline_config: AreaSparklineConfig,
    pub(super) core_values: PerCoreValues,
    pub(super) core_grid_config: PerCoreBarGridConfig,
    pub(super) a11y_name: String,
    pub(super) a11y_description: String,
}

/// Builds the complete [`CpuCardModel`] from live telemetry and an injected raw CPU model string.
#[allow(clippy::too_many_lines)]
pub(super) fn build_cpu_card_model(
    ctx: &OverviewContext<'_>,
    raw_model_name: Option<&str>,
) -> CpuCardModel {
    let cpu = &ctx.snapshot.cpu;
    let usage = cpu.usage_percent.filter(|v| v.is_finite());
    let temp_c = extract_package_temp_celsius(cpu);
    let freq = extract_cpu_frequencies(cpu);

    let usage_severity = usage.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.cpu_usage.evaluate_high(v)
    });
    let temp_severity = temp_c.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.cpu_temp_c.evaluate_high(v)
    });
    let overall_severity = usage_severity.max(temp_severity);

    let (usage_colors, colors) = resolve_cpu_card_colors(
        ctx,
        usage,
        temp_c,
        usage_severity,
        temp_severity,
        overall_severity,
    );

    let total_cores = cpu.cores.len();
    let online_cores = cpu.cores.iter().filter(|c| c.online).count();
    let core_badge = format_core_badge(online_cores, total_cores);

    let model_full = raw_model_name
        .and_then(clean_cpu_model_name)
        .unwrap_or_else(|| fl!("overview-cpu-fallback-model"));
    let max_model_chars = if core_badge.is_some() {
        MAX_MODEL_CHARS_WITH_CORES
    } else {
        MAX_MODEL_CHARS_SOLO
    };
    let model_display = truncate_ellipsis(&model_full, max_model_chars);

    let usage_text = fmt_percent(usage, 0).to_string();
    let temp_text = temp_c.map(|t| fmt_temp(Some(t), ctx.config.units.temp, 0).to_string());
    let has_live_freq = freq.peak_mhz.is_some();

    // When `cpufreq` is absent (VMs, restricted kernels), promote 1m load average into the
    // right-side primary slot with 5m load below instead of rendering a dead `"-- GHz"`.
    let (primary_freq_text, secondary_meta_text) = if has_live_freq {
        let primary = fmt_card_freq(freq.peak_mhz);
        let secondary = if freq.show_distinct_avg {
            Some(fl!(
                "overview-cpu-avg-freq",
                freq = fmt_card_freq(freq.avg_mhz)
            ))
        } else {
            cpu.load_avg
                .filter(|l| l.one.is_finite() && l.one >= 0.0)
                .map(|load| {
                    fl!(
                        "overview-cpu-load-avg",
                        load = fmt_load_avg(Some(load.one)).to_string()
                    )
                })
        };
        (primary, secondary)
    } else if let Some(load) = cpu.load_avg.filter(|l| l.one.is_finite() && l.one >= 0.0) {
        let primary = fl!(
            "overview-cpu-load-avg",
            load = fmt_load_avg(Some(load.one)).to_string()
        );
        let secondary = (load.five.is_finite() && load.five >= 0.0).then(|| {
            fl!(
                "overview-cpu-load-5m",
                load = fmt_load_avg(Some(load.five)).to_string()
            )
        });
        (primary, secondary)
    } else {
        (
            fmt_card_freq(None),
            usage.is_none().then(|| fl!("overview-cpu-sampling")),
        )
    };

    let sparkline_series = build_cpu_sparkline_series(ctx.history_60s, usage);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(usage_colors);
    sparkline_config.stroke = colors.sparkline_stroke;

    let core_values = PerCoreValues::from_percentages(cpu.cores.iter().map(|c| {
        if c.online {
            c.usage_percent.unwrap_or(0.0)
        } else {
            0.0
        }
    }));
    let core_grid_config = per_core_grid_config(usage_colors, &ctx.config.alerts.cpu_usage);

    let a11y_description = build_a11y_description(
        &model_full,
        &usage_text,
        temp_text.as_deref().unwrap_or(""),
        temp_c.is_some(),
        freq,
        online_cores,
        total_cores,
        overall_severity,
    );

    CpuCardModel {
        model_display,
        model_full,
        core_badge,
        usage_text,
        temp_text,
        primary_freq_text,
        secondary_meta_text,
        has_live_freq,
        usage_severity,
        temp_severity,
        overall_severity,
        colors,
        sparkline_series,
        sparkline_config,
        core_values,
        core_grid_config,
        a11y_name: fl!("overview-cpu-a11y-name"),
        a11y_description,
    }
}

fn resolve_cpu_card_colors(
    ctx: &OverviewContext<'_>,
    usage: Option<f32>,
    temp_c: Option<f32>,
    usage_severity: AlertSeverity,
    temp_severity: AlertSeverity,
    overall_severity: AlertSeverity,
) -> (ResolvedModuleColors, CpuCardColors) {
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
        CpuCardColors {
            icon,
            temp_badge,
            usage_text,
            primary_text: usage_colors.primary_text,
            secondary_text: usage_colors.secondary_text,
            sparkline_stroke,
            card_accent_border,
        },
    )
}

/// Extracts the CPU package temperature in °C, falling back to the hottest individual core reading.
pub(crate) fn extract_package_temp_celsius(cpu: &CpuSnapshot) -> Option<f32> {
    cpu.coretemp
        .package_celsius
        .filter(|v| v.is_finite())
        .or_else(|| {
            cpu.coretemp
                .core_temps
                .iter()
                .map(|r| r.celsius)
                .filter(|v| v.is_finite())
                .reduce(f32::max)
        })
}

/// Extracts peak/boost and mean frequencies in MHz from `cpu`, synthesizing from per-core
/// readings when aggregate fields are absent.
pub(super) fn extract_cpu_frequencies(cpu: &CpuSnapshot) -> CpuFreqSummary {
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
    let peak_mhz = match (explicit_max_mhz, core_max_mhz) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => avg_mhz,
    };

    let show_distinct_avg = match (peak_mhz, avg_mhz) {
        (Some(peak), Some(avg)) => (peak - avg).abs() >= DISTINCT_AVG_FREQ_DELTA_MHZ,
        _ => false,
    };

    CpuFreqSummary {
        peak_mhz,
        avg_mhz,
        show_distinct_avg,
    }
}

/// Formats a CPU clock frequency in MHz for popover card display (`"5.2 GHz"`, `"850 MHz"`, `"-- GHz"`).
pub(super) fn fmt_card_freq(mhz: Option<f32>) -> String {
    match mhz.filter(|v| v.is_finite() && *v > 0.0) {
        Some(m) if m >= 999.5 => format!("{:.1} GHz", m / 1_000.0),
        Some(m) => format!("{m:.0} MHz"),
        None => String::from("-- GHz"),
    }
}

fn format_core_badge(online_cores: usize, total_cores: usize) -> Option<String> {
    if total_cores == 0 {
        None
    } else if online_cores == total_cores {
        Some(fl!("overview-cpu-cores-compact", total = total_cores))
    } else {
        Some(fl!(
            "overview-cpu-cores-online-compact",
            online = online_cores,
            total = total_cores
        ))
    }
}

/// Builds a normalized `[0.0, 1.0]` CPU utilization sparkline series from history samples,
/// falling back to a single-point live series when history is empty.
pub(crate) fn build_cpu_sparkline_series(
    history: &[HistoryPoint],
    current_usage: Option<f32>,
) -> SparklineSeries {
    let series = SparklineSeries::from_iter_normalized(
        history
            .iter()
            .filter_map(|pt| pt.cpu_percent.filter(|v| v.is_finite())),
        100.0,
    );
    if series.is_empty()
        && let Some(usage) = current_usage.filter(|v| v.is_finite())
    {
        return SparklineSeries::from_iter_normalized(std::iter::once(usage), 100.0);
    }
    series
}

/// Builds a [`PerCoreBarGridConfig`] synced to `alerts.cpu_usage` warn/critical ratios.
pub(crate) fn per_core_grid_config(
    colors: ResolvedModuleColors,
    alerts: &AlertThreshold,
) -> PerCoreBarGridConfig {
    let mut cfg = PerCoreBarGridConfig::from_module_colors(colors);
    let warn = if alerts.warn.is_finite() {
        (alerts.warn / 100.0).clamp(0.0, 1.0)
    } else {
        cfg.warn_ratio
    };
    let crit = if alerts.critical.is_finite() {
        (alerts.critical / 100.0).clamp(warn, 1.0)
    } else {
        cfg.critical_ratio.max(warn)
    };
    cfg.warn_ratio = warn;
    cfg.critical_ratio = crit;
    cfg
}

#[allow(clippy::too_many_arguments)]
fn build_a11y_description(
    model_name: &str,
    usage_text: &str,
    temp_text: &str,
    has_temp: bool,
    freq: CpuFreqSummary,
    online_cores: usize,
    total_cores: usize,
    severity: AlertSeverity,
) -> String {
    let mut clauses = Vec::with_capacity(6);
    clauses.push(fl!(
        "overview-cpu-a11y-utilization",
        model = model_name,
        usage = usage_text
    ));
    if has_temp {
        clauses.push(fl!("overview-cpu-a11y-package-temp", temp = temp_text));
    }
    if let Some(peak) = freq.peak_mhz {
        clauses.push(fl!(
            "overview-cpu-a11y-peak-freq",
            freq = fmt_card_freq(Some(peak))
        ));
        if freq.show_distinct_avg {
            clauses.push(fl!(
                "overview-cpu-avg-freq",
                freq = fmt_card_freq(freq.avg_mhz)
            ));
        }
    }
    if total_cores > 0 {
        if online_cores == total_cores {
            clauses.push(fl!("overview-cpu-a11y-cores", count = total_cores));
        } else {
            clauses.push(fl!(
                "overview-cpu-a11y-cores-online",
                online = online_cores,
                total = total_cores
            ));
        }
    }
    match severity {
        AlertSeverity::Normal => {}
        AlertSeverity::Warn => clauses.push(fl!("overview-severity-warn")),
        AlertSeverity::Critical => clauses.push(fl!("overview-severity-critical")),
    }
    fl!("overview-cpu-a11y-desc", summary = clauses.join(", "))
}

/// Reads the host CPU model string from `/proc/cpuinfo` (with ARM64 device-tree fallback).
fn read_proc_cpuinfo_model(path: &Path) -> Option<String> {
    if let Ok(file) = File::open(path)
        && let Some(model) = parse_proc_cpuinfo_reader(BufReader::new(file))
    {
        return Some(model);
    }
    // ARM64 SBCs and System76 Thelio Astra / Ampere systems without `model name` in cpuinfo
    // often expose a clean board/SoC string in `/sys/firmware/devicetree/base/model`.
    std::fs::read("/sys/firmware/devicetree/base/model")
        .ok()
        .and_then(|bytes| {
            let trimmed = String::from_utf8_lossy(&bytes)
                .trim_matches(|c: char| c == '\0' || c.is_whitespace())
                .to_owned();
            (!trimmed.is_empty()).then_some(trimmed)
        })
}

/// Extracts the primary CPU model line from a `/proc/cpuinfo` reader, exiting on the first
/// `model name` match (line 5 on `x86_64`), falling back to ARM `Model`/`Hardware`/`Processor`,
/// and decoding ARM64 `CPU implementer` + `CPU part` MIDR tables (e.g. Ampere Altra, Neoverse,
/// Cortex-A76/A72, Qualcomm Oryon, Apple Silicon).
pub(crate) fn parse_proc_cpuinfo_reader<R: BufRead>(reader: R) -> Option<String> {
    let mut model_fallback: Option<String> = None;
    let mut hardware_fallback: Option<String> = None;
    let mut processor_fallback: Option<String> = None;
    let mut arm_implementer: Option<u32> = None;
    let mut arm_part: Option<u32> = None;

    for line_res in reader.lines().take(MAX_CPUINFO_LINES) {
        let Ok(line) = line_res else {
            break;
        };
        let Some((raw_key, raw_val)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key.trim();
        let val = raw_val.trim();
        if val.is_empty() {
            continue;
        }
        if key.eq_ignore_ascii_case("model name") {
            return Some(val.to_owned());
        }
        if model_fallback.is_none()
            && key.eq_ignore_ascii_case("model")
            && val.chars().any(|c| c.is_ascii_alphabetic())
        {
            model_fallback = Some(val.to_owned());
        } else if hardware_fallback.is_none() && key.eq_ignore_ascii_case("hardware") {
            hardware_fallback = Some(val.to_owned());
        } else if processor_fallback.is_none()
            && key.eq_ignore_ascii_case("processor")
            && val.chars().any(|c| c.is_ascii_alphabetic())
        {
            processor_fallback = Some(val.to_owned());
        } else if arm_implementer.is_none() && key.eq_ignore_ascii_case("cpu implementer") {
            arm_implementer = parse_hex_u32(val);
        } else if arm_part.is_none() && key.eq_ignore_ascii_case("cpu part") {
            arm_part = parse_hex_u32(val);
        }
    }

    model_fallback
        .or(hardware_fallback)
        .or(processor_fallback)
        .or_else(|| decode_arm64_midr(arm_implementer?, arm_part?))
}

fn parse_hex_u32(raw: &str) -> Option<u32> {
    let trimmed = raw.trim();
    let hex = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    u32::from_str_radix(hex, 16).ok()
}

fn decode_arm64_midr(implementer: u32, part: u32) -> Option<String> {
    let name = match (implementer, part) {
        // Arm Ltd. (0x41) — including Ampere Altra (Neoverse N1) used in System76 Thelio Astra
        (0x41, 0xd0c) => "ARM Neoverse N1",
        (0x41, 0xd49) => "ARM Neoverse N2",
        (0x41, 0xd40) => "ARM Neoverse V1",
        (0x41, 0xd4f) => "ARM Neoverse V2",
        (0x41, 0xd03) => "ARM Cortex-A53",
        (0x41, 0xd05) => "ARM Cortex-A55",
        (0x41, 0xd07) => "ARM Cortex-A57",
        (0x41, 0xd08) => "ARM Cortex-A72",
        (0x41, 0xd09) => "ARM Cortex-A73",
        (0x41, 0xd0a) => "ARM Cortex-A75",
        (0x41, 0xd0b) => "ARM Cortex-A76",
        (0x41, 0xd0d) => "ARM Cortex-A77",
        (0x41, 0xd41) => "ARM Cortex-A78",
        (0x41, 0xd44) => "ARM Cortex-X1",
        (0x41, 0xd48) => "ARM Cortex-X2",
        (0x41, 0xd4e) => "ARM Cortex-X3",
        (0x41, 0xd82) => "ARM Cortex-X4",
        // Ampere Computing (0xc0)
        (0xc0, 0xac3) => "AmpereOne",
        (0xc0, _) => "Ampere ARM64",
        // Apple Silicon (0x61)
        (0x61, 0x022 | 0x023) => "Apple M1",
        (0x61, 0x032 | 0x033) => "Apple M2",
        (0x61, _) => "Apple Silicon",
        // Qualcomm (0x51)
        (0x51, 0x001) => "Qualcomm Oryon",
        (0x51, _) => "Qualcomm ARM64",
        _ => return None,
    };
    Some(name.to_owned())
}

/// Strips trademark clutter, base-clock `@ ...` suffixes, integrated-graphics marketing
/// suffixes, and redundant core-count/generation noise from a raw `/proc/cpuinfo` model string.
///
/// Examples:
/// - `"Intel(R) Core(TM) Ultra 9 275HX"` -> `"Intel Core Ultra 9 275HX"`
/// - `"AMD Ryzen 9 9950X 16-Core Processor"` -> `"AMD Ryzen 9 9950X"`
/// - `"Intel(R) Core(TM) i7-10750H CPU @ 2.60GHz"` -> `"Intel Core i7-10750H"`
/// - `"13th Gen Intel(R) Core(TM) i7-13700H"` -> `"Intel Core i7-13700H"`
/// - `"AMD Ryzen 7 7840U w/ Radeon 780M Graphics"` -> `"AMD Ryzen 7 7840U"`
pub(crate) fn clean_cpu_model_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    // 1. Remove trademark/copyright glyphs and parenthesized tags.
    let mut s = strip_trademark_markers(trimmed);

    // 2. Drop trailing base-clock suffix (`" @ 2.60GHz"`).
    if let Some(at_idx) = s.find(" @ ") {
        s.truncate(at_idx);
    }

    // 3. Drop integrated-GPU marketing suffix (`" w/ Radeon ..."` / `" with Radeon ..."`).
    if let Some(cut) = find_ascii_ci(&s, " w/ ") {
        s.truncate(cut);
    }
    if let Some(cut) = find_ascii_ci(&s, " with ") {
        let tail = &s[cut + " with ".len()..];
        if contains_ascii_ci(tail, "radeon")
            || contains_ascii_ci(tail, "graphics")
            || contains_ascii_ci(tail, "vega")
        {
            s.truncate(cut);
        }
    }

    // 4. Tokenize and strip redundant prefixes/suffixes cleanly.
    let mut tokens: Vec<&str> = s.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }

    // Strip leading `"13th Gen "` before `"Intel"` (`i7-13700H` already encodes generation).
    if tokens.len() >= 3
        && is_ordinal_token(tokens[0])
        && tokens[1].eq_ignore_ascii_case("gen")
        && tokens[2].eq_ignore_ascii_case("intel")
    {
        tokens.drain(..2);
    }

    // Strip standalone `"processor"` word when meaningful model tokens remain.
    let non_processor_count = tokens
        .iter()
        .filter(|t| !t.eq_ignore_ascii_case("processor"))
        .count();
    if non_processor_count >= 2 {
        tokens.retain(|t| !t.eq_ignore_ascii_case("processor"));
    }

    // Strip noisy trailing `"CPU"`, `"16-Core"`, `"64-Cores"`, or `"16 Core"` suffixes.
    while tokens.len() > 1 {
        let last = tokens[tokens.len() - 1];
        if last.eq_ignore_ascii_case("cpu") || is_hyphenated_core_count(last) {
            tokens.pop();
            continue;
        }
        if tokens.len() > 2
            && (last.eq_ignore_ascii_case("core") || last.eq_ignore_ascii_case("cores"))
            && tokens[tokens.len() - 2].chars().all(|c| c.is_ascii_digit())
        {
            tokens.pop();
            tokens.pop();
            continue;
        }
        break;
    }

    let cleaned = tokens.join(" ");
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn strip_trademark_markers(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let rest = &input[i..];
        if let Some(skip) = match_paren_trademark(rest) {
            i += skip;
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if !matches!(ch, '\u{00AE}' | '\u{2122}' | '\u{00A9}') {
            out.push(ch);
        }
        i += ch.len_utf8();
    }

    out
}

fn match_paren_trademark(s: &str) -> Option<usize> {
    for tag in ["(r)", "(c)", "(tm)"] {
        if s.len() >= tag.len()
            && s.is_char_boundary(tag.len())
            && s[..tag.len()].eq_ignore_ascii_case(tag)
        {
            return Some(tag.len());
        }
    }
    None
}

fn find_ascii_ci(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack
        .as_bytes()
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

fn contains_ascii_ci(haystack: &str, needle: &str) -> bool {
    find_ascii_ci(haystack, needle).is_some()
}

fn is_ordinal_token(token: &str) -> bool {
    let Some(suffix_start) = token.len().checked_sub(2) else {
        return false;
    };
    if suffix_start == 0 || !token.is_char_boundary(suffix_start) {
        return false;
    }
    let (digits, suffix) = token.split_at(suffix_start);
    digits.bytes().all(|b| b.is_ascii_digit())
        && (suffix.eq_ignore_ascii_case("st")
            || suffix.eq_ignore_ascii_case("nd")
            || suffix.eq_ignore_ascii_case("rd")
            || suffix.eq_ignore_ascii_case("th"))
}

fn is_hyphenated_core_count(token: &str) -> bool {
    let Some((digits, suffix)) = token.split_once('-') else {
        return false;
    };
    !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (suffix.eq_ignore_ascii_case("core") || suffix.eq_ignore_ascii_case("cores"))
}

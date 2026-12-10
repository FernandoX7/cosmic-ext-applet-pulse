// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: CPU model, aggregate utilization, live boost/avg frequency,
//! package temperature threshold badge, cached 60s sparkline, and compact per-core bar grid.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, AlertThreshold, ColorSpec, MetricThresholdInput, ModuleColorOverride, ModuleId,
    ResolvedModuleColors, Rgba8, TabId, ThemeConfig,
};
use pulse_telemetry::{CpuSnapshot, HistoryPoint};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_load_avg, fmt_percent, fmt_temp};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    AreaSparklineConfig, PerCoreBarGridConfig, PerCoreValues, SparklineSeries, area_sparkline,
    per_core_bar_grid,
};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, rgba8_to_color, status_badge,
};

/// Height of the 60-second CPU utilization area sparkline in logical pixels.
const CPU_SPARKLINE_HEIGHT_PX: f32 = 38.0;

/// Height of the compact per-core utilization bar grid in logical pixels.
///
/// Sized so 24-core hybrid P/E CPUs (`2 × 12` layout) render crisp ~14 px vertical bars
/// while keeping Row 1 bottom-edge parity flush with [`super::gpu_card`].
const CPU_CORE_GRID_HEIGHT_PX: f32 = 32.0;

/// Maximum displayed characters for the single-line CPU model name when paired with
/// a right-aligned core count tag inside the 184 px inner card width.
const MAX_MODEL_CHARS_WITH_CORES: usize = 24;

/// Maximum displayed characters for the single-line CPU model name without a core count tag.
const MAX_MODEL_CHARS_SOLO: usize = 28;

/// Minimum spread (in MHz) between peak/boost frequency and average frequency before
/// displaying a dedicated secondary `avg ...` line below the boost clock.
const DISTINCT_AVG_FREQ_DELTA_MHZ: f32 = 150.0;

/// Defensive cap on lines scanned from `/proc/cpuinfo` during one-time startup discovery.
const MAX_CPUINFO_LINES: usize = 4_096;

/// Process-lifetime cached raw host CPU model string read once from `/proc/cpuinfo`.
static HOST_CPU_MODEL: LazyLock<Option<String>> =
    LazyLock::new(|| read_proc_cpuinfo_model(Path::new("/proc/cpuinfo")));

/// Extracted live CPU peak/boost and average frequency readings in MHz.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct CpuFreqSummary {
    /// Peak/boost frequency across online cores in MHz (prefers `max_freq_mhz` and
    /// per-core `freq_khz` maximum, falling back to `avg_freq_mhz`).
    peak_mhz: Option<f32>,
    /// Mean current frequency across online cores in MHz.
    avg_mhz: Option<f32>,
    /// `true` when both peak and average are known and differ by at least
    /// [`DISTINCT_AVG_FREQ_DELTA_MHZ`].
    show_distinct_avg: bool,
}

/// Resolved semantic and threshold-aware colors for the Overview CPU Bento card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CpuCardColors {
    icon: Rgba8,
    temp_badge: Rgba8,
    usage_text: Rgba8,
    primary_text: Rgba8,
    secondary_text: Rgba8,
    sparkline_stroke: Rgba8,
    card_accent_border: Option<Rgba8>,
}

/// Pure, testable view model for the Overview CPU Bento card.
#[derive(Debug, Clone, PartialEq)]
struct CpuCardModel {
    model_display: String,
    model_full: String,
    core_badge: Option<String>,
    usage_text: String,
    temp_text: String,
    primary_freq_text: String,
    secondary_meta_text: Option<String>,
    has_live_freq: bool,
    usage_severity: AlertSeverity,
    temp_severity: AlertSeverity,
    overall_severity: AlertSeverity,
    colors: CpuCardColors,
    sparkline_series: SparklineSeries,
    sparkline_config: AreaSparklineConfig,
    core_values: PerCoreValues,
    core_grid_config: PerCoreBarGridConfig,
    a11y_name: String,
    a11y_description: String,
}

/// Renders the Overview CPU Bento card (clicking navigates to [`TabId::Cpu`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let model = build_cpu_card_model(ctx, HOST_CPU_MODEL.as_deref());

    let header = bento_card_header(
        PulseIcon::Cpu,
        model.colors.icon,
        fl!("overview-cpu-title"),
        Some(status_badge(model.temp_text, model.colors.temp_badge)),
    );

    let model_row = render_model_row(
        model.model_display,
        model.core_badge,
        model.colors.secondary_text,
    );

    let hero_row = render_hero_row(
        model.usage_text,
        model.primary_freq_text,
        model.secondary_meta_text,
        model.has_live_freq,
        model.colors,
    );

    let sparkline = area_sparkline(
        &model.sparkline_series,
        &model.sparkline_config,
        &ctx.caches.cpu_sparkline,
        Length::Fill,
        CPU_SPARKLINE_HEIGHT_PX,
    );

    let core_grid: Element<'a, Message> = if model.core_values.is_empty() {
        widget::container(
            widget::text::caption(fl!("overview-cpu-sampling-cores"))
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(
                    model.colors.secondary_text,
                ))),
        )
        .width(Length::Fill)
        .height(Length::Fixed(CPU_CORE_GRID_HEIGHT_PX))
        .align_y(Vertical::Center)
        .into()
    } else {
        per_core_bar_grid(
            &model.core_values,
            model.core_grid_config,
            &ctx.caches.cpu_core_grid,
            Length::Fill,
            CPU_CORE_GRID_HEIGHT_PX,
        )
    };

    let content = widget::column::with_capacity(5)
        .spacing(5)
        .width(Length::Fill)
        .push(header)
        .push(model_row)
        .push(hero_row)
        .push(sparkline)
        .push(core_grid);

    bento_card_button_with_accent(
        content,
        model.a11y_name,
        model.a11y_description,
        model.colors.card_accent_border,
        Message::SelectTab(TabId::Cpu),
    )
    .into()
}

fn render_model_row<'a>(
    model_display: String,
    core_badge: Option<String>,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let muted = rgba8_to_color(secondary_color);
    let mut row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(model_display)
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(muted)),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(badge) = core_badge {
        row = row.push(
            widget::text::caption(badge)
                .size(10.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(muted)),
        );
    }

    row.into()
}

fn render_hero_row<'a>(
    usage_text: String,
    primary_freq_text: String,
    secondary_meta_text: Option<String>,
    has_live_freq: bool,
    colors: CpuCardColors,
) -> Element<'a, Message> {
    let freq_primary_color = if has_live_freq {
        colors.primary_text
    } else {
        colors.secondary_text
    };

    let mut freq_col = widget::column::with_capacity(2)
        .align_x(Horizontal::Right)
        .spacing(1)
        .push(
            widget::text::caption(primary_freq_text)
                .size(11.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(freq_primary_color))),
        );

    if let Some(meta) = secondary_meta_text {
        freq_col = freq_col.push(
            widget::text::caption(meta)
                .size(10.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        );
    }

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::title4(usage_text)
                .size(22.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.usage_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(freq_col)
        .into()
}

/// Builds the complete [`CpuCardModel`] from live telemetry and an injected raw CPU model string.
fn build_cpu_card_model(ctx: &OverviewContext<'_>, raw_model_name: Option<&str>) -> CpuCardModel {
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
    let temp_text = fmt_temp(temp_c, ctx.config.units.temp, 0).to_string();
    let primary_freq_text = fmt_card_freq(freq.peak_mhz);
    let has_live_freq = freq.peak_mhz.is_some();

    let secondary_meta_text = if freq.show_distinct_avg {
        Some(fl!(
            "overview-cpu-avg-freq",
            freq = fmt_card_freq(freq.avg_mhz)
        ))
    } else if let Some(load) = cpu.load_avg.filter(|l| l.one.is_finite() && l.one >= 0.0) {
        Some(fl!(
            "overview-cpu-load-avg",
            load = fmt_load_avg(Some(load.one)).to_string()
        ))
    } else if usage.is_none() && freq.peak_mhz.is_none() {
        Some(fl!("overview-cpu-sampling"))
    } else {
        None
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
        &temp_text,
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
    let ov = merged_cpu_override(&ctx.config.theme);

    let custom_icon_threshold = matches!(ov.icon, Some(ColorSpec::Threshold { .. }));
    let custom_text_threshold = matches!(ov.primary_text, Some(ColorSpec::Threshold { .. }));
    let custom_stroke_threshold = matches!(ov.graph_stroke, Some(ColorSpec::Threshold { .. }));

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
    let card_accent_border = match overall_severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(usage_colors.warn),
        AlertSeverity::Critical => Some(usage_colors.critical),
    };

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

fn merged_cpu_override(theme: &ThemeConfig) -> ModuleColorOverride {
    theme.module_overrides.get(&ModuleId::Cpu).map_or_else(
        || theme.global_override.clone(),
        |module_ov| module_ov.merge_over(&theme.global_override),
    )
}

const fn resolve_severity_color(
    normal: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return normal;
    }
    match severity {
        AlertSeverity::Normal => normal,
        AlertSeverity::Warn => warn,
        AlertSeverity::Critical => critical,
    }
}

fn extract_package_temp_celsius(cpu: &CpuSnapshot) -> Option<f32> {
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
fn extract_cpu_frequencies(cpu: &CpuSnapshot) -> CpuFreqSummary {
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
fn fmt_card_freq(mhz: Option<f32>) -> String {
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

fn build_cpu_sparkline_series(
    history_60s: &[HistoryPoint],
    current_usage: Option<f32>,
) -> SparklineSeries {
    let series = SparklineSeries::from_iter_normalized(
        history_60s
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

fn per_core_grid_config(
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

/// Reads the host CPU model string from a `/proc/cpuinfo`-formatted file once.
fn read_proc_cpuinfo_model(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    parse_proc_cpuinfo_reader(BufReader::new(file))
}

/// Extracts the primary CPU model line from a `/proc/cpuinfo` reader, exiting on the first
/// `model name` match (line 5 on `x86_64`) or falling back to ARM `Model`/`Hardware`/`Processor`.
fn parse_proc_cpuinfo_reader<R: BufRead>(reader: R) -> Option<String> {
    let mut model_fallback: Option<String> = None;
    let mut hardware_fallback: Option<String> = None;
    let mut processor_fallback: Option<String> = None;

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
        if model_fallback.is_none() && key.eq_ignore_ascii_case("model") {
            model_fallback = Some(val.to_owned());
        } else if hardware_fallback.is_none() && key.eq_ignore_ascii_case("hardware") {
            hardware_fallback = Some(val.to_owned());
        } else if processor_fallback.is_none()
            && key.eq_ignore_ascii_case("processor")
            && val.chars().any(|c| c.is_ascii_alphabetic())
        {
            processor_fallback = Some(val.to_owned());
        }
    }

    model_fallback.or(hardware_fallback).or(processor_fallback)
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
    let b = s.as_bytes();
    if b.len() >= 3 && b[0] == b'(' && matches!(b[1], b'R' | b'r' | b'C' | b'c') && b[2] == b')' {
        return Some(3);
    }
    if b.len() >= 4
        && b[0] == b'('
        && matches!(b[1], b'T' | b't')
        && matches!(b[2], b'M' | b'm')
        && b[3] == b')'
    {
        return Some(4);
    }
    None
}

fn find_ascii_ci(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || n.len() > h.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&idx| h[idx..idx + n.len()].eq_ignore_ascii_case(n))
}

fn contains_ascii_ci(haystack: &str, needle: &str) -> bool {
    find_ascii_ci(haystack, needle).is_some()
}

fn is_ordinal_token(token: &str) -> bool {
    if token.len() < 3 {
        return false;
    }
    let split = token.len() - 2;
    let (prefix, suffix) = token.split_at(split);
    !prefix.is_empty()
        && prefix.chars().all(|c| c.is_ascii_digit())
        && (suffix.eq_ignore_ascii_case("st")
            || suffix.eq_ignore_ascii_case("nd")
            || suffix.eq_ignore_ascii_case("rd")
            || suffix.eq_ignore_ascii_case("th"))
}

fn is_hyphenated_core_count(token: &str) -> bool {
    let Some((num, suffix)) = token.split_once('-') else {
        return false;
    };
    !num.is_empty()
        && num.chars().all(|c| c.is_ascii_digit())
        && (suffix.eq_ignore_ascii_case("core") || suffix.eq_ignore_ascii_case("cores"))
}

/// Truncates `text` to at most `max_chars` Unicode scalar values, appending `'…'` cleanly.
fn truncate_ellipsis(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    if max_chars == 1 {
        return String::from("…");
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    while out.ends_with([' ', '-', '/', ',']) {
        out.pop();
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use pulse_config::{PulseConfig, TempUnit, ThemeContext, ThresholdMode};
    use pulse_telemetry::{
        CoreSnapshot, CoreTempReading, CoretempSnapshot, LoadAverage, SystemSnapshot,
    };

    use super::*;
    use crate::widgets::charts::{OverviewChartCaches, compute_core_grid_layout};

    fn make_hybrid_24core_snapshot() -> SystemSnapshot {
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(38.4);
        snap.cpu.coretemp = CoretempSnapshot {
            package_celsius: Some(54.2),
            package_max_celsius: Some(100.0),
            package_crit_celsius: Some(105.0),
            core_temps: vec![CoreTempReading {
                index: 2,
                label: String::from("Core 0"),
                celsius: 56.0,
                max_celsius: Some(100.0),
                crit_celsius: Some(105.0),
            }],
        };

        // 8 P-cores (boosting up to 5.4 GHz) + 16 E-cores (cruising at 2.6-3.1 GHz).
        let mut cores = Vec::with_capacity(24);
        for id in 0..24_u32 {
            let is_p_core = id < 8;
            let freq_khz = if id == 2 {
                5_400_000
            } else if is_p_core {
                4_600_000
            } else {
                2_800_000
            };
            #[allow(clippy::cast_precision_loss)]
            let usage = if is_p_core {
                45.0 + (id as f32) * 5.0
            } else {
                12.0 + ((id - 8) as f32) * 2.0
            };
            cores.push(CoreSnapshot {
                core_id: id,
                usage_percent: Some(usage),
                freq_khz: Some(freq_khz),
                min_freq_khz: Some(800_000),
                max_freq_khz: Some(if is_p_core { 5_400_000 } else { 4_600_000 }),
                online: true,
            });
        }
        snap.cpu.cores = cores;
        snap.cpu.avg_freq_mhz = Some(3_433.3);
        snap.cpu.max_freq_mhz = Some(5_400.0);
        snap.cpu.load_avg = Some(LoadAverage {
            one: 2.15,
            five: 1.84,
            fifteen: 1.42,
            runnable_entities: 3,
            total_entities: 1_240,
        });
        snap
    }

    #[test]
    fn cleans_real_world_intel_amd_and_arm_cpu_model_names() {
        assert_eq!(
            clean_cpu_model_name("Intel(R) Core(TM) Ultra 9 275HX").as_deref(),
            Some("Intel Core Ultra 9 275HX")
        );
        assert_eq!(
            clean_cpu_model_name("AMD Ryzen 9 9950X 16-Core Processor").as_deref(),
            Some("AMD Ryzen 9 9950X")
        );
        assert_eq!(
            clean_cpu_model_name("Intel(R) Core(TM) i7-10750H CPU @ 2.60GHz").as_deref(),
            Some("Intel Core i7-10750H")
        );
        assert_eq!(
            clean_cpu_model_name("13th Gen Intel(R) Core(TM) i7-13700H").as_deref(),
            Some("Intel Core i7-13700H")
        );
        assert_eq!(
            clean_cpu_model_name("AMD Ryzen 7 7840U w/ Radeon 780M Graphics").as_deref(),
            Some("AMD Ryzen 7 7840U")
        );
        assert_eq!(
            clean_cpu_model_name("AMD Ryzen 5 5600G with Radeon Graphics").as_deref(),
            Some("AMD Ryzen 5 5600G")
        );
        assert_eq!(
            clean_cpu_model_name("Intel(R) Core(TM) 7 processor 150U").as_deref(),
            Some("Intel Core 7 150U")
        );
        assert_eq!(
            clean_cpu_model_name("Intel® Core™ i9-14900K").as_deref(),
            Some("Intel Core i9-14900K")
        );
        assert_eq!(
            clean_cpu_model_name("AMD Ryzen Threadripper PRO 7985WX 64-Cores").as_deref(),
            Some("AMD Ryzen Threadripper PRO 7985WX")
        );
        assert_eq!(clean_cpu_model_name("   \t  "), None);
    }

    #[test]
    fn truncates_overlong_cpu_model_names_cleanly_for_single_line_card() {
        // 24-char flagship Ultra 9 fits completely alongside `24c` without ellipsis.
        assert_eq!(
            truncate_ellipsis("Intel Core Ultra 9 275HX", MAX_MODEL_CHARS_WITH_CORES),
            "Intel Core Ultra 9 275HX"
        );
        // 33-char Threadripper truncates neatly with no dangling space before ellipsis.
        let truncated = truncate_ellipsis(
            "AMD Ryzen Threadripper PRO 7985WX",
            MAX_MODEL_CHARS_WITH_CORES,
        );
        assert!(truncated.chars().count() <= MAX_MODEL_CHARS_WITH_CORES);
        assert!(truncated.ends_with('…'));
        assert!(!truncated.ends_with(" …"));
    }

    #[test]
    fn parses_proc_cpuinfo_x86_and_arm_without_matching_numeric_processor_id() {
        let x86 = "\
processor\t: 0
vendor_id\t: GenuineIntel
model name\t: Intel(R) Core(TM) Ultra 9 275HX
cpu MHz\t\t: 2400.000
";
        assert_eq!(
            parse_proc_cpuinfo_reader(Cursor::new(x86)).as_deref(),
            Some("Intel(R) Core(TM) Ultra 9 275HX")
        );

        let arm = "\
processor\t: 0
BogoMIPS\t: 108.00
Features\t: fp asimd
Hardware\t: BCM2835
Model\t\t: Raspberry Pi 5 Model B
";
        assert_eq!(
            parse_proc_cpuinfo_reader(Cursor::new(arm)).as_deref(),
            Some("Raspberry Pi 5 Model B")
        );

        let numeric_only = "processor\t: 0\nprocessor\t: 1\n";
        assert_eq!(parse_proc_cpuinfo_reader(Cursor::new(numeric_only)), None);
    }

    #[test]
    fn hybrid_24core_snapshot_extracts_boost_avg_ghz_and_2x12_grid() {
        let snap = make_hybrid_24core_snapshot();
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();
        let history = vec![
            HistoryPoint {
                cpu_percent: None,
                ..Default::default()
            },
            HistoryPoint {
                cpu_percent: Some(22.0),
                ..Default::default()
            },
            HistoryPoint {
                cpu_percent: Some(38.4),
                ..Default::default()
            },
        ];

        let ctx = OverviewContext::new(
            &config,
            &snap,
            &history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_cpu_card_model(&ctx, Some("Intel(R) Core(TM) Ultra 9 275HX"));

        assert_eq!(model.model_display, "Intel Core Ultra 9 275HX");
        assert_eq!(model.core_badge.as_deref(), Some("24c"));
        assert_eq!(model.usage_text, "38%");
        assert_eq!(model.temp_text, "54°C");
        assert_eq!(model.primary_freq_text, "5.4 GHz");
        assert_eq!(model.secondary_meta_text.as_deref(), Some("avg 3.4 GHz"));
        assert!(model.has_live_freq);
        assert_eq!(model.overall_severity, AlertSeverity::Normal);
        assert!(model.colors.card_accent_border.is_none());

        // Sparkline skips initial `None` warm-up sample and retains the 2 live points.
        assert_eq!(model.sparkline_series.len(), 2);
        assert_eq!(model.core_values.len(), 24);
        assert_eq!(compute_core_grid_layout(model.core_values.len()), (2, 12));
        assert!(model.a11y_description.contains("Intel Core Ultra 9 275HX"));
        assert!(model.a11y_description.contains("38%"));
        assert!(model.a11y_description.contains("54°C"));
        assert!(model.a11y_description.contains("5.4 GHz"));
        assert!(model.a11y_description.contains("24 cores"));
    }

    #[test]
    fn derives_boost_and_avg_freq_from_per_core_khz_when_aggregates_missing() {
        let mut snap = make_hybrid_24core_snapshot();
        snap.cpu.avg_freq_mhz = None;
        snap.cpu.max_freq_mhz = None;
        // Take one E-core offline and verify offline cores do not pollute boost/avg math.
        snap.cpu.cores[23].online = false;
        snap.cpu.cores[23].freq_khz = Some(9_900_000);

        let freq = extract_cpu_frequencies(&snap.cpu);
        assert_eq!(freq.peak_mhz, Some(5_400.0));
        let avg = freq
            .avg_mhz
            .expect("avg should derive from 23 online cores");
        assert!(avg > 3_400.0 && avg < 3_500.0, "unexpected avg {avg}");
        assert!(freq.show_distinct_avg);

        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_cpu_card_model(&ctx, Some("Intel(R) Core(TM) Ultra 9 275HX"));
        assert_eq!(model.core_badge.as_deref(), Some("23/24c"));
        // Empty history_60s falls back to seeding 1 live point from snapshot usage.
        assert_eq!(model.sparkline_series.len(), 1);
        assert_eq!(model.core_values.as_slice()[23], 0.0);
    }

    #[test]
    fn honors_fahrenheit_units_and_threshold_colors_for_warn_and_critical() {
        let mut snap = make_hybrid_24core_snapshot();
        snap.cpu.usage_percent = Some(93.0);
        snap.cpu.coretemp.package_celsius = Some(92.0);

        let mut config = PulseConfig::default();
        config.units.temp = TempUnit::Fahrenheit;
        config.alerts.cpu_usage = AlertThreshold::new(70.0, 90.0, false);
        config.alerts.cpu_temp_c = AlertThreshold::new(75.0, 88.0, false);

        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let expected_colors = ctx.module_colors(ModuleId::Cpu, None);
        let model = build_cpu_card_model(&ctx, Some("AMD Ryzen 9 9950X 16-Core Processor"));

        assert_eq!(model.temp_text, "198°F");
        assert_eq!(model.usage_severity, AlertSeverity::Critical);
        assert_eq!(model.temp_severity, AlertSeverity::Critical);
        assert_eq!(model.overall_severity, AlertSeverity::Critical);
        assert_eq!(model.colors.temp_badge, expected_colors.critical);
        assert_eq!(model.colors.usage_text, expected_colors.critical);
        assert_eq!(model.colors.icon, expected_colors.critical);
        assert_eq!(model.sparkline_config.stroke, expected_colors.critical);
        assert_eq!(
            model.colors.card_accent_border,
            Some(expected_colors.critical)
        );
        assert!((model.core_grid_config.warn_ratio - 0.70).abs() < 0.001);
        assert!((model.core_grid_config.critical_ratio - 0.90).abs() < 0.001);
        assert!(model.a11y_description.contains("critical"));

        // Warning-only temp (normal usage) tints temp pill & card border with warn color.
        snap.cpu.usage_percent = Some(25.0);
        snap.cpu.coretemp.package_celsius = Some(78.0);
        let warn_ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let warn_model = build_cpu_card_model(&warn_ctx, Some("AMD Ryzen 9 9950X"));
        assert_eq!(warn_model.usage_severity, AlertSeverity::Normal);
        assert_eq!(warn_model.temp_severity, AlertSeverity::Warn);
        assert_eq!(warn_model.colors.temp_badge, expected_colors.warn);
        assert_eq!(warn_model.colors.usage_text, expected_colors.primary_text);
        assert_eq!(
            warn_model.colors.card_accent_border,
            Some(expected_colors.warn)
        );
        assert!(warn_model.a11y_description.contains("warning"));
    }

    #[test]
    fn honors_custom_threshold_color_override_and_core_temp_fallback() {
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(50.0);
        snap.cpu.coretemp.package_celsius = None;
        snap.cpu.coretemp.core_temps = vec![
            CoreTempReading {
                index: 2,
                label: String::from("Core 0"),
                celsius: 62.0,
                max_celsius: None,
                crit_celsius: None,
            },
            CoreTempReading {
                index: 6,
                label: String::from("Core 1"),
                celsius: 81.0,
                max_celsius: None,
                crit_celsius: None,
            },
        ];

        let custom_normal = Rgba8::rgb(0x22, 0xCC, 0x88);
        let custom_warn = Rgba8::rgb(0xFF, 0xAA, 0x00);
        let custom_crit = Rgba8::rgb(0xFF, 0x33, 0x55);

        let mut config = PulseConfig::default();
        config.theme.contrast_guard_enabled = false;
        config.theme.module_overrides.insert(
            ModuleId::Cpu,
            ModuleColorOverride {
                primary_text: Some(ColorSpec::Threshold {
                    normal: custom_normal,
                    warn: custom_warn,
                    critical: custom_crit,
                    mode: ThresholdMode::Step,
                }),
                ..Default::default()
            },
        );

        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_cpu_card_model(&ctx, Some("AMD Ryzen 9 9950X"));

        // Falls back to hottest core temp (81°C >= 75°C warn threshold) and resolves custom threshold.
        assert_eq!(model.temp_text, "81°C");
        assert_eq!(model.colors.temp_badge, custom_warn);
        assert_eq!(model.colors.usage_text, custom_normal);
    }

    #[test]
    fn empty_and_missing_sensors_fallback_gracefully() {
        let snap = SystemSnapshot::default();
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_light(),
            &caches,
            false,
        );
        let model = build_cpu_card_model(&ctx, None);
        let expected_colors = ctx.module_colors(ModuleId::Cpu, None);

        assert_eq!(model.model_display, "Processor");
        assert!(model.core_badge.is_none());
        assert_eq!(model.usage_text, "--%");
        assert_eq!(model.temp_text, "--°C");
        assert_eq!(model.colors.temp_badge, expected_colors.secondary_text);
        assert_eq!(model.primary_freq_text, "-- GHz");
        assert_eq!(model.secondary_meta_text.as_deref(), Some("sampling…"));
        assert!(!model.has_live_freq);
        assert!(model.sparkline_series.is_empty());
        assert!(model.core_values.is_empty());
        assert!(model.colors.card_accent_border.is_none());

        // Verify the view builds cleanly without panicking on empty telemetry.
        let _element = view(&ctx);
    }

    #[test]
    fn sub_ghz_frequency_and_identical_avg_fallback_to_load_avg() {
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(5.0);
        snap.cpu.avg_freq_mhz = Some(800.0);
        snap.cpu.max_freq_mhz = Some(820.0);
        snap.cpu.load_avg = Some(LoadAverage {
            one: 0.42,
            five: 0.38,
            fifteen: 0.30,
            runnable_entities: 1,
            total_entities: 500,
        });

        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_cpu_card_model(&ctx, Some("Intel(R) N100"));

        assert_eq!(model.primary_freq_text, "820 MHz");
        assert_eq!(model.secondary_meta_text.as_deref(), Some("load 0.42"));
        assert_eq!(fmt_card_freq(Some(999.7)), "1.0 GHz");
        assert_eq!(fmt_card_freq(Some(f32::NAN)), "-- GHz");
    }
}

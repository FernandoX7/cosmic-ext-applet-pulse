// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction, sparse `coretemp` correlation, and formatting helpers
//! for `TabId::Cpu`.

use pulse_config::{AlertSeverity, AlertThreshold, ResolvedModuleColors, TempUnit};
use pulse_telemetry::{CoreSnapshot, CoreTempReading, CpuBreakdown, CpuSnapshot, ProcessCpuUsage};

use crate::fl;
use crate::format::{fmt_cpu_freq_mhz, fmt_load_avg, fmt_percent, fmt_temp};
use crate::views::overview::cpu_card::{
    clean_cpu_model_name, extract_package_temp_celsius, per_core_grid_config,
};
use crate::views::tabs::{TabContext, truncate_ellipsis};
use crate::widgets::charts::{AreaSparklineConfig, PerCoreValues};

use super::helpers::{
    build_cpu_sparkline_series, build_sparkline_caption, clean_meta_token, color_for_severity,
    correlate_core_temps, extract_avg_max_frequencies, finite_non_neg, fmt_detail_freq_mhz,
    fmt_rate_per_sec, format_core_count_badge, parse_core_temp_label_id, resolve_cpu_tab_colors,
    sanitize_inline_text,
};
use super::{
    BreakdownItemModel, CoreCellModel, CoreThermalMode, CoreThermalTileModel, CpuSummaryModel,
    CpuTabColors, CpuTabModel, MetadataRowModel, PerCoreCardModel, SchedulerCardModel,
    TopProcessRowModel, TopProcessesSection,
};

/// Maximum displayed characters for the single-line CPU model subtitle.
const MAX_MODEL_NAME_CHARS: usize = 34;

/// Maximum displayed characters for a Top-5 process `comm` name.
pub(super) const MAX_PROC_NAME_CHARS: usize = 20;

/// Maximum displayed characters for a thermal sensor label in the dedicated thermal sub-grid.
const MAX_THERMAL_LABEL_CHARS: usize = 14;

/// Maximum label character count for using the compact 3-column thermal sub-grid layout.
const SHORT_THERMAL_LABEL_MAX_CHARS: usize = 8;

/// Maximum number of top CPU processes displayed in the Tier-2 processes card.
const TOP_PROCESS_DISPLAY_LIMIT: usize = 5;

/// `I/O Wait` percentage at or above which the readout elevates to warning tint.
const IOWAIT_WARN_PERCENT: f32 = 10.0;

/// Minimum hypervisor `Steal` percentage before displaying an extra `Steal` breakdown column.
const STEAL_DISPLAY_MIN_PERCENT: f32 = 0.1;

/// Hypervisor `Steal` percentage at or above which the readout elevates to warning tint.
const STEAL_WARN_PERCENT: f32 = 5.0;

pub(super) fn build_cpu_tab_model(
    ctx: &TabContext<'_>,
    raw_model_name: Option<&str>,
) -> CpuTabModel {
    let cpu = &ctx.snapshot.cpu;
    let usage = cpu.usage_percent.filter(|v| v.is_finite());
    let temp_c = extract_package_temp_celsius(cpu);
    let (avg_freq_mhz, max_freq_mhz) = extract_avg_max_frequencies(cpu);

    let usage_severity = usage.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.cpu_usage.evaluate_high(v)
    });
    let temp_severity = temp_c.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.cpu_temp_c.evaluate_high(v)
    });
    let overall_severity = usage_severity.max(temp_severity);

    let (usage_colors, colors) = resolve_cpu_tab_colors(
        ctx,
        usage,
        temp_c,
        usage_severity,
        temp_severity,
        overall_severity,
    );

    let summary = build_summary_model(
        ctx,
        raw_model_name,
        usage,
        temp_c,
        avg_freq_mhz,
        max_freq_mhz,
        usage_severity,
        temp_severity,
        overall_severity,
        usage_colors,
        colors,
    );

    let scheduler = build_scheduler_model(cpu, colors);
    let per_core = build_per_core_model(ctx, cpu, temp_c, usage_colors, colors);
    let processes = build_processes_section(ctx, &cpu.top_processes, colors);

    CpuTabModel {
        colors,
        summary,
        scheduler,
        per_core,
        processes,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_summary_model(
    ctx: &TabContext<'_>,
    raw_model_name: Option<&str>,
    usage: Option<f32>,
    temp_c: Option<f32>,
    avg_freq_mhz: Option<f32>,
    max_freq_mhz: Option<f32>,
    usage_severity: AlertSeverity,
    temp_severity: AlertSeverity,
    overall_severity: AlertSeverity,
    usage_colors: ResolvedModuleColors,
    colors: CpuTabColors,
) -> CpuSummaryModel {
    let cpu = &ctx.snapshot.cpu;
    let total_cores = cpu.cores.len();
    let online_cores = cpu.cores.iter().filter(|c| c.online).count();
    let core_badge = format_core_count_badge(online_cores, total_cores);

    let model_full = raw_model_name
        .and_then(clean_cpu_model_name)
        .unwrap_or_else(|| fl!("tab-cpu-default-model"));
    let model_display = truncate_ellipsis(&model_full, MAX_MODEL_NAME_CHARS);

    let usage_text = fmt_percent(usage, 1).to_string();
    let temp_text = fmt_temp(temp_c, ctx.config.units.temp, 0).to_string();
    let avg_freq_text = fmt_detail_freq_mhz(avg_freq_mhz);
    let max_freq_text = fmt_detail_freq_mhz(max_freq_mhz);

    let history_range = ctx.ui_state.cpu_history_range;
    let history_slice = ctx.history_for_range(history_range);
    let sparkline_series = build_cpu_sparkline_series(history_slice, usage);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(usage_colors);
    sparkline_config.stroke = colors.sparkline_stroke;

    let sparkline_caption = build_sparkline_caption(
        history_range,
        !ctx.history_300s.is_empty(),
        sparkline_series.is_empty(),
    );

    let breakdown = build_breakdown_items(cpu.breakdown, colors);

    CpuSummaryModel {
        model_display,
        core_badge,
        usage_text,
        temp_text,
        avg_freq_text,
        max_freq_text,
        has_avg_freq: avg_freq_mhz.is_some(),
        has_max_freq: max_freq_mhz.is_some(),
        usage_severity,
        temp_severity,
        overall_severity,
        history_range,
        sparkline_caption,
        sparkline_series,
        sparkline_config,
        breakdown,
    }
}

fn build_breakdown_items(
    breakdown: Option<CpuBreakdown>,
    colors: CpuTabColors,
) -> Vec<BreakdownItemModel> {
    let Some(b) = breakdown else {
        return vec![
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-user"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-sys"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-iowait"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-irq"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
        ];
    };

    let user = finite_non_neg(b.user_percent);
    let sys = finite_non_neg(b.system_percent);
    let iowait = finite_non_neg(b.iowait_percent);
    let irq = finite_non_neg(b.irq_percent);
    let steal = finite_non_neg(b.steal_percent);

    let mut items = Vec::with_capacity(5);
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-user"),
        value_text: fmt_percent(user, 1).to_string(),
        value_color: if user.is_some() {
            colors.icon
        } else {
            colors.secondary_text
        },
    });
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-sys"),
        value_text: fmt_percent(sys, 1).to_string(),
        value_color: if sys.is_some() {
            colors.accent_text
        } else {
            colors.secondary_text
        },
    });
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-iowait"),
        value_text: fmt_percent(iowait, 1).to_string(),
        value_color: match iowait {
            Some(v) if v >= IOWAIT_WARN_PERCENT => colors.warn,
            Some(_) => colors.primary_text,
            None => colors.secondary_text,
        },
    });
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-irq"),
        value_text: fmt_percent(irq, 1).to_string(),
        value_color: if irq.is_some() {
            colors.primary_text
        } else {
            colors.secondary_text
        },
    });

    if let Some(s) = steal
        && s >= STEAL_DISPLAY_MIN_PERCENT
    {
        items.push(BreakdownItemModel {
            label: fl!("tab-cpu-breakdown-steal"),
            value_text: fmt_percent(Some(s), 1).to_string(),
            value_color: if s >= STEAL_WARN_PERCENT {
                colors.warn
            } else {
                colors.primary_text
            },
        });
    }

    items
}

fn build_scheduler_model(cpu: &CpuSnapshot, colors: CpuTabColors) -> SchedulerCardModel {
    let mut rows = Vec::with_capacity(8);

    let governor = clean_meta_token(cpu.governor.as_deref());
    rows.push(MetadataRowModel {
        label: fl!("tab-cpu-label-governor"),
        value: governor.clone().unwrap_or_else(|| String::from("--")),
        value_color: if governor.is_some() {
            colors.primary_text
        } else {
            colors.secondary_text
        },
    });

    let driver = clean_meta_token(cpu.scaling_driver.as_deref());
    rows.push(MetadataRowModel {
        label: fl!("tab-cpu-label-scaling-driver"),
        value: driver.clone().unwrap_or_else(|| String::from("--")),
        value_color: if driver.is_some() {
            colors.primary_text
        } else {
            colors.secondary_text
        },
    });

    if let Some(epp) = clean_meta_token(cpu.energy_performance_preference.as_deref()) {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-epp"),
            value: epp,
            value_color: colors.primary_text,
        });
    }

    push_load_and_activity_rows(cpu, colors, &mut rows);
    SchedulerCardModel { rows }
}

fn push_load_and_activity_rows(
    cpu: &CpuSnapshot,
    colors: CpuTabColors,
    rows: &mut Vec<MetadataRowModel>,
) {
    if let Some(load) = cpu.load_avg {
        let one = finite_non_neg(load.one);
        let five = finite_non_neg(load.five);
        let fifteen = finite_non_neg(load.fifteen);
        let has_any_load = one.is_some() || five.is_some() || fifteen.is_some();
        let load_text = format!(
            "{} / {} / {}",
            fmt_load_avg(one),
            fmt_load_avg(five),
            fmt_load_avg(fifteen),
        );
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-load-avg"),
            value: load_text,
            value_color: if has_any_load {
                colors.primary_text
            } else {
                colors.secondary_text
            },
        });
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-scheduler-entities"),
            value: fl!(
                "tab-cpu-scheduler-entities-value",
                runnable = load.runnable_entities.to_string(),
                total = load.total_entities.to_string(),
            ),
            value_color: colors.primary_text,
        });
    } else {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-load-avg"),
            value: String::from("-- / -- / --"),
            value_color: colors.secondary_text,
        });
    }

    if cpu.procs_running.is_some() || cpu.procs_blocked.is_some() {
        let run_str = cpu
            .procs_running
            .as_ref()
            .map_or_else(|| String::from("--"), ToString::to_string);
        let blk_str = cpu
            .procs_blocked
            .as_ref()
            .map_or_else(|| String::from("--"), ToString::to_string);
        let value_color = if cpu.procs_blocked.is_some_and(|b| b > 0) {
            colors.warn
        } else {
            colors.primary_text
        };
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-tasks"),
            value: fl!("tab-cpu-tasks-value", running = run_str, blocked = blk_str,),
            value_color,
        });
    }

    if let Some(ctxt) = cpu
        .context_switches_per_sec
        .filter(|v| v.is_finite() && *v >= 0.0)
    {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-context-switches"),
            value: fmt_rate_per_sec(ctxt),
            value_color: colors.primary_text,
        });
    }

    if let Some(intr) = cpu
        .interrupts_per_sec
        .filter(|v| v.is_finite() && *v >= 0.0)
    {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-interrupts"),
            value: fmt_rate_per_sec(intr),
            value_color: colors.primary_text,
        });
    }
}

fn build_per_core_model(
    ctx: &TabContext<'_>,
    cpu: &CpuSnapshot,
    package_temp_c: Option<f32>,
    usage_colors: ResolvedModuleColors,
    colors: CpuTabColors,
) -> PerCoreCardModel {
    let temp_unit = ctx.config.units.temp;
    let usage_alert = &ctx.config.alerts.cpu_usage;
    let temp_alert = &ctx.config.alerts.cpu_temp_c;

    let core_values = PerCoreValues::from_percentages(cpu.cores.iter().map(|c| {
        if c.online {
            c.usage_percent.unwrap_or(0.0)
        } else {
            0.0
        }
    }));
    let core_grid_config = per_core_grid_config(usage_colors, usage_alert);

    let (thermal_mode, inline_temps, subgrid_readings) =
        correlate_core_temps(&cpu.cores, &cpu.coretemp.core_temps);

    let cores: Vec<CoreCellModel> = cpu
        .cores
        .iter()
        .map(|core| {
            build_core_cell_model(
                core,
                thermal_mode,
                inline_temps.get(&core.core_id).copied(),
                temp_unit,
                usage_alert,
                temp_alert,
                colors,
            )
        })
        .collect();

    let thermal_tiles = build_thermal_tiles(&subgrid_readings, temp_unit, temp_alert, colors);
    let thermal_grid_columns = if thermal_tiles
        .iter()
        .all(|t| t.label.chars().count() <= SHORT_THERMAL_LABEL_MAX_CHARS)
    {
        3
    } else {
        2
    };

    let (header_summary, thermal_caption) = build_per_core_summary_and_caption(
        &cpu.cores,
        thermal_mode,
        &subgrid_readings,
        thermal_tiles.len(),
        package_temp_c,
        temp_unit,
    );

    PerCoreCardModel {
        header_summary,
        core_values,
        core_grid_config,
        thermal_mode,
        cores,
        thermal_tiles,
        thermal_grid_columns,
        thermal_caption,
    }
}

fn build_thermal_tiles(
    readings: &[CoreTempReading],
    temp_unit: TempUnit,
    temp_alert: &AlertThreshold,
    colors: CpuTabColors,
) -> Vec<CoreThermalTileModel> {
    readings
        .iter()
        .map(|r| {
            let severity = temp_alert.evaluate_high(r.celsius);
            let temp_color = color_for_severity(severity, colors);
            let clean_label = sanitize_inline_text(r.label.trim());
            let display_label = if clean_label.is_empty() {
                format!("temp{}", r.index)
            } else {
                truncate_ellipsis(&clean_label, MAX_THERMAL_LABEL_CHARS)
            };
            CoreThermalTileModel {
                hwmon_index: r.index,
                parsed_core_id: parse_core_temp_label_id(&r.label),
                label: display_label,
                temp_text: fmt_temp(Some(r.celsius), temp_unit, 0).to_string(),
                severity,
                temp_color,
            }
        })
        .collect()
}

fn build_per_core_summary_and_caption(
    cores: &[CoreSnapshot],
    thermal_mode: CoreThermalMode,
    subgrid_readings: &[CoreTempReading],
    tile_count: usize,
    package_temp_c: Option<f32>,
    temp_unit: TempUnit,
) -> (Option<String>, Option<String>) {
    let thermal_caption = match thermal_mode {
        CoreThermalMode::InlinePerCore => None,
        CoreThermalMode::DedicatedSubGrid => {
            let peak_c = subgrid_readings
                .iter()
                .map(|r| r.celsius)
                .filter(|v| v.is_finite())
                .reduce(f32::max);
            Some(match peak_c {
                Some(peak) => fl!(
                    "tab-cpu-core-temps-peak",
                    peak = fmt_temp(Some(peak), temp_unit, 0).to_string(),
                ),
                None => fl!("tab-cpu-core-temps-title"),
            })
        }
        CoreThermalMode::PackageFallback => Some(match package_temp_c {
            Some(pkg) => fl!(
                "tab-cpu-core-temps-unavailable-pkg",
                temp = fmt_temp(Some(pkg), temp_unit, 0).to_string(),
            ),
            None => fl!("tab-cpu-core-temps-unavailable"),
        }),
    };

    let total_cores = cores.len();
    let online_cores = cores.iter().filter(|c| c.online).count();
    let header_summary =
        format_core_count_badge(online_cores, total_cores).map(|core_part| match thermal_mode {
            CoreThermalMode::InlinePerCore => core_part,
            CoreThermalMode::DedicatedSubGrid => fl!(
                "tab-cpu-per-core-summary-sensors",
                cores = core_part,
                count = tile_count,
            ),
            CoreThermalMode::PackageFallback => match package_temp_c {
                Some(pkg) => fl!(
                    "tab-cpu-per-core-summary-pkg",
                    cores = core_part,
                    temp = fmt_temp(Some(pkg), temp_unit, 0).to_string(),
                ),
                None => core_part,
            },
        });

    (header_summary, thermal_caption)
}

fn build_core_cell_model(
    core: &CoreSnapshot,
    thermal_mode: CoreThermalMode,
    inline_temp_c: Option<f32>,
    temp_unit: TempUnit,
    usage_alert: &AlertThreshold,
    temp_alert: &AlertThreshold,
    colors: CpuTabColors,
) -> CoreCellModel {
    let core_label = format!("C{:02}", core.core_id);
    if !core.online {
        return CoreCellModel {
            core_id: core.core_id,
            core_label,
            online: false,
            usage_text: String::from("--%"),
            usage_color: colors.secondary_text,
            freq_text: String::from("--MHz"),
            freq_color: colors.secondary_text,
            inline_temp_text: match thermal_mode {
                CoreThermalMode::InlinePerCore | CoreThermalMode::PackageFallback => {
                    Some(String::from("--"))
                }
                CoreThermalMode::DedicatedSubGrid => None,
            },
            inline_temp_color: colors.secondary_text,
        };
    }

    let usage = core.usage_percent.filter(|v| v.is_finite());
    let usage_text = fmt_percent(usage, 0).to_string();
    let usage_color = match usage {
        Some(v) => color_for_severity(usage_alert.evaluate_high(v), colors),
        None => colors.secondary_text,
    };

    let freq_mhz = core.freq_mhz().filter(|v| v.is_finite() && *v > 0.0);
    let freq_text = fmt_cpu_freq_mhz(freq_mhz).to_string();
    let freq_color = if freq_mhz.is_some() {
        colors.primary_text
    } else {
        colors.secondary_text
    };

    let (inline_temp_text, inline_temp_color) = match thermal_mode {
        CoreThermalMode::InlinePerCore => match inline_temp_c.filter(|v| v.is_finite()) {
            Some(c) => (
                Some(fmt_temp(Some(c), temp_unit, 0).to_string()),
                color_for_severity(temp_alert.evaluate_high(c), colors),
            ),
            None => (Some(String::from("--")), colors.secondary_text),
        },
        CoreThermalMode::DedicatedSubGrid => (None, colors.secondary_text),
        CoreThermalMode::PackageFallback => (Some(String::from("--")), colors.secondary_text),
    };

    CoreCellModel {
        core_id: core.core_id,
        core_label,
        online: true,
        usage_text,
        usage_color,
        freq_text,
        freq_color,
        inline_temp_text,
        inline_temp_color,
    }
}

fn build_processes_section(
    ctx: &TabContext<'_>,
    top_processes: &[ProcessCpuUsage],
    colors: CpuTabColors,
) -> TopProcessesSection {
    if ctx.in_flatpak {
        return TopProcessesSection::FlatpakRestricted;
    }
    if top_processes.is_empty() {
        return TopProcessesSection::Sampling;
    }

    let usage_alert = &ctx.config.alerts.cpu_usage;
    let rows = top_processes
        .iter()
        .take(TOP_PROCESS_DISPLAY_LIMIT)
        .map(|proc_entry| {
            let cleaned_name = sanitize_inline_text(proc_entry.name.trim());
            let name_display = if cleaned_name.is_empty() {
                fl!("tab-cpu-process-unknown")
            } else {
                truncate_ellipsis(&cleaned_name, MAX_PROC_NAME_CHARS)
            };

            let state_char = if proc_entry.state.is_ascii_graphic() {
                proc_entry.state
            } else {
                '?'
            };
            let meta_text = fl!(
                "tab-cpu-process-meta",
                pid = proc_entry.pid.to_string(),
                threads = proc_entry.threads.to_string(),
                state = state_char.to_string(),
            );

            let pct = finite_non_neg(proc_entry.cpu_percent);
            let cpu_text = fmt_percent(pct, 1).to_string();
            let cpu_color = match pct {
                Some(v) if v >= usage_alert.critical => colors.critical,
                Some(v) if v >= usage_alert.warn => colors.warn,
                Some(v) if v > 0.0 => colors.primary_text,
                _ => colors.secondary_text,
            };

            TopProcessRowModel {
                pid: proc_entry.pid,
                name_display,
                meta_text,
                cpu_text,
                cpu_color,
            }
        })
        .collect();

    TopProcessesSection::Processes(rows)
}

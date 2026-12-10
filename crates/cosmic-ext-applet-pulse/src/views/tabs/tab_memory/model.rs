// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction for the Memory detail tab.

use pulse_config::{AlertSeverity, ResolvedModuleColors, Rgba8, SizeStandard};
use pulse_telemetry::{HistoryPoint, MemorySnapshot, ProcessMemoryUsage};

use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent};
use crate::views::tabs::{HistoryRange, TabContext, truncate_ellipsis};
use crate::widgets::charts::{AreaSparklineConfig, SparklineSeries, ThinProgressBarConfig};

use super::helpers::{
    compute_memory_breakdown, fmt_bytes_spaced, fmt_used_of_total_spaced, resolve_memory_palette,
};
use super::swap::{build_swap_section_model, build_zram_models};

/// Maximum displayed top RAM processes in the Tier-2 process table.
pub(super) const MAX_TOP_PROCESSES: usize = 5;

/// Maximum characters for a truncated process `comm` name before appending `'…'`.
pub(super) const MAX_PROCESS_NAME_CHARS: usize = 26;

/// Non-overlapping partition of physical RAM into `Used`, `Cache`, and `Free` slices
/// satisfying `used_kib + cache_kib + free_kib == total_kib`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct MemoryBreakdown {
    pub(super) total_kib: u64,
    pub(super) used_kib: u64,
    pub(super) cache_kib: u64,
    pub(super) free_kib: u64,
    pub(super) used_frac: f32,
    pub(super) cache_frac: f32,
    #[allow(dead_code)]
    pub(super) free_frac: f32,
    pub(super) usage_percent: Option<f32>,
}

/// Resolved WCAG 2.1 threshold-reactive palette for the Memory detail tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct MemoryTabPalette {
    pub(super) icon: Rgba8,
    pub(super) used_arc: Rgba8,
    pub(super) cache_arc: Rgba8,
    pub(super) free_track: Rgba8,
    pub(super) primary_text: Rgba8,
    pub(super) secondary_text: Rgba8,
    pub(super) hero_value_text: Rgba8,
    pub(super) sparkline_stroke: Rgba8,
    pub(super) ok_badge: Rgba8,
    pub(super) warn: Rgba8,
    pub(super) critical: Rgba8,
    pub(super) card_accent_border: Option<Rgba8>,
}

/// Single legend item rendered beside the Hero RAM segmented donut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DonutLegendItem {
    pub(super) label: String,
    pub(super) value: String,
    pub(super) dot_color: Rgba8,
    pub(super) is_track: bool,
    pub(super) value_color: Rgba8,
}

/// Structured `/proc/meminfo` breakdown metrics formatted in the user's `SizeStandard`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RamBreakdownRows {
    pub(super) active: String,
    pub(super) inactive: String,
    pub(super) cached: String,
    pub(super) buffers: String,
    pub(super) available: String,
    pub(super) usable_total: String,
    pub(super) slab: String,
    pub(super) shared: Option<String>,
    pub(super) dirty: Option<String>,
    pub(super) zswap: Option<String>,
}

/// Pure view model for Card 1: Hero RAM overview, detailed breakdown, and history sparkline.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct RamHeroModel {
    #[allow(dead_code)]
    pub(super) has_mem: bool,
    pub(super) breakdown: MemoryBreakdown,
    #[allow(dead_code)]
    pub(super) severity: AlertSeverity,
    pub(super) status_badge_label: Option<String>,
    pub(super) status_badge_color: Rgba8,
    pub(super) used_of_total_text: String,
    pub(super) usage_pct_text: String,
    pub(super) donut_center_primary: String,
    pub(super) donut_center_secondary: Option<String>,
    pub(super) donut_legend: [DonutLegendItem; 3],
    pub(super) rows: RamBreakdownRows,
    pub(super) history_range: HistoryRange,
    pub(super) history_series: SparklineSeries,
    pub(super) history_sparkline_config: AreaSparklineConfig,
    #[allow(dead_code)]
    pub(super) history_input_len: usize,
    pub(super) history_peak_text: Option<String>,
}

/// Pure view model for a single configured ZRAM compressed RAM block device.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ZramDeviceModel {
    pub(super) name: String,
    pub(super) algorithm: Option<String>,
    pub(super) disksize_bytes: u64,
    pub(super) disksize_text: String,
    pub(super) uncompressed_bytes: u64,
    pub(super) uncompressed_text: String,
    #[allow(dead_code)]
    pub(super) compressed_bytes: u64,
    pub(super) compressed_text: String,
    #[allow(dead_code)]
    pub(super) allocator_ram_bytes: u64,
    pub(super) allocator_ram_text: String,
    pub(super) savings_bytes: u64,
    pub(super) savings_text: String,
    pub(super) compression_ratio: Option<f32>,
    pub(super) ratio_text: String,
    pub(super) is_idle: bool,
    #[allow(dead_code)]
    pub(super) priority: Option<i32>,
    pub(super) priority_text: Option<String>,
}

/// Pure view model for a single non-ZRAM disk swap device (e.g. `/swapfile` or swap partition).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct DiskSwapDeviceModel {
    #[allow(dead_code)]
    pub(super) path: String,
    pub(super) path_display: String,
    pub(super) kind_label: String,
    pub(super) used_kib: u64,
    pub(super) total_kib: u64,
    pub(super) used_of_total_text: String,
    #[allow(dead_code)]
    pub(super) usage_percent: f32,
    pub(super) usage_pct_text: String,
    #[allow(dead_code)]
    pub(super) priority: Option<i32>,
    pub(super) priority_text: Option<String>,
    #[allow(dead_code)]
    pub(super) severity: AlertSeverity,
    pub(super) accent_color: Rgba8,
}

/// High-level swap layout across ZRAM and disk swap devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SwapLayout {
    NoSwap,
    ZramOnly,
    DiskOnly,
    Hybrid,
}

/// Pure view model for Card 3: Aggregate swap bar and non-ZRAM disk swap devices.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct SwapSectionModel {
    pub(super) card_title: String,
    pub(super) layout: SwapLayout,
    #[allow(dead_code)]
    pub(super) combined_used_kib: u64,
    #[allow(dead_code)]
    pub(super) combined_total_kib: u64,
    #[allow(dead_code)]
    pub(super) combined_usage_percent: f32,
    pub(super) header_badge_label: String,
    pub(super) header_badge_color: Rgba8,
    pub(super) aggregate_readout: Option<String>,
    pub(super) aggregate_bar: Option<ThinProgressBarConfig>,
    pub(super) aggregate_bar_stacked: bool,
    pub(super) disk_devices: Vec<DiskSwapDeviceModel>,
    pub(super) empty_note: Option<String>,
}

/// Pure view model for a single Tier-2 top RAM process row.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ProcessRowModel {
    #[allow(dead_code)]
    pub(super) pid: u32,
    #[allow(dead_code)]
    pub(super) name_full: String,
    pub(super) name_display: String,
    pub(super) rss_text: String,
    #[allow(dead_code)]
    pub(super) pss_text: Option<String>,
    pub(super) meta_line: String,
    #[allow(dead_code)]
    pub(super) memory_percent: f32,
    pub(super) memory_pct_text: String,
}

/// Pure view model for Card 4: Tier-2 top-5 RAM processes or Flatpak sandbox isolation banner.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum ProcessSectionModel {
    FlatpakSandbox,
    Native(Vec<ProcessRowModel>),
}

/// Complete, pure unit-testable view model for [`pulse_config::TabId::Memory`].
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MemoryTabModel {
    pub(super) palette: MemoryTabPalette,
    pub(super) hero: RamHeroModel,
    pub(super) zram_devices: Vec<ZramDeviceModel>,
    pub(super) swap: SwapSectionModel,
    pub(super) processes: ProcessSectionModel,
}

pub(super) fn build_memory_tab_model(ctx: &TabContext<'_>) -> MemoryTabModel {
    let mem = &ctx.snapshot.memory;
    let size_std = ctx.config.units.size_standard;

    let breakdown = compute_memory_breakdown(mem);
    let (resolved_colors, severity, palette) = resolve_memory_palette(ctx, &breakdown);
    let hero = build_ram_hero_model(ctx, mem, breakdown, severity, resolved_colors, &palette);
    let zram_devices = build_zram_models(mem, size_std);
    let swap = build_swap_section_model(mem, &zram_devices, &palette, ctx.config);
    let processes = build_process_section_model(ctx.in_flatpak, &mem.top_processes, size_std);

    MemoryTabModel {
        palette,
        hero,
        zram_devices,
        swap,
        processes,
    }
}

fn build_ram_hero_model(
    ctx: &TabContext<'_>,
    mem: &MemorySnapshot,
    breakdown: MemoryBreakdown,
    severity: AlertSeverity,
    resolved_colors: ResolvedModuleColors,
    palette: &MemoryTabPalette,
) -> RamHeroModel {
    let size_std = ctx.config.units.size_standard;
    let has_mem = breakdown.total_kib > 0;

    let (status_badge_label, status_badge_color) = match severity {
        AlertSeverity::Normal => (None, palette.ok_badge),
        AlertSeverity::Warn => (Some(fl!("tab-memory-status-high")), palette.warn),
        AlertSeverity::Critical => (Some(fl!("tab-memory-status-critical")), palette.critical),
    };

    let used_of_total_text = if has_mem {
        fmt_used_of_total_spaced(
            breakdown.used_kib.saturating_mul(1024),
            breakdown.total_kib.saturating_mul(1024),
            size_std,
            1,
        )
    } else {
        String::from("-- / --")
    };

    let usage_pct_text = fmt_percent(breakdown.usage_percent, 1).to_string();
    let donut_center_primary = fmt_percent(breakdown.usage_percent, 0).to_string();
    let donut_center_secondary = has_mem.then(|| {
        fmt_bytes_compact(breakdown.used_kib.saturating_mul(1024), size_std, 1).to_string()
    });

    let fmt_opt_kib = |kib: u64| -> String {
        if has_mem {
            fmt_bytes_spaced(kib.saturating_mul(1024), size_std, 1)
        } else {
            String::from("--")
        }
    };

    let donut_legend = [
        DonutLegendItem {
            label: fl!("tab-memory-legend-used"),
            value: fmt_opt_kib(breakdown.used_kib),
            dot_color: palette.used_arc,
            is_track: false,
            value_color: palette.primary_text,
        },
        DonutLegendItem {
            label: fl!("tab-memory-legend-cache"),
            value: fmt_opt_kib(breakdown.cache_kib),
            dot_color: palette.cache_arc,
            is_track: false,
            value_color: palette.secondary_text,
        },
        DonutLegendItem {
            label: fl!("tab-memory-legend-free"),
            value: fmt_opt_kib(breakdown.free_kib),
            dot_color: palette.free_track,
            is_track: true,
            value_color: palette.secondary_text,
        },
    ];

    let rows = build_ram_breakdown_rows(mem, has_mem, size_std);

    let history_range = ctx.ui_state.memory_history_range;
    let history_slice = ctx.history_for_range(history_range);
    let (history_series, history_peak_text) =
        build_memory_history_series(history_slice, breakdown.usage_percent);

    let mut history_sparkline_config = AreaSparklineConfig::from_module_colors(resolved_colors);
    history_sparkline_config.stroke = palette.sparkline_stroke;

    RamHeroModel {
        has_mem,
        breakdown,
        severity,
        status_badge_label,
        status_badge_color,
        used_of_total_text,
        usage_pct_text,
        donut_center_primary,
        donut_center_secondary,
        donut_legend,
        rows,
        history_range,
        history_series,
        history_sparkline_config,
        history_input_len: history_slice.len(),
        history_peak_text,
    }
}

fn build_ram_breakdown_rows(
    mem: &MemorySnapshot,
    has_mem: bool,
    size_std: SizeStandard,
) -> RamBreakdownRows {
    if !has_mem {
        return RamBreakdownRows {
            active: String::from("--"),
            inactive: String::from("--"),
            cached: String::from("--"),
            buffers: String::from("--"),
            available: String::from("--"),
            usable_total: String::from("--"),
            slab: String::from("--"),
            shared: None,
            dirty: None,
            zswap: None,
        };
    }

    let fmt_kib = |kib: u64| fmt_bytes_spaced(kib.saturating_mul(1024), size_std, 1);

    let slab = match (mem.slab_kib, mem.slab_reclaimable_kib) {
        (slab_kib, recl_kib) if slab_kib > 0 && recl_kib > 0 => fl!(
            "tab-memory-slab-with-recl",
            total = fmt_kib(slab_kib),
            recl = fmt_kib(recl_kib),
        ),
        (slab_kib, 0) => fmt_kib(slab_kib),
        (0, recl_kib) => fl!("tab-memory-slab-recl-only", recl = fmt_kib(recl_kib)),
        _ => fmt_kib(0),
    };

    let shared = (mem.shmem_kib > 0).then(|| fmt_kib(mem.shmem_kib));
    let dirty = (mem.dirty_kib > 0).then(|| {
        if mem.writeback_kib > 0 {
            fl!(
                "tab-memory-dirty-with-wb",
                dirty = fmt_kib(mem.dirty_kib),
                wb = fmt_kib(mem.writeback_kib),
            )
        } else {
            fmt_kib(mem.dirty_kib)
        }
    });

    let zswap = (mem.zswap_kib > 0 || mem.zswapped_kib > 0).then(|| {
        if mem.zswap_kib > 0 && mem.zswapped_kib > 0 {
            format!("{} / {}", fmt_kib(mem.zswap_kib), fmt_kib(mem.zswapped_kib))
        } else if mem.zswapped_kib > 0 {
            fmt_kib(mem.zswapped_kib)
        } else {
            fmt_kib(mem.zswap_kib)
        }
    });

    RamBreakdownRows {
        active: fmt_kib(mem.active_kib),
        inactive: fmt_kib(mem.inactive_kib),
        cached: fmt_kib(mem.cached_kib),
        buffers: fmt_kib(mem.buffers_kib),
        available: fmt_kib(mem.available_kib),
        usable_total: fmt_kib(mem.total_kib),
        slab,
        shared,
        dirty,
        zswap,
    }
}

fn build_memory_history_series(
    history: &[HistoryPoint],
    current_usage: Option<f32>,
) -> (SparklineSeries, Option<String>) {
    let mut peak: Option<f32> = None;
    let mut has_valid_point = false;

    for pt in history {
        if let Some(pct) = pt.memory_percent.filter(|v| v.is_finite()) {
            let clamped = pct.clamp(0.0, 100.0);
            has_valid_point = true;
            peak = Some(peak.map_or(clamped, |cur| cur.max(clamped)));
        }
    }

    if has_valid_point {
        let series = SparklineSeries::from_slice_mapped_downsampled(history, 100.0, |pt| {
            pt.memory_percent
                .filter(|v| v.is_finite())
                .map_or(0.0, |v| v.clamp(0.0, 100.0))
        });
        let peak_text = peak.map(|p| {
            fl!(
                "tab-memory-history-peak",
                percent = fmt_percent(Some(p), 1).to_string(),
            )
        });
        (series, peak_text)
    } else if let Some(cur) = current_usage.filter(|v| v.is_finite()) {
        let clamped = cur.clamp(0.0, 100.0);
        let single = [clamped];
        let series = SparklineSeries::from_iter_downsampled(&single, 100.0);
        let peak_text = Some(fl!(
            "tab-memory-history-peak",
            percent = fmt_percent(Some(clamped), 1).to_string(),
        ));
        (series, peak_text)
    } else {
        (SparklineSeries::empty(), None)
    }
}

pub(super) fn build_process_section_model(
    in_flatpak: bool,
    procs: &[ProcessMemoryUsage],
    size_std: SizeStandard,
) -> ProcessSectionModel {
    if in_flatpak {
        return ProcessSectionModel::FlatpakSandbox;
    }

    let rows = procs
        .iter()
        .take(MAX_TOP_PROCESSES)
        .map(|p| {
            let trimmed = p.name.trim();
            let name_full = if trimmed.is_empty() {
                fl!("tab-memory-process-unknown")
            } else {
                trimmed.to_owned()
            };
            let name_display = truncate_ellipsis(&name_full, MAX_PROCESS_NAME_CHARS);
            let rss_text = fmt_bytes_spaced(p.rss_kib.saturating_mul(1024), size_std, 1);
            let pss_text = p
                .pss_kib
                .map(|pss| fmt_bytes_spaced(pss.saturating_mul(1024), size_std, 1));
            let meta_line = match pss_text.as_deref() {
                Some(pss) => fl!(
                    "tab-memory-process-meta-pss",
                    pid = p.pid.to_string(),
                    pss = pss,
                ),
                None => fl!("tab-memory-process-meta-pid", pid = p.pid.to_string()),
            };
            let pct = if p.memory_percent.is_finite() {
                p.memory_percent.clamp(0.0, 100.0)
            } else {
                0.0
            };
            ProcessRowModel {
                pid: p.pid,
                name_full,
                name_display,
                rss_text,
                pss_text,
                meta_line,
                memory_percent: pct,
                memory_pct_text: fmt_percent(Some(pct), 1).to_string(),
            }
        })
        .collect();

    ProcessSectionModel::Native(rows)
}

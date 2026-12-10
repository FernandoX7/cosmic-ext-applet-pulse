// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction, RAM partition math, ZRAM/swap topology classification,
//! and shared memory color helpers for the Overview Memory card and Memory detail tab.

use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, PaletteDefinition, PresetSwatch, PulseConfig,
    Rgba8, SizeStandard, WCAG_AA, auto_adjust_contrast,
};
use pulse_telemetry::{MemorySnapshot, SwapDeviceKind};

use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent, fmt_used_of_total};
use crate::views::overview::OverviewContext;
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
};

/// Minimum RGB L1 channel distance ensuring the `Cache` arc stays visually distinct from `Active`.
const MIN_CACHE_ACTIVE_RGB_DISTANCE: u16 = 72;

/// Tolerance in KiB when matching `/proc/meminfo` `SwapTotal` against `/sys/block/zram*/disksize`
/// (Linux reserves a 4 KiB swap header page per device).
const ZRAM_SWAP_HEADER_SLACK_KIB: u64 = 64;

/// Non-overlapping partition of physical RAM into `Active`, `Cache`, and `Free` slices.
///
/// Always satisfies `active_kib + cache_kib + free_kib == total_kib` and
/// `active_frac + cache_frac <= 1.0`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct MemoryBreakdown {
    pub(crate) total_kib: u64,
    pub(crate) active_kib: u64,
    pub(crate) cache_kib: u64,
    pub(crate) free_kib: u64,
    pub(crate) active_frac: f32,
    pub(crate) cache_frac: f32,
    pub(crate) free_frac: f32,
    pub(crate) usage_percent: Option<f32>,
}

/// Aggregated live telemetry across all configured ZRAM devices.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct ZramSummary {
    pub(super) present: bool,
    #[allow(dead_code)]
    pub(super) device_count: usize,
    pub(super) disksize_bytes: u64,
    pub(super) orig_bytes: u64,
    pub(super) compr_bytes: u64,
    #[allow(dead_code)]
    pub(super) mem_used_bytes: u64,
    pub(super) compression_ratio: Option<f32>,
}

/// Concise classification of non-ZRAM disk swap devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DiskSwapLabel {
    Swapfile,
    Partition,
    DiskSwap,
}

impl DiskSwapLabel {
    pub(super) fn title(self) -> String {
        match self {
            Self::Swapfile => fl!("overview-memory-swapfile"),
            Self::Partition => fl!("overview-memory-swap-partition"),
            Self::DiskSwap => fl!("overview-memory-disk-swap"),
        }
    }
}

/// High-level swap topology cleanly distinguishing disk swapfiles/partitions from ZRAM.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum SwapTopology {
    NoSwap,
    ZramOnly,
    DiskSwap {
        label: DiskSwapLabel,
        used_kib: u64,
        total_kib: u64,
        usage_percent: f32,
        #[allow(dead_code)]
        device_count: usize,
    },
}

/// Combined ZRAM + disk swap model driving both footer rows and the cached thin swap bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SwapSummary {
    pub(super) zram: ZramSummary,
    pub(super) topology: SwapTopology,
    pub(super) combined_total_kib: u64,
    pub(super) bar_primary_ratio: f32,
    pub(super) bar_secondary_ratio: Option<f32>,
}

/// Resolved WCAG-guarded color palette for the Overview Memory card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct MemoryCardPalette {
    pub(super) icon: Rgba8,
    pub(super) active_arc: Rgba8,
    pub(super) cache_arc: Rgba8,
    pub(super) free_track: Rgba8,
    pub(super) primary_text: Rgba8,
    pub(super) secondary_text: Rgba8,
    pub(super) hero_value_text: Rgba8,
    pub(super) ok_badge: Rgba8,
    pub(super) warn: Rgba8,
    pub(super) critical: Rgba8,
    pub(super) card_accent_border: Option<Rgba8>,
}

/// Formatted view model for the ZRAM status row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ZramRowModel {
    pub(super) detail_text: Option<String>,
    pub(super) detail_color: Rgba8,
    pub(super) badge_label: String,
    pub(super) badge_color: Rgba8,
}

/// Formatted view model for the disk swap / swap topology row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DiskSwapRowModel {
    pub(super) row_label: String,
    pub(super) detail_text: Option<String>,
    pub(super) detail_color: Rgba8,
    pub(super) badge_label: String,
    pub(super) badge_color: Rgba8,
    pub(super) bar_fill: Rgba8,
}

/// Computes mutually exclusive `Active` / `Cache` / `Free` slices from a [`MemorySnapshot`].
///
/// Linux `/proc/meminfo`'s `Cached` includes `Shmem` (tmpfs/shared memory), which is
/// non-reclaimable and already counted inside `used_kib = MemTotal - MemAvailable`.
/// Subtracting `shmem_kib` and capping reclaimable cache against `remaining_kib - free_kib`
/// avoids double-counting while guaranteeing `active + cache + free == total` and
/// `active_frac + cache_frac <= 1.0`.
pub(crate) fn compute_memory_breakdown(mem: &MemorySnapshot) -> MemoryBreakdown {
    if mem.total_kib == 0 {
        return MemoryBreakdown::default();
    }

    let total_kib = mem.total_kib;
    let active_kib = mem.used_kib.min(total_kib);
    let remaining_kib = total_kib.saturating_sub(active_kib);

    let raw_cache_kib = mem
        .cached_kib
        .saturating_sub(mem.shmem_kib)
        .saturating_add(mem.buffers_kib)
        .saturating_add(mem.slab_reclaimable_kib);
    let reserved_free_kib = mem.free_kib.min(remaining_kib);
    let cache_ceiling_kib = remaining_kib.saturating_sub(reserved_free_kib);
    let cache_kib = raw_cache_kib.min(cache_ceiling_kib);
    let free_kib = remaining_kib.saturating_sub(cache_kib);

    #[allow(clippy::cast_precision_loss)]
    let total_f64 = total_kib as f64;
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let active_frac = (active_kib as f64 / total_f64).clamp(0.0, 1.0) as f32;
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let raw_cache_frac = (cache_kib as f64 / total_f64).clamp(0.0, 1.0) as f32;
    let mut cache_frac = raw_cache_frac.min((1.0_f32 - active_frac).max(0.0));
    if active_frac + cache_frac > 1.0 {
        cache_frac = (1.0_f32 - active_frac).max(0.0);
    }
    let free_frac = (1.0_f32 - active_frac - cache_frac).clamp(0.0, 1.0);

    let usage_percent = if mem.usage_percent.is_finite() {
        Some(mem.usage_percent.clamp(0.0, 100.0))
    } else {
        Some((active_frac * 100.0).clamp(0.0, 100.0))
    };

    MemoryBreakdown {
        total_kib,
        active_kib,
        cache_kib,
        free_kib,
        active_frac,
        cache_frac,
        free_frac,
        usage_percent,
    }
}

/// Aggregates ZRAM capacity, stored data, and byte-weighted compression ratio across all
/// configured ZRAM devices (with `/proc/swaps` fallback when sysfs `mm_stat` is unavailable).
pub(super) fn aggregate_zram(mem: &MemorySnapshot) -> ZramSummary {
    let mut swap_zram_count = 0_usize;
    let mut swap_zram_size_bytes = 0_u64;
    let mut swap_zram_used_bytes = 0_u64;
    for dev in &mem.swap_devices {
        if dev.kind == SwapDeviceKind::Zram && (dev.size_kib > 0 || dev.used_kib > 0) {
            swap_zram_count += 1;
            swap_zram_size_bytes =
                swap_zram_size_bytes.saturating_add(dev.size_kib.saturating_mul(1024));
            swap_zram_used_bytes =
                swap_zram_used_bytes.saturating_add(dev.used_kib.saturating_mul(1024));
        }
    }

    let mut device_count = 0_usize;
    let mut disksize_bytes = 0_u64;
    let mut orig_bytes = 0_u64;
    let mut compr_bytes = 0_u64;
    let mut mem_used_bytes = 0_u64;

    for dev in &mem.zram_devices {
        let active = dev.disksize_bytes > 0
            || dev.orig_data_size_bytes > 0
            || dev.compr_data_size_bytes > 0
            || dev.mem_used_total_bytes > 0;
        if !active {
            continue;
        }
        device_count += 1;
        disksize_bytes = disksize_bytes.saturating_add(dev.disksize_bytes);
        orig_bytes = orig_bytes.saturating_add(dev.orig_data_size_bytes);
        compr_bytes = compr_bytes.saturating_add(dev.compr_data_size_bytes);
        mem_used_bytes = mem_used_bytes.saturating_add(dev.mem_used_total_bytes);
    }

    if device_count > 0 {
        let effective_disksize = disksize_bytes.max(swap_zram_size_bytes);
        let effective_orig = if orig_bytes > 0 {
            orig_bytes
        } else {
            swap_zram_used_bytes
        };
        let compression_ratio = if orig_bytes > 0 && compr_bytes > 0 {
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            let ratio = (orig_bytes as f64 / compr_bytes as f64) as f32;
            ratio.is_finite().then_some(ratio)
        } else {
            None
        };
        ZramSummary {
            present: true,
            device_count,
            disksize_bytes: effective_disksize,
            orig_bytes: effective_orig,
            compr_bytes,
            mem_used_bytes,
            compression_ratio,
        }
    } else if swap_zram_count > 0 {
        ZramSummary {
            present: true,
            device_count: swap_zram_count,
            disksize_bytes: swap_zram_size_bytes,
            orig_bytes: swap_zram_used_bytes,
            compr_bytes: 0,
            mem_used_bytes: 0,
            compression_ratio: None,
        }
    } else {
        ZramSummary::default()
    }
}

/// Formats an aggregate ZRAM compression ratio cleanly (`"3.1×"`, `"12×"`, `"99+×"`, `"--×"`).
pub(crate) fn format_zram_ratio(ratio: Option<f32>) -> String {
    match ratio.filter(|v| v.is_finite() && *v > 0.0) {
        Some(r) if r >= 99.5 => String::from("99+×"),
        Some(r) if r >= 9.95 => format!("{r:.0}×"),
        Some(r) => format!("{r:.1}×"),
        None => String::from("--×"),
    }
}

/// Classifies ZRAM vs disk swapfile / partition topology and computes stacked swap bar ratios.
pub(super) fn summarize_swap(mem: &MemorySnapshot) -> SwapSummary {
    let zram = aggregate_zram(mem);
    let (topology, swap_zram_total_kib, swap_zram_used_kib) = classify_swap_topology(mem, &zram);
    let (combined_total_kib, bar_primary_ratio, bar_secondary_ratio) = compute_swap_bar_ratios(
        mem,
        &zram,
        topology,
        swap_zram_total_kib,
        swap_zram_used_kib,
    );

    SwapSummary {
        zram,
        topology,
        combined_total_kib,
        bar_primary_ratio,
        bar_secondary_ratio,
    }
}

fn classify_swap_topology(mem: &MemorySnapshot, zram: &ZramSummary) -> (SwapTopology, u64, u64) {
    let mut swap_zram_total_kib = 0_u64;
    let mut swap_zram_used_kib = 0_u64;
    let mut disk_total_kib = 0_u64;
    let mut disk_used_kib = 0_u64;
    let mut disk_count = 0_usize;
    let mut has_file = false;
    let mut has_partition = false;
    let mut has_other = false;

    for dev in &mem.swap_devices {
        if dev.kind == SwapDeviceKind::Zram {
            swap_zram_total_kib = swap_zram_total_kib.saturating_add(dev.size_kib);
            swap_zram_used_kib = swap_zram_used_kib.saturating_add(dev.used_kib);
        } else if dev.size_kib > 0 || dev.used_kib > 0 {
            disk_total_kib = disk_total_kib.saturating_add(dev.size_kib);
            disk_used_kib = disk_used_kib.saturating_add(dev.used_kib);
            disk_count += 1;
            match dev.kind {
                SwapDeviceKind::File => has_file = true,
                SwapDeviceKind::Partition => has_partition = true,
                SwapDeviceKind::Other | SwapDeviceKind::Zram => has_other = true,
            }
        }
    }

    let topology = if mem.swap_devices.is_empty() {
        classify_swap_topology_meminfo_fallback(mem, zram)
    } else if disk_count > 0 && disk_total_kib > 0 {
        let clamped_used = disk_used_kib.min(disk_total_kib);
        let label = match (has_file, has_partition, has_other) {
            (true, false, false) => DiskSwapLabel::Swapfile,
            (false, true, false) => DiskSwapLabel::Partition,
            _ => DiskSwapLabel::DiskSwap,
        };
        SwapTopology::DiskSwap {
            label,
            used_kib: clamped_used,
            total_kib: disk_total_kib,
            usage_percent: percent_ratio_u64(clamped_used, disk_total_kib),
            device_count: disk_count,
        }
    } else if zram.present {
        SwapTopology::ZramOnly
    } else {
        SwapTopology::NoSwap
    };

    (topology, swap_zram_total_kib, swap_zram_used_kib)
}

fn classify_swap_topology_meminfo_fallback(
    mem: &MemorySnapshot,
    zram: &ZramSummary,
) -> SwapTopology {
    if mem.swap_total_kib == 0 {
        return if zram.present {
            SwapTopology::ZramOnly
        } else {
            SwapTopology::NoSwap
        };
    }

    if zram.present {
        let zram_cap_kib = zram.disksize_bytes / 1024;
        if zram_cap_kib > 0
            && mem.swap_total_kib > zram_cap_kib.saturating_add(ZRAM_SWAP_HEADER_SLACK_KIB)
        {
            let extra_total = mem.swap_total_kib.saturating_sub(zram_cap_kib);
            let zram_used_kib = zram.orig_bytes / 1024;
            let extra_used = mem
                .swap_used_kib
                .saturating_sub(zram_used_kib)
                .min(extra_total);
            return SwapTopology::DiskSwap {
                label: DiskSwapLabel::DiskSwap,
                used_kib: extra_used,
                total_kib: extra_total,
                usage_percent: percent_ratio_u64(extra_used, extra_total),
                device_count: 1,
            };
        }
        return SwapTopology::ZramOnly;
    }

    let clamped_used = mem.swap_used_kib.min(mem.swap_total_kib);
    let usage_percent = if mem.swap_usage_percent.is_finite() {
        mem.swap_usage_percent.clamp(0.0, 100.0)
    } else {
        percent_ratio_u64(clamped_used, mem.swap_total_kib)
    };
    SwapTopology::DiskSwap {
        label: DiskSwapLabel::DiskSwap,
        used_kib: clamped_used,
        total_kib: mem.swap_total_kib,
        usage_percent,
        device_count: 1,
    }
}

fn compute_swap_bar_ratios(
    mem: &MemorySnapshot,
    zram: &ZramSummary,
    topology: SwapTopology,
    swap_zram_total_kib: u64,
    swap_zram_used_kib: u64,
) -> (u64, f32, Option<f32>) {
    let zram_cap_kib = if swap_zram_total_kib > 0 {
        swap_zram_total_kib
    } else if zram.disksize_bytes > 0 {
        zram.disksize_bytes / 1024
    } else if matches!(topology, SwapTopology::ZramOnly) {
        mem.swap_total_kib
    } else {
        0
    };
    let zram_used_kib = if zram.orig_bytes > 0 {
        zram.orig_bytes / 1024
    } else {
        swap_zram_used_kib
    };

    match (zram.present, topology) {
        (
            true,
            SwapTopology::DiskSwap {
                used_kib: d_used,
                total_kib: d_total,
                ..
            },
        ) => {
            let total = zram_cap_kib.saturating_add(d_total).max(mem.swap_total_kib);
            if total > 0 {
                let primary = unit_ratio_u64(zram_used_kib, total);
                let secondary = unit_ratio_u64(d_used, total).min((1.0_f32 - primary).max(0.0));
                (total, primary, Some(secondary))
            } else {
                (0, 0.0, None)
            }
        }
        (true, SwapTopology::ZramOnly) => {
            let total = zram_cap_kib.max(mem.swap_total_kib);
            (total, unit_ratio_u64(zram_used_kib, total), None)
        }
        (
            false,
            SwapTopology::DiskSwap {
                used_kib: d_used,
                total_kib: d_total,
                ..
            },
        ) => (d_total, unit_ratio_u64(d_used, d_total), None),
        (_, SwapTopology::NoSwap) | (false, SwapTopology::ZramOnly) => (0, 0.0, None),
    }
}

/// Computes a clamped `[0.0, 1.0]` ratio from `u64` numerator and denominator.
pub(crate) fn unit_ratio_u64(num: u64, denom: u64) -> f32 {
    if denom == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    {
        (num as f64 / denom as f64).clamp(0.0, 1.0) as f32
    }
}

/// Computes a clamped `[0.0, 100.0]` percentage from `u64` numerator and denominator.
pub(crate) fn percent_ratio_u64(num: u64, denom: u64) -> f32 {
    if denom == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    {
        ((num as f64 / denom as f64) * 100.0).clamp(0.0, 100.0) as f32
    }
}

/// Resolves WCAG-safe, threshold-reactive colors for the Memory card across all 13 palettes.
pub(super) fn resolve_memory_palette(
    ctx: &OverviewContext<'_>,
    breakdown: &MemoryBreakdown,
) -> MemoryCardPalette {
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
    let active_arc = resolve_severity_color(
        colors.graph_stroke,
        colors.warn,
        colors.critical,
        severity,
        stroke_threshold,
    );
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
    let cache_arc = pick_distinct_cache_color(ctx.resolver.palette(), active_arc, |swatch| {
        guard_color(swatch, cache_target)
    });
    let ok_badge = guard_color(
        ctx.resolver.palette().swatch(PresetSwatch::Ok),
        min_text_ratio,
    );

    MemoryCardPalette {
        icon,
        active_arc,
        cache_arc,
        free_track: colors.secondary_text,
        primary_text: colors.primary_text,
        secondary_text: colors.secondary_text,
        hero_value_text,
        ok_badge,
        warn: colors.warn,
        critical: colors.critical,
        card_accent_border,
    }
}

/// Picks a WCAG-guarded `Cache` segment color visually distinct from `active_arc`
/// even on palettes where `Accent == Memory` (e.g. Rosé Pine, Solarized Dark, Monochrome).
pub(crate) fn pick_distinct_cache_color(
    palette: &PaletteDefinition,
    active_arc: Rgba8,
    guard: impl Fn(Rgba8) -> Rgba8,
) -> Rgba8 {
    const CANDIDATES: [PresetSwatch; 5] = [
        PresetSwatch::Accent,
        PresetSwatch::Ok,
        PresetSwatch::Gpu,
        PresetSwatch::Storage,
        PresetSwatch::SecondaryText,
    ];

    let mut best_color = guard(palette.swatch(PresetSwatch::Accent));
    let mut best_dist = rgb_l1_distance(best_color, active_arc);

    for swatch in CANDIDATES {
        let candidate = guard(palette.swatch(swatch));
        let dist = rgb_l1_distance(candidate, active_arc);
        if dist >= MIN_CACHE_ACTIVE_RGB_DISTANCE {
            return candidate;
        }
        if dist > best_dist {
            best_dist = dist;
            best_color = candidate;
        }
    }

    best_color
}

pub(super) const fn rgb_l1_distance(a: Rgba8, b: Rgba8) -> u16 {
    (a.r.abs_diff(b.r) as u16) + (a.g.abs_diff(b.g) as u16) + (a.b.abs_diff(b.b) as u16)
}

pub(super) fn build_zram_row_model(
    zram: &ZramSummary,
    palette: &MemoryCardPalette,
    size_std: SizeStandard,
) -> ZramRowModel {
    if !zram.present {
        return ZramRowModel {
            detail_text: None,
            detail_color: palette.secondary_text,
            badge_label: fl!("overview-memory-status-off"),
            badge_color: palette.secondary_text,
        };
    }

    if zram.orig_bytes > 0 {
        ZramRowModel {
            detail_text: Some(fmt_bytes_compact(zram.orig_bytes, size_std, 1).to_string()),
            detail_color: palette.primary_text,
            badge_label: format_zram_ratio(zram.compression_ratio),
            badge_color: palette.cache_arc,
        }
    } else {
        let detail_text = (zram.disksize_bytes > 0)
            .then(|| fmt_bytes_compact(zram.disksize_bytes, size_std, 0).to_string());
        ZramRowModel {
            detail_text,
            detail_color: palette.secondary_text,
            badge_label: fl!("overview-memory-status-idle"),
            badge_color: palette.ok_badge,
        }
    }
}

pub(super) fn build_disk_swap_row_model(
    topology: &SwapTopology,
    palette: &MemoryCardPalette,
    config: &PulseConfig,
) -> DiskSwapRowModel {
    let size_std = config.units.size_standard;

    match *topology {
        SwapTopology::NoSwap => DiskSwapRowModel {
            row_label: fl!("overview-memory-swap"),
            detail_text: None,
            detail_color: palette.secondary_text,
            badge_label: fl!("overview-memory-status-no-swap"),
            badge_color: palette.secondary_text,
            bar_fill: palette.secondary_text,
        },
        SwapTopology::ZramOnly => DiskSwapRowModel {
            row_label: fl!("overview-memory-swap"),
            detail_text: None,
            detail_color: palette.secondary_text,
            badge_label: fl!("overview-memory-status-zram-only"),
            badge_color: palette.secondary_text,
            bar_fill: palette.cache_arc,
        },
        SwapTopology::DiskSwap {
            label,
            used_kib,
            total_kib,
            usage_percent,
            ..
        } => {
            if used_kib == 0 {
                return DiskSwapRowModel {
                    row_label: label.title(),
                    detail_text: Some(
                        fmt_bytes_compact(total_kib.saturating_mul(1024), size_std, 0).to_string(),
                    ),
                    detail_color: palette.secondary_text,
                    badge_label: fl!("overview-memory-status-idle"),
                    badge_color: palette.ok_badge,
                    bar_fill: palette.active_arc,
                };
            }

            let severity = config.alerts.swap_usage.evaluate_high(usage_percent);
            let (detail_color, badge_label, badge_color, bar_fill) = match severity {
                AlertSeverity::Normal => (
                    palette.primary_text,
                    fl!("common-active"),
                    palette.active_arc,
                    palette.active_arc,
                ),
                AlertSeverity::Warn => (
                    palette.warn,
                    fl!("overview-memory-status-high"),
                    palette.warn,
                    palette.warn,
                ),
                AlertSeverity::Critical => (
                    palette.critical,
                    fl!("overview-memory-status-crit"),
                    palette.critical,
                    palette.critical,
                ),
            };

            DiskSwapRowModel {
                row_label: label.title(),
                detail_text: Some(
                    fmt_used_of_total(
                        used_kib.saturating_mul(1024),
                        total_kib.saturating_mul(1024),
                        size_std,
                        1,
                    )
                    .to_string(),
                ),
                detail_color,
                badge_label,
                badge_color,
                bar_fill,
            }
        }
    }
}

pub(super) fn build_a11y_description(
    breakdown: &MemoryBreakdown,
    swap: &SwapSummary,
    size_std: SizeStandard,
) -> String {
    if breakdown.total_kib == 0 {
        return fl!("overview-memory-a11y-sampling");
    }

    let pct = fmt_percent(breakdown.usage_percent, 0).to_string();
    let used_of_total = fmt_used_of_total(
        breakdown.active_kib.saturating_mul(1024),
        breakdown.total_kib.saturating_mul(1024),
        size_std,
        1,
    )
    .to_string();
    let cache =
        fmt_bytes_compact(breakdown.cache_kib.saturating_mul(1024), size_std, 1).to_string();
    let free = fmt_bytes_compact(breakdown.free_kib.saturating_mul(1024), size_std, 1).to_string();

    let mut parts = Vec::with_capacity(4);
    parts.push(fl!(
        "overview-memory-a11y-ram",
        percent = pct,
        used_of_total = used_of_total,
        cache = cache,
        free = free
    ));

    if swap.zram.present {
        if swap.zram.orig_bytes > 0 {
            let orig = fmt_bytes_compact(swap.zram.orig_bytes, size_std, 1).to_string();
            let ratio = format_zram_ratio(swap.zram.compression_ratio);
            if swap.zram.compr_bytes > 0 {
                let compr = fmt_bytes_compact(swap.zram.compr_bytes, size_std, 1).to_string();
                parts.push(fl!(
                    "overview-memory-a11y-zram-compressed",
                    orig = orig,
                    compr = compr,
                    ratio = ratio
                ));
            } else {
                parts.push(fl!("overview-memory-a11y-zram", orig = orig, ratio = ratio));
            }
        } else {
            parts.push(fl!("overview-memory-a11y-zram-idle"));
        }
    }

    match swap.topology {
        SwapTopology::NoSwap => parts.push(fl!("overview-memory-a11y-no-swap")),
        SwapTopology::ZramOnly => parts.push(fl!("overview-memory-a11y-zram-only")),
        SwapTopology::DiskSwap {
            label,
            used_kib,
            total_kib,
            ..
        } => {
            if used_kib == 0 {
                let total =
                    fmt_bytes_compact(total_kib.saturating_mul(1024), size_std, 0).to_string();
                parts.push(fl!(
                    "overview-memory-a11y-disk-swap-idle",
                    label = label.title(),
                    total = total
                ));
            } else {
                let usage = fmt_used_of_total(
                    used_kib.saturating_mul(1024),
                    total_kib.saturating_mul(1024),
                    size_std,
                    1,
                )
                .to_string();
                parts.push(fl!(
                    "overview-memory-a11y-disk-swap-used",
                    label = label.title(),
                    usage = usage
                ));
            }
        }
    }

    parts.push(fl!("overview-memory-a11y-open-tab"));
    parts.join(" ")
}

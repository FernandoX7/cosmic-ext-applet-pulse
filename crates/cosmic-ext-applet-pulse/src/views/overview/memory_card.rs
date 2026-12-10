// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Memory `Active` / `Cache` / `Free` segmented donut ring,
//! live ZRAM compression summary, and disk swapfile / partition status readout.
//!
//! Designed for Pulse's 2-column Bento grid (`204 px` card / `184 px` inner width),
//! balanced vertically with [`super::fans_thermals_card`] and preserving native
//! COSMIC Frosted Glass translucency with zero redundant clip masks.

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, MetricThresholdInput, ModuleColorOverride, ModuleId, PresetSwatch,
    PulseConfig, ResolvedModuleColors, Rgba8, SizeStandard, TabId, ThemeConfig, WCAG_AA,
    auto_adjust_contrast,
};
use pulse_telemetry::{MemorySnapshot, SwapDeviceKind};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent, fmt_used_of_total};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    DonutRingConfig, ThinProgressBarConfig, segmented_donut, thin_progress_bar,
};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, rgba8_to_color, status_badge,
};

/// Square diameter (in logical pixels) of the Memory `Active` / `Cache` / `Free` donut ring.
///
/// Sized to keep Row 2 bottom-edge parity flush with [`super::fans_thermals_card`] while
/// preserving comfortable width for the 3-row Active/Cache/Free legend.
const MEMORY_DONUT_DIAMETER_PX: f32 = 70.0;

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
struct MemoryBreakdown {
    total_kib: u64,
    active_kib: u64,
    cache_kib: u64,
    free_kib: u64,
    active_frac: f32,
    cache_frac: f32,
    free_frac: f32,
    usage_percent: Option<f32>,
}

/// Aggregated live telemetry across all configured ZRAM devices.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct ZramSummary {
    present: bool,
    device_count: usize,
    disksize_bytes: u64,
    orig_bytes: u64,
    compr_bytes: u64,
    mem_used_bytes: u64,
    compression_ratio: Option<f32>,
}

/// Concise classification of non-ZRAM disk swap devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiskSwapLabel {
    /// One or more regular swap files (e.g. `/swapfile`).
    Swapfile,
    /// One or more swap partitions (e.g. `/dev/nvme0n1p4`, `cryptswap`).
    Partition,
    /// Mixed swapfile + partition or unclassified non-ZRAM swap.
    DiskSwap,
}

impl DiskSwapLabel {
    fn title(self) -> String {
        match self {
            Self::Swapfile => fl!("overview-memory-swapfile"),
            Self::Partition => fl!("overview-memory-swap-partition"),
            Self::DiskSwap => fl!("overview-memory-disk-swap"),
        }
    }
}

/// High-level swap topology cleanly distinguishing disk swapfiles/partitions from ZRAM.
#[derive(Debug, Clone, Copy, PartialEq)]
enum SwapTopology {
    /// Neither ZRAM nor disk swap is configured.
    NoSwap,
    /// ZRAM is configured with zero non-ZRAM disk swapfile or partition.
    ZramOnly,
    /// At least one non-ZRAM disk swapfile or partition is active (optionally alongside ZRAM).
    DiskSwap {
        label: DiskSwapLabel,
        used_kib: u64,
        total_kib: u64,
        usage_percent: f32,
        device_count: usize,
    },
}

/// Combined ZRAM + disk swap model driving both footer rows and the cached thin swap bar.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SwapSummary {
    zram: ZramSummary,
    topology: SwapTopology,
    combined_total_kib: u64,
    bar_primary_ratio: f32,
    bar_secondary_ratio: Option<f32>,
}

/// Resolved WCAG-guarded color palette for the Overview Memory card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MemoryCardPalette {
    icon: Rgba8,
    active_arc: Rgba8,
    cache_arc: Rgba8,
    free_track: Rgba8,
    primary_text: Rgba8,
    secondary_text: Rgba8,
    hero_value_text: Rgba8,
    ok_badge: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    card_accent_border: Option<Rgba8>,
}

/// Formatted view model for the ZRAM status row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ZramRowModel {
    detail_text: Option<String>,
    detail_color: Rgba8,
    badge_label: String,
    badge_color: Rgba8,
}

/// Formatted view model for the disk swap / swap topology row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DiskSwapRowModel {
    row_label: String,
    detail_text: Option<String>,
    detail_color: Rgba8,
    badge_label: String,
    badge_color: Rgba8,
    bar_fill: Rgba8,
}

/// Renders the Overview Memory Bento card (clicking navigates to [`TabId::Memory`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let mem = &ctx.snapshot.memory;
    let size_std = ctx.config.units.size_standard;

    let breakdown = compute_memory_breakdown(mem);
    let swap = summarize_swap(mem);
    let palette = resolve_memory_palette(ctx, &breakdown);

    let header_readout = fmt_used_of_total(
        breakdown.active_kib.saturating_mul(1024),
        breakdown.total_kib.saturating_mul(1024),
        size_std,
        1,
    )
    .to_string();

    let header = bento_card_header(
        PulseIcon::Memory,
        palette.icon,
        fl!("overview-memory-title"),
        Some(
            widget::text::caption(header_readout)
                .font(font::mono())
                .size(11.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.hero_value_text)))
                .into(),
        ),
    );

    let hero_row = build_donut_legend_row(ctx, &breakdown, &palette, size_std);
    let zram_row = build_zram_row_model(&swap.zram, &palette, size_std);
    let disk_row = build_disk_swap_row_model(&swap.topology, &palette, ctx.config);

    let mut content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(hero_row);

    if let Some(swap_bar) = build_swap_bar(ctx, &swap, &palette, disk_row.bar_fill) {
        content = content.push(swap_bar);
    }

    let swap_rows = widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(metric_badge_row(
            fl!("overview-memory-zram"),
            zram_row.detail_text,
            zram_row.detail_color,
            zram_row.badge_label,
            zram_row.badge_color,
            palette.secondary_text,
        ))
        .push(metric_badge_row(
            disk_row.row_label,
            disk_row.detail_text,
            disk_row.detail_color,
            disk_row.badge_label,
            disk_row.badge_color,
            palette.secondary_text,
        ));

    content = content.push(swap_rows);

    let a11y_description = build_a11y_description(&breakdown, &swap, size_std);

    bento_card_button_with_accent(
        content,
        fl!("overview-memory-a11y-name"),
        a11y_description,
        palette.card_accent_border,
        Message::SelectTab(TabId::Memory),
    )
    .into()
}

fn build_donut_legend_row<'a>(
    ctx: &OverviewContext<'a>,
    breakdown: &MemoryBreakdown,
    palette: &MemoryCardPalette,
    size_std: SizeStandard,
) -> Element<'a, Message> {
    let pct_str = fmt_percent(breakdown.usage_percent, 0).to_string();
    let donut = segmented_donut(
        DonutRingConfig::memory_active_cache_free(
            breakdown.active_frac,
            breakdown.cache_frac,
            palette.active_arc,
            palette.cache_arc,
            palette.free_track,
            palette.hero_value_text,
            palette.secondary_text,
            Some(pct_str),
            None,
        ),
        &ctx.caches.memory_donut,
        MEMORY_DONUT_DIAMETER_PX,
    );

    let has_mem = breakdown.total_kib > 0;
    let fmt_slice = |kib: u64| -> String {
        if has_mem {
            fmt_bytes_compact(kib.saturating_mul(1024), size_std, 1).to_string()
        } else {
            String::from("--")
        }
    };

    let legend = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(legend_row(
            palette.active_arc,
            false,
            fl!("overview-memory-legend-active"),
            fmt_slice(breakdown.active_kib),
            palette.primary_text,
            palette.secondary_text,
        ))
        .push(legend_row(
            palette.cache_arc,
            false,
            fl!("overview-memory-legend-cache"),
            fmt_slice(breakdown.cache_kib),
            palette.secondary_text,
            palette.secondary_text,
        ))
        .push(legend_row(
            palette.free_track,
            true,
            fl!("overview-memory-legend-free"),
            fmt_slice(breakdown.free_kib),
            palette.secondary_text,
            palette.secondary_text,
        ));

    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(donut)
        .push(legend)
        .into()
}

fn build_swap_bar<'a>(
    ctx: &OverviewContext<'a>,
    swap: &SwapSummary,
    palette: &MemoryCardPalette,
    disk_bar_fill: Rgba8,
) -> Option<Element<'a, Message>> {
    if swap.combined_total_kib == 0 {
        return None;
    }

    let (primary_fill, secondary_fill) = if swap.zram.present {
        (
            palette.cache_arc,
            swap.bar_secondary_ratio.map(|_| disk_bar_fill),
        )
    } else {
        (disk_bar_fill, None)
    };

    Some(thin_progress_bar(
        ThinProgressBarConfig {
            ratio: swap.bar_primary_ratio,
            fill: primary_fill,
            track: palette.free_track,
            secondary_ratio: swap.bar_secondary_ratio,
            secondary_fill,
        },
        &ctx.caches.memory_swap_bar,
        Length::Fill,
        4.0,
    ))
}

/// Computes mutually exclusive `Active` / `Cache` / `Free` slices from a [`MemorySnapshot`].
///
/// Linux `/proc/meminfo`'s `Cached` includes `Shmem` (tmpfs/shared memory), which is
/// non-reclaimable and already counted inside `used_kib = MemTotal - MemAvailable`.
/// Subtracting `shmem_kib` and capping reclaimable cache against `remaining_kib - free_kib`
/// avoids double-counting while guaranteeing `active + cache + free == total` and
/// `active_frac + cache_frac <= 1.0`.
fn compute_memory_breakdown(mem: &MemorySnapshot) -> MemoryBreakdown {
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
fn aggregate_zram(mem: &MemorySnapshot) -> ZramSummary {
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
fn format_zram_ratio(ratio: Option<f32>) -> String {
    match ratio.filter(|v| v.is_finite() && *v > 0.0) {
        Some(r) if r >= 99.5 => String::from("99+×"),
        Some(r) if r >= 9.95 => format!("{r:.0}×"),
        Some(r) => format!("{r:.1}×"),
        None => String::from("--×"),
    }
}

/// Classifies ZRAM vs disk swapfile / partition topology and computes stacked swap bar ratios.
fn summarize_swap(mem: &MemorySnapshot) -> SwapSummary {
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

fn unit_ratio_u64(num: u64, denom: u64) -> f32 {
    if denom == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    {
        (num as f64 / denom as f64).clamp(0.0, 1.0) as f32
    }
}

fn percent_ratio_u64(num: u64, denom: u64) -> f32 {
    if denom == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    {
        ((num as f64 / denom as f64) * 100.0).clamp(0.0, 100.0) as f32
    }
}

/// Resolves WCAG-safe, threshold-reactive colors for the Memory card across all 13 palettes.
fn resolve_memory_palette(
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
    let ov = merged_memory_override(&ctx.config.theme);
    let icon_threshold = matches!(ov.icon, Some(ColorSpec::Threshold { .. }));
    let stroke_threshold = matches!(ov.graph_stroke, Some(ColorSpec::Threshold { .. }));
    let text_threshold = matches!(ov.primary_text, Some(ColorSpec::Threshold { .. }));

    let icon = severity_accent(&colors, colors.icon, severity, icon_threshold);
    let active_arc = severity_accent(&colors, colors.graph_stroke, severity, stroke_threshold);
    let hero_value_text = severity_text(&colors, severity, text_threshold);
    let card_accent_border = match severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(colors.warn),
        AlertSeverity::Critical => Some(colors.critical),
    };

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

fn merged_memory_override(theme_cfg: &ThemeConfig) -> ModuleColorOverride {
    theme_cfg
        .module_overrides
        .get(&ModuleId::Memory)
        .map_or_else(
            || theme_cfg.global_override.clone(),
            |ov| ov.merge_over(&theme_cfg.global_override),
        )
}

const fn severity_accent(
    colors: &ResolvedModuleColors,
    base: Rgba8,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return base;
    }
    match severity {
        AlertSeverity::Normal => base,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

const fn severity_text(
    colors: &ResolvedModuleColors,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return colors.primary_text;
    }
    match severity {
        AlertSeverity::Normal => colors.primary_text,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

/// Picks a WCAG-guarded `Cache` segment color visually distinct from `active_arc`
/// even on palettes where `Accent == Memory` (e.g. Rosé Pine, Solarized Dark, Monochrome).
fn pick_distinct_cache_color(
    palette: &pulse_config::PaletteDefinition,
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

const fn rgb_l1_distance(a: Rgba8, b: Rgba8) -> u16 {
    (a.r.abs_diff(b.r) as u16) + (a.g.abs_diff(b.g) as u16) + (a.b.abs_diff(b.b) as u16)
}

fn build_zram_row_model(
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

fn build_disk_swap_row_model(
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

fn build_a11y_description(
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

fn swatch_dot<'a>(color: Rgba8, is_track: bool) -> Element<'a, Message> {
    let base = rgba8_to_color(color);
    widget::container(widget::space())
        .width(Length::Fixed(7.0))
        .height(Length::Fixed(7.0))
        .class(theme::Container::custom(move |_theme| {
            let (bg, border) = if is_track {
                (
                    Color {
                        a: (base.a * 0.25).clamp(0.14, 0.38),
                        ..base
                    },
                    Border {
                        color: base.scale_alpha(0.55),
                        width: 1.0,
                        radius: 3.5.into(),
                    },
                )
            } else {
                (
                    base,
                    Border {
                        radius: 3.5.into(),
                        ..Default::default()
                    },
                )
            };
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(bg)),
                border,
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn legend_row<'a>(
    dot_color: Rgba8,
    is_track: bool,
    label: impl Into<String>,
    value: String,
    value_color: Rgba8,
    label_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(swatch_dot(dot_color, is_track))
        .push(
            widget::text::caption(label.into())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(label_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::caption(value)
                .font(font::mono())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(value_color))),
        )
        .into()
}

fn metric_badge_row<'a>(
    label: impl Into<String>,
    detail_text: Option<String>,
    detail_color: Rgba8,
    badge_label: impl Into<String>,
    badge_color: Rgba8,
    label_color: Rgba8,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption(label.into())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(label_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(detail) = detail_text {
        row = row.push(
            widget::text::caption(detail)
                .font(font::mono())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(detail_color))),
        );
    }

    row.push(status_badge(badge_label, badge_color)).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulse_config::{PaletteId, ThemeContext, WCAG_LARGE_AA, contrast_ratio};
    use pulse_telemetry::{SwapDeviceSnapshot, SystemSnapshot, ZramSnapshot};

    use crate::widgets::charts::OverviewChartCaches;

    const GIB_KIB: u64 = 1024 * 1024;
    const MIB_BYTES: u64 = 1024 * 1024;
    const GIB_BYTES: u64 = 1024 * 1024 * 1024;

    #[test]
    fn memory_breakdown_zero_total_is_safe() {
        let b = compute_memory_breakdown(&MemorySnapshot::default());
        assert_eq!(b.total_kib, 0);
        assert_eq!(b.active_kib, 0);
        assert_eq!(b.cache_kib, 0);
        assert_eq!(b.free_kib, 0);
        assert_eq!(b.active_frac, 0.0);
        assert_eq!(b.cache_frac, 0.0);
        assert_eq!(b.free_frac, 0.0);
        assert!(b.active_frac + b.cache_frac <= 1.0);
        assert_eq!(b.usage_percent, None);
    }

    #[test]
    fn memory_breakdown_partitions_cleanly_without_double_counting_shmem_or_cache() {
        // Realistic 64 GiB Linux `/proc/meminfo` snapshot where `Cached` includes `Shmem`
        // and total cache + buffers + SReclaimable slightly exceeds `MemAvailable - MemFree`.
        let total = 64 * GIB_KIB;
        let free = 12 * GIB_KIB;
        let available = 42 * GIB_KIB;
        let used = total - available; // 22 GiB
        let mem = MemorySnapshot {
            total_kib: total,
            free_kib: free,
            available_kib: available,
            used_kib: used,
            buffers_kib: 2 * GIB_KIB,
            cached_kib: 28 * GIB_KIB,
            shmem_kib: 3 * GIB_KIB,
            slab_reclaimable_kib: 5 * GIB_KIB,
            usage_percent: 34.375,
            ..Default::default()
        };

        let b = compute_memory_breakdown(&mem);
        assert_eq!(b.active_kib, 22 * GIB_KIB);
        // Remaining = 42 GiB, Free = 12 GiB => cache ceiling = 30 GiB;
        // raw reclaimable = (28 - 3) + 2 + 5 = 32 GiB, clamped to 30 GiB so Free stays 12 GiB.
        assert_eq!(b.cache_kib, 30 * GIB_KIB);
        assert_eq!(b.free_kib, 12 * GIB_KIB);
        assert_eq!(b.active_kib + b.cache_kib + b.free_kib, total);
        assert!(b.active_frac + b.cache_frac <= 1.0);
        assert!((b.active_frac + b.cache_frac + b.free_frac - 1.0).abs() < 1e-5);
        assert_eq!(b.usage_percent, Some(34.375));
    }

    #[test]
    fn memory_breakdown_subtracts_shmem_when_below_cache_ceiling() {
        // Total = 32 GiB, Active = 10 GiB, Remaining = 22 GiB, MemFree = 10 GiB -> ceiling = 12 GiB.
        // Cached = 10 GiB including 4 GiB Shmem + 1 GiB Buffers + 1 GiB SReclaimable -> 8 GiB cache.
        let mem = MemorySnapshot {
            total_kib: 32 * GIB_KIB,
            used_kib: 10 * GIB_KIB,
            available_kib: 22 * GIB_KIB,
            free_kib: 10 * GIB_KIB,
            cached_kib: 10 * GIB_KIB,
            shmem_kib: 4 * GIB_KIB,
            buffers_kib: GIB_KIB,
            slab_reclaimable_kib: GIB_KIB,
            usage_percent: 31.25,
            ..Default::default()
        };

        let b = compute_memory_breakdown(&mem);
        assert_eq!(b.active_kib, 10 * GIB_KIB);
        assert_eq!(b.cache_kib, 8 * GIB_KIB);
        assert_eq!(b.free_kib, 14 * GIB_KIB);
        assert_eq!(b.active_kib + b.cache_kib + b.free_kib, 32 * GIB_KIB);
        assert!(b.active_frac + b.cache_frac <= 1.0);
    }

    #[test]
    fn memory_breakdown_clamps_overshoot_and_non_finite_usage() {
        let mem = MemorySnapshot {
            total_kib: 16 * GIB_KIB,
            used_kib: 20 * GIB_KIB,
            free_kib: 4 * GIB_KIB,
            cached_kib: 2 * GIB_KIB,
            shmem_kib: 5 * GIB_KIB,
            usage_percent: f32::NAN,
            ..Default::default()
        };

        let b = compute_memory_breakdown(&mem);
        assert_eq!(b.active_kib, 16 * GIB_KIB);
        assert_eq!(b.cache_kib, 0);
        assert_eq!(b.free_kib, 0);
        assert!((b.active_frac - 1.0).abs() < f32::EPSILON);
        assert_eq!(b.cache_frac, 0.0);
        assert_eq!(b.free_frac, 0.0);
        assert!(b.active_frac + b.cache_frac <= 1.0);
        assert_eq!(b.usage_percent, Some(100.0));
    }

    #[test]
    fn zram_aggregation_computes_byte_weighted_ratio_and_ignores_unconfigured_devices() {
        let mem = MemorySnapshot {
            zram_devices: vec![
                ZramSnapshot {
                    name: String::from("zram0"),
                    disksize_bytes: 8 * GIB_BYTES,
                    orig_data_size_bytes: 600 * MIB_BYTES,
                    compr_data_size_bytes: 200 * MIB_BYTES, // 3.0x
                    mem_used_total_bytes: 215 * MIB_BYTES,
                    ..Default::default()
                },
                ZramSnapshot {
                    name: String::from("zram1"),
                    disksize_bytes: 8 * GIB_BYTES,
                    orig_data_size_bytes: 400 * MIB_BYTES,
                    compr_data_size_bytes: 100 * MIB_BYTES, // 4.0x
                    mem_used_total_bytes: 110 * MIB_BYTES,
                    ..Default::default()
                },
                // Uninitialized kernel zram slot with zero size/usage must be ignored.
                ZramSnapshot {
                    name: String::from("zram2"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        let zram = aggregate_zram(&mem);
        assert!(zram.present);
        assert_eq!(zram.device_count, 2);
        assert_eq!(zram.disksize_bytes, 16 * GIB_BYTES);
        assert_eq!(zram.orig_bytes, 1000 * MIB_BYTES);
        assert_eq!(zram.compr_bytes, 300 * MIB_BYTES);
        assert_eq!(zram.mem_used_bytes, 325 * MIB_BYTES);

        // Byte-weighted ratio = 1000 / 300 = 3.333... (NOT unweighted average 3.5).
        let ratio = zram.compression_ratio.expect("weighted ratio present");
        assert!((ratio - (10.0 / 3.0)).abs() < 1e-4);
        assert_eq!(format_zram_ratio(Some(ratio)), "3.3×");
        assert_eq!(format_zram_ratio(Some(9.96)), "10×");
        assert_eq!(format_zram_ratio(Some(142.0)), "99+×");
        assert_eq!(format_zram_ratio(None), "--×");
        assert_eq!(format_zram_ratio(Some(f32::NAN)), "--×");
    }

    #[test]
    fn zram_same_filled_pages_with_zero_compressed_bytes_never_divide_by_zero() {
        let mem = MemorySnapshot {
            zram_devices: vec![ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 4 * GIB_BYTES,
                orig_data_size_bytes: 128 * MIB_BYTES,
                compr_data_size_bytes: 0,
                same_pages: 32_768,
                ..Default::default()
            }],
            ..Default::default()
        };

        let zram = aggregate_zram(&mem);
        assert!(zram.present);
        assert_eq!(zram.orig_bytes, 128 * MIB_BYTES);
        assert_eq!(zram.compression_ratio, None);
        assert_eq!(format_zram_ratio(zram.compression_ratio), "--×");
    }

    fn test_palette_and_config() -> (PulseConfig, MemoryCardPalette) {
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();
        let snap = SystemSnapshot::default();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let palette = resolve_memory_palette(&ctx, &MemoryBreakdown::default());
        (config, palette)
    }

    fn sample_zram_only_mem() -> MemorySnapshot {
        MemorySnapshot {
            swap_total_kib: 16 * GIB_KIB,
            swap_used_kib: 2 * GIB_KIB,
            swap_devices: vec![SwapDeviceSnapshot {
                path: String::from("/dev/zram0"),
                kind: SwapDeviceKind::Zram,
                size_kib: 16 * GIB_KIB,
                used_kib: 2 * GIB_KIB,
                priority: 100,
            }],
            zram_devices: vec![ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 16 * GIB_BYTES,
                orig_data_size_bytes: 2 * GIB_BYTES,
                compr_data_size_bytes: 660 * MIB_BYTES,
                mem_used_total_bytes: 700 * MIB_BYTES,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn swap_topology_handles_no_swap_and_zram_only_states() {
        let (config, palette) = test_palette_and_config();

        // 1. No swap at all.
        let no_swap = summarize_swap(&MemorySnapshot::default());
        assert!(!no_swap.zram.present);
        assert_eq!(no_swap.topology, SwapTopology::NoSwap);
        assert_eq!(no_swap.combined_total_kib, 0);
        let no_zram_row = build_zram_row_model(&no_swap.zram, &palette, SizeStandard::Iec);
        let no_disk_row = build_disk_swap_row_model(&no_swap.topology, &palette, &config);
        assert_eq!(no_zram_row.badge_label, "Off");
        assert_eq!(no_disk_row.badge_label, "No swap");

        // 2. ZRAM-only (standard Pop!_OS ZRAM without disk swapfile).
        let zram_only = summarize_swap(&sample_zram_only_mem());
        assert!(zram_only.zram.present);
        assert_eq!(zram_only.topology, SwapTopology::ZramOnly);
        assert_eq!(zram_only.bar_secondary_ratio, None);
        assert!((zram_only.bar_primary_ratio - 0.125).abs() < 1e-4);
        let z_row = build_zram_row_model(&zram_only.zram, &palette, SizeStandard::Iec);
        let d_row = build_disk_swap_row_model(&zram_only.topology, &palette, &config);
        assert_eq!(z_row.detail_text.as_deref(), Some("2.0GiB"));
        assert_eq!(z_row.badge_label, "3.1×");
        assert_eq!(d_row.badge_label, "ZRAM only");

        // 3. Configured ZRAM with 0 bytes used displays `Idle` badge and disksize.
        let idle_zram_mem = MemorySnapshot {
            zram_devices: vec![ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 16 * GIB_BYTES,
                ..Default::default()
            }],
            ..Default::default()
        };
        let idle_zram = summarize_swap(&idle_zram_mem);
        let idle_z_row = build_zram_row_model(&idle_zram.zram, &palette, SizeStandard::Iec);
        assert_eq!(idle_z_row.detail_text.as_deref(), Some("16GiB"));
        assert_eq!(idle_z_row.badge_label, "Idle");
    }

    #[test]
    fn swap_topology_handles_disk_swapfile_partition_and_mixed_badges() {
        let (config, palette) = test_palette_and_config();

        // 1. ZRAM + idle disk `/swapfile`.
        let mut zram_plus_idle_file = sample_zram_only_mem();
        zram_plus_idle_file.swap_total_kib = 24 * GIB_KIB;
        zram_plus_idle_file.swap_devices.push(SwapDeviceSnapshot {
            path: String::from("/swapfile"),
            kind: SwapDeviceKind::File,
            size_kib: 8 * GIB_KIB,
            used_kib: 0,
            priority: -2,
        });
        let hybrid_idle = summarize_swap(&zram_plus_idle_file);
        assert!(matches!(
            hybrid_idle.topology,
            SwapTopology::DiskSwap {
                label: DiskSwapLabel::Swapfile,
                used_kib: 0,
                total_kib,
                device_count: 1,
                ..
            } if total_kib == 8 * GIB_KIB
        ));
        assert_eq!(hybrid_idle.bar_secondary_ratio, Some(0.0));
        let d_idle_row = build_disk_swap_row_model(&hybrid_idle.topology, &palette, &config);
        assert_eq!(d_idle_row.row_label, "Swapfile");
        assert_eq!(d_idle_row.detail_text.as_deref(), Some("8GiB"));
        assert_eq!(d_idle_row.badge_label, "Idle");

        // 2. ZRAM + high/critical disk `/swapfile` escalation.
        let mut zram_plus_crit_file = zram_plus_idle_file.clone();
        zram_plus_crit_file.swap_devices[1].used_kib = 7_600 * 1024; // ~92.8% of 8 GiB
        zram_plus_crit_file.swap_used_kib = 2 * GIB_KIB + 7_600 * 1024;
        let hybrid_crit = summarize_swap(&zram_plus_crit_file);
        let sec_ratio = hybrid_crit
            .bar_secondary_ratio
            .expect("hybrid bar has secondary disk swap ratio");
        assert!(sec_ratio > 0.0);
        assert!(hybrid_crit.bar_primary_ratio + sec_ratio <= 1.0);
        let d_crit_row = build_disk_swap_row_model(&hybrid_crit.topology, &palette, &config);
        assert_eq!(d_crit_row.row_label, "Swapfile");
        assert_eq!(d_crit_row.badge_label, "Crit");
        assert_eq!(d_crit_row.badge_color, palette.critical);

        // 3. Swap partition only (no ZRAM).
        let part_only_mem = MemorySnapshot {
            swap_total_kib: 16 * GIB_KIB,
            swap_used_kib: 4 * GIB_KIB,
            swap_usage_percent: 25.0,
            swap_devices: vec![SwapDeviceSnapshot {
                path: String::from("/dev/nvme0n1p4"),
                kind: SwapDeviceKind::Partition,
                size_kib: 16 * GIB_KIB,
                used_kib: 4 * GIB_KIB,
                priority: -2,
            }],
            ..Default::default()
        };
        let part_only = summarize_swap(&part_only_mem);
        assert!(!part_only.zram.present);
        assert_eq!(part_only.bar_secondary_ratio, None);
        assert!((part_only.bar_primary_ratio - 0.25).abs() < 1e-4);
        let d_part_row = build_disk_swap_row_model(&part_only.topology, &palette, &config);
        assert_eq!(d_part_row.row_label, "Swap Part");
        assert_eq!(d_part_row.detail_text.as_deref(), Some("4.0/16GiB"));
        assert_eq!(d_part_row.badge_label, "Active");

        // 4. Mixed swapfile + swap partition -> `Disk Swap`.
        let mut mixed_disk = zram_plus_idle_file;
        mixed_disk.swap_devices.push(SwapDeviceSnapshot {
            path: String::from("/dev/dm-0"),
            kind: SwapDeviceKind::Partition,
            size_kib: 8 * GIB_KIB,
            used_kib: 12 * GIB_KIB, // 12 / 16 GiB = 75% -> Warn (`High`)
            priority: -3,
        });
        let mixed = summarize_swap(&mixed_disk);
        let d_mixed_row = build_disk_swap_row_model(&mixed.topology, &palette, &config);
        assert_eq!(d_mixed_row.row_label, "Disk Swap");
        assert_eq!(d_mixed_row.badge_label, "High");
        assert_eq!(d_mixed_row.badge_color, palette.warn);
    }

    #[test]
    fn swap_topology_meminfo_fallback_distinguishes_zram_only_vs_extra_disk_swap() {
        // When `/proc/swaps` is empty, ZRAM `disksize` (within 64 KiB header slack) => ZramOnly.
        let zram_only_fallback = MemorySnapshot {
            swap_total_kib: 8 * GIB_KIB - 4,
            swap_used_kib: GIB_KIB,
            zram_devices: vec![ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 8 * GIB_BYTES,
                orig_data_size_bytes: GIB_BYTES,
                compr_data_size_bytes: 340 * MIB_BYTES,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            summarize_swap(&zram_only_fallback).topology,
            SwapTopology::ZramOnly
        );

        // Extra capacity beyond ZRAM disksize => DiskSwap with remainder total.
        let mut with_extra_disk = zram_only_fallback;
        with_extra_disk.swap_total_kib = 16 * GIB_KIB;
        with_extra_disk.swap_used_kib = 3 * GIB_KIB;
        assert!(matches!(
            summarize_swap(&with_extra_disk).topology,
            SwapTopology::DiskSwap {
                label: DiskSwapLabel::DiskSwap,
                used_kib,
                total_kib,
                ..
            } if used_kib == 2 * GIB_KIB && total_kib == 8 * GIB_KIB
        ));
    }

    #[test]
    fn palette_resolution_keeps_cache_distinct_and_escalates_memory_thresholds() {
        let caches = OverviewChartCaches::new();
        let snap = SystemSnapshot::default();
        let normal_breakdown = MemoryBreakdown {
            total_kib: 32 * GIB_KIB,
            active_kib: 16 * GIB_KIB,
            cache_kib: 8 * GIB_KIB,
            free_kib: 8 * GIB_KIB,
            active_frac: 0.5,
            cache_frac: 0.25,
            free_frac: 0.25,
            usage_percent: Some(50.0),
        };

        for palette_id in PaletteId::ALL {
            for theme_ctx in [ThemeContext::cosmic_dark(), ThemeContext::cosmic_light()] {
                let mut config = PulseConfig::default();
                config.theme.palette = palette_id;
                let ctx = OverviewContext::new(&config, &snap, &[], theme_ctx, &caches, false);
                let resolved = resolve_memory_palette(&ctx, &normal_breakdown);
                assert_ne!(
                    resolved.cache_arc, resolved.active_arc,
                    "cache_arc collided with active_arc for {palette_id:?} (is_dark={})",
                    theme_ctx.is_dark
                );
                assert!(
                    rgb_l1_distance(resolved.cache_arc, resolved.active_arc) >= 40,
                    "insufficient separation between active and cache arcs for {palette_id:?}"
                );
                let module_colors = ctx.module_colors(ModuleId::Memory, None);
                let effective_bg = module_colors.pill_bg.alpha_blend_over(theme_ctx.bg_base);
                assert!(
                    contrast_ratio(resolved.cache_arc, effective_bg) >= WCAG_LARGE_AA,
                    "cache_arc failed WCAG graphical contrast for {palette_id:?}"
                );
            }
        }

        // Verify Warn (>= 80%) and Critical (>= 92%) escalation on default thresholds.
        let config = PulseConfig::default();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );

        let normal_pal = resolve_memory_palette(&ctx, &normal_breakdown);
        assert_eq!(normal_pal.card_accent_border, None);

        let warn_pal = resolve_memory_palette(
            &ctx,
            &MemoryBreakdown {
                usage_percent: Some(85.0),
                ..normal_breakdown
            },
        );
        assert_eq!(warn_pal.card_accent_border, Some(warn_pal.warn));
        assert_eq!(warn_pal.active_arc, warn_pal.warn);
        assert_eq!(warn_pal.hero_value_text, warn_pal.warn);

        let crit_pal = resolve_memory_palette(
            &ctx,
            &MemoryBreakdown {
                usage_percent: Some(95.0),
                ..normal_breakdown
            },
        );
        assert_eq!(crit_pal.card_accent_border, Some(crit_pal.critical));
        assert_eq!(crit_pal.active_arc, crit_pal.critical);
        assert_eq!(crit_pal.hero_value_text, crit_pal.critical);
    }

    #[test]
    fn a11y_description_and_view_honor_iec_si_and_render_without_panicking() {
        let caches = OverviewChartCaches::new();

        // Sampling (empty) snapshot.
        let empty_snap = SystemSnapshot::default();
        let mut config = PulseConfig::default();
        let empty_ctx = OverviewContext::new(
            &config,
            &empty_snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let _ = view(&empty_ctx);
        let empty_desc = build_a11y_description(
            &compute_memory_breakdown(&empty_snap.memory),
            &summarize_swap(&empty_snap.memory),
            SizeStandard::Iec,
        );
        assert!(empty_desc.contains("sampling"));

        // Populated hybrid ZRAM + Swapfile snapshot rendered under both IEC and SI.
        let populated = SystemSnapshot {
            memory: MemorySnapshot {
                total_kib: 32 * GIB_KIB,
                free_kib: 8 * GIB_KIB,
                available_kib: 14 * GIB_KIB,
                used_kib: 18 * GIB_KIB,
                cached_kib: 7 * GIB_KIB,
                buffers_kib: GIB_KIB,
                shmem_kib: 2 * GIB_KIB,
                usage_percent: 56.25,
                swap_total_kib: 24 * GIB_KIB,
                swap_used_kib: 2 * GIB_KIB,
                swap_devices: vec![
                    SwapDeviceSnapshot {
                        path: String::from("/dev/zram0"),
                        kind: SwapDeviceKind::Zram,
                        size_kib: 16 * GIB_KIB,
                        used_kib: 2 * GIB_KIB,
                        priority: 100,
                    },
                    SwapDeviceSnapshot {
                        path: String::from("/swapfile"),
                        kind: SwapDeviceKind::File,
                        size_kib: 8 * GIB_KIB,
                        used_kib: 0,
                        priority: -2,
                    },
                ],
                zram_devices: vec![ZramSnapshot {
                    name: String::from("zram0"),
                    disksize_bytes: 16 * GIB_BYTES,
                    orig_data_size_bytes: 2 * GIB_BYTES,
                    compr_data_size_bytes: 660 * MIB_BYTES,
                    mem_used_total_bytes: 700 * MIB_BYTES,
                    ..Default::default()
                }],
                ..Default::default()
            },
            ..Default::default()
        };

        let breakdown = compute_memory_breakdown(&populated.memory);
        let swap = summarize_swap(&populated.memory);

        let iec_desc = build_a11y_description(&breakdown, &swap, SizeStandard::Iec);
        assert!(iec_desc.contains("GiB"));
        assert!(iec_desc.contains("3.1×"));
        assert!(iec_desc.contains("Swapfile idle"));

        let si_desc = build_a11y_description(&breakdown, &swap, SizeStandard::Si);
        assert!(si_desc.contains("GB"));
        assert!(!si_desc.contains("GiB"));

        config.units.size_standard = SizeStandard::Si;
        let populated_ctx = OverviewContext::new(
            &config,
            &populated,
            &[],
            ThemeContext::cosmic_light(),
            &caches,
            false,
        );
        let _ = view(&populated_ctx);
    }

    #[test]
    fn custom_threshold_override_drives_active_arc_without_being_clobbered() {
        let caches = OverviewChartCaches::new();
        let snap = SystemSnapshot::default();
        let custom_warn = Rgba8::rgb(0xFF, 0x99, 0x00);
        let mut config = PulseConfig::default();
        config.theme.contrast_guard_enabled = false;
        config.theme.module_overrides.insert(
            ModuleId::Memory,
            ModuleColorOverride {
                graph_stroke: Some(ColorSpec::Threshold {
                    normal: Rgba8::rgb(0x22, 0xAA, 0xFF),
                    warn: custom_warn,
                    critical: Rgba8::rgb(0xFF, 0x22, 0x44),
                    mode: pulse_config::ThresholdMode::Step,
                }),
                ..Default::default()
            },
        );
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let breakdown = MemoryBreakdown {
            total_kib: 32 * GIB_KIB,
            active_kib: 27 * GIB_KIB,
            usage_percent: Some(85.0),
            ..Default::default()
        };
        let resolved = resolve_memory_palette(&ctx, &breakdown);
        assert_eq!(resolved.active_arc, custom_warn);
    }
}

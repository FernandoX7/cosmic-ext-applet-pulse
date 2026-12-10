// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! ZRAM compressed RAM and non-ZRAM disk swap section view-model builders
//! for the Memory detail tab.

use pulse_config::{AlertSeverity, PulseConfig, Rgba8, SizeStandard};
use pulse_telemetry::{MemorySnapshot, SwapDeviceKind, SwapDeviceSnapshot, ZramSnapshot};

use crate::fl;
use crate::format::fmt_percent;
use crate::views::overview::memory_card::{percent_ratio_u64, unit_ratio_u64};
use crate::views::tabs::truncate_ellipsis;
use crate::widgets::charts::ThinProgressBarConfig;

use super::helpers::{
    correlate_zram_swap, fmt_bytes_spaced, fmt_used_of_total_spaced, format_zram_ratio_exact,
    swap_kind_label, swap_severity_color,
};
use super::model::{
    DiskSwapDeviceModel, MemoryTabPalette, SwapLayout, SwapSectionModel, ZramDeviceModel,
};

/// Maximum characters for a truncated swap device path before appending `'…'`.
const MAX_SWAP_PATH_CHARS: usize = 26;

/// Tolerance in KiB when separating `/proc/meminfo` `SwapTotal` from ZRAM virtual capacity
/// when `/proc/swaps` is empty (Linux reserves a 4 KiB swap header page per device).
const ZRAM_SWAP_HEADER_SLACK_KIB: u64 = 64;

#[derive(Debug, Default)]
struct CollectedSwapTotals {
    swap_zram_total_kib: u64,
    swap_zram_used_kib: u64,
    disk_total_kib: u64,
    disk_used_kib: u64,
    disk_devices: Vec<DiskSwapDeviceModel>,
}

/// Builds per-device ZRAM models with `/proc/swaps` swap priority correlation.
pub(super) fn build_zram_models(
    mem: &MemorySnapshot,
    size_std: SizeStandard,
) -> Vec<ZramDeviceModel> {
    let active_zrams: Vec<&ZramSnapshot> = mem
        .zram_devices
        .iter()
        .filter(|z| {
            z.disksize_bytes > 0
                || z.orig_data_size_bytes > 0
                || z.compr_data_size_bytes > 0
                || z.mem_used_total_bytes > 0
                || correlate_zram_swap(&z.name, mem.zram_devices.len(), &mem.swap_devices).is_some()
        })
        .collect();

    if !active_zrams.is_empty() {
        let count = active_zrams.len();
        return active_zrams
            .into_iter()
            .map(|z| build_single_zram_model(z, count, &mem.swap_devices, size_std))
            .collect();
    }

    // Fallback: `/proc/swaps` lists a `SwapDeviceKind::Zram` entry even if sysfs `mm_stat` was unreadable.
    mem.swap_devices
        .iter()
        .filter(|s| s.kind == SwapDeviceKind::Zram && (s.size_kib > 0 || s.used_kib > 0))
        .map(|s| build_zram_fallback_model(s, size_std))
        .collect()
}

fn build_single_zram_model(
    z: &ZramSnapshot,
    zram_count: usize,
    swap_devices: &[SwapDeviceSnapshot],
    size_std: SizeStandard,
) -> ZramDeviceModel {
    let matched_swap = correlate_zram_swap(&z.name, zram_count, swap_devices);
    let disksize_bytes = if z.disksize_bytes > 0 {
        z.disksize_bytes
    } else {
        matched_swap.map_or(0, |s| s.size_kib.saturating_mul(1024))
    };
    let orig_bytes = if z.orig_data_size_bytes > 0 {
        z.orig_data_size_bytes
    } else {
        matched_swap.map_or(0, |s| s.used_kib.saturating_mul(1024))
    };
    let compression_ratio = z.compression_ratio().filter(|r| r.is_finite() && *r > 0.0);
    let is_idle = orig_bytes == 0 && z.compr_data_size_bytes == 0;
    let ratio_text = match compression_ratio {
        Some(r) => format_zram_ratio_exact(r),
        None if is_idle => fl!("tab-memory-status-idle"),
        None => String::from("--"),
    };
    let savings_bytes = z.savings_bytes();
    let priority = matched_swap.map(|s| s.priority);
    let priority_text =
        priority.map(|p| fl!("tab-memory-swap-priority-value", priority = p.to_string()));
    let algorithm = z
        .algorithm
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    ZramDeviceModel {
        name: z.name.clone(),
        algorithm,
        disksize_bytes,
        disksize_text: fmt_bytes_spaced(disksize_bytes, size_std, 1),
        uncompressed_bytes: orig_bytes,
        uncompressed_text: fmt_bytes_spaced(orig_bytes, size_std, 1),
        compressed_bytes: z.compr_data_size_bytes,
        compressed_text: fmt_bytes_spaced(z.compr_data_size_bytes, size_std, 1),
        allocator_ram_bytes: z.mem_used_total_bytes,
        allocator_ram_text: fmt_bytes_spaced(z.mem_used_total_bytes, size_std, 1),
        savings_bytes,
        savings_text: fmt_bytes_spaced(savings_bytes, size_std, 1),
        compression_ratio,
        ratio_text,
        is_idle,
        priority,
        priority_text,
    }
}

fn build_zram_fallback_model(s: &SwapDeviceSnapshot, size_std: SizeStandard) -> ZramDeviceModel {
    let name = s
        .path
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or("zram")
        .to_owned();
    let disksize_bytes = s.size_kib.saturating_mul(1024);
    let orig_bytes = s.used_kib.saturating_mul(1024);
    let is_idle = orig_bytes == 0;
    ZramDeviceModel {
        name,
        algorithm: None,
        disksize_bytes,
        disksize_text: fmt_bytes_spaced(disksize_bytes, size_std, 1),
        uncompressed_bytes: orig_bytes,
        uncompressed_text: fmt_bytes_spaced(orig_bytes, size_std, 1),
        compressed_bytes: 0,
        compressed_text: String::from("--"),
        allocator_ram_bytes: 0,
        allocator_ram_text: String::from("--"),
        savings_bytes: 0,
        savings_text: String::from("--"),
        compression_ratio: None,
        ratio_text: if is_idle {
            fl!("tab-memory-status-idle")
        } else {
            String::from("--")
        },
        is_idle,
        priority: Some(s.priority),
        priority_text: Some(fl!(
            "tab-memory-swap-priority-value",
            priority = s.priority.to_string(),
        )),
    }
}

fn collect_disk_swap_devices(
    mem: &MemorySnapshot,
    zram_devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
    config: &PulseConfig,
) -> CollectedSwapTotals {
    let size_std = config.units.size_standard;
    let mut totals = CollectedSwapTotals::default();

    for dev in &mem.swap_devices {
        if dev.kind == SwapDeviceKind::Zram {
            totals.swap_zram_total_kib = totals.swap_zram_total_kib.saturating_add(dev.size_kib);
            totals.swap_zram_used_kib = totals.swap_zram_used_kib.saturating_add(dev.used_kib);
        } else if dev.size_kib > 0 || dev.used_kib > 0 {
            let model = build_disk_swap_device_model(
                dev.path.clone(),
                swap_kind_label(dev.kind),
                dev.used_kib,
                dev.size_kib,
                Some(dev.priority),
                size_std,
                palette,
                config,
            );
            totals.disk_total_kib = totals.disk_total_kib.saturating_add(model.total_kib);
            totals.disk_used_kib = totals.disk_used_kib.saturating_add(model.used_kib);
            totals.disk_devices.push(model);
        }
    }

    if mem.swap_devices.is_empty() && mem.swap_total_kib > 0 {
        collect_meminfo_fallback_swap(mem, zram_devices, palette, config, &mut totals);
    }

    totals
}

#[allow(clippy::too_many_arguments)]
fn build_disk_swap_device_model(
    path: String,
    kind_label: String,
    used_kib: u64,
    total_kib: u64,
    priority: Option<i32>,
    size_std: SizeStandard,
    palette: &MemoryTabPalette,
    config: &PulseConfig,
) -> DiskSwapDeviceModel {
    let clamped_used = used_kib.min(total_kib);
    let usage_percent = percent_ratio_u64(clamped_used, total_kib);
    let severity = config.alerts.swap_usage.evaluate_high(usage_percent);
    let accent_color = swap_severity_color(severity, clamped_used == 0, palette);
    let path_display = truncate_ellipsis(&path, MAX_SWAP_PATH_CHARS);
    DiskSwapDeviceModel {
        path,
        path_display,
        kind_label,
        used_kib: clamped_used,
        total_kib,
        used_of_total_text: fmt_used_of_total_spaced(
            clamped_used.saturating_mul(1024),
            total_kib.saturating_mul(1024),
            size_std,
            1,
        ),
        usage_percent,
        usage_pct_text: fmt_percent(Some(usage_percent), 1).to_string(),
        priority,
        priority_text: priority
            .map(|p| fl!("tab-memory-swap-priority-value", priority = p.to_string())),
        severity,
        accent_color,
    }
}

fn sum_zram_kib(zram_devices: &[ZramDeviceModel]) -> (u64, u64) {
    zram_devices.iter().fold((0_u64, 0_u64), |(disk, orig), z| {
        (
            disk.saturating_add(z.disksize_bytes / 1024),
            orig.saturating_add(z.uncompressed_bytes / 1024),
        )
    })
}

fn collect_meminfo_fallback_swap(
    mem: &MemorySnapshot,
    zram_devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
    config: &PulseConfig,
    totals: &mut CollectedSwapTotals,
) {
    let has_zram = !zram_devices.is_empty();
    let (zram_disksize_kib, zram_orig_kib) = sum_zram_kib(zram_devices);

    let non_zram_total = if has_zram
        && zram_disksize_kib > 0
        && mem.swap_total_kib <= zram_disksize_kib.saturating_add(ZRAM_SWAP_HEADER_SLACK_KIB)
    {
        0
    } else if has_zram {
        mem.swap_total_kib.saturating_sub(zram_disksize_kib)
    } else {
        mem.swap_total_kib
    };

    if non_zram_total == 0 {
        return;
    }

    let non_zram_used = if has_zram {
        mem.swap_used_kib
            .saturating_sub(zram_orig_kib)
            .min(non_zram_total)
    } else {
        mem.swap_used_kib.min(non_zram_total)
    };

    let model = build_disk_swap_device_model(
        fl!("tab-memory-system-swap"),
        fl!("tab-memory-swap-kind-other"),
        non_zram_used,
        non_zram_total,
        None,
        config.units.size_standard,
        palette,
        config,
    );
    totals.disk_total_kib = model.total_kib;
    totals.disk_used_kib = model.used_kib;
    totals.disk_devices.push(model);
}

fn build_aggregate_swap_bar(
    has_zram: bool,
    has_disk_swap: bool,
    zram_used_kib: u64,
    disk_used_kib: u64,
    combined_total_kib: u64,
    disk_bar_fill: Rgba8,
    palette: &MemoryTabPalette,
) -> (Option<ThinProgressBarConfig>, bool) {
    if combined_total_kib == 0 {
        return (None, false);
    }
    if has_zram && has_disk_swap {
        let primary = unit_ratio_u64(zram_used_kib, combined_total_kib);
        let secondary =
            unit_ratio_u64(disk_used_kib, combined_total_kib).min((1.0_f32 - primary).max(0.0));
        (
            Some(ThinProgressBarConfig {
                ratio: primary,
                fill: palette.cache_arc,
                track: palette.free_track,
                secondary_ratio: Some(secondary),
                secondary_fill: Some(disk_bar_fill),
            }),
            true,
        )
    } else if has_zram {
        (
            Some(ThinProgressBarConfig::simple(
                unit_ratio_u64(zram_used_kib, combined_total_kib),
                palette.cache_arc,
                palette.free_track,
            )),
            false,
        )
    } else {
        (
            Some(ThinProgressBarConfig::simple(
                unit_ratio_u64(disk_used_kib, combined_total_kib),
                disk_bar_fill,
                palette.free_track,
            )),
            false,
        )
    }
}

fn classify_swap_card_header(
    has_disk_swap: bool,
    has_zram: bool,
    disk_used_kib: u64,
    overall_severity: AlertSeverity,
    palette: &MemoryTabPalette,
) -> (String, String, Rgba8, Option<String>) {
    match (has_disk_swap, has_zram) {
        (false, false) => (
            fl!("tab-memory-section-swap-and-zram"),
            fl!("tab-memory-swap-not-configured"),
            palette.secondary_text,
            Some(fl!("tab-memory-swap-empty-none")),
        ),
        (false, true) => (
            fl!("tab-memory-section-disk-swap"),
            fl!("tab-memory-swap-zram-only"),
            palette.cache_arc,
            Some(fl!("tab-memory-swap-empty-disk")),
        ),
        (true, _) => {
            let (badge_label, badge_color) = if disk_used_kib == 0 {
                (fl!("tab-memory-status-idle"), palette.ok_badge)
            } else {
                match overall_severity {
                    AlertSeverity::Normal => (fl!("common-active"), palette.used_arc),
                    AlertSeverity::Warn => (fl!("tab-memory-status-high"), palette.warn),
                    AlertSeverity::Critical => {
                        (fl!("tab-memory-status-critical"), palette.critical)
                    }
                }
            };
            (
                fl!("tab-memory-section-disk-swap"),
                badge_label,
                badge_color,
                None,
            )
        }
    }
}

pub(super) fn build_swap_section_model(
    mem: &MemorySnapshot,
    zram_devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
    config: &PulseConfig,
) -> SwapSectionModel {
    let size_std = config.units.size_standard;
    let has_zram = !zram_devices.is_empty();
    let totals = collect_disk_swap_devices(mem, zram_devices, palette, config);
    let (zram_disksize_kib, zram_orig_kib) = sum_zram_kib(zram_devices);

    let effective_zram_total_kib = if totals.swap_zram_total_kib > 0 {
        totals.swap_zram_total_kib
    } else {
        zram_disksize_kib
    };
    let effective_zram_used_kib = if zram_orig_kib > 0 {
        zram_orig_kib
    } else {
        totals.swap_zram_used_kib
    };

    let has_disk_swap = !totals.disk_devices.is_empty();
    let combined_total_kib = effective_zram_total_kib
        .saturating_add(totals.disk_total_kib)
        .max(if has_zram || has_disk_swap {
            mem.swap_total_kib
        } else {
            0
        });
    let combined_used_kib = effective_zram_used_kib
        .saturating_add(totals.disk_used_kib)
        .min(combined_total_kib);
    let combined_usage_percent = percent_ratio_u64(combined_used_kib, combined_total_kib);

    let overall_severity = if combined_total_kib > 0 {
        config
            .alerts
            .swap_usage
            .evaluate_high(combined_usage_percent)
    } else {
        AlertSeverity::Normal
    };
    let disk_severity = if totals.disk_total_kib > 0 {
        config.alerts.swap_usage.evaluate_high(percent_ratio_u64(
            totals.disk_used_kib,
            totals.disk_total_kib,
        ))
    } else {
        AlertSeverity::Normal
    };
    let effective_disk_severity = overall_severity.max(disk_severity);
    let disk_bar_fill = match effective_disk_severity {
        AlertSeverity::Normal => palette.used_arc,
        AlertSeverity::Warn => palette.warn,
        AlertSeverity::Critical => palette.critical,
    };

    let (aggregate_bar, aggregate_bar_stacked) = build_aggregate_swap_bar(
        has_zram,
        has_disk_swap,
        effective_zram_used_kib,
        totals.disk_used_kib,
        combined_total_kib,
        disk_bar_fill,
        palette,
    );
    let aggregate_readout = (combined_total_kib > 0).then(|| {
        format!(
            "{} ({})",
            fmt_used_of_total_spaced(
                combined_used_kib.saturating_mul(1024),
                combined_total_kib.saturating_mul(1024),
                size_std,
                1,
            ),
            fmt_percent(Some(combined_usage_percent), 1),
        )
    });
    let (card_title, header_badge_label, header_badge_color, empty_note) =
        classify_swap_card_header(
            has_disk_swap,
            has_zram,
            totals.disk_used_kib,
            effective_disk_severity,
            palette,
        );
    let layout = match (has_disk_swap, has_zram) {
        (false, false) => SwapLayout::NoSwap,
        (false, true) => SwapLayout::ZramOnly,
        (true, false) => SwapLayout::DiskOnly,
        (true, true) => SwapLayout::Hybrid,
    };

    SwapSectionModel {
        card_title,
        layout,
        combined_used_kib,
        combined_total_kib,
        combined_usage_percent,
        header_badge_label,
        header_badge_color,
        aggregate_readout,
        aggregate_bar,
        aggregate_bar_stacked,
        disk_devices: totals.disk_devices,
        empty_note,
    }
}

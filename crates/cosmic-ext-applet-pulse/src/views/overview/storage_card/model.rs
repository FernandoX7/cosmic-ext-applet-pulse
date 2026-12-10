// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction, SMART evaluation, I/O sparkline scaling, and a11y summary
//! for the Overview Storage Bento card.

use std::collections::HashSet;

use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, PresetSwatch, PulseConfig, ResolvedModuleColors,
    Rgba8, WCAG_AA, auto_adjust_contrast,
};
use pulse_telemetry::{
    DiskIoSnapshot, DiskKind, HistoryPoint, HwmonSnapshot, MountSnapshot, SmartHealthSnapshot,
    SmartProtocol,
};

use crate::fl;
use crate::format::{fmt_percent, fmt_storage_rate, fmt_temp};
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{MAX_OVERVIEW_MOUNT_BARS, SparklineSeries};
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, truncate_ellipsis,
};

use super::correlate::{
    DRIVE_TEMP_CRIT_C, DRIVE_TEMP_WARN_C, NVME_WEAR_SMART_WARN_PCT, correlate_mount,
    evaluate_drive_temp, find_hwmon_drive_temp_c, fmt_storage_capacity_pair,
    fmt_storage_size_adaptive, format_inline_io, pick_chip_drive_temp_c, sanitize_percent,
    sanitize_rate, truncate_mount_label,
};

/// Minimum auto-scale ceiling for the 60s storage I/O sparkline (`512 KiB/s`) so tiny
/// idle metadata flushes do not pin the graph to full height.
const IO_SPARKLINE_MIN_CEILING_BPS: f64 = 512.0 * 1024.0;

/// Maximum unmatched `UDisks2` SMART drive rows shown below mount bars (e.g. behind `/dev/mapper/*`).
const MAX_UNMATCHED_SMART_ROWS: usize = 2;

/// Maximum mount label length in characters before clean UTF-8 ellipsis truncation.
const MAX_MOUNT_LABEL_CHARS: usize = 20;

/// Maximum drive model length in characters before clean UTF-8 ellipsis truncation.
const MAX_DRIVE_MODEL_CHARS: usize = 24;

pub(super) fn flatpak_sandbox_note() -> String {
    fl!("overview-storage-flatpak-sandbox-note")
}

pub(super) fn mounts_unavailable_note() -> String {
    fl!("overview-storage-mounts-unavailable-note")
}

/// Unprivileged SMART health badge classification for a storage drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SmartBadgeState {
    Ok,
    Warn,
    Critical,
}

impl SmartBadgeState {
    pub(super) fn label(self) -> String {
        match self {
            Self::Ok => fl!("overview-storage-smart-ok"),
            Self::Warn | Self::Critical => fl!("overview-storage-smart-warn"),
        }
    }

    pub(super) const fn severity(self) -> AlertSeverity {
        match self {
            Self::Ok => AlertSeverity::Normal,
            Self::Warn => AlertSeverity::Warn,
            Self::Critical => AlertSeverity::Critical,
        }
    }
}

/// Resolved presentation model for one mounted filesystem row (`storage_mount_bars[cache_index]`).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MountRowModel {
    pub(super) cache_index: usize,
    pub(super) mount_point: String,
    pub(super) raw_mount_point: String,
    pub(super) device_tag: Option<String>,
    #[allow(dead_code)]
    pub(super) correlated_block_device: Option<String>,
    pub(super) read_only: bool,
    pub(super) usage_percent: f32,
    pub(super) ratio: f32,
    pub(super) capacity_text: String,
    pub(super) percent_text: String,
    pub(super) capacity_severity: AlertSeverity,
    pub(super) smart_badge: Option<SmartBadgeState>,
    #[allow(dead_code)]
    pub(super) temp_c: Option<f32>,
    pub(super) temp_text: Option<String>,
    pub(super) temp_severity: AlertSeverity,
    pub(super) wear_percent: Option<u8>,
    pub(super) wear_text: Option<String>,
    #[allow(dead_code)]
    pub(super) read_bps: Option<f64>,
    #[allow(dead_code)]
    pub(super) write_bps: Option<f64>,
    pub(super) io_text: Option<String>,
    pub(super) show_drive_details: bool,
}

/// Resolved presentation model for a `UDisks2` SMART / block drive row.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct DriveRowModel {
    pub(super) device_name: String,
    pub(super) model: Option<String>,
    pub(super) kind_tag: Option<&'static str>,
    pub(super) size_text: Option<String>,
    pub(super) smart_badge: Option<SmartBadgeState>,
    #[allow(dead_code)]
    pub(super) temp_c: Option<f32>,
    pub(super) temp_text: Option<String>,
    pub(super) temp_severity: AlertSeverity,
    pub(super) wear_percent: Option<u8>,
    pub(super) wear_text: Option<String>,
    #[allow(dead_code)]
    pub(super) read_bps: Option<f64>,
    #[allow(dead_code)]
    pub(super) write_bps: Option<f64>,
    pub(super) io_text: Option<String>,
}

/// Primary content section of the Overview Storage Bento card.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum StorageCardBody {
    Mounts {
        rows: Vec<MountRowModel>,
        unmatched_smart_drives: Vec<DriveRowModel>,
        hidden_mount_count: usize,
    },
    UdisksFallback {
        drives: Vec<DriveRowModel>,
        sandbox_note: String,
    },
    Empty {
        message: String,
        sandbox_note: Option<String>,
    },
}

/// Complete, pure, unit-testable view model for the Overview Storage Bento card.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct StorageCardModel {
    pub(super) aggregate_read_bps: f64,
    pub(super) aggregate_write_bps: f64,
    pub(super) header_read_text: String,
    pub(super) header_write_text: String,
    pub(super) overall_severity: AlertSeverity,
    #[allow(dead_code)]
    pub(super) threshold_input: Option<MetricThresholdInput>,
    pub(super) colors: ResolvedModuleColors,
    pub(super) icon_uses_threshold_spec: bool,
    pub(super) stroke_uses_threshold_spec: bool,
    pub(super) text_uses_threshold_spec: bool,
    pub(super) ok_color: Rgba8,
    pub(super) write_spark_color: Rgba8,
    pub(super) sparkline_read: Option<SparklineSeries>,
    pub(super) sparkline_write: Option<SparklineSeries>,
    pub(super) body: StorageCardBody,
    pub(super) a11y_name: String,
    pub(super) a11y_description: String,
}

pub(super) fn build_storage_card_model(
    ctx: &OverviewContext<'_>,
    in_flatpak: bool,
) -> StorageCardModel {
    let storage = &ctx.snapshot.storage;
    let hwmon = &ctx.snapshot.hwmon;
    let config = ctx.config;
    let size_std = config.units.size_standard;

    // Exclude virtual/stacked `dm-*` volumes when physical disks exist so Pop!_OS default
    // LUKS+LVM installations never triple-count aggregate R/W throughput.
    let has_physical = storage.disks.iter().any(|d| d.kind != DiskKind::Virtual);
    let (aggregate_read_bps, aggregate_write_bps) = storage
        .disks
        .iter()
        .filter(|d| !has_physical || d.kind != DiskKind::Virtual)
        .fold((0.0_f64, 0.0_f64), |(read_acc, write_acc), disk| {
            (
                read_acc + sanitize_rate(disk.read_bytes_per_sec),
                write_acc + sanitize_rate(disk.write_bytes_per_sec),
            )
        });

    let header_read_text = fmt_storage_rate('↓', aggregate_read_bps, size_std, 1).to_string();
    let header_write_text = fmt_storage_rate('↑', aggregate_write_bps, size_std, 1).to_string();

    let (overall_severity, threshold_input) = evaluate_storage_thresholds(ctx);
    let colors = ctx.module_colors(ModuleId::Storage, threshold_input);
    let (icon_uses_threshold_spec, stroke_uses_threshold_spec, text_uses_threshold_spec) =
        storage_threshold_override_flags(config);
    let ok_color = resolve_guarded_swatch(ctx, PresetSwatch::Ok, colors);
    let write_spark_color = resolve_guarded_swatch(ctx, PresetSwatch::Accent, colors);

    let (sparkline_read, sparkline_write) = build_io_sparkline_series(ctx.history_60s);

    let body = if storage.mounts.is_empty() {
        let fallback_drives = build_fallback_drives(&storage.disks, &storage.smart, hwmon, config);
        if fallback_drives.is_empty() {
            StorageCardBody::Empty {
                message: if in_flatpak {
                    fl!("overview-storage-empty-flatpak")
                } else {
                    fl!("overview-storage-empty")
                },
                sandbox_note: in_flatpak.then(flatpak_sandbox_note),
            }
        } else {
            StorageCardBody::UdisksFallback {
                drives: fallback_drives,
                sandbox_note: if in_flatpak {
                    flatpak_sandbox_note()
                } else {
                    mounts_unavailable_note()
                },
            }
        }
    } else {
        build_mounts_body(
            &storage.mounts,
            &storage.disks,
            &storage.smart,
            hwmon,
            config,
        )
    };

    let a11y_description = build_a11y_description(
        &header_read_text,
        &header_write_text,
        overall_severity,
        &body,
    );

    StorageCardModel {
        aggregate_read_bps,
        aggregate_write_bps,
        header_read_text,
        header_write_text,
        overall_severity,
        threshold_input,
        colors,
        icon_uses_threshold_spec,
        stroke_uses_threshold_spec,
        text_uses_threshold_spec,
        ok_color,
        write_spark_color,
        sparkline_read,
        sparkline_write,
        body,
        a11y_name: fl!("overview-storage-a11y-name"),
        a11y_description,
    }
}

fn storage_threshold_override_flags(config: &PulseConfig) -> (bool, bool, bool) {
    let merged = merged_module_override(&config.theme, ModuleId::Storage);
    (
        is_threshold_override(merged.icon.as_ref()),
        is_threshold_override(merged.graph_stroke.as_ref()),
        is_threshold_override(merged.primary_text.as_ref()),
    )
}

fn resolve_guarded_swatch(
    ctx: &OverviewContext<'_>,
    swatch: PresetSwatch,
    colors: ResolvedModuleColors,
) -> Rgba8 {
    let raw = ctx.resolver.palette().swatch(swatch);
    if !ctx.config.theme.contrast_guard_enabled {
        return raw;
    }
    let effective_bg = colors
        .pill_bg
        .alpha_blend_over(ctx.resolver.theme().bg_base);
    let min_ratio = f64::from(ctx.config.theme.effective_min_contrast_ratio()).min(WCAG_AA);
    auto_adjust_contrast(raw, effective_bg, min_ratio)
}

fn compare_unmatched_smart_desc(
    a: &(AlertSeverity, usize),
    b: &(AlertSeverity, usize),
) -> std::cmp::Ordering {
    b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1))
}

fn build_mounts_body(
    mounts: &[MountSnapshot],
    disks: &[DiskIoSnapshot],
    smart_list: &[SmartHealthSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> StorageCardBody {
    let mut seen_detail_keys: HashSet<String> = HashSet::new();
    let mut claimed_smart_indices: HashSet<usize> = HashSet::new();
    let mut rows = Vec::with_capacity(mounts.len().min(MAX_OVERVIEW_MOUNT_BARS));

    for (idx, mount) in mounts.iter().take(MAX_OVERVIEW_MOUNT_BARS).enumerate() {
        let corr = correlate_mount(mount, disks, smart_list, hwmon, config);

        if let Some(smart_idx) = corr.smart_index {
            claimed_smart_indices.insert(smart_idx);
        }

        let detail_key = corr
            .smart_index
            .map(|i| format!("smart:{i}"))
            .or_else(|| corr.block_device.as_ref().map(|b| format!("dev:{b}")));

        let show_drive_details = match detail_key {
            Some(key) => seen_detail_keys.insert(key),
            None => false,
        };

        let usage_percent = sanitize_percent(mount.usage_percent);
        let ratio = (usage_percent / 100.0).clamp(0.0, 1.0);
        let capacity_severity = config.alerts.disk_usage.evaluate_high(usage_percent);

        let smart_snap = corr.smart_index.and_then(|i| smart_list.get(i));
        let smart_badge = smart_snap.and_then(evaluate_smart_badge);
        let temp_severity = corr
            .temp_c
            .map_or(AlertSeverity::Normal, evaluate_drive_temp);
        let temp_text = corr
            .temp_c
            .map(|c| fmt_temp(Some(c), config.units.temp, 0).to_string());
        let wear_percent = smart_snap.and_then(|s| s.percentage_used);
        let wear_text = wear_percent.map(|pct| fl!("overview-storage-wear", percent = pct));

        let (read_bps, write_bps, io_text) = match corr.disk {
            Some(disk) => {
                let r = sanitize_rate(disk.read_bytes_per_sec);
                let w = sanitize_rate(disk.write_bytes_per_sec);
                (
                    Some(r),
                    Some(w),
                    Some(format_inline_io(r, w, config.units.size_standard)),
                )
            }
            None => (None, None, None),
        };

        rows.push(MountRowModel {
            cache_index: idx,
            mount_point: truncate_mount_label(&mount.mount_point, MAX_MOUNT_LABEL_CHARS),
            raw_mount_point: mount.mount_point.clone(),
            device_tag: corr.display_device_tag,
            correlated_block_device: corr.block_device,
            read_only: mount.read_only,
            usage_percent,
            ratio,
            capacity_text: fmt_storage_capacity_pair(
                mount.used_bytes,
                mount.total_bytes,
                config.units.size_standard,
            ),
            percent_text: fmt_percent(Some(usage_percent), 0).to_string(),
            capacity_severity,
            smart_badge,
            temp_c: corr.temp_c,
            temp_text,
            temp_severity,
            wear_percent,
            wear_text,
            read_bps,
            write_bps,
            io_text,
            show_drive_details,
        });
    }

    let mut unmatched_candidates: Vec<(AlertSeverity, usize)> = smart_list
        .iter()
        .enumerate()
        .filter(|(idx, _)| !claimed_smart_indices.contains(idx))
        .map(|(idx, s)| {
            let sev =
                evaluate_smart_badge(s).map_or(AlertSeverity::Normal, SmartBadgeState::severity);
            (sev, idx)
        })
        .collect();
    unmatched_candidates.sort_unstable_by(compare_unmatched_smart_desc);

    let unmatched_smart_drives: Vec<DriveRowModel> = unmatched_candidates
        .into_iter()
        .take(MAX_UNMATCHED_SMART_ROWS)
        .filter_map(|(_, idx)| smart_list.get(idx))
        .map(|smart| build_drive_row_from_smart(smart, disks, hwmon, config))
        .collect();

    let hidden_mount_count = mounts.len().saturating_sub(MAX_OVERVIEW_MOUNT_BARS);

    StorageCardBody::Mounts {
        rows,
        unmatched_smart_drives,
        hidden_mount_count,
    }
}

fn build_fallback_drives(
    disks: &[DiskIoSnapshot],
    smart_list: &[SmartHealthSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> Vec<DriveRowModel> {
    let mut drives = Vec::with_capacity(MAX_OVERVIEW_MOUNT_BARS);
    let mut seen_disk_names: HashSet<String> = HashSet::new();

    for smart in smart_list {
        if drives.len() >= MAX_OVERVIEW_MOUNT_BARS {
            break;
        }
        if !smart.device_name.is_empty() {
            seen_disk_names.insert(smart.device_name.clone());
        }
        drives.push(build_drive_row_from_smart(smart, disks, hwmon, config));
    }

    for disk in disks {
        if drives.len() >= MAX_OVERVIEW_MOUNT_BARS {
            break;
        }
        if disk.kind == DiskKind::Virtual || seen_disk_names.contains(&disk.name) {
            continue;
        }
        seen_disk_names.insert(disk.name.clone());
        drives.push(build_drive_row_from_disk(disk, hwmon, config));
    }

    if drives.is_empty() {
        for disk in disks.iter().take(MAX_OVERVIEW_MOUNT_BARS) {
            drives.push(build_drive_row_from_disk(disk, hwmon, config));
        }
    }

    drives
}

fn build_drive_row_from_smart(
    smart: &SmartHealthSnapshot,
    disks: &[DiskIoSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> DriveRowModel {
    let disk = (!smart.device_name.is_empty())
        .then(|| disks.iter().find(|d| d.name == smart.device_name))
        .flatten();

    let temp_c = smart
        .temperature_celsius
        .filter(|t| t.is_finite())
        .or_else(|| {
            (!smart.device_name.is_empty())
                .then(|| find_hwmon_drive_temp_c(hwmon, &smart.device_name, config))
                .flatten()
        });

    let display_name = if !smart.device_name.is_empty() {
        smart.device_name.clone()
    } else if let Some(ref model_name) = smart.model {
        truncate_ellipsis(model_name, MAX_DRIVE_MODEL_CHARS)
    } else {
        smart
            .drive_path
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .map_or_else(
                || fl!("overview-storage-fallback-drive"),
                |s| truncate_ellipsis(s, 18),
            )
    };

    let model = if smart.device_name.is_empty() {
        None
    } else {
        smart
            .model
            .as_deref()
            .or_else(|| disk.and_then(|d| d.model.as_deref()))
            .map(|m| truncate_ellipsis(m.trim(), MAX_DRIVE_MODEL_CHARS))
            .filter(|m| !m.is_empty())
    };

    let kind_tag = match smart.protocol {
        SmartProtocol::Nvme => Some("NVMe"),
        SmartProtocol::Ata => disk.map_or(Some("ATA"), |d| disk_kind_tag(d.kind)),
        SmartProtocol::Unknown => disk.and_then(|d| disk_kind_tag(d.kind)),
    };

    let size_text = disk
        .filter(|d| d.size_bytes > 0)
        .map(|d| fmt_storage_size_adaptive(d.size_bytes, config.units.size_standard));

    let (read_bps, write_bps, io_text) = match disk {
        Some(d) => {
            let r = sanitize_rate(d.read_bytes_per_sec);
            let w = sanitize_rate(d.write_bytes_per_sec);
            (
                Some(r),
                Some(w),
                Some(format_inline_io(r, w, config.units.size_standard)),
            )
        }
        None => (None, None, None),
    };

    let temp_severity = temp_c.map_or(AlertSeverity::Normal, evaluate_drive_temp);

    DriveRowModel {
        device_name: display_name,
        model,
        kind_tag,
        size_text,
        smart_badge: evaluate_smart_badge(smart),
        temp_c,
        temp_text: temp_c.map(|c| fmt_temp(Some(c), config.units.temp, 0).to_string()),
        temp_severity,
        wear_percent: smart.percentage_used,
        wear_text: smart
            .percentage_used
            .map(|pct| fl!("overview-storage-wear", percent = pct)),
        read_bps,
        write_bps,
        io_text,
    }
}

fn build_drive_row_from_disk(
    disk: &DiskIoSnapshot,
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> DriveRowModel {
    let temp_c = find_hwmon_drive_temp_c(hwmon, &disk.name, config);
    let temp_severity = temp_c.map_or(AlertSeverity::Normal, evaluate_drive_temp);
    let r = sanitize_rate(disk.read_bytes_per_sec);
    let w = sanitize_rate(disk.write_bytes_per_sec);

    DriveRowModel {
        device_name: disk.name.clone(),
        model: disk
            .model
            .as_deref()
            .map(|m| truncate_ellipsis(m.trim(), MAX_DRIVE_MODEL_CHARS))
            .filter(|m| !m.is_empty()),
        kind_tag: disk_kind_tag(disk.kind),
        size_text: (disk.size_bytes > 0)
            .then(|| fmt_storage_size_adaptive(disk.size_bytes, config.units.size_standard)),
        smart_badge: None,
        temp_c,
        temp_text: temp_c.map(|c| fmt_temp(Some(c), config.units.temp, 0).to_string()),
        temp_severity,
        wear_percent: None,
        wear_text: None,
        read_bps: Some(r),
        write_bps: Some(w),
        io_text: Some(format_inline_io(r, w, config.units.size_standard)),
    }
}

const fn disk_kind_tag(kind: DiskKind) -> Option<&'static str> {
    match kind {
        DiskKind::Nvme => Some("NVMe"),
        DiskKind::Ssd => Some("SSD"),
        DiskKind::Hdd => Some("HDD"),
        DiskKind::Virtual => Some("DM"),
        DiskKind::Other => None,
    }
}

pub(super) fn evaluate_smart_badge(smart: &SmartHealthSnapshot) -> Option<SmartBadgeState> {
    let spare_depleted = match (smart.available_spare_percent, smart.spare_threshold_percent) {
        (Some(avail), Some(thresh)) if thresh > 0 => avail <= thresh,
        _ => false,
    };

    if smart.healthy == Some(false) || !smart.critical_warnings.is_empty() || spare_depleted {
        return Some(SmartBadgeState::Critical);
    }

    let has_media_errors = smart.media_errors.is_some_and(|n| n > 0);
    let has_bad_sectors = smart.bad_sectors.is_some_and(|n| n > 0);
    let high_wear = smart
        .percentage_used
        .is_some_and(|pct| pct >= NVME_WEAR_SMART_WARN_PCT);

    if has_media_errors || has_bad_sectors || high_wear {
        return Some(SmartBadgeState::Warn);
    }

    (smart.healthy == Some(true)).then_some(SmartBadgeState::Ok)
}

fn evaluate_storage_thresholds(
    ctx: &OverviewContext<'_>,
) -> (AlertSeverity, Option<MetricThresholdInput>) {
    let storage = &ctx.snapshot.storage;
    let hwmon = &ctx.snapshot.hwmon;
    let disk_thresh = ctx.config.alerts.disk_usage;

    let max_mount_pct = storage
        .mounts
        .iter()
        .map(|m| sanitize_percent(m.usage_percent))
        .reduce(f32::max);
    let capacity_sev =
        max_mount_pct.map_or(AlertSeverity::Normal, |pct| disk_thresh.evaluate_high(pct));

    let smart_sev = storage
        .smart
        .iter()
        .filter_map(evaluate_smart_badge)
        .map(SmartBadgeState::severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);

    let max_smart_temp = storage
        .smart
        .iter()
        .filter_map(|s| s.temperature_celsius)
        .filter(|t| t.is_finite())
        .reduce(f32::max);

    let max_hwmon_drive_temp = hwmon
        .chips
        .iter()
        .filter(|c| c.chip_name == "nvme" || c.chip_name == "drivetemp")
        .filter_map(|c| pick_chip_drive_temp_c(c, ctx.config))
        .reduce(f32::max);

    let max_drive_temp = match (max_smart_temp, max_hwmon_drive_temp) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let temp_sev = max_drive_temp.map_or(AlertSeverity::Normal, evaluate_drive_temp);

    let overall = capacity_sev.max(smart_sev).max(temp_sev);

    let metric_input = if smart_sev != AlertSeverity::Normal
        && smart_sev >= capacity_sev
        && smart_sev >= temp_sev
    {
        let synthetic = if smart_sev == AlertSeverity::Critical {
            100.0
        } else {
            90.0
        };
        Some(MetricThresholdInput::new(synthetic, 85.0, 95.0))
    } else if temp_sev != AlertSeverity::Normal && temp_sev >= capacity_sev {
        max_drive_temp.map(|t| MetricThresholdInput::new(t, DRIVE_TEMP_WARN_C, DRIVE_TEMP_CRIT_C))
    } else {
        max_mount_pct
            .map(|pct| MetricThresholdInput::new(pct, disk_thresh.warn, disk_thresh.critical))
    };

    (overall, metric_input)
}

fn build_io_sparkline_series(
    history_60s: &[HistoryPoint],
) -> (Option<SparklineSeries>, Option<SparklineSeries>) {
    if history_60s.is_empty() {
        return (None, None);
    }

    let mut ceiling = IO_SPARKLINE_MIN_CEILING_BPS;
    let mut has_write = false;
    for pt in history_60s {
        let r = sanitize_rate(pt.disk_read_bytes_per_sec);
        let w = sanitize_rate(pt.disk_write_bytes_per_sec);
        if r > ceiling {
            ceiling = r;
        }
        if w > ceiling {
            ceiling = w;
        }
        if w > 0.0 {
            has_write = true;
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    let ceiling_f32 = ceiling as f32;
    let read_series = SparklineSeries::from_iter_normalized(
        history_60s.iter().map(|pt| {
            #[allow(clippy::cast_possible_truncation)]
            {
                sanitize_rate(pt.disk_read_bytes_per_sec) as f32
            }
        }),
        ceiling_f32,
    );

    let write_series = has_write.then(|| {
        SparklineSeries::from_iter_normalized(
            history_60s.iter().map(|pt| {
                #[allow(clippy::cast_possible_truncation)]
                {
                    sanitize_rate(pt.disk_write_bytes_per_sec) as f32
                }
            }),
            ceiling_f32,
        )
    });

    (Some(read_series), write_series)
}

fn build_a11y_description(
    read_text: &str,
    write_text: &str,
    severity: AlertSeverity,
    body: &StorageCardBody,
) -> String {
    let status_note = match severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(fl!("overview-storage-a11y-warn")),
        AlertSeverity::Critical => Some(fl!("overview-storage-a11y-critical")),
    };

    let mut parts = Vec::with_capacity(5);
    match body {
        StorageCardBody::Mounts {
            rows,
            hidden_mount_count,
            ..
        } => {
            parts.push(fl!(
                "overview-storage-a11y-io",
                read = read_text,
                write = write_text
            ));
            let total_mounts = rows.len() + *hidden_mount_count;
            if let Some(top) = rows
                .iter()
                .max_by(|a, b| a.usage_percent.total_cmp(&b.usage_percent))
            {
                parts.push(fl!(
                    "overview-storage-a11y-mounts-peak",
                    count = total_mounts,
                    percent = top.percent_text.as_str(),
                    mount = top.raw_mount_point.as_str()
                ));
            }
            if let Some(note) = status_note {
                parts.push(note);
            }
        }
        StorageCardBody::UdisksFallback {
            drives,
            sandbox_note,
        } => {
            parts.push(fl!(
                "overview-storage-a11y-io",
                read = read_text,
                write = write_text
            ));
            parts.push(fl!(
                "overview-storage-a11y-udisks-drives",
                count = drives.len()
            ));
            parts.push(fl!(
                "overview-storage-a11y-note",
                note = sandbox_note.as_str()
            ));
            if let Some(note) = status_note {
                parts.push(note);
            }
        }
        StorageCardBody::Empty {
            message,
            sandbox_note,
        } => {
            parts.push(fl!("overview-storage-a11y-note", note = message.as_str()));
            if let Some(note) = sandbox_note {
                parts.push(fl!("overview-storage-a11y-note", note = note.as_str()));
            }
        }
    }
    parts.push(fl!("overview-storage-a11y-open-tab"));
    parts.join(" ")
}

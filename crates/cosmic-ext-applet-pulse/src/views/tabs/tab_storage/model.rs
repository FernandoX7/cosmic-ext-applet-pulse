// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction and SMART/mount health classification for the Storage detail tab.

use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, PresetSwatch, PulseConfig, ResolvedModuleColors,
    Rgba8, SizeStandard,
};
use pulse_telemetry::{
    DiskIoSnapshot, DiskKind, HwmonSnapshot, MountSnapshot, SmartHealthSnapshot, SmartProtocol,
};

use crate::fl;
use crate::format::{fmt_percent, fmt_temp};
use crate::views::overview::storage_card::{
    NVME_WEAR_CRIT_PCT, NVME_WEAR_SMART_WARN_PCT, NVME_WEAR_TEXT_WARN_PCT, evaluate_drive_temp,
    find_hwmon_drive_temp_c, fmt_storage_capacity_pair, fmt_storage_size_adaptive,
    sanitize_percent, sanitize_rate, truncate_mount_label,
};
use crate::views::tabs::{TabContext, truncate_ellipsis};
use crate::widgets::charts::{
    MAX_TAB_STORAGE_MOUNT_BARS, MAX_TAB_STORAGE_SPARKLINES, SparklineSeries,
};
use crate::widgets::primitives::{is_threshold_override, merged_module_override};

use super::format::{
    disk_kind_tag, format_data_volume, format_data_written, format_disk_rate_labeled,
    format_iops_and_busy, format_power_on_hours, format_smart_cache_status, format_u64_grouped,
};

/// `NVMe` available spare percentage at or below which SMART escalates to `SMART WARN`.
const NVME_AVAIL_SPARE_WARN_PCT: u8 = 10;

/// `NVMe` available spare percentage at or below which metric text highlights amber.
const NVME_AVAIL_SPARE_TEXT_WARN_PCT: u8 = 20;

/// Minimum auto-scale ceiling (`512 KiB/s`) for per-device R/W sparklines so tiny
/// idle metadata flushes never pin the sparkline curve to full height.
const IO_SPARKLINE_MIN_CEILING_BPS: f64 = 512.0 * 1024.0;

/// Maximum title characters when falling back to drive model/path on SMART drive header rows.
const MAX_SMART_TITLE_CHARS: usize = 26;

/// Maximum drive model characters on SMART drive subtitle lines before UTF-8 ellipsis truncation.
const MAX_SMART_MODEL_CHARS: usize = 36;

/// Maximum drive model characters on compact Block I/O header rows before UTF-8 ellipsis truncation.
const MAX_IO_MODEL_CHARS: usize = 20;

/// Maximum mount point characters before clean `…/leaf` truncation.
const MAX_MOUNT_LABEL_CHARS: usize = 22;

/// Maximum backing device characters on mount metadata sub-lines.
const MAX_MOUNT_DEVICE_CHARS: usize = 26;

/// Maximum characters for rendered `critical_warnings` diagnostic text.
const MAX_WARNING_TEXT_CHARS: usize = 56;

/// Semantic health badge state for a `UDisks2` SMART drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SmartBadgeState {
    /// Drive passed SMART checks with no warnings, errors, or critical wear.
    Ok,
    /// Drive reported media errors, ATA bad sectors, or high `NVMe` endurance wear (`>= 90%`).
    Warn,
    /// Drive reported failing health, critical warning flags, or depleted spare capacity (`<= 10%`).
    Critical,
    /// SMART health boolean not reported (e.g., ATA SMART disabled) with no active fault counters.
    Unknown,
}

impl SmartBadgeState {
    pub(super) fn label(self) -> String {
        match self {
            Self::Ok => fl!("tab-storage-smart-badge-ok"),
            Self::Warn | Self::Critical => fl!("tab-storage-smart-badge-warn"),
            Self::Unknown => fl!("tab-storage-smart-badge-na"),
        }
    }

    pub(super) const fn severity(self) -> AlertSeverity {
        match self {
            Self::Ok | Self::Unknown => AlertSeverity::Normal,
            Self::Warn => AlertSeverity::Warn,
            Self::Critical => AlertSeverity::Critical,
        }
    }
}

/// Semantic highlight tone for individual SMART diagnostic metric cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MetricTone {
    Normal,
    Warn,
    Critical,
}

/// Single key-value diagnostic metric rendered inside a drive's 2-column SMART grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SmartMetricCell {
    pub(super) label: String,
    pub(super) value: String,
    pub(super) tone: MetricTone,
}

/// Pure presentation model for one drive in the `UDisks2` SMART Diagnostics section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SmartDriveModel {
    pub(super) title: String,
    pub(super) subtitle: Option<String>,
    pub(super) protocol_tag: Option<String>,
    pub(super) badge: SmartBadgeState,
    pub(super) metrics: Vec<SmartMetricCell>,
    pub(super) warnings_text: Option<String>,
    pub(super) overall_severity: AlertSeverity,
}

/// Pure presentation model for the `UDisks2` SMART Diagnostics section card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SmartSectionModel {
    pub(super) cache_status_text: String,
    pub(super) refresh_label: String,
    pub(super) refresh_disabled: bool,
    pub(super) overall_severity: AlertSeverity,
    pub(super) drives: Vec<SmartDriveModel>,
    pub(super) empty_message: String,
    /// `true` when all discovered disks are virtual (e.g. VM `VirtIO`) and zero SMART entries exist,
    /// allowing the tab to collapse the SMART header into a quiet 1-line note.
    pub(super) virtual_only_disks: bool,
}

/// Pure presentation model for one block device in the Live Block I/O section.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct DiskThroughputModel {
    pub(super) name: String,
    pub(super) model: Option<String>,
    pub(super) kind_tag: Option<String>,
    pub(super) capacity_text: Option<String>,
    pub(super) read_bps: f64,
    pub(super) write_bps: f64,
    pub(super) read_text: String,
    pub(super) write_text: String,
    pub(super) iops_busy_text: Option<String>,
    pub(super) busy_severity: AlertSeverity,
    pub(super) sparkline_cache_index: Option<usize>,
    pub(super) read_series: SparklineSeries,
    pub(super) write_series: SparklineSeries,
    pub(super) has_write_activity: bool,
}

/// Pure presentation model for the Live Per-Device Block I/O Throughput section.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ThroughputSectionModel {
    pub(super) aggregate_read_bps: f64,
    pub(super) aggregate_write_bps: f64,
    pub(super) header_read_text: String,
    pub(super) header_write_text: String,
    pub(super) disks: Vec<DiskThroughputModel>,
}

/// Pure presentation model for one mounted filesystem capacity row.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MountRowModel {
    pub(super) bar_cache_index: Option<usize>,
    pub(super) mount_point: String,
    pub(super) device_fs_text: Option<String>,
    pub(super) free_text: Option<String>,
    pub(super) read_only: bool,
    pub(super) usage_percent: f32,
    pub(super) ratio: f32,
    pub(super) capacity_text: String,
    pub(super) percent_text: String,
    pub(super) severity: AlertSeverity,
}

/// Pure presentation model for the Mounted Filesystems section card.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MountsSectionModel {
    pub(super) show_section: bool,
    pub(super) overall_severity: AlertSeverity,
    pub(super) rows: Vec<MountRowModel>,
}

/// Flags noting whether user theme overrides configure per-mount dynamic `ColorSpec::Threshold`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ThresholdOverrideFlags {
    pub(super) stroke: bool,
    pub(super) text: bool,
}

/// Complete, pure, unit-testable view model for the Storage detail tab.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct StorageTabModel {
    pub(super) colors: ResolvedModuleColors,
    pub(super) ok_color: Rgba8,
    pub(super) write_spark_color: Rgba8,
    pub(super) threshold_overrides: ThresholdOverrideFlags,
    pub(super) show_flatpak_banner: bool,
    pub(super) smart: SmartSectionModel,
    pub(super) throughput: ThroughputSectionModel,
    pub(super) mounts: MountsSectionModel,
    pub(super) show_empty_devices_card: bool,
}

pub(super) fn build_storage_tab_model(
    ctx: &TabContext<'_>,
    smart_age_secs: Option<u64>,
) -> StorageTabModel {
    let storage = &ctx.snapshot.storage;
    let hwmon = &ctx.snapshot.hwmon;
    let config = ctx.config;

    let smart = build_smart_section_model(
        &storage.smart,
        &storage.disks,
        hwmon,
        config,
        smart_age_secs,
        ctx.ui_state.smart_refreshing,
    );
    let throughput = build_throughput_section_model(&storage.disks, ctx);
    let mounts = build_mounts_section_model(
        &storage.mounts,
        &storage.disks,
        config,
        ctx.in_flatpak,
        !storage.disks.is_empty() || !storage.smart.is_empty(),
    );

    let threshold_input = compute_storage_threshold_input(
        &storage.mounts,
        smart.overall_severity,
        mounts.overall_severity,
        config,
    );
    let colors = ctx.module_colors(ModuleId::Storage, threshold_input);
    let threshold_overrides = storage_threshold_override_flags(config);
    let ok_color = ctx.guarded_swatch(PresetSwatch::Ok);
    let write_spark_color = ctx.guarded_swatch(PresetSwatch::Accent);

    let show_empty_devices_card = !ctx.in_flatpak
        && storage.smart.is_empty()
        && throughput.disks.is_empty()
        && mounts.rows.is_empty();

    StorageTabModel {
        colors,
        ok_color,
        write_spark_color,
        threshold_overrides,
        show_flatpak_banner: ctx.in_flatpak,
        smart,
        throughput,
        mounts,
        show_empty_devices_card,
    }
}

fn build_smart_section_model(
    smart_list: &[SmartHealthSnapshot],
    disks: &[DiskIoSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
    smart_age_secs: Option<u64>,
    smart_refreshing: bool,
) -> SmartSectionModel {
    let ttl_secs = config.effective_smart_cache_secs();
    let cache_status_text = format_smart_cache_status(ttl_secs, smart_age_secs);
    let drives: Vec<SmartDriveModel> = smart_list
        .iter()
        .map(|s| build_smart_drive_model(s, disks, hwmon, config))
        .collect();
    let overall_severity = drives
        .iter()
        .map(|d| d.overall_severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);

    let virtual_only_disks =
        drives.is_empty() && !disks.is_empty() && disks.iter().all(|d| d.kind == DiskKind::Virtual);

    SmartSectionModel {
        cache_status_text,
        refresh_label: if smart_refreshing {
            fl!("tab-storage-refreshing")
        } else {
            fl!("common-refresh")
        },
        refresh_disabled: smart_refreshing,
        overall_severity,
        drives,
        empty_message: if smart_refreshing {
            fl!("tab-storage-smart-refreshing-msg")
        } else if virtual_only_disks {
            fl!("tab-storage-smart-virtual-note")
        } else {
            fl!("tab-storage-smart-empty")
        },
        virtual_only_disks,
    }
}

fn build_smart_drive_model(
    smart: &SmartHealthSnapshot,
    disks: &[DiskIoSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> SmartDriveModel {
    let disk = (!smart.device_name.is_empty())
        .then(|| disks.iter().find(|d| d.name == smart.device_name))
        .flatten();

    let title = if !smart.device_name.is_empty() {
        smart.device_name.clone()
    } else if let Some(ref model) = smart.model
        && !model.trim().is_empty()
    {
        truncate_ellipsis(model.trim(), MAX_SMART_TITLE_CHARS)
    } else {
        smart
            .drive_path
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .map_or_else(
                || fl!("tab-storage-drive-fallback"),
                |s| truncate_ellipsis(s, 22),
            )
    };

    let model_text = if smart.device_name.is_empty() {
        None
    } else {
        smart
            .model
            .as_deref()
            .or_else(|| disk.and_then(|d| d.model.as_deref()))
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .map(|m| truncate_ellipsis(m, MAX_SMART_MODEL_CHARS))
    };

    let size_text = disk
        .filter(|d| d.size_bytes > 0)
        .map(|d| fmt_storage_size_adaptive(d.size_bytes, config.units.size_standard));

    let subtitle = match (model_text, size_text) {
        (Some(m), Some(sz)) => Some(format!("{m} · {sz}")),
        (Some(m), None) => Some(m),
        (None, Some(sz)) => Some(sz),
        (None, None) => None,
    };

    let protocol_tag = match smart.protocol {
        SmartProtocol::Nvme => Some(fl!("tab-storage-tag-nvme")),
        SmartProtocol::Ata => Some(fl!("tab-storage-tag-ata")),
        SmartProtocol::Unknown => None,
    };

    let badge = evaluate_smart_badge(smart);

    let temp_c = smart
        .temperature_celsius
        .filter(|t| t.is_finite())
        .or_else(|| {
            (!smart.device_name.is_empty())
                .then(|| find_hwmon_drive_temp_c(hwmon, &smart.device_name, config))
                .flatten()
        });
    let temp_severity = temp_c.map_or(AlertSeverity::Normal, evaluate_drive_temp);

    let metrics = build_smart_metrics(smart, temp_c, temp_severity, config);

    let warnings_text = {
        let joined: Vec<&str> = smart
            .critical_warnings
            .iter()
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        (!joined.is_empty()).then(|| truncate_ellipsis(&joined.join(", "), MAX_WARNING_TEXT_CHARS))
    };

    let overall_severity = badge.severity().max(temp_severity);

    SmartDriveModel {
        title,
        subtitle,
        protocol_tag,
        badge,
        metrics,
        warnings_text,
        overall_severity,
    }
}

fn build_smart_metrics(
    smart: &SmartHealthSnapshot,
    temp_c: Option<f32>,
    temp_severity: AlertSeverity,
    config: &PulseConfig,
) -> Vec<SmartMetricCell> {
    let mut metrics = Vec::with_capacity(8);
    let size_std = config.units.size_standard;

    if let Some(c) = temp_c {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-temp"),
            value: fmt_temp(Some(c), config.units.temp, 0).to_string(),
            tone: severity_to_tone(temp_severity),
        });
    }

    match smart.protocol {
        SmartProtocol::Nvme => push_nvme_smart_metrics(smart, size_std, &mut metrics),
        SmartProtocol::Ata => push_ata_smart_metrics(smart, &mut metrics),
        SmartProtocol::Unknown => push_unknown_smart_metrics(smart, &mut metrics),
    }

    metrics
}

fn push_nvme_smart_metrics(
    smart: &SmartHealthSnapshot,
    size_std: SizeStandard,
    metrics: &mut Vec<SmartMetricCell>,
) {
    if let Some(wear) = smart.percentage_used {
        let tone = if wear >= NVME_WEAR_CRIT_PCT {
            MetricTone::Critical
        } else if wear >= NVME_WEAR_TEXT_WARN_PCT {
            MetricTone::Warn
        } else {
            MetricTone::Normal
        };
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-wear"),
            value: format!("{wear}%"),
            tone,
        });
    }

    if let Some(avail) = smart.available_spare_percent {
        let below_thresh = smart
            .spare_threshold_percent
            .is_some_and(|t| t > 0 && avail <= t);
        let tone = if avail <= NVME_AVAIL_SPARE_WARN_PCT || below_thresh {
            MetricTone::Critical
        } else if avail <= NVME_AVAIL_SPARE_TEXT_WARN_PCT {
            MetricTone::Warn
        } else {
            MetricTone::Normal
        };
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-avail-spare"),
            value: format!("{avail}%"),
            tone,
        });
    }

    if let Some(written) = smart.total_data_written_bytes {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-data-written"),
            value: format_data_written(written, size_std),
            tone: MetricTone::Normal,
        });
    }

    if let Some(hours) = smart.power_on_hours {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-on"),
            value: format_power_on_hours(hours),
            tone: MetricTone::Normal,
        });
    }

    if let Some(errors) = smart.media_errors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-media-errors"),
            value: format_u64_grouped(errors),
            tone: if errors > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(read_bytes) = smart.total_data_read_bytes {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-data-read"),
            value: format_data_volume(read_bytes, size_std),
            tone: MetricTone::Normal,
        });
    }

    if let Some(unsafe_off) = smart.unsafe_shutdowns {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-unsafe-off"),
            value: format_u64_grouped(unsafe_off),
            tone: MetricTone::Normal,
        });
    }

    if let Some(cycles) = smart.power_cycles {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-cycles"),
            value: format_u64_grouped(cycles),
            tone: MetricTone::Normal,
        });
    }
}

fn push_ata_smart_metrics(smart: &SmartHealthSnapshot, metrics: &mut Vec<SmartMetricCell>) {
    if let Some(hours) = smart.power_on_hours {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-on"),
            value: format_power_on_hours(hours),
            tone: MetricTone::Normal,
        });
    }

    if let Some(bad) = smart.bad_sectors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-bad-sectors"),
            value: format_u64_grouped(bad),
            tone: if bad > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(cycles) = smart.power_cycles {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-cycles"),
            value: format_u64_grouped(cycles),
            tone: MetricTone::Normal,
        });
    }
}

fn push_unknown_smart_metrics(smart: &SmartHealthSnapshot, metrics: &mut Vec<SmartMetricCell>) {
    if let Some(hours) = smart.power_on_hours {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-on"),
            value: format_power_on_hours(hours),
            tone: MetricTone::Normal,
        });
    }

    if let Some(bad) = smart.bad_sectors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-bad-sectors"),
            value: format_u64_grouped(bad),
            tone: if bad > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(errors) = smart.media_errors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-media-errors"),
            value: format_u64_grouped(errors),
            tone: if errors > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(cycles) = smart.power_cycles {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-cycles"),
            value: format_u64_grouped(cycles),
            tone: MetricTone::Normal,
        });
    }
}

fn build_throughput_section_model(
    disks: &[DiskIoSnapshot],
    ctx: &TabContext<'_>,
) -> ThroughputSectionModel {
    let size_std = ctx.config.units.size_standard;

    let physical: Vec<&DiskIoSnapshot> = disks
        .iter()
        .filter(|d| d.kind != DiskKind::Virtual)
        .collect();
    let selected: Vec<&DiskIoSnapshot> = if physical.is_empty() {
        disks.iter().collect()
    } else {
        physical
    };

    let mut aggregate_read_bps = 0.0_f64;
    let mut aggregate_write_bps = 0.0_f64;
    let mut rows = Vec::with_capacity(selected.len());

    for (idx, disk) in selected.into_iter().enumerate() {
        let read_bps = sanitize_rate(disk.read_bytes_per_sec);
        let write_bps = sanitize_rate(disk.write_bytes_per_sec);
        aggregate_read_bps += read_bps;
        aggregate_write_bps += write_bps;

        let sparkline_cache_index = (idx < MAX_TAB_STORAGE_SPARKLINES).then_some(idx);

        let (read_series, write_series, _peak_bps) =
            match ctx.ui_state.disk_histories.get(&disk.name) {
                Some(hist) if !hist.is_empty() => SparklineSeries::from_iter_pair_auto_scale(
                    hist.iter().copied(),
                    IO_SPARKLINE_MIN_CEILING_BPS,
                ),
                _ => SparklineSeries::from_iter_pair_auto_scale(
                    std::iter::once((read_bps, write_bps)),
                    IO_SPARKLINE_MIN_CEILING_BPS,
                ),
            };

        let (iops_busy_text, busy_severity) =
            format_iops_and_busy(disk.read_iops, disk.write_iops, disk.busy_percent);
        let has_write_activity = write_series.as_slice().iter().any(|&v| v > 0.0);

        rows.push(DiskThroughputModel {
            name: disk.name.clone(),
            model: disk
                .model
                .as_deref()
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map(|m| truncate_ellipsis(m, MAX_IO_MODEL_CHARS)),
            kind_tag: disk_kind_tag(disk.kind, &disk.name),
            capacity_text: (disk.size_bytes > 0)
                .then(|| fmt_storage_size_adaptive(disk.size_bytes, size_std)),
            read_bps,
            write_bps,
            read_text: format_disk_rate_labeled(true, read_bps, size_std),
            write_text: format_disk_rate_labeled(false, write_bps, size_std),
            iops_busy_text,
            busy_severity,
            sparkline_cache_index,
            read_series,
            write_series,
            has_write_activity,
        });
    }

    ThroughputSectionModel {
        aggregate_read_bps,
        aggregate_write_bps,
        header_read_text: format_disk_rate_labeled(true, aggregate_read_bps, size_std),
        header_write_text: format_disk_rate_labeled(false, aggregate_write_bps, size_std),
        disks: rows,
    }
}

fn build_mounts_section_model(
    mounts: &[MountSnapshot],
    disks: &[DiskIoSnapshot],
    config: &PulseConfig,
    in_flatpak: bool,
    has_other_storage: bool,
) -> MountsSectionModel {
    let size_std = config.units.size_standard;
    let disk_thresh = config.alerts.disk_usage;

    let mut overall_severity = AlertSeverity::Normal;
    let mut rows = Vec::with_capacity(mounts.len());

    for (idx, mount) in mounts.iter().enumerate() {
        let usage_percent = sanitize_percent(mount.usage_percent);
        let ratio = (usage_percent / 100.0).clamp(0.0, 1.0);
        let severity = disk_thresh.evaluate_high(usage_percent);
        overall_severity = overall_severity.max(severity);

        let device_trimmed = mount.device.trim();
        let backing_suffix = device_trimmed
            .strip_prefix("/dev/mapper/")
            .and_then(|vol| disks.iter().find(|d| d.dm_name.as_deref() == Some(vol)))
            .and_then(|d| d.backing_disks.first())
            .map(String::as_str);
        let display_dev = if let Some(phys) = backing_suffix
            && let Some(vol) = device_trimmed.strip_prefix("/dev/mapper/")
        {
            format!("{vol} ({phys})")
        } else {
            device_trimmed.to_owned()
        };
        let fs_trimmed = mount.fs_type.trim();
        let device_fs_text = match (display_dev.is_empty(), fs_trimmed.is_empty()) {
            (false, false) => Some(format!(
                "{} · {fs_trimmed}",
                truncate_ellipsis(&display_dev, MAX_MOUNT_DEVICE_CHARS)
            )),
            (false, true) => Some(truncate_ellipsis(&display_dev, MAX_MOUNT_DEVICE_CHARS)),
            (true, false) => Some(fs_trimmed.to_owned()),
            (true, true) => None,
        };

        let free_text = (mount.total_bytes > 0).then(|| {
            fl!(
                "tab-storage-mount-free",
                size = fmt_storage_size_adaptive(mount.available_bytes, size_std)
            )
        });

        rows.push(MountRowModel {
            bar_cache_index: (idx < MAX_TAB_STORAGE_MOUNT_BARS).then_some(idx),
            mount_point: truncate_mount_label(&mount.mount_point, MAX_MOUNT_LABEL_CHARS),
            device_fs_text,
            free_text,
            read_only: mount.read_only,
            usage_percent,
            ratio,
            capacity_text: fmt_storage_capacity_pair(mount.used_bytes, mount.total_bytes, size_std),
            percent_text: fmt_percent(Some(usage_percent), 0).to_string(),
            severity,
        });
    }

    // In Flatpak when mounts are hidden/empty, cleanly omit the Mounted Filesystems section
    // so the Flatpak banner + UDisks2 drive diagnostics serve as the clean fallback.
    let show_section = if rows.is_empty() {
        !in_flatpak && has_other_storage
    } else {
        true
    };

    MountsSectionModel {
        show_section,
        overall_severity,
        rows,
    }
}

pub(super) fn evaluate_smart_badge(smart: &SmartHealthSnapshot) -> SmartBadgeState {
    let has_critical_warning = smart.critical_warnings.iter().any(|w| !w.trim().is_empty());
    let spare_low = smart
        .available_spare_percent
        .is_some_and(|avail| avail <= NVME_AVAIL_SPARE_WARN_PCT);
    let spare_below_thresh = match (smart.available_spare_percent, smart.spare_threshold_percent) {
        (Some(avail), Some(thresh)) if thresh > 0 => avail <= thresh,
        _ => false,
    };

    if smart.healthy == Some(false) || has_critical_warning || spare_low || spare_below_thresh {
        return SmartBadgeState::Critical;
    }

    let has_media_errors = smart.media_errors.is_some_and(|n| n > 0);
    let has_bad_sectors = smart.bad_sectors.is_some_and(|n| n > 0);
    let high_wear = smart
        .percentage_used
        .is_some_and(|pct| pct >= NVME_WEAR_SMART_WARN_PCT);

    if has_media_errors || has_bad_sectors || high_wear {
        return SmartBadgeState::Warn;
    }

    if smart.healthy == Some(true) {
        SmartBadgeState::Ok
    } else {
        SmartBadgeState::Unknown
    }
}

const fn severity_to_tone(severity: AlertSeverity) -> MetricTone {
    match severity {
        AlertSeverity::Normal => MetricTone::Normal,
        AlertSeverity::Warn => MetricTone::Warn,
        AlertSeverity::Critical => MetricTone::Critical,
    }
}

fn compute_storage_threshold_input(
    mounts: &[MountSnapshot],
    smart_sev: AlertSeverity,
    mounts_sev: AlertSeverity,
    config: &PulseConfig,
) -> Option<MetricThresholdInput> {
    if smart_sev != AlertSeverity::Normal && smart_sev >= mounts_sev {
        let synthetic = if smart_sev == AlertSeverity::Critical {
            100.0
        } else {
            90.0
        };
        return Some(MetricThresholdInput::new(synthetic, 85.0, 95.0));
    }

    let max_mount_pct = mounts
        .iter()
        .map(|m| sanitize_percent(m.usage_percent))
        .reduce(f32::max);
    let disk_thresh = config.alerts.disk_usage;
    max_mount_pct.map(|pct| MetricThresholdInput::new(pct, disk_thresh.warn, disk_thresh.critical))
}

fn storage_threshold_override_flags(config: &PulseConfig) -> ThresholdOverrideFlags {
    let merged = merged_module_override(&config.theme, ModuleId::Storage);
    ThresholdOverrideFlags {
        stroke: is_threshold_override(merged.graph_stroke.as_ref()),
        text: is_threshold_override(merged.primary_text.as_ref()),
    }
}

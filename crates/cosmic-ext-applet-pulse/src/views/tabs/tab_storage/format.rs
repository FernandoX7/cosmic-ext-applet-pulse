// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure formatting helpers for SMART counters, IOPS/busy badges, and throughput labels
//! on the Storage detail tab.

use pulse_config::{AlertSeverity, SizeStandard};
use pulse_telemetry::DiskKind;

use crate::fl;
use crate::format::{fmt_percent, fmt_storage_rate};
use crate::views::overview::storage_card::sanitize_rate;

/// Disk busy percentage warning threshold.
const DISK_BUSY_WARN_PCT: f32 = 85.0;

/// Disk busy percentage critical threshold.
const DISK_BUSY_CRIT_PCT: f32 = 95.0;

pub(super) fn disk_kind_tag(kind: DiskKind, name: &str) -> Option<String> {
    match kind {
        DiskKind::Nvme => Some(fl!("tab-storage-tag-nvme")),
        DiskKind::Ssd => Some(fl!("tab-storage-tag-ssd")),
        DiskKind::Hdd => Some(fl!("tab-storage-tag-hdd")),
        DiskKind::Virtual if name.starts_with("dm-") => Some(fl!("tab-storage-tag-dm")),
        DiskKind::Virtual => Some(fl!("tab-storage-tag-virt")),
        DiskKind::Other => None,
    }
}

pub(super) fn format_smart_cache_status(ttl_secs: u64, age_secs: Option<u64>) -> String {
    match age_secs {
        None => fl!("tab-storage-smart-cache-ttl", ttl = ttl_secs),
        Some(secs) if secs < 60 => {
            fl!(
                "tab-storage-smart-cache-secs-ago",
                ttl = ttl_secs,
                age = secs
            )
        }
        Some(secs) if secs < 3_600 => {
            let age = secs / 60;
            fl!(
                "tab-storage-smart-cache-mins-ago",
                ttl = ttl_secs,
                age = age
            )
        }
        Some(secs) => {
            let age = secs / 3_600;
            fl!(
                "tab-storage-smart-cache-hours-ago",
                ttl = ttl_secs,
                age = age
            )
        }
    }
}

pub(super) fn format_u64_grouped(value: u64) -> String {
    let digits = value.to_string();
    let len = digits.len();
    if len <= 3 {
        return digits;
    }

    let mut out = String::with_capacity(len + (len - 1) / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub(super) fn format_power_on_hours(hours: u64) -> String {
    fl!(
        "tab-storage-power-on-hours",
        hours = format_u64_grouped(hours)
    )
}

/// Formats `NVMe` cumulative host data written cleanly as `TBW` (`>= 1 TB`) or
/// `GiB`/`MiB`/`GB` via `size_standard` below 1 TB.
pub(super) fn format_data_written(bytes: u64, size_standard: SizeStandard) -> String {
    const ONE_TB_DECIMAL: u64 = 1_000_000_000_000;
    if bytes >= ONE_TB_DECIMAL {
        #[allow(clippy::cast_precision_loss)]
        let tbw = bytes as f64 / 1_000_000_000_000.0;
        if tbw >= 100.0 {
            format!("{tbw:.0} TBW")
        } else {
            format!("{tbw:.1} TBW")
        }
    } else {
        size_standard.format_bytes(bytes, 1)
    }
}

pub(super) fn format_data_volume(bytes: u64, size_standard: SizeStandard) -> String {
    size_standard.format_bytes(bytes, 1)
}

pub(super) fn format_disk_rate_labeled(
    is_read: bool,
    bytes_per_sec: f64,
    size_standard: SizeStandard,
) -> String {
    let rate = fmt_storage_rate(' ', bytes_per_sec, size_standard, 1);
    let rate_str = rate.as_str().trim_start();
    if is_read {
        fl!("tab-storage-io-read-rate", rate = rate_str)
    } else {
        fl!("tab-storage-io-write-rate", rate = rate_str)
    }
}

pub(super) fn format_iops(total_iops: f64) -> Option<String> {
    if !total_iops.is_finite() || total_iops < 1.0 {
        return None;
    }
    if total_iops >= 1_000_000.0 {
        Some(format!("{:.1}M IOPS", total_iops / 1_000_000.0))
    } else if total_iops >= 1_000.0 {
        Some(format!("{:.1}k IOPS", total_iops / 1_000.0))
    } else {
        Some(format!("{total_iops:.0} IOPS"))
    }
}

pub(super) fn format_iops_and_busy(
    read_iops: f64,
    write_iops: f64,
    busy_percent: Option<f32>,
) -> (Option<String>, AlertSeverity) {
    let total_iops = sanitize_rate(read_iops) + sanitize_rate(write_iops);
    let iops_str = format_iops(total_iops);

    let safe_busy = busy_percent
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 100.0));
    let busy_severity = match safe_busy {
        Some(b) if b >= DISK_BUSY_CRIT_PCT => AlertSeverity::Critical,
        Some(b) if b >= DISK_BUSY_WARN_PCT => AlertSeverity::Warn,
        _ => AlertSeverity::Normal,
    };
    let busy_str = safe_busy.map(|b| {
        let pct = fmt_percent(Some(b), 0);
        fl!("tab-storage-io-busy", percent = pct.as_str())
    });

    let text = match (iops_str, busy_str) {
        (Some(iops), Some(busy)) => Some(format!("{iops} · {busy}")),
        (Some(iops), None) => Some(iops),
        (None, Some(busy)) => Some(busy),
        (None, None) => None,
    };

    (text, busy_severity)
}

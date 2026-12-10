// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Mount-to-block-device correlation, `hwmon` drive temperature lookup, and shared storage
//! capacity/rate formatting helpers used by both the Overview Storage card and Storage detail tab.

use pulse_config::{AlertSeverity, PulseConfig, SizeStandard};
use pulse_telemetry::{
    DiskIoSnapshot, DiskKind, HwmonChip, HwmonSnapshot, MountSnapshot, SensorKind,
    SmartHealthSnapshot,
};

use crate::format::{fmt_bytes_compact, fmt_storage_rate};
use crate::widgets::primitives::truncate_ellipsis;

/// Drive temperature warning threshold in degrees Celsius (typical SSD/NVMe warm limit).
pub(crate) const DRIVE_TEMP_WARN_C: f32 = 60.0;

/// Drive temperature critical threshold in degrees Celsius (near thermal throttle).
pub(crate) const DRIVE_TEMP_CRIT_C: f32 = 75.0;

/// `NVMe` percentage-used wear level where wear text shifts to warning styling.
pub(crate) const NVME_WEAR_TEXT_WARN_PCT: u8 = 80;

/// `NVMe` percentage-used wear level that escalates SMART status to `SMART WARN`.
pub(crate) const NVME_WEAR_SMART_WARN_PCT: u8 = 90;

/// `NVMe` percentage-used wear level where wear text shifts to critical styling.
pub(crate) const NVME_WEAR_CRIT_PCT: u8 = 95;

/// Correlated block device, `UDisks2` SMART entry, and drive temperature for a mount.
#[derive(Debug)]
pub(super) struct MountCorrelation<'a> {
    pub(super) block_device: Option<String>,
    pub(super) display_device_tag: Option<String>,
    pub(super) disk: Option<&'a DiskIoSnapshot>,
    pub(super) smart_index: Option<usize>,
    pub(super) temp_c: Option<f32>,
}

pub(super) fn correlate_mount<'a>(
    mount: &MountSnapshot,
    disks: &'a [DiskIoSnapshot],
    smart_list: &[SmartHealthSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> MountCorrelation<'a> {
    let direct_block = extract_whole_block_device(&mount.device);
    let mapper_vol = extract_mapper_volume_name(&mount.device);

    let physical_disk_count = disks.iter().filter(|d| d.kind != DiskKind::Virtual).count();
    let dm_disks: Vec<&DiskIoSnapshot> =
        disks.iter().filter(|d| d.name.starts_with("dm-")).collect();

    let (block_device, disk, smart_index) = if let Some(block_name) = direct_block {
        let matched_disk = disks.iter().find(|d| d.name == block_name);
        let direct_smart = smart_list
            .iter()
            .position(|s| !s.device_name.is_empty() && s.device_name == block_name);

        // If `block_name` is a dm-crypt/LVM device, traverse its sysfs `backing_disks`
        // (`dm-1` -> `dm-0` -> `nvme0n1`) to correlate physical SMART & NVMe temperature
        // even on multi-drive workstations.
        let backing_smart = direct_smart.or_else(|| {
            matched_disk.and_then(|d| {
                d.backing_disks.iter().find_map(|phys| {
                    smart_list
                        .iter()
                        .position(|s| !s.device_name.is_empty() && s.device_name == *phys)
                })
            })
        });

        let matched_smart = backing_smart.or_else(|| {
            if block_name.starts_with("dm-") && smart_list.len() == 1 && physical_disk_count <= 1 {
                Some(0)
            } else {
                None
            }
        });

        let resolved_block = matched_disk
            .and_then(|d| d.backing_disks.first().cloned())
            .filter(|_| block_name.starts_with("dm-"))
            .unwrap_or(block_name);

        (Some(resolved_block), matched_disk, matched_smart)
    } else if let Some(vol_name) = mapper_vol {
        // Prefer exact `/sys/block/dm-*/dm/name` match (handles default Pop!_OS LUKS+LVM
        // `/dev/mapper/data-root` -> `dm-1` -> backing `nvme0n1` cleanly on multi-disk hosts).
        let matched_dm = disks
            .iter()
            .find(|d| d.dm_name.as_deref() == Some(vol_name))
            .or_else(|| (dm_disks.len() == 1).then(|| dm_disks[0]));
        let backing_phys = matched_dm.and_then(|d| d.backing_disks.first());
        let matched_smart = backing_phys
            .and_then(|phys| {
                smart_list
                    .iter()
                    .position(|s| !s.device_name.is_empty() && s.device_name == *phys)
            })
            .or_else(|| (smart_list.len() == 1 && physical_disk_count <= 1).then_some(0));
        let inferred_block = backing_phys
            .cloned()
            .or_else(|| matched_dm.map(|d| d.name.clone()))
            .or_else(|| {
                matched_smart.and_then(|i| {
                    let name = &smart_list[i].device_name;
                    (!name.is_empty()).then(|| name.clone())
                })
            });
        (inferred_block, matched_dm, matched_smart)
    } else {
        (None, None, None)
    };

    let smart_temp = smart_index
        .and_then(|i| smart_list.get(i))
        .and_then(|s| s.temperature_celsius)
        .filter(|t| t.is_finite());

    let hwmon_lookup_dev = smart_index
        .and_then(|i| smart_list.get(i))
        .map(|s| s.device_name.as_str())
        .filter(|s| !s.is_empty())
        .or(block_device.as_deref());

    let temp_c = smart_temp
        .or_else(|| hwmon_lookup_dev.and_then(|dev| find_hwmon_drive_temp_c(hwmon, dev, config)));

    let display_device_tag = match (mapper_vol, block_device.as_deref()) {
        (Some(_), Some(blk)) if !blk.starts_with("dm-") => Some(blk.to_owned()),
        (Some(vol), _) => Some(truncate_ellipsis(vol, 14)),
        (None, Some(blk)) => Some(blk.to_owned()),
        (None, None) => None,
    };

    MountCorrelation {
        block_device,
        display_device_tag,
        disk,
        smart_index,
        temp_c,
    }
}

/// Normalizes a Linux mount backing device path into its whole block device name
/// (`"nvme0n1"`, `"sda"`, `"mmcblk0"`).
pub(super) fn extract_whole_block_device(device: &str) -> Option<String> {
    let trimmed = device.trim();
    if trimmed.is_empty() || trimmed == "none" || trimmed.contains(':') || trimmed.starts_with("//")
    {
        return None;
    }

    if let Some(mapper_name) = trimmed.strip_prefix("/dev/mapper/") {
        return extract_block_from_mapper_name(mapper_name);
    }

    if trimmed.starts_with("/dev/disk/") {
        return None;
    }

    let raw_name = trimmed.strip_prefix("/dev/").unwrap_or(trimmed);
    if raw_name.is_empty() || raw_name.contains('/') {
        return None;
    }

    normalize_direct_block_name(raw_name)
}

fn extract_mapper_volume_name(device: &str) -> Option<&str> {
    let rest = device.trim().strip_prefix("/dev/mapper/")?;
    (!rest.is_empty() && !rest.contains('/')).then_some(rest)
}

fn extract_block_from_mapper_name(mapper_name: &str) -> Option<String> {
    let candidate = mapper_name
        .strip_suffix("_crypt")
        .or_else(|| mapper_name.strip_suffix("-crypt"))
        .or_else(|| mapper_name.strip_prefix("luks-"))
        .or_else(|| mapper_name.strip_prefix("luks_"))?;

    if candidate.is_empty() {
        return None;
    }

    if candidate.starts_with("nvme") || candidate.starts_with("mmcblk") {
        return normalize_direct_block_name(candidate);
    }

    for prefix in ["xvd", "dasd", "sd", "vd", "hd"] {
        if let Some(rest) = candidate.strip_prefix(prefix) {
            let letter_end = rest
                .bytes()
                .position(|b| !b.is_ascii_lowercase())
                .unwrap_or(rest.len());
            let (letters, digits) = rest.split_at(letter_end);
            if !letters.is_empty() && letters.len() <= 2 && is_non_empty_digits(digits) {
                return Some(format!("{prefix}{letters}"));
            }
        }
    }

    None
}

fn normalize_direct_block_name(name: &str) -> Option<String> {
    if name.starts_with("loop")
        || name.starts_with("ram")
        || name.starts_with("zram")
        || name.starts_with("nbd")
    {
        return None;
    }

    if let Some(rest) = name.strip_prefix("nvme") {
        let (ctrl, after_ctrl) = split_leading_digits(rest);
        if ctrl.is_empty() {
            return None;
        }
        let after_n = after_ctrl.strip_prefix('n')?;
        let (ns, tail) = split_leading_digits(after_n);
        if ns.is_empty() {
            return None;
        }
        if tail.is_empty() || tail.strip_prefix('p').is_some_and(is_non_empty_digits) {
            return Some(format!("nvme{ctrl}n{ns}"));
        }
        return None;
    }

    if let Some(rest) = name.strip_prefix("mmcblk") {
        let (idx, tail) = split_leading_digits(rest);
        if idx.is_empty() {
            return None;
        }
        if tail.is_empty() || tail.strip_prefix('p').is_some_and(is_non_empty_digits) {
            return Some(format!("mmcblk{idx}"));
        }
        return None;
    }

    for prefix in ["dm-", "md", "bcache", "pmem", "rbd", "sr"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            let (num, tail) = split_leading_digits(rest);
            if num.is_empty() {
                return None;
            }
            if tail.is_empty() || tail.strip_prefix('p').is_some_and(is_non_empty_digits) {
                return Some(format!("{prefix}{num}"));
            }
            return None;
        }
    }

    for prefix in ["xvd", "dasd", "sd", "vd", "hd"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            let letter_end = rest
                .bytes()
                .position(|b| !b.is_ascii_lowercase())
                .unwrap_or(rest.len());
            let (letters, digits) = rest.split_at(letter_end);
            if !letters.is_empty() && (digits.is_empty() || is_non_empty_digits(digits)) {
                return Some(format!("{prefix}{letters}"));
            }
            return None;
        }
    }

    None
}

/// Extracts the `NVMe` controller identifier (e.g. `"nvme0"` from `"nvme0n1"`).
pub(crate) fn nvme_controller_name(block_dev: &str) -> Option<&str> {
    let rest = block_dev.strip_prefix("nvme")?;
    let (ctrl, after_ctrl) = split_leading_digits(rest);
    if ctrl.is_empty() {
        return None;
    }
    if after_ctrl.is_empty() || after_ctrl.starts_with('n') {
        Some(&block_dev[..4 + ctrl.len()])
    } else {
        None
    }
}

/// Looks up a drive's live temperature from Linux `hwmon` (`nvme` or `drivetemp` chips)
/// as a fallback when `UDisks2` SMART has not yet populated a temperature reading.
pub(crate) fn find_hwmon_drive_temp_c(
    hwmon: &HwmonSnapshot,
    block_dev: &str,
    config: &PulseConfig,
) -> Option<f32> {
    let nvme_ctrl = nvme_controller_name(block_dev);

    for chip in &hwmon.chips {
        let chip_matches = if let Some(ctrl) = nvme_ctrl {
            chip.chip_name == "nvme"
                && (chip.device_id == ctrl
                    || chip
                        .device_path
                        .as_deref()
                        .is_some_and(|p| path_contains_segment(p, ctrl)))
        } else {
            chip.chip_name == "drivetemp"
                && (chip.device_id == block_dev
                    || chip
                        .device_path
                        .as_deref()
                        .is_some_and(|p| path_contains_segment(p, block_dev)))
        };

        if !chip_matches {
            continue;
        }

        if let Some(temp) = pick_chip_drive_temp_c(chip, config) {
            return Some(temp);
        }
    }

    None
}

/// Selects the representative drive temperature from a single `nvme` or `drivetemp`
/// `hwmon` chip (preferring `"Composite"`, then channel 1, then first valid non-fault sensor).
pub(crate) fn pick_chip_drive_temp_c(chip: &HwmonChip, config: &PulseConfig) -> Option<f32> {
    let mut composite: Option<f32> = None;
    let mut channel_one: Option<f32> = None;
    let mut first_valid: Option<f32> = None;

    for sensor in &chip.sensors {
        if sensor.id.kind != SensorKind::Temperature
            || sensor.fault
            || !sensor.value.is_finite()
            || config.is_sensor_id_hidden(&sensor.id)
        {
            continue;
        }
        if sensor.label.eq_ignore_ascii_case("composite") {
            composite = Some(sensor.value);
            break;
        }
        if sensor.id.channel == 1 && channel_one.is_none() {
            channel_one = Some(sensor.value);
        }
        if first_valid.is_none() {
            first_valid = Some(sensor.value);
        }
    }

    composite.or(channel_one).or(first_valid)
}

fn path_contains_segment(path: &str, segment: &str) -> bool {
    path.split('/').any(|part| part == segment)
}

/// Evaluates drive temperature in °C against [`DRIVE_TEMP_WARN_C`] / [`DRIVE_TEMP_CRIT_C`].
pub(crate) fn evaluate_drive_temp(celsius: f32) -> AlertSeverity {
    if !celsius.is_finite() {
        return AlertSeverity::Normal;
    }
    if celsius >= DRIVE_TEMP_CRIT_C {
        AlertSeverity::Critical
    } else if celsius >= DRIVE_TEMP_WARN_C {
        AlertSeverity::Warn
    } else {
        AlertSeverity::Normal
    }
}

pub(super) fn format_inline_io(
    read_bps: f64,
    write_bps: f64,
    size_standard: SizeStandard,
) -> String {
    format!(
        "{} {}",
        fmt_storage_rate('↓', read_bps, size_standard, 1),
        fmt_storage_rate('↑', write_bps, size_standard, 1),
    )
}

/// Formats a byte count adaptively (1 decimal below 100 units, 0 decimals at or above 100).
pub(crate) fn fmt_storage_size_adaptive(bytes: u64, size_standard: SizeStandard) -> String {
    let base = size_standard.base();
    #[allow(clippy::cast_precision_loss)]
    let mut scaled = bytes as f64;
    let mut idx = 0_usize;
    let max_idx = size_standard.byte_units().len() - 1;
    while scaled >= base && idx < max_idx {
        scaled /= base;
        idx += 1;
    }
    let dec = u8::from(idx > 0 && scaled < 99.95);
    fmt_bytes_compact(bytes, size_standard, dec).to_string()
}

/// Formats a `used / total` capacity pair adaptively honoring [`SizeStandard`].
pub(crate) fn fmt_storage_capacity_pair(
    used_bytes: u64,
    total_bytes: u64,
    size_standard: SizeStandard,
) -> String {
    if total_bytes == 0 {
        return String::from("-- / --");
    }
    format!(
        "{} / {}",
        fmt_storage_size_adaptive(used_bytes, size_standard),
        fmt_storage_size_adaptive(total_bytes, size_standard),
    )
}

/// Truncates long mount paths preserving the leaf directory (`"…/<leaf>"`) when possible.
pub(crate) fn truncate_mount_label(mount_point: &str, max_chars: usize) -> String {
    if mount_point.chars().count() <= max_chars {
        return mount_point.to_owned();
    }
    if let Some(leaf) = mount_point.rsplit('/').next()
        && !leaf.is_empty()
        && leaf.chars().count() + 2 <= max_chars
    {
        return format!("…/{leaf}");
    }
    truncate_ellipsis(mount_point, max_chars)
}

/// Sanitizes a throughput rate in bytes/sec (`NaN`/negative -> `0.0`).
pub(crate) fn sanitize_rate(bps: f64) -> f64 {
    if bps.is_finite() && bps > 0.0 {
        bps
    } else {
        0.0
    }
}

/// Sanitizes a percentage into `[0.0, 100.0]` (`NaN` -> `0.0`).
pub(crate) fn sanitize_percent(pct: f32) -> f32 {
    if pct.is_finite() {
        pct.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

fn is_non_empty_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn split_leading_digits(s: &str) -> (&str, &str) {
    let idx = s
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(s.len());
    s.split_at(idx)
}

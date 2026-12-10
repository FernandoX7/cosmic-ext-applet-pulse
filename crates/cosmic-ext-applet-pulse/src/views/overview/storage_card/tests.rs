// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use crate::widgets::charts::MAX_OVERVIEW_MOUNT_BARS;
use pulse_config::{ColorSpec, PulseConfig, SizeStandard};
use pulse_config::{TempUnit, ThemeContext};
use pulse_telemetry::{
    DiskIoSnapshot, DiskKind, HistoryPoint, MountSnapshot, SensorKind, SmartHealthSnapshot,
    SmartProtocol,
};
use pulse_telemetry::{HwmonBusClass, HwmonChip, HwmonSensor, SensorId, SystemSnapshot};

use super::*;
use crate::widgets::charts::OverviewChartCaches;

fn make_disk(name: &str, kind: DiskKind, read_bps: f64, write_bps: f64) -> DiskIoSnapshot {
    DiskIoSnapshot {
        name: name.to_owned(),
        model: Some(format!("Test {name} Drive")),
        kind,
        size_bytes: 2_000_000_000_000,
        read_bytes_per_sec: read_bps,
        write_bytes_per_sec: write_bps,
        ..Default::default()
    }
}

fn make_mount(device: &str, mount_point: &str, used_gib: u64, total_gib: u64) -> MountSnapshot {
    let gib = 1024_u64.pow(3);
    let used = used_gib * gib;
    let total = total_gib * gib;
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let usage_percent = if total > 0 {
        ((used as f64 / total as f64) * 100.0) as f32
    } else {
        0.0
    };
    MountSnapshot {
        device: device.to_owned(),
        mount_point: mount_point.to_owned(),
        fs_type: String::from("ext4"),
        total_bytes: total,
        used_bytes: used,
        available_bytes: total.saturating_sub(used),
        usage_percent,
        read_only: false,
    }
}

fn make_nvme_smart(
    device_name: &str,
    healthy: Option<bool>,
    temp_c: Option<f32>,
    wear: Option<u8>,
) -> SmartHealthSnapshot {
    SmartHealthSnapshot {
        device_name: device_name.to_owned(),
        drive_path: format!("/org/freedesktop/UDisks2/drives/{device_name}"),
        model: Some(String::from("Samsung SSD 990 PRO 2TB")),
        protocol: SmartProtocol::Nvme,
        healthy,
        temperature_celsius: temp_c,
        percentage_used: wear,
        available_spare_percent: Some(100),
        spare_threshold_percent: Some(10),
        ..Default::default()
    }
}

fn make_nvme_hwmon_chip(device_id: &str, composite_c: f32) -> HwmonChip {
    HwmonChip {
        hwmon_dir: String::from("hwmon4"),
        chip_name: String::from("nvme"),
        device_id: device_id.to_owned(),
        device_path: Some(format!("/sys/devices/pci0000:00/nvme/{device_id}")),
        bus_class: HwmonBusClass::SlowBus,
        sensors: vec![
            HwmonSensor {
                id: SensorId {
                    chip_name: String::from("nvme"),
                    device_id: device_id.to_owned(),
                    kind: SensorKind::Temperature,
                    channel: 2,
                },
                label: String::from("Sensor 1"),
                value: composite_c + 6.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            },
            HwmonSensor {
                id: SensorId {
                    chip_name: String::from("nvme"),
                    device_id: device_id.to_owned(),
                    kind: SensorKind::Temperature,
                    channel: 1,
                },
                label: String::from("Composite"),
                value: composite_c,
                min: None,
                max: Some(80.0),
                crit: Some(84.0),
                fault: false,
            },
        ],
    }
}

#[test]
fn normalizes_linux_block_devices_partitions_and_mapper_edge_cases() {
    // NVMe, SATA/SCSI, VirtIO, MMC, MD RAID, DM, bcache, pmem partitions -> whole device.
    assert_eq!(
        extract_whole_block_device("/dev/nvme0n1p3").as_deref(),
        Some("nvme0n1")
    );
    assert_eq!(
        extract_whole_block_device("/dev/nvme1n1p12").as_deref(),
        Some("nvme1n1")
    );
    assert_eq!(
        extract_whole_block_device("/dev/nvme0n1").as_deref(),
        Some("nvme0n1")
    );
    assert_eq!(
        extract_whole_block_device("/dev/sda1").as_deref(),
        Some("sda")
    );
    assert_eq!(
        extract_whole_block_device("/dev/sdaa12").as_deref(),
        Some("sdaa")
    );
    assert_eq!(
        extract_whole_block_device("/dev/vda2").as_deref(),
        Some("vda")
    );
    assert_eq!(
        extract_whole_block_device("/dev/xvda1").as_deref(),
        Some("xvda")
    );
    assert_eq!(
        extract_whole_block_device("/dev/mmcblk0p2").as_deref(),
        Some("mmcblk0")
    );
    assert_eq!(
        extract_whole_block_device("/dev/md0p1").as_deref(),
        Some("md0")
    );
    assert_eq!(
        extract_whole_block_device("/dev/dm-0").as_deref(),
        Some("dm-0")
    );
    assert_eq!(
        extract_whole_block_device("/dev/dm-0p1").as_deref(),
        Some("dm-0")
    );
    assert_eq!(
        extract_whole_block_device("/dev/bcache0p1").as_deref(),
        Some("bcache0")
    );
    assert_eq!(
        extract_whole_block_device("/dev/pmem0p1").as_deref(),
        Some("pmem0")
    );

    // `/dev/mapper/*` edge cases: embedded physical crypt names match; logical LVM/LUKS do not false-match.
    assert_eq!(
        extract_whole_block_device("/dev/mapper/nvme0n1p3_crypt").as_deref(),
        Some("nvme0n1")
    );
    assert_eq!(
        extract_whole_block_device("/dev/mapper/luks-nvme1n1p2").as_deref(),
        Some("nvme1n1")
    );
    assert_eq!(
        extract_whole_block_device("/dev/mapper/sda2_crypt").as_deref(),
        Some("sda")
    );
    assert_eq!(
        extract_whole_block_device("/dev/mapper/mmcblk0p2_crypt").as_deref(),
        Some("mmcblk0")
    );
    assert_eq!(extract_whole_block_device("/dev/mapper/data-root"), None);
    assert_eq!(extract_whole_block_device("/dev/mapper/cryptdata"), None);
    assert_eq!(extract_whole_block_device("/dev/mapper/vg0-home"), None);
    assert_eq!(extract_whole_block_device("/dev/mapper/sdk-data"), None);
    assert_eq!(extract_whole_block_device("/dev/mapper/vdata_crypt"), None);

    // Network mounts, symlinks, virtual loops, and blanks return None.
    assert_eq!(extract_whole_block_device("nas.local:/export/share"), None);
    assert_eq!(extract_whole_block_device("//fileserver/media"), None);
    assert_eq!(
        extract_whole_block_device("/dev/disk/by-uuid/abc-123"),
        None
    );
    assert_eq!(extract_whole_block_device("/dev/loop0"), None);
    assert_eq!(extract_whole_block_device("none"), None);
    assert_eq!(extract_whole_block_device(""), None);
}

#[test]
fn correlates_nvme_mount_with_disk_io_smart_wear_and_hwmon_temp_fallback() {
    let mut config = PulseConfig::default();
    config.units.temp = TempUnit::Fahrenheit;
    config.units.size_standard = SizeStandard::Iec;

    let mut snap = SystemSnapshot::default();
    snap.storage.disks = vec![
        make_disk(
            "nvme0n1",
            DiskKind::Nvme,
            128.0 * 1024.0 * 1024.0,
            32.0 * 1024.0 * 1024.0,
        ),
        make_disk(
            "nvme1n1",
            DiskKind::Nvme,
            4.0 * 1024.0 * 1024.0,
            1.0 * 1024.0 * 1024.0,
        ),
    ];
    // Two partitions on nvme0n1 (`/` and `/boot/efi`), plus one mount on nvme1n1 (`/mnt/data`).
    snap.storage.mounts = vec![
        make_mount("/dev/nvme0n1p3", "/", 512, 1024),
        make_mount("/dev/nvme0n1p1", "/boot/efi", 1, 2),
        make_mount("/dev/nvme1n1p1", "/mnt/data", 900, 1000),
    ];
    // nvme0n1 has full SMART temp + wear; nvme1n1 has SMART OK without temp -> must fall back to hwmon nvme1 (not nvme10!).
    snap.storage.smart = vec![
        make_nvme_smart("nvme0n1", Some(true), Some(40.0), Some(13)),
        make_nvme_smart("nvme1n1", Some(true), None, Some(4)),
    ];
    snap.hwmon.chips = vec![
        make_nvme_hwmon_chip("nvme10", 58.0),
        make_nvme_hwmon_chip("nvme1", 45.0),
    ];

    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_storage_card_model(&ctx, false);

    assert_eq!(model.overall_severity, AlertSeverity::Warn); // `/mnt/data` is 90% >= 85% warn!
    assert_eq!(model.header_read_text, "↓132.0 MiB/s");
    assert_eq!(model.header_write_text, "↑33.0 MiB/s");

    let StorageCardBody::Mounts {
        rows,
        unmatched_smart_drives,
        hidden_mount_count,
    } = &model.body
    else {
        panic!("expected Mounts body");
    };

    assert_eq!(rows.len(), 3);
    assert_eq!(unmatched_smart_drives.as_slice(), []);
    assert_eq!(*hidden_mount_count, 0);

    // Row 0: `/` correlated to `nvme0n1` with SMART OK, 40°C = 104°F, Wear 13%, and per-drive I/O.
    let root = &rows[0];
    assert_eq!(root.cache_index, 0);
    assert_eq!(root.correlated_block_device.as_deref(), Some("nvme0n1"));
    assert_eq!(root.smart_badge, Some(SmartBadgeState::Ok));
    assert_eq!(root.temp_text.as_deref(), Some("104°F"));
    assert_eq!(root.wear_percent, Some(13));
    assert_eq!(root.wear_text.as_deref(), Some("Wear 13%"));
    assert_eq!(root.io_text.as_deref(), Some("↓128.0 MiB/s ↑32.0 MiB/s"));
    assert!(root.show_drive_details);

    // Row 1: `/boot/efi` also correlates to `nvme0n1` but suppresses duplicate drive details.
    let efi = &rows[1];
    assert_eq!(efi.correlated_block_device.as_deref(), Some("nvme0n1"));
    assert_eq!(efi.smart_badge, Some(SmartBadgeState::Ok));
    assert!(!efi.show_drive_details);

    // Row 2: `/mnt/data` correlates to `nvme1n1` and picks up hwmon `nvme1` Composite (45°C = 113°F), NOT `nvme10` (99°C).
    let data = &rows[2];
    assert_eq!(data.correlated_block_device.as_deref(), Some("nvme1n1"));
    assert_eq!(data.smart_badge, Some(SmartBadgeState::Ok));
    assert_eq!(data.temp_c, Some(45.0));
    assert_eq!(data.temp_text.as_deref(), Some("113°F"));
    assert_eq!(data.wear_text.as_deref(), Some("Wear 4%"));
    assert_eq!(data.capacity_severity, AlertSeverity::Warn);
    assert!(data.show_drive_details);
}

#[test]
fn handles_dev_mapper_single_drive_and_multi_drive_ambiguity_safely() {
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();

    // Case 1: Single-drive encrypted Pop!_OS (`/dev/mapper/data-root` with sole dm-0 + sole nvme0n1).
    let mut single_snap = SystemSnapshot::default();
    single_snap.storage.disks = vec![
        make_disk(
            "dm-0",
            DiskKind::Virtual,
            20.0 * 1024.0 * 1024.0,
            5.0 * 1024.0 * 1024.0,
        ),
        make_disk(
            "nvme0n1",
            DiskKind::Nvme,
            20.0 * 1024.0 * 1024.0,
            5.0 * 1024.0 * 1024.0,
        ),
    ];
    single_snap.storage.mounts = vec![make_mount("/dev/mapper/data-root", "/", 250, 1000)];
    single_snap.storage.smart = vec![make_nvme_smart("nvme0n1", Some(true), Some(38.0), Some(7))];

    let single_ctx = OverviewContext::new(
        &config,
        &single_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let single_model = build_storage_card_model(&single_ctx, false);
    let StorageCardBody::Mounts {
        rows: single_rows,
        unmatched_smart_drives: single_unmatched,
        ..
    } = &single_model.body
    else {
        panic!("expected Mounts body");
    };
    assert_eq!(single_rows[0].device_tag.as_deref(), Some("data-root"));
    assert_eq!(single_rows[0].smart_badge, Some(SmartBadgeState::Ok));
    assert_eq!(single_rows[0].temp_c, Some(38.0));
    assert_eq!(single_rows[0].wear_percent, Some(7));
    assert_eq!(
        single_rows[0].io_text.as_deref(),
        Some("↓20.0 MiB/s ↑5.0 MiB/s")
    );
    assert_eq!(single_unmatched.as_slice(), []);

    // Case 2: Multi-drive workstation (`/dev/mapper/data-root` with 2 physical NVMes) must NOT
    // misattribute SMART to `/`, and must surface the unmatched SMART drives (warning first).
    let mut multi_snap = SystemSnapshot::default();
    multi_snap.storage.disks = vec![
        make_disk(
            "dm-0",
            DiskKind::Virtual,
            10.0 * 1024.0 * 1024.0,
            2.0 * 1024.0 * 1024.0,
        ),
        make_disk("dm-1", DiskKind::Virtual, 0.0, 0.0),
        make_disk(
            "nvme0n1",
            DiskKind::Nvme,
            10.0 * 1024.0 * 1024.0,
            2.0 * 1024.0 * 1024.0,
        ),
        make_disk("nvme1n1", DiskKind::Nvme, 0.0, 0.0),
    ];
    multi_snap.storage.mounts = vec![make_mount("/dev/mapper/data-root", "/", 250, 1000)];
    let mut failing = make_nvme_smart("nvme1n1", Some(false), Some(66.0), Some(94));
    failing.critical_warnings.push(String::from("spare"));
    multi_snap.storage.smart = vec![
        make_nvme_smart("nvme0n1", Some(true), Some(36.0), Some(5)),
        failing,
    ];

    let multi_ctx = OverviewContext::new(
        &config,
        &multi_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let multi_model = build_storage_card_model(&multi_ctx, false);
    assert_eq!(multi_model.overall_severity, AlertSeverity::Critical);
    let StorageCardBody::Mounts {
        rows: multi_rows,
        unmatched_smart_drives: multi_unmatched,
        ..
    } = &multi_model.body
    else {
        panic!("expected Mounts body");
    };
    assert_eq!(multi_rows[0].smart_badge, None);
    assert_eq!(multi_rows[0].io_text, None);
    assert_eq!(multi_unmatched.len(), 2);
    // Critical `nvme1n1` must be sorted first in unmatched drives!
    assert_eq!(multi_unmatched[0].device_name, "nvme1n1");
    assert_eq!(
        multi_unmatched[0].smart_badge,
        Some(SmartBadgeState::Critical)
    );
    assert_eq!(multi_unmatched[1].device_name, "nvme0n1");
    assert_eq!(multi_unmatched[1].smart_badge, Some(SmartBadgeState::Ok));
}

#[test]
fn evaluates_smart_ok_vs_smart_warn_wear_and_drive_temp_thresholds() {
    // Healthy drive -> SMART OK.
    let healthy = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(12));
    assert_eq!(evaluate_smart_badge(&healthy), Some(SmartBadgeState::Ok));
    assert_eq!(SmartBadgeState::Ok.label(), "SMART OK");

    // High wear (>= 90%) -> SMART WARN (Warn severity).
    let worn = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(92));
    assert_eq!(evaluate_smart_badge(&worn), Some(SmartBadgeState::Warn));
    assert_eq!(SmartBadgeState::Warn.label(), "SMART WARN");

    // Non-zero media errors -> SMART WARN.
    let mut media_err = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(5));
    media_err.media_errors = Some(3);
    assert_eq!(
        evaluate_smart_badge(&media_err),
        Some(SmartBadgeState::Warn)
    );

    // Failing drive or critical warnings or depleted spare -> SMART WARN (Critical severity).
    let mut critical = make_nvme_smart("nvme0n1", Some(false), Some(42.0), Some(5));
    critical.critical_warnings.push(String::from("reliability"));
    assert_eq!(
        evaluate_smart_badge(&critical),
        Some(SmartBadgeState::Critical)
    );
    assert_eq!(SmartBadgeState::Critical.label(), "SMART WARN");

    let mut spare_low = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(5));
    spare_low.available_spare_percent = Some(8);
    spare_low.spare_threshold_percent = Some(10);
    assert_eq!(
        evaluate_smart_badge(&spare_low),
        Some(SmartBadgeState::Critical)
    );

    // Hot NVMe drive temp triggers Warning (>= 60°C) and Critical (>= 75°C) card thresholds.
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let mut hot_snap = SystemSnapshot::default();
    hot_snap.storage.mounts = vec![make_mount("/dev/nvme0n1p1", "/", 100, 1000)];
    hot_snap.storage.smart = vec![make_nvme_smart("nvme0n1", Some(true), Some(78.0), Some(10))];
    let hot_ctx = OverviewContext::new(
        &config,
        &hot_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let hot_model = build_storage_card_model(&hot_ctx, false);
    assert_eq!(hot_model.overall_severity, AlertSeverity::Critical);
    assert!(
        hot_model
            .a11y_description
            .contains("Critical storage alert")
    );
}

#[test]
fn flatpak_empty_mounts_renders_udisks2_smart_fallback_and_sandbox_note() {
    let mut config = PulseConfig::default();
    config.units.size_standard = SizeStandard::Si;
    config.units.temp = TempUnit::Celsius;

    let mut snap = SystemSnapshot::default();
    // Flatpak filtered out container-internal /usr, /app, /etc, /run/host -> mounts is empty.
    snap.storage.mounts = Vec::new();
    snap.storage.disks = vec![
        make_disk("dm-0", DiskKind::Virtual, 50_000_000.0, 10_000_000.0),
        make_disk("nvme0n1", DiskKind::Nvme, 50_000_000.0, 10_000_000.0),
        make_disk("sda", DiskKind::Ssd, 0.0, 2_000_000.0),
    ];
    let mut warn_ata = SmartHealthSnapshot {
        device_name: String::from("sda"),
        drive_path: String::from("/org/freedesktop/UDisks2/drives/WDC_SSD"),
        model: Some(String::from("WD Blue SA510 1TB")),
        protocol: SmartProtocol::Ata,
        healthy: Some(true),
        temperature_celsius: Some(41.0),
        bad_sectors: Some(4),
        ..Default::default()
    };
    warn_ata.critical_warnings.clear();

    snap.storage.smart = vec![
        make_nvme_smart("nvme0n1", Some(true), Some(36.0), Some(13)),
        warn_ata,
    ];

    let history = vec![
        HistoryPoint {
            disk_read_bytes_per_sec: 10_000_000.0,
            disk_write_bytes_per_sec: 2_000_000.0,
            ..Default::default()
        },
        HistoryPoint {
            disk_read_bytes_per_sec: 50_000_000.0,
            disk_write_bytes_per_sec: 12_000_000.0,
            ..Default::default()
        },
    ];

    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_storage_card_model(&ctx, true);

    assert_eq!(model.overall_severity, AlertSeverity::Warn);
    assert!(model.sparkline_read.is_some());
    assert!(model.sparkline_write.is_some());
    let expected_flatpak_note = flatpak_sandbox_note();
    assert_eq!(
        expected_flatpak_note,
        "Host mount capacity hidden in Flatpak sandbox"
    );
    assert!(model.a11y_description.contains("UDisks2"));
    assert!(model.a11y_description.contains(&expected_flatpak_note));

    let StorageCardBody::UdisksFallback {
        drives,
        sandbox_note,
    } = &model.body
    else {
        panic!("expected UdisksFallback body");
    };

    assert_eq!(*sandbox_note, expected_flatpak_note);
    // Should list the 2 physical SMART drives without polluting with `dm-0`.
    assert_eq!(drives.len(), 2);

    assert_eq!(drives[0].device_name, "nvme0n1");
    assert_eq!(drives[0].smart_badge, Some(SmartBadgeState::Ok));
    assert_eq!(drives[0].temp_text.as_deref(), Some("36°C"));
    assert_eq!(drives[0].wear_text.as_deref(), Some("Wear 13%"));
    assert_eq!(drives[0].kind_tag, Some("NVMe"));
    assert_eq!(drives[0].size_text.as_deref(), Some("2.0TB"));
    assert_eq!(drives[0].io_text.as_deref(), Some("↓50.0 MB/s ↑10.0 MB/s"));

    assert_eq!(drives[1].device_name, "sda");
    assert_eq!(drives[1].smart_badge, Some(SmartBadgeState::Warn));
    assert_eq!(drives[1].temp_text.as_deref(), Some("41°C"));
    assert_eq!(drives[1].wear_text, None);

    // Empty Flatpak snapshot with no drives still reports sandbox note gracefully.
    let empty_snap = SystemSnapshot::default();
    let empty_ctx = OverviewContext::new(
        &config,
        &empty_snap,
        &[],
        ThemeContext::cosmic_light(),
        &caches,
        false,
    );
    let empty_model = build_storage_card_model(&empty_ctx, true);
    assert!(matches!(
        &empty_model.body,
        StorageCardBody::Empty {
            sandbox_note: Some(note),
            ..
        } if note == &expected_flatpak_note
    ));

    // Smoke-test building the live Element trees for both Flatpak fallback and mount modes.
    let _fallback_el = render_storage_card(&ctx, &model);
    let _empty_el = view(&empty_ctx);
}

#[test]
fn mount_bars_respect_six_slot_cap_and_sparkline_shares_read_write_scale() {
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();

    let mut snap = SystemSnapshot::default();
    for idx in 0_u64..8 {
        snap.storage.mounts.push(make_mount(
            &format!("/dev/nvme0n1p{}", idx + 1),
            &format!("/mnt/vol{idx}"),
            (idx + 1) * 50,
            1000,
        ));
    }

    let history = vec![
        HistoryPoint {
            disk_read_bytes_per_sec: 100.0 * 1024.0 * 1024.0,
            disk_write_bytes_per_sec: 25.0 * 1024.0 * 1024.0,
            ..Default::default()
        },
        HistoryPoint {
            disk_read_bytes_per_sec: f64::NAN,
            disk_write_bytes_per_sec: -50.0,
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
    let model = build_storage_card_model(&ctx, false);

    let StorageCardBody::Mounts {
        rows,
        hidden_mount_count,
        ..
    } = &model.body
    else {
        panic!("expected Mounts body");
    };
    assert_eq!(rows.len(), MAX_OVERVIEW_MOUNT_BARS);
    assert_eq!(*hidden_mount_count, 2);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.cache_index, i);
    }

    // Write peak (25 MiB/s) shares Read peak ceiling (100 MiB/s) -> 0.25 normalized!
    let read_s = model.sparkline_read.expect("read sparkline");
    let write_s = model.sparkline_write.expect("write sparkline");
    assert!((read_s.as_slice()[0] - 1.0).abs() < 1e-4);
    assert!((write_s.as_slice()[0] - 0.25).abs() < 1e-4);
    assert!((read_s.as_slice()[1] - 0.0).abs() < 1e-4);
    assert!((write_s.as_slice()[1] - 0.0).abs() < 1e-4);

    // Smoke-test rendering all 6 mount bars without cache index panic.
    let _el = render_storage_card(&ctx, &model);
}

#[test]
fn custom_threshold_color_spec_and_drivetemp_and_truncation_work_cleanly() {
    use pulse_config::{ModuleColorOverride, ThresholdMode};

    let custom_crit = Rgba8::rgb(0xFF, 0x22, 0xCC);
    let mut config = PulseConfig::default();
    config.theme.contrast_guard_enabled = false;
    config.theme.module_overrides.insert(
        ModuleId::Storage,
        ModuleColorOverride {
            icon: Some(ColorSpec::Threshold {
                normal: Rgba8::rgb(0x44, 0xCC, 0x88),
                warn: Rgba8::rgb(0xFF, 0xAA, 0x00),
                critical: custom_crit,
                mode: ThresholdMode::Step,
            }),
            graph_stroke: Some(ColorSpec::Threshold {
                normal: Rgba8::rgb(0x44, 0xCC, 0x88),
                warn: Rgba8::rgb(0xFF, 0xAA, 0x00),
                critical: custom_crit,
                mode: ThresholdMode::Step,
            }),
            ..Default::default()
        },
    );

    let mut snap = SystemSnapshot::default();
    snap.storage.mounts = vec![make_mount(
        "/dev/sda1",
        "/mnt/long/external/archive",
        970,
        1000,
    )];
    snap.storage.disks = vec![make_disk("sda", DiskKind::Hdd, 0.0, 0.0)];
    snap.hwmon.chips = vec![HwmonChip {
        hwmon_dir: String::from("hwmon9"),
        chip_name: String::from("drivetemp"),
        device_id: String::from("0:0:0:0"),
        device_path: Some(String::from("/sys/devices/pci0/ata1/host0/block/sda")),
        bus_class: HwmonBusClass::SlowBus,
        sensors: vec![HwmonSensor {
            id: SensorId {
                chip_name: String::from("drivetemp"),
                device_id: String::from("0:0:0:0"),
                kind: SensorKind::Temperature,
                channel: 1,
            },
            label: String::from("temp1"),
            value: 39.0,
            min: None,
            max: None,
            crit: None,
            fault: false,
        }],
    }];

    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_storage_card_model(&ctx, false);

    assert_eq!(model.overall_severity, AlertSeverity::Critical);
    assert!(model.icon_uses_threshold_spec);
    assert!(model.stroke_uses_threshold_spec);
    assert_eq!(model.colors.icon, custom_crit);
    assert_eq!(model.colors.graph_stroke, custom_crit);

    let StorageCardBody::Mounts { rows, .. } = &model.body else {
        panic!("expected Mounts body");
    };
    assert_eq!(rows[0].temp_c, Some(39.0));
    assert_eq!(rows[0].mount_point, "…/archive");

    // Flatpak SMART entry with empty `device_name` falls back to drive model / path cleanly.
    let mut anonymous_snap = SystemSnapshot::default();
    anonymous_snap.storage.smart = vec![SmartHealthSnapshot {
        device_name: String::new(),
        drive_path: String::from("/org/freedesktop/UDisks2/drives/Crucial_P5_Plus"),
        model: Some(String::from("Crucial P5 Plus 2TB")),
        protocol: SmartProtocol::Nvme,
        healthy: Some(true),
        temperature_celsius: Some(43.0),
        percentage_used: Some(2),
        ..Default::default()
    }];
    let anon_ctx = OverviewContext::new(
        &config,
        &anonymous_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let anon_model = build_storage_card_model(&anon_ctx, true);
    let StorageCardBody::UdisksFallback { drives, .. } = &anon_model.body else {
        panic!("expected UdisksFallback body");
    };
    assert_eq!(drives[0].device_name, "Crucial P5 Plus 2TB");
    assert_eq!(drives[0].model, None);
    assert_eq!(drives[0].smart_badge, Some(SmartBadgeState::Ok));
    assert_eq!(drives[0].wear_text.as_deref(), Some("Wear 2%"));
    let _el = render_storage_card(&anon_ctx, &anon_model);
}

#[test]
fn luks_lvm_mapper_correlates_physical_nvme_smart_and_avoids_double_counting_rw() {
    let mut config = PulseConfig::default();
    config.units.size_standard = SizeStandard::Si;
    config.units.temp = TempUnit::Celsius;

    let mut snap = SystemSnapshot::default();
    snap.storage.mounts = vec![MountSnapshot {
        mount_point: String::from("/"),
        device: String::from("/dev/mapper/data-root"),
        fs_type: String::from("ext4"),
        total_bytes: 1_000_000_000_000,
        available_bytes: 600_000_000_000,
        used_bytes: 400_000_000_000,
        usage_percent: 40.0,
        read_only: false,
    }];
    let mut dm_disk = make_disk("dm-1", DiskKind::Virtual, 250_000_000.0, 120_000_000.0);
    dm_disk.dm_name = Some(String::from("data-root"));
    dm_disk.backing_disks = vec![String::from("nvme0n1")];
    snap.storage.disks = vec![
        dm_disk,
        make_disk("nvme0n1", DiskKind::Nvme, 250_000_000.0, 120_000_000.0),
    ];
    snap.storage.smart = vec![make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(3))];

    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_storage_card_model(&ctx, false);

    // Aggregate R/W must count physical `nvme0n1` only (250 MB/s R, 120 MB/s W), NOT 500/240.
    assert!((model.aggregate_read_bps - 250_000_000.0).abs() < 1.0);
    assert!((model.aggregate_write_bps - 120_000_000.0).abs() < 1.0);

    // `/dev/mapper/data-root` resolves SMART health + 42°C temperature from backing `nvme0n1`.
    let StorageCardBody::Mounts { rows, .. } = &model.body else {
        panic!("expected Mounts body");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].smart_badge, Some(SmartBadgeState::Ok));
    assert_eq!(rows[0].temp_c, Some(42.0));
    let _el = render_storage_card(&ctx, &model);
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use pulse_config::{AlertSeverity, PulseConfig, SizeStandard};
use pulse_telemetry::{
    DiskIoSnapshot, DiskKind, HwmonChip, MountSnapshot, SensorKind, SmartHealthSnapshot,
    SmartProtocol,
};

use std::collections::VecDeque;

use pulse_config::{TempUnit, ThemeContext};
use pulse_telemetry::{HwmonBusClass, HwmonSensor, SensorId, SystemSnapshot};

use super::*;
use crate::views::tabs::TabUiState;

fn make_nvme_smart(dev: &str) -> SmartHealthSnapshot {
    SmartHealthSnapshot {
        device_name: dev.to_owned(),
        drive_path: format!("/org/freedesktop/UDisks2/drives/{dev}"),
        model: Some(String::from("Samsung SSD 990 PRO 2TB")),
        serial: Some(String::from("S73WNJ0X123456")),
        protocol: SmartProtocol::Nvme,
        healthy: Some(true),
        temperature_celsius: Some(39.0),
        power_on_hours: Some(1_420),
        percentage_used: Some(4),
        available_spare_percent: Some(100),
        spare_threshold_percent: Some(10),
        total_data_read_bytes: Some(18_500_000_000_000),
        total_data_written_bytes: Some(24_500_000_000_000),
        media_errors: Some(0),
        unsafe_shutdowns: Some(3),
        power_cycles: Some(215),
        bad_sectors: None,
        critical_warnings: Vec::new(),
        updated_unix_secs: Some(1_775_000_000),
    }
}

fn make_ata_smart(dev: &str) -> SmartHealthSnapshot {
    SmartHealthSnapshot {
        device_name: dev.to_owned(),
        drive_path: format!("/org/freedesktop/UDisks2/drives/{dev}"),
        model: Some(String::from("Crucial MX500 1TB")),
        serial: Some(String::from("2244E6801234")),
        protocol: SmartProtocol::Ata,
        healthy: Some(true),
        temperature_celsius: Some(33.0),
        power_on_hours: Some(12_840),
        percentage_used: None,
        available_spare_percent: None,
        spare_threshold_percent: None,
        total_data_read_bytes: None,
        total_data_written_bytes: None,
        media_errors: None,
        unsafe_shutdowns: None,
        power_cycles: Some(510),
        bad_sectors: Some(0),
        critical_warnings: Vec::new(),
        updated_unix_secs: Some(1_775_000_000),
    }
}

fn make_disk(name: &str, kind: DiskKind, read_bps: f64, write_bps: f64) -> DiskIoSnapshot {
    DiskIoSnapshot {
        name: name.to_owned(),
        model: Some(format!("Model {name}")),
        kind,
        size_bytes: 2 * 1024_u64.pow(4),
        read_bytes_per_sec: read_bps,
        write_bytes_per_sec: write_bps,
        read_iops: 820.0,
        write_iops: 640.0,
        io_in_progress: 2,
        busy_percent: Some(28.0),
        total_bytes_read: 500_000_000_000,
        total_bytes_written: 250_000_000_000,
        dm_name: None,
        backing_disks: Vec::new(),
    }
}

fn make_mount(
    device: &str,
    mount_point: &str,
    fs_type: &str,
    usage_percent: f32,
    read_only: bool,
) -> MountSnapshot {
    let total = 1024_u64.pow(4); // 1 TiB
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let used = (total as f64 * (f64::from(usage_percent) / 100.0)).round() as u64;
    MountSnapshot {
        device: device.to_owned(),
        mount_point: mount_point.to_owned(),
        fs_type: fs_type.to_owned(),
        total_bytes: total,
        used_bytes: used,
        available_bytes: total.saturating_sub(used),
        usage_percent,
        read_only,
    }
}

fn make_ctx<'a>(
    config: &'a PulseConfig,
    snapshot: &'a SystemSnapshot,
    ui_state: &'a TabUiState,
    in_flatpak: bool,
) -> TabContext<'a> {
    TabContext::new(
        config,
        snapshot,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        ui_state,
        false,
        in_flatpak,
    )
}

#[test]
fn nvme_smart_card_formats_all_metrics_ttl_age_and_refresh_state() {
    let mut config = PulseConfig {
        smart_cache_secs: 60,
        ..PulseConfig::default()
    };
    config.units.temp = TempUnit::Celsius;
    config.units.size_standard = SizeStandard::Iec;

    let mut snap = SystemSnapshot::default();
    snap.storage.smart.push(make_nvme_smart("nvme0n1"));
    snap.storage.disks.push(make_disk(
        "nvme0n1",
        DiskKind::Nvme,
        128.0 * 1024.0 * 1024.0,
        0.0,
    ));

    let mut ui = TabUiState::new();
    {
        let ctx = make_ctx(&config, &snap, &ui, false);
        let model = build_storage_tab_model(&ctx, Some(12));

        assert_eq!(model.smart.cache_status_text, "60s cached · 12s ago");
        assert_eq!(model.smart.refresh_label, "Refresh");
        assert!(!model.smart.refresh_disabled);
        assert_eq!(model.smart.drives.len(), 1);

        let drive = &model.smart.drives[0];
        assert_eq!(drive.title, "nvme0n1");
        assert_eq!(drive.protocol_tag.as_deref(), Some("NVMe"));
        assert_eq!(drive.badge, SmartBadgeState::Ok);
        assert_eq!(drive.badge.label(), "SMART OK");
        assert!(
            drive
                .subtitle
                .as_deref()
                .is_some_and(|s| s.contains("Samsung SSD 990 PRO 2TB") && s.contains("2.0TiB"))
        );

        let find_val = |label: &str| {
            drive
                .metrics
                .iter()
                .find(|m| m.label == label)
                .map(|m| m.value.as_str())
        };
        assert_eq!(find_val("Temp"), Some("39°C"));
        assert_eq!(find_val("Wear"), Some("4%"));
        assert_eq!(find_val("Avail. Spare"), Some("100%"));
        assert_eq!(find_val("Data Written"), Some("24.5 TBW"));
        assert_eq!(find_val("Power-On"), Some("1,420 h"));
        assert_eq!(find_val("Media Errors"), Some("0"));
        assert!(find_val("Bad Sectors").is_none());

        // Construct actual widget tree to ensure zero rendering panics.
        drop(view(&ctx));
    }

    // Verify Fahrenheit conversion and Refreshing… disabled button state.
    config.units.temp = TempUnit::Fahrenheit;
    ui.smart_refreshing = true;
    let ctx_f = make_ctx(&config, &snap, &ui, false);
    let model_f = build_storage_tab_model(&ctx_f, None);
    assert_eq!(model_f.smart.cache_status_text, "60s cached");
    assert_eq!(model_f.smart.refresh_label, "Refreshing…");
    assert!(model_f.smart.refresh_disabled);
    let temp_f = model_f.smart.drives[0]
        .metrics
        .iter()
        .find(|m| m.label == "Temp")
        .map(|m| m.value.as_str());
    assert_eq!(temp_f, Some("102°F"));
    drop(view(&ctx_f));
}

#[test]
fn sata_ata_only_drive_omits_nvme_fields_cleanly() {
    let config = PulseConfig::default();
    let mut snap = SystemSnapshot::default();
    snap.storage.smart.push(make_ata_smart("sda"));

    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &ui, false);
    let model = build_storage_tab_model(&ctx, Some(5));

    assert_eq!(model.smart.drives.len(), 1);
    let drive = &model.smart.drives[0];
    assert_eq!(drive.title, "sda");
    assert_eq!(drive.protocol_tag.as_deref(), Some("ATA"));
    assert_eq!(drive.badge, SmartBadgeState::Ok);

    let labels: Vec<&str> = drive.metrics.iter().map(|m| m.label.as_str()).collect();
    assert!(labels.contains(&"Temp"));
    assert!(labels.contains(&"Power-On"));
    assert!(labels.contains(&"Bad Sectors"));
    assert!(labels.contains(&"Power Cycles"));
    // NVMe-only fields must never appear on SATA/ATA drives.
    assert!(!labels.contains(&"Wear"));
    assert!(!labels.contains(&"Avail. Spare"));
    assert!(!labels.contains(&"Data Written"));
    assert!(!labels.contains(&"Data Read"));
    assert!(!labels.contains(&"Media Errors"));
    assert!(!labels.contains(&"Unsafe Off"));

    let poh = drive
        .metrics
        .iter()
        .find(|m| m.label == "Power-On")
        .map(|m| m.value.as_str());
    assert_eq!(poh, Some("12,840 h"));

    let _el = view(&ctx);
}

#[test]
fn smart_warn_flags_every_health_degradation_condition() {
    // 1. healthy == Some(false)
    let mut s_fail = make_nvme_smart("nvme0n1");
    s_fail.healthy = Some(false);
    assert_eq!(evaluate_smart_badge(&s_fail), SmartBadgeState::Critical);
    assert_eq!(evaluate_smart_badge(&s_fail).label(), "SMART WARN");

    // 2. non-empty critical_warnings
    let mut s_crit = make_nvme_smart("nvme0n1");
    s_crit.critical_warnings = vec![String::from("spare_below_threshold")];
    assert_eq!(evaluate_smart_badge(&s_crit), SmartBadgeState::Critical);
    assert_eq!(evaluate_smart_badge(&s_crit).label(), "SMART WARN");

    // 3. non-zero media_errors
    let mut s_media = make_nvme_smart("nvme0n1");
    s_media.media_errors = Some(2);
    assert_eq!(evaluate_smart_badge(&s_media), SmartBadgeState::Warn);
    assert_eq!(evaluate_smart_badge(&s_media).label(), "SMART WARN");

    // 4. percentage_used >= 90 (89 stays OK)
    let mut s_wear = make_nvme_smart("nvme0n1");
    s_wear.percentage_used = Some(89);
    assert_eq!(evaluate_smart_badge(&s_wear), SmartBadgeState::Ok);
    s_wear.percentage_used = Some(90);
    assert_eq!(evaluate_smart_badge(&s_wear), SmartBadgeState::Warn);
    assert_eq!(evaluate_smart_badge(&s_wear).label(), "SMART WARN");

    // 5. avail_spare <= 10 (even when spare_threshold_percent is None)
    let mut s_spare = make_nvme_smart("nvme0n1");
    s_spare.spare_threshold_percent = None;
    s_spare.available_spare_percent = Some(11);
    assert_eq!(evaluate_smart_badge(&s_spare), SmartBadgeState::Ok);
    s_spare.available_spare_percent = Some(10);
    assert_eq!(evaluate_smart_badge(&s_spare), SmartBadgeState::Critical);
    assert_eq!(evaluate_smart_badge(&s_spare).label(), "SMART WARN");

    // 6. ATA bad sectors > 0
    let mut s_ata = make_ata_smart("sda");
    s_ata.bad_sectors = Some(4);
    assert_eq!(evaluate_smart_badge(&s_ata), SmartBadgeState::Warn);
    assert_eq!(evaluate_smart_badge(&s_ata).label(), "SMART WARN");

    // Verify full render in WARN/Critical state with critical warning line & metric tones.
    let config = PulseConfig::default();
    let mut snap = SystemSnapshot::default();
    snap.storage.smart.push(s_crit);
    snap.storage.smart.push(s_ata);
    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &ui, false);
    let model = build_storage_tab_model(&ctx, Some(30));

    assert_eq!(model.smart.overall_severity, AlertSeverity::Critical);
    assert_eq!(
        model.smart.drives[0].warnings_text.as_deref(),
        Some("spare_below_threshold")
    );
    let bad_cell = model.smart.drives[1]
        .metrics
        .iter()
        .find(|m| m.label == "Bad Sectors")
        .expect("ATA bad sectors cell");
    assert_eq!(bad_cell.value, "4");
    assert_eq!(bad_cell.tone, MetricTone::Warn);

    let _el = view(&ctx);
}

#[test]
fn smart_drive_falls_back_to_hwmon_temperature_when_udisks_temp_missing() {
    let config = PulseConfig::default();
    let mut snap = SystemSnapshot::default();
    let mut nvme = make_nvme_smart("nvme0n1");
    nvme.temperature_celsius = None;
    snap.storage.smart.push(nvme);
    snap.hwmon.chips.push(HwmonChip {
        hwmon_dir: String::from("hwmon3"),
        chip_name: String::from("nvme"),
        device_id: String::from("nvme0"),
        device_path: Some(String::from("/sys/class/nvme/nvme0")),
        bus_class: HwmonBusClass::SlowBus,
        sensors: vec![HwmonSensor {
            id: SensorId {
                chip_name: String::from("nvme"),
                device_id: String::from("nvme0"),
                kind: SensorKind::Temperature,
                channel: 1,
            },
            label: String::from("Composite"),
            value: 63.0,
            min: None,
            max: Some(82.0),
            crit: Some(85.0),
            fault: false,
        }],
    });

    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &ui, false);
    let model = build_storage_tab_model(&ctx, None);

    let temp_cell = model.smart.drives[0]
        .metrics
        .iter()
        .find(|m| m.label == "Temp")
        .expect("hwmon fallback temp");
    assert_eq!(temp_cell.value, "63°C");
    assert_eq!(temp_cell.tone, MetricTone::Warn);
    assert_eq!(model.smart.overall_severity, AlertSeverity::Warn);
}

#[test]
fn per_device_throughput_sparklines_and_overflow_beyond_eight_disks() {
    let config = PulseConfig::default();
    let mut snap = SystemSnapshot::default();
    let mut ui = TabUiState::new();

    // Add 10 physical block devices + 1 virtual dm-0 (dm-0 filtered when physical exist).
    for i in 0..10_u32 {
        let name = format!("nvme{i}n1");
        let read_bps = f64::from(i + 1) * 10.0 * 1024.0 * 1024.0;
        let write_bps = f64::from(i + 1) * 5.0 * 1024.0 * 1024.0;
        let kind = match i % 3 {
            0 => DiskKind::Nvme,
            1 => DiskKind::Ssd,
            _ => DiskKind::Hdd,
        };
        snap.storage
            .disks
            .push(make_disk(&name, kind, read_bps, write_bps));

        let mut hist = VecDeque::new();
        hist.push_back((read_bps * 0.5, write_bps * 0.25));
        hist.push_back((read_bps, write_bps));
        ui.disk_histories.insert(name, hist);
    }
    snap.storage
        .disks
        .push(make_disk("dm-0", DiskKind::Virtual, 1024.0, 1024.0));

    let ctx = make_ctx(&config, &snap, &ui, false);
    let model = build_storage_tab_model(&ctx, None);

    // Virtual dm-0 is excluded because physical disks are present.
    assert_eq!(model.throughput.disks.len(), 10);
    assert_eq!(model.throughput.disks[0].kind_tag.as_deref(), Some("NVMe"));
    assert_eq!(model.throughput.disks[1].kind_tag.as_deref(), Some("SSD"));
    assert_eq!(model.throughput.disks[2].kind_tag.as_deref(), Some("HDD"));
    assert_eq!(model.throughput.disks[0].read_text, "R: 10.0 MiB/s");
    assert_eq!(model.throughput.disks[0].write_text, "W: 5.0 MiB/s");
    assert_eq!(
        model.throughput.disks[0].iops_busy_text.as_deref(),
        Some("1.5k IOPS · 28% busy")
    );
    assert_eq!(model.throughput.disks[0].read_series.len(), 2);
    assert_eq!(model.throughput.disks[0].write_series.len(), 2);
    assert!((model.throughput.disks[0].read_series.as_slice()[1] - 1.0).abs() < 1e-4);
    assert!((model.throughput.disks[0].write_series.as_slice()[1] - 0.5).abs() < 1e-4);

    // First 8 devices claim dedicated sparkline caches; devices 9 & 10 gracefully omit canvas.
    for (idx, disk) in model
        .throughput
        .disks
        .iter()
        .enumerate()
        .take(MAX_TAB_STORAGE_SPARKLINES)
    {
        assert_eq!(disk.sparkline_cache_index, Some(idx));
    }
    assert_eq!(model.throughput.disks[8].sparkline_cache_index, None);
    assert_eq!(model.throughput.disks[9].sparkline_cache_index, None);

    // Rendering > 8 disks must never index out of bounds on storage_device_sparklines.
    assert!(model.throughput.disks[0].has_write_activity);
    drop(view(&ctx));
}

#[test]
fn virtual_only_vm_disks_display_when_no_physical_disks_exist() {
    let config = PulseConfig::default();
    let mut snap = SystemSnapshot::default();
    snap.storage.disks.push(make_disk(
        "vda",
        DiskKind::Virtual,
        2.0 * 1024.0 * 1024.0,
        0.0,
    ));
    snap.storage
        .disks
        .push(make_disk("dm-0", DiskKind::Virtual, 0.0, 0.0));

    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &ui, false);
    let model = build_storage_tab_model(&ctx, None);

    assert_eq!(model.throughput.disks.len(), 2);
    assert_eq!(model.throughput.disks[0].kind_tag.as_deref(), Some("Virt"));
    assert!(!model.throughput.disks[0].has_write_activity);
    assert_eq!(model.throughput.disks[1].kind_tag.as_deref(), Some("DM"));
    drop(view(&ctx));
}

#[test]
fn mounted_filesystems_highlight_disk_usage_severity_ro_and_overflow() {
    let mut config = PulseConfig::default();
    config.alerts.disk_usage.warn = 80.0;
    config.alerts.disk_usage.critical = 95.0;
    config.units.size_standard = SizeStandard::Iec;

    let mut snap = SystemSnapshot::default();
    snap.storage
        .mounts
        .push(make_mount("/dev/nvme0n1p3", "/", "ext4", 54.0, false));
    snap.storage.mounts.push(make_mount(
        "/dev/nvme1n1p1",
        "/mnt/games",
        "btrfs",
        86.0,
        false,
    ));
    snap.storage.mounts.push(make_mount(
        "/dev/sda1",
        "/run/media/fernando/ArchiveBackup",
        "ext4",
        97.0,
        true,
    ));
    // Push 11 additional mounts (total 14 > MAX_TAB_STORAGE_MOUNT_BARS = 12).
    for idx in 0..11_usize {
        snap.storage.mounts.push(make_mount(
            &format!("/dev/sdb{}", idx + 1),
            &format!("/mnt/vol{idx}"),
            "xfs",
            30.0,
            false,
        ));
    }

    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &ui, false);
    let model = build_storage_tab_model(&ctx, None);

    assert!(model.mounts.show_section);
    assert_eq!(model.mounts.overall_severity, AlertSeverity::Critical);
    assert_eq!(model.mounts.rows.len(), 14);

    assert_eq!(model.mounts.rows[0].severity, AlertSeverity::Normal);
    assert_eq!(model.mounts.rows[0].percent_text, "54%");
    assert!(!model.mounts.rows[0].read_only);
    assert_eq!(
        model.mounts.rows[0].device_fs_text.as_deref(),
        Some("/dev/nvme0n1p3 · ext4")
    );

    assert_eq!(model.mounts.rows[1].severity, AlertSeverity::Warn);
    assert_eq!(model.mounts.rows[2].severity, AlertSeverity::Critical);
    assert!(model.mounts.rows[2].read_only);
    assert_eq!(model.mounts.rows[2].mount_point, "…/ArchiveBackup");

    for (idx, row) in model
        .mounts
        .rows
        .iter()
        .enumerate()
        .take(MAX_TAB_STORAGE_MOUNT_BARS)
    {
        assert_eq!(row.bar_cache_index, Some(idx));
    }
    assert_eq!(model.mounts.rows[12].bar_cache_index, None);
    assert_eq!(model.mounts.rows[13].bar_cache_index, None);

    // Rendering 14 mounts (> 12 bar caches) must construct cleanly with zero panics.
    let _el = view(&ctx);
}

#[test]
fn flatpak_sandbox_shows_banner_and_cleanly_falls_back_to_udisks_drives() {
    let config = PulseConfig::default();
    let mut snap = SystemSnapshot::default();
    snap.storage.smart.push(make_nvme_smart("nvme0n1"));
    snap.storage
        .disks
        .push(make_disk("nvme0n1", DiskKind::Nvme, 0.0, 0.0));
    // Typical Flatpak sandbox: mounts list is empty after filtering container-internal binds.
    assert_eq!(snap.storage.mounts.len(), 0);

    let ui = TabUiState::new();
    {
        let ctx = make_ctx(&config, &snap, &ui, true);
        let model = build_storage_tab_model(&ctx, Some(8));

        assert!(model.show_flatpak_banner);
        assert!(!model.mounts.show_section);
        assert!(!model.show_empty_devices_card);
        assert_eq!(model.smart.drives.len(), 1);
        assert_eq!(model.throughput.disks.len(), 1);

        drop(view(&ctx));
    }

    // If the Flatpak user explicitly exposed a host mount, show BOTH banner and mounts.
    snap.storage.mounts.push(make_mount(
        "/dev/nvme0n1p3",
        "/mnt/data",
        "ext4",
        40.0,
        false,
    ));
    let ctx_exposed = make_ctx(&config, &snap, &ui, true);
    let model_exposed = build_storage_tab_model(&ctx_exposed, Some(8));
    assert!(model_exposed.show_flatpak_banner);
    assert!(model_exposed.mounts.show_section);
    assert_eq!(model_exposed.mounts.rows.len(), 1);

    drop(view(&ctx_exposed));
}

#[test]
fn empty_storage_state_renders_cleanly_native_and_flatpak() {
    let config = PulseConfig::default();
    let snap = SystemSnapshot::default();
    let ui = TabUiState::new();

    // Native empty state: SMART card (with Refresh + fallback) + No Storage Devices card.
    let ctx_native = make_ctx(&config, &snap, &ui, false);
    let model_native = build_storage_tab_model(&ctx_native, None);
    assert!(!model_native.show_flatpak_banner);
    assert_eq!(model_native.smart.drives.len(), 0);
    assert_eq!(
        model_native.smart.empty_message,
        "UDisks2 SMART telemetry unavailable or awaiting first scan"
    );
    assert!(!model_native.smart.refresh_disabled);
    assert_eq!(model_native.throughput.disks.len(), 0);
    assert!(!model_native.mounts.show_section);
    assert!(model_native.show_empty_devices_card);
    let _el_native = view(&ctx_native);

    // Flatpak empty state: Flatpak banner + SMART card with Refresh button, no broken mount error.
    let ctx_fp = make_ctx(&config, &snap, &ui, true);
    let model_fp = build_storage_tab_model(&ctx_fp, None);
    assert!(model_fp.show_flatpak_banner);
    assert!(!model_fp.mounts.show_section);
    assert!(!model_fp.show_empty_devices_card);
    let _el_fp = view(&ctx_fp);
}

#[test]
fn formatting_helpers_handle_tbw_gib_grouping_ttl_and_non_finite_values() {
    assert_eq!(format_smart_cache_status(60, None), "60s cached");
    assert_eq!(
        format_smart_cache_status(60, Some(0)),
        "60s cached · 0s ago"
    );
    assert_eq!(
        format_smart_cache_status(60, Some(12)),
        "60s cached · 12s ago"
    );
    assert_eq!(
        format_smart_cache_status(120, Some(185)),
        "120s cached · 3m ago"
    );
    assert_eq!(
        format_smart_cache_status(3600, Some(7200)),
        "3600s cached · 2h ago"
    );

    assert_eq!(format_u64_grouped(0), "0");
    assert_eq!(format_u64_grouped(999), "999");
    assert_eq!(format_u64_grouped(1_420), "1,420");
    assert_eq!(format_u64_grouped(1_234_567), "1,234,567");
    assert_eq!(format_power_on_hours(1_420), "1,420 h");

    assert_eq!(format_data_written(0, SizeStandard::Iec), "0 B");
    assert_eq!(
        format_data_written(420 * 1024_u64.pow(3), SizeStandard::Iec),
        "420.0 GiB"
    );
    assert_eq!(
        format_data_written(420 * 1_000_u64.pow(3), SizeStandard::Si),
        "420.0 GB"
    );
    assert_eq!(
        format_data_written(1_500_000_000_000, SizeStandard::Iec),
        "1.5 TBW"
    );
    assert_eq!(
        format_data_written(142_300_000_000_000, SizeStandard::Iec),
        "142 TBW"
    );

    assert_eq!(format_iops(0.2), None);
    assert_eq!(format_iops(f64::NAN), None);
    assert_eq!(format_iops(420.0).as_deref(), Some("420 IOPS"));
    assert_eq!(format_iops(1_460.0).as_deref(), Some("1.5k IOPS"));
    assert_eq!(format_iops(1_260_000.0).as_deref(), Some("1.3M IOPS"));

    assert!((sanitize_rate(f64::NAN) - 0.0).abs() < f64::EPSILON);
    assert!((sanitize_rate(-10.0) - 0.0).abs() < f64::EPSILON);
    assert!((sanitize_percent(f32::INFINITY) - 0.0).abs() < f32::EPSILON);
    assert!((sanitize_percent(150.0) - 100.0).abs() < f32::EPSILON);
}

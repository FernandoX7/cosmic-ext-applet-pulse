// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Unit tests for chart geometry primitives and selective quantized cache invalidation.

use std::collections::{BTreeMap, VecDeque};

use pulse_config::{PulseConfig, Rgba8, TabId};
use pulse_telemetry::{
    BatterySnapshot, BatteryStatus, CoreSnapshot, DiskIoSnapshot, DiskKind, DrmGpuSnapshot,
    FanReading, GpuPowerState, HistoryPoint, HwmonChip, HwmonSensor, InterfaceKind, LinkState,
    MountSnapshot, NetworkInterfaceSnapshot, NvidiaGpuSnapshot, SensorId, SensorKind,
    SmartHealthSnapshot, SystemSnapshot, ZramSnapshot,
};

use crate::views::tabs::HistoryRange;

use super::primitives::simplify_sparkline_points;
use super::*;

#[test]
fn sparkline_series_normalizes_auto_scales_and_caps_at_60() {
    let vals: Vec<f32> = (0_u16..80).map(f32::from).collect();
    let series = SparklineSeries::from_iter_normalized(vals, 100.0);
    assert_eq!(series.len(), SPARKLINE_MAX_SAMPLES);
    // Kept newest 60 samples: 20..80 -> 0.20..0.79
    assert!((series.as_slice()[0] - 0.20).abs() < 1e-4);
    assert!((series.as_slice()[59] - 0.79).abs() < 1e-4);

    let (scaled, peak) =
        SparklineSeries::from_iter_auto_scale([0.0, 500.0, f64::NAN, 2000.0], 1024.0);
    assert!((peak - 2000.0).abs() < 1e-6);
    assert_eq!(scaled.len(), 4);
    assert!((scaled.as_slice()[1] - 0.25).abs() < 1e-4);
    assert!((scaled.as_slice()[2] - 0.0).abs() < 1e-4);
    assert!((scaled.as_slice()[3] - 1.0).abs() < 1e-4);
}

#[test]
fn sparkline_downsampling_compresses_300s_history_into_60_points_zero_heap() {
    assert!(SparklineSeries::from_iter_downsampled(&[], 100.0).is_empty());

    // <= 60 samples preserve exact length without bucketing.
    let short = [0.0_f32, 25.0, f32::NAN, 100.0];
    let short_series = SparklineSeries::from_iter_downsampled(&short, 100.0);
    assert_eq!(short_series.len(), 4);
    assert!((short_series.as_slice()[1] - 0.25).abs() < 1e-5);
    assert!((short_series.as_slice()[2] - 0.0).abs() < 1e-5);
    assert!((short_series.as_slice()[3] - 1.0).abs() < 1e-5);

    // 300 samples (5m @ 1 Hz) downsample cleanly into 60 averaged 5-sample buckets.
    let mut five_min = [0.0_f32; 300];
    for (i, slot) in five_min.iter_mut().enumerate() {
        *slot = if i < 5 {
            20.0
        } else if i >= 295 {
            80.0
        } else {
            50.0
        };
    }
    let ds = SparklineSeries::from_iter_downsampled(&five_min, 100.0);
    assert_eq!(ds.len(), SPARKLINE_MAX_SAMPLES);
    assert!((ds.as_slice()[0] - 0.20).abs() < 1e-5);
    assert!((ds.as_slice()[30] - 0.50).abs() < 1e-5);
    assert!((ds.as_slice()[59] - 0.80).abs() < 1e-5);

    // f64 auto-scale downsampling over 300 points.
    let mut rates = [0.0_f64; 300];
    for slot in &mut rates[295..300] {
        *slot = 4096.0;
    }
    let (rate_series, peak) = SparklineSeries::from_slice_auto_scale_downsampled(&rates, 512.0);
    assert_eq!(rate_series.len(), SPARKLINE_MAX_SAMPLES);
    assert!((peak - 4096.0).abs() < 1e-6);
    assert!((rate_series.as_slice()[0] - 0.0).abs() < 1e-5);
    assert!((rate_series.as_slice()[59] - 1.0).abs() < 1e-5);

    // Dual-series shared ceiling auto-scaling.
    let (rx, tx, pair_peak) =
        SparklineSeries::from_iter_pair_auto_scale([(1000.0, 500.0), (2000.0, 4000.0)], 1024.0);
    assert!((pair_peak - 4000.0).abs() < 1e-6);
    assert_eq!(rx.len(), 2);
    assert_eq!(tx.len(), 2);
    assert!((rx.as_slice()[1] - 0.5).abs() < 1e-5);
    assert!((tx.as_slice()[1] - 1.0).abs() < 1e-5);

    // TabChartCaches constructs and clears cleanly.
    let mut tab_caches = TabChartCaches::new();
    tab_caches.clear_all();
}

#[test]
fn sparkline_point_simplifier_collapses_flat_runs_without_losing_spikes() {
    let flat_zero = [0.0_f32; 60];
    let (pts, count, above) = simplify_sparkline_points(&flat_zero, 2.0, 40.0, 180.0, 35.0);
    assert_eq!(
        count, 2,
        "60 identical zero samples should collapse to 2 endpoints"
    );
    assert!(!above, "all-zero series has zero area above baseline");
    assert!((pts[0].x - 2.0).abs() < 1e-4);
    assert!((pts[1].x - 182.0).abs() < 1e-4);

    let mut spiked = [0.0_f32; 60];
    spiked[30] = 0.8;
    let (_, spike_count, spike_above) = simplify_sparkline_points(&spiked, 2.0, 40.0, 180.0, 35.0);
    assert!(spike_above);
    assert!(
        spike_count <= 5,
        "flat zero + single spike should collapse to <= 5 vertices, got {spike_count}"
    );
}

#[test]
fn core_grid_layout_handles_24_core_pe_and_edge_counts() {
    assert_eq!(compute_core_grid_layout(0), (0, 0));
    assert_eq!(compute_core_grid_layout(4), (1, 4));
    assert_eq!(compute_core_grid_layout(8), (1, 8));
    assert_eq!(compute_core_grid_layout(16), (2, 8));
    assert_eq!(compute_core_grid_layout(24), (2, 12));
    assert_eq!(compute_core_grid_layout(32), (3, 11));
    assert_eq!(compute_core_grid_layout(64), (4, 16));
    assert_eq!(compute_core_grid_layout(128), (4, 16));
}

#[test]
fn donut_fraction_normalization_clamps_overflow_and_non_finite() {
    let segs = [
        DonutSegment::new(0.8, Rgba8::WHITE),
        DonutSegment::new(0.6, Rgba8::BLACK),
        DonutSegment::new(f32::NAN, Rgba8::BLACK),
    ];
    let norm = normalize_donut_fractions(&segs);
    let sum: f32 = norm[..3].iter().sum();
    assert!((sum - 1.0).abs() < 1e-5);
    assert!((norm[0] - (0.8 / 1.4)).abs() < 1e-4);
    assert!((norm[1] - (0.6 / 1.4)).abs() < 1e-4);
    assert!((norm[2] - 0.0).abs() < 1e-6);
}

#[test]
fn overview_chart_caches_invalidate_selectively_per_mutated_card() {
    let mut caches = OverviewChartCaches::new();
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(25.0);
    snap.cpu.cores = vec![
        CoreSnapshot {
            core_id: 0,
            usage_percent: Some(20.0),
            online: true,
            ..Default::default()
        },
        CoreSnapshot {
            core_id: 1,
            usage_percent: Some(30.0),
            online: true,
            ..Default::default()
        },
    ];
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        power_state: GpuPowerState::Active,
        gpu_util_percent: Some(10),
        vram_used_bytes: Some(2 * 1024 * 1024 * 1024),
        vram_total_bytes: Some(24 * 1024 * 1024 * 1024),
        ..Default::default()
    });
    for idx in 0..MAX_OVERVIEW_FAN_GAUGES {
        #[allow(clippy::cast_possible_truncation)]
        let chan = (idx + 1) as u32;
        snap.hwmon.fans.push(FanReading {
            id: SensorId {
                chip_name: String::from("acpi_fan"),
                device_id: format!("INTC1063:0{idx}"),
                kind: SensorKind::Fan,
                channel: chan,
            },
            chip_name: String::from("acpi_fan"),
            device_id: format!("INTC1063:0{idx}"),
            label: format!("Fan {chan}"),
            rpm: 2000 + chan * 200,
            min_rpm: Some(0),
            max_rpm: Some(5000),
            target_rpm: None,
            pwm_percent: Some(40.0),
            fault: false,
        });
    }
    snap.memory.total_kib = 32 * 1024 * 1024;
    snap.memory.used_kib = 12 * 1024 * 1024;
    snap.memory.cached_kib = 4 * 1024 * 1024;
    for idx in 0..MAX_OVERVIEW_MOUNT_BARS {
        #[allow(clippy::cast_precision_loss)]
        let pct = 20.0 + (idx as f32) * 10.0;
        snap.storage.mounts.push(MountSnapshot {
            device: format!("/dev/nvme0n1p{}", idx + 1),
            mount_point: if idx == 0 {
                String::from("/")
            } else {
                format!("/mnt/vol{idx}")
            },
            fs_type: String::from("ext4"),
            total_bytes: 1_000_000_000,
            used_bytes: 400_000_000,
            available_bytes: 600_000_000,
            usage_percent: pct,
            read_only: false,
        });
    }

    let hist = vec![HistoryPoint::from_snapshot(&snap)];

    // Tick 1: cold start invalidates all caches (including all 6 fan & 6 mount slots).
    let first = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(first.cpu_sparkline && first.memory_donut && first.gpu_vram_bar);
    assert!(first.fan_gauges.iter().all(|&b| b));
    assert!(first.storage_mount_bars.iter().all(|&b| b));

    // Tick 2: identical snapshot & history -> ZERO caches cleared!
    let steady = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(!steady.any());

    // Tick 3: mutate ONLY core 0 load -> ONLY cpu_core_grid clears!
    snap.cpu.cores[0].usage_percent = Some(82.0);
    let core_only = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(core_only.cpu_core_grid);
    assert!(!core_only.cpu_sparkline);
    assert!(!core_only.gpu_sparkline);
    assert!(!core_only.gpu_vram_bar);
    assert!(!core_only.memory_donut);
    assert!(core_only.fan_gauges.iter().all(|&b| !b));
    assert!(core_only.storage_mount_bars.iter().all(|&b| !b));

    // Tick 4: mutate ONLY fan slot 5 (6th fan) -> ONLY fan_gauges[5] clears (zero aliasing)!
    snap.hwmon.fans[5].rpm = 3800;
    let fan_only = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(fan_only.fan_gauges[5]);
    assert!(fan_only.fan_gauges[..5].iter().all(|&b| !b));
    assert!(!fan_only.cpu_core_grid);
    assert!(!fan_only.memory_donut);

    // Tick 5: mutate ONLY mount slot 5 (6th mount) -> ONLY storage_mount_bars[5] clears!
    snap.storage.mounts[5].usage_percent = 87.5;
    let mount_only = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(mount_only.storage_mount_bars[5]);
    assert!(mount_only.storage_mount_bars[..5].iter().all(|&b| !b));
    assert!(!mount_only.storage_io_sparkline);

    // Tick 6: generation bump (theme/config reload) -> clears ALL caches!
    let gen_bump = caches.invalidate_for_update(&snap, &hist, 1);
    assert!(gen_bump.cpu_sparkline && gen_bump.gpu_vram_bar && gen_bump.memory_donut);
    assert!(gen_bump.fan_gauges.iter().all(|&b| b));
    assert!(gen_bump.storage_mount_bars.iter().all(|&b| b));

    // Popup close: clear_all resets fingerprint so next open starts fresh.
    caches.clear_all();
    let after_reopen = caches.invalidate_for_update(&snap, &hist, 1);
    assert!(after_reopen.cpu_sparkline && after_reopen.storage_mount_bars[5]);
}

#[test]
fn overview_chart_caches_track_hybrid_gpu_zram_shmem_and_smart_mutations() {
    let mut caches = OverviewChartCaches::new();
    let mut snap = SystemSnapshot::default();
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        power_state: GpuPowerState::SuspendedD3,
        ..Default::default()
    });
    snap.drm_gpus.push(DrmGpuSnapshot {
        card_name: String::from("card1"),
        power_state: GpuPowerState::Active,
        gpu_busy_percent: Some(15.0),
        gtt_used_bytes: Some(512 * 1024 * 1024),
        gtt_total_bytes: Some(8 * 1024 * 1024 * 1024),
        ..Default::default()
    });
    snap.memory.total_kib = 32 * 1024 * 1024;
    snap.memory.used_kib = 12 * 1024 * 1024;
    snap.memory.cached_kib = 4 * 1024 * 1024;
    snap.memory.shmem_kib = 512 * 1024;
    snap.memory.slab_reclaimable_kib = 256 * 1024;
    snap.memory.zram_devices.push(ZramSnapshot {
        name: String::from("zram0"),
        disksize_bytes: 16 * 1024 * 1024 * 1024,
        orig_data_size_bytes: 2 * 1024 * 1024 * 1024,
        compr_data_size_bytes: 700 * 1024 * 1024,
        mem_used_total_bytes: 750 * 1024 * 1024,
        ..Default::default()
    });
    snap.storage.smart.push(SmartHealthSnapshot {
        device_name: String::from("nvme0n1"),
        healthy: Some(true),
        temperature_celsius: Some(38.0),
        ..Default::default()
    });
    let hist = vec![HistoryPoint::from_snapshot(&snap)];

    let _ = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(!caches.invalidate_for_update(&snap, &hist, 0).any());

    // 1. Companion DRM GPU busy % changes while NVIDIA stays SuspendedD3 -> gpu_sparkline clears.
    snap.drm_gpus[0].gpu_busy_percent = Some(48.0);
    let drm_busy = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(drm_busy.gpu_sparkline);
    assert!(!drm_busy.gpu_vram_bar);
    assert!(!drm_busy.memory_donut);

    // 2. DRM GTT usage changes -> gpu_vram_bar clears cleanly.
    snap.drm_gpus[0].gtt_used_bytes = Some(2 * 1024 * 1024 * 1024);
    let drm_gtt = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(drm_gtt.gpu_vram_bar);
    assert!(!drm_gtt.gpu_sparkline);

    // 3. Memory shmem_kib / slab_reclaimable_kib changes -> ONLY memory_donut clears.
    snap.memory.shmem_kib = 1024 * 1024;
    let mem_shmem = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(mem_shmem.memory_donut);
    assert!(!mem_shmem.memory_swap_bar);
    assert!(!mem_shmem.cpu_sparkline);

    // 4. ZRAM mem_used_total_bytes changes -> ONLY memory_swap_bar clears.
    snap.memory.zram_devices[0].mem_used_total_bytes = 1_500 * 1024 * 1024;
    let zram_change = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(zram_change.memory_swap_bar);
    assert!(!zram_change.memory_donut);

    // 5. SMART health transitions to warning -> ONLY storage_io_sparkline clears.
    snap.storage.smart[0].healthy = Some(false);
    let smart_warn = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(smart_warn.storage_io_sparkline);
    assert!(!smart_warn.memory_swap_bar);
    assert!(!smart_warn.gpu_vram_bar);
}

#[test]
fn overview_chart_caches_avoid_false_positive_clears_on_sub_pixel_jitter() {
    let mut caches = OverviewChartCaches::new();
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(10.1);
    snap.cpu.coretemp.package_celsius = Some(46.0);
    snap.memory.total_kib = 32 * 1024 * 1024;
    snap.memory.used_kib = 12 * 1024 * 1024;
    snap.memory.cached_kib = 4 * 1024 * 1024;
    snap.memory.usage_percent = 37.5;
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        power_state: GpuPowerState::Active,
        gpu_util_percent: Some(5),
        temperature_celsius: Some(42.1),
        vram_used_bytes: Some(2 * 1024 * 1024 * 1024),
        vram_total_bytes: Some(24 * 1024 * 1024 * 1024),
        ..Default::default()
    });
    // Include both DDR5 DIMM temp (primary thermal bar) and coretemp (excluded from thermal bars).
    snap.hwmon.chips.push(HwmonChip {
        chip_name: String::from("spd5118"),
        device_id: String::from("10-0050"),
        sensors: vec![HwmonSensor {
            id: SensorId {
                chip_name: String::from("spd5118"),
                device_id: String::from("10-0050"),
                kind: SensorKind::Temperature,
                channel: 1,
            },
            label: String::from("temp1"),
            value: 38.0,
            min: None,
            max: None,
            crit: None,
            fault: false,
        }],
        ..Default::default()
    });
    snap.hwmon.chips.push(HwmonChip {
        chip_name: String::from("coretemp"),
        device_id: String::from("coretemp.0"),
        sensors: vec![HwmonSensor {
            id: SensorId {
                chip_name: String::from("coretemp"),
                device_id: String::from("coretemp.0"),
                kind: SensorKind::Temperature,
                channel: 1,
            },
            label: String::from("Package id 0"),
            value: 52.0,
            min: None,
            max: None,
            crit: None,
            fault: false,
        }],
        ..Default::default()
    });
    let hist = vec![HistoryPoint::from_snapshot(&snap)];

    let _ = caches.invalidate_for_update(&snap, &hist, 0);

    // Sub-pixel / irrelevant jitter:
    // - CPU package temp +1.2°C (cpu_sparkline doesn't render temp)
    // - coretemp hwmon +4.0°C (excluded from thermal bars because DDR5 primary exists)
    // - GPU temp +0.2°C (rounds to same whole degree 42°C)
    // - GPU VRAM +2 MiB out of 24 GiB (< 0.01% of bar)
    // - Memory page cache +8 MiB out of 32 GiB (< 0.03% of donut)
    snap.cpu.coretemp.package_celsius = Some(47.2);
    snap.hwmon.chips[1].sensors[0].value = 56.0;
    snap.nvidia_gpus[0].temperature_celsius = Some(42.3);
    snap.nvidia_gpus[0].vram_used_bytes = Some(2 * 1024 * 1024 * 1024 + 2 * 1024 * 1024);
    snap.memory.cached_kib += 8 * 1024;
    let jitter = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(
        !jitter.any(),
        "sub-pixel & unrelated jitter must not trigger false-positive cache clears: {jitter:?}"
    );

    // Real DDR5 temperature jump -> ONLY thermal_bars[0] clears!
    snap.hwmon.chips[0].sensors[0].value = 41.5;
    let dimm_jump = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(dimm_jump.thermal_bars[0]);
    assert!(!dimm_jump.thermal_bars[1]);
    assert!(!dimm_jump.thermal_bars[2]);
    assert!(!dimm_jump.cpu_sparkline);
    assert!(!dimm_jump.memory_donut);
}

#[test]
fn overview_chart_caches_invalidate_when_overflow_fan_or_mount_mutates() {
    let mut caches = OverviewChartCaches::new();
    let mut snap = SystemSnapshot::default();

    // Populate 8 fans (> MAX_OVERVIEW_FAN_GAUGES = 6) and 8 mounts (> MAX_OVERVIEW_MOUNT_BARS = 6).
    for idx in 0..8_usize {
        #[allow(clippy::cast_possible_truncation)]
        let chan = (idx + 1) as u32;
        snap.hwmon.fans.push(FanReading {
            id: SensorId {
                chip_name: String::from("nct6775"),
                device_id: String::from("platform/nct6775.656"),
                kind: SensorKind::Fan,
                channel: chan,
            },
            chip_name: String::from("nct6775"),
            device_id: String::from("platform/nct6775.656"),
            label: format!("Fan {chan}"),
            rpm: 1200 + chan * 100,
            min_rpm: Some(0),
            max_rpm: Some(4000),
            target_rpm: None,
            pwm_percent: Some(30.0),
            fault: false,
        });
        #[allow(clippy::cast_precision_loss)]
        let pct = 15.0 + (idx as f32) * 8.0;
        snap.storage.mounts.push(MountSnapshot {
            device: format!("/dev/nvme0n1p{chan}"),
            mount_point: format!("/mnt/vol{chan}"),
            fs_type: String::from("ext4"),
            total_bytes: 1_000_000_000,
            used_bytes: 200_000_000,
            available_bytes: 800_000_000,
            usage_percent: pct,
            read_only: false,
        });
    }
    let hist = vec![HistoryPoint::from_snapshot(&snap)];

    let _ = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(!caches.invalidate_for_update(&snap, &hist, 0).any());

    // Mutating fan index 7 (raw index >= 6, which can occupy an unused slot when an
    // earlier fan is hidden) must invalidate fan gauge caches without touching other cards.
    snap.hwmon.fans[7].rpm = 2950;
    let overflow_fan = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(overflow_fan.fan_gauges.iter().all(|&b| b));
    assert!(!overflow_fan.cpu_sparkline);
    assert!(!overflow_fan.memory_donut);
    assert!(overflow_fan.storage_mount_bars.iter().all(|&b| !b));

    // Steady tick after overflow mutation clears nothing.
    assert!(!caches.invalidate_for_update(&snap, &hist, 0).any());

    // Mutating mount index 7 (raw index >= 6) must invalidate mount bar caches cleanly.
    snap.storage.mounts[7].usage_percent = 91.5;
    let overflow_mount = caches.invalidate_for_update(&snap, &hist, 0);
    assert!(overflow_mount.storage_mount_bars.iter().all(|&b| b));
    assert!(overflow_mount.fan_gauges.iter().all(|&b| !b));
    assert!(!overflow_mount.storage_io_sparkline);
}

fn make_tab_inputs<'a>(
    cpu_range: HistoryRange,
    mem_range: HistoryRange,
    gpu_key: Option<&'a str>,
    disks: &'a BTreeMap<String, VecDeque<(f64, f64)>>,
    nics: &'a BTreeMap<String, VecDeque<(f64, f64)>>,
    cfg: &'a PulseConfig,
) -> TabCacheInputs<'a> {
    TabCacheInputs {
        cpu_history_range: cpu_range,
        memory_history_range: mem_range,
        selected_gpu_key: gpu_key,
        disk_histories: disks,
        nic_histories: nics,
        config: Some(cfg),
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn tab_chart_caches_invalidate_selectively_by_active_tab_and_mutated_slot() {
    let mut caches = TabChartCaches::new();
    let mut snap = SystemSnapshot::default();
    let cfg = PulseConfig::default();

    // CPU
    snap.cpu.usage_percent = Some(22.0);
    snap.cpu.cores = vec![
        CoreSnapshot {
            core_id: 0,
            usage_percent: Some(15.0),
            online: true,
            ..Default::default()
        },
        CoreSnapshot {
            core_id: 1,
            usage_percent: Some(25.0),
            online: true,
            ..Default::default()
        },
    ];
    // GPU
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        power_state: GpuPowerState::Active,
        gpu_util_percent: Some(18),
        temperature_celsius: Some(50.0),
        power_draw_watts: Some(45.0),
        power_limit_watts: Some(300.0),
        vram_used_bytes: Some(4 * 1024 * 1024 * 1024),
        vram_total_bytes: Some(24 * 1024 * 1024 * 1024),
        ..Default::default()
    });
    // Sensors (2 fans)
    for idx in 0..2_u32 {
        snap.hwmon.fans.push(FanReading {
            id: SensorId {
                chip_name: String::from("acpi_fan"),
                device_id: format!("FAN{idx}"),
                kind: SensorKind::Fan,
                channel: idx + 1,
            },
            chip_name: String::from("acpi_fan"),
            device_id: format!("FAN{idx}"),
            label: format!("Fan {}", idx + 1),
            rpm: 1500 + idx * 300,
            min_rpm: Some(0),
            max_rpm: Some(5000),
            target_rpm: None,
            pwm_percent: Some(35.0),
            fault: false,
        });
    }
    // Memory
    snap.memory.total_kib = 32 * 1024 * 1024;
    snap.memory.used_kib = 10 * 1024 * 1024;
    snap.memory.cached_kib = 4 * 1024 * 1024;
    snap.memory.usage_percent = 31.2;
    snap.memory.swap_total_kib = 8 * 1024 * 1024;
    snap.memory.swap_used_kib = 512 * 1024;
    // Storage (2 physical disks, 2 mounts)
    snap.storage.disks.push(DiskIoSnapshot {
        name: String::from("nvme0n1"),
        kind: DiskKind::Nvme,
        read_bytes_per_sec: 512_000.0,
        write_bytes_per_sec: 128_000.0,
        ..Default::default()
    });
    snap.storage.disks.push(DiskIoSnapshot {
        name: String::from("nvme1n1"),
        kind: DiskKind::Nvme,
        read_bytes_per_sec: 0.0,
        write_bytes_per_sec: 0.0,
        ..Default::default()
    });
    snap.storage.mounts.push(MountSnapshot {
        mount_point: String::from("/"),
        usage_percent: 45.0,
        ..Default::default()
    });
    snap.storage.mounts.push(MountSnapshot {
        mount_point: String::from("/home"),
        usage_percent: 60.0,
        ..Default::default()
    });
    // Network (2 physical NICs)
    snap.network.primary_interface = Some(String::from("wlp1s0"));
    snap.network.interfaces.push(NetworkInterfaceSnapshot {
        name: String::from("enp0s31f6"),
        kind: InterfaceKind::Ethernet,
        link_state: LinkState::Down,
        ..Default::default()
    });
    snap.network.interfaces.push(NetworkInterfaceSnapshot {
        name: String::from("wlp1s0"),
        kind: InterfaceKind::Wifi,
        link_state: LinkState::Up,
        carrier: Some(true),
        rx_bytes_per_sec: 200_000.0,
        tx_bytes_per_sec: 50_000.0,
        ..Default::default()
    });
    // Power
    snap.power.ac_online = Some(false);
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        present: true,
        status: BatteryStatus::Discharging,
        capacity_percent: Some(72.0),
        health_percent: Some(96.5),
        ..Default::default()
    });

    let hist60 = vec![HistoryPoint::from_snapshot(&snap)];
    let mut hist300 = vec![HistoryPoint::from_snapshot(&snap); 120];
    let mut disk_histories = BTreeMap::new();
    disk_histories.insert(
        String::from("nvme0n1"),
        VecDeque::from([(512_000.0, 128_000.0)]),
    );
    disk_histories.insert(String::from("nvme1n1"), VecDeque::from([(0.0, 0.0)]));
    let mut nic_histories = BTreeMap::new();
    nic_histories.insert(
        String::from("wlp1s0"),
        VecDeque::from([(200_000.0, 50_000.0)]),
    );
    nic_histories.insert(String::from("enp0s31f6"), VecDeque::from([(0.0, 0.0)]));

    // 1. Overview & Settings tabs never clear any detail-tab caches.
    let ov_inv = caches.invalidate_for_active_tab(
        TabId::Overview,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Sec60,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(!ov_inv.any());

    // 2. CPU tab: cold start clears ONLY CPU caches; steady tick clears ZERO; core-only
    //    mutation clears ONLY cpu_core_bars; range switch 60s -> 5m clears ONLY cpu_sparkline!
    let cpu_cold = caches.invalidate_for_active_tab(
        TabId::Cpu,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Sec60,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(cpu_cold.cpu_sparkline && cpu_cold.cpu_core_bars);
    assert!(!cpu_cold.gpu_sparkline && !cpu_cold.memory_donut);

    assert!(
        !caches
            .invalidate_for_active_tab(
                TabId::Cpu,
                &snap,
                &hist60,
                &hist300,
                make_tab_inputs(
                    HistoryRange::Sec60,
                    HistoryRange::Sec60,
                    None,
                    &disk_histories,
                    &nic_histories,
                    &cfg,
                ),
                0,
            )
            .any()
    );

    snap.cpu.cores[0].usage_percent = Some(77.0);
    let cpu_core = caches.invalidate_for_active_tab(
        TabId::Cpu,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Sec60,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(cpu_core.cpu_core_bars && !cpu_core.cpu_sparkline);

    hist300[0].cpu_percent = Some(88.0);
    let cpu_range_inv = caches.invalidate_for_active_tab(
        TabId::Cpu,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(cpu_range_inv.cpu_sparkline && !cpu_range_inv.cpu_core_bars);

    // 3. GPU tab: mutating ONLY power_draw_watts clears ONLY gpu_power_bar!
    let _ = caches.invalidate_for_active_tab(
        TabId::Gpu,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    snap.nvidia_gpus[0].power_draw_watts = Some(190.0);
    let gpu_power = caches.invalidate_for_active_tab(
        TabId::Gpu,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(gpu_power.gpu_power_bar);
    assert!(!gpu_power.gpu_sparkline);
    assert!(!gpu_power.gpu_vram_bar);

    // 4. Sensors tab: mutating ONLY Fan 2 clears ONLY sensor_fan_gauges[1]!
    let _ = caches.invalidate_for_active_tab(
        TabId::Sensors,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    snap.hwmon.fans[1].rpm = 3100;
    let fan2 = caches.invalidate_for_active_tab(
        TabId::Sensors,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(fan2.sensor_fan_gauges[1]);
    assert!(!fan2.sensor_fan_gauges[0]);

    // 5. Storage tab: mutating ONLY disk 1 history clears ONLY storage_device_sparklines[1]!
    let _ = caches.invalidate_for_active_tab(
        TabId::Storage,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    disk_histories
        .get_mut("nvme1n1")
        .unwrap()
        .push_back((10_000_000.0, 0.0));
    let disk1 = caches.invalidate_for_active_tab(
        TabId::Storage,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(disk1.storage_device_sparklines[1]);
    assert!(!disk1.storage_device_sparklines[0]);
    assert!(disk1.storage_mount_bars.iter().all(|&b| !b));

    // 6. Network tab: smart-sorted wlp1s0 is slot 0, enp0s31f6 is slot 1;
    //    mutating ONLY wlp1s0 clears ONLY net_nic_sparklines[0]!
    let _ = caches.invalidate_for_active_tab(
        TabId::Network,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    nic_histories
        .get_mut("wlp1s0")
        .unwrap()
        .push_back((8_000_000.0, 1_000_000.0));
    let wifi_only = caches.invalidate_for_active_tab(
        TabId::Network,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(wifi_only.net_nic_sparklines[0]);
    assert!(!wifi_only.net_nic_sparklines[1]);

    // 7. Power tab: mutating ONLY battery capacity clears ONLY power_battery_bar (not power_health_bar)!
    let _ = caches.invalidate_for_active_tab(
        TabId::Power,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    snap.power.batteries[0].capacity_percent = Some(70.0);
    let bat_only = caches.invalidate_for_active_tab(
        TabId::Power,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        0,
    );
    assert!(bat_only.power_battery_bar && !bat_only.power_health_bar);

    // 8. Generation bump clears ALL 7 tabs' caches and primes active tab so next steady tick is clean!
    let gen_inv = caches.invalidate_for_update(
        TabId::Power,
        &snap,
        &hist60,
        &hist300,
        make_tab_inputs(
            HistoryRange::Min5,
            HistoryRange::Sec60,
            None,
            &disk_histories,
            &nic_histories,
            &cfg,
        ),
        1,
    );
    assert!(gen_inv.cpu_sparkline && gen_inv.gpu_vram_bar && gen_inv.power_health_bar);
    assert!(
        !caches
            .invalidate_for_update(
                TabId::Power,
                &snap,
                &hist60,
                &hist300,
                make_tab_inputs(
                    HistoryRange::Min5,
                    HistoryRange::Sec60,
                    None,
                    &disk_histories,
                    &nic_histories,
                    &cfg,
                ),
                1,
            )
            .any()
    );
}

#[test]
fn high_core_count_bucketing_and_five_digit_fan_rpm_formatting() {
    // 128-core Threadripper / Ampere Altra workstation evenly averages into 64 bins.
    let mut cores = [20.0_f32; 128];
    cores[0] = 100.0;
    cores[1] = 80.0;
    cores[126] = 60.0;
    cores[127] = 40.0;
    let bucketed = PerCoreValues::from_percentages(cores.iter().copied());
    assert_eq!(bucketed.len(), 64);
    assert!((bucketed.as_slice()[0] - 0.90).abs() < 1e-4);
    assert!((bucketed.as_slice()[1] - 0.20).abs() < 1e-4);
    assert!((bucketed.as_slice()[63] - 0.50).abs() < 1e-4);

    // 5-digit server/rack/blower fan RPMs compact to `"10.4k"` so gauge centers never clip.
    assert_eq!(format_gauge_rpm(0), "0");
    assert_eq!(format_gauge_rpm(2_400), "2400");
    assert_eq!(format_gauge_rpm(9_999), "9999");
    assert_eq!(format_gauge_rpm(10_400), "10.4k");
    assert_eq!(format_gauge_rpm(15_000), "15.0k");
}

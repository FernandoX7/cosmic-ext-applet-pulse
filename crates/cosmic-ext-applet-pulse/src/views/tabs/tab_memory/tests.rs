// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use pulse_config::{AlertSeverity, PulseConfig, SizeStandard};
use pulse_telemetry::{
    HistoryPoint, MemorySnapshot, ProcessMemoryUsage, SwapDeviceKind, SwapDeviceSnapshot,
    ZramSnapshot,
};

use pulse_config::{PaletteId, ThemeContext};
use pulse_telemetry::SystemSnapshot;

use super::*;
use crate::views::tabs::TabUiState;

const GIB_KIB: u64 = 1024 * 1024;
const MIB_KIB: u64 = 1024;
const GIB_BYTES: u64 = 1024 * 1024 * 1024;
const MIB_BYTES: u64 = 1024 * 1024;

fn make_full_snapshot() -> SystemSnapshot {
    let mut snap = SystemSnapshot::default();
    let total_kib = 32 * GIB_KIB;
    let available_kib = 14 * GIB_KIB;
    let used_kib = total_kib - available_kib; // 18 GiB

    snap.memory = MemorySnapshot {
        total_kib,
        free_kib: 4 * GIB_KIB,
        available_kib,
        used_kib,
        buffers_kib: 512 * MIB_KIB,
        cached_kib: 9 * GIB_KIB,
        slab_reclaimable_kib: 1_280 * MIB_KIB,
        slab_kib: 2 * GIB_KIB,
        shmem_kib: 768 * MIB_KIB,
        active_kib: 15 * GIB_KIB,
        inactive_kib: 8 * GIB_KIB,
        dirty_kib: 24 * MIB_KIB,
        writeback_kib: 4 * MIB_KIB,
        usage_percent: 56.25,
        swap_total_kib: 20 * GIB_KIB,
        swap_free_kib: 17 * GIB_KIB,
        swap_used_kib: 3 * GIB_KIB,
        swap_cached_kib: 128 * MIB_KIB,
        swap_usage_percent: 15.0,
        zswap_kib: 0,
        zswapped_kib: 0,
        swap_devices: vec![
            SwapDeviceSnapshot {
                path: String::from("/dev/zram0"),
                kind: SwapDeviceKind::Zram,
                size_kib: 16 * GIB_KIB,
                used_kib: 2_560 * MIB_KIB, // 2.5 GiB
                priority: 100,
            },
            SwapDeviceSnapshot {
                path: String::from("/swapfile"),
                kind: SwapDeviceKind::File,
                size_kib: 4 * GIB_KIB,
                used_kib: 512 * MIB_KIB, // 0.5 GiB
                priority: -2,
            },
        ],
        zram_devices: vec![ZramSnapshot {
            name: String::from("zram0"),
            disksize_bytes: 16 * GIB_BYTES,
            algorithm: Some(String::from("zstd")),
            orig_data_size_bytes: 3_420 * MIB_BYTES,
            compr_data_size_bytes: 1_000 * MIB_BYTES,
            mem_used_total_bytes: 1_050 * MIB_BYTES,
            mem_limit_bytes: 0,
            mem_used_max_bytes: 1_200 * MIB_BYTES,
            ..Default::default()
        }],
        top_processes: vec![
            ProcessMemoryUsage {
                pid: 4120,
                name: String::from("firefox-bin"),
                rss_kib: 4 * GIB_KIB,
                pss_kib: Some(3_584 * MIB_KIB),
                shared_kib: 512 * MIB_KIB,
                memory_percent: 12.5,
            },
            ProcessMemoryUsage {
                pid: 5201,
                name: String::from("rust-analyzer-very-long-process-name-for-truncation"),
                rss_kib: 2_048 * MIB_KIB,
                pss_kib: None,
                shared_kib: 128 * MIB_KIB,
                memory_percent: 6.25,
            },
        ],
    };
    snap
}

fn make_history(count: usize, start_pct: f32, step: f32) -> Vec<HistoryPoint> {
    (0..count)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let pct = (start_pct + i as f32 * step).clamp(0.0, 100.0);
            HistoryPoint {
                timestamp_us: (i as u64) * 1_000_000,
                memory_percent: Some(pct),
                ..Default::default()
            }
        })
        .collect()
}

#[test]
fn full_snapshot_builds_breakdown_zram_priority_swapfile_and_renders() {
    let config = PulseConfig::default();
    let snap = make_full_snapshot();
    let h60 = make_history(60, 40.0, 0.25);
    let h300 = make_history(300, 20.0, 0.1);
    let ui = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &snap,
        &h60,
        &h300,
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );

    let model = build_memory_tab_model(&ctx);

    // Hero RAM breakdown & non-overlapping donut partition invariant.
    assert!(model.hero.has_mem);
    assert_eq!(model.hero.used_of_total_text, "18.0 / 32.0 GiB");
    assert_eq!(model.hero.usage_pct_text, "56.2%");
    assert_eq!(model.hero.donut_center_primary, "56%");
    assert_eq!(
        model.hero.donut_center_secondary.as_deref(),
        Some("18.0GiB")
    );
    assert_eq!(
        model.hero.breakdown.used_kib
            + model.hero.breakdown.cache_kib
            + model.hero.breakdown.free_kib,
        snap.memory.total_kib
    );
    assert!(model.hero.breakdown.used_frac + model.hero.breakdown.cache_frac <= 1.0 + 1e-6);
    assert_eq!(model.hero.rows.active, "15.0 GiB");
    assert_eq!(model.hero.rows.inactive, "8.0 GiB");
    assert_eq!(model.hero.rows.cached, "9.0 GiB");
    assert_eq!(model.hero.rows.buffers, "512.0 MiB");
    assert_eq!(model.hero.rows.available, "14.0 GiB");
    assert_eq!(model.hero.rows.usable_total, "32.0 GiB");
    assert_eq!(model.hero.rows.slab, "2.0 GiB (1.2 GiB recl.)");
    assert_eq!(model.hero.rows.shared.as_deref(), Some("768.0 MiB"));
    assert_eq!(
        model.hero.rows.dirty.as_deref(),
        Some("24.0 MiB (4.0 MiB wb)")
    );

    // ZRAM compression ratio, savings, algorithm, and correlated `/dev/zram0` swap priority.
    assert_eq!(model.zram_devices.len(), 1);
    let z0 = &model.zram_devices[0];
    assert_eq!(z0.name, "zram0");
    assert_eq!(z0.algorithm.as_deref(), Some("zstd"));
    assert_eq!(z0.disksize_text, "16.0 GiB");
    assert_eq!(z0.uncompressed_text, "3.3 GiB");
    assert_eq!(z0.compressed_text, "1000.0 MiB");
    assert_eq!(z0.allocator_ram_text, "1.0 GiB");
    assert_eq!(z0.ratio_text, "3.42×");
    assert_eq!(z0.savings_bytes, (3_420 - 1_050) * MIB_BYTES);
    assert_eq!(z0.priority, Some(100));
    assert_eq!(z0.priority_text.as_deref(), Some("pri 100"));
    assert!(!z0.is_idle);

    // Disk swap device (`/swapfile`) + stacked aggregate swap bar.
    assert_eq!(model.swap.layout, SwapLayout::Hybrid);
    assert!(model.swap.aggregate_bar.is_some());
    assert!(model.swap.aggregate_bar_stacked);
    assert_eq!(model.swap.disk_devices.len(), 1);
    let sf = &model.swap.disk_devices[0];
    assert_eq!(sf.path, "/swapfile");
    assert_eq!(sf.kind_label, "File");
    assert_eq!(sf.used_of_total_text, "512.0 MiB / 4.0 GiB");
    assert_eq!(sf.usage_pct_text, "12.5%");
    assert_eq!(sf.priority, Some(-2));
    assert_eq!(sf.priority_text.as_deref(), Some("pri -2"));

    // Native top-5 RAM processes with PSS and truncated comm name.
    match &model.processes {
        ProcessSectionModel::Native(rows) => {
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].name_display, "firefox-bin");
            assert_eq!(rows[0].rss_text, "4.0 GiB");
            assert_eq!(rows[0].pss_text.as_deref(), Some("3.5 GiB"));
            assert_eq!(rows[0].meta_line, "PID 4120 · PSS 3.5 GiB");
            assert_eq!(rows[0].memory_pct_text, "12.5%");

            assert!(rows[1].name_display.ends_with('…'));
            assert!(rows[1].name_display.chars().count() <= MAX_PROCESS_NAME_CHARS);
            assert_eq!(rows[1].meta_line, "PID 5201");
            assert_eq!(rows[1].rss_text, "2.0 GiB");
        }
        ProcessSectionModel::FlatpakSandbox => panic!("expected native process rows"),
    }

    // Full widget tree builds without panicking.
    let _element = view(&ctx);
}

#[test]
fn history_range_toggle_switches_between_60s_and_downsampled_5m_series() {
    let config = PulseConfig::default();
    let snap = make_full_snapshot();
    let h60 = make_history(60, 50.0, 0.2); // 50.0% .. 61.8%
    let h300 = make_history(300, 10.0, 0.25); // 10.0% .. 84.75%

    let mut ui = TabUiState::new();
    ui.memory_history_range = HistoryRange::Sec60;
    let ctx_60 = TabContext::new(
        &config,
        &snap,
        &h60,
        &h300,
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );
    let model_60 = build_memory_tab_model(&ctx_60);
    assert_eq!(model_60.hero.history_range, HistoryRange::Sec60);
    assert_eq!(model_60.hero.history_input_len, 60);
    assert_eq!(model_60.hero.history_series.len(), 60);
    assert!(
        (model_60.hero.history_series.as_slice()[0] - 0.50).abs() < 0.01,
        "60s first sample should reflect history_60s"
    );
    assert_eq!(
        model_60.hero.history_peak_text.as_deref(),
        Some("Peak 61.8%")
    );
    drop(view(&ctx_60));

    ui.memory_history_range = HistoryRange::Min5;
    let ctx_300 = TabContext::new(
        &config,
        &snap,
        &h60,
        &h300,
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );
    let model_300 = build_memory_tab_model(&ctx_300);
    assert_eq!(model_300.hero.history_range, HistoryRange::Min5);
    assert_eq!(model_300.hero.history_input_len, 300);
    assert_eq!(model_300.hero.history_series.len(), 60);
    // First 5 samples of h300 are 10.0, 10.25, 10.5, 10.75, 11.0 -> mean 10.5% (0.105).
    assert!(
        (model_300.hero.history_series.as_slice()[0] - 0.105).abs() < 0.005,
        "5m first bin should average first 5 points of history_300s, got {}",
        model_300.hero.history_series.as_slice()[0]
    );
    assert_eq!(
        model_300.hero.history_peak_text.as_deref(),
        Some("Peak 84.8%")
    );
    let _el300 = view(&ctx_300);
}

#[test]
fn zero_swap_and_zero_zram_system_renders_cleanly_without_panic() {
    let mut config = PulseConfig::default();
    config.units.size_standard = SizeStandard::Si;
    let snap = SystemSnapshot {
        memory: MemorySnapshot {
            total_kib: 16 * GIB_KIB,
            free_kib: 6 * GIB_KIB,
            available_kib: 10 * GIB_KIB,
            used_kib: 6 * GIB_KIB,
            cached_kib: 4 * GIB_KIB,
            buffers_kib: 256 * MIB_KIB,
            slab_kib: 512 * MIB_KIB,
            slab_reclaimable_kib: 0,
            shmem_kib: 0,
            dirty_kib: 0,
            active_kib: 5 * GIB_KIB,
            inactive_kib: 3 * GIB_KIB,
            usage_percent: 37.5,
            ..Default::default()
        },
        ..Default::default()
    };

    let ui = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_light(),
        &ui,
        false,
        false,
    );

    let model = build_memory_tab_model(&ctx);
    assert_eq!(model.zram_devices.len(), 0);
    assert_eq!(model.swap.layout, SwapLayout::NoSwap);
    assert!(model.swap.aggregate_bar.is_none());
    assert_eq!(model.swap.disk_devices.len(), 0);
    assert_eq!(model.swap.card_title, "Swap & ZRAM");
    assert_eq!(model.swap.header_badge_label, "Not configured");
    assert!(model.swap.empty_note.is_some());
    assert!(model.hero.rows.shared.is_none());
    assert!(model.hero.rows.dirty.is_none());
    assert!(!model.hero.rows.slab.contains("recl."));
    // SI formatting check (GB rather than GiB).
    assert!(model.hero.used_of_total_text.contains("GB"));
    // Single-point sparkline fallback when history is empty.
    assert_eq!(model.hero.history_series.len(), 1);
    assert!(matches!(model.processes, ProcessSectionModel::Native(ref r) if r.is_empty()));

    let _el = view(&ctx);
}

#[test]
fn flatpak_mode_replaces_process_list_with_sandbox_banner() {
    let config = PulseConfig::default();
    let snap = make_full_snapshot();
    let ui = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        true,
    );

    let model = build_memory_tab_model(&ctx);
    assert_eq!(model.processes, ProcessSectionModel::FlatpakSandbox);

    let _el = view(&ctx);
}

#[test]
fn zram_only_and_disk_only_and_warning_thresholds_behave_cleanly() {
    let mut config = PulseConfig::default();
    config.theme.palette = PaletteId::RosePine;

    // 1. ZRAM-only host at Critical RAM pressure (>= 92%).
    let zram_only_snap = SystemSnapshot {
        memory: MemorySnapshot {
            total_kib: 16 * GIB_KIB,
            free_kib: 256 * MIB_KIB,
            available_kib: GIB_KIB,
            used_kib: 15 * GIB_KIB,
            usage_percent: 93.75,
            swap_total_kib: 8 * GIB_KIB,
            swap_free_kib: 8 * GIB_KIB,
            swap_used_kib: 0,
            swap_devices: vec![SwapDeviceSnapshot {
                path: String::from("/dev/zram0"),
                kind: SwapDeviceKind::Zram,
                size_kib: 8 * GIB_KIB,
                used_kib: 0,
                priority: 100,
            }],
            zram_devices: vec![ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 8 * GIB_BYTES,
                algorithm: Some(String::from("lz4")),
                ..Default::default()
            }],
            ..Default::default()
        },
        ..Default::default()
    };

    let ui = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &zram_only_snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );
    let model = build_memory_tab_model(&ctx);
    assert_eq!(model.hero.severity, AlertSeverity::Critical);
    assert_eq!(model.hero.status_badge_label.as_deref(), Some("Critical"));
    assert!(model.palette.card_accent_border.is_some());
    assert_ne!(model.palette.used_arc, model.palette.cache_arc);
    assert_eq!(model.zram_devices.len(), 1);
    assert!(model.zram_devices[0].is_idle);
    assert_eq!(model.zram_devices[0].ratio_text, "Idle");
    assert_eq!(model.zram_devices[0].priority, Some(100));
    assert_eq!(model.swap.layout, SwapLayout::ZramOnly);
    assert_eq!(model.swap.header_badge_label, "ZRAM only");
    assert!(model.swap.aggregate_bar.is_some());
    assert!(!model.swap.aggregate_bar_stacked);
    let _el = view(&ctx);

    // 2. Disk-partition swap only (no ZRAM) with high swap usage.
    let disk_only_snap = SystemSnapshot {
        memory: MemorySnapshot {
            total_kib: 16 * GIB_KIB,
            available_kib: 6 * GIB_KIB,
            used_kib: 10 * GIB_KIB,
            usage_percent: 62.5,
            swap_total_kib: 8 * GIB_KIB,
            swap_free_kib: GIB_KIB,
            swap_used_kib: 7 * GIB_KIB,
            swap_usage_percent: 87.5,
            swap_devices: vec![SwapDeviceSnapshot {
                path: String::from("/dev/nvme0n1p4"),
                kind: SwapDeviceKind::Partition,
                size_kib: 8 * GIB_KIB,
                used_kib: 7 * GIB_KIB,
                priority: -2,
            }],
            ..Default::default()
        },
        ..Default::default()
    };
    let ctx_disk = TabContext::new(
        &config,
        &disk_only_snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui,
        true,
        false,
    );
    let model_disk = build_memory_tab_model(&ctx_disk);
    assert_eq!(model_disk.zram_devices.len(), 0);
    assert_eq!(model_disk.swap.layout, SwapLayout::DiskOnly);
    assert_eq!(model_disk.swap.header_badge_label, "High");
    assert_eq!(model_disk.swap.disk_devices.len(), 1);
    assert_eq!(model_disk.swap.disk_devices[0].kind_label, "Partition");
    assert_eq!(
        model_disk.swap.disk_devices[0].severity,
        AlertSeverity::Warn
    );
    assert_eq!(
        model_disk.swap.disk_devices[0].priority_text.as_deref(),
        Some("pri -2")
    );
    let _el2 = view(&ctx_disk);
}

#[test]
fn uninitialized_zero_memory_snapshot_renders_sampling_placeholders() {
    let config = PulseConfig::default();
    let snap = SystemSnapshot::default();
    let ui = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );

    let model = build_memory_tab_model(&ctx);
    assert!(!model.hero.has_mem);
    assert_eq!(model.hero.used_of_total_text, "-- / --");
    assert_eq!(model.hero.usage_pct_text, "--%");
    assert_eq!(model.hero.donut_center_primary, "--%");
    assert!(model.hero.donut_center_secondary.is_none());
    assert_eq!(model.hero.rows.active, "--");
    assert_eq!(model.hero.rows.slab, "--");
    assert!(model.hero.history_series.is_empty());
    let _el = view(&ctx);
}

#[test]
fn zram_swap_priority_correlates_multi_device_and_single_fallback() {
    let swaps = vec![
        SwapDeviceSnapshot {
            path: String::from("/dev/zram0"),
            kind: SwapDeviceKind::Zram,
            size_kib: 8 * GIB_KIB,
            used_kib: 0,
            priority: 100,
        },
        SwapDeviceSnapshot {
            path: String::from("/dev/zram1"),
            kind: SwapDeviceKind::Zram,
            size_kib: 8 * GIB_KIB,
            used_kib: 0,
            priority: 90,
        },
    ];
    assert_eq!(
        correlate_zram_swap("zram0", 2, &swaps).map(|s| s.priority),
        Some(100)
    );
    assert_eq!(
        correlate_zram_swap("zram1", 2, &swaps).map(|s| s.priority),
        Some(90)
    );
    assert_eq!(correlate_zram_swap("zram2", 2, &swaps), None);

    // Single-device alias fallback matching by `SwapDeviceKind::Zram`.
    let alias_swap = vec![SwapDeviceSnapshot {
        path: String::from("/dev/mapper/zram-swap"),
        kind: SwapDeviceKind::Zram,
        size_kib: 4 * GIB_KIB,
        used_kib: 0,
        priority: 50,
    }];
    assert_eq!(
        correlate_zram_swap("zram0", 1, &alias_swap).map(|s| s.priority),
        Some(50)
    );
}

#[test]
fn top_processes_cap_at_five_and_sanitize_empty_names_and_non_finite_percent() {
    let procs: Vec<ProcessMemoryUsage> = (0..7)
        .map(|i| ProcessMemoryUsage {
            pid: 1000 + i,
            name: if i == 0 {
                String::from("   ")
            } else {
                format!("proc-{i}")
            },
            rss_kib: (7 - u64::from(i)) * 512 * MIB_KIB,
            pss_kib: None,
            shared_kib: 0,
            memory_percent: if i == 0 { f32::NAN } else { 5.0 },
        })
        .collect();

    let section = build_process_section_model(false, &procs, SizeStandard::Iec);
    match section {
        ProcessSectionModel::Native(rows) => {
            assert_eq!(rows.len(), MAX_TOP_PROCESSES);
            assert_eq!(rows[0].name_display, "[unknown]");
            assert_eq!(rows[0].memory_pct_text, "0.0%");
            assert_eq!(rows[4].name_display, "proc-4");
        }
        ProcessSectionModel::FlatpakSandbox => panic!("expected native rows"),
    }
}

#[test]
fn meminfo_fallback_swap_and_swaps_only_zram_fallback_render_cleanly() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();

    // 1. `/proc/swaps` empty but `/proc/meminfo` reports swap capacity.
    let meminfo_only = SystemSnapshot {
        memory: MemorySnapshot {
            total_kib: 16 * GIB_KIB,
            available_kib: 8 * GIB_KIB,
            used_kib: 8 * GIB_KIB,
            usage_percent: 50.0,
            swap_total_kib: 4 * GIB_KIB,
            swap_free_kib: 3 * GIB_KIB,
            swap_used_kib: GIB_KIB,
            swap_usage_percent: 25.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let ctx1 = TabContext::new(
        &config,
        &meminfo_only,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );
    let m1 = build_memory_tab_model(&ctx1);
    assert_eq!(m1.zram_devices.len(), 0);
    assert_eq!(m1.swap.disk_devices.len(), 1);
    assert_eq!(m1.swap.disk_devices[0].path, "System Swap");
    assert_eq!(m1.swap.disk_devices[0].used_of_total_text, "1.0 / 4.0 GiB");
    assert!(m1.swap.aggregate_bar.is_some());
    drop(view(&ctx1));

    // 2. Sysfs `zram_devices` empty but `/proc/swaps` reports `/dev/zram0`.
    let swaps_only_zram = SystemSnapshot {
        memory: MemorySnapshot {
            total_kib: 16 * GIB_KIB,
            available_kib: 8 * GIB_KIB,
            used_kib: 8 * GIB_KIB,
            usage_percent: 50.0,
            swap_total_kib: 8 * GIB_KIB,
            swap_free_kib: 7 * GIB_KIB,
            swap_used_kib: GIB_KIB,
            swap_usage_percent: 12.5,
            swap_devices: vec![SwapDeviceSnapshot {
                path: String::from("/dev/zram0"),
                kind: SwapDeviceKind::Zram,
                size_kib: 8 * GIB_KIB,
                used_kib: GIB_KIB,
                priority: 100,
            }],
            ..Default::default()
        },
        ..Default::default()
    };
    let ctx2 = TabContext::new(
        &config,
        &swaps_only_zram,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );
    let m2 = build_memory_tab_model(&ctx2);
    assert_eq!(m2.zram_devices.len(), 1);
    assert_eq!(m2.zram_devices[0].name, "zram0");
    assert_eq!(m2.zram_devices[0].priority, Some(100));
    assert_eq!(m2.zram_devices[0].compressed_text, "--");
    assert_eq!(m2.swap.header_badge_label, "ZRAM only");
    drop(view(&ctx2));
}

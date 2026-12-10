// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use pulse_config::{ColorSpec, ModuleColorOverride, ModuleId};
use pulse_config::{PulseConfig, TempUnit, ThemeContext, ThresholdMode};
use pulse_telemetry::{
    CoreSnapshot, CoreTempReading, CoretempSnapshot, CpuBreakdown, HistoryPoint, LoadAverage,
    ProcessCpuUsage, SystemSnapshot,
};

use super::*;
use crate::views::tabs::TabUiState;

/// Builds a realistic 24-core Intel Core Ultra 9 275HX snapshot (8 P-cores + 16 E-cores)
/// with sparse non-contiguous `coretemp` indices (`temp2`, `temp6`, ..., `temp46`)
/// intentionally passed out of order to verify deterministic natural sorting.
fn make_hybrid_24core_snapshot() -> SystemSnapshot {
    // Real Bonobo WS sparse non-contiguous `coretemp` sensors (out of order).
    const SPARSE_SENSORS: &[(u32, &str, f32)] = &[
        (46, "Core 44", 59.0),
        (18, "Core 16", 48.0),
        (2, "Core 0", 52.0),
        (6, "Core 4", 50.0),
        (11, "Core 9", 46.5),
        (10, "Core 8", 45.0),
        (22, "Core 20", 49.0),
        (26, "Core 24", 47.0),
        (30, "Core 28", 48.5),
        (34, "Core 32", 49.0),
        (42, "Core 40", 51.0),
    ];

    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(38.4);
    snap.cpu.breakdown = Some(CpuBreakdown {
        user_percent: 28.1,
        system_percent: 7.4,
        iowait_percent: 2.2,
        irq_percent: 0.7,
        steal_percent: 0.0,
    });

    let mut cores = Vec::with_capacity(24);
    for id in 0..24_u32 {
        let is_p_core = id < 8;
        let freq_khz = if id == 2 {
            5_400_000
        } else if is_p_core {
            4_600_000
        } else {
            2_800_000
        };
        #[allow(clippy::cast_precision_loss)]
        let usage = if is_p_core {
            45.0 + (id as f32) * 5.0
        } else {
            12.0 + ((id - 8) as f32) * 2.0
        };
        cores.push(CoreSnapshot {
            core_id: id,
            usage_percent: Some(usage),
            freq_khz: Some(freq_khz),
            min_freq_khz: Some(800_000),
            max_freq_khz: Some(if is_p_core { 5_400_000 } else { 4_600_000 }),
            online: true,
        });
    }
    snap.cpu.cores = cores;
    snap.cpu.avg_freq_mhz = Some(3_433.3);
    snap.cpu.max_freq_mhz = Some(5_400.0);
    snap.cpu.governor = Some(String::from("powersave"));
    snap.cpu.scaling_driver = Some(String::from("intel_pstate"));
    snap.cpu.energy_performance_preference = Some(String::from("balance_performance"));
    snap.cpu.load_avg = Some(LoadAverage {
        one: 2.15,
        five: 1.84,
        fifteen: 1.42,
        runnable_entities: 3,
        total_entities: 1_240,
    });
    snap.cpu.procs_running = Some(2);
    snap.cpu.procs_blocked = Some(0);
    snap.cpu.context_switches_per_sec = Some(142_500.0);
    snap.cpu.interrupts_per_sec = Some(38_200.0);

    snap.cpu.coretemp = CoretempSnapshot {
        package_celsius: Some(54.2),
        package_max_celsius: Some(105.0),
        package_crit_celsius: Some(105.0),
        core_temps: SPARSE_SENSORS
            .iter()
            .map(|&(index, label, celsius)| CoreTempReading {
                index,
                label: String::from(label),
                celsius,
                max_celsius: Some(105.0),
                crit_celsius: Some(105.0),
            })
            .collect(),
    };

    snap.cpu.top_processes = vec![
        make_proc(4821, "rustc", 24.5, 16, 'R'),
        make_proc(1902, "Web Content (isolated sandbox worker)", 6.2, 22, 'S'),
        make_proc(812, "cosmic-comp", 2.1, 8, 'S'),
    ];

    snap
}

fn make_proc(pid: u32, name: &str, cpu_percent: f32, threads: u32, state: char) -> ProcessCpuUsage {
    ProcessCpuUsage {
        pid,
        name: String::from(name),
        cpu_percent,
        total_jiffies: 100,
        threads,
        state,
    }
}

#[test]
fn hybrid_24core_sparse_coretemp_renders_dedicated_thermal_subgrid_safely() {
    let snap = make_hybrid_24core_snapshot();
    let config = PulseConfig::default();
    let ui_state = TabUiState::new();
    let history_60s = vec![
        HistoryPoint {
            cpu_percent: Some(25.0),
            ..Default::default()
        },
        HistoryPoint {
            cpu_percent: Some(38.4),
            ..Default::default()
        },
    ];

    let ctx = TabContext::new(
        &config,
        &snap,
        &history_60s,
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );

    let model = build_cpu_tab_model(&ctx, Some("Intel(R) Core(TM) Ultra 9 275HX"));

    // Card 1: Summary
    assert_eq!(model.summary.model_display, "Intel Core Ultra 9 275HX");
    assert_eq!(model.summary.core_badge.as_deref(), Some("24 cores"));
    assert_eq!(model.summary.usage_text, "38.4%");
    assert_eq!(model.summary.temp_text.as_deref(), Some("54°C"));
    assert_eq!(model.summary.max_freq_text, "5.40 GHz");
    assert_eq!(model.summary.avg_freq_text, "3.43 GHz");
    assert_eq!(model.summary.breakdown.len(), 4);
    assert_eq!(model.summary.breakdown[0].value_text, "28.1%");
    assert_eq!(model.summary.breakdown[1].value_text, "7.4%");
    assert_eq!(model.summary.breakdown[2].value_text, "2.2%");
    assert_eq!(model.summary.breakdown[3].value_text, "0.7%");

    // Card 2: System & Scheduler
    let row_val = |label: &str| -> Option<&str> {
        model
            .scheduler
            .rows
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
    };
    assert_eq!(row_val("Governor"), Some("powersave"));
    assert_eq!(row_val("Scaling Driver"), Some("intel_pstate"));
    assert_eq!(row_val("Energy Perf. Pref."), Some("balance_performance"));
    assert_eq!(
        row_val("Load Avg (1m / 5m / 15m)"),
        Some("2.15 / 1.84 / 1.42")
    );
    assert_eq!(
        row_val("Scheduler Entities"),
        Some("3 runnable / 1240 total")
    );
    assert_eq!(
        row_val("Tasks (Run / Blocked)"),
        Some("2 running / 0 blocked")
    );
    assert_eq!(row_val("Context Switches"), Some("142.5 k/s"));
    assert_eq!(row_val("Interrupts"), Some("38.2 k/s"));

    // Card 3: Per-Core Matrix + Sparse Non-Contiguous Thermal Sub-Grid
    assert_eq!(model.per_core.core_values.len(), 24);
    assert_eq!(model.per_core.cores.len(), 24);
    assert_eq!(
        model.per_core.thermal_mode,
        CoreThermalMode::DedicatedSubGrid
    );
    assert_eq!(model.per_core.thermal_grid_columns, 3);
    assert!(
        model
            .per_core
            .cores
            .iter()
            .all(|c| c.inline_temp_text.is_none())
    );
    assert_eq!(
        model.per_core.header_summary.as_deref(),
        Some("24 cores · 11 sensors")
    );
    assert_eq!(
        model.per_core.thermal_caption.as_deref(),
        Some("Core / Die Temperatures · peak 59°C")
    );

    let ordered_labels: Vec<&str> = model
        .per_core
        .thermal_tiles
        .iter()
        .map(|t| t.label.as_str())
        .collect();
    assert_eq!(
        ordered_labels,
        vec![
            "Core 0", "Core 4", "Core 8", "Core 9", "Core 16", "Core 20", "Core 24", "Core 28",
            "Core 32", "Core 40", "Core 44",
        ]
    );
    assert_eq!(model.per_core.thermal_tiles[10].hwmon_index, 46);
    assert_eq!(model.per_core.thermal_tiles[10].temp_text, "59°C");

    // Verify the full libcosmic Element tree constructs cleanly without panicking.
    let _element = view(&ctx);
}

fn make_core_temp(index: u32, label: &str, celsius: f32) -> CoreTempReading {
    CoreTempReading {
        index,
        label: String::from(label),
        celsius,
        max_celsius: None,
        crit_celsius: None,
    }
}

#[test]
fn exact_one_to_one_coretemp_maps_inline_even_with_non_contiguous_core_ids() {
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(52.0);
    snap.cpu.cores = vec![
        CoreSnapshot {
            core_id: 0,
            usage_percent: Some(40.0),
            freq_khz: Some(3_800_000),
            online: true,
            ..Default::default()
        },
        CoreSnapshot {
            core_id: 2,
            usage_percent: Some(85.0),
            freq_khz: Some(4_900_000),
            online: true,
            ..Default::default()
        },
        CoreSnapshot {
            core_id: 4,
            usage_percent: Some(15.0),
            freq_khz: Some(850_000),
            online: true,
            ..Default::default()
        },
        CoreSnapshot {
            core_id: 6,
            usage_percent: Some(0.0),
            freq_khz: None,
            online: false,
            ..Default::default()
        },
    ];
    snap.cpu.coretemp = CoretempSnapshot {
        package_celsius: Some(68.0),
        core_temps: vec![
            make_core_temp(2, "Core 0", 60.0),
            make_core_temp(7, "Core 2", 92.0),
            make_core_temp(11, "Core 4", 55.0),
            make_core_temp(15, "Core 6", 50.0),
        ],
        ..Default::default()
    };

    let mut config = PulseConfig::default();
    config.units.temp = TempUnit::Fahrenheit;
    let ui_state = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );

    let model = build_cpu_tab_model(&ctx, Some("Test Quad Core"));
    assert_eq!(model.per_core.thermal_mode, CoreThermalMode::InlinePerCore);
    assert_eq!(model.per_core.thermal_tiles.len(), 0);
    assert!(model.per_core.thermal_caption.is_none());
    assert_eq!(model.summary.core_badge.as_deref(), Some("3/4 online"));
    assert_eq!(model.per_core.header_summary.as_deref(), Some("3/4 online"));

    // Core 0 (60°C = 140°F)
    assert_eq!(model.per_core.cores[0].core_label, "C00");
    assert_eq!(model.per_core.cores[0].freq_text, "3.8GHz");
    assert_eq!(
        model.per_core.cores[0].inline_temp_text.as_deref(),
        Some("140°F")
    );

    // Core 2 (92°C = 198°F -> critical temp color, 85% -> warn usage color)
    assert_eq!(model.per_core.cores[1].core_label, "C02");
    assert_eq!(model.per_core.cores[1].usage_color, model.colors.warn);
    assert_eq!(
        model.per_core.cores[1].inline_temp_text.as_deref(),
        Some("198°F")
    );
    assert_eq!(
        model.per_core.cores[1].inline_temp_color,
        model.colors.critical
    );

    // Core 4 sub-GHz MHz formatting
    assert_eq!(model.per_core.cores[2].freq_text, "850MHz");

    // Core 6 offline
    assert!(!model.per_core.cores[3].online);
    assert_eq!(
        model.per_core.cores[3].inline_temp_text.as_deref(),
        Some("--")
    );

    let _element = view(&ctx);
}

#[test]
fn hyperthreading_and_amd_ccd_sensors_use_dedicated_subgrid() {
    // Case A: 8c/16t Hyper-Threading CPU with 8 physical Core 0..7 sensors.
    let mut ht_snap = SystemSnapshot::default();
    ht_snap.cpu.cores = (0..16_u32)
        .map(|id| CoreSnapshot {
            core_id: id,
            usage_percent: Some(20.0),
            freq_khz: Some(4_000_000),
            online: true,
            ..Default::default()
        })
        .collect();
    ht_snap.cpu.coretemp.core_temps = (0..8_u32)
        .map(|i| CoreTempReading {
            index: i + 2,
            label: format!("Core {i}"),
            celsius: 50.0 + f32::from(u8::try_from(i).unwrap_or(0)),
            max_celsius: None,
            crit_celsius: None,
        })
        .collect();

    let config = PulseConfig::default();
    let ui_state = TabUiState::new();
    let ht_ctx = TabContext::new(
        &config,
        &ht_snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );
    let ht_model = build_cpu_tab_model(&ht_ctx, None);
    assert_eq!(
        ht_model.per_core.thermal_mode,
        CoreThermalMode::DedicatedSubGrid
    );
    assert_eq!(ht_model.per_core.thermal_tiles.len(), 8);
    assert_eq!(ht_model.per_core.thermal_grid_columns, 3);

    // Case B: AMD Ryzen CCD sensors with longer label -> 2-column sub-grid.
    let mut amd_snap = SystemSnapshot::default();
    amd_snap.cpu.cores = (0..2_u32)
        .map(|id| CoreSnapshot {
            core_id: id,
            usage_percent: Some(15.0),
            freq_khz: Some(4_500_000),
            online: true,
            ..Default::default()
        })
        .collect();
    amd_snap.cpu.coretemp.core_temps = vec![
        CoreTempReading {
            index: 3,
            label: String::from("Tccd1 Die 0"),
            celsius: 62.0,
            max_celsius: None,
            crit_celsius: None,
        },
        CoreTempReading {
            index: 4,
            label: String::from("Tccd2 Die 1"),
            celsius: 64.0,
            max_celsius: None,
            crit_celsius: None,
        },
    ];

    let amd_ctx = TabContext::new(
        &config,
        &amd_snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );
    let amd_model = build_cpu_tab_model(&amd_ctx, Some("AMD Ryzen 9 9950X 16-Core Processor"));
    assert_eq!(
        amd_model.per_core.thermal_mode,
        CoreThermalMode::DedicatedSubGrid
    );
    assert_eq!(amd_model.per_core.thermal_grid_columns, 2);
    assert_eq!(amd_model.per_core.thermal_tiles.len(), 2);
    assert_eq!(amd_model.per_core.thermal_tiles[0].label, "Tccd1 Die 0");
    assert_eq!(amd_model.per_core.thermal_tiles[1].label, "Tccd2 Die 1");

    let _element = view(&amd_ctx);
}

#[test]
fn history_range_60s_vs_5m_downsamples_300s_and_falls_back_cleanly() {
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(50.0);

    // 60s history with a leading warm-up `None` sample followed by 10 live samples.
    let mut history_60s = vec![HistoryPoint {
        cpu_percent: None,
        ..Default::default()
    }];
    for i in 1..=10_u16 {
        history_60s.push(HistoryPoint {
            cpu_percent: Some(f32::from(i) * 5.0),
            ..Default::default()
        });
    }

    // Full 300s (5-minute) history: first half 20%, second half 80%.
    let mut history_300s = Vec::with_capacity(300);
    for i in 0..300 {
        history_300s.push(HistoryPoint {
            cpu_percent: Some(if i < 150 { 20.0 } else { 80.0 }),
            ..Default::default()
        });
    }

    let config = PulseConfig::default();

    // 1. 60s mode: skips leading `None`, preserves 10 points.
    let mut ui = TabUiState::new();
    ui.cpu_history_range = HistoryRange::Sec60;
    {
        let ctx_60s = TabContext::new(
            &config,
            &snap,
            &history_60s,
            &history_300s,
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let model_60s = build_cpu_tab_model(&ctx_60s, None);
        assert_eq!(model_60s.summary.history_range, HistoryRange::Sec60);
        assert_eq!(model_60s.summary.sparkline_series.len(), 10);
        assert_eq!(model_60s.summary.sparkline_caption, "60s history · 0–100%");
        assert!((model_60s.summary.sparkline_series.as_slice()[0] - 0.05).abs() < 0.001);
        let _el_60s = view(&ctx_60s);
    }

    // 2. 5m mode with populated 300s ring: downsamples 300 -> 60 points cleanly.
    ui.cpu_history_range = HistoryRange::Min5;
    let ctx_5m = TabContext::new(
        &config,
        &snap,
        &history_60s,
        &history_300s,
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );
    let model_5m = build_cpu_tab_model(&ctx_5m, None);
    assert_eq!(model_5m.summary.history_range, HistoryRange::Min5);
    assert_eq!(model_5m.summary.sparkline_series.len(), 60);
    assert_eq!(
        model_5m.summary.sparkline_caption,
        "5m history (downsampled) · 0–100%"
    );
    assert!((model_5m.summary.sparkline_series.as_slice()[0] - 0.20).abs() < 0.001);
    assert!((model_5m.summary.sparkline_series.as_slice()[59] - 0.80).abs() < 0.001);

    // 3. 5m mode with empty 300s ring: falls back cleanly to 60s history.
    let ctx_5m_fallback = TabContext::new(
        &config,
        &snap,
        &history_60s,
        &[],
        ThemeContext::cosmic_dark(),
        &ui,
        false,
        false,
    );
    let model_5m_fallback = build_cpu_tab_model(&ctx_5m_fallback, None);
    assert_eq!(model_5m_fallback.summary.sparkline_series.len(), 10);
    assert_eq!(
        model_5m_fallback.summary.sparkline_caption,
        "5m history (warming up) · 0–100%"
    );

    let _el_5m = view(&ctx_5m);
    let _el_5m_fallback = view(&ctx_5m_fallback);
}

#[test]
fn top_processes_native_vs_flatpak_banner_and_sanitization() {
    let mut snap = make_hybrid_24core_snapshot();
    // Add extra entries (6 total) including control chars, blank comm, and multibyte UTF-8.
    snap.cpu.top_processes = vec![
        make_proc(1001, "Web Content (isolated worker process)", 91.5, 24, 'R'),
        make_proc(2002, "   \n\t  ", 12.0, 4, '\x00'),
        make_proc(3003, "café-build\r\nworker", 4.5, 2, 'S'),
        make_proc(4004, "p4", 1.0, 1, 'S'),
        make_proc(5005, "p5", 0.0, 1, 'I'),
        make_proc(6006, "should-be-capped", 0.0, 1, 'S'),
    ];

    let config = PulseConfig::default();
    let ui_state = TabUiState::new();

    // Native host: renders top 5 rows with clean truncation and sanitization.
    let native_ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );
    let native_model = build_cpu_tab_model(&native_ctx, None);
    let TopProcessesSection::Processes(ref rows) = native_model.processes else {
        panic!("expected TopProcessesSection::Processes on native host");
    };
    assert_eq!(rows.len(), 5);
    assert!(rows[0].name_display.chars().count() <= MAX_PROC_NAME_CHARS);
    assert!(rows[0].name_display.ends_with('…'));
    assert_eq!(rows[0].meta_text, "PID 1001 · 24t · R");
    assert_eq!(rows[0].cpu_text, "91.5%");
    assert_eq!(rows[0].cpu_color, native_model.colors.critical);

    assert_eq!(rows[1].name_display, "<unknown>");
    assert_eq!(rows[1].meta_text, "PID 2002 · 4t · ?");
    assert_eq!(rows[2].name_display, "café-buildworker");
    assert_eq!(rows[4].cpu_color, native_model.colors.secondary_text);

    let _native_view = view(&native_ctx);

    // Flatpak sandbox: replaces process list with Flatpak restriction banner.
    let flatpak_ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        true,
    );
    let flatpak_model = build_cpu_tab_model(&flatpak_ctx, None);
    assert_eq!(
        flatpak_model.processes,
        TopProcessesSection::FlatpakRestricted
    );
    let _flatpak_view = view(&flatpak_ctx);
}

#[test]
fn empty_initial_snapshot_and_empty_core_temps_fallback_gracefully() {
    let snap = SystemSnapshot::default();
    let config = PulseConfig::default();
    let ui_state = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_light(),
        &ui_state,
        false,
        false,
    );

    let model = build_cpu_tab_model(&ctx, None);

    assert_eq!(model.summary.model_display, "Processor");
    assert!(model.summary.core_badge.is_none());
    assert_eq!(model.summary.usage_text, "--%");
    assert_eq!(model.summary.temp_text, None);
    assert_eq!(model.summary.avg_freq_text, "-- GHz");
    assert_eq!(model.summary.max_freq_text, "-- GHz");
    assert!(model.summary.sparkline_series.is_empty());
    assert_eq!(model.summary.sparkline_caption, "Sampling history…");
    assert!(
        model
            .summary
            .breakdown
            .iter()
            .all(|b| b.value_text == "--%")
    );
    assert!(model.colors.card_accent_border.is_none());

    // Governor, Scaling Driver, EPP, and optional kernel counters omitted cleanly when absent.
    assert!(
        model
            .scheduler
            .rows
            .iter()
            .all(|r| r.label != "Energy Perf. Pref."
                && r.label != "Governor"
                && r.label != "Scaling Driver")
    );
    assert_eq!(model.scheduler.rows.len(), 1);

    assert_eq!(
        model.per_core.thermal_mode,
        CoreThermalMode::PackageFallback
    );
    assert_eq!(model.per_core.cores.len(), 0);
    assert_eq!(
        model.per_core.thermal_caption.as_deref(),
        Some("Per-core thermal sensors unavailable (--)")
    );
    assert_eq!(model.processes, TopProcessesSection::Sampling);

    let _empty_view = view(&ctx);

    // Now populate cores + package temp only (empty `core_temps`): omits redundant `--` per core + shows Pkg note.
    let mut pkg_only = SystemSnapshot::default();
    pkg_only.cpu.usage_percent = Some(14.0);
    pkg_only.cpu.coretemp.package_celsius = Some(58.0);
    pkg_only.cpu.cores = vec![CoreSnapshot {
        core_id: 0,
        usage_percent: Some(14.0),
        freq_khz: Some(2_400_000),
        online: true,
        ..Default::default()
    }];
    let pkg_ctx = TabContext::new(
        &config,
        &pkg_only,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );
    let pkg_model = build_cpu_tab_model(&pkg_ctx, None);
    assert_eq!(
        pkg_model.per_core.thermal_mode,
        CoreThermalMode::PackageFallback
    );
    assert_eq!(pkg_model.per_core.cores[0].inline_temp_text, None);
    assert_eq!(
        pkg_model.per_core.header_summary.as_deref(),
        Some("1 core · Pkg 58°C")
    );
    assert_eq!(
        pkg_model.per_core.thermal_caption.as_deref(),
        Some("Per-core thermal sensors unavailable · Package 58°C")
    );
    let _pkg_view = view(&pkg_ctx);
}

#[test]
fn non_finite_cpu_telemetry_sanitizes_cleanly() {
    let config = PulseConfig::default();
    let ui_state = TabUiState::new();
    let mut nan_snap = SystemSnapshot::default();
    nan_snap.cpu.usage_percent = Some(f32::NAN);
    nan_snap.cpu.avg_freq_mhz = Some(f32::INFINITY);
    nan_snap.cpu.max_freq_mhz = Some(-100.0);
    nan_snap.cpu.coretemp.package_celsius = Some(f32::NAN);
    nan_snap.cpu.coretemp.core_temps = vec![CoreTempReading {
        index: 2,
        label: String::from("Core 0"),
        celsius: f32::INFINITY,
        max_celsius: None,
        crit_celsius: None,
    }];
    nan_snap.cpu.load_avg = Some(LoadAverage {
        one: f32::NAN,
        five: f32::INFINITY,
        fifteen: -0.0,
        runnable_entities: 0,
        total_entities: 1,
    });
    nan_snap.cpu.context_switches_per_sec = Some(f64::NAN);
    nan_snap.cpu.interrupts_per_sec = Some(-5.0);
    let nan_ctx = TabContext::new(
        &config,
        &nan_snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );
    let nan_model = build_cpu_tab_model(&nan_ctx, None);
    assert_eq!(nan_model.summary.usage_text, "--%");
    assert_eq!(nan_model.summary.temp_text, None);
    assert_eq!(nan_model.summary.avg_freq_text, "-- GHz");
    assert_eq!(nan_model.summary.max_freq_text, "-- GHz");
    assert_eq!(
        nan_model.per_core.thermal_mode,
        CoreThermalMode::PackageFallback
    );
    assert!(
        nan_model
            .scheduler
            .rows
            .iter()
            .all(|r| r.label != "Context Switches" && r.label != "Interrupts")
    );
    let _nan_view = view(&nan_ctx);
}

#[test]
fn custom_threshold_override_steal_breakdown_and_rate_formatting() {
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(94.0);
    snap.cpu.coretemp.package_celsius = Some(82.0);
    snap.cpu.breakdown = Some(CpuBreakdown {
        user_percent: 60.0,
        system_percent: 15.0,
        iowait_percent: 12.5,
        irq_percent: 1.0,
        steal_percent: 5.5,
    });
    snap.cpu.procs_running = Some(6);
    snap.cpu.procs_blocked = Some(3);

    let custom_normal = Rgba8::rgb(0x22, 0xCC, 0x88);
    let custom_warn = Rgba8::rgb(0xFF, 0xAA, 0x00);
    let custom_crit = Rgba8::rgb(0xFF, 0x33, 0x55);

    let mut config = PulseConfig::default();
    config.theme.contrast_guard_enabled = false;
    config.theme.module_overrides.insert(
        ModuleId::Cpu,
        ModuleColorOverride {
            primary_text: Some(ColorSpec::Threshold {
                normal: custom_normal,
                warn: custom_warn,
                critical: custom_crit,
                mode: ThresholdMode::Step,
            }),
            ..Default::default()
        },
    );

    let ui_state = TabUiState::new();
    let ctx = TabContext::new(
        &config,
        &snap,
        &[],
        &[],
        ThemeContext::cosmic_dark(),
        &ui_state,
        false,
        false,
    );
    let model = build_cpu_tab_model(&ctx, None);

    assert_eq!(model.summary.usage_severity, AlertSeverity::Critical);
    assert_eq!(model.summary.temp_severity, AlertSeverity::Warn);
    assert_eq!(model.colors.usage_text, custom_crit);
    assert_eq!(model.colors.temp_badge, custom_warn);
    assert_eq!(model.colors.card_accent_border, Some(model.colors.critical));

    // 5th breakdown item (`Steal`) appears when steal >= 0.1% and both I/O Wait & Steal warn.
    assert_eq!(model.summary.breakdown.len(), 5);
    assert_eq!(model.summary.breakdown[2].value_color, model.colors.warn);
    assert_eq!(model.summary.breakdown[4].label, "Steal");
    assert_eq!(model.summary.breakdown[4].value_text, "5.5%");
    assert_eq!(model.summary.breakdown[4].value_color, model.colors.warn);

    // Blocked tasks > 0 elevate row value to warning tint.
    let tasks_row = model
        .scheduler
        .rows
        .iter()
        .find(|r| r.label == "Tasks (Run / Blocked)")
        .expect("tasks row");
    assert_eq!(tasks_row.value_color, model.colors.warn);

    // Rate formatting + rollover boundary checks.
    assert_eq!(fmt_rate_per_sec(0.0), "0 /s");
    assert_eq!(fmt_rate_per_sec(f64::NAN), "0 /s");
    assert_eq!(fmt_rate_per_sec(842.0), "842 /s");
    assert_eq!(fmt_rate_per_sec(999.6), "1.0 k/s");
    assert_eq!(fmt_rate_per_sec(142_500.0), "142.5 k/s");
    assert_eq!(fmt_rate_per_sec(999_960.0), "1.00 M/s");
    assert_eq!(fmt_rate_per_sec(1_240_000.0), "1.24 M/s");

    let _view = view(&ctx);
}

#[test]
fn parses_core_temp_label_ids_safely() {
    assert_eq!(parse_core_temp_label_id("Core 0"), Some(0));
    assert_eq!(parse_core_temp_label_id("Core 4"), Some(4));
    assert_eq!(parse_core_temp_label_id("Core 44"), Some(44));
    assert_eq!(parse_core_temp_label_id("  core   12 "), Some(12));
    assert_eq!(parse_core_temp_label_id("Package id 0"), None);
    assert_eq!(parse_core_temp_label_id("Tccd1"), None);
    assert_eq!(parse_core_temp_label_id("temp2"), None);
    assert_eq!(parse_core_temp_label_id("Core -1"), None);
    assert_eq!(parse_core_temp_label_id("Core 0 max"), None);
    assert_eq!(parse_core_temp_label_id(""), None);
}

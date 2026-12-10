// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Unit tests for the quantized panel view model, dirty-gate, and zero-alloc helpers.

use pulse_config::{
    BatteryPillConfig, CpuPillConfig, CpuTempDisplay, D3SleepMode, FanSensorPillConfig,
    FanSensorTarget, GpuPillConfig, GpuSelector, LayoutPreset, MemoryDisplayMode, MemoryPillConfig,
    ModuleColorOverride, NetworkPillConfig, PaletteId, PillVisual, SizeStandard, StoragePillConfig,
    TopBarConfig,
};
use pulse_telemetry::{
    BatterySnapshot, BatteryStatus, CoreSnapshot, DrmGpuSnapshot, FanReading, GpuPowerState,
    HwmonChip, HwmonSensor, NvidiaGpuSnapshot, SensorId, SensorKind,
};

use super::pills::sensor_id_matches_canonical_key;
use super::*;

fn sample_snapshot(cpu_pct: f32, cpu_temp: f32, mem_pct: f32) -> SystemSnapshot {
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(cpu_pct);
    snap.cpu.coretemp.package_celsius = Some(cpu_temp);
    snap.cpu.avg_freq_mhz = Some(3_800.0);
    snap.cpu.cores = (0..24)
        .map(|i| CoreSnapshot {
            core_id: i,
            usage_percent: Some(cpu_pct),
            online: true,
            ..Default::default()
        })
        .collect();
    snap.memory.total_kib = 32 * 1024 * 1024;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    {
        snap.memory.available_kib =
            (((100.0 - mem_pct).max(0.0) / 100.0) * snap.memory.total_kib as f32) as u64;
    }
    snap.memory.used_kib = snap.memory.total_kib - snap.memory.available_kib;
    snap.memory.usage_percent = mem_pct;
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        power_state: GpuPowerState::SuspendedD3,
        name: String::from("RTX 5090"),
        ..Default::default()
    });
    snap.drm_gpus.push(DrmGpuSnapshot {
        driver: String::from("i915"),
        power_state: GpuPowerState::Active,
        gpu_busy_percent: Some(12.0),
        temperature_celsius: Some(41.0),
        act_freq_mhz: Some(600),
        ..Default::default()
    });
    snap.power.ac_online = Some(true);
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        present: true,
        status: BatteryStatus::Full,
        capacity_percent: Some(100.0),
        power_watts: Some(0.0),
        ..Default::default()
    });
    snap
}

#[test]
fn dirty_gate_produces_identical_render_key_for_sub_quantization_jitter() {
    let config = Arc::new(PulseConfig::default());
    let theme = ThemeContext::cosmic_dark();
    let mut ring = RingBuffer::new_60s();
    for _ in 0..SPARKLINE_BINS {
        ring.push(HistoryPoint {
            cpu_percent: Some(4.1),
            memory_percent: Some(50.1),
            ..Default::default()
        });
    }

    let snap1 = sample_snapshot(4.1, 45.1, 50.1);
    let (_, key1, vis1) = build_panel_frame(&snap1, &ring, &config, theme, 1);

    // Tiny sub-unit jitter (4.1 -> 4.3%, 45.1 -> 45.3°C, 50.1 -> 50.2%):
    // formatted strings ("4%", "45°C", "50%") and quantized bins must stay identical!
    let snap2 = sample_snapshot(4.3, 45.3, 50.2);
    ring.push(HistoryPoint {
        cpu_percent: Some(4.3),
        memory_percent: Some(50.2),
        ..Default::default()
    });
    let (_, key2, vis2) = build_panel_frame(&snap2, &ring, &config, theme, 1);

    assert_eq!(
        key1, key2,
        "sub-quantization idle noise must not trigger dirty render"
    );
    assert_eq!(diff_visual_keys(&vis1, &vis2, false), DirtyVisualMask::NONE);

    // Material CPU jump must mark CPU dirty and leave Memory clean!
    let snap3 = sample_snapshot(48.0, 45.3, 50.2);
    ring.push(HistoryPoint {
        cpu_percent: Some(48.0),
        memory_percent: Some(50.2),
        ..Default::default()
    });
    let (_, key3, vis3) = build_panel_frame(&snap3, &ring, &config, theme, 1);

    assert_ne!(key2, key3);
    let dirty = diff_visual_keys(&vis2, &vis3, false);
    assert!(dirty.is_dirty(0), "CPU sparkline slot 0 should be dirty");
    assert!(!dirty.is_dirty(4), "Memory bar slot 4 should stay cached");
}

#[test]
fn gpu_d3_sleep_modes_and_custom_hwmon_sensor_pills_work() {
    let mut snap = sample_snapshot(10.0, 45.0, 40.0);
    let dimm_id = SensorId {
        chip_name: String::from("spd5118"),
        device_id: String::from("10-0050"),
        kind: SensorKind::Temperature,
        channel: 1,
    };
    snap.hwmon.chips.push(HwmonChip {
        chip_name: String::from("spd5118"),
        device_id: String::from("10-0050"),
        sensors: vec![HwmonSensor {
            id: dimm_id.clone(),
            label: String::from("DIMM0"),
            value: 38.5,
            min: None,
            max: None,
            crit: None,
            fault: false,
        }],
        ..Default::default()
    });
    snap.hwmon.fans.push(FanReading {
        id: SensorId {
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:00"),
            kind: SensorKind::Fan,
            channel: 1,
        },
        chip_name: String::from("acpi_fan"),
        device_id: String::from("INTC1063:00"),
        label: String::from("Fan 1"),
        rpm: 0,
        min_rpm: None,
        max_rpm: Some(5000),
        target_rpm: None,
        pwm_percent: None,
        fault: false,
    });

    let cfg = Arc::new(PulseConfig {
        top_bar: TopBarConfig {
            items: vec![
                TopBarItem::Gpu(GpuPillConfig {
                    d3_sleep_mode: D3SleepMode::DimZzz,
                    ..GpuPillConfig::default()
                }),
                TopBarItem::Gpu(GpuPillConfig {
                    d3_sleep_mode: D3SleepMode::HidePill,
                    ..GpuPillConfig::default()
                }),
                TopBarItem::Gpu(GpuPillConfig {
                    d3_sleep_mode: D3SleepMode::ShowIgpu,
                    ..GpuPillConfig::default()
                }),
                TopBarItem::FanSensor(FanSensorPillConfig {
                    hide_when_zero: true,
                    target: FanSensorTarget::MaxFan,
                    ..FanSensorPillConfig::default()
                }),
                TopBarItem::FanSensor(FanSensorPillConfig {
                    target: FanSensorTarget::from_sensor_id(&dimm_id),
                    decimal_places: 1,
                    ..FanSensorPillConfig::default()
                }),
                TopBarItem::Battery(BatteryPillConfig {
                    hide_when_full_on_ac: true,
                    ..BatteryPillConfig::default()
                }),
            ],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    });

    let ring = RingBuffer::new_60s();
    let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);

    let pill = |i: usize| match &frame.entries[i] {
        PanelEntry::Pill(p) => p,
        PanelEntry::Separator(_) => panic!("expected pill at {i}"),
    };

    assert!(pill(0).visible);
    assert_eq!(pill(0).active_segments()[0].text.as_str(), "Zzz");
    assert!(!pill(1).visible, "HidePill must hide suspended dGPU");
    assert!(pill(2).visible);
    assert_eq!(pill(2).active_segments()[0].text.as_str(), "12%");
    assert!(!pill(3).visible, "hide_when_zero must hide 0 RPM fan");
    assert!(pill(4).visible);
    assert_eq!(pill(4).active_segments()[0].text.as_str(), "38.5°C");
    assert_eq!(pill(4).icon.map(|(i, _)| i), Some(PulseIcon::Thermal));
    assert!(
        !pill(5).visible,
        "hide_when_full_on_ac must hide 100% AC battery"
    );
}

#[test]
fn all_presets_and_palettes_build_without_panicking() {
    let snap = sample_snapshot(35.0, 62.0, 58.0);
    let mut ring = RingBuffer::new_60s();
    ring.push(HistoryPoint::from_snapshot(&snap));

    for preset in LayoutPreset::ALL {
        for palette in PaletteId::ALL {
            let mut cfg = PulseConfig::default();
            cfg.top_bar.apply_preset(preset);
            cfg.theme.palette = palette;
            let cfg = Arc::new(cfg);
            let (frame, key, vis) =
                build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 7);
            assert_eq!(frame.entries.len(), cfg.top_bar.items.len());
            assert_eq!(key.items.len(), cfg.top_bar.items.len());
            assert_eq!(vis.len(), cfg.top_bar.items.len());
        }
    }
}

#[test]
fn edge_cases_network_autohide_max_core_temp_gpu_both_and_dirty_overflow() {
    let mut snap = sample_snapshot(55.0, 60.0, 72.0);
    snap.cpu.coretemp.core_temps = vec![
        pulse_telemetry::CoreTempReading {
            index: 2,
            label: String::from("Core 0"),
            celsius: 58.0,
            max_celsius: None,
            crit_celsius: None,
        },
        pulse_telemetry::CoreTempReading {
            index: 46,
            label: String::from("Core 44"),
            celsius: 84.0,
            max_celsius: None,
            crit_celsius: None,
        },
    ];
    snap.network.total_rx_bytes_per_sec = 500.0; // 0.5 KB/s
    snap.network.total_tx_bytes_per_sec = 200.0; // total 0.7 KB/s < 1.0 KB/s threshold
    snap.storage.disks.push(pulse_telemetry::DiskIoSnapshot {
        name: String::from("nvme0n1"),
        read_bytes_per_sec: 10.0 * 1024.0 * 1024.0,
        write_bytes_per_sec: 2.0 * 1024.0 * 1024.0,
        ..Default::default()
    });
    snap.storage.mounts.push(pulse_telemetry::MountSnapshot {
        mount_point: String::from("/"),
        usage_percent: 68.0,
        ..Default::default()
    });
    // Low discharging battery triggers alert severity.
    snap.power.ac_online = Some(false);
    snap.power.batteries[0].status = BatteryStatus::Discharging;
    snap.power.batteries[0].capacity_percent = Some(8.0);
    snap.power.batteries[0].time_to_empty_secs = Some(1500);

    let cfg = Arc::new(PulseConfig {
        top_bar: TopBarConfig {
            items: vec![
                TopBarItem::Cpu(CpuPillConfig {
                    show_usage: false,
                    temp_mode: CpuTempDisplay::MaxCore,
                    visual: PillVisual::PerCoreMiniBars,
                    ..CpuPillConfig::default()
                }),
                TopBarItem::Gpu(GpuPillConfig {
                    selector: GpuSelector::Both,
                    show_usage: true,
                    show_temp: false,
                    ..GpuPillConfig::default()
                }),
                TopBarItem::Network(NetworkPillConfig {
                    auto_hide_below_kbs: Some(1.0),
                    ..NetworkPillConfig::default()
                }),
                TopBarItem::Storage(StoragePillConfig {
                    device_filter: Some(String::from("nvme0n1")),
                    show_mount_usage: true,
                    mount_point: Some(String::from("/")),
                    ..StoragePillConfig::default()
                }),
                TopBarItem::Battery(BatteryPillConfig {
                    show_time_remaining: true,
                    ..BatteryPillConfig::default()
                }),
            ],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    });

    let ring = RingBuffer::new_60s();
    let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
    let pill = |i: usize| match &frame.entries[i] {
        PanelEntry::Pill(p) => p,
        PanelEntry::Separator(_) => panic!("expected pill at {i}"),
    };

    // CPU MaxCore picks 84°C over 60°C package and buckets 24 cores -> 16 bars.
    assert_eq!(pill(0).active_segments()[0].text.as_str(), "84°C");
    assert!(matches!(
        pill(0).visual,
        VisualData::PerCoreMiniBars { len: 16, .. }
    ));

    // GPU Both shows dGPU ("Zzz") + iGPU ("12%").
    assert_eq!(pill(1).active_segments()[0].text.as_str(), "Zzz");
    assert_eq!(pill(1).active_segments()[1].text.as_str(), "12%");

    // Network auto-hidden below 1.0 KB/s.
    assert!(!pill(2).visible);

    // Storage filtered to nvme0n1 + mount "/".
    assert_eq!(pill(3).active_segments()[0].text.as_str(), "↓10.0 MiB/s");
    assert_eq!(pill(3).active_segments()[2].text.as_str(), "68%");

    // Battery critical discharging + ETA.
    assert!(pill(4).visible);
    assert_eq!(pill(4).active_segments()[0].text.as_str(), "8%");
    assert_eq!(pill(4).active_segments()[2].text.as_str(), "25m");

    // DirtyVisualMask handles >= 64 indices safely via overflow bit.
    let mut mask = DirtyVisualMask::NONE;
    assert!(!mask.is_dirty(64));
    mask.mark(70);
    assert!(mask.is_dirty(64));
    assert!(mask.is_dirty(70));
    assert!(!mask.is_dirty(0));
}

#[test]
fn threshold_gradients_network_overrides_and_unified_bg_are_preserved() {
    use pulse_config::ThresholdMode;

    // CPU 82.5% = midpoint between warn 75 & crit 90; Battery 15% = midpoint between warn 20 & crit 10.
    let mut snap = sample_snapshot(82.5, 45.0, 50.0);
    snap.power.ac_online = Some(false);
    snap.power.batteries[0].status = BatteryStatus::Discharging;
    snap.power.batteries[0].capacity_percent = Some(15.0);

    let custom_normal = Rgba8::rgb(0x40, 0xE0, 0x80);
    let custom_warn = Rgba8::rgb(0xFF, 0x80, 0xFF);
    let custom_crit = Rgba8::rgb(0xFF, 0x20, 0x20);
    let cpu_bg_override = Rgba8::rgb(0x44, 0x11, 0x22);
    let net_down_override = Rgba8::rgb(0x88, 0xEE, 0xFF);
    let net_up_override = Rgba8::rgb(0xFF, 0xCC, 0x77);

    let mut cfg = PulseConfig {
        top_bar: TopBarConfig {
            items: vec![
                TopBarItem::Cpu(CpuPillConfig {
                    visual: PillVisual::Bar,
                    ..CpuPillConfig::default()
                }),
                TopBarItem::Battery(BatteryPillConfig {
                    visual: PillVisual::Bar,
                    ..BatteryPillConfig::default()
                }),
                TopBarItem::Network(NetworkPillConfig::default()),
            ],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };
    cfg.theme.contrast_guard_enabled = false;
    let grad_spec = ColorSpec::Threshold {
        normal: custom_normal,
        warn: custom_warn,
        critical: custom_crit,
        mode: ThresholdMode::SmoothGradient,
    };
    cfg.theme.module_overrides.insert(
        ModuleId::Cpu,
        ModuleColorOverride {
            pill_bg: Some(ColorSpec::CustomHex(cpu_bg_override)),
            primary_text: Some(grad_spec),
            graph_stroke: Some(grad_spec),
            ..Default::default()
        },
    );
    cfg.theme.module_overrides.insert(
        ModuleId::Battery,
        ModuleColorOverride {
            primary_text: Some(grad_spec),
            ..Default::default()
        },
    );
    cfg.theme.module_overrides.insert(
        ModuleId::Network,
        ModuleColorOverride {
            primary_text: Some(ColorSpec::CustomHex(net_down_override)),
            secondary_text: Some(ColorSpec::CustomHex(net_up_override)),
            ..Default::default()
        },
    );

    let cfg = Arc::new(cfg);
    let ring = RingBuffer::new_60s();
    let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
    let pill = |i: usize| match &frame.entries[i] {
        PanelEntry::Pill(p) => p,
        PanelEntry::Separator(_) => panic!("expected pill at {i}"),
    };

    // Unified bar background must NOT be hijacked by ModuleId::Cpu's pill_bg override.
    assert_ne!(frame.unified_bg, cpu_bg_override);
    assert_eq!(pill(0).pill_bg, cpu_bg_override);

    // CPU 82.5% SmoothGradient stays at midpoint; CPU temp 45°C stays custom_normal.
    let expected_mid = custom_warn.lerp(custom_crit, 0.5);
    assert_eq!(pill(0).active_segments()[0].color, expected_mid);
    assert_eq!(pill(0).active_segments()[1].color, custom_normal);
    assert!(matches!(
        pill(0).visual,
        VisualData::Bar { stroke, .. } if stroke == expected_mid
    ));

    // Battery 15% discharging evaluates inverted SmoothGradient to midpoint.
    assert_eq!(pill(1).active_segments()[0].color, expected_mid);

    // Network down/up honor explicit module text overrides.
    assert_eq!(pill(2).active_segments()[0].color, net_down_override);
    assert_eq!(pill(2).active_segments()[1].color, net_up_override);
}

#[test]
#[allow(clippy::too_many_lines)]
fn gpu_both_ten_segments_igpu_only_dedup_and_specific_fan_pwm_work() {
    let mut snap = sample_snapshot(30.0, 45.0, 50.0);
    snap.nvidia_gpus[0].power_state = GpuPowerState::Active;
    snap.nvidia_gpus[0].gpu_util_percent = Some(40);
    snap.nvidia_gpus[0].temperature_celsius = Some(55.0);
    snap.nvidia_gpus[0].vram_used_bytes = Some(4 * 1024_u64.pow(3));
    snap.nvidia_gpus[0].power_draw_watts = Some(80.0);
    snap.nvidia_gpus[0].graphics_clock_mhz = Some(1800);
    let fan_id = SensorId {
        chip_name: String::from("acpi_fan"),
        device_id: String::from("INTC1063:00"),
        kind: SensorKind::Fan,
        channel: 1,
    };
    snap.hwmon.chips.push(HwmonChip {
        chip_name: String::from("acpi_fan"),
        device_id: String::from("INTC1063:00"),
        sensors: vec![HwmonSensor {
            id: fan_id.clone(),
            label: String::from("Fan 1"),
            value: 2400.0,
            min: None,
            max: None,
            crit: None,
            fault: false,
        }],
        ..Default::default()
    });
    snap.hwmon.fans.push(FanReading {
        id: fan_id.clone(),
        chip_name: String::from("acpi_fan"),
        device_id: String::from("INTC1063:00"),
        label: String::from("Fan 1"),
        rpm: 2400,
        min_rpm: None,
        max_rpm: Some(5000),
        target_rpm: None,
        pwm_percent: Some(52.0),
        fault: false,
    });

    let cfg = Arc::new(PulseConfig {
        top_bar: TopBarConfig {
            items: vec![
                TopBarItem::Gpu(GpuPillConfig {
                    selector: GpuSelector::Both,
                    show_usage: true,
                    show_temp: true,
                    show_vram: true,
                    show_power: true,
                    show_freq: true,
                    ..GpuPillConfig::default()
                }),
                TopBarItem::FanSensor(FanSensorPillConfig {
                    target: FanSensorTarget::from_sensor_id(&fan_id),
                    show_pwm_percent: true,
                    ..FanSensorPillConfig::default()
                }),
            ],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    });

    let ring = RingBuffer::new_60s();
    let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
    let pill = |i: usize| match &frame.entries[i] {
        PanelEntry::Pill(p) => p,
        PanelEntry::Separator(_) => panic!("expected pill at {i}"),
    };

    assert_eq!(pill(0).active_segments().len(), 10);
    assert_eq!(pill(1).active_segments()[0].text.as_str(), "2400RPM");
    assert_eq!(pill(1).active_segments()[1].text.as_str(), "52%");

    // Single-iGPU host: Dgpu must NOT fake i915, and Both must NOT duplicate i915 twice.
    snap.nvidia_gpus.clear();
    let igpu_only_cfg = Arc::new(PulseConfig {
        top_bar: TopBarConfig {
            items: vec![
                TopBarItem::Gpu(GpuPillConfig {
                    selector: GpuSelector::Dgpu,
                    show_usage: true,
                    show_temp: false,
                    ..GpuPillConfig::default()
                }),
                TopBarItem::Gpu(GpuPillConfig {
                    selector: GpuSelector::Both,
                    show_usage: true,
                    show_temp: false,
                    ..GpuPillConfig::default()
                }),
            ],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    });
    let (igpu_frame, _, _) =
        build_panel_frame(&snap, &ring, &igpu_only_cfg, ThemeContext::cosmic_dark(), 2);
    let igpu_pill = |i: usize| match &igpu_frame.entries[i] {
        PanelEntry::Pill(p) => p,
        PanelEntry::Separator(_) => panic!("expected pill at {i}"),
    };
    // Single-iGPU host: Dgpu auto-hides cleanly (instead of showing "--"),
    // and Both must NOT duplicate i915 twice.
    assert!(!igpu_pill(0).visible);
    assert!(!igpu_pill(0).transiently_hidden);
    assert_eq!(igpu_pill(1).active_segments().len(), 1);
    assert_eq!(igpu_pill(1).active_segments()[0].text.as_str(), "12%");
}

#[test]
fn a11y_summaries_describe_live_segments_visual_only_rings_and_custom_labels() {
    let mut snap = sample_snapshot(42.0, 52.0, 50.0);
    snap.network.total_rx_bytes_per_sec = 12.4 * 1024.0 * 1024.0;
    snap.network.total_tx_bytes_per_sec = 1.2 * 1024.0 * 1024.0;
    let ring = RingBuffer::new_60s();

    // Standard preset includes live metric values in screen-reader names.
    let std_cfg = Arc::new(PulseConfig::default());
    let (std_frame, _, _) =
        build_panel_frame(&snap, &ring, &std_cfg, ThemeContext::cosmic_dark(), 1);
    let std_pill = |i: usize| match &std_frame.entries[i] {
        PanelEntry::Pill(p) => p,
        PanelEntry::Separator(_) => panic!("expected pill at {i}"),
    };
    assert_eq!(std_pill(0).a11y_summary.as_str(), "CPU 42% 52°C");
    assert_eq!(std_pill(2).a11y_summary.as_str(), "GPU Zzz");
    assert_eq!(std_pill(4).a11y_summary.as_str(), "Memory 50%");
    assert_eq!(
        std_pill(6).a11y_summary.as_str(),
        "Network ↓12.4 MiB/s ↑1.2 MiB/s"
    );

    // MicroRingsOnly (no text segments) exposes quantized percentage in a11y summary.
    let mut rings_cfg = PulseConfig::default();
    rings_cfg.top_bar.apply_preset(LayoutPreset::MicroRingsOnly);
    let rings_cfg = Arc::new(rings_cfg);
    let (rings_frame, _, _) =
        build_panel_frame(&snap, &ring, &rings_cfg, ThemeContext::cosmic_dark(), 1);
    let rings_pill = |i: usize| match &rings_frame.entries[i] {
        PanelEntry::Pill(p) => p,
        PanelEntry::Separator(_) => panic!("expected pill at {i}"),
    };
    assert_eq!(rings_pill(0).active_segments(), []);
    assert_eq!(rings_pill(0).a11y_summary.as_str(), "CPU 42%");
    // MicroRingsOnly GPU pill in D3cold must stay visual-only (never inject "Zzz" text into a 26px ring slot).
    assert_eq!(rings_pill(2).active_segments(), []);
    assert_eq!(rings_pill(2).a11y_summary.as_str(), "GPU 0%");
    assert_eq!(rings_pill(4).active_segments(), []);
    assert_eq!(rings_pill(4).a11y_summary.as_str(), "Memory 50%");

    // Custom pill label overrides the default prefix in a11y summary.
    let custom_cfg = Arc::new(PulseConfig {
        top_bar: TopBarConfig {
            items: vec![TopBarItem::Cpu(CpuPillConfig {
                label: Some(String::from("Package")),
                temp_mode: CpuTempDisplay::Off,
                ..CpuPillConfig::default()
            })],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    });
    let (custom_frame, _, _) =
        build_panel_frame(&snap, &ring, &custom_cfg, ThemeContext::cosmic_dark(), 1);
    if let PanelEntry::Pill(p) = &custom_frame.entries[0] {
        assert_eq!(p.a11y_summary.as_str(), "Package 42%");
    } else {
        panic!("expected pill");
    }
}

#[test]
fn hidden_pills_with_dynamic_thresholds_do_not_dirty_render_key() {
    let ring = RingBuffer::new_60s();
    let mut hidden_cfg = PulseConfig {
        top_bar: TopBarConfig {
            items: vec![TopBarItem::FanSensor(FanSensorPillConfig {
                target: FanSensorTarget::SpecificSensor(String::from("test/0/temp1")),
                hide_when_zero: true,
                ..FanSensorPillConfig::default()
            })],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };
    hidden_cfg.alerts.sensor_overrides.insert(
        String::from("test/0/temp1"),
        pulse_config::AlertThreshold::new(50.0, 80.0, false),
    );
    hidden_cfg.theme.module_overrides.insert(
        ModuleId::Thermal,
        ModuleColorOverride {
            pill_bg: Some(ColorSpec::Threshold {
                normal: Rgba8::rgb(10, 20, 30),
                warn: Rgba8::rgb(200, 150, 0),
                critical: Rgba8::rgb(220, 30, 30),
                mode: pulse_config::ThresholdMode::SmoothGradient,
            }),
            ..Default::default()
        },
    );
    let hidden_cfg = Arc::new(hidden_cfg);
    let mut snap_a = SystemSnapshot::default();
    snap_a.hwmon.chips.push(HwmonChip {
        chip_name: String::from("test"),
        device_id: String::from("0"),
        sensors: vec![HwmonSensor {
            id: SensorId {
                chip_name: String::from("test"),
                device_id: String::from("0"),
                kind: SensorKind::Temperature,
                channel: 1,
            },
            label: String::from("T1"),
            value: -5.0,
            min: None,
            max: None,
            crit: None,
            fault: false,
        }],
        ..Default::default()
    });
    let mut snap_b = snap_a.clone();
    snap_b.hwmon.chips[0].sensors[0].value = 0.0;
    let (_, key_a, _) =
        build_panel_frame(&snap_a, &ring, &hidden_cfg, ThemeContext::cosmic_dark(), 1);
    let (_, key_b, _) =
        build_panel_frame(&snap_b, &ring, &hidden_cfg, ThemeContext::cosmic_dark(), 1);
    assert_eq!(key_a, key_b);
    assert_eq!(key_a.items[0].pill_bg, Rgba8::TRANSPARENT);
    assert_eq!(key_a.items[0].pill_border, Rgba8::TRANSPARENT);

    // SizeStandard::Si missing VRAM/RAM fallback uses "--GB".
    let mut si_cfg = PulseConfig {
        top_bar: TopBarConfig {
            items: vec![TopBarItem::Memory(MemoryPillConfig {
                display_mode: MemoryDisplayMode::UsedAmount,
                ..MemoryPillConfig::default()
            })],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };
    si_cfg.units.size_standard = SizeStandard::Si;
    let (si_frame, _, _) = build_panel_frame(
        &SystemSnapshot::default(),
        &ring,
        &Arc::new(si_cfg),
        ThemeContext::cosmic_dark(),
        1,
    );
    if let PanelEntry::Pill(p) = &si_frame.entries[0] {
        assert_eq!(p.active_segments()[0].text.as_str(), "--GB");
    } else {
        panic!("expected pill");
    }
}

#[test]
fn disabled_pills_render_invisible_and_keep_render_key_invariant() {
    let mut cfg = PulseConfig::default();
    cfg.top_bar.items = vec![
        TopBarItem::Cpu(CpuPillConfig {
            enabled: false,
            ..CpuPillConfig::default()
        }),
        TopBarItem::Gpu(GpuPillConfig {
            enabled: false,
            ..GpuPillConfig::default()
        }),
        TopBarItem::Memory(MemoryPillConfig {
            enabled: false,
            ..MemoryPillConfig::default()
        }),
        TopBarItem::FanSensor(FanSensorPillConfig {
            enabled: false,
            ..FanSensorPillConfig::default()
        }),
        TopBarItem::Storage(StoragePillConfig {
            enabled: false,
            ..StoragePillConfig::default()
        }),
        TopBarItem::Network(NetworkPillConfig {
            enabled: false,
            ..NetworkPillConfig::default()
        }),
        TopBarItem::Battery(BatteryPillConfig {
            enabled: false,
            ..BatteryPillConfig::default()
        }),
    ];
    let cfg = Arc::new(cfg);

    let snap1 = sample_snapshot(15.0, 42.0, 30.0);
    let snap2 = sample_snapshot(95.0, 88.0, 91.0);
    let ring = RingBuffer::new_60s();

    let (frame1, key1, vis1) =
        build_panel_frame(&snap1, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
    let (_frame2, key2, vis2) =
        build_panel_frame(&snap2, &ring, &cfg, ThemeContext::cosmic_dark(), 1);

    assert_eq!(frame1.entries.len(), cfg.top_bar.items.len());
    for entry in &frame1.entries {
        match entry {
            PanelEntry::Pill(p) => {
                assert!(!p.visible);
                assert_eq!(p.visual, VisualData::None);
                assert_eq!(p.segment_count, 0);
            }
            PanelEntry::Separator(_) => panic!("expected pill"),
        }
    }
    assert_eq!(key1, key2);
    assert_eq!(vis1, vis2);
    assert!(vis1.iter().all(|v| *v == VisualRenderKey::None));
}

#[test]
fn sensor_id_zero_alloc_matcher_equals_canonical_key_across_edge_cases() {
    let cases = [
        SensorId {
            chip_name: String::from("spd5118"),
            device_id: String::from("10-0050"),
            kind: SensorKind::Temperature,
            channel: 1,
        },
        SensorId {
            chip_name: String::from("nct6775"),
            device_id: String::from("platform/nct6775.656"),
            kind: SensorKind::Fan,
            channel: 12,
        },
        SensorId {
            chip_name: String::from("ucsi_source_psy_USBC000:001"),
            device_id: String::from("0"),
            kind: SensorKind::Voltage,
            channel: 0,
        },
        SensorId {
            chip_name: String::from("amdgpu"),
            device_id: String::from("0000:03:00.0"),
            kind: SensorKind::Power,
            channel: 2,
        },
    ];

    for id in &cases {
        let canonical = id.canonical_key();
        assert!(
            sensor_id_matches_canonical_key(id, &canonical),
            "exact canonical key `{canonical}` must match"
        );
        assert!(!sensor_id_matches_canonical_key(
            id,
            &format!("{canonical}0")
        ));
        assert!(!sensor_id_matches_canonical_key(
            id,
            &format!("x{canonical}")
        ));
    }

    // Reject leading-zero channel suffixes that Display/canonical_key never produce.
    assert!(!sensor_id_matches_canonical_key(
        &cases[0],
        "spd5118/10-0050/temp01"
    ));
    // Reject mismatched channel, kind, or missing channel digits.
    assert!(!sensor_id_matches_canonical_key(
        &cases[0],
        "spd5118/10-0050/temp2"
    ));
    assert!(!sensor_id_matches_canonical_key(
        &cases[0],
        "spd5118/10-0050/fan1"
    ));
    assert!(!sensor_id_matches_canonical_key(
        &cases[0],
        "spd5118/10-0050/temp"
    ));
}

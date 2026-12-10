// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use pulse_config::{ColorResolver, SizeStandard, TempUnit, ThemeContext};
use pulse_config::{ModuleId, PulseConfig};
use pulse_telemetry::{DrmEngineUsage, DrmGtFreq, GpuVendor, HistoryPoint, SystemSnapshot};

use super::*;
use crate::views::tabs::TabUiState;

const GIB: u64 = 1024 * 1024 * 1024;

fn make_ctx<'a>(
    config: &'a PulseConfig,
    snapshot: &'a SystemSnapshot,
    history_60s: &'a [HistoryPoint],
    ui_state: &'a TabUiState,
    in_flatpak: bool,
) -> TabContext<'a> {
    TabContext::new(
        config,
        snapshot,
        history_60s,
        &[],
        ThemeContext::cosmic_dark(),
        ui_state,
        false,
        in_flatpak,
    )
}

fn sample_active_nvidia() -> NvidiaGpuSnapshot {
    NvidiaGpuSnapshot {
        index: 0,
        pci_bus_id: String::from("0000:02:00.0"),
        name: String::from("NVIDIA GeForce RTX 5090"),
        uuid: Some(String::from("GPU-test-uuid")),
        driver_version: Some(String::from("595.45.04")),
        power_state: GpuPowerState::Active,
        gpu_util_percent: Some(72),
        memory_util_percent: Some(45),
        encoder_util_percent: Some(18),
        decoder_util_percent: Some(6),
        vram_used_bytes: Some(12 * GIB),
        vram_total_bytes: Some(32 * GIB),
        vram_free_bytes: Some(20 * GIB),
        temperature_celsius: Some(68.0),
        hotspot_temp_celsius: Some(77.5),
        power_draw_watts: Some(315.4),
        power_limit_watts: Some(450.0),
        graphics_clock_mhz: Some(2520),
        memory_clock_mhz: Some(14001),
        sm_clock_mhz: Some(2520),
        fan_speed_percent: Some(54),
        pstate: Some(0),
        pcie_tx_kib_per_sec: Some(12_800),
        pcie_rx_kib_per_sec: Some(1_572_864),
        throttle_reasons: Some(NVML_THROTTLE_GPU_IDLE),
    }
}

fn sample_sleeping_nvidia() -> NvidiaGpuSnapshot {
    NvidiaGpuSnapshot {
        index: 0,
        pci_bus_id: String::from("0000:02:00.0"),
        name: String::from("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
        uuid: Some(String::from("GPU-laptop-d3")),
        driver_version: Some(String::from("595.45.04")),
        power_state: GpuPowerState::SuspendedD3,
        vram_total_bytes: Some(12 * GIB),
        // Deliberately inject stale dynamic fields to verify the D3 safe view ignores them!
        gpu_util_percent: Some(99),
        temperature_celsius: Some(91.0),
        power_draw_watts: Some(140.0),
        power_limit_watts: Some(140.0),
        graphics_clock_mhz: Some(2400),
        memory_clock_mhz: Some(9000),
        sm_clock_mhz: Some(2400),
        pcie_tx_kib_per_sec: Some(50_000),
        pcie_rx_kib_per_sec: Some(50_000),
        throttle_reasons: Some(NVML_THROTTLE_HW_THERMAL),
        ..Default::default()
    }
}

fn sample_intel_igpu() -> DrmGpuSnapshot {
    DrmGpuSnapshot {
        card_name: String::from("card1"),
        pci_bus_id: String::from("0000:00:02.0"),
        vendor: GpuVendor::Intel,
        vendor_id: 0x8086,
        device_id: 0x7d55,
        driver: String::from("i915"),
        power_state: GpuPowerState::Active,
        gpu_busy_percent: None,
        cur_freq_mhz: Some(450),
        act_freq_mhz: Some(400),
        min_freq_mhz: Some(300),
        max_freq_mhz: Some(2350),
        gt_freqs: vec![
            DrmGtFreq {
                gt_index: 0,
                act_freq_mhz: Some(400),
                cur_freq_mhz: Some(450),
                min_freq_mhz: Some(300),
                max_freq_mhz: Some(2350),
                boost_freq_mhz: Some(2350),
            },
            DrmGtFreq {
                gt_index: 1,
                act_freq_mhz: Some(300),
                cur_freq_mhz: Some(300),
                min_freq_mhz: Some(300),
                max_freq_mhz: Some(1600),
                boost_freq_mhz: None,
            },
        ],
        temperature_celsius: Some(44.0),
        power_watts: Some(4.2),
        ..Default::default()
    }
}

fn sample_amd_dgpu() -> DrmGpuSnapshot {
    DrmGpuSnapshot {
        card_name: String::from("card2"),
        pci_bus_id: String::from("0000:03:00.0"),
        vendor: GpuVendor::Amd,
        vendor_id: 0x1002,
        device_id: 0x744c,
        driver: String::from("amdgpu"),
        power_state: GpuPowerState::Active,
        gpu_busy_percent: Some(61.5),
        cur_freq_mhz: Some(2210),
        act_freq_mhz: Some(2180),
        min_freq_mhz: Some(500),
        max_freq_mhz: Some(2615),
        vram_used_bytes: Some(8 * GIB),
        vram_total_bytes: Some(24 * GIB),
        gtt_used_bytes: Some(512 * 1024 * 1024),
        gtt_total_bytes: Some(16 * GIB),
        temperature_celsius: Some(63.0),
        power_watts: Some(188.5),
        fan_rpm: Some(1650),
        ..Default::default()
    }
}

#[test]
fn empty_state_when_no_gpus_detected() {
    let config = PulseConfig::default();
    let snap = SystemSnapshot::default();
    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &[], &ui, false);

    let model = build_gpu_tab_model(&ctx);
    assert_eq!(model.selectors, Vec::new());
    assert_eq!(model.selected_key, None);
    assert!(matches!(model.body, GpuDetailBody::Empty { .. }));

    // Smoke-test iced widget construction.
    let _el = view(&ctx);
}

#[test]
fn multi_gpu_selector_stable_keys_selection_and_stale_fallback() {
    let config = PulseConfig::default();
    let snap = SystemSnapshot {
        nvidia_gpus: vec![sample_active_nvidia()],
        drm_gpus: vec![sample_intel_igpu(), sample_amd_dgpu()],
        ..Default::default()
    };

    // 1. Default (`selected_gpu_key = None`) selects active primary NVIDIA GPU.
    let mut ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &[], &ui, false);
    let model = build_gpu_tab_model(&ctx);
    assert_eq!(model.selectors.len(), 3);
    assert_eq!(model.selectors[0].key, "nvml:0000:02:00.0");
    assert_eq!(model.selectors[0].label, "RTX 5090");
    assert!(model.selectors[0].selected);
    assert_eq!(model.selectors[1].key, "drm:card1");
    assert_eq!(model.selectors[1].label, "Intel iGPU");
    assert!(!model.selectors[1].selected);
    assert_eq!(model.selectors[2].key, "drm:card2");
    assert_eq!(model.selectors[2].label, "AMD dGPU");
    assert!(!model.selectors[2].selected);
    assert_eq!(model.selected_key.as_deref(), Some("nvml:0000:02:00.0"));
    assert!(matches!(model.body, GpuDetailBody::ActiveNvidia(_)));

    // 2. Selecting Intel iGPU explicitly honors `selected_gpu_key`.
    ui.selected_gpu_key = Some(String::from("drm:card1"));
    let ctx_intel = make_ctx(&config, &snap, &[], &ui, false);
    let model_intel = build_gpu_tab_model(&ctx_intel);
    assert_eq!(model_intel.selected_key.as_deref(), Some("drm:card1"));
    assert!(model_intel.selectors[1].selected);
    assert!(matches!(model_intel.body, GpuDetailBody::ActiveDrm(_)));

    // 3. Selecting AMD dGPU explicitly honors `selected_gpu_key`.
    ui.selected_gpu_key = Some(String::from("drm:card2"));
    let ctx_amd = make_ctx(&config, &snap, &[], &ui, false);
    let model_amd = build_gpu_tab_model(&ctx_amd);
    assert_eq!(model_amd.selected_key.as_deref(), Some("drm:card2"));
    assert!(model_amd.selectors[2].selected);
    assert!(matches!(model_amd.body, GpuDetailBody::ActiveDrm(_)));

    // 4. Stale key falls back cleanly to active/primary GPU.
    ui.selected_gpu_key = Some(String::from("nvml:0000:99:00.0"));
    let ctx_stale = make_ctx(&config, &snap, &[], &ui, false);
    let model_stale = build_gpu_tab_model(&ctx_stale);
    assert_eq!(
        model_stale.selected_key.as_deref(),
        Some("nvml:0000:02:00.0")
    );

    // 5. Hybrid host with sleeping NVIDIA + active Intel iGPU defaults to active Intel iGPU,
    //    while preserving clickable D3 NVIDIA selector pill.
    let hybrid_snap = SystemSnapshot {
        nvidia_gpus: vec![sample_sleeping_nvidia()],
        drm_gpus: vec![sample_intel_igpu()],
        ..Default::default()
    };
    ui.selected_gpu_key = None;
    let ctx_hybrid = make_ctx(&config, &hybrid_snap, &[], &ui, false);
    let model_hybrid = build_gpu_tab_model(&ctx_hybrid);
    assert_eq!(model_hybrid.selected_key.as_deref(), Some("drm:card1"));
    assert!(model_hybrid.selectors[0].label.contains("D3"));
    assert!(matches!(model_hybrid.body, GpuDetailBody::ActiveDrm(_)));

    // Selecting the sleeping NVIDIA pill shows the safe D3 view.
    ui.selected_gpu_key = Some(String::from("nvml:0000:02:00.0"));
    let ctx_hybrid_d3 = make_ctx(&config, &hybrid_snap, &[], &ui, false);
    let model_hybrid_d3 = build_gpu_tab_model(&ctx_hybrid_d3);
    assert_eq!(
        model_hybrid_d3.selected_key.as_deref(),
        Some("nvml:0000:02:00.0")
    );
    assert!(matches!(model_hybrid_d3.body, GpuDetailBody::Sleeping(_)));

    let _el = view(&ctx_hybrid_d3);
}

#[test]
fn active_nvidia_renders_hero_clocks_pcie_power_bar_vram_media_and_throttle() {
    let mut config = PulseConfig::default();
    config.units.temp = TempUnit::Fahrenheit;
    config.units.size_standard = SizeStandard::Iec;

    let mut nv = sample_active_nvidia();
    nv.throttle_reasons =
        Some(NVML_THROTTLE_GPU_IDLE | NVML_THROTTLE_SW_POWER_CAP | NVML_THROTTLE_HW_THERMAL);

    let snap = SystemSnapshot {
        nvidia_gpus: vec![nv],
        ..Default::default()
    };
    let history = vec![
        HistoryPoint {
            gpu_percent: Some(40.0),
            ..Default::default()
        },
        HistoryPoint {
            gpu_percent: Some(72.0),
            ..Default::default()
        },
    ];
    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &history, &ui, false);
    let model = build_gpu_tab_model(&ctx);

    let GpuDetailBody::ActiveNvidia(m) = model.body else {
        panic!("expected ActiveNvidia model");
    };
    assert_eq!(m.title, "NVIDIA GeForce RTX 5090");
    assert_eq!(m.util_text, "72%");
    assert_eq!(
        m.temp_badge.as_ref().map(|(s, _)| s.as_str()),
        Some("154°F")
    );
    assert_eq!(m.pstate_badge.as_ref().map(|(s, _)| s.as_str()), Some("P0"));
    assert!(m.metadata_subtitle.contains("595.45.04"));
    assert!(m.metadata_subtitle.contains("0000:02:00.0"));

    let throttle = m.throttle.expect("non-idle throttle flags decoded");
    assert_eq!(throttle.severity, AlertSeverity::Critical);
    assert!(throttle.summary.contains("HW Thermal"));
    assert!(throttle.summary.contains("Power Cap"));

    assert_eq!(m.graphics_clock_text.as_deref(), Some("2520 MHz"));
    assert_eq!(m.memory_clock_text.as_deref(), Some("14001 MHz"));
    assert_eq!(m.sm_clock_text.as_deref(), Some("2520 MHz"));
    assert_eq!(m.pcie_tx_text.as_deref(), Some("12.5 MiB/s"));
    assert_eq!(m.pcie_rx_text.as_deref(), Some("1.50 GiB/s"));
    assert_eq!(m.encoder_util_text.as_deref(), Some("18%"));
    assert_eq!(m.decoder_util_text.as_deref(), Some("6%"));

    let power_bar = m.power.bar.expect("power limit bar present");
    assert!((power_bar.ratio - (315.4 / 450.0)).abs() < 1e-3);
    assert_eq!(m.power.summary_right, "315.4W / 450W");
    assert_eq!(m.power.fan_speed_text.as_deref(), Some("54%"));
    assert!(m.power.hotspot_temp_text.is_some());
    assert!(m.power.unavailable_note.is_none());

    let vram = m.vram.expect("VRAM breakdown present");
    assert_eq!(vram.used_text, "12.0 GiB");
    assert_eq!(vram.free_text, "20.0 GiB");
    assert_eq!(vram.total_text, "32.0 GiB");
    assert!((vram.bar.ratio - 0.375).abs() < 1e-3);
    assert!(m.sparkline.is_some());

    let _el = view(&ctx);
}

#[test]
fn active_nvidia_handles_post_wake_filtered_power_and_idle_throttle_cleanly() {
    let config = PulseConfig::default();
    let mut nv = sample_active_nvidia();
    nv.power_draw_watts = None;
    nv.power_limit_watts = Some(175.0);
    nv.sm_clock_mhz = None;
    nv.fan_speed_percent = None;
    nv.throttle_reasons = Some(NVML_THROTTLE_GPU_IDLE);

    let snap = SystemSnapshot {
        nvidia_gpus: vec![nv],
        ..Default::default()
    };
    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &snap, &[], &ui, false);
    let model = build_gpu_tab_model(&ctx);

    let GpuDetailBody::ActiveNvidia(m) = model.body else {
        panic!("expected ActiveNvidia model");
    };
    assert!(m.throttle.is_none(), "GPU_IDLE bit must not warn");
    assert!(m.sm_clock_text.is_none());
    assert!(m.power.fan_speed_text.is_none());
    assert_eq!(m.power.draw_text, "--W");
    assert_eq!(m.power.summary_right, "--W / 175W");
    assert!(m.power.unavailable_note.is_some());
    let bar = m
        .power
        .bar
        .expect("power bar track retained when limit known");
    assert!(bar.ratio.abs() < f32::EPSILON);

    let _el = view(&ctx);
}

#[test]
fn sleeping_d3_and_transitioning_views_never_expose_stale_dynamic_metrics() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();

    // 1. NVIDIA SuspendedD3 with deliberately polluted dynamic fields.
    let snap_d3 = SystemSnapshot {
        nvidia_gpus: vec![sample_sleeping_nvidia()],
        ..Default::default()
    };
    let ctx_d3 = make_ctx(&config, &snap_d3, &[], &ui, false);
    let model_d3 = build_gpu_tab_model(&ctx_d3);
    let GpuDetailBody::Sleeping(s) = model_d3.body else {
        panic!("expected Sleeping safe view for SuspendedD3 NVIDIA GPU");
    };
    assert_eq!(s.badge_label, "Sleeping (D3)");
    assert_eq!(s.status_code, "D3cold");
    assert!(s.explanation.contains("Zero NVML queries"));
    assert!(
        s.identity_rows
            .iter()
            .any(|(k, v)| k == "PCI Address" && v == "0000:02:00.0")
    );
    assert!(
        s.identity_rows
            .iter()
            .any(|(k, v)| k == "VRAM Capacity" && v == "12 GiB")
    );
    assert!(
        !s.identity_rows
            .iter()
            .any(|(k, _)| k.contains("Clock") || k.contains("Power"))
    );
    let _el_d3 = view(&ctx_d3);

    // 2. NVIDIA Transitioning (`Waking…`).
    let mut waking_nv = sample_sleeping_nvidia();
    waking_nv.power_state = GpuPowerState::Transitioning;
    let snap_waking = SystemSnapshot {
        nvidia_gpus: vec![waking_nv],
        ..Default::default()
    };
    let ctx_waking = make_ctx(&config, &snap_waking, &[], &ui, false);
    let model_waking = build_gpu_tab_model(&ctx_waking);
    let GpuDetailBody::Sleeping(w) = model_waking.body else {
        panic!("expected Sleeping/Waking safe view for Transitioning NVIDIA GPU");
    };
    assert_eq!(w.badge_label, "Waking…");
    assert!(w.accent_border.is_some());
    let _el_waking = view(&ctx_waking);

    // 3. DRM SuspendedD3.
    let mut sleeping_amd = sample_amd_dgpu();
    sleeping_amd.power_state = GpuPowerState::SuspendedD3;
    let snap_drm_d3 = SystemSnapshot {
        drm_gpus: vec![sleeping_amd],
        ..Default::default()
    };
    let ctx_drm_d3 = make_ctx(&config, &snap_drm_d3, &[], &ui, false);
    let model_drm_d3 = build_gpu_tab_model(&ctx_drm_d3);
    let GpuDetailBody::Sleeping(drm_s) = model_drm_d3.body else {
        panic!("expected Sleeping safe view for SuspendedD3 DRM GPU");
    };
    assert_eq!(drm_s.badge_label, "Sleeping (D3)");
    assert!(
        drm_s
            .identity_rows
            .iter()
            .any(|(k, v)| k == "DRM Card" && v == "card2")
    );
    assert!(
        drm_s
            .identity_rows
            .iter()
            .any(|(k, v)| k == "VRAM Capacity" && v == "24 GiB")
    );
    let _el_drm_d3 = view(&ctx_drm_d3);
}

#[test]
fn active_drm_intel_amd_fdinfo_opt_in_and_flatpak_banner_states() {
    let ui = TabUiState::new();

    // 1. Intel iGPU with fdinfo disabled (`!in_flatpak`).
    let mut config = PulseConfig {
        enable_gpu_fdinfo: false,
        ..Default::default()
    };
    let snap_intel = SystemSnapshot {
        drm_gpus: vec![sample_intel_igpu()],
        ..Default::default()
    };
    let ctx_off = make_ctx(&config, &snap_intel, &[], &ui, false);
    let model_off = build_gpu_tab_model(&ctx_off);
    let GpuDetailBody::ActiveDrm(m_off) = model_off.body else {
        panic!("expected ActiveDrm model");
    };
    assert!(!m_off.fdinfo_enabled);
    assert_eq!(m_off.fdinfo_state, FdinfoState::DisabledOptIn);
    assert_eq!(m_off.hero_value, "400 MHz");
    assert!(
        m_off
            .clock_rows
            .iter()
            .any(|(k, v)| k == "Actual Clock" && v == "400 MHz")
    );
    assert!(
        m_off
            .clock_rows
            .iter()
            .any(|(k, v)| k == "Current Clock" && v == "450 MHz")
    );
    assert!(
        m_off
            .clock_rows
            .iter()
            .any(|(k, v)| k == "Min / Max Clock" && v == "300 – 2350 MHz")
    );
    assert!(m_off.clock_rows.iter().any(|(k, _)| k == "GT0 (Render)"));
    assert!(m_off.clock_rows.iter().any(|(k, _)| k == "GT1 (Media)"));
    let _ = view(&ctx_off);

    // 2. Intel iGPU with fdinfo enabled but idle (zero active DRM clients).
    config.enable_gpu_fdinfo = true;
    let ctx_idle = make_ctx(&config, &snap_intel, &[], &ui, false);
    let model_idle = build_gpu_tab_model(&ctx_idle);
    let GpuDetailBody::ActiveDrm(m_idle) = model_idle.body else {
        panic!("expected ActiveDrm model");
    };
    assert!(m_idle.fdinfo_enabled);
    assert_eq!(m_idle.fdinfo_state, FdinfoState::EnabledIdle);
    let _ = view(&ctx_idle);

    // 3. AMD dGPU with fdinfo enabled + multiple engines + VRAM/GTT breakdown.
    let mut amd = sample_amd_dgpu();
    amd.fdinfo_engines = vec![
        DrmEngineUsage {
            name: String::from("copy"),
            busy_percent: 4.5,
        },
        DrmEngineUsage {
            name: String::from("render"),
            busy_percent: 62.0,
        },
        DrmEngineUsage {
            name: String::from("video"),
            busy_percent: 15.2,
        },
        DrmEngineUsage {
            name: String::from("compute"),
            busy_percent: 28.0,
        },
    ];
    let snap_amd = SystemSnapshot {
        drm_gpus: vec![amd],
        ..Default::default()
    };
    let ctx_amd = make_ctx(&config, &snap_amd, &[], &ui, false);
    let model_amd = build_gpu_tab_model(&ctx_amd);
    let GpuDetailBody::ActiveDrm(m_amd) = model_amd.body else {
        panic!("expected ActiveDrm model for AMD dGPU");
    };
    assert_eq!(m_amd.hero_value, "62%");
    let vram = m_amd.vram.expect("AMD VRAM bar present");
    assert_eq!(vram.used_text, "8.0 GiB");
    assert_eq!(vram.free_text, "16.0 GiB");
    assert_eq!(vram.total_text, "24.0 GiB");
    assert!(vram.gtt_summary.is_some());

    let FdinfoState::EnabledEngines(engines) = m_amd.fdinfo_state else {
        panic!("expected EnabledEngines");
    };
    let labels: Vec<&str> = engines.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(labels, vec!["Render", "Compute", "Video", "Copy"]);
    assert_eq!(engines[0].busy_text, "62.0%");
    let _el_amd = view(&ctx_amd);

    // 4. Flatpak sandbox overrides fdinfo body with Flatpak isolation banner.
    let ctx_flatpak = make_ctx(&config, &snap_amd, &[], &ui, true);
    let model_flatpak = build_gpu_tab_model(&ctx_flatpak);
    let GpuDetailBody::ActiveDrm(m_fp) = model_flatpak.body else {
        panic!("expected ActiveDrm model in Flatpak");
    };
    assert_eq!(m_fp.fdinfo_state, FdinfoState::FlatpakIsolated);
    let _el_fp = view(&ctx_flatpak);
}

#[test]
fn pcie_formatting_throttle_decoding_and_duplicate_gpu_disambiguation() {
    assert_eq!(format_pcie_kib_per_sec(None), "-- KiB/s");
    assert_eq!(format_pcie_kib_per_sec(Some(0)), "0 KiB/s");
    assert_eq!(format_pcie_kib_per_sec(Some(1023)), "1023 KiB/s");
    assert_eq!(format_pcie_kib_per_sec(Some(1024)), "1.0 MiB/s");
    assert_eq!(format_pcie_kib_per_sec(Some(12_800)), "12.5 MiB/s");
    assert_eq!(format_pcie_kib_per_sec(Some(1_048_576)), "1.00 GiB/s");

    let config = PulseConfig::default();
    let resolved = ColorResolver::from_theme_config(ThemeContext::cosmic_dark(), &config.theme)
        .resolve_module(ModuleId::Gpu, &config.theme, None);
    assert!(decode_throttle_indicator(None, &resolved).is_none());
    assert!(decode_throttle_indicator(Some(0), &resolved).is_none());
    assert!(decode_throttle_indicator(Some(NVML_THROTTLE_GPU_IDLE), &resolved).is_none());

    let power_cap =
        decode_throttle_indicator(Some(NVML_THROTTLE_SW_POWER_CAP), &resolved).expect("warn");
    assert_eq!(power_cap.severity, AlertSeverity::Warn);
    assert_eq!(power_cap.summary, "Power Cap");

    let power_brake =
        decode_throttle_indicator(Some(NVML_THROTTLE_HW_POWER_BRAKE), &resolved).expect("critical");
    assert_eq!(power_brake.severity, AlertSeverity::Critical);
    assert_eq!(power_brake.summary, "Power Brake");

    let unknown = decode_throttle_indicator(Some(1 << 20), &resolved).expect("unknown bit");
    assert_eq!(unknown.severity, AlertSeverity::Warn);
    assert_eq!(unknown.summary, "Flags 0x100000");

    // Dual identical NVIDIA GPUs disambiguate selector pills by PCI BDF.
    let mut gpu2 = sample_active_nvidia();
    gpu2.index = 1;
    gpu2.pci_bus_id = String::from("0000:05:00.0");
    let dual_snap = SystemSnapshot {
        nvidia_gpus: vec![sample_active_nvidia(), gpu2],
        ..Default::default()
    };
    let ui = TabUiState::new();
    let ctx = make_ctx(&config, &dual_snap, &[], &ui, false);
    let model = build_gpu_tab_model(&ctx);
    assert_eq!(model.selectors.len(), 2);
    assert_ne!(model.selectors[0].key, model.selectors[1].key);
    assert_ne!(model.selectors[0].label, model.selectors[1].label);
    assert!(model.selectors[0].label.contains("02:00.0"));
    assert!(model.selectors[1].label.contains("05:00.0"));
}

#[test]
fn units_thresholds_long_d3_pill_suffix_gtt_fallback_and_engine_names() {
    // 1. SI units & critical thermal/utilization alert elevation on NVIDIA.
    let mut config = PulseConfig::default();
    config.units.size_standard = SizeStandard::Si;
    config.units.temp = TempUnit::Celsius;
    let mut hot_nv = sample_active_nvidia();
    hot_nv.temperature_celsius = Some(92.0);
    hot_nv.gpu_util_percent = Some(98);
    hot_nv.vram_used_bytes = Some(10_000_000_000);
    hot_nv.vram_total_bytes = Some(32_000_000_000);
    hot_nv.vram_free_bytes = None;
    let snap_hot = SystemSnapshot {
        nvidia_gpus: vec![hot_nv],
        ..Default::default()
    };
    let ui = TabUiState::new();
    let ctx_hot = make_ctx(&config, &snap_hot, &[], &ui, false);
    let model_hot = build_gpu_tab_model(&ctx_hot);
    let GpuDetailBody::ActiveNvidia(m_hot) = model_hot.body else {
        panic!("expected ActiveNvidia");
    };
    assert_eq!(
        m_hot.temp_badge.as_ref().map(|(s, _)| s.as_str()),
        Some("92°C")
    );
    assert!(m_hot.accent_border.is_some());
    let vram = m_hot.vram.expect("VRAM breakdown");
    assert_eq!(vram.used_text, "10.0 GB");
    assert_eq!(vram.free_text, "22.0 GB");
    assert_eq!(vram.total_text, "32.0 GB");
    let _ = view(&ctx_hot);

    // 2. Very long sleeping GPU name preserves `" · D3"` and `" · Waking"` suffixes cleanly.
    let mut long_d3 = sample_sleeping_nvidia();
    long_d3.name = String::from("NVIDIA RTX 6000 Ada Generation Workstation Edition");
    let mut long_waking = long_d3.clone();
    long_waking.index = 1;
    long_waking.pci_bus_id = String::from("0000:04:00.0");
    long_waking.power_state = GpuPowerState::Transitioning;
    let snap_long = SystemSnapshot {
        nvidia_gpus: vec![long_d3, long_waking],
        ..Default::default()
    };
    let ctx_long = make_ctx(&config, &snap_long, &[], &ui, false);
    let model_long = build_gpu_tab_model(&ctx_long);
    assert!(model_long.selectors[0].label.ends_with(" · D3"));
    assert!(model_long.selectors[0].label.chars().count() <= MAX_GPU_PILL_CHARS);
    assert!(model_long.selectors[1].label.ends_with(" · Waking"));
    assert!(model_long.selectors[1].label.chars().count() <= MAX_GPU_PILL_CHARS);

    // 3. DRM GPU with GTT only (no dedicated VRAM) renders GTT Memory breakdown card.
    let mut gtt_only = sample_intel_igpu();
    gtt_only.gtt_used_bytes = Some(2 * GIB);
    gtt_only.gtt_total_bytes = Some(16 * GIB);
    let snap_gtt = SystemSnapshot {
        drm_gpus: vec![gtt_only],
        ..Default::default()
    };
    let ctx_gtt = make_ctx(&config, &snap_gtt, &[], &ui, false);
    let model_gtt = build_gpu_tab_model(&ctx_gtt);
    let GpuDetailBody::ActiveDrm(m_gtt) = model_gtt.body else {
        panic!("expected ActiveDrm");
    };
    let gtt_vram = m_gtt.vram.expect("GTT fallback card present");
    assert_eq!(gtt_vram.title, "GTT Memory");
    assert!(gtt_vram.gtt_summary.is_none());
    let _ = view(&ctx_gtt);

    // 4. Engine display name formatting covers standard and custom hyphen/underscore names.
    assert_eq!(format_drm_engine_name("video-enhance"), "Video Enhance");
    assert_eq!(format_drm_engine_name("sdma"), "DMA Copy");
    assert_eq!(format_drm_engine_name("vcn_dec"), "Decode");
    assert_eq!(format_drm_engine_name("custom_media-0"), "Custom Media 0");
}

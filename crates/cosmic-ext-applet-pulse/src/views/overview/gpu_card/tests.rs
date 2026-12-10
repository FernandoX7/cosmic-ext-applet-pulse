// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use pulse_config::{ColorSpec, TempUnit, ThemeContext, ThresholdMode};
use pulse_config::{ModuleId, PulseConfig, Rgba8, SizeStandard};
use pulse_telemetry::DrmGtFreq;
use pulse_telemetry::{
    DrmGpuSnapshot, GpuPowerState, GpuVendor, HistoryPoint, NvidiaGpuSnapshot, SystemSnapshot,
};

use super::*;
use crate::widgets::charts::OverviewChartCaches;

const GIB: u64 = 1024 * 1024 * 1024;

fn make_active_nvidia() -> NvidiaGpuSnapshot {
    NvidiaGpuSnapshot {
        index: 0,
        pci_bus_id: String::from("0000:02:00.0"),
        name: String::from("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
        power_state: GpuPowerState::Active,
        gpu_util_percent: Some(42),
        vram_used_bytes: Some(4_509_715_661), // ~4.2 GiB
        vram_total_bytes: Some(12 * GIB),
        temperature_celsius: Some(58.0),
        power_draw_watts: Some(38.4),
        graphics_clock_mhz: Some(2_100),
        ..Default::default()
    }
}

fn make_sleeping_nvidia() -> NvidiaGpuSnapshot {
    NvidiaGpuSnapshot {
        index: 0,
        pci_bus_id: String::from("0000:02:00.0"),
        name: String::from("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
        power_state: GpuPowerState::SuspendedD3,
        vram_total_bytes: Some(12 * GIB),
        ..Default::default()
    }
}

fn make_intel_igpu(busy_percent: Option<f32>) -> DrmGpuSnapshot {
    DrmGpuSnapshot {
        card_name: String::from("card1"),
        pci_bus_id: String::from("0000:00:02.0"),
        vendor: GpuVendor::Intel,
        vendor_id: 0x8086,
        driver: String::from("i915"),
        power_state: GpuPowerState::Active,
        gpu_busy_percent: busy_percent,
        act_freq_mhz: Some(850),
        cur_freq_mhz: Some(900),
        min_freq_mhz: Some(300),
        max_freq_mhz: Some(2_250),
        gt_freqs: vec![
            DrmGtFreq {
                gt_index: 0,
                act_freq_mhz: Some(850),
                max_freq_mhz: Some(2_250),
                ..Default::default()
            },
            DrmGtFreq {
                gt_index: 1,
                act_freq_mhz: Some(600),
                max_freq_mhz: Some(1_800),
                ..Default::default()
            },
        ],
        temperature_celsius: Some(44.0),
        ..Default::default()
    }
}

fn make_amd_gpu(with_vram: bool) -> DrmGpuSnapshot {
    DrmGpuSnapshot {
        card_name: String::from("card0"),
        pci_bus_id: String::from("0000:03:00.0"),
        vendor: GpuVendor::Amd,
        vendor_id: 0x1002,
        driver: String::from("amdgpu"),
        power_state: GpuPowerState::Active,
        gpu_busy_percent: Some(64.0),
        act_freq_mhz: Some(2_150),
        cur_freq_mhz: Some(2_150),
        min_freq_mhz: Some(500),
        max_freq_mhz: Some(2_500),
        vram_used_bytes: with_vram.then_some(5 * GIB),
        vram_total_bytes: with_vram.then_some(8 * GIB),
        gtt_used_bytes: Some(2 * GIB),
        gtt_total_bytes: Some(16 * GIB),
        temperature_celsius: Some(68.0),
        power_watts: Some(145.0),
        ..Default::default()
    }
}

fn make_history(gpu_samples: &[Option<f32>]) -> Vec<HistoryPoint> {
    gpu_samples
        .iter()
        .enumerate()
        .map(|(i, &gpu_percent)| HistoryPoint {
            timestamp_us: (i as u64 + 1) * 1_000_000,
            gpu_percent,
            ..Default::default()
        })
        .collect()
}

#[test]
fn cleans_gpu_marketing_names_for_narrow_card() {
    assert_eq!(
        clean_gpu_name("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
        "RTX 5070 Ti Laptop"
    );
    assert_eq!(clean_gpu_name("NVIDIA GeForce RTX 4090"), "RTX 4090");
    assert_eq!(
        clean_gpu_name("NVIDIA® GeForce™ GTX 1660 SUPER"),
        "GTX 1660 SUPER"
    );
    assert_eq!(clean_gpu_name("NVIDIA GeForce MX550"), "GeForce MX550");
    assert_eq!(clean_gpu_name("NVIDIA Quadro RTX 5000"), "Quadro RTX 5000");
    assert_eq!(clean_gpu_name("NVIDIA GPU"), "NVIDIA GPU");
    assert_eq!(clean_gpu_name("   "), "NVIDIA GPU");

    let long_cleaned = clean_gpu_name("NVIDIA RTX 5000 Ada Generation Workstation Laptop GPU");
    assert!(long_cleaned.chars().count() <= MAX_GPU_NAME_CHARS);
    assert!(long_cleaned.ends_with('…'));
}

#[test]
fn nvidia_active_with_intel_igpu_hybrid_populates_all_metrics_and_units() {
    let mut config = PulseConfig::default();
    let snap = SystemSnapshot {
        nvidia_gpus: vec![make_active_nvidia()],
        drm_gpus: vec![make_intel_igpu(Some(12.0))],
        ..Default::default()
    };
    let history = make_history(&[Some(20.0), Some(35.0), Some(42.0)]);
    let caches = OverviewChartCaches::new();

    let ctx = OverviewContext::new(
        &config,
        &snap,
        &history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_gpu_card_model(&ctx);

    assert_eq!(model.mode, GpuCardMode::ActiveNvidia);
    assert_eq!(model.subtitle_left, "RTX 5070 Ti Laptop");
    assert_eq!(model.hero_value, "42%");
    assert_eq!(model.hero_secondary.as_deref(), Some("38W"));
    assert_eq!(
        model.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("58°C")
    );
    assert!(model.accent_border.is_none());
    assert_eq!(model.sparkline.len(), 3);

    let vram = model.memory_bar.as_ref().expect("VRAM bar should exist");
    assert_eq!(vram.label, "VRAM");
    assert_eq!(vram.usage_text, "4.2/12GiB");
    assert!((vram.ratio - 0.35).abs() < 0.01);

    let footer = model
        .footer_row
        .as_ref()
        .expect("companion Intel iGPU row should exist");
    assert_eq!(footer.left, "iGPU · i915");
    assert_eq!(footer.right, "12% 850M 44°C");
    assert!(footer.left.chars().count() + footer.right.chars().count() <= 28);

    assert!(model.a11y_description.contains("RTX 5070 Ti Laptop"));
    assert!(model.a11y_description.contains("42%"));
    assert!(model.a11y_description.contains("iGPU · i915"));

    // Verify Fahrenheit & SI unit preferences are honored cleanly.
    config.units.temp = TempUnit::Fahrenheit;
    config.units.size_standard = SizeStandard::Si;
    let ctx_f = OverviewContext::new(
        &config,
        &snap,
        &history,
        ThemeContext::cosmic_light(),
        &caches,
        false,
    );
    let model_f = build_gpu_card_model(&ctx_f);
    assert_eq!(
        model_f.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("136°F")
    );
    assert_eq!(
        model_f.memory_bar.as_ref().map(|m| m.usage_text.as_str()),
        Some("4.5/13GB")
    );
    assert!(
        model_f
            .footer_row
            .as_ref()
            .is_some_and(|f| f.right.contains("111°F"))
    );

    // Smoke-check widget tree construction does not panic.
    let _element = view(&ctx_f);
}

#[test]
fn nvidia_suspended_d3_with_intel_igpu_shows_sleeping_badge_and_promotes_igpu() {
    let config = PulseConfig::default();
    let snap = SystemSnapshot {
        nvidia_gpus: vec![make_sleeping_nvidia()],
        drm_gpus: vec![make_intel_igpu(Some(18.0))],
        ..Default::default()
    };
    let history = make_history(&[Some(10.0), Some(15.0), Some(18.0)]);
    let caches = OverviewChartCaches::new();

    let ctx = OverviewContext::new(
        &config,
        &snap,
        &history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_gpu_card_model(&ctx);

    assert_eq!(model.mode, GpuCardMode::SleepingNvidiaWithIgpu);
    assert_eq!(
        model.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("Sleeping (D3)")
    );
    assert_eq!(model.subtitle_left, "RTX 5070 Ti Laptop");
    assert_eq!(model.subtitle_right.as_deref(), Some("dGPU"));
    // Promoted iGPU hero metrics (never fake dGPU zeros).
    assert_eq!(model.hero_value, "18%");
    assert_eq!(model.hero_secondary.as_deref(), Some("850M · 44°C"));
    assert_eq!(model.sparkline.len(), 3);
    assert!(model.memory_bar.is_none());

    let footer = model
        .footer_row
        .as_ref()
        .expect("promoted iGPU footer should exist");
    assert_eq!(footer.left, "Intel i915");
    assert_eq!(footer.right, "card1");
    assert!(model.a11y_description.contains("sleeping in D3"));

    // When Intel fdinfo is off (`gpu_busy_percent: None`), promote live clock without
    // leaking stale NVIDIA history samples as fake iGPU load.
    let snap_no_fdinfo = SystemSnapshot {
        nvidia_gpus: vec![make_sleeping_nvidia()],
        drm_gpus: vec![make_intel_igpu(None)],
        ..Default::default()
    };
    let stale_nv_history = make_history(&[Some(85.0), Some(90.0)]);
    let ctx_no_fdinfo = OverviewContext::new(
        &config,
        &snap_no_fdinfo,
        &stale_nv_history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_no_fdinfo = build_gpu_card_model(&ctx_no_fdinfo);
    assert_eq!(model_no_fdinfo.mode, GpuCardMode::SleepingNvidiaWithIgpu);
    assert_eq!(
        model_no_fdinfo
            .header_badge
            .as_ref()
            .map(|b| b.label.as_str()),
        Some("Sleeping (D3)")
    );
    assert_eq!(model_no_fdinfo.hero_value, "850 MHz");
    assert_eq!(model_no_fdinfo.hero_secondary.as_deref(), Some("44°C"));
    assert!(model_no_fdinfo.sparkline.is_empty());

    let _element = view(&ctx);
    let _element_no_fdinfo = view(&ctx_no_fdinfo);
}

#[test]
fn nvidia_suspended_d3_only_and_transitioning_avoid_fake_zeros() {
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();

    // Dormant NVIDIA with no iGPU at all.
    let mut sleeping_with_stale = make_sleeping_nvidia();
    // Even if a synthetic snapshot contained stale fields, SuspendedD3 must ignore them.
    sleeping_with_stale.gpu_util_percent = Some(0);
    sleeping_with_stale.temperature_celsius = Some(0.0);
    let snap_sleep = SystemSnapshot {
        nvidia_gpus: vec![sleeping_with_stale],
        ..Default::default()
    };
    let stale_history = make_history(&[Some(70.0)]);
    let ctx_sleep = OverviewContext::new(
        &config,
        &snap_sleep,
        &stale_history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_sleep = build_gpu_card_model(&ctx_sleep);

    assert_eq!(model_sleep.mode, GpuCardMode::SleepingNvidiaOnly);
    assert_eq!(
        model_sleep.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("Sleeping (D3)")
    );
    assert_eq!(model_sleep.hero_value, "Standby");
    assert_eq!(model_sleep.hero_secondary.as_deref(), Some("12GiB"));
    assert!(!model_sleep.hero_value.contains('0'));
    assert!(model_sleep.memory_bar.is_none());
    assert!(model_sleep.sparkline.is_empty());
    assert_eq!(
        model_sleep.footer_row.as_ref().map(|f| f.right.as_str()),
        Some("D3cold")
    );

    // Transitioning NVIDIA ("Waking…") with and without iGPU.
    let mut waking_nv = make_sleeping_nvidia();
    waking_nv.power_state = GpuPowerState::Transitioning;
    let snap_waking = SystemSnapshot {
        nvidia_gpus: vec![waking_nv.clone()],
        ..Default::default()
    };
    let ctx_waking = OverviewContext::new(
        &config,
        &snap_waking,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_waking = build_gpu_card_model(&ctx_waking);
    assert_eq!(model_waking.mode, GpuCardMode::TransitioningNvidiaOnly);
    assert_eq!(
        model_waking.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("Waking…")
    );
    assert_eq!(model_waking.hero_value, "Waking…");

    let snap_waking_hybrid = SystemSnapshot {
        nvidia_gpus: vec![waking_nv],
        drm_gpus: vec![make_intel_igpu(Some(9.0))],
        ..Default::default()
    };
    let ctx_waking_hybrid = OverviewContext::new(
        &config,
        &snap_waking_hybrid,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_waking_hybrid = build_gpu_card_model(&ctx_waking_hybrid);
    assert_eq!(
        model_waking_hybrid.mode,
        GpuCardMode::TransitioningNvidiaWithIgpu
    );
    assert_eq!(
        model_waking_hybrid
            .header_badge
            .as_ref()
            .map(|b| b.label.as_str()),
        Some("Waking…")
    );
    assert_eq!(model_waking_hybrid.hero_value, "9%");

    let _el1 = view(&ctx_sleep);
    let _el2 = view(&ctx_waking);
    let _el3 = view(&ctx_waking_hybrid);
}

#[test]
fn amd_and_intel_single_gpu_modes_handle_vram_gtt_and_clock_fallback() {
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let history = make_history(&[Some(40.0), Some(64.0)]);

    // 1. Sole AMD GPU with dedicated VRAM.
    let snap_amd = SystemSnapshot {
        drm_gpus: vec![make_amd_gpu(true)],
        ..Default::default()
    };
    let ctx_amd = OverviewContext::new(
        &config,
        &snap_amd,
        &history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_amd = build_gpu_card_model(&ctx_amd);
    assert_eq!(model_amd.mode, GpuCardMode::ActiveDrm);
    assert_eq!(model_amd.subtitle_left, "AMD GPU · amdgpu");
    assert_eq!(model_amd.subtitle_right.as_deref(), Some("card0"));
    assert_eq!(
        model_amd.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("68°C")
    );
    assert_eq!(model_amd.hero_value, "64%");
    assert_eq!(model_amd.hero_secondary.as_deref(), Some("145W · 2.2G"));
    assert_eq!(model_amd.sparkline.len(), 2);

    let amd_vram = model_amd
        .memory_bar
        .as_ref()
        .expect("AMD dedicated VRAM bar should render");
    assert_eq!(amd_vram.label, "VRAM");
    assert_eq!(amd_vram.usage_text, "5.0/8GiB");
    assert!((amd_vram.ratio - 0.625).abs() < 0.001);

    // 2. Sole AMD APU reporting only GTT (no dedicated VRAM).
    let snap_apu = SystemSnapshot {
        drm_gpus: vec![make_amd_gpu(false)],
        ..Default::default()
    };
    let ctx_apu = OverviewContext::new(
        &config,
        &snap_apu,
        &history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_apu = build_gpu_card_model(&ctx_apu);
    let apu_gtt = model_apu
        .memory_bar
        .as_ref()
        .expect("AMD APU GTT bar should render when VRAM is absent");
    assert_eq!(apu_gtt.label, "GTT");
    assert_eq!(apu_gtt.usage_text, "2.0/16GiB");
    assert!((apu_gtt.ratio - 0.125).abs() < 0.001);

    // 3. Sole Intel i915 iGPU without VRAM/GTT (shows multi-GT clock footer, no fake bar).
    let snap_intel = SystemSnapshot {
        drm_gpus: vec![make_intel_igpu(Some(22.0))],
        ..Default::default()
    };
    let ctx_intel = OverviewContext::new(
        &config,
        &snap_intel,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_intel = build_gpu_card_model(&ctx_intel);
    assert_eq!(model_intel.mode, GpuCardMode::ActiveDrm);
    assert_eq!(model_intel.subtitle_left, "Intel GPU · i915");
    assert_eq!(model_intel.hero_value, "22%");
    assert_eq!(model_intel.hero_secondary.as_deref(), Some("850 MHz"));
    assert!(model_intel.memory_bar.is_none());
    // Single-point live fallback sparkline when history_60s is still empty.
    assert_eq!(model_intel.sparkline.len(), 1);
    assert_eq!(
        model_intel.footer_row.as_ref().map(|f| f.right.as_str()),
        Some("GT0 850M · GT1 600M")
    );

    let _el1 = view(&ctx_amd);
    let _el2 = view(&ctx_apu);
    let _el3 = view(&ctx_intel);
}

#[test]
fn sole_drm_suspended_d3_and_transitioning_render_status_badges() {
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();

    let mut sleeping_amd = make_amd_gpu(true);
    sleeping_amd.power_state = GpuPowerState::SuspendedD3;
    let snap_drm_d3 = SystemSnapshot {
        drm_gpus: vec![sleeping_amd],
        ..Default::default()
    };
    let ctx_drm_d3 = OverviewContext::new(
        &config,
        &snap_drm_d3,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_drm_d3 = build_gpu_card_model(&ctx_drm_d3);
    assert_eq!(model_drm_d3.mode, GpuCardMode::SleepingDrm);
    assert_eq!(
        model_drm_d3.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("Sleeping (D3)")
    );
    assert!(model_drm_d3.memory_bar.is_none());
    let _el1 = view(&ctx_drm_d3);

    let mut waking_amd = make_amd_gpu(true);
    waking_amd.power_state = GpuPowerState::Transitioning;
    let snap_drm_wake = SystemSnapshot {
        drm_gpus: vec![waking_amd],
        ..Default::default()
    };
    let ctx_drm_wake = OverviewContext::new(
        &config,
        &snap_drm_wake,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_drm_wake = build_gpu_card_model(&ctx_drm_wake);
    assert_eq!(model_drm_wake.mode, GpuCardMode::TransitioningDrm);
    assert_eq!(
        model_drm_wake
            .header_badge
            .as_ref()
            .map(|b| b.label.as_str()),
        Some("Waking…")
    );
    let _el2 = view(&ctx_drm_wake);
}

#[test]
fn zero_gpu_fallback_renders_clean_empty_state() {
    let config = PulseConfig::default();
    let snap = SystemSnapshot::default();
    let caches = OverviewChartCaches::new();

    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_gpu_card_model(&ctx);

    assert_eq!(model.mode, GpuCardMode::NoGpu);
    assert_eq!(
        model.header_badge.as_ref().map(|b| b.label.as_str()),
        Some("None")
    );
    assert_eq!(model.hero_value, "None detected");
    assert!(model.memory_bar.is_none());
    assert!(model.sparkline.is_empty());
    assert!(model.accent_border.is_none());
    assert!(model.a11y_description.contains("No supported GPUs"));

    let _element = view(&ctx);
}

#[test]
fn threshold_coloring_reacts_to_warn_and_critical_temp_and_util_and_sanitizes_nan() {
    let mut config = PulseConfig::default();
    config.units.temp = TempUnit::Fahrenheit; // Thresholds must still evaluate in Celsius!
    let caches = OverviewChartCaches::new();

    // Warning temperature (78°C >= 75°C warn, < 88°C crit), normal util (40%).
    let mut nv_warn = make_active_nvidia();
    nv_warn.gpu_util_percent = Some(40);
    nv_warn.temperature_celsius = Some(78.0);
    let snap_warn = SystemSnapshot {
        nvidia_gpus: vec![nv_warn],
        ..Default::default()
    };
    let ctx_warn = OverviewContext::new(
        &config,
        &snap_warn,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let base_colors = ctx_warn.module_colors(ModuleId::Gpu, None);
    let model_warn = build_gpu_card_model(&ctx_warn);

    assert_eq!(model_warn.accent_border, Some(base_colors.warn));
    assert_eq!(model_warn.icon_color, base_colors.warn);
    assert_eq!(model_warn.sparkline_config.stroke, base_colors.warn);
    assert_eq!(
        model_warn.header_badge.as_ref().map(|b| b.color),
        Some(base_colors.warn)
    );
    // Util itself is normal, so hero text remains primary_text.
    assert_eq!(model_warn.hero_color, base_colors.primary_text);

    // Critical util (97% >= 95% crit) + >92% VRAM pressure.
    let mut nv_crit = make_active_nvidia();
    nv_crit.gpu_util_percent = Some(97);
    nv_crit.temperature_celsius = Some(62.0);
    nv_crit.vram_used_bytes = Some(15 * GIB); // intentionally > 12 GiB total to test clamp
    let snap_crit = SystemSnapshot {
        nvidia_gpus: vec![nv_crit],
        ..Default::default()
    };
    let ctx_crit = OverviewContext::new(
        &config,
        &snap_crit,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_crit = build_gpu_card_model(&ctx_crit);

    assert_eq!(model_crit.accent_border, Some(base_colors.critical));
    assert_eq!(model_crit.hero_color, base_colors.critical);
    // Temp itself is normal (62°C < 75°C warn), so temp badge matches module icon tint like `cpu_card`.
    assert_eq!(
        model_crit.header_badge.as_ref().map(|b| b.color),
        Some(base_colors.icon)
    );
    let vram_crit = model_crit.memory_bar.as_ref().expect("VRAM bar present");
    assert!((vram_crit.ratio - 1.0).abs() < f32::EPSILON);
    assert_eq!(vram_crit.fill_color, base_colors.critical);

    // Non-finite telemetry values and custom ColorSpec::Threshold must never panic.
    let mut nv_nan = make_active_nvidia();
    nv_nan.temperature_celsius = Some(f32::NAN);
    nv_nan.power_draw_watts = Some(f32::INFINITY);
    nv_nan.vram_total_bytes = Some(0);
    let snap_nan = SystemSnapshot {
        nvidia_gpus: vec![nv_nan],
        ..Default::default()
    };
    config.theme.global_override.graph_stroke = Some(ColorSpec::Threshold {
        normal: Rgba8::rgb(0x22, 0xCC, 0x88),
        warn: Rgba8::rgb(0xFF, 0xAA, 0x00),
        critical: Rgba8::rgb(0xFF, 0x33, 0x44),
        mode: ThresholdMode::Step,
    });
    let nan_history = make_history(&[Some(f32::NAN), Some(50.0)]);
    let ctx_nan = OverviewContext::new(
        &config,
        &snap_nan,
        &nan_history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_nan = build_gpu_card_model(&ctx_nan);
    assert!(model_nan.header_badge.is_none());
    assert!(model_nan.hero_secondary.is_none());
    assert!(model_nan.memory_bar.is_none());
    let _el = view(&ctx_nan);
}

#[test]
fn intel_igpu_clock_bar_and_virtual_vm_display_fallback() {
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();

    // 1. Intel iGPU without busy% / temp renders live GT Clock Scale Bar cleanly.
    let mut intel_snap = SystemSnapshot::default();
    intel_snap.drm_gpus.push(DrmGpuSnapshot {
        card_name: String::from("card0"),
        driver: String::from("i915"),
        vendor: GpuVendor::Intel,
        pci_bus_id: String::from("0000:00:02.0"),
        power_state: GpuPowerState::Active,
        act_freq_mhz: Some(1_200),
        cur_freq_mhz: Some(1_200),
        min_freq_mhz: Some(300),
        max_freq_mhz: Some(1_800),
        ..Default::default()
    });
    let ctx_intel = OverviewContext::new(
        &config,
        &intel_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_intel = build_gpu_card_model(&ctx_intel);
    assert_eq!(model_intel.mode, GpuCardMode::ActiveDrm);
    assert_eq!(model_intel.hero_value, "1.2 GHz");
    let clock_bar = model_intel
        .clock_bar
        .as_ref()
        .expect("Intel iGPU without busy% should populate live GT clock bar");
    assert!((clock_bar.ratio - 0.60).abs() < 1e-3);
    assert_eq!(clock_bar.usage_text, "300M–1.8G");
    let _el_intel = view(&ctx_intel);

    // 2. Virtual VM display (`virtio_gpu`) filters out hardware GPU mode to clean `NoGpu`.
    let mut vm_snap = SystemSnapshot::default();
    vm_snap.drm_gpus.push(DrmGpuSnapshot {
        card_name: String::from("card0"),
        driver: String::from("virtio_gpu"),
        vendor: GpuVendor::default(),
        pci_bus_id: String::from("0000:00:01.0"),
        power_state: GpuPowerState::Unknown,
        ..Default::default()
    });
    let ctx_vm = OverviewContext::new(
        &config,
        &vm_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model_vm = build_gpu_card_model(&ctx_vm);
    assert_eq!(model_vm.mode, GpuCardMode::NoGpu);
    assert_eq!(model_vm.hero_value, "Software Display");
    let _el_vm = view(&ctx_vm);
}

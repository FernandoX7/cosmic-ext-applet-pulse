// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use pulse_config::{AlertSeverity, ColorSpec, ModuleId, Rgba8};

use pulse_config::{PulseConfig, ThemeContext};
use pulse_telemetry::{
    BatterySnapshot, BatteryStatus, DrmGpuSnapshot, GpuPowerState, GpuVendor, GraphicsMode,
    NvidiaGpuSnapshot, PowerProfile, SystemSnapshot,
};

use super::*;
use crate::views::tabs::TabUiState;

fn make_ctx<'a>(
    config: &'a PulseConfig,
    snapshot: &'a SystemSnapshot,
    ui_state: &'a TabUiState,
    theme_ctx: ThemeContext,
) -> TabContext<'a> {
    TabContext::new(
        config,
        snapshot,
        &[],
        &[],
        theme_ctx,
        ui_state,
        false,
        false,
    )
}

#[test]
fn laptop_discharging_model_and_view_render_wattage_eta_health_and_thresholds() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();
    let mut snap = SystemSnapshot::default();
    snap.power.ac_online = Some(false);
    snap.power.active_profile = Some(PowerProfile::Balanced);
    snap.power.graphics_mode = Some(GraphicsMode::Hybrid);
    snap.power.dgpu_power_enabled = Some(true);
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        status: BatteryStatus::Discharging,
        present: true,
        capacity_percent: Some(78.0),
        power_watts: Some(18.2),
        energy_now_wh: Some(60.0),
        energy_full_wh: Some(76.4),
        energy_full_design_wh: Some(80.0),
        health_percent: Some(95.5),
        voltage_volts: Some(15.42),
        current_amps: Some(1.18),
        cycle_count: Some(42),
        time_to_empty_secs: Some(3 * 3600 + 42 * 60),
        time_to_full_secs: None,
        manufacturer: Some(String::from("Notebook")),
        model_name: Some(String::from("BAT")),
        technology: Some(String::from("Li-ion")),
        charge_start_threshold: Some(80),
        charge_end_threshold: Some(90),
    });
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        name: String::from("NVIDIA GeForce RTX 5090 Laptop GPU"),
        pci_bus_id: String::from("0000:02:00.0"),
        power_state: GpuPowerState::SuspendedD3,
        ..Default::default()
    });

    let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model = build_power_tab_model(&ctx);

    assert_eq!(model.ac_state, AcMainsState::OnBattery);
    assert_eq!(model.ac_badge.label, "On Battery");
    assert!(model.desktop_empty.is_none());
    assert_eq!(model.batteries.len(), 1);

    let bat = &model.batteries[0];
    assert!(bat.is_primary);
    assert_eq!(bat.title, "Battery · BAT0");
    assert_eq!(bat.icon, PulseIcon::Battery);
    assert_eq!(bat.status_badge.label, "Discharging");
    assert_eq!(bat.charge_text, "78%");
    assert!((bat.charge_ratio - 0.78).abs() < 1e-4);
    assert_eq!(bat.charge_severity, AlertSeverity::Normal);
    assert!(bat.accent_border.is_none());
    assert!(bat.low_alert_note.is_none());
    assert_eq!(bat.wattage_text, "-18.2 W");
    assert_eq!(bat.eta_text.as_deref(), Some("3h 42m remaining"));
    assert_eq!(bat.electrical_text.as_deref(), Some("15.42 V · 1.18 A"));
    assert_eq!(
        bat.energy_stored_full_text.as_deref(),
        Some("60.0 / 76.4 Wh")
    );
    assert_eq!(bat.energy_design_text.as_deref(), Some("80.0 Wh"));
    assert_eq!(bat.health_text, "95.5%");
    assert!((bat.health_ratio.expect("health ratio") - 0.955).abs() < 1e-4);
    assert_eq!(bat.cycle_count_text, "42 cycles");
    assert_eq!(bat.thresholds_text.as_deref(), Some("Start 80% · Stop 90%"));
    assert_eq!(
        bat.hardware_subtitle.as_deref(),
        Some("Notebook · BAT · Li-ion")
    );

    // Firmware thresholds fall back cleanly to primary battery thresholds.
    assert_eq!(model.system_power.profile_badge.label, "Balanced");
    assert_eq!(
        model
            .system_power
            .graphics_mode_badge
            .as_ref()
            .map(|b| b.label.as_str()),
        Some("Hybrid")
    );
    assert_eq!(
        model.system_power.dgpu_status,
        DgpuPowerStatus::SuspendedD3Cold
    );
    assert_eq!(model.system_power.dgpu_badge.label, "Suspended (D3cold)");
    assert_eq!(model.system_power.thresholds_text, "Start 80% · Stop 90%");
    assert!(model.system_power.thresholds_available);

    // Smoke-render the full COSMIC element tree cleanly.
    drop(view(&ctx));
}

#[test]
fn laptop_charging_with_time_to_full_and_low_battery_critical_and_warn_alerts() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();
    let mut snap = SystemSnapshot::default();
    snap.power.ac_online = Some(true);
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        status: BatteryStatus::Charging,
        present: true,
        capacity_percent: Some(8.0),
        power_watts: Some(42.5),
        health_percent: Some(55.0),
        cycle_count: Some(0),
        time_to_full_secs: Some(48 * 60),
        ..Default::default()
    });

    let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model = build_power_tab_model(&ctx);
    let bat = &model.batteries[0];

    assert_eq!(model.ac_state, AcMainsState::Online);
    assert_eq!(model.ac_badge.label, "AC Online");
    assert_eq!(bat.icon, PulseIcon::BatteryCharging);
    assert_eq!(bat.status_badge.label, "Charging");
    assert_eq!(bat.charge_text, "8%");
    assert_eq!(bat.charge_severity, AlertSeverity::Critical);
    assert!(bat.accent_border.is_some());
    assert_eq!(
        bat.low_alert_note.as_deref(),
        Some("Critical battery level (≤ 10%) · Charging")
    );
    assert_eq!(bat.wattage_text, "+42.5 W");
    assert_eq!(bat.eta_text.as_deref(), Some("48m until full"));
    assert_eq!(bat.cycle_count_text, "Not reported (0)");
    assert_eq!(bat.health_text, "55.0%");

    let resolved = ctx.module_colors(ModuleId::Battery, None);
    assert_eq!(bat.health_color, resolved.critical);
    assert_eq!(bat.charge_bar_fill, resolved.critical);
    drop(view(&ctx));

    // Verify Warn threshold (default warn = 20%, critical = 10%) at 15% discharging.
    snap.power.ac_online = Some(false);
    snap.power.batteries[0].status = BatteryStatus::Discharging;
    snap.power.batteries[0].capacity_percent = Some(15.0);
    snap.power.batteries[0].health_percent = Some(72.0);
    let ctx_warn = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_light());
    let model_warn = build_power_tab_model(&ctx_warn);
    let bat_warn = &model_warn.batteries[0];

    assert_eq!(bat_warn.charge_severity, AlertSeverity::Warn);
    assert!(bat_warn.accent_border.is_some());
    assert_eq!(
        bat_warn.low_alert_note.as_deref(),
        Some("Low battery warning (≤ 20%)")
    );
    let resolved_light = ctx_warn.module_colors(ModuleId::Battery, None);
    assert_eq!(bat_warn.health_color, resolved_light.warn);
    drop(view(&ctx_warn));
}

#[test]
fn system76_power_profiles_and_all_graphics_modes() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();

    let profile_cases = [
        (Some(PowerProfile::Performance), true, "Performance"),
        (Some(PowerProfile::Balanced), true, "Balanced"),
        (Some(PowerProfile::Battery), true, "Battery"),
        (Some(PowerProfile::Battery), false, "Power Saver"),
        (
            Some(PowerProfile::Other(String::from("CustomEco"))),
            false,
            "CustomEco",
        ),
        (
            Some(PowerProfile::Other(String::from("   "))),
            false,
            "Unavailable",
        ),
        (None, false, "Unavailable"),
    ];
    for (profile, with_battery, expected) in profile_cases {
        let mut snap = SystemSnapshot::default();
        snap.power.active_profile = profile;
        if with_battery {
            snap.power.batteries.push(BatterySnapshot {
                name: String::from("BAT0"),
                present: true,
                ..Default::default()
            });
        }
        let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
        let model = build_power_tab_model(&ctx);
        assert_eq!(model.system_power.profile_badge.label, expected);
        drop(view(&ctx));
    }

    let gfx_cases = [
        (Some(GraphicsMode::Integrated), Some("Integrated")),
        (Some(GraphicsMode::Hybrid), Some("Hybrid")),
        (Some(GraphicsMode::Nvidia), Some("NVIDIA")),
        (Some(GraphicsMode::Compute), Some("Compute")),
        (
            Some(GraphicsMode::Other(String::from("CustomMux"))),
            Some("CustomMux"),
        ),
        (Some(GraphicsMode::Other(String::from("  "))), None),
        (None, None),
    ];
    for (mode, expected) in gfx_cases {
        let mut snap = SystemSnapshot::default();
        snap.power.graphics_mode = mode;
        let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
        let model = build_power_tab_model(&ctx);
        assert_eq!(
            model
                .system_power
                .graphics_mode_badge
                .as_ref()
                .map(|b| b.label.as_str()),
            expected
        );
        drop(view(&ctx));
    }
}

#[test]
fn dgpu_power_states_cover_active_d3cold_transitioning_powered_off_and_none() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();

    // Hybrid NVIDIA in D3cold sleep + explicit firmware charge thresholds.
    let mut snap = SystemSnapshot::default();
    snap.power.graphics_mode = Some(GraphicsMode::Hybrid);
    snap.power.dgpu_power_enabled = Some(true);
    snap.power.charge_thresholds = Some((90, 98));
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        name: String::from("RTX 5090 Laptop"),
        pci_bus_id: String::from("0000:02:00.0"),
        power_state: GpuPowerState::SuspendedD3,
        ..Default::default()
    });
    let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model = build_power_tab_model(&ctx);
    assert_eq!(
        model.system_power.dgpu_status,
        DgpuPowerStatus::SuspendedD3Cold
    );
    assert_eq!(model.system_power.dgpu_badge.label, "Suspended (D3cold)");
    assert_eq!(model.system_power.thresholds_text, "Start 90% · Stop 98%");
    assert!(model.system_power.thresholds_available);
    drop(view(&ctx));

    // Active & Transitioning NVIDIA dGPU states.
    snap.nvidia_gpus[0].power_state = GpuPowerState::Active;
    let ctx_act = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model_act = build_power_tab_model(&ctx_act);
    assert_eq!(model_act.system_power.dgpu_status, DgpuPowerStatus::Active);
    assert_eq!(model_act.system_power.dgpu_badge.label, "Active");

    snap.nvidia_gpus[0].power_state = GpuPowerState::Transitioning;
    let ctx_tr = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model_tr = build_power_tab_model(&ctx_tr);
    assert_eq!(
        model_tr.system_power.dgpu_status,
        DgpuPowerStatus::Transitioning
    );
    assert_eq!(model_tr.system_power.dgpu_badge.label, "Transitioning");

    // Integrated mode with dGPU Powered Off.
    snap.power.graphics_mode = Some(GraphicsMode::Integrated);
    snap.power.dgpu_power_enabled = Some(false);
    snap.nvidia_gpus.clear();
    let ctx_off = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model_off = build_power_tab_model(&ctx_off);
    assert_eq!(
        model_off.system_power.dgpu_status,
        DgpuPowerStatus::PoweredOff
    );
    assert_eq!(model_off.system_power.dgpu_badge.label, "Powered Off");
    drop(view(&ctx_off));

    // Discrete AMD DRM GPU suspended in D3cold alongside Intel iGPU.
    let mut amd_snap = SystemSnapshot::default();
    amd_snap.drm_gpus.push(DrmGpuSnapshot {
        card_name: String::from("card0"),
        pci_bus_id: String::from("0000:00:02.0"),
        vendor: GpuVendor::Intel,
        driver: String::from("xe"),
        power_state: GpuPowerState::Active,
        ..Default::default()
    });
    amd_snap.drm_gpus.push(DrmGpuSnapshot {
        card_name: String::from("card1"),
        pci_bus_id: String::from("0000:03:00.0"),
        vendor: GpuVendor::Amd,
        driver: String::from("amdgpu"),
        power_state: GpuPowerState::SuspendedD3,
        vram_total_bytes: Some(16 * 1024 * 1024 * 1024),
        ..Default::default()
    });
    let ctx_amd = make_ctx(&config, &amd_snap, &ui, ThemeContext::cosmic_dark());
    let model_amd = build_power_tab_model(&ctx_amd);
    assert_eq!(
        model_amd.system_power.dgpu_status,
        DgpuPowerStatus::SuspendedD3Cold
    );
    assert_eq!(
        model_amd.system_power.dgpu_detail.as_deref(),
        Some("AMD (amdgpu) · 0000:03:00.0")
    );

    // Intel iGPU-only host -> None detected.
    amd_snap.drm_gpus.pop();
    let ctx_igpu = make_ctx(&config, &amd_snap, &ui, ThemeContext::cosmic_dark());
    let model_igpu = build_power_tab_model(&ctx_igpu);
    assert_eq!(
        model_igpu.system_power.dgpu_status,
        DgpuPowerStatus::NoneDetected
    );
    assert_eq!(model_igpu.system_power.dgpu_badge.label, "None detected");

    // `dgpu_power_enabled == Some(true)` with no enumerated GPU still reports Active.
    amd_snap.power.dgpu_power_enabled = Some(true);
    let ctx_en = make_ctx(&config, &amd_snap, &ui, ThemeContext::cosmic_dark());
    assert_eq!(
        build_power_tab_model(&ctx_en).system_power.dgpu_status,
        DgpuPowerStatus::Active
    );
}

#[test]
fn desktop_without_battery_renders_empty_state_and_system_power_section() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();
    let mut snap = SystemSnapshot::default();
    snap.power.ac_online = Some(true);
    snap.power.active_profile = Some(PowerProfile::Performance);
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        name: String::from("NVIDIA GeForce RTX 5090"),
        pci_bus_id: String::from("0000:01:00.0"),
        power_state: GpuPowerState::Unknown,
        gpu_util_percent: Some(24),
        ..Default::default()
    });

    let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model = build_power_tab_model(&ctx);

    assert_eq!(model.ac_state, AcMainsState::Online);
    assert_eq!(model.ac_badge.label, "AC Online");
    assert_eq!(model.batteries.len(), 0);

    let empty = model.desktop_empty.as_ref().expect("desktop empty state");
    assert_eq!(empty.title, "Desktop Power · No Battery Detected");
    assert!(empty.subtitle.contains("AC Online"));

    // System Power & Graphics section still renders cleanly on desktop hosts.
    assert_eq!(model.system_power.profile_badge.label, "Performance");
    assert_eq!(model.system_power.dgpu_status, DgpuPowerStatus::Active);
    assert_eq!(model.system_power.dgpu_badge.label, "Active");
    assert_eq!(model.system_power.thresholds_text, "Default / Unsupported");
    assert!(!model.system_power.thresholds_available);
    drop(view(&ctx));

    // Absent removable battery (`present == false`) with `ac_online == None` also hits empty state.
    let mut absent_snap = SystemSnapshot::default();
    absent_snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        present: false,
        ..Default::default()
    });
    let ctx_absent = make_ctx(&config, &absent_snap, &ui, ThemeContext::cosmic_light());
    let model_absent = build_power_tab_model(&ctx_absent);
    assert_eq!(model_absent.ac_state, AcMainsState::Unknown);
    assert_eq!(model_absent.ac_badge.label, "AC Unknown");
    assert_eq!(model_absent.batteries.len(), 0);
    assert!(
        model_absent
            .desktop_empty
            .as_ref()
            .expect("empty state for absent battery")
            .subtitle
            .contains("AC Unknown")
    );
    drop(view(&ctx_absent));
}

#[test]
fn dual_battery_and_edge_values_handle_secondary_cache_isolation_and_non_finite_safely() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();
    let mut snap = SystemSnapshot::default();
    snap.power.ac_online = Some(true);
    // Bay 0 is absent and must be filtered out before assigning primary cache slot.
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT_ABSENT"),
        present: false,
        ..Default::default()
    });
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        status: BatteryStatus::Full,
        present: true,
        capacity_percent: Some(100.0),
        power_watts: Some(0.0),
        health_percent: Some(101.4),
        cycle_count: Some(1),
        ..Default::default()
    });
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT1"),
        status: BatteryStatus::NotCharging,
        present: true,
        capacity_percent: Some(f32::NAN),
        power_watts: Some(f32::INFINITY),
        voltage_volts: Some(11.4),
        health_percent: None,
        cycle_count: None,
        charge_end_threshold: Some(85),
        ..Default::default()
    });

    let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model = build_power_tab_model(&ctx);

    assert_eq!(model.batteries.len(), 2);
    assert!(model.batteries[0].is_primary);
    assert!(!model.batteries[1].is_primary);

    let b0 = &model.batteries[0];
    assert_eq!(b0.title, "Battery · BAT0");
    assert_eq!(b0.status_badge.label, "Full");
    assert_eq!(b0.wattage_text, "0.0 W");
    assert_eq!(b0.eta_text.as_deref(), Some("Fully charged"));
    assert_eq!(b0.health_text, "101.4%");
    assert!((b0.health_ratio.expect("ratio") - 1.0).abs() < 1e-6);
    assert_eq!(b0.cycle_count_text, "1 cycle");

    let b1 = &model.batteries[1];
    assert_eq!(b1.title, "Battery · BAT1");
    assert_eq!(b1.status_badge.label, "Not Charging");
    assert_eq!(b1.charge_text, "--%");
    assert!((b1.charge_ratio - 0.0).abs() < 1e-6);
    assert_eq!(b1.wattage_text, "-- W");
    assert_eq!(b1.eta_text.as_deref(), Some("Not charging (on AC)"));
    assert_eq!(b1.electrical_text.as_deref(), Some("11.40 V"));
    assert_eq!(b1.health_text, "Unavailable");
    assert!(b1.health_ratio.is_none());
    assert_eq!(b1.cycle_count_text, "Not reported");
    assert_eq!(b1.thresholds_text.as_deref(), Some("Stop 85%"));

    // Exercises both primary `thin_progress_bar` and secondary `container_progress_bar`.
    drop(view(&ctx));
}

#[test]
fn eta_duration_and_cycle_count_format_edge_cases_cleanly() {
    assert_eq!(format_eta_hm(0), "<1m");
    assert_eq!(format_eta_hm(45), "<1m");
    assert_eq!(format_eta_hm(60), "1m");
    assert_eq!(format_eta_hm(48 * 60), "48m");
    assert_eq!(format_eta_hm(3600), "1h 00m");
    assert_eq!(format_eta_hm(3 * 3600 + 42 * 60), "3h 42m");
    assert_eq!(format_eta_hm(150 * 3600), "99h+");

    assert_eq!(format_cycle_count(None), "Not reported");
    assert_eq!(format_cycle_count(Some(0)), "Not reported (0)");
    assert_eq!(format_cycle_count(Some(1)), "1 cycle");
    assert_eq!(format_cycle_count(Some(312)), "312 cycles");
}

#[test]
fn custom_threshold_override_and_voltage_zero_filtering_work_cleanly() {
    use pulse_config::{ModuleColorOverride, ThresholdMode};

    let mut config = PulseConfig::default();
    config.theme.contrast_guard_enabled = false;
    let custom_normal = Rgba8::rgb(0x22, 0xCC, 0x66);
    let custom_warn = Rgba8::rgb(0xEE, 0xAA, 0x22);
    let custom_crit = Rgba8::rgb(0xEE, 0x33, 0x44);
    let thresh_spec = ColorSpec::Threshold {
        normal: custom_normal,
        warn: custom_warn,
        critical: custom_crit,
        mode: ThresholdMode::Step,
    };
    config.theme.module_overrides.insert(
        ModuleId::Battery,
        ModuleColorOverride {
            icon: Some(thresh_spec),
            graph_stroke: Some(thresh_spec),
            primary_text: Some(thresh_spec),
            ..Default::default()
        },
    );

    let ui = TabUiState::new();
    let mut snap = SystemSnapshot::default();
    snap.power.ac_online = Some(false);
    snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        status: BatteryStatus::Discharging,
        present: true,
        capacity_percent: Some(9.0),
        voltage_volts: Some(0.0),
        current_amps: Some(1.25),
        ..Default::default()
    });

    let ctx_crit = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model_crit = build_power_tab_model(&ctx_crit);
    assert_eq!(model_crit.batteries[0].icon_color, custom_crit);
    assert_eq!(model_crit.batteries[0].charge_bar_fill, custom_crit);
    assert_eq!(model_crit.batteries[0].charge_color, custom_crit);
    // Bogus `0.0 V` sensor reading is omitted while valid current still renders.
    assert_eq!(
        model_crit.batteries[0].electrical_text.as_deref(),
        Some("1.25 A")
    );
    drop(view(&ctx_crit));

    snap.power.batteries[0].capacity_percent = Some(85.0);
    let ctx_ok = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model_ok = build_power_tab_model(&ctx_ok);
    assert_eq!(model_ok.batteries[0].icon_color, custom_normal);
    assert_eq!(model_ok.batteries[0].charge_bar_fill, custom_normal);
    assert_eq!(model_ok.batteries[0].charge_color, custom_normal);
    drop(view(&ctx_ok));
}

#[test]
fn desktop_power_tab_surfaces_cpu_governor_epp_and_gpu_watts_without_battery_clutter() {
    let config = PulseConfig::default();
    let ui = TabUiState::new();
    let mut snap = SystemSnapshot::default();
    snap.power.active_profile = Some(PowerProfile::Battery);
    snap.cpu.governor = Some(String::from("powersave"));
    snap.cpu.energy_performance_preference = Some(String::from("balance_performance"));
    snap.nvidia_gpus.push(NvidiaGpuSnapshot {
        name: String::from("NVIDIA GeForce RTX 4080"),
        power_state: GpuPowerState::Active,
        power_draw_watts: Some(42.5),
        ..Default::default()
    });

    let ctx = make_ctx(&config, &snap, &ui, ThemeContext::cosmic_dark());
    let model = build_power_tab_model(&ctx);
    assert_eq!(model.batteries.len(), 0);
    assert_eq!(model.system_power.profile_badge.label, "Power Saver");
    assert_eq!(
        model.system_power.cpu_governor.as_deref(),
        Some("powersave")
    );
    assert_eq!(
        model.system_power.cpu_epp.as_deref(),
        Some("balance_performance")
    );
    assert_eq!(
        model.system_power.gpu_power_draw_text.as_deref(),
        Some("42.5W")
    );
    assert!(model.system_power.graphics_mode_badge.is_none());
    drop(view(&ctx));
}

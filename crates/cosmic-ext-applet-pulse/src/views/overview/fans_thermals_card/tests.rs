// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use std::collections::BTreeSet;

use pulse_config::{AlertThreshold, PulseConfig, TempUnit, ThemeContext};
use pulse_telemetry::{
    FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot, SensorId, SensorKind,
    SystemSnapshot,
};

use super::*;
use crate::widgets::charts::OverviewChartCaches;
use pulse_config::{ColorSpec, ModuleColorOverride};

fn make_fan(
    chip: &str,
    device_id: &str,
    channel: u32,
    label: &str,
    rpm: u32,
    max_rpm: Option<u32>,
    pwm_percent: Option<f32>,
) -> FanReading {
    FanReading {
        id: SensorId {
            chip_name: chip.to_owned(),
            device_id: device_id.to_owned(),
            kind: SensorKind::Fan,
            channel,
        },
        chip_name: chip.to_owned(),
        device_id: device_id.to_owned(),
        label: label.to_owned(),
        rpm,
        min_rpm: Some(0),
        max_rpm,
        target_rpm: None,
        pwm_percent,
        fault: false,
    }
}

type TempSpec<'a> = (u32, &'a str, f32, Option<f32>, Option<f32>);

fn make_temp_chip(
    chip: &str,
    device_id: &str,
    bus_class: HwmonBusClass,
    sensors: Vec<TempSpec<'_>>,
) -> HwmonChip {
    let built = sensors
        .into_iter()
        .map(|(ch, label, value, max, crit)| HwmonSensor {
            id: SensorId {
                chip_name: chip.to_owned(),
                device_id: device_id.to_owned(),
                kind: SensorKind::Temperature,
                channel: ch,
            },
            label: label.to_owned(),
            value,
            min: None,
            max,
            crit,
            fault: false,
        })
        .collect();
    HwmonChip {
        hwmon_dir: String::from("hwmon0"),
        chip_name: chip.to_owned(),
        device_id: device_id.to_owned(),
        device_path: None,
        bus_class,
        sensors: built,
    }
}

fn run_model(config: &PulseConfig, hwmon: HwmonSnapshot) -> FansThermalsCardModel {
    let snap = SystemSnapshot {
        hwmon,
        ..SystemSnapshot::default()
    };
    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    // Also exercise `view(&ctx)` to guarantee the widget tree constructs cleanly.
    let _el = view(&ctx);
    build_card_model(&ctx)
}

#[test]
fn fan_layouts_zero_two_four_and_overflow_assign_unique_cache_slots() {
    let config = PulseConfig::default();

    // 0 fans -> passive fallback.
    let m0 = run_model(&config, HwmonSnapshot::default());
    assert_eq!(m0.fans, []);
    assert_eq!(m0.fan_overflow, None);
    assert_eq!(fan_grid_dimensions(0), (0, 0));
    assert!(m0.a11y_description.contains("Passive cooling"));

    // 2 fans -> single 1×2 row with disambiguated duplicate `"fan1"` labels.
    let hw2 = HwmonSnapshot {
        chips: Vec::new(),
        fans: vec![
            make_fan("acpi_fan", "INTC1063:00", 1, "fan1", 2_500, None, None),
            make_fan(
                "acpi_fan",
                "INTC1063:01",
                1,
                "fan1",
                3_000,
                Some(6_000),
                None,
            ),
        ],
    };
    let m2 = run_model(&config, hw2);
    assert_eq!(m2.fans.len(), 2);
    assert_eq!(fan_grid_dimensions(m2.fans.len()), (1, 2));
    assert_eq!(m2.fans[0].label, "Fan 1");
    assert_eq!(m2.fans[1].label, "Fan 2");
    assert_eq!(m2.fans[0].cache_slot, 0);
    assert_eq!(m2.fans[1].cache_slot, 1);
    assert!((m2.fans[0].ratio - 0.5).abs() < 1e-5); // 2500 / 5000 default
    assert!((m2.fans[1].ratio - 0.5).abs() < 1e-5); // 3000 / 6000 max_rpm

    // 4 fans -> 2×2 grid, verifying PWM preference over max_rpm and stuck-0 PWM guard.
    let hw4 = HwmonSnapshot {
        chips: Vec::new(),
        fans: vec![
            make_fan(
                "nct6798",
                "nct6798.0",
                1,
                "CPU Fan",
                1_800,
                Some(3_600),
                Some(75.0),
            ),
            make_fan(
                "nct6798",
                "nct6798.0",
                2,
                "Pump",
                2_400,
                Some(4_800),
                Some(0.0),
            ),
            make_fan("nct6798", "nct6798.0", 3, "Front", 1_200, Some(2_400), None),
            make_fan("nct6798", "nct6798.0", 4, "Rear", 0, Some(2_000), Some(0.0)),
        ],
    };
    let m4 = run_model(&config, hw4);
    assert_eq!(m4.fans.len(), 4);
    assert_eq!(fan_grid_dimensions(m4.fans.len()), (2, 2));
    assert!((m4.fans[0].ratio - 0.75).abs() < 1e-5); // pwm_percent honored
    assert!((m4.fans[1].ratio - 0.50).abs() < 1e-5); // spinning fan ignores stuck 0% PWM
    assert!((m4.fans[2].ratio - 0.50).abs() < 1e-5); // max_rpm fallback
    assert!((m4.fans[3].ratio - 0.0).abs() < 1e-5); // stopped fan at 0 RPM
    let slots4: BTreeSet<usize> = m4.fans.iter().map(|f| f.cache_slot).collect();
    assert_eq!(slots4.len(), 4);

    // 8 visible fans -> capped at MAX_OVERVIEW_FAN_GAUGES (6) + overflow summary, zero aliasing.
    let hw8 = HwmonSnapshot {
        chips: Vec::new(),
        fans: (1..=8)
            .map(|ch| {
                make_fan(
                    "nct6798",
                    "nct6798.0",
                    ch,
                    &format!("fan{ch}"),
                    ch * 400,
                    None,
                    None,
                )
            })
            .collect(),
    };
    let m8 = run_model(&config, hw8);
    assert_eq!(m8.fans.len(), MAX_OVERVIEW_FAN_GAUGES);
    let slots8: BTreeSet<usize> = m8.fans.iter().map(|f| f.cache_slot).collect();
    assert_eq!(slots8.len(), MAX_OVERVIEW_FAN_GAUGES);
    assert_eq!(
        m8.fan_overflow,
        Some(FanOverflowSummary {
            extra_count: 2,
            max_rpm: 3_200,
        })
    );
}

#[test]
fn sensor_aliases_and_hidden_sensors_apply_to_fans_and_thermals() {
    let mut config = PulseConfig::default();
    config.sensor_aliases.insert(
        String::from("acpi_fan/INTC1063:01/fan1"),
        String::from("GPU Blower"),
    );
    config.sensor_aliases.insert(
        String::from("spd5118/10-0052/temp1"),
        String::from("RAM Slot B"),
    );
    config
        .sensor_aliases
        .insert(String::from("nvme/nvme0/temp1"), String::from("Boot SSD"));
    config.sensor_aliases.insert(
        String::from("iwlwifi_1/0000:00:14.3/temp1"),
        String::from("Wi-Fi 7"),
    );

    // Hide fan 0 and DIMM 0 (10-0050).
    config
        .hidden_sensors
        .insert(String::from("acpi_fan/INTC1063:00/fan1"));
    config
        .hidden_sensors
        .insert(String::from("spd5118/10-0050/temp1"));

    let hwmon = HwmonSnapshot {
        chips: vec![
            make_temp_chip(
                "spd5118",
                "10-0050",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 55.0, Some(85.0), Some(95.0))],
            ),
            make_temp_chip(
                "spd5118",
                "10-0052",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 43.0, Some(85.0), Some(95.0))],
            ),
            make_temp_chip(
                "nvme",
                "nvme0",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 48.0, Some(82.0), Some(85.0))],
            ),
            make_temp_chip(
                "iwlwifi_1",
                "0000:00:14.3",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 41.0, None, None)],
            ),
        ],
        fans: vec![
            make_fan("acpi_fan", "INTC1063:00", 1, "fan1", 2_000, None, None),
            make_fan("acpi_fan", "INTC1063:01", 1, "fan1", 2_600, None, None),
        ],
    };

    let model = run_model(&config, hwmon);

    // Fan 0 hidden -> only Fan 1 remains, aliased to "GPU Blower", retaining raw cache_slot 1.
    assert_eq!(model.fans.len(), 1);
    assert_eq!(model.fans[0].label, "GPU Blower");
    assert_eq!(model.fans[0].rpm, 2_600);
    assert_eq!(model.fans[0].cache_slot, 1);

    // DIMM 0 (55°C) hidden -> DIMM 1 (43°C) is the sole DDR5 sensor, aliased to "RAM Slot B".
    assert_eq!(model.thermal_pills.len(), 3);
    assert_eq!(model.thermal_pills[0].group, ThermalGroup::Ddr5Dimm);
    assert_eq!(model.thermal_pills[0].label, "RAM Slot B");
    assert_eq!(model.thermal_pills[0].formatted_temp, "43°C");
    assert_eq!(model.thermal_pills[0].member_count, 1);

    assert_eq!(model.thermal_pills[1].group, ThermalGroup::Nvme);
    assert_eq!(model.thermal_pills[1].label, "Boot SSD");
    assert_eq!(model.thermal_pills[1].formatted_temp, "48°C");

    assert_eq!(model.thermal_pills[2].group, ThermalGroup::Wifi);
    assert_eq!(model.thermal_pills[2].label, "Wi-Fi 7");
    assert_eq!(model.thermal_pills[2].formatted_temp, "41°C");
}

#[test]
fn hidden_early_fan_with_more_than_six_raw_fans_avoids_cache_aliasing() {
    let mut config = PulseConfig::default();
    // Hide raw index 0 so raw index 6 becomes the 6th visible fan.
    config
        .hidden_sensors
        .insert(String::from("nct6798/nct6798.0/fan1"));

    let hwmon = HwmonSnapshot {
        chips: Vec::new(),
        fans: (1..=7)
            .map(|ch| {
                make_fan(
                    "nct6798",
                    "nct6798.0",
                    ch,
                    &format!("Fan {ch}"),
                    1_000,
                    None,
                    None,
                )
            })
            .collect(),
    };

    let model = run_model(&config, hwmon);
    assert_eq!(model.fans.len(), 6);
    assert_eq!(model.fan_overflow, None);
    // Raw indices 1..=5 keep slots 1..=5; raw index 6 claims the freed slot 0.
    let slots: Vec<usize> = model.fans.iter().map(|f| f.cache_slot).collect();
    assert_eq!(slots, vec![1, 2, 3, 4, 5, 0]);
    let unique: BTreeSet<usize> = slots.into_iter().collect();
    assert_eq!(unique.len(), 6);
}

#[test]
fn grouped_spd5118_nvme_wifi_and_board_fallback_classification() {
    let config = PulseConfig::default();

    // Full modern laptop topology: 2× DDR5 DIMMs + 2× NVMe + iwlwifi.
    let laptop_hwmon = HwmonSnapshot {
        chips: vec![
            make_temp_chip(
                "spd5118",
                "10-0050",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 41.0, Some(85.0), Some(95.0))],
            ),
            make_temp_chip(
                "spd5118",
                "10-0052",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 46.0, Some(85.0), Some(95.0))],
            ),
            make_temp_chip(
                "nvme",
                "nvme0",
                HwmonBusClass::SlowBus,
                vec![
                    (1, "Composite", 44.0, Some(82.0), Some(85.0)),
                    (2, "Sensor 1", 51.0, Some(82.0), Some(85.0)),
                ],
            ),
            make_temp_chip(
                "nvme",
                "nvme1",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 39.0, Some(82.0), Some(85.0))],
            ),
            make_temp_chip(
                "iwlwifi_1",
                "0000:00:14.3",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 42.0, None, None)],
            ),
        ],
        fans: Vec::new(),
    };

    let model = run_model(&config, laptop_hwmon);
    assert_eq!(model.thermal_pills.len(), 4);
    assert_eq!(model.thermal_pills[0].group, ThermalGroup::Ddr5Dimm);
    assert_eq!(model.thermal_pills[0].label, "DDR5 ×2");
    assert_eq!(model.thermal_pills[0].formatted_temp, "46°C");
    assert_eq!(model.thermal_pills[0].member_count, 2);

    assert_eq!(model.thermal_pills[1].group, ThermalGroup::Nvme);
    assert_eq!(model.thermal_pills[1].label, "NVMe 0");
    assert_eq!(model.thermal_pills[1].formatted_temp, "51°C");

    assert_eq!(model.thermal_pills[2].group, ThermalGroup::Nvme);
    assert_eq!(model.thermal_pills[2].label, "NVMe 1");
    assert_eq!(model.thermal_pills[2].formatted_temp, "39°C");

    assert_eq!(model.thermal_pills[3].group, ThermalGroup::Wifi);
    assert_eq!(model.thermal_pills[3].label, "Wi-Fi");
    assert_eq!(model.thermal_pills[3].formatted_temp, "42°C");

    // Verify mt79 / ath / rtw Wi-Fi driver prefixes classify into ThermalGroup::Wifi.
    for drv in ["mt7921e", "ath11k_hwmon", "rtw89_8852be"] {
        let chip = make_temp_chip(drv, "pci0", HwmonBusClass::SlowBus, vec![]);
        assert_eq!(classify_thermal_group(&chip), ThermalGroup::Wifi);
    }

    // Fallback when DDR5/NVMe/Wi-Fi are absent: board/chipset sensors surface instead.
    let desktop_hwmon = HwmonSnapshot {
        chips: vec![
            make_temp_chip(
                "coretemp",
                "coretemp.0",
                HwmonBusClass::FastPlatform,
                vec![(1, "Package id 0", 58.0, Some(100.0), Some(105.0))],
            ),
            make_temp_chip(
                "pch_cannonlake",
                "pch.0",
                HwmonBusClass::FastPlatform,
                vec![(1, "temp1", 52.0, None, None)],
            ),
            make_temp_chip(
                "nct6798",
                "nct6798.0",
                HwmonBusClass::SlowBus,
                vec![
                    (1, "SYSTIN", 36.0, None, None),
                    (2, "VRM Temp", 49.0, None, None),
                ],
            ),
        ],
        fans: Vec::new(),
    };

    let fb_model = run_model(&config, desktop_hwmon);
    assert_eq!(fb_model.thermal_pills.len(), 3);
    assert!(
        fb_model
            .thermal_pills
            .iter()
            .all(|p| p.group == ThermalGroup::BoardFallback)
    );
    assert_eq!(fb_model.thermal_pills[0].label, "PCH");
    assert_eq!(fb_model.thermal_pills[0].formatted_temp, "52°C");
    assert_eq!(fb_model.thermal_pills[1].label, "VRM");
    assert_eq!(fb_model.thermal_pills[1].formatted_temp, "49°C");
    assert_eq!(fb_model.thermal_pills[2].label, "SYSTIN");
}

#[test]
fn warn_and_critical_threshold_coloring_and_fahrenheit_formatting() {
    let mut config = PulseConfig::default();
    config.units.temp = TempUnit::Fahrenheit;

    // Custom user override on Wi-Fi triggers Warn at 60°C, Critical at 70°C.
    config.alerts.sensor_overrides.insert(
        String::from("iwlwifi_1/0000:00:14.3/temp1"),
        AlertThreshold::new(60.0, 70.0, false),
    );

    let hwmon = HwmonSnapshot {
        chips: vec![
            // Normal: 45°C < 85°C hardware max.
            make_temp_chip(
                "spd5118",
                "10-0050",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 45.0, Some(85.0), Some(95.0))],
            ),
            // Warn: 72°C >= 70°C hardware max, < 85°C hardware crit.
            make_temp_chip(
                "nvme",
                "nvme0",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 72.0, Some(70.0), Some(85.0))],
            ),
            // Critical: 75°C >= 70°C user override critical.
            make_temp_chip(
                "iwlwifi_1",
                "0000:00:14.3",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 75.0, None, None)],
            ),
        ],
        fans: Vec::new(),
    };

    let model = run_model(&config, hwmon);
    assert_eq!(model.thermal_pills.len(), 3);

    let dimm = &model.thermal_pills[0];
    let nvme = &model.thermal_pills[1];
    let wifi = &model.thermal_pills[2];

    assert_eq!(dimm.severity, AlertSeverity::Normal);
    assert_eq!(dimm.formatted_temp, "113°F");
    assert_eq!(dimm.accent_color, model.thermal_colors.graph_stroke);
    assert_eq!(dimm.value_color, model.thermal_colors.primary_text);

    assert_eq!(nvme.severity, AlertSeverity::Warn);
    assert_eq!(nvme.formatted_temp, "162°F");
    assert_eq!(nvme.accent_color, model.thermal_colors.warn);
    assert_eq!(nvme.value_color, model.thermal_colors.warn);

    assert_eq!(wifi.severity, AlertSeverity::Critical);
    assert_eq!(wifi.formatted_temp, "167°F");
    assert_eq!(wifi.accent_color, model.thermal_colors.critical);
    assert_eq!(wifi.value_color, model.thermal_colors.critical);

    // Card-level accent border and header icon reflect worst severity (Critical).
    assert_eq!(model.worst_severity, AlertSeverity::Critical);
    assert_eq!(model.accent_border, Some(model.thermal_colors.critical));
    assert_eq!(model.header_icon_color, model.thermal_colors.critical);
    assert!(model.a11y_description.contains("critical"));
}

#[test]
fn bogus_zero_hw_threshold_falls_back_to_group_defaults() {
    let config = PulseConfig::default();
    let hwmon = HwmonSnapshot {
        chips: vec![make_temp_chip(
            "spd5118",
            "10-0050",
            HwmonBusClass::SlowBus,
            vec![(1, "temp1", 40.0, Some(0.0), None)],
        )],
        fans: Vec::new(),
    };

    let model = run_model(&config, hwmon);
    assert_eq!(model.thermal_pills.len(), 1);
    assert_eq!(model.thermal_pills[0].severity, AlertSeverity::Normal);
    assert!((model.thermal_pills[0].warn_celsius - 65.0).abs() < 1e-5);
    assert!((model.thermal_pills[0].crit_celsius - 80.0).abs() < 1e-5);
}

#[test]
fn three_plus_nvme_collapse_faulty_and_nan_skipped_and_compute_last_resort() {
    let config = PulseConfig::default();

    // 3 NVMe drives collapse to a single `"NVMe ×3"` pill showing the hottest drive.
    let mut faulty_chip = make_temp_chip(
        "spd5118",
        "10-0050",
        HwmonBusClass::SlowBus,
        vec![
            (1, "temp1", 99.0, Some(85.0), Some(95.0)),
            (2, "temp2", f32::NAN, Some(85.0), Some(95.0)),
        ],
    );
    faulty_chip.sensors[0].fault = true;

    let hwmon_nvme3 = HwmonSnapshot {
        chips: vec![
            faulty_chip,
            make_temp_chip(
                "nvme",
                "nvme0",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 41.0, None, None)],
            ),
            make_temp_chip(
                "nvme",
                "nvme1",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 53.0, None, None)],
            ),
            make_temp_chip(
                "nvme",
                "nvme2",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 47.0, None, None)],
            ),
            make_temp_chip(
                "iwlwifi_1",
                "0000:00:14.3",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 40.0, None, None)],
            ),
        ],
        fans: Vec::new(),
    };

    let m_nvme3 = run_model(&config, hwmon_nvme3);
    assert_eq!(m_nvme3.thermal_pills.len(), 2);
    assert_eq!(m_nvme3.thermal_pills[0].group, ThermalGroup::Nvme);
    assert_eq!(m_nvme3.thermal_pills[0].label, "NVMe ×3");
    assert_eq!(m_nvme3.thermal_pills[0].formatted_temp, "53°C");
    assert_eq!(m_nvme3.thermal_pills[1].group, ThermalGroup::Wifi);

    // When ONLY compute (`coretemp`) sensors exist, last-resort fallback surfaces them.
    let compute_only = HwmonSnapshot {
        chips: vec![make_temp_chip(
            "coretemp",
            "coretemp.0",
            HwmonBusClass::FastPlatform,
            vec![(1, "Package id 0", 54.0, Some(100.0), Some(105.0))],
        )],
        fans: Vec::new(),
    };
    let m_compute = run_model(&config, compute_only);
    assert_eq!(m_compute.thermal_pills.len(), 1);
    assert_eq!(
        m_compute.thermal_pills[0].group,
        ThermalGroup::ComputeFallback
    );
    assert_eq!(m_compute.thermal_pills[0].formatted_temp, "54°C");
}

#[test]
fn custom_threshold_color_spec_and_all_fans_hidden_and_utf8_truncation() {
    let mut config = PulseConfig::default();
    config.theme.contrast_guard_enabled = false;
    let custom_normal = Rgba8::rgb(0x22, 0xCC, 0x88);
    let custom_warn = Rgba8::rgb(0xFF, 0xAA, 0x00);
    let custom_crit = Rgba8::rgb(0xEE, 0x22, 0x44);
    config.theme.module_overrides.insert(
        ModuleId::Thermal,
        ModuleColorOverride {
            graph_stroke: Some(ColorSpec::Threshold {
                normal: custom_normal,
                warn: custom_warn,
                critical: custom_crit,
                mode: pulse_config::ThresholdMode::Step,
            }),
            ..ModuleColorOverride::default()
        },
    );
    config
        .hidden_sensors
        .insert(String::from("acpi_fan/INTC1063:00/fan1"));

    let hwmon = HwmonSnapshot {
        chips: vec![make_temp_chip(
            "nvme",
            "nvme0",
            HwmonBusClass::SlowBus,
            vec![(1, "Composite", 68.0, Some(65.0), Some(80.0))],
        )],
        fans: vec![make_fan(
            "acpi_fan",
            "INTC1063:00",
            1,
            "fan1",
            2_100,
            None,
            None,
        )],
    };

    let model = run_model(&config, hwmon);
    assert_eq!(model.fans, []);
    assert_eq!(model.raw_fan_count, 1);
    assert!(model.a11y_description.contains("All detected fans hidden"));
    assert_eq!(model.thermal_pills[0].severity, AlertSeverity::Warn);
    assert_eq!(model.thermal_pills[0].accent_color, custom_warn);

    // Multibyte UTF-8 truncation never panics and stays within char ceiling.
    assert_eq!(truncate_label("DDR5 ×2", 8), "DDR5 ×2");
    assert_eq!(truncate_label("DDR5 ×2 — Long Name", 8), "DDR5 ×2…");
    assert_eq!(truncate_label("DDR5 ×2 — Long Name", 8).chars().count(), 8);
}

#[test]
fn desktop_zero_fans_promotes_thermals_and_vm_zero_sensors_renders_cleanly() {
    let config = PulseConfig::default();

    // 1. Desktop with 0 fans and 3 thermal zones renders promoted thermals + "No fan sensors".
    let desktop_hwmon = HwmonSnapshot {
        chips: vec![
            make_temp_chip(
                "nvme",
                "nvme0",
                HwmonBusClass::SlowBus,
                vec![(1, "Composite", 38.0, Some(75.0), Some(85.0))],
            ),
            make_temp_chip(
                "spd5118",
                "10-0050",
                HwmonBusClass::SlowBus,
                vec![(1, "temp1", 34.0, Some(85.0), Some(95.0))],
            ),
        ],
        fans: Vec::new(),
    };
    let desktop_model = run_model(&config, desktop_hwmon.clone());
    assert_eq!(desktop_model.fans.len(), 0);
    assert_eq!(desktop_model.thermal_pills.len(), 2);
    let snap = SystemSnapshot {
        hwmon: desktop_hwmon,
        ..Default::default()
    };
    let caches = OverviewChartCaches::new();
    let ctx_desktop = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let _el_desktop = view(&ctx_desktop);

    // 2. VM with 0 fans and 0 thermals constructs balanced empty card without panicking.
    let vm_snap = SystemSnapshot::default();
    let vm_model = run_model(&config, HwmonSnapshot::default());
    assert_eq!(vm_model.fans.len(), 0);
    assert_eq!(vm_model.thermal_pills.len(), 0);
    let ctx_vm = OverviewContext::new(
        &config,
        &vm_snap,
        &[],
        ThemeContext::cosmic_light(),
        &caches,
        false,
    );
    let _el_vm = view(&ctx_vm);
}

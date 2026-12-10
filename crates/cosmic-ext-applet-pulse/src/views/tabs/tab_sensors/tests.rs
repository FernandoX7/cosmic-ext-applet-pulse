// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use crate::widgets::charts::MAX_TAB_SENSOR_FAN_GAUGES;
use pulse_config::{
    AlertThreshold, FanSensorPillConfig, FanSensorTarget, PulseConfig, TempUnit, ThemeContext,
    TopBarItem,
};
use pulse_telemetry::{
    FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot, SensorId, SensorKind,
    SystemSnapshot,
};

use super::*;
use crate::views::tabs::TabUiState;

fn make_sensor(
    chip_name: &str,
    device_id: &str,
    kind: SensorKind,
    channel: u32,
    label: &str,
    value: f32,
    bounds: (Option<f32>, Option<f32>, Option<f32>),
) -> HwmonSensor {
    let (min, max, crit) = bounds;
    HwmonSensor {
        id: SensorId {
            chip_name: chip_name.to_owned(),
            device_id: device_id.to_owned(),
            kind,
            channel,
        },
        label: label.to_owned(),
        value,
        min,
        max,
        crit,
        fault: false,
    }
}

fn make_fan(
    chip_name: &str,
    device_id: &str,
    channel: u32,
    label: &str,
    rpm: u32,
    max_rpm: Option<u32>,
    pwm_percent: Option<f32>,
) -> FanReading {
    FanReading {
        id: SensorId {
            chip_name: chip_name.to_owned(),
            device_id: device_id.to_owned(),
            kind: SensorKind::Fan,
            channel,
        },
        chip_name: chip_name.to_owned(),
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

fn cpu_and_fan_chips() -> Vec<HwmonChip> {
    vec![
        HwmonChip {
            hwmon_dir: String::from("hwmon3"),
            chip_name: String::from("coretemp"),
            device_id: String::from("coretemp.0"),
            device_path: None,
            bus_class: HwmonBusClass::FastPlatform,
            sensors: vec![
                make_sensor(
                    "coretemp",
                    "coretemp.0",
                    SensorKind::Temperature,
                    1,
                    "Package id 0",
                    58.0,
                    (None, Some(85.0), Some(105.0)),
                ),
                make_sensor(
                    "coretemp",
                    "coretemp.0",
                    SensorKind::Temperature,
                    2,
                    "Core 0",
                    54.0,
                    (None, Some(85.0), Some(105.0)),
                ),
            ],
        },
        HwmonChip {
            hwmon_dir: String::from("hwmon4"),
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:00"),
            device_path: None,
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![
                make_sensor(
                    "acpi_fan",
                    "INTC1063:00",
                    SensorKind::Fan,
                    1,
                    "fan1",
                    2400.0,
                    (Some(0.0), Some(5200.0), None),
                ),
                make_sensor(
                    "acpi_fan",
                    "INTC1063:00",
                    SensorKind::Pwm,
                    1,
                    "pwm1",
                    46.0,
                    (Some(0.0), Some(100.0), None),
                ),
            ],
        },
        HwmonChip {
            hwmon_dir: String::from("hwmon5"),
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:01"),
            device_path: None,
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![make_sensor(
                "acpi_fan",
                "INTC1063:01",
                SensorKind::Fan,
                1,
                "fan1",
                2200.0,
                (Some(0.0), Some(5200.0), None),
            )],
        },
    ]
}

fn dimm_and_storage_chips() -> Vec<HwmonChip> {
    let mut chips = Vec::new();
    // 4× spd5118 DDR5 DIMMs inserted out of order to verify deterministic sorting.
    for (hwmon_idx, addr, temp) in [
        (9, "10-0053", 43.5),
        (6, "10-0050", 41.25),
        (8, "10-0052", 42.0),
        (7, "10-0051", 44.75),
    ] {
        chips.push(HwmonChip {
            hwmon_dir: format!("hwmon{hwmon_idx}"),
            chip_name: String::from("spd5118"),
            device_id: addr.to_owned(),
            device_path: None,
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![make_sensor(
                "spd5118",
                addr,
                SensorKind::Temperature,
                1,
                "temp1",
                temp,
                (Some(0.0), Some(85.0), Some(95.0)),
            )],
        });
    }

    chips.push(HwmonChip {
        hwmon_dir: String::from("hwmon2"),
        chip_name: String::from("nvme"),
        device_id: String::from("nvme0"),
        device_path: None,
        bus_class: HwmonBusClass::SlowBus,
        sensors: vec![
            make_sensor(
                "nvme",
                "nvme0",
                SensorKind::Temperature,
                1,
                "Composite",
                46.0,
                (Some(-10.0), Some(81.0), Some(85.0)),
            ),
            make_sensor(
                "nvme",
                "nvme0",
                SensorKind::Temperature,
                2,
                "Sensor 1",
                51.0,
                (None, Some(81.0), Some(85.0)),
            ),
        ],
    });

    chips
}

fn board_and_gpu_chips() -> Vec<HwmonChip> {
    vec![
        HwmonChip {
            hwmon_dir: String::from("hwmon10"),
            chip_name: String::from("iwlwifi_1"),
            device_id: String::from("iwlwifi_1"),
            device_path: None,
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![make_sensor(
                "iwlwifi_1",
                "iwlwifi_1",
                SensorKind::Temperature,
                1,
                "temp1",
                49.0,
                (None, None, None),
            )],
        },
        HwmonChip {
            hwmon_dir: String::from("hwmon0"),
            chip_name: String::from("acpitz"),
            device_id: String::from("acpitz"),
            device_path: None,
            bus_class: HwmonBusClass::FastPlatform,
            sensors: vec![make_sensor(
                "acpitz",
                "acpitz",
                SensorKind::Temperature,
                1,
                "temp1",
                40.0,
                (None, None, Some(108.0)),
            )],
        },
        HwmonChip {
            hwmon_dir: String::from("hwmon11"),
            chip_name: String::from("ucsi_source_psy_USBC000:001"),
            device_id: String::from("USBC000:001"),
            device_path: None,
            bus_class: HwmonBusClass::PowerSupply,
            sensors: vec![
                make_sensor(
                    "ucsi_source_psy_USBC000:001",
                    "USBC000:001",
                    SensorKind::Voltage,
                    0,
                    "in0",
                    20.0,
                    (Some(5.0), Some(20.5), None),
                ),
                make_sensor(
                    "ucsi_source_psy_USBC000:001",
                    "USBC000:001",
                    SensorKind::Current,
                    1,
                    "curr1",
                    3.25,
                    (None, Some(5.0), None),
                ),
            ],
        },
        HwmonChip {
            hwmon_dir: String::from("hwmon12"),
            chip_name: String::from("amdgpu"),
            device_id: String::from("0000:03:00.0"),
            device_path: None,
            bus_class: HwmonBusClass::Gpu,
            sensors: vec![
                make_sensor(
                    "amdgpu",
                    "0000:03:00.0",
                    SensorKind::Temperature,
                    1,
                    "edge",
                    52.0,
                    (None, Some(90.0), Some(100.0)),
                ),
                make_sensor(
                    "amdgpu",
                    "0000:03:00.0",
                    SensorKind::Power,
                    1,
                    "PPT",
                    28.5,
                    (None, Some(120.0), None),
                ),
            ],
        },
    ]
}

/// Builds a realistic workstation snapshot with `coretemp`, dual `acpi_fan`,
/// 4× `spd5118` DDR5 DIMMs, `nvme0`, `iwlwifi_1`, `acpitz`, USB-C `ucsi`, and GPU hwmon.
fn rich_workstation_snapshot() -> SystemSnapshot {
    let mut chips = cpu_and_fan_chips();
    chips.extend(dimm_and_storage_chips());
    chips.extend(board_and_gpu_chips());

    let fans = vec![
        make_fan(
            "acpi_fan",
            "INTC1063:00",
            1,
            "fan1",
            2400,
            Some(5200),
            Some(46.0),
        ),
        make_fan(
            "acpi_fan",
            "INTC1063:01",
            1,
            "fan1",
            2200,
            Some(5200),
            Some(42.0),
        ),
    ];

    SystemSnapshot {
        hwmon: HwmonSnapshot { chips, fans },
        ..Default::default()
    }
}

fn build_ctx<'a>(
    config: &'a PulseConfig,
    snapshot: &'a SystemSnapshot,
    ui_state: &'a TabUiState,
) -> TabContext<'a> {
    TabContext::new(
        config,
        snapshot,
        &[],
        &[],
        ThemeContext::default(),
        ui_state,
        false,
        false,
    )
}

#[test]
fn full_grouped_workstation_chip_tree_orders_labels_and_renders_cleanly() {
    let cfg = PulseConfig::default();
    let snap = rich_workstation_snapshot();
    let ui = TabUiState::new();
    let ctx = build_ctx(&cfg, &snap, &ui);

    let model = build_sensors_tab_model(&ctx);
    assert!(!model.is_empty());

    // Top Fans quick-summary strip shows both acpi_fan tachometers with unique cache slots & PWM.
    assert_eq!(model.fans.len(), 2);
    assert_eq!(model.fans[0].cache_slot, Some(0));
    assert_eq!(model.fans[1].cache_slot, Some(1));
    assert_eq!(model.fans[0].label, "Fan 1");
    assert_eq!(model.fans[1].label, "Fan 2");
    assert_eq!(model.fans[0].subtitle, "PWM 46%");
    assert!((model.fans[0].ratio - 0.46).abs() < 0.001);

    // Verify all 12 chips are present, grouped deterministically by category, and cleanly titled.
    let titles: Vec<&str> = model
        .chips
        .iter()
        .map(|c| c.display_title.as_str())
        .collect();
    assert_eq!(
        titles,
        vec![
            "acpi_fan · INTC1063:00",
            "acpi_fan · INTC1063:01",
            "coretemp · coretemp.0",
            "amdgpu · 0000:03:00.0",
            "spd5118 · 10-0050",
            "spd5118 · 10-0051",
            "spd5118 · 10-0052",
            "spd5118 · 10-0053",
            "nvme0",
            "iwlwifi_1",
            "acpitz",
            "ucsi · USBC000:001",
        ]
    );

    // Verify formatting across all 6 SensorKind variants.
    let ucsi = model
        .chips
        .iter()
        .find(|c| c.display_title == "ucsi · USBC000:001")
        .expect("ucsi chip present");
    assert_eq!(ucsi.sensors[0].formatted_value, "20.00 V");
    assert_eq!(ucsi.sensors[1].formatted_value, "3.25 A");

    let gpu = model
        .chips
        .iter()
        .find(|c| c.chip_name == "amdgpu")
        .expect("amdgpu chip present");
    assert_eq!(gpu.sensors[0].formatted_value, "52.0°C");
    assert_eq!(gpu.sensors[1].formatted_value, "28.5 W");

    let fan_chip = &model.chips[0];
    assert_eq!(fan_chip.sensors[0].formatted_value, "2400 RPM");
    assert_eq!(fan_chip.sensors[1].formatted_value, "46%");

    // Smoke-check full Element construction (must not panic).
    let _element = view(&ctx);
}

#[test]
fn min_cur_max_crit_range_normalization_handles_bounds_defaults_and_edge_cases() {
    // Explicit hardware min/max/crit on DDR5 DIMM (0 / 47.5 / 85 / 95 °C).
    let r = compute_sensor_range(
        SensorKind::Temperature,
        47.5,
        Some(0.0),
        Some(85.0),
        Some(95.0),
        None,
        TempUnit::Celsius,
        false,
    );
    assert!((r.scale_min - 0.0).abs() < f32::EPSILON);
    assert!((r.scale_max - 95.0).abs() < f32::EPSILON);
    assert!((r.fill_ratio - 0.5).abs() < 1e-4);
    assert!((r.max_marker.unwrap() - (85.0 / 95.0)).abs() < 1e-4);
    assert!((r.crit_marker.unwrap() - 1.0).abs() < 1e-4);
    assert_eq!(r.bounds_caption, "min 0°C · max 85°C · crit 95°C");

    // Absent bounds fall back cleanly to 0..100°C for temperatures and 0..6000 RPM for fans.
    let temp_default = compute_sensor_range(
        SensorKind::Temperature,
        42.0,
        None,
        None,
        None,
        None,
        TempUnit::Celsius,
        false,
    );
    assert!((temp_default.fill_ratio - 0.42).abs() < 1e-4);
    assert!(temp_default.max_marker.is_none());
    assert!(temp_default.crit_marker.is_none());
    assert_eq!(temp_default.bounds_caption, "range 0°C–100°C");

    let fan_default = compute_sensor_range(
        SensorKind::Fan,
        3000.0,
        None,
        None,
        None,
        None,
        TempUnit::Celsius,
        false,
    );
    assert!((fan_default.fill_ratio - 0.5).abs() < 1e-4);
    assert_eq!(fan_default.bounds_caption, "range 0 RPM–6000 RPM");

    // Degenerate / zero-span / NaN / over-crit inputs must NEVER divide by zero or produce NaN.
    let nan_case = compute_sensor_range(
        SensorKind::Temperature,
        f32::NAN,
        Some(50.0),
        Some(50.0),
        Some(50.0),
        None,
        TempUnit::Celsius,
        false,
    );
    assert!(nan_case.fill_ratio.is_finite());
    assert_eq!(nan_case.fill_ratio, 0.0);
    assert!(nan_case.scale_max > nan_case.scale_min);

    // Reading above crit expands scale_max so crit_marker visibly sits below 1.0.
    let over_crit = compute_sensor_range(
        SensorKind::Temperature,
        110.0,
        Some(0.0),
        Some(85.0),
        Some(100.0),
        None,
        TempUnit::Celsius,
        false,
    );
    assert!((over_crit.fill_ratio - 1.0).abs() < 1e-4);
    assert!(over_crit.crit_marker.unwrap() < 0.95);
    assert!(over_crit.max_marker.unwrap() < over_crit.crit_marker.unwrap());

    // Fahrenheit unit conversion applies cleanly to bounds caption.
    let f_case = compute_sensor_range(
        SensorKind::Temperature,
        50.0,
        Some(0.0),
        Some(100.0),
        None,
        None,
        TempUnit::Fahrenheit,
        false,
    );
    assert_eq!(f_case.bounds_caption, "min 32°F · max 212°F");
}

#[test]
fn sensor_aliases_and_hidden_sensors_filter_rows_and_omit_fully_hidden_chips() {
    let mut cfg = PulseConfig::default();
    // Hide the entire iwlwifi_1 chip's only sensor, one of coretemp's sensors, and Fan 2.
    cfg.hidden_sensors
        .insert(String::from("iwlwifi_1/iwlwifi_1/temp1"));
    cfg.hidden_sensors
        .insert(String::from("coretemp/coretemp.0/temp2"));
    cfg.hidden_sensors
        .insert(String::from("acpi_fan/INTC1063:01/fan1"));

    // Apply custom user aliases for DDR5 DIMM 0 and Fan 1.
    cfg.sensor_aliases.insert(
        String::from("spd5118/10-0050/temp1"),
        String::from("RAM Slot A1"),
    );
    cfg.sensor_aliases.insert(
        String::from("acpi_fan/INTC1063:00/fan1"),
        String::from("CPU Blower"),
    );

    let snap = rich_workstation_snapshot();
    let ui = TabUiState::new();
    let ctx = build_ctx(&cfg, &snap, &ui);
    let model = build_sensors_tab_model(&ctx);

    // Hidden Fan 2 is omitted from both Top Fans strip and chip tree.
    assert_eq!(model.fans.len(), 1);
    assert_eq!(model.fans[0].label, "CPU Blower");
    assert_eq!(
        model.fans[0].pin_a11y_description,
        "Pin CPU Blower to top bar"
    );
    assert!(
        !model.chips.iter().any(|c| c.device_id == "INTC1063:01"),
        "chip with all sensors hidden must be omitted"
    );

    // iwlwifi_1 was fully hidden and must be completely omitted.
    assert!(
        !model.chips.iter().any(|c| c.chip_name == "iwlwifi_1"),
        "fully hidden chip must be omitted"
    );

    // coretemp retains only temp1 (Package id 0); temp2 (Core 0) is hidden.
    let coretemp = model
        .chips
        .iter()
        .find(|c| c.chip_name == "coretemp")
        .expect("coretemp still visible");
    assert_eq!(coretemp.sensors.len(), 1);
    assert_eq!(coretemp.sensors[0].label, "Package id 0");

    // DDR5 DIMM 0 uses its configured alias for both display and Pin-to-Top-Bar a11y.
    let dimm0 = model
        .chips
        .iter()
        .find(|c| c.device_id == "10-0050")
        .expect("DIMM 0 visible");
    assert_eq!(dimm0.sensors[0].label, "RAM Slot A1");
    assert_eq!(
        dimm0.sensors[0].pin_a11y_description,
        "Pin RAM Slot A1 to top bar"
    );
    assert_eq!(model.hidden_sensor_count, 3);

    let _element = view(&ctx);
}

#[test]
fn pinned_and_unpinned_sensor_button_states_sync_with_top_bar_config() {
    let mut cfg = PulseConfig::default();
    let dimm_key = "spd5118/10-0050/temp1";
    let fan_key = "acpi_fan/INTC1063:00/fan1";
    cfg.sensor_aliases
        .insert(dimm_key.to_owned(), String::from("DDR5 A1"));
    cfg.top_bar
        .items
        .push(TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::SpecificSensor(dimm_key.to_owned()),
            label: Some(String::from("DDR5 A1")),
            ..FanSensorPillConfig::default()
        }));
    cfg.top_bar
        .items
        .push(TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::SpecificSensor(fan_key.to_owned()),
            label: Some(String::from("Fan 1")),
            ..FanSensorPillConfig::default()
        }));

    let snap = rich_workstation_snapshot();
    let ui = TabUiState::new();
    let ctx = build_ctx(&cfg, &snap, &ui);
    let model = build_sensors_tab_model(&ctx);

    // Pinned fan is marked pinned in BOTH Top Fans strip and acpi_fan chip card.
    assert!(model.fans[0].pinned);
    assert_eq!(
        model.fans[0].pin_a11y_description,
        "Unpin Fan 1 from top bar"
    );
    assert!(!model.fans[1].pinned);
    assert_eq!(model.fans[1].pin_a11y_description, "Pin Fan 2 to top bar");

    let fan_chip = model
        .chips
        .iter()
        .find(|c| c.device_id == "INTC1063:00")
        .expect("fan chip");
    assert!(fan_chip.sensors[0].pinned);
    assert!(!fan_chip.sensors[1].pinned);

    // Pinned DDR5 DIMM 0 shows Unpin a11y with alias; DIMM 1 shows Pin.
    let dimm0 = model
        .chips
        .iter()
        .find(|c| c.device_id == "10-0050")
        .expect("DIMM 0");
    assert!(dimm0.sensors[0].pinned);
    assert_eq!(
        dimm0.sensors[0].pin_a11y_description,
        "Unpin DDR5 A1 from top bar"
    );

    let dimm1 = model
        .chips
        .iter()
        .find(|c| c.device_id == "10-0051")
        .expect("DIMM 1");
    assert!(!dimm1.sensors[0].pinned);
    assert_eq!(
        dimm1.sensors[0].pin_a11y_description,
        "Pin temp1 to top bar"
    );

    let _element = view(&ctx);
}

#[test]
fn semantic_threshold_coloring_respects_hardware_bounds_overrides_and_faults() {
    let mut cfg = PulseConfig::default();
    // Custom override triggers Warn on DIMM 0 at 40°C / Crit at 60°C.
    cfg.alerts.sensor_overrides.insert(
        String::from("spd5118/10-0050/temp1"),
        AlertThreshold::new(40.0, 60.0, false),
    );

    let mut snap = rich_workstation_snapshot();
    // Push NVMe Composite over crit (85°C -> 88°C) and fault acpitz temp1.
    if let Some(nvme) = snap.hwmon.chips.iter_mut().find(|c| c.chip_name == "nvme") {
        nvme.sensors[0].value = 88.0;
    }
    if let Some(acpitz) = snap
        .hwmon
        .chips
        .iter_mut()
        .find(|c| c.chip_name == "acpitz")
    {
        acpitz.sensors[0].fault = true;
    }

    let ui = TabUiState::new();
    let ctx = build_ctx(&cfg, &snap, &ui);
    let model = build_sensors_tab_model(&ctx);

    let dimm0 = model
        .chips
        .iter()
        .find(|c| c.device_id == "10-0050")
        .expect("DIMM 0");
    assert_eq!(dimm0.sensors[0].severity, AlertSeverity::Warn);
    assert_eq!(dimm0.worst_severity, AlertSeverity::Warn);
    assert_eq!(dimm0.sensors[0].bar_fill_color, model.thermal_colors.warn);
    assert!(dimm0.accent_border.is_some());

    let nvme = model
        .chips
        .iter()
        .find(|c| c.chip_name == "nvme")
        .expect("nvme");
    assert_eq!(nvme.sensors[0].severity, AlertSeverity::Critical);
    assert_eq!(nvme.worst_severity, AlertSeverity::Critical);
    assert_eq!(
        nvme.sensors[0].bar_fill_color,
        model.thermal_colors.critical
    );

    let acpitz = model
        .chips
        .iter()
        .find(|c| c.chip_name == "acpitz")
        .expect("acpitz");
    assert!(acpitz.sensors[0].fault);
    assert_eq!(acpitz.sensors[0].formatted_value, "Fault");
    assert_eq!(acpitz.sensors[0].severity, AlertSeverity::Critical);
    assert_eq!(acpitz.sensors[0].range.fill_ratio, 0.0);

    let _element = view(&ctx);
}

#[test]
fn empty_and_all_hidden_states_render_clean_empty_state_card() {
    let ui = TabUiState::new();

    // Case 1: completely empty HwmonSnapshot.
    let empty_cfg = PulseConfig::default();
    let empty_snap = SystemSnapshot::default();
    let empty_ctx = build_ctx(&empty_cfg, &empty_snap, &ui);
    let empty_model = build_sensors_tab_model(&empty_ctx);
    assert!(empty_model.is_empty());
    assert_eq!(empty_model.total_raw_sensors, 0);
    assert_eq!(empty_model.hidden_sensor_count, 0);
    let _el1 = view(&empty_ctx);

    // Case 2: sensors exist, but every single one is hidden via config.hidden_sensors.
    let snap = rich_workstation_snapshot();
    let mut all_hidden_cfg = PulseConfig::default();
    for chip in &snap.hwmon.chips {
        for sensor in &chip.sensors {
            all_hidden_cfg
                .hidden_sensors
                .insert(sensor.id.canonical_key());
        }
    }
    let hidden_ctx = build_ctx(&all_hidden_cfg, &snap, &ui);
    let hidden_model = build_sensors_tab_model(&hidden_ctx);
    assert!(hidden_model.is_empty());
    assert!(hidden_model.total_raw_sensors > 0);
    assert_eq!(
        hidden_model.hidden_sensor_count,
        hidden_model.total_raw_sensors
    );
    let _el2 = view(&hidden_ctx);
}

#[test]
fn overflow_fans_beyond_max_gauge_slots_render_safely_without_oob() {
    let mut fans = Vec::new();
    for idx in 1..=10_u16 {
        fans.push(make_fan(
            "nct6775",
            "nct6775.656",
            u32::from(idx),
            &format!("fan{idx}"),
            1000 + u32::from(idx) * 150,
            Some(3500),
            Some(30.0 + f32::from(idx) * 5.0),
        ));
    }
    let snap = SystemSnapshot {
        hwmon: HwmonSnapshot {
            chips: Vec::new(),
            fans,
        },
        ..Default::default()
    };
    let cfg = PulseConfig::default();
    let ui = TabUiState::new();
    let ctx = build_ctx(&cfg, &snap, &ui);
    let model = build_sensors_tab_model(&ctx);

    assert_eq!(model.fans.len(), 10);
    for (i, fan) in model
        .fans
        .iter()
        .enumerate()
        .take(MAX_TAB_SENSOR_FAN_GAUGES)
    {
        assert_eq!(fan.cache_slot, Some(i));
    }
    for fan in model.fans.iter().skip(MAX_TAB_SENSOR_FAN_GAUGES) {
        assert_eq!(fan.cache_slot, None);
    }

    let _element = view(&ctx);
}

#[test]
fn fahrenheit_unit_preference_formats_temperature_sensors_and_bounds() {
    let mut cfg = PulseConfig::default();
    cfg.units.temp = TempUnit::Fahrenheit;
    let snap = rich_workstation_snapshot();
    let ui = TabUiState::new();
    let ctx = build_ctx(&cfg, &snap, &ui);
    let model = build_sensors_tab_model(&ctx);

    let coretemp = model
        .chips
        .iter()
        .find(|c| c.chip_name == "coretemp")
        .expect("coretemp");
    // 58.0°C = 136.4°F
    assert_eq!(coretemp.sensors[0].formatted_value, "136.4°F");
    assert!(coretemp.sensors[0].range.bounds_caption.contains("°F"));
}

#[test]
fn chip_header_naming_covers_compact_and_verbose_sysfs_identifiers() {
    let cases = [
        ("spd5118", "10-0050", "hwmon6", "spd5118 · 10-0050"),
        ("coretemp", "coretemp.0", "hwmon3", "coretemp · coretemp.0"),
        ("acpi_fan", "acpi_fan", "hwmon4", "acpi_fan"),
        (
            "acpi_fan",
            "INTC1063:00",
            "hwmon4",
            "acpi_fan · INTC1063:00",
        ),
        ("nvme", "nvme0", "hwmon2", "nvme0"),
        ("nvme", "0000:03:00.0", "hwmon2", "nvme · 0000:03:00.0"),
        ("iwlwifi_1", "virtual", "hwmon10", "iwlwifi_1"),
        ("acpitz", "hwmon0", "hwmon0", "acpitz"),
        (
            "ucsi_source_psy_USBC000:001",
            "USBC000:001",
            "hwmon11",
            "ucsi · USBC000:001",
        ),
        ("ucsi", "", "hwmon11", "ucsi"),
    ];

    for (chip_name, device_id, hwmon_dir, expected) in cases {
        let chip = HwmonChip {
            hwmon_dir: hwmon_dir.to_owned(),
            chip_name: chip_name.to_owned(),
            device_id: device_id.to_owned(),
            device_path: None,
            bus_class: HwmonBusClass::Other,
            sensors: Vec::new(),
        };
        assert_eq!(
            format_chip_header_title(&chip),
            expected,
            "chip_name={chip_name:?}, device_id={device_id:?}"
        );
    }
}

#[test]
fn bogus_sentinels_and_non_finite_values_sanitize_safely() {
    let bogus_temp = make_sensor(
        "nvme",
        "nvme0",
        SensorKind::Temperature,
        1,
        "Composite",
        42.0,
        (Some(-273.15), Some(0.0), Some(65261.85)),
    );
    let (min, max, crit) = sanitize_hw_bounds(&bogus_temp);
    assert_eq!((min, max, crit), (None, None, None));

    // Inverted min >= max is discarded cleanly.
    let inverted = make_sensor(
        "coretemp",
        "coretemp.0",
        SensorKind::Temperature,
        1,
        "Package id 0",
        55.0,
        (Some(95.0), Some(85.0), Some(100.0)),
    );
    let (min, max, crit) = sanitize_hw_bounds(&inverted);
    assert_eq!(min, None);
    assert_eq!(max, Some(85.0));
    assert_eq!(crit, Some(100.0));

    // Non-finite current values render "--" and 0.0 fill ratio without NaN.
    let inf_sensor = make_sensor(
        "acpitz",
        "acpitz",
        SensorKind::Temperature,
        1,
        "temp1",
        f32::INFINITY,
        (None, None, None),
    );
    assert_eq!(format_sensor_reading(&inf_sensor, TempUnit::Celsius), "--");
    let range = compute_sensor_range(
        SensorKind::Temperature,
        f32::INFINITY,
        None,
        None,
        None,
        None,
        TempUnit::Celsius,
        false,
    );
    assert!(range.fill_ratio.is_finite());
    assert_eq!(range.fill_ratio, 0.0);
}

#[test]
fn undervoltage_and_inverted_overrides_evaluate_severity_cleanly() {
    let mut cfg = PulseConfig::default();
    // Inverted low-is-bad override on +3.3V rail: warn <= 3.1V, crit <= 2.9V.
    cfg.alerts.sensor_overrides.insert(
        String::from("nct6775/nct6775.656/in0"),
        AlertThreshold::new(3.1, 2.9, false),
    );

    let snap = SystemSnapshot {
        hwmon: HwmonSnapshot {
            chips: vec![HwmonChip {
                hwmon_dir: String::from("hwmon8"),
                chip_name: String::from("nct6775"),
                device_id: String::from("nct6775.656"),
                device_path: None,
                bus_class: HwmonBusClass::Other,
                sensors: vec![
                    // Trips inverted override Critical (2.85 <= 2.9).
                    make_sensor(
                        "nct6775",
                        "nct6775.656",
                        SensorKind::Voltage,
                        0,
                        "+3.3V",
                        2.85,
                        (Some(3.0), Some(3.6), None),
                    ),
                    // Trips hardware undervoltage Warn (11.1 < min 11.4).
                    make_sensor(
                        "nct6775",
                        "nct6775.656",
                        SensorKind::Voltage,
                        1,
                        "+12V",
                        11.1,
                        (Some(11.4), Some(12.6), None),
                    ),
                ],
            }],
            fans: Vec::new(),
        },
        ..Default::default()
    };

    let ui = TabUiState::new();
    let ctx = build_ctx(&cfg, &snap, &ui);
    let model = build_sensors_tab_model(&ctx);

    assert_eq!(model.chips.len(), 1);
    assert_eq!(model.chips[0].sensors[0].severity, AlertSeverity::Critical);
    assert_eq!(model.chips[0].sensors[1].severity, AlertSeverity::Warn);
    let _el = view(&ctx);
}

#[test]
fn toggle_pin_sensor_item_round_trip_updates_view_model_with_alias() {
    use crate::views::tabs::toggle_pin_sensor_item;

    let mut cfg = PulseConfig::default();
    let key = "spd5118/10-0052/temp1";
    cfg.sensor_aliases
        .insert(key.to_owned(), String::from("DDR5 Slot B1"));

    let snap = rich_workstation_snapshot();
    let ui = TabUiState::new();

    // Initially unpinned; model resolves alias and uses it for a11y + pin label.
    let pin_label = {
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);
        let dimm = model
            .chips
            .iter()
            .find(|c| c.device_id == "10-0052")
            .expect("DIMM B1");
        assert!(!dimm.sensors[0].pinned);
        assert_eq!(dimm.sensors[0].label, "DDR5 Slot B1");
        dimm.sensors[0].label.clone()
    };

    // Pin via shared toggle helper.
    assert!(toggle_pin_sensor_item(
        &mut cfg.top_bar.items,
        key.to_owned(),
        &pin_label,
    ));
    {
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);
        let dimm = model
            .chips
            .iter()
            .find(|c| c.device_id == "10-0052")
            .expect("DIMM B1");
        assert!(dimm.sensors[0].pinned);
        assert_eq!(
            dimm.sensors[0].pin_a11y_description,
            "Unpin DDR5 Slot B1 from top bar"
        );
    }

    // Toggle again to unpin.
    assert!(!toggle_pin_sensor_item(
        &mut cfg.top_bar.items,
        key.to_owned(),
        &pin_label,
    ));
    {
        let ctx = build_ctx(&cfg, &snap, &ui);
        let model = build_sensors_tab_model(&ctx);
        let dimm = model
            .chips
            .iter()
            .find(|c| c.device_id == "10-0052")
            .expect("DIMM B1");
        assert!(!dimm.sensors[0].pinned);
    }
}

#[test]
fn sixty_plus_sensors_render_lightweight_bars_cleanly_across_themes() {
    let mut snap = rich_workstation_snapshot();
    // Expand coretemp to 25 channels and add a 35-channel Super I/O chip (>70 total sensors).
    if let Some(coretemp) = snap
        .hwmon
        .chips
        .iter_mut()
        .find(|c| c.chip_name == "coretemp")
    {
        for idx in 3..=25_u16 {
            coretemp.sensors.push(make_sensor(
                "coretemp",
                "coretemp.0",
                SensorKind::Temperature,
                u32::from(idx),
                &format!("Core {}", idx - 2),
                48.0 + f32::from(idx % 15),
                (None, Some(85.0), Some(105.0)),
            ));
        }
    }
    let mut sio_sensors = Vec::with_capacity(35);
    for idx in 1..=35_u16 {
        sio_sensors.push(make_sensor(
            "nct6798",
            "nct6798.656",
            if idx <= 15 {
                SensorKind::Voltage
            } else if idx <= 25 {
                SensorKind::Temperature
            } else {
                SensorKind::Fan
            },
            u32::from(idx),
            &format!("ch{idx}"),
            if idx <= 15 {
                1.0 + f32::from(idx) * 0.1
            } else if idx <= 25 {
                35.0 + f32::from(idx)
            } else {
                1200.0 + f32::from(idx) * 100.0
            },
            (Some(0.0), None, None),
        ));
    }
    snap.hwmon.chips.push(HwmonChip {
        hwmon_dir: String::from("hwmon15"),
        chip_name: String::from("nct6798"),
        device_id: String::from("nct6798.656"),
        device_path: None,
        bus_class: HwmonBusClass::Other,
        sensors: sio_sensors,
    });

    let cfg = PulseConfig::default();
    let ui = TabUiState::new();
    for theme_ctx in [
        ThemeContext::cosmic_dark(),
        ThemeContext::cosmic_light(),
        ThemeContext {
            bg_base: Rgba8::rgb(0, 0, 0),
            on_bg: Rgba8::rgb(255, 255, 255),
            ..ThemeContext::cosmic_dark()
        },
    ] {
        let ctx = TabContext::new(&cfg, &snap, &[], &[], theme_ctx, &ui, false, false);
        let model = build_sensors_tab_model(&ctx);
        assert!(model.total_visible_sensors >= 70);
        let _el = view(&ctx);
    }
}

// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Comprehensive unit & edge-case test suite for `pulse-config`:
//! - `cosmic-config` v1 schema & forward/backward RON compatibility
//! - 3-tier RGBA hex parser/serde, HSVA/HSLA color space math, `ColorResolver`
//! - WCAG 2.1 luminance, contrast ratios, and `auto_adjust_contrast` convergence
//! - 13 curated palettes, per-module overrides, and RON/JSON theme bundles
//! - Composable top-bar layout, 5 presets, slot width calculator, and minimal `required_poll_mask`

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use cosmic_config::{Config, CosmicConfigEntry};
use pulse_config::{
    APP_ID, AlertSeverity, AlertThreshold, AlertsConfig, BatteryPillConfig, CONFIG_VERSION,
    ClickBehavior, ColorResolver, ColorSpec, ContrastRating, CoretempMode, CpuPillConfig,
    CpuTempDisplay, D3SleepMode, DEFAULT_CLOSED_POLL_MS, DEFAULT_OPEN_POLL_MS,
    DEFAULT_SMART_CACHE_SECS, DeviceCapabilities, FanSensorPillConfig, FanSensorTarget, FontScale,
    GpuPillConfig, GpuSelector, HexColorError, LayoutPreset, MAX_ALERT_COOLDOWN_SECS, MAX_POLL_MS,
    MAX_RECENT_HEX_COLORS, MAX_SMART_CACHE_SECS, MAX_THEME_BUNDLE_BYTES, MIN_ALERT_COOLDOWN_SECS,
    MIN_POLL_MS, MIN_SMART_CACHE_SECS, MemoryDisplayMode, MemoryPillConfig, MetricThresholdInput,
    ModuleColorOverride, ModuleId, NetUnit, NetworkPillConfig, OUTER_CONTAINER_CHROME_PX,
    PILL_BORDER_ALLOWANCE_PX, PaletteId, PanelOrientation, PillContainerStyle, PillVisual,
    PollMask, PresetSwatch, PulseConfig, Rgba8, SensorId, SeparatorStyle, SizeStandard,
    StoragePillConfig, THEME_BUNDLE_SCHEMA_VERSION, TabId, TempUnit, ThemeBundle, ThemeBundleError,
    ThemeBundleFormat, ThemeConfig, ThemeContext, ThresholdMode, TopBarConfig, TopBarFitPlan,
    TopBarItem, UnitsConfig, WCAG_AA, WCAG_AAA, WCAG_LARGE_AA, auto_adjust_contrast,
    contrast_rating, contrast_ratio, estimate_slot_width_px, export_theme_bundle,
    fit_top_bar_to_budget, fit_top_bar_to_budget_with_cross, fit_top_bar_to_budget_with_visibility,
    import_theme_bundle, import_theme_bundle_auto, relative_luminance,
};
use pulse_telemetry::{
    BatterySnapshot, CoreSnapshot, CoreTempReading, DiskIoSnapshot, DiskKind, DrmGpuSnapshot,
    FanReading, GpuPowerState, GraphicsMode, HwmonChip, HwmonSensor, InterfaceKind,
    NetworkInterfaceSnapshot, NvidiaGpuSnapshot, PowerProfile, SensorKind, SmartHealthSnapshot,
    SystemSnapshot, ZramSnapshot,
};

// ============================================================================
// 1. cosmic-config v1 Persistence, RON Round-Trip & Forward-Compatibility
// ============================================================================

#[test]
fn app_id_and_config_version_match_contract() {
    assert_eq!(APP_ID, "io.github.fernandox7.CosmicExtAppletPulse");
    assert_eq!(CONFIG_VERSION, 1);
    assert_eq!(PulseConfig::VERSION, 1);
}

#[test]
fn pulse_config_defaults_and_clamping_bounds() {
    let def = PulseConfig::default();
    assert_eq!(
        def.click_behavior,
        ClickBehavior::JumpToTab(TabId::Overview)
    );
    assert_eq!(
        ClickBehavior::default(),
        ClickBehavior::JumpToTab(TabId::Overview)
    );
    assert_eq!(def.closed_poll_ms, DEFAULT_CLOSED_POLL_MS);
    assert_eq!(def.open_poll_ms, DEFAULT_OPEN_POLL_MS);
    assert_eq!(def.smart_cache_secs, DEFAULT_SMART_CACHE_SECS);
    assert!(def.rtd3_sleep_guard);
    assert!(!def.enable_gpu_fdinfo);
    assert_eq!(def.units.temp, TempUnit::Celsius);
    assert_eq!(def.units.size_standard, SizeStandard::Iec);
    assert_eq!(def.units.net, NetUnit::BytesPerSec);
    assert!(!def.alerts.desktop_notifications);
    assert_eq!(def.alerts.cooldown_secs, 60);

    let extremes_low = PulseConfig {
        closed_poll_ms: 1,
        open_poll_ms: 0,
        smart_cache_secs: 1,
        alerts: AlertsConfig {
            cooldown_secs: 0,
            ..AlertsConfig::default()
        },
        theme: ThemeConfig {
            min_contrast_ratio: f32::NAN,
            default_graph_fill_alpha: -1.0,
            ..ThemeConfig::default()
        },
        top_bar: TopBarConfig {
            pill_radius: f32::NEG_INFINITY,
            pill_padding: 0,
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };
    assert_eq!(extremes_low.effective_closed_poll_ms(), MIN_POLL_MS);
    assert_eq!(extremes_low.effective_open_poll_ms(), MIN_POLL_MS);
    assert_eq!(extremes_low.effective_poll_ms(false), MIN_POLL_MS);
    assert_eq!(extremes_low.effective_poll_ms(true), MIN_POLL_MS);
    assert_eq!(
        extremes_low.effective_smart_cache_secs(),
        MIN_SMART_CACHE_SECS
    );
    assert_eq!(
        extremes_low.alerts.effective_cooldown_secs(),
        MIN_ALERT_COOLDOWN_SECS
    );
    assert!((f64::from(extremes_low.theme.effective_min_contrast_ratio()) - WCAG_AA).abs() < 1e-4);
    assert!((extremes_low.theme.effective_default_graph_fill_alpha() - 0.0).abs() < 1e-6);
    assert!((extremes_low.top_bar.effective_pill_radius() - 8.0).abs() < 1e-6);

    let extremes_high = PulseConfig {
        closed_poll_ms: 999_999,
        open_poll_ms: 999_999,
        smart_cache_secs: 999_999,
        alerts: AlertsConfig {
            cooldown_secs: 999_999,
            ..AlertsConfig::default()
        },
        theme: ThemeConfig {
            min_contrast_ratio: 100.0,
            default_graph_fill_alpha: 5.0,
            ..ThemeConfig::default()
        },
        top_bar: TopBarConfig {
            pill_radius: 100.0,
            pill_padding: 250,
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };
    assert_eq!(extremes_high.effective_closed_poll_ms(), MAX_POLL_MS);
    assert_eq!(extremes_high.effective_open_poll_ms(), MAX_POLL_MS);
    assert_eq!(
        extremes_high.effective_smart_cache_secs(),
        MAX_SMART_CACHE_SECS
    );
    assert_eq!(
        extremes_high.alerts.effective_cooldown_secs(),
        MAX_ALERT_COOLDOWN_SECS
    );
    assert!((extremes_high.theme.effective_min_contrast_ratio() - 21.0).abs() < 1e-6);
    assert!((extremes_high.theme.effective_default_graph_fill_alpha() - 1.0).abs() < 1e-6);
    assert!((extremes_high.top_bar.effective_pill_radius() - 24.0).abs() < 1e-6);
    assert_eq!(extremes_high.top_bar.effective_pill_padding(), 24);
}

fn build_full_test_top_bar() -> TopBarConfig {
    TopBarConfig {
        items: vec![
            TopBarItem::Cpu(CpuPillConfig {
                enabled: true,
                show_icon: true,
                label: Some(String::from("CPU")),
                show_usage: true,
                temp_mode: CpuTempDisplay::MaxCore,
                show_freq: true,
                show_load: true,
                visual: PillVisual::PerCoreMiniBars,
                stacked_two_line: true,
                decimal_places: 1,
            }),
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Gpu(GpuPillConfig {
                selector: GpuSelector::Both,
                d3_sleep_mode: D3SleepMode::ShowIgpu,
                show_vram: true,
                show_power: true,
                show_freq: true,
                ..GpuPillConfig::default()
            }),
            TopBarItem::Separator(SeparatorStyle::Dot),
            TopBarItem::FanSensor(FanSensorPillConfig {
                target: FanSensorTarget::SpecificSensor(String::from("spd5118/10-0050/temp1")),
                show_pwm_percent: true,
                hide_when_zero: true,
                ..FanSensorPillConfig::default()
            }),
            TopBarItem::Separator(SeparatorStyle::Gap),
            TopBarItem::Network(NetworkPillConfig {
                show_down: true,
                show_up: false,
                stacked_two_line: false,
                auto_hide_below_kbs: Some(12.5),
                nic_filter: Some(String::from("wlp0s20f3")),
                show_wifi_signal: true,
                ..NetworkPillConfig::default()
            }),
            TopBarItem::Battery(BatteryPillConfig {
                show_time_remaining: true,
                hide_when_full_on_ac: true,
                ..BatteryPillConfig::default()
            }),
        ],
        container_style: PillContainerStyle::Individual,
        pill_radius: 12.0,
        pill_padding: 8,
        font_scale: FontScale::Large,
        recent_hex_colors: vec![
            Rgba8::rgb(0xFF, 0x00, 0xAA),
            Rgba8::new(0x11, 0x22, 0x33, 0x80),
        ],
    }
}

fn build_full_test_config() -> PulseConfig {
    let mut sensor_aliases = BTreeMap::new();
    sensor_aliases.insert(
        String::from("spd5118/10-0050/temp1"),
        String::from("DDR5 DIMM A"),
    );

    let mut hidden_sensors = BTreeSet::new();
    hidden_sensors.insert(String::from("iwlwifi_1/virtual/temp1"));

    let mut hidden_nics = BTreeSet::new();
    hidden_nics.insert(String::from("docker0"));

    let mut module_overrides = BTreeMap::new();
    module_overrides.insert(
        ModuleId::Cpu,
        ModuleColorOverride {
            icon: Some(ColorSpec::SystemAccent),
            primary_text: Some(ColorSpec::CustomHex(Rgba8::from_hex("#94EBEB").unwrap())),
            secondary_text: Some(ColorSpec::Preset(PresetSwatch::SecondaryText)),
            graph_stroke: Some(ColorSpec::Threshold {
                normal: Rgba8::rgb(0x34, 0xD3, 0x99),
                warn: Rgba8::rgb(0xFB, 0xBF, 0x24),
                critical: Rgba8::rgb(0xF8, 0x71, 0x71),
                mode: ThresholdMode::SmoothGradient,
            }),
            graph_fill_alpha: Some(0.35),
            pill_bg: Some(ColorSpec::CustomHex(Rgba8::new(0x1E, 0x1E, 0x2E, 0xC0))),
            pill_border: Some(ColorSpec::Preset(PresetSwatch::Border)),
            warn: Some(ColorSpec::CustomHex(Rgba8::rgb(0xFF, 0xAA, 0x00))),
            critical: Some(ColorSpec::CustomHex(Rgba8::rgb(0xFF, 0x22, 0x44))),
        },
    );

    PulseConfig {
        click_behavior: ClickBehavior::JumpToTab(TabId::Sensors),
        system_monitor_command: Some(String::from("htop")),
        closed_poll_ms: 2_500,
        open_poll_ms: 750,
        smart_cache_secs: 120,
        rtd3_sleep_guard: true,
        enable_gpu_fdinfo: true,
        units: UnitsConfig {
            temp: TempUnit::Fahrenheit,
            size_standard: SizeStandard::Si,
            net: NetUnit::BitsPerSec,
        },
        sensor_aliases,
        hidden_sensors,
        hidden_nics,
        show_virtual_nics: true,
        show_vpn_nics: false,
        alerts: AlertsConfig {
            desktop_notifications: true,
            cooldown_secs: 180,
            cpu_temp_c: AlertThreshold::new(70.0, 88.0, true),
            ..AlertsConfig::default()
        },
        theme: ThemeConfig {
            palette: PaletteId::CatppuccinMocha,
            contrast_guard_enabled: true,
            min_contrast_ratio: 5.0,
            default_graph_fill_alpha: 0.28,
            global_override: ModuleColorOverride {
                pill_border: Some(ColorSpec::SystemAccent),
                ..ModuleColorOverride::default()
            },
            module_overrides,
        },
        top_bar: build_full_test_top_bar(),
    }
}

#[test]
fn pulse_config_full_ron_round_trip() {
    let mut cfg = build_full_test_config();

    let compact_ron = cfg.to_ron_string().expect("compact RON should serialize");
    assert!(compact_ron.contains("\"#FF00AA\""));
    assert!(compact_ron.contains("\"#11223380\""));

    let decoded = PulseConfig::from_ron_str(&compact_ron).expect("compact RON should deserialize");
    assert_eq!(cfg, decoded);

    let pretty_ron = cfg.to_ron_pretty().expect("pretty RON should serialize");
    let decoded_pretty =
        PulseConfig::from_ron_str(&pretty_ron).expect("pretty RON should deserialize");
    assert_eq!(cfg, decoded_pretty);

    // Sensor alias & hidden sensor resolution helpers
    let dimm_id = SensorId {
        chip_name: String::from("spd5118"),
        device_id: String::from("10-0050"),
        kind: SensorKind::Temperature,
        channel: 1,
    };
    assert_eq!(
        cfg.resolve_sensor_id_label(&dimm_id, "temp1"),
        "DDR5 DIMM A"
    );
    assert!(!cfg.is_sensor_id_hidden(&dimm_id));
    assert!(cfg.is_sensor_hidden("iwlwifi_1/virtual/temp1"));

    // Blank alias falls back cleanly to hardware label.
    cfg.sensor_aliases
        .insert(String::from("nvme/nvme0/temp1"), String::from("   "));
    assert_eq!(
        cfg.resolve_sensor_label("nvme/nvme0/temp1", "Composite"),
        "Composite"
    );
}

#[test]
fn cosmic_config_individual_field_ron_round_trip() {
    // Mirrors cosmic-config v1 storing each PulseConfig top-level field in its own RON file.
    let cfg = build_full_test_config();
    assert_eq!(
        ron::from_str::<ClickBehavior>(&ron::to_string(&cfg.click_behavior).unwrap()).unwrap(),
        cfg.click_behavior
    );
    assert_eq!(
        ron::from_str::<ClickBehavior>("OpenOverview").unwrap(),
        ClickBehavior::OpenOverview
    );
    assert_eq!(
        ron::from_str::<UnitsConfig>(&ron::to_string(&cfg.units).unwrap()).unwrap(),
        cfg.units
    );
    assert_eq!(
        ron::from_str::<AlertsConfig>(&ron::to_string(&cfg.alerts).unwrap()).unwrap(),
        cfg.alerts
    );
    assert_eq!(
        ron::from_str::<ThemeConfig>(&ron::to_string(&cfg.theme).unwrap()).unwrap(),
        cfg.theme
    );
    assert_eq!(
        ron::from_str::<TopBarConfig>(&ron::to_string(&cfg.top_bar).unwrap()).unwrap(),
        cfg.top_bar
    );
}

#[test]
fn ron_partial_missing_and_future_fields_forward_compatibility() {
    // 1. Completely empty RON struct resolves cleanly to Default.
    let from_empty = PulseConfig::from_ron_str("()").expect("empty RON should default cleanly");
    assert_eq!(from_empty, PulseConfig::default());

    // 2. Partial top-level and nested structs fill missing fields with defaults.
    let partial_ron = r##"
    (
        closed_poll_ms: 3500,
        units: (
            temp: Fahrenheit,
        ),
        theme: (
            palette: NordFrost,
            global_override: (
                icon: Some(CustomHex("#f0a")),
            ),
        ),
        top_bar: (
            items: [
                Cpu((
                    show_freq: true,
                )),
                Network((
                    show_up: false,
                )),
            ],
            recent_hex_colors: [
                "#f0a", "#f0a", "#111", "#222", "#333", "#444", "#555", "#666", "#777", "#888",
            ],
        ),
    )
    "##;
    let partial = PulseConfig::from_ron_str(partial_ron).expect("partial RON should deserialize");
    assert_eq!(partial.closed_poll_ms, 3_500);
    assert_eq!(partial.open_poll_ms, DEFAULT_OPEN_POLL_MS);
    assert_eq!(partial.units.temp, TempUnit::Fahrenheit);
    assert_eq!(partial.units.size_standard, SizeStandard::Iec);
    assert_eq!(partial.theme.palette, PaletteId::NordFrost);
    assert_eq!(
        partial.theme.global_override.icon,
        Some(ColorSpec::CustomHex(Rgba8::rgb(0xFF, 0x00, 0xAA)))
    );
    assert_eq!(partial.top_bar.items.len(), 2);
    if let TopBarItem::Cpu(ref cpu) = partial.top_bar.items[0] {
        assert!(cpu.show_freq);
        assert!(cpu.show_usage); // defaulted
        assert_eq!(cpu.temp_mode, CpuTempDisplay::Package); // defaulted
    } else {
        panic!("expected Cpu item");
    }
    // Untrusted RON with duplicates and >8 colors is normalized on load!
    assert_eq!(
        partial.top_bar.recent_hex_colors.len(),
        MAX_RECENT_HEX_COLORS
    );
    assert_eq!(
        partial.top_bar.recent_hex_colors[0],
        Rgba8::rgb(0xFF, 0x00, 0xAA)
    );
    assert_eq!(
        partial.top_bar.recent_hex_colors[1],
        Rgba8::rgb(0x11, 0x11, 0x11)
    );

    // 3. Forward compatibility: newer v1.x RON carrying unknown future fields is accepted.
    let future_ron = r#"
    (
        closed_poll_ms: 1500,
        future_v2_experimental: true,
        units: (
            temp: Celsius,
            future_pressure_unit: "hPa",
        ),
        alerts: (
            cooldown_secs: 45,
            future_sound_effect: Some("chime.ogg"),
        ),
    )
    "#;
    let future = PulseConfig::from_ron_str(future_ron)
        .expect("RON with unknown future fields should parse cleanly");
    assert_eq!(future.closed_poll_ms, 1_500);
    assert_eq!(future.alerts.cooldown_secs, 45);
}

#[test]
fn units_and_alert_evaluation_edge_cases() {
    assert_eq!(TempUnit::Celsius.format_celsius(42.5, 1), "42.5 °C");
    assert_eq!(TempUnit::Celsius.format_celsius(42.5, 0), "42 °C");
    assert_eq!(TempUnit::Fahrenheit.format_celsius(0.0, 1), "32.0 °F");
    assert_eq!(TempUnit::Fahrenheit.format_celsius(100.0, 1), "212.0 °F");

    assert_eq!(SizeStandard::Iec.format_bytes(512, 1), "512 B");
    assert_eq!(SizeStandard::Iec.format_bytes(1024 * 1024, 1), "1.0 MiB");
    assert_eq!(SizeStandard::Si.format_bytes(1_000_000, 1), "1.0 MB");

    assert_eq!(
        NetUnit::BytesPerSec.format_rate(1_048_576.0, SizeStandard::Iec, 1),
        "1.0 MiB/s"
    );
    assert_eq!(
        NetUnit::BitsPerSec.format_rate(125_000.0, SizeStandard::Si, 1),
        "1.0 Mbps"
    );
    assert_eq!(
        NetUnit::AutoCompact.format_rate(2_500_000.0, SizeStandard::Si, 1),
        "2.5M"
    );
    assert_eq!(
        NetUnit::BytesPerSec.format_rate(f64::NAN, SizeStandard::Iec, 1),
        "0 B/s"
    );
    assert_eq!(
        NetUnit::BitsPerSec.format_rate(-42.0, SizeStandard::Si, 1),
        "0 bps"
    );

    let high_rule = AlertThreshold::new(75.0, 90.0, true);
    assert_eq!(high_rule.evaluate_high(50.0), AlertSeverity::Normal);
    assert_eq!(high_rule.evaluate_high(75.0), AlertSeverity::Warn);
    assert_eq!(high_rule.evaluate_high(90.0), AlertSeverity::Critical);
    assert_eq!(high_rule.evaluate_high(f32::NAN), AlertSeverity::Normal);

    let low_rule = AlertThreshold::new(20.0, 10.0, true);
    assert_eq!(low_rule.evaluate_low(50.0), AlertSeverity::Normal);
    assert_eq!(low_rule.evaluate_low(20.0), AlertSeverity::Warn);
    assert_eq!(low_rule.evaluate_low(10.0), AlertSeverity::Critical);
    assert_eq!(low_rule.evaluate_low(f32::NAN), AlertSeverity::Normal);
}

// ============================================================================
// 2. Hex Parser, Serde, HSVA/HSLA Math & ColorResolver
// ============================================================================

#[test]
fn hex_parser_accepts_all_valid_forms_and_rejects_invalid_strings() {
    // Required edge cases from spec
    assert_eq!(
        Rgba8::from_hex("#f0a"),
        Ok(Rgba8::new(0xFF, 0x00, 0xAA, 0xFF))
    );
    assert_eq!(
        Rgba8::from_hex("#f0a8"),
        Ok(Rgba8::new(0xFF, 0x00, 0xAA, 0x88))
    );
    assert_eq!(
        Rgba8::from_hex("ff00aa"),
        Ok(Rgba8::new(0xFF, 0x00, 0xAA, 0xFF))
    );
    assert_eq!(
        Rgba8::from_hex("#FF00AA80"),
        Ok(Rgba8::new(0xFF, 0x00, 0xAA, 0x80))
    );
    assert_eq!(
        Rgba8::from_hex("aBc"),
        Ok(Rgba8::new(0xAA, 0xBB, 0xCC, 0xFF))
    );
    assert_eq!(
        Rgba8::from_hex("aBcD"),
        Ok(Rgba8::new(0xAA, 0xBB, 0xCC, 0xDD))
    );
    assert_eq!(
        "01234567".parse::<Rgba8>(),
        Ok(Rgba8::new(0x01, 0x23, 0x45, 0x67))
    );

    // Hex formatting: 6-digit when opaque, 8-digit when alpha != 255
    assert_eq!(Rgba8::rgb(0xFF, 0x00, 0xAA).to_hex_string(), "#FF00AA");
    assert_eq!(
        Rgba8::new(0xFF, 0x00, 0xAA, 0x80).to_hex_string(),
        "#FF00AA80"
    );
    assert_eq!(Rgba8::TRANSPARENT.to_hex_string(), "#00000000");

    // Serde RON hex representation
    let opaque_ron = ron::to_string(&Rgba8::rgb(0x12, 0xAB, 0xEF)).unwrap();
    assert_eq!(opaque_ron, "\"#12ABEF\"");
    let alpha_ron = ron::to_string(&Rgba8::new(0x12, 0xAB, 0xEF, 0x7F)).unwrap();
    assert_eq!(alpha_ron, "\"#12ABEF7F\"");
    assert_eq!(
        ron::from_str::<Rgba8>("\"#f0a8\"").unwrap(),
        Rgba8::new(0xFF, 0x00, 0xAA, 0x88)
    );

    // Strict rejections
    assert_eq!(Rgba8::from_hex(""), Err(HexColorError::Empty));
    assert_eq!(Rgba8::from_hex("#"), Err(HexColorError::Empty));
    assert_eq!(
        Rgba8::from_hex("##ff00aa"),
        Err(HexColorError::UnexpectedPrefix)
    );
    assert_eq!(
        Rgba8::from_hex(" #ff00aa"),
        Err(HexColorError::UnexpectedPrefix)
    );
    assert_eq!(
        Rgba8::from_hex("#ff00aa "),
        Err(HexColorError::UnexpectedPrefix)
    );
    assert_eq!(
        Rgba8::from_hex("#ff 0aa"),
        Err(HexColorError::UnexpectedPrefix)
    );

    for bad_len in ["#1", "#12", "#12345", "#1234567", "#123456789", "12345"] {
        assert!(
            matches!(
                Rgba8::from_hex(bad_len),
                Err(HexColorError::InvalidLength { .. })
            ),
            "expected InvalidLength for {bad_len:?}"
        );
    }

    for bad_digit in ["#gggggg", "#12345z", "#f0g", "123g", "#ab🔥", "rgb(1,2,3)"] {
        assert!(
            Rgba8::from_hex(bad_digit).is_err(),
            "expected error for {bad_digit:?}"
        );
    }
}

#[test]
fn hsva_hsla_and_rgba_f32_conversions_round_trip() {
    // Primary hues
    let (h_red, s_red, v_red, a_red) = Rgba8::rgb(255, 0, 0).to_hsva();
    assert!(
        (h_red - 0.0).abs() < 1e-3
            && (s_red - 1.0).abs() < 1e-3
            && (v_red - 1.0).abs() < 1e-3
            && (a_red - 1.0).abs() < 1e-3
    );

    let (h_green, _, l_green, _) = Rgba8::rgb(0, 255, 0).to_hsla();
    assert!((h_green - 120.0).abs() < 1e-3 && (l_green - 0.5).abs() < 1e-3);

    let (h_blue, _, _, _) = Rgba8::rgb(0, 0, 255).to_hsla();
    assert!((h_blue - 240.0).abs() < 1e-3);

    // Hue wrap-around & NaN safety
    assert_eq!(
        Rgba8::from_hsva(-60.0, 1.0, 1.0, 1.0),
        Rgba8::rgb(255, 0, 255)
    );
    assert_eq!(
        Rgba8::from_hsla(420.0, 1.0, 0.5, 1.0),
        Rgba8::rgb(255, 255, 0)
    );
    assert_eq!(
        Rgba8::from_hsla(f32::NAN, 0.0, 0.0, f32::NAN),
        Rgba8::TRANSPARENT
    );

    // Sampled 4096-point RGB cube round-trip for RGBA f32, HSVA, and HSLA
    for r in (0..=255).step_by(17) {
        for g in (0..=255).step_by(17) {
            for b in (0..=255).step_by(17) {
                let c = Rgba8::new(r, g, b, 0xCC);
                assert_eq!(Rgba8::from_rgba_f32(c.to_rgba_f32()), c);

                let (hh, ss, vv, aa) = c.to_hsva();
                let roundtrip_hsva = Rgba8::from_hsva(hh, ss, vv, aa);
                assert!(c.r.abs_diff(roundtrip_hsva.r) <= 1);
                assert!(c.g.abs_diff(roundtrip_hsva.g) <= 1);
                assert!(c.b.abs_diff(roundtrip_hsva.b) <= 1);
                assert_eq!(c.a, roundtrip_hsva.a);

                let (hl, sl, ll, al) = c.to_hsla();
                let converted_lightness = Rgba8::from_hsla(hl, sl, ll, al);
                assert!(c.r.abs_diff(converted_lightness.r) <= 1);
                assert!(c.g.abs_diff(converted_lightness.g) <= 1);
                assert!(c.b.abs_diff(converted_lightness.b) <= 1);
                assert_eq!(c.a, converted_lightness.a);
            }
        }
    }
}

#[test]
fn color_resolver_handles_static_specs_and_step_thresholds() {
    let ctx = ThemeContext {
        accent: Rgba8::rgb(0x11, 0xCC, 0xBB),
        on_bg: Rgba8::rgb(0xEE, 0xEE, 0xEE),
        bg_base: Rgba8::rgb(0x18, 0x18, 0x18),
        is_dark: true,
    };
    let resolver = ColorResolver::new(ctx, PaletteId::CatppuccinMocha);

    assert_eq!(resolver.resolve(&ColorSpec::SystemAccent, None), ctx.accent);
    assert_eq!(resolver.resolve(&ColorSpec::SystemText, None), ctx.on_bg);
    assert_eq!(
        resolver.resolve(&ColorSpec::Preset(PresetSwatch::Cpu), None),
        Rgba8::rgb(0x89, 0xB4, 0xFA)
    );
    let custom = Rgba8::new(0xAA, 0x55, 0x22, 0xEE);
    assert_eq!(
        resolver.resolve(&ColorSpec::CustomHex(custom), None),
        custom
    );

    let normal = Rgba8::rgb(0x00, 0xFF, 0x00);
    let warn = Rgba8::rgb(0xFF, 0xFF, 0x00);
    let critical = Rgba8::rgb(0xFF, 0x00, 0x00);
    let step_spec = ColorSpec::Threshold {
        normal,
        warn,
        critical,
        mode: ThresholdMode::Step,
    };

    assert_eq!(resolver.resolve(&step_spec, None), normal);
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(60.0, 75.0, 90.0))
        ),
        normal
    );
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(75.0, 75.0, 90.0))
        ),
        warn
    );
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(90.0, 75.0, 90.0))
        ),
        critical
    );
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(f32::NAN, 75.0, 90.0))
        ),
        normal
    );
}

#[test]
fn color_resolver_handles_smooth_gradient_and_degenerate_thresholds() {
    let resolver = ColorResolver::new(ThemeContext::cosmic_dark(), PaletteId::SystemNative);
    let normal = Rgba8::rgb(0x00, 0xFF, 0x00);
    let warn = Rgba8::rgb(0xFF, 0xFF, 0x00);
    let critical = Rgba8::rgb(0xFF, 0x00, 0x00);

    // warn=75, crit=90 => span=15 => ramp_start=60
    let grad_spec = ColorSpec::Threshold {
        normal,
        warn,
        critical,
        mode: ThresholdMode::SmoothGradient,
    };
    assert_eq!(
        resolver.resolve(
            &grad_spec,
            Some(MetricThresholdInput::new(40.0, 75.0, 90.0))
        ),
        normal
    );
    let mid_normal_warn = resolver.resolve(
        &grad_spec,
        Some(MetricThresholdInput::new(67.5, 75.0, 90.0)),
    );
    assert!(mid_normal_warn.r.abs_diff(128) <= 1);
    assert_eq!(mid_normal_warn.g, 255);
    assert_eq!(mid_normal_warn.b, 0);

    assert_eq!(
        resolver.resolve(
            &grad_spec,
            Some(MetricThresholdInput::new(75.0, 75.0, 90.0))
        ),
        warn
    );
    let mid_warn_crit = resolver.resolve(
        &grad_spec,
        Some(MetricThresholdInput::new(82.5, 75.0, 90.0)),
    );
    assert_eq!(mid_warn_crit.r, 255);
    assert!(mid_warn_crit.g.abs_diff(128) <= 1);
    assert_eq!(mid_warn_crit.b, 0);

    assert_eq!(
        resolver.resolve(
            &grad_spec,
            Some(MetricThresholdInput::new(95.0, 75.0, 90.0))
        ),
        critical
    );

    // Degenerate critical <= warn handled without division by zero.
    assert_eq!(
        resolver.resolve(
            &grad_spec,
            Some(MetricThresholdInput::new(80.0, 80.0, 80.0))
        ),
        critical
    );
}

// ============================================================================
// 3. WCAG 2.1 Contrast Math & auto_adjust_contrast Convergence
// ============================================================================

#[test]
fn wcag_luminance_contrast_ratio_and_ratings_are_exact() {
    assert!((relative_luminance(Rgba8::BLACK) - 0.0).abs() < 1e-12);
    assert!((relative_luminance(Rgba8::WHITE) - 1.0).abs() < 1e-12);

    let bw = contrast_ratio(Rgba8::BLACK, Rgba8::WHITE);
    let wb = contrast_ratio(Rgba8::WHITE, Rgba8::BLACK);
    assert!((bw - 21.0).abs() < 1e-9);
    assert!((wb - 21.0).abs() < 1e-9);
    assert!(
        (contrast_ratio(Rgba8::rgb(100, 140, 200), Rgba8::rgb(100, 140, 200)) - 1.0).abs() < 1e-9
    );

    // Classic W3C WCAG 2.1 reference grays on pure white (#FFFFFF):
    // #595959 -> 7.00:1 (AAA)
    // #767676 -> 4.54:1 (AA)
    // #777777 -> 4.48:1 (LargeAA)
    // #949494 -> 3.03:1 (LargeAA)
    // #AAAAAA -> 2.32:1 (Low)
    assert_eq!(
        contrast_rating(Rgba8::from_hex("#595959").unwrap(), Rgba8::WHITE),
        ContrastRating::AAA
    );
    assert_eq!(
        contrast_rating(Rgba8::from_hex("#767676").unwrap(), Rgba8::WHITE),
        ContrastRating::AA
    );
    assert_eq!(
        contrast_rating(Rgba8::from_hex("#777777").unwrap(), Rgba8::WHITE),
        ContrastRating::LargeAA
    );
    assert_eq!(
        contrast_rating(Rgba8::from_hex("#949494").unwrap(), Rgba8::WHITE),
        ContrastRating::LargeAA
    );
    assert_eq!(
        contrast_rating(Rgba8::from_hex("#AAAAAA").unwrap(), Rgba8::WHITE),
        ContrastRating::Low
    );

    // Rating boundary helpers
    assert_eq!(ContrastRating::from_ratio(7.0), ContrastRating::AAA);
    assert_eq!(ContrastRating::from_ratio(4.5), ContrastRating::AA);
    assert_eq!(ContrastRating::from_ratio(3.0), ContrastRating::LargeAA);
    assert_eq!(ContrastRating::from_ratio(2.99), ContrastRating::Low);
    assert_eq!(ContrastRating::from_ratio(f64::NAN), ContrastRating::Low);

    // Semi-transparent foreground composited over bg reduces contrast as expected
    let translucent_white = Rgba8::new(255, 255, 255, 128);
    let r = contrast_ratio(translucent_white, Rgba8::BLACK);
    assert!(
        r > 4.0 && r < 7.0,
        "expected mid contrast for 50% white on black, got {r}"
    );
}

#[test]
fn auto_adjust_contrast_converges_and_preserves_hue() {
    let dark_bg = Rgba8::rgb(0x1B, 0x1B, 0x1B);
    let light_bg = Rgba8::rgb(0xF5, 0xF5, 0xF5);

    // Already passing color stays untouched.
    let bright_cyan = Rgba8::rgb(0x94, 0xEB, 0xEB);
    assert_eq!(
        auto_adjust_contrast(bright_cyan, dark_bg, WCAG_AA),
        bright_cyan
    );

    // Low-contrast chromatic foregrounds on dark background converge to AA and AAA while preserving hue.
    let dark_test_colors = [
        Rgba8::rgb(0x28, 0x35, 0x88), // dark blue
        Rgba8::rgb(0x66, 0x1E, 0x24), // dark crimson
        Rgba8::rgb(0x18, 0x52, 0x38), // dark emerald
        Rgba8::rgb(0x52, 0x24, 0x6E), // dark violet
    ];
    for fg in dark_test_colors {
        let (orig_h, _, _, _) = fg.to_hsla();
        for target in [WCAG_LARGE_AA, WCAG_AA, WCAG_AAA] {
            let adjusted = auto_adjust_contrast(fg, dark_bg, target);
            let ratio = contrast_ratio(adjusted, dark_bg);
            assert!(
                ratio >= target,
                "expected contrast >= {target} for {fg} on dark bg, got {ratio} ({adjusted})"
            );
            let (new_h, new_s, _, _) = adjusted.to_hsla();
            if new_s > 0.05 {
                let hue_diff = (orig_h - new_h).abs().min(360.0 - (orig_h - new_h).abs());
                assert!(
                    hue_diff <= 3.0,
                    "hue drifted too far for {fg} -> {adjusted}: {orig_h}° vs {new_h}°"
                );
            }
        }
    }

    // Low-contrast chromatic foregrounds on light background darken to meet AA while preserving hue.
    let light_test_colors = [
        Rgba8::rgb(0xF5, 0xD7, 0x42), // bright yellow
        Rgba8::rgb(0x99, 0xE6, 0xFF), // sky cyan
        Rgba8::rgb(0xFF, 0xB3, 0xC6), // pastel pink
    ];
    for fg in light_test_colors {
        let (orig_h, _, _, _) = fg.to_hsla();
        let adjusted = auto_adjust_contrast(fg, light_bg, WCAG_AA);
        let ratio = contrast_ratio(adjusted, light_bg);
        assert!(
            ratio >= WCAG_AA,
            "expected contrast >= 4.5 for {fg} on light bg, got {ratio} ({adjusted})"
        );
        let (new_h, new_s, _, _) = adjusted.to_hsla();
        if new_s > 0.05 {
            let hue_diff = (orig_h - new_h).abs().min(360.0 - (orig_h - new_h).abs());
            assert!(
                hue_diff <= 3.0,
                "hue drifted too far for {fg} -> {adjusted}: {orig_h}° vs {new_h}°"
            );
        }
    }

    // Low-alpha foreground still converges by raising alpha minimally when lightness alone cannot reach target.
    let ghost_fg = Rgba8::new(0x40, 0x50, 0x80, 0x40);
    let adjusted_ghost = auto_adjust_contrast(ghost_fg, dark_bg, WCAG_AA);
    assert!(contrast_ratio(adjusted_ghost, dark_bg) >= WCAG_AA);

    // Mathematically impossible target (7:1 on mid-gray #808080 where max contrast is ~5.28)
    // gracefully returns maximal contrast extreme (BLACK or WHITE) without panicking.
    let mid_gray = Rgba8::rgb(0x80, 0x80, 0x80);
    let best_possible = auto_adjust_contrast(mid_gray, mid_gray, WCAG_AAA);
    assert!(best_possible == Rgba8::BLACK || best_possible == Rgba8::WHITE);
    assert!(contrast_ratio(best_possible, mid_gray) > 3.9);
}

// ============================================================================
// 4. 13 Curated Palettes, 3-Tier Cascade & Shareable Theme Bundles
// ============================================================================

#[test]
fn all_13_curated_palettes_are_unique_and_adaptive() {
    assert_eq!(PaletteId::ALL.len(), 13);

    let mut names = BTreeSet::new();
    let mut slugs = BTreeSet::new();
    let dark_ctx = ThemeContext::cosmic_dark();
    let light_ctx = ThemeContext::cosmic_light();

    for palette in PaletteId::ALL {
        assert!(
            names.insert(palette.display_name()),
            "duplicate display name: {}",
            palette.display_name()
        );
        assert!(
            slugs.insert(palette.slug()),
            "duplicate slug: {}",
            palette.slug()
        );
        assert_eq!(PaletteId::from_slug(palette.slug()), Some(palette));

        // Every palette resolves without panicking under both dark and light COSMIC themes.
        let def_dark = palette.resolve(dark_ctx);
        let def_light = palette.resolve(light_ctx);
        assert!(
            contrast_ratio(
                def_dark.primary_text,
                def_dark.surface.alpha_blend_over(dark_ctx.bg_base)
            ) >= 3.0
        );
        assert!(
            contrast_ratio(
                def_light.primary_text,
                def_light.surface.alpha_blend_over(light_ctx.bg_base)
            ) >= 3.0
        );
    }

    // Dynamic adaptive palettes respond to ThemeContext changes.
    let custom_ctx = ThemeContext {
        accent: Rgba8::rgb(0xFF, 0x66, 0x00),
        on_bg: Rgba8::rgb(0xFA, 0xFA, 0xFA),
        bg_base: Rgba8::rgb(0x10, 0x10, 0x10),
        is_dark: true,
    };
    let native = PaletteId::SystemNative.resolve(custom_ctx);
    assert_eq!(native.accent, custom_ctx.accent);
    assert_eq!(native.primary_text, custom_ctx.on_bg);
    assert_ne!(
        PaletteId::Solarized.resolve(dark_ctx).surface,
        PaletteId::Solarized.resolve(light_ctx).surface
    );
    assert_ne!(
        PaletteId::Monochrome.resolve(dark_ctx).primary_text,
        PaletteId::Monochrome.resolve(light_ctx).primary_text
    );
}

#[test]
fn three_tier_module_override_cascade_and_contrast_guard() {
    let dark_ctx = ThemeContext::cosmic_dark();
    let mut theme_cfg = ThemeConfig {
        palette: PaletteId::NordFrost,
        contrast_guard_enabled: true,
        min_contrast_ratio: 4.5,
        default_graph_fill_alpha: 0.25,
        global_override: ModuleColorOverride {
            // Tier 2: deliberately unreadable dark text on dark pill surface
            primary_text: Some(ColorSpec::CustomHex(Rgba8::rgb(0x2E, 0x34, 0x40))),
            graph_fill_alpha: Some(0.40),
            ..ModuleColorOverride::default()
        },
        module_overrides: BTreeMap::new(),
    };
    // Tier 3: CPU overrides icon and alpha specifically
    theme_cfg.module_overrides.insert(
        ModuleId::Cpu,
        ModuleColorOverride {
            icon: Some(ColorSpec::CustomHex(Rgba8::rgb(0xFF, 0x88, 0x00))),
            graph_fill_alpha: Some(0.60),
            ..ModuleColorOverride::default()
        },
    );

    let resolver = ColorResolver::new(dark_ctx, theme_cfg.palette);
    let cpu_colors = resolver.resolve_module(ModuleId::Cpu, &theme_cfg, None);
    let mem_colors = resolver.resolve_module(ModuleId::Memory, &theme_cfg, None);

    // Tier 3 beats Tier 2 for CPU alpha; Memory inherits Tier 2 alpha.
    assert!((cpu_colors.graph_fill_alpha - 0.60).abs() < 1e-6);
    assert!((mem_colors.graph_fill_alpha - 0.40).abs() < 1e-6);

    // WCAG Contrast Guard upgraded the unreadable Tier-2 primary_text automatically!
    assert!(cpu_colors.primary_contrast_ratio >= WCAG_AA);
    assert!(cpu_colors.primary_contrast_rating >= ContrastRating::AA);

    // Turning off contrast_guard leaves raw override intact.
    theme_cfg.contrast_guard_enabled = false;
    let raw_cpu = resolver.resolve_module(ModuleId::Cpu, &theme_cfg, None);
    assert_eq!(raw_cpu.primary_text, Rgba8::rgb(0x2E, 0x34, 0x40));
    assert_eq!(raw_cpu.primary_contrast_rating, ContrastRating::Low);
}

fn sample_theme_bundle() -> (ThemeConfig, ThemeBundle) {
    let mut theme_cfg = ThemeConfig {
        palette: PaletteId::TokyoNight,
        contrast_guard_enabled: true,
        min_contrast_ratio: 4.5,
        default_graph_fill_alpha: 0.22,
        global_override: ModuleColorOverride {
            pill_bg: Some(ColorSpec::CustomHex(Rgba8::new(0x1A, 0x1B, 0x26, 0xD8))),
            pill_border: Some(ColorSpec::SystemAccent),
            secondary_text: Some(ColorSpec::SystemText),
            ..ModuleColorOverride::default()
        },
        module_overrides: BTreeMap::new(),
    };
    theme_cfg.module_overrides.insert(
        ModuleId::Gpu,
        ModuleColorOverride {
            icon: Some(ColorSpec::Preset(PresetSwatch::Gpu)),
            graph_stroke: Some(ColorSpec::Threshold {
                normal: Rgba8::rgb(0x73, 0xDA, 0xCA),
                warn: Rgba8::rgb(0xE0, 0xAF, 0x68),
                critical: Rgba8::rgb(0xF7, 0x76, 0x8E),
                mode: ThresholdMode::SmoothGradient,
            }),
            graph_fill_alpha: Some(0.35),
            ..ModuleColorOverride::default()
        },
    );
    theme_cfg.module_overrides.insert(
        ModuleId::Cpu,
        ModuleColorOverride {
            primary_text: Some(ColorSpec::CustomHex(Rgba8::rgb(0xC0, 0xCA, 0xF5))),
            ..ModuleColorOverride::default()
        },
    );

    let bundle = ThemeBundle::from_theme_config(
        "Tokyo Telemetry Pro",
        Some(String::from("Fernando Ramirez")),
        &theme_cfg,
    );
    (theme_cfg, bundle)
}

#[test]
fn shareable_theme_bundle_ron_and_json_round_trip_and_determinism() {
    let (theme_cfg, bundle) = sample_theme_bundle();

    // 1. RON export/import round-trip & determinism
    let ron_a = export_theme_bundle(&bundle, ThemeBundleFormat::Ron).expect("RON export");
    let ron_b = export_theme_bundle(&bundle, ThemeBundleFormat::Ron).expect("RON export 2");
    assert_eq!(ron_a, ron_b);
    let from_ron = import_theme_bundle(&ron_a, ThemeBundleFormat::Ron).expect("RON import");
    assert_eq!(from_ron, bundle);
    assert_eq!(from_ron.to_theme_config(), theme_cfg);
    assert_eq!(import_theme_bundle_auto(&ron_a).unwrap(), bundle);

    // 2. Compact JSON export/import round-trip & determinism
    let json_a = export_theme_bundle(&bundle, ThemeBundleFormat::CompactJson).expect("JSON export");
    let json_b =
        export_theme_bundle(&bundle, ThemeBundleFormat::CompactJson).expect("JSON export 2");
    assert_eq!(json_a, json_b);
    assert!(!json_a.contains('\n'), "compact JSON must be single-line");
    assert!(json_a.contains("\"#1A1B26D8\""));
    assert!(json_a.contains("\"#C0CAF5\""));

    let from_json =
        import_theme_bundle(&json_a, ThemeBundleFormat::CompactJson).expect("JSON import");
    assert_eq!(from_json, bundle);
    assert_eq!(
        import_theme_bundle_auto(&format!("  \n{json_a}")).unwrap(),
        bundle
    );

    // 3. Compact JSON hex shorthand inside overrides is accepted cleanly.
    let shorthand_json = r##"{"schema_version":1,"name":"Quick Hex","palette":"dracula","global_override":{"icon":"#f0a"}}"##;
    let parsed_shorthand = import_theme_bundle_auto(shorthand_json).unwrap();
    assert_eq!(
        parsed_shorthand.global_override.icon,
        Some(ColorSpec::CustomHex(Rgba8::rgb(0xFF, 0x00, 0xAA)))
    );
}

#[test]
fn shareable_theme_bundle_validation_rejects_invalid_inputs() {
    let (_, bundle) = sample_theme_bundle();

    let mut bad_ver = bundle.clone();
    bad_ver.schema_version = THEME_BUNDLE_SCHEMA_VERSION + 1;
    assert_eq!(
        export_theme_bundle(&bad_ver, ThemeBundleFormat::Ron),
        Err(ThemeBundleError::UnsupportedSchemaVersion(2))
    );

    let mut bad_name = bundle.clone();
    bad_name.name = String::from("   ");
    assert!(matches!(
        export_theme_bundle(&bad_name, ThemeBundleFormat::CompactJson),
        Err(ThemeBundleError::InvalidName(_))
    ));

    let mut ctrl_name = bundle.clone();
    ctrl_name.name = String::from("Bad\nName");
    assert!(matches!(
        export_theme_bundle(&ctrl_name, ThemeBundleFormat::Ron),
        Err(ThemeBundleError::InvalidName(_))
    ));

    let mut bad_ratio = bundle.clone();
    bad_ratio.min_contrast_ratio = 25.0;
    assert!(matches!(
        export_theme_bundle(&bad_ratio, ThemeBundleFormat::CompactJson),
        Err(ThemeBundleError::InvalidContrastRatio(_))
    ));

    let mut bad_alpha = bundle;
    bad_alpha.global_override.graph_fill_alpha = Some(1.2);
    assert!(matches!(
        export_theme_bundle(&bad_alpha, ThemeBundleFormat::Ron),
        Err(ThemeBundleError::InvalidAlpha { .. })
    ));

    // Reject empty/unrelated RON & JSON documents and oversized blobs.
    assert!(import_theme_bundle("()", ThemeBundleFormat::Ron).is_err());
    assert!(import_theme_bundle(r#"{"unrelated":true}"#, ThemeBundleFormat::CompactJson).is_err());
    assert!(
        import_theme_bundle(
            r#"{"schema_version":1,"name":"X","palette":"nonexistent"}"#,
            ThemeBundleFormat::CompactJson
        )
        .is_err()
    );
    let huge = " ".repeat(MAX_THEME_BUNDLE_BYTES + 1);
    assert!(matches!(
        import_theme_bundle(&huge, ThemeBundleFormat::CompactJson),
        Err(ThemeBundleError::InputTooLarge { .. })
    ));
}

// ============================================================================
// 5. Composable Top-Bar Model, 5 Presets, Slot Width & Minimal required_poll_mask
// ============================================================================

#[test]
fn five_layout_presets_and_recent_hex_mru_behavior() {
    assert_eq!(LayoutPreset::ALL.len(), 5);
    assert_eq!(
        TopBarConfig::default().items,
        LayoutPreset::PerformancePro.items()
    );

    let units = UnitsConfig::default();
    let mut preset_names = BTreeSet::new();
    for preset in LayoutPreset::ALL {
        assert!(preset_names.insert(preset.display_name()));
        let mut bar = TopBarConfig::default();
        bar.apply_preset(preset);
        assert_ne!(bar.items.len(), 0);
        assert_eq!(bar.container_style, preset.container_style());
        assert_eq!(bar.font_scale, preset.font_scale());

        // Ergonomic wing-budget guarantee: all 5 curated presets fit comfortably inside a
        // 520 px horizontal right-wing budget (1920 logical px 4K@200% with 7 sibling applets).
        let fit = bar.fit_to_budget(&units, 520.0, PanelOrientation::Horizontal);
        assert!(
            fit.fits_completely(),
            "preset {preset:?} requested {} px which exceeds ergonomic 520 px wing budget",
            fit.requested_px
        );
        assert!(fit.used_px <= 520.0);
    }

    // MRU recent hex colors: deduplicated, capped at 8, newest at index 0.
    let mut bar = TopBarConfig::default();
    for i in 0..12_u8 {
        bar.record_recent_hex_color(Rgba8::rgb(i, i, i));
    }
    assert_eq!(bar.recent_hex_colors.len(), MAX_RECENT_HEX_COLORS);
    assert_eq!(bar.recent_hex_colors[0], Rgba8::rgb(11, 11, 11));
    assert_eq!(bar.recent_hex_colors[7], Rgba8::rgb(4, 4, 4));

    // Re-selecting an existing color moves it to front without duplicating.
    bar.record_recent_hex_color(Rgba8::rgb(7, 7, 7));
    assert_eq!(bar.recent_hex_colors.len(), MAX_RECENT_HEX_COLORS);
    assert_eq!(bar.recent_hex_colors[0], Rgba8::rgb(7, 7, 7));
    assert_eq!(
        bar.recent_hex_colors
            .iter()
            .filter(|&&c| c == Rgba8::rgb(7, 7, 7))
            .count(),
        1
    );
}

#[test]
fn zero_wobble_slot_width_calculator_invariants() {
    let units = UnitsConfig::default();

    // FontScale monotonicity: Compact < Default < Large
    let cpu = TopBarItem::Cpu(CpuPillConfig::default());
    let w_compact = estimate_slot_width_px(&cpu, FontScale::Compact, &units, 6);
    let w_default = estimate_slot_width_px(&cpu, FontScale::Default, &units, 6);
    let w_large = estimate_slot_width_px(&cpu, FontScale::Large, &units, 6);
    assert!(w_compact > 0.0 && w_compact < w_default && w_default < w_large);

    // Decimal places monotonicity (and clamping above 2)
    let cpu_dp0 = TopBarItem::Cpu(CpuPillConfig {
        decimal_places: 0,
        ..CpuPillConfig::default()
    });
    let cpu_dp1 = TopBarItem::Cpu(CpuPillConfig {
        decimal_places: 1,
        ..CpuPillConfig::default()
    });
    let cpu_dp2 = TopBarItem::Cpu(CpuPillConfig {
        decimal_places: 2,
        ..CpuPillConfig::default()
    });
    let cpu_dp9 = TopBarItem::Cpu(CpuPillConfig {
        decimal_places: 9,
        ..CpuPillConfig::default()
    });
    let w0 = estimate_slot_width_px(&cpu_dp0, FontScale::Default, &units, 6);
    let w1 = estimate_slot_width_px(&cpu_dp1, FontScale::Default, &units, 6);
    let w2 = estimate_slot_width_px(&cpu_dp2, FontScale::Default, &units, 6);
    let w9 = estimate_slot_width_px(&cpu_dp9, FontScale::Default, &units, 6);
    assert!(w0 < w1 && w1 < w2);
    assert!((w2 - w9).abs() < 1e-6, "decimal_places > 2 must clamp to 2");

    // Stacked 2-line Network pill is strictly narrower than side-by-side Network pill.
    let net_stacked = TopBarItem::Network(NetworkPillConfig {
        show_down: true,
        show_up: true,
        stacked_two_line: true,
        ..NetworkPillConfig::default()
    });
    let net_inline = TopBarItem::Network(NetworkPillConfig {
        show_down: true,
        show_up: true,
        stacked_two_line: false,
        ..NetworkPillConfig::default()
    });
    let net_down_only = TopBarItem::Network(NetworkPillConfig {
        show_down: true,
        show_up: false,
        stacked_two_line: false,
        ..NetworkPillConfig::default()
    });
    let ws = estimate_slot_width_px(&net_stacked, FontScale::Default, &units, 6);
    let wi = estimate_slot_width_px(&net_inline, FontScale::Default, &units, 6);
    let wd = estimate_slot_width_px(&net_down_only, FontScale::Default, &units, 6);
    assert!(
        ws < wi,
        "stacked 2-line ({ws}) must be narrower than side-by-side ({wi})"
    );
    assert!(
        wd < wi,
        "download-only ({wd}) must be narrower than down+up side-by-side ({wi})"
    );

    // MicroRingsOnly preset is strictly narrower than PowerBar preset!
    let mut rings_bar = TopBarConfig::default();
    rings_bar.apply_preset(LayoutPreset::MicroRingsOnly);
    let mut power_bar = TopBarConfig::default();
    power_bar.apply_preset(LayoutPreset::PowerBar);
    assert!(rings_bar.estimate_bar_width_px(&units) < power_bar.estimate_bar_width_px(&units));

    // MemoryDisplayMode::Off (ring-only) is strictly narrower than UsedOfTotal.
    let mem_off = TopBarItem::Memory(MemoryPillConfig {
        show_icon: false,
        display_mode: MemoryDisplayMode::Off,
        visual: PillVisual::RadialRing,
        ..MemoryPillConfig::default()
    });
    let mem_full = TopBarItem::Memory(MemoryPillConfig {
        show_icon: true,
        display_mode: MemoryDisplayMode::UsedOfTotal,
        visual: PillVisual::Bar,
        ..MemoryPillConfig::default()
    });
    assert!(
        estimate_slot_width_px(&mem_off, FontScale::Default, &units, 6)
            < estimate_slot_width_px(&mem_full, FontScale::Default, &units, 6)
    );
}

#[test]
fn required_poll_mask_closed_excludes_unpinned_slow_buses_and_selects_package_only() {
    // 1. Default PerformancePro while closed:
    //    CPU (Package temp, no freq) + GPU (Auto) + Memory + Network (no Wi-Fi)
    let default_cfg = PulseConfig::default();
    let closed_plan = default_cfg.required_poll_mask(false, None);

    assert_eq!(closed_plan.coretemp_mode, CoretempMode::PackageOnly);
    assert!(closed_plan.mask.contains(PollMask::CPU));
    assert!(closed_plan.mask.contains(PollMask::GPU_NVML));
    assert!(closed_plan.mask.contains(PollMask::GPU_DRM));
    assert!(closed_plan.mask.contains(PollMask::MEMORY));
    assert!(closed_plan.mask.contains(PollMask::NETWORK_IO));

    // Must EXCLUDE all unpinned slow/Warm/Cold/Tier-2 sensors while closed!
    assert!(!closed_plan.mask.contains(PollMask::HWMON_SLOW));
    assert!(!closed_plan.mask.contains(PollMask::CPU_FREQ));
    assert!(!closed_plan.mask.contains(PollMask::TOP_PROCS));
    assert!(!closed_plan.mask.contains(PollMask::STORAGE_MOUNTS));
    assert!(!closed_plan.mask.contains(PollMask::STORAGE_SMART));
    assert!(!closed_plan.mask.contains(PollMask::NETWORK_WIFI));
    assert!(!closed_plan.mask.contains(PollMask::POWER_PROFILES));
    assert!(!closed_plan.mask.contains(PollMask::GPU_DRM_FDINFO));
    assert!(!closed_plan.mask.contains(PollMask::DISK_IO));
    assert!(!closed_plan.mask.contains(PollMask::POWER_BATTERY));

    // 2. Minimalist preset while closed: strictly CPU + MEMORY only, PackageOnly!
    let mut min_bar = TopBarConfig::default();
    min_bar.apply_preset(LayoutPreset::Minimalist);
    let min_plan = min_bar.required_poll_mask(false, None);
    assert_eq!(min_plan.mask, PollMask::CPU | PollMask::MEMORY);
    assert_eq!(min_plan.coretemp_mode, CoretempMode::PackageOnly);

    // 3. CPU MaxCore selects CoretempMode::AllCores WITHOUT pulling in HWMON_SLOW!
    let maxcore_bar = TopBarConfig {
        items: vec![TopBarItem::Cpu(CpuPillConfig {
            temp_mode: CpuTempDisplay::MaxCore,
            show_freq: true,
            ..CpuPillConfig::default()
        })],
        ..TopBarConfig::default()
    };
    let maxcore_plan = maxcore_bar.required_poll_mask(false, None);
    assert_eq!(maxcore_plan.coretemp_mode, CoretempMode::AllCores);
    assert_eq!(maxcore_plan.mask, PollMask::CPU | PollMask::CPU_FREQ);
    assert!(!maxcore_plan.mask.contains(PollMask::HWMON_SLOW));

    // 4. GPU selector precision: Dgpu covers NVIDIA (NVML) AND AMD/Intel discrete GPUs (DRM),
    //    while Igpu strictly stays on DRM (never NVML).
    let dgpu_dim = TopBarConfig {
        items: vec![TopBarItem::Gpu(GpuPillConfig {
            selector: GpuSelector::Dgpu,
            d3_sleep_mode: D3SleepMode::DimZzz,
            ..GpuPillConfig::default()
        })],
        ..TopBarConfig::default()
    };
    assert_eq!(
        dgpu_dim.required_poll_mask(false, None).mask,
        PollMask::GPU_NVML | PollMask::GPU_DRM
    );

    let dgpu_fallback = TopBarConfig {
        items: vec![TopBarItem::Gpu(GpuPillConfig {
            selector: GpuSelector::Dgpu,
            d3_sleep_mode: D3SleepMode::ShowIgpu,
            ..GpuPillConfig::default()
        })],
        ..TopBarConfig::default()
    };
    assert_eq!(
        dgpu_fallback.required_poll_mask(false, None).mask,
        PollMask::GPU_NVML | PollMask::GPU_DRM
    );

    let igpu_only = TopBarConfig {
        items: vec![TopBarItem::Gpu(GpuPillConfig {
            selector: GpuSelector::Igpu,
            ..GpuPillConfig::default()
        })],
        ..TopBarConfig::default()
    };
    assert_eq!(
        igpu_only.required_poll_mask(false, None).mask,
        PollMask::GPU_DRM
    );

    // 5. While closed, passing Some(TabId::Sensors) MUST still exclude slow buses!
    let closed_with_tab = default_cfg.required_poll_mask(false, Some(TabId::Sensors));
    assert_eq!(closed_with_tab, closed_plan);
    assert!(!closed_with_tab.mask.contains(PollMask::HWMON_SLOW));
}

#[test]
fn required_poll_mask_pinned_slow_sensors_open_tabs_and_alerts() {
    // 1. Explicitly pinned SMBus / NVMe / Wi-Fi sensors DO opt into their required bits.
    let pinned_slow = TopBarConfig {
        items: vec![
            TopBarItem::FanSensor(FanSensorPillConfig {
                target: FanSensorTarget::SpecificSensor(String::from("spd5118/10-0050/temp1")),
                ..FanSensorPillConfig::default()
            }),
            TopBarItem::Network(NetworkPillConfig {
                show_down: true,
                show_up: false,
                show_wifi_signal: true,
                ..NetworkPillConfig::default()
            }),
            TopBarItem::Storage(StoragePillConfig {
                show_read: true,
                show_write: false,
                show_mount_usage: true,
                ..StoragePillConfig::default()
            }),
        ],
        ..TopBarConfig::default()
    };
    let pinned_plan = pinned_slow.required_poll_mask(false, None);
    assert!(pinned_plan.mask.contains(PollMask::HWMON_SLOW));
    assert!(pinned_plan.mask.contains(PollMask::NETWORK_IO));
    assert!(pinned_plan.mask.contains(PollMask::NETWORK_WIFI));
    assert!(pinned_plan.mask.contains(PollMask::DISK_IO));
    assert!(pinned_plan.mask.contains(PollMask::STORAGE_MOUNTS));
    // Even with mount usage pinned, 60s SMART D-Bus stays off while popup is closed.
    assert!(!pinned_plan.mask.contains(PollMask::STORAGE_SMART));

    // 2. Tab-scoped polling when popover is open.
    let mut min_bar = TopBarConfig::default();
    min_bar.apply_preset(LayoutPreset::Minimalist);

    let net_tab = min_bar.required_poll_mask(true, Some(TabId::Network));
    assert!(net_tab.mask.contains(PollMask::NETWORK_IO));
    assert!(net_tab.mask.contains(PollMask::NETWORK_WIFI));
    assert!(!net_tab.mask.contains(PollMask::HWMON_SLOW));
    assert!(!net_tab.mask.contains(PollMask::STORAGE_SMART));

    let storage_tab = min_bar.required_poll_mask(true, Some(TabId::Storage));
    assert!(storage_tab.mask.contains(PollMask::DISK_IO));
    assert!(storage_tab.mask.contains(PollMask::STORAGE_MOUNTS));
    assert!(storage_tab.mask.contains(PollMask::STORAGE_SMART));
    assert!(!storage_tab.mask.contains(PollMask::NETWORK_WIFI));

    let sensors_tab = min_bar.required_poll_mask(true, Some(TabId::Sensors));
    assert!(sensors_tab.mask.contains(PollMask::HWMON_SLOW));
    assert_eq!(sensors_tab.coretemp_mode, CoretempMode::AllCores);

    let settings_tab = min_bar.required_poll_mask(true, Some(TabId::Settings));
    assert_eq!(settings_tab.mask, PollMask::CPU | PollMask::MEMORY);
    assert_eq!(settings_tab.coretemp_mode, CoretempMode::PackageOnly);

    // 3. Tier-2 GPU fdinfo stays strictly opt-in even on GPU tab.
    let default_cfg = PulseConfig::default();
    assert!(
        !default_cfg
            .required_poll_mask(true, Some(TabId::Gpu))
            .mask
            .contains(PollMask::GPU_DRM_FDINFO)
    );
    let fdinfo_cfg = PulseConfig {
        enable_gpu_fdinfo: true,
        ..PulseConfig::default()
    };
    assert!(
        fdinfo_cfg
            .required_poll_mask(true, Some(TabId::Gpu))
            .mask
            .contains(PollMask::GPU_DRM_FDINFO)
    );
    assert!(
        !fdinfo_cfg
            .required_poll_mask(false, None)
            .mask
            .contains(PollMask::GPU_DRM_FDINFO)
    );

    // 8. Desktop notifications opt-in polls notified domains only when enabled
    let mut alert_cfg = PulseConfig {
        top_bar: min_bar,
        ..PulseConfig::default()
    };
    alert_cfg.alerts.desktop_notifications = true;
    alert_cfg.alerts.battery_low.notify = true;
    let alert_plan = alert_cfg.required_poll_mask(false, None);
    assert!(alert_plan.mask.contains(PollMask::POWER_BATTERY));
    assert!(!alert_plan.mask.contains(PollMask::HWMON_SLOW));
}

#[test]
fn required_poll_mask_edge_cases_empty_bar_and_all_open_tabs() {
    let empty_bar = TopBarConfig {
        items: Vec::new(),
        ..TopBarConfig::default()
    };
    assert_eq!(
        empty_bar.required_poll_mask(false, None),
        pulse_config::PollPlan::EMPTY
    );
    assert!((empty_bar.estimate_bar_width_px(&UnitsConfig::default()) - 0.0).abs() < 1e-6);

    let sep_only = TopBarConfig {
        items: vec![
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Separator(SeparatorStyle::Dot),
            TopBarItem::Separator(SeparatorStyle::Gap),
        ],
        ..TopBarConfig::default()
    };
    assert_eq!(
        sep_only.required_poll_mask(false, None),
        pulse_config::PollPlan::EMPTY
    );
    assert!(
        (sep_only.estimate_bar_width_px(&UnitsConfig::default()) - 0.0).abs() < 1e-6,
        "separator-only bar with no enabled pills must collapse to 0 px"
    );

    // Open popup with None tab falls back to PollMask::popup_open() + AllCores.
    let open_default = empty_bar.required_poll_mask(true, None);
    assert_eq!(open_default.mask, PollMask::popup_open());
    assert_eq!(open_default.coretemp_mode, CoretempMode::AllCores);
    assert!(!open_default.mask.contains(PollMask::GPU_DRM_FDINFO));

    // FanSensorTarget::from_sensor_id constructs canonical cross-reboot key.
    let sensor_id = SensorId {
        chip_name: String::from("acpi_fan"),
        device_id: String::from("INTC1063:00"),
        kind: SensorKind::Fan,
        channel: 1,
    };
    assert_eq!(
        FanSensorTarget::from_sensor_id(&sensor_id),
        FanSensorTarget::SpecificSensor(String::from("acpi_fan/INTC1063:00/fan1"))
    );
}

#[test]
fn required_poll_mask_overview_and_header_power_profile_on_all_open_tabs() {
    let empty_bar = TopBarConfig {
        items: Vec::new(),
        ..TopBarConfig::default()
    };

    // Overview includes fans/thermals, mounts, SMART, and header power profile while staying
    // free of expensive top-process walks, Wi-Fi scans, and opt-in DRM fdinfo.
    let overview = empty_bar.required_poll_mask(true, Some(TabId::Overview));
    assert!(overview.mask.contains(
        PollMask::CPU
            | PollMask::CPU_FREQ
            | PollMask::MEMORY
            | PollMask::DISK_IO
            | PollMask::NETWORK_IO
            | PollMask::POWER_BATTERY
            | PollMask::GPU_NVML
            | PollMask::GPU_DRM
            | PollMask::HWMON_SLOW
            | PollMask::STORAGE_MOUNTS
            | PollMask::STORAGE_SMART
            | PollMask::POWER_PROFILES
    ));
    assert!(!overview.mask.contains(PollMask::TOP_PROCS));
    assert!(!overview.mask.contains(PollMask::NETWORK_WIFI));
    assert!(!overview.mask.contains(PollMask::GPU_DRM_FDINFO));

    // All non-Settings open tabs include POWER_PROFILES so the header Power Profile badge
    // populates even when the popover opens directly via ClickBehavior::JumpToTab.
    for tab in [
        TabId::Overview,
        TabId::Cpu,
        TabId::Gpu,
        TabId::Sensors,
        TabId::Storage,
        TabId::Memory,
        TabId::Network,
        TabId::Power,
    ] {
        let plan = empty_bar.required_poll_mask(true, Some(tab));
        assert!(
            plan.mask.contains(PollMask::POWER_PROFILES),
            "open tab {tab:?} must include PollMask::POWER_PROFILES for header badge"
        );
    }
    assert!(
        !empty_bar
            .required_poll_mask(true, Some(TabId::Settings))
            .mask
            .contains(PollMask::POWER_PROFILES),
        "Settings tab should not add extra D-Bus polling beyond pinned top-bar items"
    );

    let cpu_tab = empty_bar.required_poll_mask(true, Some(TabId::Cpu));
    assert_eq!(
        cpu_tab.mask,
        PollMask::CPU | PollMask::CPU_FREQ | PollMask::TOP_PROCS | PollMask::POWER_PROFILES
    );
    assert_eq!(cpu_tab.coretemp_mode, CoretempMode::AllCores);

    let gpu_tab = empty_bar.required_poll_mask(true, Some(TabId::Gpu));
    assert_eq!(
        gpu_tab.mask,
        PollMask::GPU_NVML | PollMask::GPU_NVML_PCIE | PollMask::GPU_DRM | PollMask::POWER_PROFILES
    );
    assert!(!gpu_tab.mask.contains(PollMask::HWMON_SLOW));

    let mem_tab = empty_bar.required_poll_mask(true, Some(TabId::Memory));
    assert_eq!(
        mem_tab.mask,
        PollMask::MEMORY | PollMask::TOP_PROCS | PollMask::POWER_PROFILES
    );

    let sensors_tab = empty_bar.required_poll_mask(true, Some(TabId::Sensors));
    assert_eq!(
        sensors_tab.mask,
        PollMask::CPU | PollMask::HWMON_SLOW | PollMask::POWER_PROFILES
    );
    assert_eq!(sensors_tab.coretemp_mode, CoretempMode::AllCores);

    let storage_tab = empty_bar.required_poll_mask(true, Some(TabId::Storage));
    assert_eq!(
        storage_tab.mask,
        PollMask::DISK_IO
            | PollMask::STORAGE_MOUNTS
            | PollMask::STORAGE_SMART
            | PollMask::POWER_PROFILES
    );

    let network_tab = empty_bar.required_poll_mask(true, Some(TabId::Network));
    assert_eq!(
        network_tab.mask,
        PollMask::NETWORK_IO | PollMask::NETWORK_WIFI | PollMask::POWER_PROFILES
    );

    let power_tab = empty_bar.required_poll_mask(true, Some(TabId::Power));
    assert_eq!(
        power_tab.mask,
        PollMask::POWER_BATTERY
            | PollMask::POWER_PROFILES
            | PollMask::CPU_FREQ
            | PollMask::GPU_NVML
            | PollMask::GPU_DRM
    );
}

#[test]
fn required_poll_plan_decouples_gpu_nvml_pcie_and_gates_coretemp_and_tier2() {
    let empty_bar = TopBarConfig {
        items: Vec::new(),
        ..TopBarConfig::default()
    };

    // GPU tab gets PCIe TX/RX without waking slow SMBus/hwmon buses.
    let gpu_tab = empty_bar.required_poll_mask(true, Some(TabId::Gpu));
    assert!(gpu_tab.mask.contains(PollMask::GPU_NVML_PCIE));
    assert!(!gpu_tab.mask.contains(PollMask::HWMON_SLOW));
    assert_eq!(gpu_tab.coretemp_mode, CoretempMode::PackageOnly);

    // GPU_NVML_PCIE MUST NOT leak into non-GPU specific tabs.
    for non_gpu_tab in [
        TabId::Overview,
        TabId::Cpu,
        TabId::Memory,
        TabId::Sensors,
        TabId::Storage,
        TabId::Network,
        TabId::Power,
        TabId::Settings,
    ] {
        let plan = empty_bar.required_poll_mask(true, Some(non_gpu_tab));
        assert!(
            !plan.mask.contains(PollMask::GPU_NVML_PCIE),
            "tab {non_gpu_tab:?} must not set PollMask::GPU_NVML_PCIE"
        );
    }

    // CoretempMode::AllCores is ONLY set on Cpu, Sensors, or None (when open), never other tabs.
    for pkg_only_tab in [
        TabId::Overview,
        TabId::Gpu,
        TabId::Memory,
        TabId::Storage,
        TabId::Network,
        TabId::Power,
        TabId::Settings,
    ] {
        assert_eq!(
            empty_bar
                .required_poll_mask(true, Some(pkg_only_tab))
                .coretemp_mode,
            CoretempMode::PackageOnly,
            "tab {pkg_only_tab:?} must keep CoretempMode::PackageOnly"
        );
    }

    // PulseConfig::required_poll_plan delegates identically to required_poll_mask, and closing
    // the popover stops ALL Tier-2 polling (GPU_DRM_FDINFO, GPU_NVML_PCIE, TOP_PROCS, etc.).
    let fdinfo_cfg = PulseConfig {
        enable_gpu_fdinfo: true,
        ..PulseConfig::default()
    };
    let open_gpu_plan = fdinfo_cfg.required_poll_plan(true, Some(TabId::Gpu));
    assert_eq!(
        open_gpu_plan,
        fdinfo_cfg.required_poll_mask(true, Some(TabId::Gpu))
    );
    assert!(open_gpu_plan.mask.contains(PollMask::GPU_NVML_PCIE));
    assert!(open_gpu_plan.mask.contains(PollMask::GPU_DRM_FDINFO));
    assert!(!open_gpu_plan.mask.contains(PollMask::HWMON_SLOW));

    let closed_plan = fdinfo_cfg.required_poll_plan(false, Some(TabId::Gpu));
    assert_eq!(
        closed_plan,
        fdinfo_cfg.required_poll_mask(false, Some(TabId::Gpu))
    );
    assert!(!closed_plan.mask.contains(PollMask::GPU_DRM_FDINFO));
    assert!(!closed_plan.mask.contains(PollMask::GPU_NVML_PCIE));
    assert!(!closed_plan.mask.contains(PollMask::HWMON_SLOW));
    assert!(!closed_plan.mask.contains(PollMask::TOP_PROCS));
    assert!(!closed_plan.mask.contains(PollMask::STORAGE_MOUNTS));
    assert!(!closed_plan.mask.contains(PollMask::STORAGE_SMART));
    assert!(!closed_plan.mask.contains(PollMask::POWER_PROFILES));
    assert_eq!(closed_plan.coretemp_mode, CoretempMode::PackageOnly);
}

#[test]
fn theme_bundle_additional_edge_cases() {
    let (_, mut bundle) = sample_theme_bundle();

    // Long name > 64 chars rejected.
    bundle.name = "x".repeat(65);
    assert!(matches!(
        export_theme_bundle(&bundle, ThemeBundleFormat::CompactJson),
        Err(ThemeBundleError::InvalidName(_))
    ));

    // Long author / control char in author rejected.
    bundle.name = String::from("Valid");
    bundle.author = Some(String::from("Bad\tAuthor"));
    assert!(matches!(
        export_theme_bundle(&bundle, ThemeBundleFormat::Ron),
        Err(ThemeBundleError::InvalidAuthor(_))
    ));

    // Module-level invalid alpha rejected with scoped field name.
    bundle.author = None;
    bundle.module_overrides.insert(
        ModuleId::Gpu,
        ModuleColorOverride {
            graph_fill_alpha: Some(-0.05),
            ..ModuleColorOverride::default()
        },
    );
    assert!(matches!(
        export_theme_bundle(&bundle, ThemeBundleFormat::CompactJson),
        Err(ThemeBundleError::InvalidAlpha { ref field, .. }) if field == "gpu.graph_fill_alpha"
    ));

    // Float schema_version & invalid JSON threshold mode rejected.
    assert!(
        import_theme_bundle(
            r#"{"schema_version":1.5,"name":"X","palette":"dracula"}"#,
            ThemeBundleFormat::CompactJson
        )
        .is_err()
    );
    assert!(
        import_theme_bundle(
            r##"{"schema_version":1,"name":"X","palette":"dracula","global_override":{"icon":{"type":"threshold","normal":"#00ff00","warn":"#ffff00","critical":"#ff0000","mode":"cubic"}}}"##,
            ThemeBundleFormat::CompactJson
        )
        .is_err()
    );

    // Whitespace-padded >64 char name and whitespace-only author must be rejected.
    let (_, mut pad_bundle) = sample_theme_bundle();
    pad_bundle.name = format!("{}a{}", " ".repeat(40), " ".repeat(40));
    assert!(matches!(
        export_theme_bundle(&pad_bundle, ThemeBundleFormat::Ron),
        Err(ThemeBundleError::InvalidName(_))
    ));
    pad_bundle.name = String::from("Valid Name");
    pad_bundle.author = Some(String::from("   "));
    assert!(matches!(
        export_theme_bundle(&pad_bundle, ThemeBundleFormat::CompactJson),
        Err(ThemeBundleError::InvalidAuthor(_))
    ));
}

// ============================================================================
// 6. Real On-Disk cosmic-config v1 Persistence & Regression Edge Cases
// ============================================================================

struct TempConfigDir {
    path: PathBuf,
}

impl TempConfigDir {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "pulse-config-test-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp config root");
        Self { path }
    }
}

impl Drop for TempConfigDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn cosmic_config_on_disk_round_trip_partial_recovery_and_update_keys() {
    let dir = TempConfigDir::new("disk-v1");
    let handler = Config::with_custom_path(APP_ID, CONFIG_VERSION, dir.path.clone())
        .expect("create isolated cosmic-config handler");

    // 1. Empty directory loads default cleanly with zero errors.
    let initial = PulseConfig::get_entry(&handler).expect("empty config should default cleanly");
    assert_eq!(initial, PulseConfig::default());

    // 2. Full write_entry -> get_entry round-trip on disk.
    let full = build_full_test_config();
    full.write_entry(&handler)
        .expect("write_entry should persist all keys atomically");
    let loaded = PulseConfig::get_entry(&handler).expect("get_entry should load all keys cleanly");
    assert_eq!(loaded, full);

    // Verify human-readable hex colors were written inside the on-disk RON key file.
    let top_bar_path = handler
        .user_path()
        .expect("user_path should exist")
        .join("top_bar");
    let top_bar_ron = fs::read_to_string(&top_bar_path).expect("top_bar key file should exist");
    assert!(top_bar_ron.contains("\"#FF00AA\""));
    assert!(top_bar_ron.contains("\"#11223380\""));

    // 3. Generated setters & incremental update_keys work on real files.
    let mut live = loaded.clone();
    assert!(
        live.set_closed_poll_ms(&handler, 4_000)
            .expect("set_closed_poll_ms should succeed")
    );
    assert!(
        !live
            .set_closed_poll_ms(&handler, 4_000)
            .expect("no-op set should return Ok(false)")
    );
    let mut observer = loaded;
    let (errs, changed) = observer.update_keys(&handler, &["closed_poll_ms", "unknown_future_key"]);
    assert!(errs.is_empty(), "unexpected update_keys errors: {errs:?}");
    assert_eq!(changed, vec!["closed_poll_ms"]);
    assert_eq!(observer.closed_poll_ms, 4_000);

    // 4. Direct serde normalization: writing >8 duplicate recent_hex_colors to disk normalizes
    //    automatically in BOTH get_entry and update_keys (protecting watch_config!).
    fs::write(
        &top_bar_path,
        r##"(recent_hex_colors: ["#f0a", "#f0a", "#111", "#222", "#333", "#444", "#555", "#666", "#777", "#888"])"##,
    )
    .expect("overwrite top_bar key");
    let from_disk = PulseConfig::get_entry(&handler).expect("partial top_bar should deserialize");
    assert_eq!(
        from_disk.top_bar.recent_hex_colors.len(),
        MAX_RECENT_HEX_COLORS
    );
    assert_eq!(
        from_disk.top_bar.recent_hex_colors[0],
        Rgba8::rgb(0xFF, 0x00, 0xAA)
    );
    assert_eq!(
        from_disk.top_bar.recent_hex_colors[1],
        Rgba8::rgb(0x11, 0x11, 0x11)
    );
    let (errs, changed) = observer.update_keys(&handler, &["top_bar"]);
    assert!(
        errs.is_empty(),
        "unexpected top_bar update errors: {errs:?}"
    );
    assert_eq!(changed, vec!["top_bar"]);
    assert_eq!(
        observer.top_bar.recent_hex_colors.len(),
        MAX_RECENT_HEX_COLORS
    );

    // 5. Partial key corruption recovery: corrupt one key file (`open_poll_ms`), verify
    //    load_from_config preserves all other valid keys and resets the corrupted key to default.
    let open_poll_path = handler.user_path().unwrap().join("open_poll_ms");
    fs::write(&open_poll_path, "not_a_valid_u64!!!").expect("corrupt open_poll_ms");
    let (parse_errs, partial) =
        PulseConfig::get_entry(&handler).expect_err("corrupted key should report partial error");
    assert_eq!(parse_errs.len(), 1);
    assert_eq!(partial.open_poll_ms, DEFAULT_OPEN_POLL_MS);
    assert_eq!(partial.closed_poll_ms, 4_000);
    assert_eq!(partial.theme.palette, PaletteId::CatppuccinMocha);

    let recovered = PulseConfig::load_from_config(&handler);
    assert_eq!(recovered.open_poll_ms, DEFAULT_OPEN_POLL_MS);
    assert_eq!(recovered.closed_poll_ms, 4_000);
    assert_eq!(recovered.theme.palette, PaletteId::CatppuccinMocha);
}

#[test]
fn color_spec_threshold_inverted_negative_extreme_and_ron_default_mode() {
    let resolver = ColorResolver::new(ThemeContext::cosmic_dark(), PaletteId::SystemNative);
    let normal = Rgba8::rgb(0x00, 0xFF, 0x00);
    let warn = Rgba8::rgb(0xFF, 0xFF, 0x00);
    let critical = Rgba8::rgb(0xFF, 0x00, 0x00);

    // 1. Inverted low-is-bad threshold (battery_low: warn = 20%, critical = 10%) in Step mode
    let step_spec = ColorSpec::Threshold {
        normal,
        warn,
        critical,
        mode: ThresholdMode::Step,
    };
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(85.0, 20.0, 10.0))
        ),
        normal
    );
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(20.0, 20.0, 10.0))
        ),
        warn
    );
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(15.0, 20.0, 10.0))
        ),
        warn
    );
    assert_eq!(
        resolver.resolve(
            &step_spec,
            Some(MetricThresholdInput::new(10.0, 20.0, 10.0))
        ),
        critical
    );
    assert_eq!(
        resolver.resolve(&step_spec, Some(MetricThresholdInput::new(5.0, 20.0, 10.0))),
        critical
    );

    // 2. Inverted low-is-bad threshold in SmoothGradient mode (ramp_start = 30, warn = 20, crit = 10)
    let grad_spec = ColorSpec::Threshold {
        normal,
        warn,
        critical,
        mode: ThresholdMode::SmoothGradient,
    };
    assert_eq!(
        resolver.resolve(
            &grad_spec,
            Some(MetricThresholdInput::new(35.0, 20.0, 10.0))
        ),
        normal
    );
    let mid_high = resolver.resolve(
        &grad_spec,
        Some(MetricThresholdInput::new(25.0, 20.0, 10.0)),
    );
    assert!(mid_high.r.abs_diff(128) <= 1 && mid_high.g == 255 && mid_high.b == 0);
    let mid_low = resolver.resolve(
        &grad_spec,
        Some(MetricThresholdInput::new(15.0, 20.0, 10.0)),
    );
    assert!(mid_low.r == 255 && mid_low.g.abs_diff(128) <= 1 && mid_low.b == 0);
    assert_eq!(
        resolver.resolve(&grad_spec, Some(MetricThresholdInput::new(8.0, 20.0, 10.0))),
        critical
    );

    // 3. Negative temperature range (warn = -10, critical = 0, ramp_start = -20)
    assert_eq!(
        resolver.resolve(
            &grad_spec,
            Some(MetricThresholdInput::new(-25.0, -10.0, 0.0))
        ),
        normal
    );
    let neg_mid = resolver.resolve(
        &grad_spec,
        Some(MetricThresholdInput::new(-15.0, -10.0, 0.0)),
    );
    assert!(neg_mid.r.abs_diff(128) <= 1 && neg_mid.g == 255 && neg_mid.b == 0);
    let neg_hot = resolver.resolve(
        &grad_spec,
        Some(MetricThresholdInput::new(-5.0, -10.0, 0.0)),
    );
    assert!(neg_hot.r == 255 && neg_hot.g.abs_diff(128) <= 1 && neg_hot.b == 0);
    assert_eq!(
        resolver.resolve(&grad_spec, Some(MetricThresholdInput::new(0.0, -10.0, 0.0))),
        critical
    );

    // 4. Extreme finite f32 ranges must not overflow f32 subtraction.
    let extreme_mid = resolver.resolve(
        &grad_spec,
        Some(MetricThresholdInput::new(0.0, -1e38_f32, 1e38_f32)),
    );
    assert!(extreme_mid.r == 255 && extreme_mid.g.abs_diff(128) <= 1 && extreme_mid.b == 0);

    // 5. RON omitting `mode` in ColorSpec::Threshold defaults cleanly to ThresholdMode::Step.
    let ron_no_mode = r##"Threshold(normal: "#00ff00", warn: "#ffff00", critical: "#ff0000")"##;
    let parsed: ColorSpec =
        ron::from_str(ron_no_mode).expect("ColorSpec::Threshold without mode should default");
    assert_eq!(parsed, step_spec);
}

#[test]
fn auto_adjust_contrast_translucent_minimal_perturbation_and_warn_crit_guard() {
    let dark_bg = Rgba8::rgb(0x1B, 0x1B, 0x1B);
    let mid_gray = Rgba8::rgb(0x80, 0x80, 0x80);

    // 1. Translucent color whose opaque RGB already passes AA should minimally bump alpha
    //    while keeping exact original RGB channels!
    let translucent_cyan = Rgba8::new(0x94, 0xEB, 0xEB, 0x30);
    let adjusted_cyan = auto_adjust_contrast(translucent_cyan, dark_bg, WCAG_AA);
    assert!(contrast_ratio(adjusted_cyan, dark_bg) >= WCAG_AA);
    assert_eq!(
        (adjusted_cyan.r, adjusted_cyan.g, adjusted_cyan.b),
        (0x94, 0xEB, 0xEB)
    );
    assert!(adjusted_cyan.a > translucent_cyan.a && adjusted_cyan.a < 255);

    // 2. Light translucent pink on mid-gray targeting LargeAA (3.0) should nudge lighter
    //    (smaller lightness delta) rather than collapsing to dark maroon!
    let translucent_pink = Rgba8::new(0xFF, 0x80, 0x80, 0x20);
    let adjusted_pink = auto_adjust_contrast(translucent_pink, mid_gray, WCAG_LARGE_AA);
    assert!(contrast_ratio(adjusted_pink, mid_gray) >= WCAG_LARGE_AA);
    let (_, _, new_l, _) = adjusted_pink.to_hsla();
    assert!(
        new_l > 0.75,
        "expected lighter nudge from l=0.75, got l={new_l} ({adjusted_pink})"
    );

    // 3. Contrast guard also protects `warn` and `critical` in resolve_module (e.g. Catppuccin Latte
    //    warn #DF8E1D on #EFF1F5 has raw contrast ~2.30 Low; Nord Frost crit #BF616A ~3.13 LargeAA).
    for (ctx, palette) in [
        (ThemeContext::cosmic_light(), PaletteId::CatppuccinLatte),
        (ThemeContext::cosmic_dark(), PaletteId::NordFrost),
    ] {
        let cfg = ThemeConfig {
            palette,
            contrast_guard_enabled: true,
            min_contrast_ratio: 4.5,
            ..ThemeConfig::default()
        };
        let resolver = ColorResolver::from_theme_config(ctx, &cfg);
        let module_colors = resolver.resolve_module(ModuleId::Cpu, &cfg, None);
        let effective_bg = module_colors.pill_bg.alpha_blend_over(ctx.bg_base);
        assert!(
            contrast_ratio(module_colors.warn, effective_bg) >= WCAG_AA,
            "warn contrast failed for {palette:?}: {}",
            contrast_ratio(module_colors.warn, effective_bg)
        );
        assert!(
            contrast_ratio(module_colors.critical, effective_bg) >= WCAG_AA,
            "critical contrast failed for {palette:?}: {}",
            contrast_ratio(module_colors.critical, effective_bg)
        );
    }
}

#[test]
fn hex_units_and_network_threshold_regression_edge_cases() {
    // Unicode whitespace rejected as UnexpectedPrefix; invalid digits report InvalidHexDigit consistently.
    assert_eq!(
        Rgba8::from_hex("#\u{00A0}ff00aa"),
        Err(HexColorError::UnexpectedPrefix)
    );
    assert!(matches!(
        Rgba8::from_hex("#1234g"),
        Err(HexColorError::InvalidHexDigit { index: 4, ch: 'g' })
    ));

    // Non-finite and -0.0 temperature formatting & extreme f64::MAX BitsPerSec rate.
    assert_eq!(TempUnit::Celsius.format_celsius(f32::NAN, 1), "-- °C");
    assert_eq!(
        TempUnit::Fahrenheit.format_celsius(f32::INFINITY, 1),
        "-- °F"
    );
    assert_eq!(TempUnit::Celsius.format_celsius(-0.0, 1), "0.0 °C");
    let huge_bps = NetUnit::BitsPerSec.format_rate(f64::MAX, SizeStandard::Si, 1);
    assert!(
        !huge_bps.contains("inf") && huge_bps.ends_with("Gbps"),
        "unexpected huge bps formatting: {huge_bps}"
    );

    // NetworkPillConfig::effective_auto_hide_below_kbs sanitization.
    assert_eq!(
        NetworkPillConfig {
            auto_hide_below_kbs: Some(f32::NAN),
            ..NetworkPillConfig::default()
        }
        .effective_auto_hide_below_kbs(),
        None
    );
    assert_eq!(
        NetworkPillConfig {
            auto_hide_below_kbs: Some(-5.0),
            ..NetworkPillConfig::default()
        }
        .effective_auto_hide_below_kbs(),
        None
    );
    assert_eq!(
        NetworkPillConfig {
            auto_hide_below_kbs: Some(0.0),
            ..NetworkPillConfig::default()
        }
        .effective_auto_hide_below_kbs(),
        None
    );
    assert_eq!(
        NetworkPillConfig {
            auto_hide_below_kbs: Some(f32::INFINITY),
            ..NetworkPillConfig::default()
        }
        .effective_auto_hide_below_kbs(),
        None
    );
    assert_eq!(
        NetworkPillConfig {
            auto_hide_below_kbs: Some(12.5),
            ..NetworkPillConfig::default()
        }
        .effective_auto_hide_below_kbs(),
        Some(12.5)
    );
}

#[test]
fn slot_width_regression_gpu_decimals_fahrenheit_iec_and_empty_pill() {
    // GPU VRAM decimal_places = 2 must be strictly wider than decimal_places = 1.
    let units_iec = UnitsConfig {
        temp: TempUnit::Celsius,
        size_standard: SizeStandard::Iec,
        net: NetUnit::BytesPerSec,
    };
    let units_si = UnitsConfig {
        temp: TempUnit::Fahrenheit,
        size_standard: SizeStandard::Si,
        net: NetUnit::BytesPerSec,
    };
    let gpu_vram_dp1 = TopBarItem::Gpu(GpuPillConfig {
        show_usage: false,
        show_temp: false,
        show_vram: true,
        decimal_places: 1,
        ..GpuPillConfig::default()
    });
    let gpu_vram_dp2 = TopBarItem::Gpu(GpuPillConfig {
        show_usage: false,
        show_temp: false,
        show_vram: true,
        decimal_places: 2,
        ..GpuPillConfig::default()
    });
    assert!(
        estimate_slot_width_px(&gpu_vram_dp2, FontScale::Default, &units_iec, 6)
            > estimate_slot_width_px(&gpu_vram_dp1, FontScale::Default, &units_iec, 6)
    );

    // Fahrenheit CPU temp pill must be strictly wider than Celsius CPU temp pill.
    let cpu_temp = TopBarItem::Cpu(CpuPillConfig {
        show_usage: false,
        temp_mode: CpuTempDisplay::Package,
        visual: PillVisual::None,
        ..CpuPillConfig::default()
    });
    assert!(
        estimate_slot_width_px(&cpu_temp, FontScale::Default, &units_si, 6)
            > estimate_slot_width_px(&cpu_temp, FontScale::Default, &units_iec, 6)
    );

    // IEC (" MiB/s") network & storage pills must be wider than SI (" MB/s").
    let net_pill = TopBarItem::Network(NetworkPillConfig::default());
    assert!(
        estimate_slot_width_px(&net_pill, FontScale::Default, &units_iec, 6)
            > estimate_slot_width_px(&net_pill, FontScale::Default, &units_si, 6)
    );

    // Completely disabled empty pill reserves 0 logical pixels.
    let empty_cpu = TopBarItem::Cpu(CpuPillConfig {
        enabled: true,
        show_icon: false,
        label: None,
        show_usage: false,
        temp_mode: CpuTempDisplay::Off,
        show_freq: false,
        show_load: false,
        visual: PillVisual::None,
        stacked_two_line: false,
        decimal_places: 0,
    });
    assert!(
        (estimate_slot_width_px(&empty_cpu, FontScale::Default, &units_iec, 6) - 0.0).abs() < 1e-6
    );
}

#[test]
fn pulse_config_slice7_fields_and_legacy_ron_compat() {
    // 1. Default PulseConfig values for Slice 7 fields.
    let def = PulseConfig::default();
    assert_eq!(def.system_monitor_command, None);
    assert_eq!(def.effective_system_monitor_command(), "cosmic-monitor");
    assert!(def.hidden_nics.is_empty());
    assert!(!def.show_virtual_nics);
    assert!(def.show_vpn_nics);
    assert!(!def.is_nic_hidden("eth0"));

    // 2. Sanitization of system_monitor_command (trims valid commands, rejects invalid ones).
    let mut cfg = def;
    cfg.system_monitor_command = Some(String::from("  btop --utf-force  "));
    assert_eq!(cfg.effective_system_monitor_command(), "btop --utf-force");
    for invalid in ["", "   ", "bad\0cmd", "bad\ncmd", "bad\rcmd"] {
        cfg.system_monitor_command = Some(invalid.to_owned());
        assert_eq!(
            cfg.effective_system_monitor_command(),
            "cosmic-monitor",
            "invalid command {invalid:?} must fall back to cosmic-monitor"
        );
    }

    // 3. NIC hiding helper.
    cfg.hidden_nics.insert(String::from("veth123"));
    assert!(cfg.is_nic_hidden("veth123"));
    assert!(!cfg.is_nic_hidden("wlp0s20f3"));

    // 4. Backward compatibility: legacy v1 RON omitting `enabled`, `system_monitor_command`,
    //    `hidden_nics`, `show_virtual_nics`, and `show_vpn_nics` defaults cleanly.
    let legacy_ron = r"(
        top_bar: (
            items: [
                Cpu((show_freq: true)),
                Gpu(()),
                Memory(()),
                FanSensor(()),
                Storage(()),
                Network(()),
                Battery(()),
                Separator(Pipe),
            ],
        ),
    )";
    let parsed = PulseConfig::from_ron_str(legacy_ron).expect("legacy v1 RON should deserialize");
    assert_eq!(parsed.effective_system_monitor_command(), "cosmic-monitor");
    assert!(parsed.hidden_nics.is_empty());
    assert!(!parsed.show_virtual_nics);
    assert!(parsed.show_vpn_nics);
    for item in &parsed.top_bar.items {
        assert!(item.is_enabled(), "omitted `enabled` must default to true");
    }
}

#[test]
fn top_bar_item_enabled_toggle_and_poll_width_gating() {
    let mut items = [
        TopBarItem::Cpu(CpuPillConfig::default()),
        TopBarItem::Gpu(GpuPillConfig::default()),
        TopBarItem::Memory(MemoryPillConfig::default()),
        TopBarItem::FanSensor(FanSensorPillConfig::default()),
        TopBarItem::Storage(StoragePillConfig::default()),
        TopBarItem::Network(NetworkPillConfig::default()),
        TopBarItem::Battery(BatteryPillConfig::default()),
        TopBarItem::Separator(SeparatorStyle::Pipe),
    ];

    assert_eq!(items[0].module_id(), Some(ModuleId::Cpu));
    assert_eq!(items[0].display_name(), "CPU");
    assert_eq!(items[1].module_id(), Some(ModuleId::Gpu));
    assert_eq!(items[2].module_id(), Some(ModuleId::Memory));
    assert_eq!(items[3].module_id(), Some(ModuleId::Fan));
    assert_eq!(items[4].module_id(), Some(ModuleId::Storage));
    assert_eq!(items[5].module_id(), Some(ModuleId::Network));
    assert_eq!(items[6].module_id(), Some(ModuleId::Battery));
    assert_eq!(items[7].module_id(), None);
    assert_eq!(items[7].display_name(), "Separator");

    let temp_sensor = TopBarItem::FanSensor(FanSensorPillConfig {
        target: FanSensorTarget::SpecificSensor(String::from("spd5118/10-0050/temp1")),
        ..FanSensorPillConfig::default()
    });
    assert_eq!(temp_sensor.module_id(), Some(ModuleId::Thermal));

    // Separator::set_enabled(false) is a no-op.
    items[7].set_enabled(false);
    assert!(items[7].is_enabled());

    // Disabling a pill excludes its PollMask bits, CoretempMode::AllCores, and width.
    let mut maxcore_cpu = TopBarItem::Cpu(CpuPillConfig {
        temp_mode: CpuTempDisplay::MaxCore,
        show_freq: true,
        ..CpuPillConfig::default()
    });
    let mut slow_fan = TopBarItem::FanSensor(FanSensorPillConfig::default());
    let enabled_bar = TopBarConfig {
        items: vec![maxcore_cpu.clone(), slow_fan.clone()],
        container_style: PillContainerStyle::Unified,
        ..TopBarConfig::default()
    };
    let enabled_plan = enabled_bar.required_poll_mask(false, None);
    assert!(
        enabled_plan
            .mask
            .contains(PollMask::CPU | PollMask::CPU_FREQ | PollMask::HWMON_SLOW)
    );
    assert_eq!(enabled_plan.coretemp_mode, CoretempMode::AllCores);
    assert!(enabled_bar.estimate_bar_width_px(&UnitsConfig::default()) > 0.0);

    maxcore_cpu.set_enabled(false);
    slow_fan.set_enabled(false);
    let disabled_bar = TopBarConfig {
        items: vec![maxcore_cpu, slow_fan],
        container_style: PillContainerStyle::Unified,
        ..TopBarConfig::default()
    };
    let disabled_plan = disabled_bar.required_poll_mask(false, None);
    assert_eq!(disabled_plan, pulse_config::PollPlan::EMPTY);
    assert!(
        (disabled_bar.estimate_bar_width_px(&UnitsConfig::default()) - 0.0).abs() < 1e-6,
        "all-disabled bar must reserve 0 px including Unified outer_chrome"
    );
}

#[test]
fn estimate_bar_width_collapses_orphaned_separators_and_disabled_presets() {
    // 1. Disabling all pills in any of the 5 LayoutPreset::ALL collapses orphaned separators to 0 px.
    let units = UnitsConfig::default();
    for preset in LayoutPreset::ALL {
        let mut bar = TopBarConfig::default();
        bar.apply_preset(preset);
        for item in &mut bar.items {
            item.set_enabled(false);
        }
        assert!(
            (bar.estimate_bar_width_px(&units) - 0.0).abs() < 1e-6,
            "preset {preset:?} with all pills disabled must estimate 0 px (got {})",
            bar.estimate_bar_width_px(&units)
        );
    }

    // 2. Leading, trailing, and consecutive separators collapse around disabled pills.
    let cpu_only = TopBarConfig {
        items: vec![TopBarItem::Cpu(CpuPillConfig::default())],
        container_style: PillContainerStyle::Individual,
        ..TopBarConfig::default()
    };
    let collapsed_cpu = TopBarConfig {
        items: vec![
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Cpu(CpuPillConfig::default()),
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Separator(SeparatorStyle::Dot),
            TopBarItem::Gpu(GpuPillConfig {
                enabled: false,
                ..GpuPillConfig::default()
            }),
            TopBarItem::Separator(SeparatorStyle::Pipe),
        ],
        container_style: PillContainerStyle::Individual,
        ..TopBarConfig::default()
    };
    assert!(
        (collapsed_cpu.estimate_bar_width_px(&units) - cpu_only.estimate_bar_width_px(&units))
            .abs()
            < 1e-6,
        "leading/trailing/consecutive separators around disabled pills must collapse to match cpu_only"
    );

    // 3. Consecutive separators bridging two enabled pills collapse to exactly one separator (the first).
    let two_pills_single_sep = TopBarConfig {
        items: vec![
            TopBarItem::Cpu(CpuPillConfig::default()),
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Memory(MemoryPillConfig::default()),
        ],
        container_style: PillContainerStyle::Unified,
        ..TopBarConfig::default()
    };
    let two_pills_multi_sep = TopBarConfig {
        items: vec![
            TopBarItem::Separator(SeparatorStyle::Gap),
            TopBarItem::Cpu(CpuPillConfig::default()),
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Gpu(GpuPillConfig {
                enabled: false,
                ..GpuPillConfig::default()
            }),
            TopBarItem::Separator(SeparatorStyle::Dot),
            TopBarItem::Memory(MemoryPillConfig::default()),
            TopBarItem::Separator(SeparatorStyle::Pipe),
        ],
        container_style: PillContainerStyle::Unified,
        ..TopBarConfig::default()
    };
    assert!(
        (two_pills_multi_sep.estimate_bar_width_px(&units)
            - two_pills_single_sep.estimate_bar_width_px(&units))
        .abs()
            < 1e-6,
        "consecutive separators bridging enabled pills through disabled pills must collapse to one separator"
    );
}

// ============================================================================
// 7. Layout Space-Budget Fitting Engine & Fit-Aware PollMask Pruning
// ============================================================================

#[test]
fn fit_top_bar_horizontal_tight_widths_and_priority_shedding() {
    let units = UnitsConfig::default();

    for preset in [
        LayoutPreset::PerformancePro,
        LayoutPreset::PowerBar,
        LayoutPreset::ThermalWatcher,
    ] {
        for style in [
            PillContainerStyle::Unified,
            PillContainerStyle::Individual,
            PillContainerStyle::Borderless,
        ] {
            for font_scale in [FontScale::Compact, FontScale::Default, FontScale::Large] {
                let mut bar = TopBarConfig::default();
                bar.apply_preset(preset);
                bar.container_style = style;
                bar.font_scale = font_scale;

                let enabled_pills: Vec<usize> = bar
                    .items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, item)| {
                        (!matches!(item, TopBarItem::Separator(_)) && item.is_enabled())
                            .then_some(i)
                    })
                    .collect();

                // Generous budget fits every enabled pill cleanly.
                let full =
                    fit_top_bar_to_budget(&bar, &units, 1200.0, PanelOrientation::Horizontal);
                assert!(full.fits_completely());
                assert!(!full.uses_icon_fallback);
                assert_eq!(full.shed_count(), 0);
                assert!((full.used_px - full.requested_px).abs() < 1e-6);
                assert!(full.used_px > PILL_BORDER_ALLOWANCE_PX + OUTER_CONTAINER_CHROME_PX);

                // Sweep across tight and moderate budgets: used_px MUST never exceed budget_px,
                // and visible pills MUST always be a strict priority prefix of enabled pills.
                for budget in [0.0, 20.0, 80.0, 140.0, 220.0, 320.0, 440.0, 540.0] {
                    let plan =
                        fit_top_bar_to_budget(&bar, &units, budget, PanelOrientation::Horizontal);
                    assert_eq!(plan.orientation, PanelOrientation::Horizontal);
                    assert!(
                        plan.used_px <= plan.budget_px + 1e-6,
                        "used {}px > budget {}px ({preset:?}, {style:?}, {font_scale:?})",
                        plan.used_px,
                        plan.budget_px
                    );
                    assert!((plan.requested_px - full.requested_px).abs() < 1e-6);

                    let visible_pills: Vec<usize> = plan
                        .visible_indices
                        .iter()
                        .copied()
                        .filter(|&i| !matches!(bar.items[i], TopBarItem::Separator(_)))
                        .collect();
                    let mut combined = visible_pills.clone();
                    combined.extend_from_slice(&plan.shed_for_space_indices);
                    assert_eq!(
                        combined, enabled_pills,
                        "visible pills + shed pills must preserve exact enabled priority order"
                    );
                    for &idx in &plan.visible_indices {
                        assert!(plan.is_visible(idx));
                        assert!(!plan.is_shed(idx));
                    }
                    for &idx in &plan.shed_for_space_indices {
                        assert!(plan.is_shed(idx));
                        assert!(!plan.is_visible(idx));
                    }
                }
            }
        }
    }
}

#[test]
fn fit_top_bar_vertical_panel_height_limits_and_cross_axis() {
    let units = UnitsConfig::default();
    let mut bar = TopBarConfig::default();
    bar.apply_preset(LayoutPreset::PowerBar);

    for cross_w in [24.0_f32, 32.0, 40.0, 56.0] {
        let full = fit_top_bar_to_budget_with_cross(
            &bar,
            &units,
            1200.0,
            PanelOrientation::Vertical,
            cross_w,
        );
        assert!(full.fits_completely());
        assert_eq!(full.orientation, PanelOrientation::Vertical);
        assert!(full.requested_px > 180.0);

        // Tight vertical height (e.g. 200 px) sheds bottom pills and never exceeds budget.
        let tight = fit_top_bar_to_budget_with_cross(
            &bar,
            &units,
            200.0,
            PanelOrientation::Vertical,
            cross_w,
        );
        assert_eq!(tight.orientation, PanelOrientation::Vertical);
        assert!(tight.used_px <= 200.0);
        assert!(tight.shed_count() > 0);
        assert!(!tight.fits_completely());
        assert!(!tight.uses_icon_fallback);
        assert_ne!(tight.visible_indices, [] as [usize; 0]);

        // Ultra-tight height (< single pill height) activates compact clickable icon fallback.
        let tiny = fit_top_bar_to_budget_with_cross(
            &bar,
            &units,
            20.0,
            PanelOrientation::Vertical,
            cross_w,
        );
        assert!(tiny.uses_icon_fallback);
        assert_eq!(tiny.visible_indices, [] as [usize; 0]);
        assert_eq!(tiny.shed_count(), 6);
        assert!((tiny.used_px - 0.0).abs() < 1e-6);
    }

    // Non-finite or non-positive cross_axis_px falls back safely without panicking.
    let safe_nan =
        fit_top_bar_to_budget_with_cross(&bar, &units, 240.0, PanelOrientation::Vertical, f32::NAN);
    assert!(safe_nan.used_px.is_finite() && safe_nan.used_px <= 240.0);
}

#[test]
fn fit_top_bar_prunes_orphaned_separators_excludes_disabled_and_handles_degenerate_budgets() {
    let units = UnitsConfig::default();
    let bar = TopBarConfig {
        items: vec![
            TopBarItem::Separator(SeparatorStyle::Pipe), // 0: leading -> prune
            TopBarItem::Gpu(GpuPillConfig {
                enabled: false, // 1: disabled -> never visible or shed
                ..GpuPillConfig::default()
            }),
            TopBarItem::Separator(SeparatorStyle::Dot), // 2: still leading -> prune
            TopBarItem::Cpu(CpuPillConfig::default()),  // 3: enabled pill #1
            TopBarItem::Separator(SeparatorStyle::Pipe), // 4: bridging sep
            TopBarItem::Separator(SeparatorStyle::Gap), // 5: duplicate sep -> prune
            TopBarItem::Battery(BatteryPillConfig {
                enabled: false, // 6: disabled -> never visible or shed
                ..BatteryPillConfig::default()
            }),
            TopBarItem::Separator(SeparatorStyle::Dot), // 7: duplicate sep -> prune
            TopBarItem::Memory(MemoryPillConfig::default()), // 8: enabled pill #2
            TopBarItem::Separator(SeparatorStyle::Pipe), // 9: trailing -> prune
        ],
        container_style: PillContainerStyle::Individual,
        ..TopBarConfig::default()
    };

    // 1. Full budget: only [3, 4, 8] visible; disabled pills [1, 6] never shed or visible.
    let full = bar.fit_to_budget(&units, 800.0, PanelOrientation::Horizontal);
    assert_eq!(full.visible_indices, vec![3, 4, 8]);
    assert_eq!(full.shed_for_space_indices, Vec::<usize>::new());
    assert!(full.fits_completely());
    assert!(!full.is_shed(1) && !full.is_shed(6));

    // 2. Tight budget fitting pill #1 (3) but NOT pill #2 (8): bridging sep (4) MUST be pruned!
    let cpu_only_budget = full.requested_px - 20.0;
    let one_pill = bar.fit_to_budget(&units, cpu_only_budget, PanelOrientation::Horizontal);
    assert_eq!(one_pill.visible_indices, vec![3]);
    assert_eq!(one_pill.shed_for_space_indices, vec![8]);
    assert!(!one_pill.is_visible(4), "trailing separator must be pruned");
    assert!(
        !one_pill.is_shed(4),
        "separators must never appear in shed_for_space_indices"
    );
    assert!(
        !one_pill.is_shed(1) && !one_pill.is_shed(6),
        "disabled pills must never appear in shed_for_space_indices"
    );
    assert!(!one_pill.uses_icon_fallback);
    assert!(!one_pill.fits_completely());

    // 3. Guaranteed clickable floor + non-finite / <= 0.0 budgets:
    for bad_budget in [
        10.0_f32,
        0.0,
        -50.0,
        f32::NAN,
        f32::NEG_INFINITY,
        f32::INFINITY,
    ] {
        let fallback = bar.fit_to_budget(&units, bad_budget, PanelOrientation::Horizontal);
        assert!(fallback.budget_px.is_finite() && fallback.budget_px >= 0.0);
        assert_eq!(fallback.visible_indices, [] as [usize; 0]);
        assert_eq!(fallback.shed_for_space_indices, vec![3, 8]);
        assert!((fallback.used_px - 0.0).abs() < 1e-6);
        assert!(fallback.uses_icon_fallback);
        assert!(!fallback.fits_completely());
    }

    // 4. Empty / all-disabled / separator-only bar returns empty fit plan with no fallback flag.
    let sep_only = TopBarConfig {
        items: vec![
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Cpu(CpuPillConfig {
                enabled: false,
                ..CpuPillConfig::default()
            }),
        ],
        ..TopBarConfig::default()
    };
    let empty_fit = sep_only.fit_to_budget(&units, 300.0, PanelOrientation::Horizontal);
    assert_eq!(
        empty_fit,
        TopBarFitPlan::empty(300.0, PanelOrientation::Horizontal)
    );
    assert!(empty_fit.fits_completely());
    assert!(!empty_fit.uses_icon_fallback);
    assert_eq!(
        TopBarFitPlan::empty(f32::NAN, PanelOrientation::Vertical).budget_px,
        0.0
    );
}

#[test]
fn required_poll_mask_for_fit_prunes_space_shed_gpu_hwmon_and_maxcore() {
    let units = UnitsConfig::default();
    let cfg = PulseConfig {
        enable_gpu_fdinfo: true,
        top_bar: TopBarConfig {
            items: vec![
                TopBarItem::Cpu(CpuPillConfig {
                    temp_mode: CpuTempDisplay::Package,
                    show_freq: false,
                    ..CpuPillConfig::default()
                }), // 0: stays visible
                TopBarItem::Separator(SeparatorStyle::Pipe),
                TopBarItem::Gpu(GpuPillConfig::default()), // 2: shed on tight budget
                TopBarItem::Separator(SeparatorStyle::Pipe),
                TopBarItem::FanSensor(FanSensorPillConfig::default()), // 4: shed on tight budget
                TopBarItem::Separator(SeparatorStyle::Pipe),
                TopBarItem::Cpu(CpuPillConfig {
                    temp_mode: CpuTempDisplay::MaxCore,
                    show_freq: true,
                    ..CpuPillConfig::default()
                }), // 6: shed on tight budget
            ],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };

    // Full budget keeps all items -> closed plan includes GPU, HWMON_SLOW, CPU_FREQ, AllCores.
    let full_fit = cfg
        .top_bar
        .fit_to_budget(&units, 900.0, PanelOrientation::Horizontal);
    assert!(full_fit.fits_completely());
    let full_plan = cfg.required_poll_plan_for_fit(&full_fit, false, None);
    assert!(full_plan.mask.contains(
        PollMask::CPU
            | PollMask::CPU_FREQ
            | PollMask::GPU_NVML
            | PollMask::GPU_DRM
            | PollMask::HWMON_SLOW
    ));
    assert_eq!(full_plan.coretemp_mode, CoretempMode::AllCores);

    // Tight budget fitting ONLY item 0 (CPU Package): shed GPU, FanSensor, and MaxCore CPU
    // MUST NOT request GPU_NVML, GPU_DRM, HWMON_SLOW, CPU_FREQ, or CoretempMode::AllCores!
    let cpu_only_fit = cfg
        .top_bar
        .fit_to_budget(&units, 180.0, PanelOrientation::Horizontal);
    assert_eq!(cpu_only_fit.visible_indices, vec![0]);
    assert_eq!(cpu_only_fit.shed_for_space_indices, vec![2, 4, 6]);
    let pruned_closed = cfg.required_poll_plan_for_fit(&cpu_only_fit, false, None);
    assert_eq!(pruned_closed.mask, PollMask::CPU);
    assert_eq!(pruned_closed.coretemp_mode, CoretempMode::PackageOnly);
    assert!(!pruned_closed.mask.contains(PollMask::GPU_NVML));
    assert!(!pruned_closed.mask.contains(PollMask::GPU_DRM));
    assert!(!pruned_closed.mask.contains(PollMask::HWMON_SLOW));
    assert!(!pruned_closed.mask.contains(PollMask::CPU_FREQ));

    // When popover opens on TabId::Gpu, tab-required GPU domains still activate cleanly.
    let open_gpu = cfg.required_poll_plan_for_fit(&cpu_only_fit, true, Some(TabId::Gpu));
    assert!(open_gpu.mask.contains(
        PollMask::CPU
            | PollMask::GPU_NVML
            | PollMask::GPU_NVML_PCIE
            | PollMask::GPU_DRM
            | PollMask::GPU_DRM_FDINFO
            | PollMask::POWER_PROFILES
    ));
    assert!(!open_gpu.mask.contains(PollMask::HWMON_SLOW));

    // Icon-fallback fit prunes all bar polling when closed, while preserving opt-in alert rules.
    let icon_fit = cfg
        .top_bar
        .fit_to_budget(&units, 12.0, PanelOrientation::Horizontal);
    assert!(icon_fit.uses_icon_fallback);
    assert_eq!(
        cfg.required_poll_plan_for_fit(&icon_fit, false, None),
        pulse_config::PollPlan::EMPTY
    );

    let mut alert_cfg = cfg;
    alert_cfg.alerts.desktop_notifications = true;
    alert_cfg.alerts.cpu_temp_c.notify = false;
    alert_cfg.alerts.gpu_temp_c.notify = false;
    alert_cfg.alerts.battery_low.notify = true;
    let alert_fallback = alert_cfg.required_poll_plan_for_fit(&icon_fit, false, None);
    assert_eq!(alert_fallback.mask, PollMask::POWER_BATTERY);
    assert!(!alert_fallback.mask.contains(PollMask::GPU_NVML));
}

#[test]
fn device_capabilities_from_snapshot_vm_software_display() {
    // Bare VM with only a software display (`simpledrm`), virtual disk, and zero sensors.
    let mut vm_snap = SystemSnapshot::default();
    vm_snap.cpu.cores.push(CoreSnapshot::default());
    vm_snap.drm_gpus.push(DrmGpuSnapshot {
        driver: String::from("simpledrm"),
        is_software_or_virtual: true,
        act_freq_mhz: Some(0),
        ..DrmGpuSnapshot::default()
    });
    vm_snap.storage.disks.push(DiskIoSnapshot {
        name: String::from("dm-0"),
        kind: DiskKind::Virtual,
        ..DiskIoSnapshot::default()
    });
    vm_snap.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        present: false,
        ..BatterySnapshot::default()
    });

    let vm_caps = DeviceCapabilities::from_snapshot(&vm_snap);
    assert_eq!(vm_caps.core_count, 1);
    assert!(!vm_caps.has_cpu_temp);
    assert!(!vm_caps.has_per_core_temps);
    assert!(!vm_caps.has_cpufreq);
    assert!(!vm_caps.has_nvidia_gpu);
    assert!(!vm_caps.has_rtd3_nvidia_gpu);
    assert!(!vm_caps.has_hardware_drm_gpu);
    assert!(!vm_caps.has_integrated_drm_gpu);
    assert!(!vm_caps.has_discrete_gpu);
    assert!(!vm_caps.has_any_gpu_metrics);
    assert!(!vm_caps.has_gpu_util_or_temp);
    assert!(!vm_caps.has_fans);
    assert!(!vm_caps.has_thermals);
    assert!(!vm_caps.has_hwmon_sensors);
    assert!(!vm_caps.has_battery);
    assert_eq!(vm_caps.battery_count, 0);
    assert!(!vm_caps.has_power_profile);
    assert!(!vm_caps.has_graphics_mode);
    assert!(!vm_caps.has_swap);
    assert!(!vm_caps.has_zram);
    assert!(!vm_caps.has_zswap);
    assert!(!vm_caps.has_physical_storage);
    assert!(!vm_caps.has_smart);
    assert!(!vm_caps.has_active_network);
    assert!(!vm_caps.has_wifi);
}

fn build_hybrid_laptop_snapshot() -> SystemSnapshot {
    let mut laptop = SystemSnapshot::default();
    laptop.cpu.cores = vec![CoreSnapshot::default(); 4];
    laptop.cpu.avg_freq_mhz = Some(2800.0);
    laptop.cpu.coretemp.package_celsius = Some(54.0);
    laptop.cpu.coretemp.core_temps.push(CoreTempReading {
        index: 2,
        label: String::from("Core 0"),
        celsius: 52.0,
        max_celsius: Some(100.0),
        crit_celsius: Some(105.0),
    });
    laptop.nvidia_gpus.push(NvidiaGpuSnapshot {
        power_state: GpuPowerState::SuspendedD3,
        ..NvidiaGpuSnapshot::default()
    });
    laptop.drm_gpus.push(DrmGpuSnapshot {
        driver: String::from("i915"),
        pci_bus_id: String::from("0000:00:02.0"),
        is_integrated: Some(true),
        act_freq_mhz: Some(450),
        ..DrmGpuSnapshot::default()
    });
    let temp_id = SensorId {
        chip_name: String::from("nvme"),
        device_id: String::from("nvme0"),
        kind: SensorKind::Temperature,
        channel: 1,
    };
    let fan_id = SensorId {
        chip_name: String::from("acpi_fan"),
        device_id: String::from("INTC1063:00"),
        kind: SensorKind::Fan,
        channel: 1,
    };
    laptop.hwmon.chips.push(HwmonChip {
        chip_name: String::from("nvme"),
        device_id: String::from("nvme0"),
        sensors: vec![HwmonSensor {
            id: temp_id,
            label: String::from("Composite"),
            value: 41.0,
            min: None,
            max: Some(80.0),
            crit: Some(85.0),
            fault: false,
        }],
        ..HwmonChip::default()
    });
    laptop.hwmon.fans.push(FanReading {
        id: fan_id,
        chip_name: String::from("acpi_fan"),
        device_id: String::from("INTC1063:00"),
        label: String::from("Fan 1"),
        rpm: 1800,
        min_rpm: Some(0),
        max_rpm: Some(5000),
        target_rpm: Some(1900),
        pwm_percent: Some(36.0),
        fault: false,
    });
    laptop.power.batteries.push(BatterySnapshot {
        name: String::from("BAT0"),
        present: true,
        ..BatterySnapshot::default()
    });
    laptop.power.batteries.push(BatterySnapshot {
        name: String::from("BAT1"),
        present: true,
        ..BatterySnapshot::default()
    });
    laptop.power.active_profile = Some(PowerProfile::Balanced);
    laptop.power.graphics_mode = Some(GraphicsMode::Hybrid);
    laptop.memory.swap_total_kib = 8 * 1024 * 1024;
    laptop.memory.zram_devices.push(ZramSnapshot::default());
    laptop.memory.zswap_kib = 64 * 1024;
    laptop.storage.disks.push(DiskIoSnapshot {
        name: String::from("nvme0n1"),
        kind: DiskKind::Nvme,
        ..DiskIoSnapshot::default()
    });
    laptop.storage.smart.push(SmartHealthSnapshot::default());
    laptop.network.primary_interface = Some(String::from("wlan0"));
    laptop.network.interfaces.push(NetworkInterfaceSnapshot {
        name: String::from("wlan0"),
        kind: InterfaceKind::Wifi,
        ..NetworkInterfaceSnapshot::default()
    });
    laptop
}

#[test]
fn device_capabilities_from_snapshot_hybrid_laptop() {
    let laptop = build_hybrid_laptop_snapshot();
    let caps = DeviceCapabilities::from_snapshot(&laptop);
    assert_eq!(caps.core_count, 4);
    assert!(caps.has_cpu_temp);
    assert!(caps.has_per_core_temps);
    assert!(caps.has_cpufreq);
    assert!(caps.has_nvidia_gpu);
    assert!(caps.has_rtd3_nvidia_gpu);
    assert!(caps.has_hardware_drm_gpu);
    assert!(caps.has_integrated_drm_gpu);
    assert!(caps.has_discrete_gpu);
    assert!(caps.has_any_gpu_metrics);
    assert!(caps.has_gpu_util_or_temp);
    assert!(caps.has_fans);
    assert!(caps.has_thermals);
    assert!(caps.has_hwmon_sensors);
    assert!(caps.has_battery);
    assert_eq!(caps.battery_count, 2);
    assert!(caps.has_power_profile);
    assert!(caps.has_graphics_mode);
    assert!(caps.has_swap);
    assert!(caps.has_zram);
    assert!(caps.has_zswap);
    assert!(caps.has_physical_storage);
    assert!(caps.has_smart);
    assert!(caps.has_active_network);
    assert!(caps.has_wifi);
}

#[test]
fn device_capabilities_top_bar_item_support_rules() {
    // Desktop without battery or fans (but with hwmon sensors) and single discrete AMD DRM GPU.
    let desktop_caps = DeviceCapabilities {
        has_hardware_drm_gpu: true,
        has_discrete_gpu: true,
        has_any_gpu_metrics: true,
        has_hwmon_sensors: true,
        has_fans: false,
        has_battery: false,
        ..DeviceCapabilities::default()
    };

    assert!(
        desktop_caps
            .is_top_bar_item_unsupported(&TopBarItem::Battery(BatteryPillConfig::default()))
    );
    assert!(
        !desktop_caps.is_top_bar_item_unsupported(&TopBarItem::Gpu(GpuPillConfig {
            selector: GpuSelector::Dgpu,
            ..GpuPillConfig::default()
        }))
    );
    assert!(
        !desktop_caps.is_top_bar_item_unsupported(&TopBarItem::Gpu(GpuPillConfig {
            selector: GpuSelector::Igpu,
            ..GpuPillConfig::default()
        }))
    );
    assert!(
        !desktop_caps.is_top_bar_item_unsupported(&TopBarItem::Gpu(GpuPillConfig {
            selector: GpuSelector::Auto,
            ..GpuPillConfig::default()
        }))
    );
    assert!(
        desktop_caps.is_top_bar_item_unsupported(&TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::MaxFan,
            ..FanSensorPillConfig::default()
        }))
    );
    assert!(
        desktop_caps.is_top_bar_item_unsupported(&TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::AllFans,
            ..FanSensorPillConfig::default()
        }))
    );
    assert!(
        !desktop_caps.is_top_bar_item_unsupported(&TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::SpecificSensor(
                SensorId {
                    chip_name: String::from("nvme"),
                    device_id: String::from("nvme0"),
                    kind: SensorKind::Temperature,
                    channel: 1,
                }
                .canonical_key(),
            ),
            ..FanSensorPillConfig::default()
        }))
    );
    assert!(!desktop_caps.is_top_bar_item_unsupported(&TopBarItem::Cpu(CpuPillConfig::default())));
    assert!(
        !desktop_caps.is_top_bar_item_unsupported(&TopBarItem::Memory(MemoryPillConfig::default()))
    );
    assert!(
        !desktop_caps
            .is_top_bar_item_unsupported(&TopBarItem::Storage(StoragePillConfig::default()))
    );
    assert!(
        !desktop_caps
            .is_top_bar_item_unsupported(&TopBarItem::Network(NetworkPillConfig::default()))
    );
    assert!(
        !desktop_caps.is_top_bar_item_unsupported(&TopBarItem::Separator(SeparatorStyle::Pipe))
    );

    // VM with zero GPUs and zero hwmon sensors: GPU pills unsupported, fan pills not prematurely flagged.
    let vm_caps = DeviceCapabilities::default();
    for selector in [
        GpuSelector::Dgpu,
        GpuSelector::Igpu,
        GpuSelector::Auto,
        GpuSelector::Both,
    ] {
        assert!(
            vm_caps.is_top_bar_item_unsupported(&TopBarItem::Gpu(GpuPillConfig {
                selector,
                ..GpuPillConfig::default()
            }))
        );
    }
    assert!(
        !vm_caps
            .is_top_bar_item_unsupported(&TopBarItem::FanSensor(FanSensorPillConfig::default()))
    );
}

#[test]
fn fit_top_bar_with_visibility_skips_runtime_hidden_and_collapses_separators() {
    let units = UnitsConfig::default();
    let bar = TopBarConfig {
        items: vec![
            TopBarItem::Cpu(CpuPillConfig::default()),         // 0
            TopBarItem::Separator(SeparatorStyle::Pipe),       // 1
            TopBarItem::Battery(BatteryPillConfig::default()), // 2 (runtime hidden on desktop)
            TopBarItem::Separator(SeparatorStyle::Pipe),       // 3 (should collapse with sep 1)
            TopBarItem::Memory(MemoryPillConfig::default()),   // 4
        ],
        ..TopBarConfig::default()
    };

    // Fit CPU + Sep + Memory exactly; without runtime hiding, Battery would push Memory into shed.
    let no_bat_bar = TopBarConfig {
        items: vec![
            TopBarItem::Cpu(CpuPillConfig::default()),
            TopBarItem::Separator(SeparatorStyle::Pipe),
            TopBarItem::Memory(MemoryPillConfig::default()),
        ],
        ..TopBarConfig::default()
    };
    let tight_budget = no_bat_bar
        .fit_to_budget(&units, 900.0, PanelOrientation::Horizontal)
        .used_px;

    let without_hiding = bar.fit_to_budget(&units, tight_budget, PanelOrientation::Horizontal);
    assert!(!without_hiding.fits_completely());
    assert!(without_hiding.is_shed(4));

    let with_hiding = fit_top_bar_to_budget_with_visibility(
        &bar,
        &units,
        tight_budget,
        PanelOrientation::Horizontal,
        36.0,
        &[false, false, true, false, false],
    );
    assert!(with_hiding.fits_completely());
    assert_eq!(with_hiding.visible_indices, vec![0, 1, 4]);
    assert_eq!(with_hiding.shed_for_space_indices, Vec::<usize>::new());
    assert!((with_hiding.used_px - tight_budget).abs() < 1e-3);

    // When every enabled pill is runtime-hidden, return an empty fit WITHOUT icon fallback
    // so transiently hidden pills can still keep lightweight wake-up polling.
    let all_hidden = bar.fit_to_budget_with_visibility(
        &units,
        tight_budget,
        PanelOrientation::Horizontal,
        36.0,
        &[true, false, true, false, true],
    );
    assert_eq!(all_hidden.visible_indices, Vec::<usize>::new());
    assert_eq!(all_hidden.shed_for_space_indices, Vec::<usize>::new());
    assert!(!all_hidden.uses_icon_fallback);
    assert_eq!(all_hidden.used_px, 0.0);
}

#[test]
fn required_poll_plan_with_context_preserves_transient_hidden_and_gates_capabilities() {
    let units = UnitsConfig::default();
    let mut cfg = PulseConfig {
        enable_gpu_fdinfo: true,
        top_bar: TopBarConfig {
            items: vec![
                TopBarItem::Cpu(CpuPillConfig::default()), // 0: visible
                TopBarItem::Gpu(GpuPillConfig {
                    d3_sleep_mode: D3SleepMode::HidePill,
                    ..GpuPillConfig::default()
                }), // 1: transiently hidden (D3 HidePill)
                TopBarItem::Network(NetworkPillConfig::default()), // 2: space-shed
            ],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };
    cfg.alerts.desktop_notifications = true;
    cfg.alerts.cpu_usage.notify = false;
    cfg.alerts.cpu_temp_c.notify = true;
    cfg.alerts.gpu_usage.notify = true;
    cfg.alerts.gpu_temp_c.notify = true;
    cfg.alerts.memory_usage.notify = false;
    cfg.alerts.swap_usage.notify = true;
    cfg.alerts.disk_usage.notify = false;
    cfg.alerts.battery_low.notify = true;
    cfg.alerts.sensor_overrides.insert(
        SensorId {
            chip_name: String::from("nvme"),
            device_id: String::from("nvme0"),
            kind: SensorKind::Temperature,
            channel: 1,
        }
        .canonical_key(),
        AlertThreshold {
            warn: 70.0,
            critical: 80.0,
            notify: true,
        },
    );

    let cpu_only_budget = TopBarConfig {
        items: vec![TopBarItem::Cpu(CpuPillConfig::default())],
        ..TopBarConfig::default()
    }
    .fit_to_budget(&units, 900.0, PanelOrientation::Horizontal)
    .used_px;

    let fit = cfg.top_bar.fit_to_budget_with_visibility(
        &units,
        cpu_only_budget,
        PanelOrientation::Horizontal,
        36.0,
        &[false, true, false],
    );
    assert_eq!(fit.visible_indices, vec![0]);
    assert_eq!(fit.shed_for_space_indices, vec![2]);

    let vm_caps = DeviceCapabilities::default();
    let closed_vm =
        cfg.required_poll_plan_for_fit_with_context(&fit, &[1, 2], Some(&vm_caps), false, None);
    assert!(
        closed_vm
            .mask
            .contains(PollMask::CPU | PollMask::GPU_NVML | PollMask::GPU_DRM)
    );
    assert!(!closed_vm.mask.contains(PollMask::NETWORK_IO));
    assert!(!closed_vm.mask.contains(PollMask::POWER_BATTERY));
    assert!(!closed_vm.mask.contains(PollMask::MEMORY));
    assert!(!closed_vm.mask.contains(PollMask::HWMON_SLOW));

    let closed_unknown = cfg.required_poll_plan_for_fit_with_context(&fit, &[1], None, false, None);
    assert!(closed_unknown.mask.contains(
        PollMask::CPU
            | PollMask::GPU_NVML
            | PollMask::GPU_DRM
            | PollMask::MEMORY
            | PollMask::POWER_BATTERY
            | PollMask::HWMON_SLOW
    ));

    let open_vm_gpu = cfg.required_poll_plan_for_fit_with_context(
        &fit,
        &[1],
        Some(&vm_caps),
        true,
        Some(TabId::Gpu),
    );
    assert!(!open_vm_gpu.mask.contains(PollMask::GPU_DRM_FDINFO));

    let drm_caps = DeviceCapabilities {
        has_hardware_drm_gpu: true,
        has_any_gpu_metrics: true,
        ..DeviceCapabilities::default()
    };
    let open_drm_gpu = cfg.required_poll_plan_for_fit_with_context(
        &fit,
        &[1],
        Some(&drm_caps),
        true,
        Some(TabId::Gpu),
    );
    assert!(open_drm_gpu.mask.contains(PollMask::GPU_DRM_FDINFO));
    assert!(!open_drm_gpu.mask.contains(PollMask::POWER_BATTERY));
}

#[test]
fn required_poll_plan_with_context_keeps_single_transient_hidden_pill_awake() {
    let units = UnitsConfig::default();
    let net_only = PulseConfig {
        top_bar: TopBarConfig {
            items: vec![TopBarItem::Network(NetworkPillConfig::default())],
            ..TopBarConfig::default()
        },
        ..PulseConfig::default()
    };
    let net_hidden_fit = net_only.top_bar.fit_to_budget_with_visibility(
        &units,
        500.0,
        PanelOrientation::Horizontal,
        36.0,
        &[true],
    );
    assert!(!net_hidden_fit.uses_icon_fallback);
    let net_plan =
        net_only.required_poll_plan_for_fit_with_context(&net_hidden_fit, &[0], None, false, None);
    assert_eq!(net_plan.mask, PollMask::NETWORK_IO);
}

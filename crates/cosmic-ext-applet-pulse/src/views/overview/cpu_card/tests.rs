// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use std::io::Cursor;

use pulse_config::{PulseConfig, TempUnit, ThemeContext, ThresholdMode};
use pulse_telemetry::{
    CoreSnapshot, CoreTempReading, CoretempSnapshot, LoadAverage, SystemSnapshot,
};

use super::*;
use crate::widgets::charts::{OverviewChartCaches, compute_core_grid_layout};
use pulse_config::{AlertSeverity, AlertThreshold, ColorSpec, ModuleColorOverride, ModuleId};
use pulse_telemetry::HistoryPoint;

fn make_hybrid_24core_snapshot() -> SystemSnapshot {
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(38.4);
    snap.cpu.coretemp = CoretempSnapshot {
        package_celsius: Some(54.2),
        package_max_celsius: Some(100.0),
        package_crit_celsius: Some(105.0),
        core_temps: vec![CoreTempReading {
            index: 2,
            label: String::from("Core 0"),
            celsius: 56.0,
            max_celsius: Some(100.0),
            crit_celsius: Some(105.0),
        }],
    };

    // 8 P-cores (boosting up to 5.4 GHz) + 16 E-cores (cruising at 2.6-3.1 GHz).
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
    snap.cpu.load_avg = Some(LoadAverage {
        one: 2.15,
        five: 1.84,
        fifteen: 1.42,
        runnable_entities: 3,
        total_entities: 1_240,
    });
    snap
}

#[test]
fn cleans_real_world_intel_amd_and_arm_cpu_model_names() {
    assert_eq!(
        clean_cpu_model_name("Intel(R) Core(TM) Ultra 9 275HX").as_deref(),
        Some("Intel Core Ultra 9 275HX")
    );
    assert_eq!(
        clean_cpu_model_name("AMD Ryzen 9 9950X 16-Core Processor").as_deref(),
        Some("AMD Ryzen 9 9950X")
    );
    assert_eq!(
        clean_cpu_model_name("Intel(R) Core(TM) i7-10750H CPU @ 2.60GHz").as_deref(),
        Some("Intel Core i7-10750H")
    );
    assert_eq!(
        clean_cpu_model_name("13th Gen Intel(R) Core(TM) i7-13700H").as_deref(),
        Some("Intel Core i7-13700H")
    );
    assert_eq!(
        clean_cpu_model_name("AMD Ryzen 7 7840U w/ Radeon 780M Graphics").as_deref(),
        Some("AMD Ryzen 7 7840U")
    );
    assert_eq!(
        clean_cpu_model_name("AMD Ryzen 5 5600G with Radeon Graphics").as_deref(),
        Some("AMD Ryzen 5 5600G")
    );
    assert_eq!(
        clean_cpu_model_name("Intel(R) Core(TM) 7 processor 150U").as_deref(),
        Some("Intel Core 7 150U")
    );
    assert_eq!(
        clean_cpu_model_name("Intel® Core™ i9-14900K").as_deref(),
        Some("Intel Core i9-14900K")
    );
    assert_eq!(
        clean_cpu_model_name("AMD Ryzen Threadripper PRO 7985WX 64-Cores").as_deref(),
        Some("AMD Ryzen Threadripper PRO 7985WX")
    );
    assert_eq!(clean_cpu_model_name("   \t  "), None);
}

#[test]
fn truncates_overlong_cpu_model_names_cleanly_for_single_line_card() {
    // 24-char flagship Ultra 9 fits completely alongside `24c` without ellipsis.
    assert_eq!(
        truncate_ellipsis("Intel Core Ultra 9 275HX", MAX_MODEL_CHARS_WITH_CORES),
        "Intel Core Ultra 9 275HX"
    );
    // 33-char Threadripper truncates neatly with no dangling space before ellipsis.
    let truncated = truncate_ellipsis(
        "AMD Ryzen Threadripper PRO 7985WX",
        MAX_MODEL_CHARS_WITH_CORES,
    );
    assert!(truncated.chars().count() <= MAX_MODEL_CHARS_WITH_CORES);
    assert!(truncated.ends_with('…'));
    assert!(!truncated.ends_with(" …"));
}

#[test]
fn parses_proc_cpuinfo_x86_and_arm_without_matching_numeric_processor_id() {
    let x86 = "\
processor\t: 0
vendor_id\t: GenuineIntel
model name\t: Intel(R) Core(TM) Ultra 9 275HX
cpu MHz\t\t: 2400.000
";
    assert_eq!(
        parse_proc_cpuinfo_reader(Cursor::new(x86)).as_deref(),
        Some("Intel(R) Core(TM) Ultra 9 275HX")
    );

    let arm = "\
processor\t: 0
BogoMIPS\t: 108.00
Features\t: fp asimd
Hardware\t: BCM2835
Model\t\t: Raspberry Pi 5 Model B
";
    assert_eq!(
        parse_proc_cpuinfo_reader(Cursor::new(arm)).as_deref(),
        Some("Raspberry Pi 5 Model B")
    );

    let numeric_only = "processor\t: 0\nprocessor\t: 1\n";
    assert_eq!(parse_proc_cpuinfo_reader(Cursor::new(numeric_only)), None);
}

#[test]
fn hybrid_24core_snapshot_extracts_boost_avg_ghz_and_2x12_grid() {
    let snap = make_hybrid_24core_snapshot();
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let history = vec![
        HistoryPoint {
            cpu_percent: None,
            ..Default::default()
        },
        HistoryPoint {
            cpu_percent: Some(22.0),
            ..Default::default()
        },
        HistoryPoint {
            cpu_percent: Some(38.4),
            ..Default::default()
        },
    ];

    let ctx = OverviewContext::new(
        &config,
        &snap,
        &history,
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_cpu_card_model(&ctx, Some("Intel(R) Core(TM) Ultra 9 275HX"));

    assert_eq!(model.model_display, "Intel Core Ultra 9 275HX");
    assert_eq!(model.core_badge.as_deref(), Some("24c"));
    assert_eq!(model.usage_text, "38%");
    assert_eq!(model.temp_text.as_deref(), Some("54°C"));
    assert_eq!(model.primary_freq_text, "5.4 GHz");
    assert_eq!(model.secondary_meta_text.as_deref(), Some("avg 3.4 GHz"));
    assert!(model.has_live_freq);
    assert_eq!(model.overall_severity, AlertSeverity::Normal);
    assert!(model.colors.card_accent_border.is_none());

    // Sparkline skips initial `None` warm-up sample and retains the 2 live points.
    assert_eq!(model.sparkline_series.len(), 2);
    assert_eq!(model.core_values.len(), 24);
    assert_eq!(compute_core_grid_layout(model.core_values.len()), (2, 12));
    assert!(model.a11y_description.contains("Intel Core Ultra 9 275HX"));
    assert!(model.a11y_description.contains("38%"));
    assert!(model.a11y_description.contains("54°C"));
    assert!(model.a11y_description.contains("5.4 GHz"));
    assert!(model.a11y_description.contains("24 cores"));
}

#[test]
fn derives_boost_and_avg_freq_from_per_core_khz_when_aggregates_missing() {
    let mut snap = make_hybrid_24core_snapshot();
    snap.cpu.avg_freq_mhz = None;
    snap.cpu.max_freq_mhz = None;
    // Take one E-core offline and verify offline cores do not pollute boost/avg math.
    snap.cpu.cores[23].online = false;
    snap.cpu.cores[23].freq_khz = Some(9_900_000);

    let freq = extract_cpu_frequencies(&snap.cpu);
    assert_eq!(freq.peak_mhz, Some(5_400.0));
    let avg = freq
        .avg_mhz
        .expect("avg should derive from 23 online cores");
    assert!(avg > 3_400.0 && avg < 3_500.0, "unexpected avg {avg}");
    assert!(freq.show_distinct_avg);

    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_cpu_card_model(&ctx, Some("Intel(R) Core(TM) Ultra 9 275HX"));
    assert_eq!(model.core_badge.as_deref(), Some("23/24c"));
    // Empty history_60s falls back to seeding 1 live point from snapshot usage.
    assert_eq!(model.sparkline_series.len(), 1);
    assert_eq!(model.core_values.as_slice()[23], 0.0);
}

#[test]
fn honors_fahrenheit_units_and_threshold_colors_for_warn_and_critical() {
    let mut snap = make_hybrid_24core_snapshot();
    snap.cpu.usage_percent = Some(93.0);
    snap.cpu.coretemp.package_celsius = Some(92.0);

    let mut config = PulseConfig::default();
    config.units.temp = TempUnit::Fahrenheit;
    config.alerts.cpu_usage = AlertThreshold::new(70.0, 90.0, false);
    config.alerts.cpu_temp_c = AlertThreshold::new(75.0, 88.0, false);

    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let expected_colors = ctx.module_colors(ModuleId::Cpu, None);
    let model = build_cpu_card_model(&ctx, Some("AMD Ryzen 9 9950X 16-Core Processor"));

    assert_eq!(model.temp_text.as_deref(), Some("198°F"));
    assert_eq!(model.usage_severity, AlertSeverity::Critical);
    assert_eq!(model.temp_severity, AlertSeverity::Critical);
    assert_eq!(model.overall_severity, AlertSeverity::Critical);
    assert_eq!(model.colors.temp_badge, expected_colors.critical);
    assert_eq!(model.colors.usage_text, expected_colors.critical);
    assert_eq!(model.colors.icon, expected_colors.critical);
    assert_eq!(model.sparkline_config.stroke, expected_colors.critical);
    assert_eq!(
        model.colors.card_accent_border,
        Some(expected_colors.critical)
    );
    assert!((model.core_grid_config.warn_ratio - 0.70).abs() < 0.001);
    assert!((model.core_grid_config.critical_ratio - 0.90).abs() < 0.001);
    assert!(model.a11y_description.contains("critical"));

    // Warning-only temp (normal usage) tints temp pill & card border with warn color.
    snap.cpu.usage_percent = Some(25.0);
    snap.cpu.coretemp.package_celsius = Some(78.0);
    let warn_ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let warn_model = build_cpu_card_model(&warn_ctx, Some("AMD Ryzen 9 9950X"));
    assert_eq!(warn_model.usage_severity, AlertSeverity::Normal);
    assert_eq!(warn_model.temp_severity, AlertSeverity::Warn);
    assert_eq!(warn_model.colors.temp_badge, expected_colors.warn);
    assert_eq!(warn_model.colors.usage_text, expected_colors.primary_text);
    assert_eq!(
        warn_model.colors.card_accent_border,
        Some(expected_colors.warn)
    );
    assert!(warn_model.a11y_description.contains("warning"));
}

#[test]
fn honors_custom_threshold_color_override_and_core_temp_fallback() {
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(50.0);
    snap.cpu.coretemp.package_celsius = None;
    snap.cpu.coretemp.core_temps = vec![
        CoreTempReading {
            index: 2,
            label: String::from("Core 0"),
            celsius: 62.0,
            max_celsius: None,
            crit_celsius: None,
        },
        CoreTempReading {
            index: 6,
            label: String::from("Core 1"),
            celsius: 81.0,
            max_celsius: None,
            crit_celsius: None,
        },
    ];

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

    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_cpu_card_model(&ctx, Some("AMD Ryzen 9 9950X"));

    // Falls back to hottest core temp (81°C >= 75°C warn threshold) and resolves custom threshold.
    assert_eq!(model.temp_text.as_deref(), Some("81°C"));
    assert_eq!(model.colors.temp_badge, custom_warn);
    assert_eq!(model.colors.usage_text, custom_normal);
}

#[test]
fn empty_and_missing_sensors_fallback_gracefully() {
    let snap = SystemSnapshot::default();
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_light(),
        &caches,
        false,
    );
    let model = build_cpu_card_model(&ctx, None);
    let expected_colors = ctx.module_colors(ModuleId::Cpu, None);

    assert_eq!(model.model_display, "Processor");
    assert!(model.core_badge.is_none());
    assert_eq!(model.usage_text, "--%");
    assert_eq!(model.temp_text, None);
    assert_eq!(model.colors.temp_badge, expected_colors.secondary_text);
    assert_eq!(model.primary_freq_text, "-- GHz");
    assert_eq!(model.secondary_meta_text.as_deref(), Some("sampling…"));
    assert!(!model.has_live_freq);
    assert!(model.sparkline_series.is_empty());
    assert!(model.core_values.is_empty());
    assert!(model.colors.card_accent_border.is_none());

    // Verify the view builds cleanly without panicking on empty telemetry.
    let _element = view(&ctx);
}

#[test]
fn sub_ghz_frequency_and_identical_avg_fallback_to_load_avg() {
    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(5.0);
    snap.cpu.avg_freq_mhz = Some(800.0);
    snap.cpu.max_freq_mhz = Some(820.0);
    snap.cpu.load_avg = Some(LoadAverage {
        one: 0.42,
        five: 0.38,
        fifteen: 0.30,
        runnable_entities: 1,
        total_entities: 500,
    });

    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_cpu_card_model(&ctx, Some("Intel(R) N100"));

    assert_eq!(model.primary_freq_text, "820 MHz");
    assert_eq!(model.secondary_meta_text.as_deref(), Some("load 0.42"));
    assert_eq!(fmt_card_freq(Some(999.7)), "1.0 GHz");
    assert_eq!(fmt_card_freq(Some(f32::NAN)), "-- GHz");
}

#[test]
fn arm64_midr_decoding_and_vm_no_cpufreq_load_promotion() {
    // Ampere Altra / System76 Thelio Astra ARM64 `/proc/cpuinfo` without `model name`:
    let arm_cpuinfo = "\
processor\t: 0
BogoMIPS\t: 50.00
Features\t: fp asimd evtstrm aes pmull sha1 sha2 crc32 atomics
CPU implementer\t: 0x41
CPU architecture: 8
CPU variant\t: 0x3
CPU part\t: 0xd0c
CPU revision\t: 1
";
    assert_eq!(
        parse_proc_cpuinfo_reader(std::io::Cursor::new(arm_cpuinfo)).as_deref(),
        Some("ARM Neoverse N1")
    );

    // Numeric x86 `model : 181` line must NOT hijack fallback when `model name` is absent:
    let numeric_model_only = "\
processor\t: 0
model\t\t: 181
CPU implementer\t: 0x41
CPU part\t: 0xd49
";
    assert_eq!(
        parse_proc_cpuinfo_reader(std::io::Cursor::new(numeric_model_only)).as_deref(),
        Some("ARM Neoverse N2")
    );

    // VM / restricted kernel without cpufreq or CPU temperature promotes 1m & 5m load averages.
    let mut vm_snap = SystemSnapshot::default();
    vm_snap.cpu.usage_percent = Some(22.0);
    vm_snap.cpu.load_avg = Some(LoadAverage {
        one: 1.25,
        five: 0.90,
        fifteen: 0.70,
        runnable_entities: 2,
        total_entities: 310,
    });
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let ctx = OverviewContext::new(
        &config,
        &vm_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let model = build_cpu_card_model(&ctx, Some("QEMU Virtual CPU version 2.5+"));
    assert_eq!(model.temp_text, None);
    assert!(!model.has_live_freq);
    assert_eq!(model.primary_freq_text, "load 1.25");
    assert_eq!(model.secondary_meta_text.as_deref(), Some("5m 0.90"));
    let _el = view(&ctx);
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction, `hwmon` chip grouping/classification, and fan summary
//! builders for `TabId::Sensors`.

use std::collections::BTreeSet;

use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, ResolvedModuleColors, Rgba8, TempUnit,
};
use pulse_telemetry::{
    FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot, SensorKind,
};

use crate::fl;
use crate::views::overview::fans_thermals_card::{
    has_duplicate_generic_fan_labels, is_generic_channel_label,
};
use crate::views::tabs::{TabContext, is_sensor_pinned, truncate_ellipsis};
use crate::widgets::charts::MAX_TAB_SENSOR_FAN_GAUGES;
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
    severity_color,
};

use super::range::{
    compute_fan_gauge_ratio, compute_sensor_range, evaluate_override_rule,
    evaluate_sensor_severity, format_sensor_value, sanitize_hw_bounds,
};
use super::{ChipCategory, ChipGroupModel, FanSummaryModel, SensorRowModel, SensorsTabModel};

/// Maximum characters rendered for a chip card header title inside the 440 px popover.
const CHIP_HEADER_MAX_CHARS: usize = 26;

/// Maximum characters rendered for an individual sensor row label inside the 440 px popover.
const SENSOR_LABEL_MAX_CHARS: usize = 24;

/// Maximum characters rendered for a sensor row label when a Warn/Crit/Fault badge is inline.
const SENSOR_LABEL_BADGED_MAX_CHARS: usize = 20;

/// Maximum characters rendered for a fan label inside a 2-column Top Fans tile.
const FAN_TILE_LABEL_MAX_CHARS: usize = 18;

/// Maximum characters rendered for a chip-name fallback subtitle inside a 2-column Top Fans tile.
const FAN_TILE_SUBTITLE_MAX_CHARS: usize = 12;

type ChipSortEntry = (ChipCategory, String, String, String, ChipGroupModel);

fn compare_chip_sort_entries(a: &ChipSortEntry, b: &ChipSortEntry) -> std::cmp::Ordering {
    a.0.cmp(&b.0)
        .then_with(|| a.1.cmp(&b.1))
        .then_with(|| a.2.cmp(&b.2))
        .then_with(|| a.3.cmp(&b.3))
}

pub(super) fn build_sensors_tab_model(ctx: &TabContext<'_>) -> SensorsTabModel {
    let hwmon = &ctx.snapshot.hwmon;
    let fan_colors = ctx.module_colors(ModuleId::Fan, None);
    let thermal_colors = ctx.module_colors(ModuleId::Thermal, None);

    let fans = build_fan_summaries(hwmon, ctx, &fan_colors);
    let fans_worst_severity = fans
        .iter()
        .map(|f| f.severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);
    let fans_accent_border = severity_border(fans_worst_severity, fan_colors);

    let (chips, total_visible_sensors) =
        build_chip_groups(hwmon, ctx, &fan_colors, &thermal_colors);

    let mut all_raw_keys: BTreeSet<String> = BTreeSet::new();
    let mut hidden_keys: BTreeSet<String> = BTreeSet::new();
    for chip in &hwmon.chips {
        for sensor in &chip.sensors {
            let key = sensor.id.canonical_key();
            if ctx.config.is_sensor_id_hidden(&sensor.id) {
                hidden_keys.insert(key.clone());
            }
            all_raw_keys.insert(key);
        }
    }
    for fan in &hwmon.fans {
        let key = fan.id.canonical_key();
        if ctx.config.is_sensor_id_hidden(&fan.id) {
            hidden_keys.insert(key.clone());
        }
        all_raw_keys.insert(key);
    }

    SensorsTabModel {
        fans,
        fans_worst_severity,
        fans_accent_border,
        chips,
        total_visible_sensors,
        total_raw_sensors: all_raw_keys.len(),
        hidden_sensor_count: hidden_keys.len(),
        fan_colors,
        thermal_colors,
    }
}

fn build_fan_summaries(
    hwmon: &HwmonSnapshot,
    ctx: &TabContext<'_>,
    base_fan_colors: &ResolvedModuleColors,
) -> Vec<FanSummaryModel> {
    let visible: Vec<&FanReading> = hwmon
        .fans
        .iter()
        .filter(|fan| !ctx.config.is_sensor_id_hidden(&fan.id))
        .collect();

    if visible.is_empty() {
        return Vec::new();
    }

    let duplicate_generic = has_duplicate_generic_fan_labels(&visible);
    let ov = merged_module_override(&ctx.config.theme, ModuleId::Fan);
    let stroke_threshold = is_threshold_override(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_override(ov.primary_text.as_ref());

    let mut out = Vec::with_capacity(visible.len());
    for (vis_idx, fan) in visible.into_iter().enumerate() {
        let key = fan.id.canonical_key();
        let fallback = fallback_fan_label(fan, vis_idx, duplicate_generic);
        let label = ctx
            .config
            .resolve_sensor_id_label(&fan.id, &fallback)
            .to_owned();
        let display_label = truncate_ellipsis(&label, FAN_TILE_LABEL_MAX_CHARS);
        let ratio = compute_fan_gauge_ratio(fan);
        let subtitle = format_fan_subtitle(fan);

        let (severity, colors) = if fan.fault {
            (AlertSeverity::Critical, *base_fan_colors)
        } else if let Some(rule) = ctx.config.alerts.sensor_overrides.get(&key) {
            #[allow(clippy::cast_precision_loss)]
            let rpm_f = fan.rpm as f32;
            let sev = evaluate_override_rule(*rule, rpm_f);
            let metric = MetricThresholdInput::new(rpm_f, rule.warn, rule.critical);
            (sev, ctx.module_colors(ModuleId::Fan, Some(metric)))
        } else if let Some(max_rpm) = fan.max_rpm.filter(|&m| m > 0)
            && fan.rpm >= max_rpm
        {
            (AlertSeverity::Warn, *base_fan_colors)
        } else {
            (AlertSeverity::Normal, *base_fan_colors)
        };

        let stroke = resolve_severity_color(
            colors.graph_stroke,
            colors.warn,
            colors.critical,
            severity,
            stroke_threshold,
        );
        let value_color = resolve_severity_color(
            colors.primary_text,
            colors.warn,
            colors.critical,
            severity,
            text_threshold,
        );
        let label_color = severity_color(severity, colors, colors.primary_text);

        let pinned = is_sensor_pinned(ctx.config, &key);
        let pin_a11y_description = pin_button_a11y_description(&label, pinned);

        out.push(FanSummaryModel {
            cache_slot: (vis_idx < MAX_TAB_SENSOR_FAN_GAUGES).then_some(vis_idx),
            canonical_key: key,
            label,
            display_label,
            subtitle,
            rpm: fan.rpm,
            pwm_percent: fan.pwm_percent.filter(|p| p.is_finite()),
            ratio,
            severity,
            stroke,
            value_color,
            label_color,
            pinned,
            pin_a11y_description,
        });
    }

    out
}

fn build_chip_groups(
    hwmon: &HwmonSnapshot,
    ctx: &TabContext<'_>,
    fan_colors: &ResolvedModuleColors,
    thermal_colors: &ResolvedModuleColors,
) -> (Vec<ChipGroupModel>, usize) {
    let mut chips_out: Vec<ChipSortEntry> = Vec::with_capacity(hwmon.chips.len());
    let mut total_visible_sensors = 0_usize;

    for chip in &hwmon.chips {
        let visible_sensors: Vec<&HwmonSensor> = chip
            .sensors
            .iter()
            .filter(|sensor| !ctx.config.is_sensor_id_hidden(&sensor.id))
            .collect();

        if visible_sensors.is_empty() {
            continue;
        }

        let category = classify_chip_category(chip, &visible_sensors);
        let display_title =
            truncate_ellipsis(&format_chip_header_title(chip), CHIP_HEADER_MAX_CHARS);
        let category_tag = chip_category_tag(chip, category);

        let mut rows = Vec::with_capacity(visible_sensors.len());
        let mut worst_severity = AlertSeverity::Normal;

        for sensor in visible_sensors {
            let row = build_sensor_row(sensor, category, ctx, fan_colors, thermal_colors);
            if row.severity > worst_severity {
                worst_severity = row.severity;
            }
            rows.push(row);
        }

        total_visible_sensors += rows.len();

        let base_chip_accent = match category {
            ChipCategory::Fan | ChipCategory::PowerSupply => fan_colors.icon,
            ChipCategory::Cpu
            | ChipCategory::Gpu
            | ChipCategory::Memory
            | ChipCategory::Storage
            | ChipCategory::Network
            | ChipCategory::ThermalBoard
            | ChipCategory::Other => thermal_colors.icon,
        };

        let icon_color = severity_color(worst_severity, *thermal_colors, base_chip_accent);
        let badge_color =
            severity_color(worst_severity, *thermal_colors, fan_colors.secondary_text);
        let accent_border = severity_border(worst_severity, *thermal_colors);

        let group = ChipGroupModel {
            category,
            chip_name: chip.chip_name.clone(),
            device_id: chip.device_id.clone(),
            display_title,
            category_tag,
            icon: category.icon(),
            icon_color,
            badge_color,
            accent_border,
            worst_severity,
            sensors: rows,
        };

        chips_out.push((
            category,
            chip.chip_name.to_ascii_lowercase(),
            chip.device_id.to_ascii_lowercase(),
            chip.hwmon_dir.to_ascii_lowercase(),
            group,
        ));
    }

    chips_out.sort_unstable_by(compare_chip_sort_entries);

    (
        chips_out
            .into_iter()
            .map(|(_, _, _, _, group)| group)
            .collect(),
        total_visible_sensors,
    )
}

struct ResolvedRowPalette {
    bar_fill: Rgba8,
    bar_track: Rgba8,
    warn_tick: Rgba8,
    crit_tick: Rgba8,
    value: Rgba8,
    label: Rgba8,
    secondary: Rgba8,
}

fn resolve_sensor_row_palette(
    sensor: &HwmonSensor,
    severity: AlertSeverity,
    eval_thresholds: Option<(f32, f32)>,
    ctx: &TabContext<'_>,
    base_fan_colors: &ResolvedModuleColors,
    base_thermal_colors: &ResolvedModuleColors,
) -> ResolvedRowPalette {
    let module_id = match sensor.id.kind {
        SensorKind::Temperature => ModuleId::Thermal,
        SensorKind::Fan
        | SensorKind::Voltage
        | SensorKind::Current
        | SensorKind::Power
        | SensorKind::Pwm => ModuleId::Fan,
    };

    let base_colors = match module_id {
        ModuleId::Thermal => *base_thermal_colors,
        _ => *base_fan_colors,
    };

    let resolved = if !sensor.fault
        && sensor.value.is_finite()
        && let Some((warn, crit)) = eval_thresholds
    {
        let metric = MetricThresholdInput::new(sensor.value, warn, crit);
        ctx.module_colors(module_id, Some(metric))
    } else {
        base_colors
    };

    let ov = merged_module_override(&ctx.config.theme, module_id);
    let stroke_threshold = is_threshold_override(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_override(ov.primary_text.as_ref());

    let bar_fill = resolve_severity_color(
        resolved.graph_stroke,
        resolved.warn,
        resolved.critical,
        severity,
        stroke_threshold && !sensor.fault,
    );
    let value = resolve_severity_color(
        resolved.primary_text,
        resolved.warn,
        resolved.critical,
        severity,
        text_threshold && !sensor.fault,
    );
    let label = severity_color(severity, resolved, resolved.primary_text);

    ResolvedRowPalette {
        bar_fill,
        bar_track: resolved.secondary_text,
        warn_tick: resolved.warn,
        crit_tick: resolved.critical,
        value,
        label,
        secondary: resolved.secondary_text,
    }
}

fn build_sensor_row(
    sensor: &HwmonSensor,
    category: ChipCategory,
    ctx: &TabContext<'_>,
    base_fan_colors: &ResolvedModuleColors,
    base_thermal_colors: &ResolvedModuleColors,
) -> SensorRowModel {
    let canonical_key = sensor.id.canonical_key();
    let channel_tag = format!("{}{}", sensor.id.kind.sysfs_prefix(), sensor.id.channel);
    let fallback_label = if sensor.label.trim().is_empty() {
        channel_tag.as_str()
    } else {
        sensor.label.trim()
    };
    let label = ctx
        .config
        .resolve_sensor_id_label(&sensor.id, fallback_label)
        .to_owned();

    let override_rule = ctx
        .config
        .alerts
        .sensor_overrides
        .get(&canonical_key)
        .copied()
        .filter(|r| r.warn.is_finite() && r.critical.is_finite());

    let (hw_min, hw_max, hw_crit) = sanitize_hw_bounds(sensor);
    let (severity, eval_thresholds) =
        evaluate_sensor_severity(sensor, category, hw_min, hw_max, hw_crit, override_rule);
    let label_max_chars = if sensor.fault || severity != AlertSeverity::Normal {
        SENSOR_LABEL_BADGED_MAX_CHARS
    } else {
        SENSOR_LABEL_MAX_CHARS
    };
    let display_label = truncate_ellipsis(&label, label_max_chars);

    let range = compute_sensor_range(
        sensor.id.kind,
        if sensor.fault { f32::NAN } else { sensor.value },
        hw_min,
        hw_max,
        hw_crit,
        override_rule,
        ctx.config.units.temp,
        sensor.fault,
    );

    let palette = resolve_sensor_row_palette(
        sensor,
        severity,
        eval_thresholds,
        ctx,
        base_fan_colors,
        base_thermal_colors,
    );

    let formatted_value = format_sensor_reading(sensor, ctx.config.units.temp);
    let pinned = is_sensor_pinned(ctx.config, &canonical_key);
    let pin_a11y_description = pin_button_a11y_description(&label, pinned);

    SensorRowModel {
        canonical_key,
        kind: sensor.id.kind,
        channel_tag,
        label,
        display_label,
        formatted_value,
        fault: sensor.fault,
        range,
        severity,
        bar_fill_color: palette.bar_fill,
        bar_track_color: palette.bar_track,
        warn_tick_color: palette.warn_tick,
        crit_tick_color: palette.crit_tick,
        value_color: palette.value,
        label_color: palette.label,
        secondary_color: palette.secondary,
        pinned,
        pin_a11y_description,
    }
}

#[allow(clippy::too_many_lines)]
fn classify_chip_category(chip: &HwmonChip, visible_sensors: &[&HwmonSensor]) -> ChipCategory {
    let lower = chip.chip_name.trim().to_ascii_lowercase();

    if lower == "acpi_fan"
        || lower.ends_with("_fan")
        || lower.starts_with("corsair")
        || lower.starts_with("nzxt")
        || lower.starts_with("kraken")
        || lower.starts_with("aquacomputer")
        || matches!(
            lower.as_str(),
            "octo" | "quadro" | "d5next" | "gigabyte_waterforce"
        )
        || (!visible_sensors.is_empty()
            && visible_sensors
                .iter()
                .all(|s| matches!(s.id.kind, SensorKind::Fan | SensorKind::Pwm)))
    {
        return ChipCategory::Fan;
    }

    if matches!(
        lower.as_str(),
        "coretemp"
            | "k10temp"
            | "k8temp"
            | "zenpower"
            | "zenpower3"
            | "zenpower5"
            | "amd_energy"
            | "fam15h_power"
            | "x86_pkg_temp"
            | "cpu_thermal"
            | "soc_thermal"
            | "brcm_avs_thermal"
            | "raspberrypi_hwmon"
            | "scmi_sensors"
            | "scpi_sensors"
            | "ampere_smpro"
            | "smpro_hwmon"
    ) {
        return ChipCategory::Cpu;
    }

    if chip.bus_class == HwmonBusClass::Gpu
        || matches!(
            lower.as_str(),
            "amdgpu" | "radeon" | "nouveau" | "i915" | "xe" | "nvidia" | "panfrost" | "v3d" | "vc4"
        )
    {
        return ChipCategory::Gpu;
    }

    if matches!(lower.as_str(), "spd5118" | "jc42" | "ee1004") {
        return ChipCategory::Memory;
    }

    if matches!(lower.as_str(), "nvme" | "drivetemp") {
        return ChipCategory::Storage;
    }

    if lower.starts_with("iwlwifi")
        || lower.starts_with("mt79")
        || lower.starts_with("ath")
        || lower.starts_with("rtw")
        || lower.starts_with("r8169")
        || lower.starts_with("igc")
        || lower.starts_with("e1000")
    {
        return ChipCategory::Network;
    }

    if chip.bus_class == HwmonBusClass::PowerSupply
        || lower.starts_with("ucsi")
        || lower.starts_with("bat")
        || lower.starts_with("sbs-")
        || lower.starts_with("hidpp_battery")
        || matches!(lower.as_str(), "ac" | "ac0" | "acad" | "adp0" | "adp1")
    {
        return ChipCategory::PowerSupply;
    }

    if lower == "acpitz"
        || lower.starts_with("pch_")
        || lower.starts_with("int340")
        || lower.starts_with("nct6")
        || lower.starts_with("nct7")
        || lower.starts_with("it87")
        || lower.starts_with("f718")
        || lower.starts_with("w836")
        || lower.starts_with("tuxedo")
        || lower.starts_with("asus")
        || matches!(
            lower.as_str(),
            "system76"
                | "system76_acpi"
                | "thinkpad"
                | "dell_smm"
                | "dell_ddv"
                | "cros_ec"
                | "applesmc"
                | "macsmc_hwmon"
                | "hp"
                | "hp_wmi"
                | "acer_wmi"
                | "msi_ec"
                | "gigabyte_wmi"
                | "lenovo_ec"
                | "legion_hwmon"
        )
    {
        return ChipCategory::ThermalBoard;
    }

    ChipCategory::Other
}

fn chip_category_tag(chip: &HwmonChip, category: ChipCategory) -> Option<String> {
    let lower = chip.chip_name.trim().to_ascii_lowercase();
    match category {
        ChipCategory::Fan => Some(fl!("tab-sensors-tag-fan")),
        ChipCategory::Cpu => Some(fl!("tab-sensors-tag-cpu")),
        ChipCategory::Gpu => Some(fl!("tab-sensors-tag-gpu")),
        ChipCategory::Memory => {
            if lower == "spd5118" {
                Some(fl!("tab-sensors-tag-ddr5"))
            } else {
                Some(fl!("tab-sensors-tag-ram"))
            }
        }
        ChipCategory::Storage => {
            if lower == "nvme" {
                Some(fl!("tab-sensors-tag-nvme"))
            } else {
                Some(fl!("tab-sensors-tag-drive"))
            }
        }
        ChipCategory::Network => {
            if lower.starts_with("iwlwifi")
                || lower.starts_with("mt79")
                || lower.starts_with("ath")
                || lower.starts_with("rtw")
            {
                Some(fl!("tab-sensors-tag-wifi"))
            } else {
                Some(fl!("tab-sensors-tag-nic"))
            }
        }
        ChipCategory::ThermalBoard => {
            if lower == "acpitz" {
                Some(fl!("tab-sensors-tag-acpi"))
            } else {
                Some(fl!("tab-sensors-tag-board"))
            }
        }
        ChipCategory::PowerSupply => {
            if lower.starts_with("ucsi") {
                Some(fl!("tab-sensors-tag-usbc"))
            } else {
                Some(fl!("tab-sensors-tag-power"))
            }
        }
        ChipCategory::Other => None,
    }
}

pub(super) fn format_chip_header_title(chip: &HwmonChip) -> String {
    let raw_name = chip.chip_name.trim();
    let raw_dev = chip.device_id.trim();
    let lower_name = raw_name.to_ascii_lowercase();

    if let Some(port) = raw_name
        .strip_prefix("ucsi_source_psy_")
        .or_else(|| raw_name.strip_prefix("ucsi-source-psy-"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return format!("ucsi · {port}");
    }

    if lower_name == "nvme"
        && let Some(rest) = raw_dev.strip_prefix("nvme")
        && !rest.is_empty()
        && rest.bytes().all(|b| b.is_ascii_digit())
    {
        return raw_dev.to_owned();
    }

    let base_name = if raw_name.is_empty() {
        if chip.hwmon_dir.trim().is_empty() {
            "hwmon"
        } else {
            chip.hwmon_dir.trim()
        }
    } else {
        raw_name
    };

    let dev_is_redundant = raw_dev.is_empty()
        || raw_dev.eq_ignore_ascii_case(base_name)
        || raw_dev.eq_ignore_ascii_case("virtual")
        || (!chip.hwmon_dir.is_empty() && raw_dev.eq_ignore_ascii_case(&chip.hwmon_dir));

    if dev_is_redundant {
        base_name.to_owned()
    } else {
        format!("{base_name} · {raw_dev}")
    }
}

pub(super) fn format_sensor_reading(sensor: &HwmonSensor, temp_unit: TempUnit) -> String {
    if sensor.fault {
        return fl!("tab-sensors-badge-fault");
    }
    format_sensor_value(sensor.id.kind, sensor.value, temp_unit, false)
}

fn format_fan_subtitle(fan: &FanReading) -> String {
    if fan.fault {
        return fl!("tab-sensors-badge-fault");
    }
    let pwm = fan.pwm_percent.filter(|p| p.is_finite());
    let max_rpm = fan.max_rpm.filter(|&m| m > 0);
    let target_rpm = fan.target_rpm.filter(|&t| t > 0);
    match (pwm, target_rpm, max_rpm) {
        (Some(p), _, _) => {
            let percent = format!("{:.0}", p.clamp(0.0, 100.0));
            fl!("tab-sensors-fan-pwm", percent = percent)
        }
        (None, Some(target), _) => fl!("tab-sensors-fan-target", rpm = target),
        (None, None, Some(m)) => fl!("tab-sensors-fan-max", rpm = m),
        (None, None, None) => {
            let chip = fan.chip_name.trim();
            if chip.is_empty() {
                fl!("tab-sensors-fan-tachometer")
            } else {
                truncate_ellipsis(chip, FAN_TILE_SUBTITLE_MAX_CHARS)
            }
        }
    }
}

fn pin_button_a11y_description(label: &str, pinned: bool) -> String {
    if pinned {
        fl!("tab-sensors-unpin-a11y", label = label)
    } else {
        fl!("tab-sensors-pin-a11y", label = label)
    }
}

fn fallback_fan_label(fan: &FanReading, visible_pos: usize, duplicate_generic: bool) -> String {
    let trimmed = fan.label.trim();
    if is_generic_channel_label(trimmed, "fan") {
        if duplicate_generic {
            let index = visible_pos + 1;
            return fl!("tab-sensors-fan-numbered", index = index);
        }
        let num = trimmed
            .get(3..)
            .and_then(|digits| digits.parse::<u32>().ok())
            .filter(|&n| n > 0)
            .or_else(|| (fan.id.channel > 0).then_some(fan.id.channel))
            .unwrap_or_else(|| u32::try_from(visible_pos + 1).unwrap_or(1));
        return fl!("tab-sensors-fan-numbered", index = num);
    }
    trimmed.to_owned()
}

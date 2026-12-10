// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Grouped thermal pill classification, threshold evaluation, fallback labeling, and a11y summary
//! for the Overview Fans & Thermals card.

use std::collections::BTreeMap;

use pulse_config::{
    AlertSeverity, AlertThreshold, MetricThresholdInput, ModuleId, PulseConfig, Rgba8,
};
use pulse_telemetry::{HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot};

use crate::fl;
use crate::format::fmt_temp;
use crate::views::overview::OverviewContext;
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_color,
    truncate_ellipsis,
};

use super::fans::{FanGaugeModel, FanOverflowSummary, is_generic_channel_label};

/// Maximum grouped thermal pills shown inside the 2-column Overview Bento card (`2 × 2`).
pub(super) const MAX_OVERVIEW_THERMAL_PILLS: usize = 4;

/// Minimum plausible hardware thermal threshold in °C (filters bogus `0°C` BIOS sentinels).
const MIN_PLAUSIBLE_TEMP_THRESHOLD_C: f32 = 30.0;

/// Maximum plausible hardware thermal threshold in °C.
const MAX_PLAUSIBLE_TEMP_THRESHOLD_C: f32 = 150.0;

/// Semantic component grouping for Overview thermal summary pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum ThermalGroup {
    Ddr5Dimm,
    Nvme,
    Wifi,
    BoardFallback,
    ComputeFallback,
}

/// Prepared view model for one threshold-colored grouped thermal pill.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ThermalPillModel {
    #[allow(dead_code)]
    pub(super) group: ThermalGroup,
    #[allow(dead_code)]
    pub(super) canonical_key: String,
    pub(super) label: String,
    pub(super) temp_celsius: f32,
    pub(super) formatted_temp: String,
    #[allow(dead_code)]
    pub(super) warn_celsius: f32,
    #[allow(dead_code)]
    pub(super) crit_celsius: f32,
    pub(super) severity: AlertSeverity,
    #[allow(dead_code)]
    pub(super) member_count: usize,
    pub(super) accent_color: Rgba8,
    pub(super) label_color: Rgba8,
    pub(super) value_color: Rgba8,
}

/// Internal candidate temperature sensor with evaluated thresholds and severity.
#[derive(Debug, Clone)]
struct TempCandidate<'a> {
    chip: &'a HwmonChip,
    sensor: &'a HwmonSensor,
    canonical_key: String,
    group: ThermalGroup,
    warn_c: f32,
    crit_c: f32,
    severity: AlertSeverity,
}

/// Classifies an `hwmon` chip into its Overview thermal pill group.
pub(super) fn classify_thermal_group(chip: &HwmonChip) -> ThermalGroup {
    let name = chip.chip_name.trim().to_ascii_lowercase();

    if matches!(name.as_str(), "spd5118" | "jc42" | "ee1004") {
        return ThermalGroup::Ddr5Dimm;
    }

    if matches!(name.as_str(), "nvme" | "drivetemp") {
        return ThermalGroup::Nvme;
    }

    if name.starts_with("iwlwifi")
        || name.starts_with("mt79")
        || name.starts_with("ath")
        || name.starts_with("rtw")
    {
        return ThermalGroup::Wifi;
    }

    if chip.bus_class == HwmonBusClass::Gpu
        || matches!(
            name.as_str(),
            "coretemp"
                | "k10temp"
                | "k8temp"
                | "zenpower"
                | "fam15h_power"
                | "x86_pkg_temp"
                | "cpu_thermal"
                | "soc_thermal"
                | "amdgpu"
                | "radeon"
                | "nouveau"
                | "i915"
                | "xe"
                | "nvidia"
                | "panfrost"
                | "v3d"
                | "vc4"
        )
    {
        return ThermalGroup::ComputeFallback;
    }

    ThermalGroup::BoardFallback
}

const fn default_group_thresholds(group: ThermalGroup) -> (f32, f32) {
    match group {
        ThermalGroup::Ddr5Dimm => (65.0, 80.0),
        ThermalGroup::Nvme => (65.0, 78.0),
        ThermalGroup::Wifi | ThermalGroup::BoardFallback => (70.0, 85.0),
        ThermalGroup::ComputeFallback => (75.0, 90.0),
    }
}

fn plausible_temp_threshold(val: Option<f32>) -> Option<f32> {
    val.filter(|v| {
        v.is_finite()
            && (MIN_PLAUSIBLE_TEMP_THRESHOLD_C..=MAX_PLAUSIBLE_TEMP_THRESHOLD_C).contains(v)
    })
}

/// Resolves effective `(warn_c, crit_c)` thresholds for a temperature sensor:
/// 1. User `config.alerts.sensor_overrides[canonical_key]`
/// 2. Plausible hardware `sensor.max` (high) / `sensor.crit`
/// 3. Per-group defaults from [`default_group_thresholds`].
fn resolve_thermal_thresholds(
    sensor: &HwmonSensor,
    canonical_key: &str,
    group: ThermalGroup,
    config: &PulseConfig,
) -> (f32, f32) {
    if let Some(rule) = config.alerts.sensor_overrides.get(canonical_key)
        && rule.warn.is_finite()
        && rule.critical.is_finite()
    {
        return (rule.warn, rule.critical);
    }

    let hw_high = plausible_temp_threshold(sensor.max);
    let hw_crit = plausible_temp_threshold(sensor.crit);

    match (hw_high, hw_crit) {
        (Some(high), Some(crit)) if high < crit => (high, crit),
        (_, Some(crit)) => ((crit - 10.0).max(MIN_PLAUSIBLE_TEMP_THRESHOLD_C), crit),
        (Some(high), None) => (high, (high + 10.0).min(115.0)),
        (None, None) => default_group_thresholds(group),
    }
}

pub(super) fn build_thermal_pills(
    hwmon: &HwmonSnapshot,
    ctx: &OverviewContext<'_>,
) -> Vec<ThermalPillModel> {
    let mut dimms: Vec<TempCandidate<'_>> = Vec::new();
    let mut nvmes: Vec<TempCandidate<'_>> = Vec::new();
    let mut wifis: Vec<TempCandidate<'_>> = Vec::new();
    let mut board_fallbacks: Vec<TempCandidate<'_>> = Vec::new();
    let mut compute_fallbacks: Vec<TempCandidate<'_>> = Vec::new();

    for (chip, sensor) in hwmon.all_temperatures() {
        if sensor.fault || !sensor.value.is_finite() || ctx.config.is_sensor_id_hidden(&sensor.id) {
            continue;
        }
        let canonical_key = sensor.id.canonical_key();
        let group = classify_thermal_group(chip);
        let (warn_c, crit_c) =
            resolve_thermal_thresholds(sensor, &canonical_key, group, ctx.config);
        let severity = AlertThreshold::new(warn_c, crit_c, false).evaluate_high(sensor.value);

        let candidate = TempCandidate {
            chip,
            sensor,
            canonical_key,
            group,
            warn_c,
            crit_c,
            severity,
        };

        match group {
            ThermalGroup::Ddr5Dimm => dimms.push(candidate),
            ThermalGroup::Nvme => nvmes.push(candidate),
            ThermalGroup::Wifi => wifis.push(candidate),
            ThermalGroup::BoardFallback => board_fallbacks.push(candidate),
            ThermalGroup::ComputeFallback => compute_fallbacks.push(candidate),
        }
    }

    let mut pills: Vec<ThermalPillModel> = Vec::with_capacity(MAX_OVERVIEW_THERMAL_PILLS);

    // 1. DDR5 / RAM DIMMs (`spd5118`, `jc42`, `ee1004`): grouped into 1 pill showing worst/hottest.
    if let Some(rep) = pick_hottest_candidate(&dimms) {
        let base = if rep.chip.chip_name.eq_ignore_ascii_case("spd5118") {
            fl!("overview-fans-thermal-ddr5")
        } else {
            fl!("overview-fans-thermal-dimm")
        };
        let fallback = if dimms.len() > 1 {
            fl!(
                "overview-fans-thermal-group-count",
                label = base,
                count = dimms.len()
            )
        } else {
            base
        };
        pills.push(finalize_thermal_pill(rep, &fallback, dimms.len(), ctx));
    }

    // 2. NVMe drives (`nvme`, `drivetemp`): group channels per drive (`device_id`).
    if !nvmes.is_empty() {
        append_nvme_thermal_pills(&mut pills, &nvmes, ctx);
    }

    // 3. Wi-Fi NIC (`iwlwifi*`, `mt79*`, `ath*`, `rtw*`): grouped into 1 pill.
    if let Some(rep) = pick_hottest_candidate(&wifis) {
        let fallback = fl!("overview-fans-thermal-wifi");
        pills.push(finalize_thermal_pill(rep, &fallback, wifis.len(), ctx));
    }

    // 4. Fallback to hottest visible board/chipset hwmon temps when slots remain.
    if pills.len() < MAX_OVERVIEW_THERMAL_PILLS && !board_fallbacks.is_empty() {
        append_fallback_pills(
            &mut pills,
            &board_fallbacks,
            MAX_OVERVIEW_THERMAL_PILLS,
            ctx,
        );
    }

    // 5. Last-resort fallback to visible CPU/GPU hwmon temps only when zero primary/board pills exist.
    if pills.is_empty() && !compute_fallbacks.is_empty() {
        append_fallback_pills(&mut pills, &compute_fallbacks, 2, ctx);
    }

    // 6. Disambiguate any duplicate fallback labels (e.g. multiple `acpitz` or `Temp` zones).
    disambiguate_duplicate_pill_labels(&mut pills);

    pills
}

fn disambiguate_duplicate_pill_labels(pills: &mut [ThermalPillModel]) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for pill in pills.iter() {
        *counts.entry(pill.label.to_ascii_lowercase()).or_insert(0) += 1;
    }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for pill in pills.iter_mut() {
        let key = pill.label.to_ascii_lowercase();
        if counts.get(&key).copied().unwrap_or(0) > 1 {
            let ordinal = seen.entry(key).or_insert(0);
            *ordinal += 1;
            pill.label = format!("{} {ordinal}", pill.label);
        }
    }
}

fn append_nvme_thermal_pills(
    pills: &mut Vec<ThermalPillModel>,
    nvmes: &[TempCandidate<'_>],
    ctx: &OverviewContext<'_>,
) {
    let mut by_drive: BTreeMap<&str, Vec<&TempCandidate<'_>>> = BTreeMap::new();
    for cand in nvmes {
        by_drive
            .entry(cand.chip.device_id.as_str())
            .or_default()
            .push(cand);
    }

    let drive_count = by_drive.len();
    if drive_count == 1 {
        if let Some(group_cands) = by_drive.values().next()
            && let Some(rep) = pick_hottest_ref(group_cands)
        {
            let fallback = fl!("overview-fans-thermal-nvme");
            pills.push(finalize_thermal_pill(
                rep,
                &fallback,
                group_cands.len(),
                ctx,
            ));
        }
    } else if drive_count == 2 {
        for (idx, (&dev_id, group_cands)) in by_drive.iter().enumerate() {
            if let Some(rep) = pick_hottest_ref(group_cands) {
                let fallback = nvme_drive_fallback_label(dev_id, idx);
                pills.push(finalize_thermal_pill(
                    rep,
                    &fallback,
                    group_cands.len(),
                    ctx,
                ));
            }
        }
    } else if let Some(rep) = pick_hottest_candidate(nvmes) {
        let fallback = fl!(
            "overview-fans-thermal-group-count",
            label = fl!("overview-fans-thermal-nvme"),
            count = drive_count
        );
        pills.push(finalize_thermal_pill(rep, &fallback, drive_count, ctx));
    }
}

fn append_fallback_pills(
    pills: &mut Vec<ThermalPillModel>,
    candidates: &[TempCandidate<'_>],
    max_total: usize,
    ctx: &OverviewContext<'_>,
) {
    let mut best_per_chip: BTreeMap<(&str, &str), &TempCandidate<'_>> = BTreeMap::new();
    for cand in candidates {
        let chip_key = (cand.chip.chip_name.as_str(), cand.chip.device_id.as_str());
        match best_per_chip.get(&chip_key) {
            Some(existing) if !candidate_is_hotter(cand, existing) => {}
            _ => {
                best_per_chip.insert(chip_key, cand);
            }
        }
    }

    let mut per_chip: Vec<&TempCandidate<'_>> = best_per_chip.into_values().collect();
    per_chip.sort_unstable_by(compare_candidate_refs_desc);

    let mut chosen_keys: Vec<&str> = Vec::with_capacity(max_total);
    for cand in per_chip {
        if pills.len() >= max_total {
            break;
        }
        let fallback = clean_fallback_temp_label(&cand.chip.chip_name, &cand.sensor.label);
        chosen_keys.push(cand.canonical_key.as_str());
        pills.push(finalize_thermal_pill(cand, &fallback, 1, ctx));
    }

    if pills.len() < max_total {
        let mut remaining: Vec<&TempCandidate<'_>> = candidates
            .iter()
            .filter(|c| !chosen_keys.contains(&c.canonical_key.as_str()))
            .collect();
        remaining.sort_unstable_by(compare_candidate_refs_desc);
        for cand in remaining {
            if pills.len() >= max_total {
                break;
            }
            let fallback = clean_fallback_temp_label(&cand.chip.chip_name, &cand.sensor.label);
            pills.push(finalize_thermal_pill(cand, &fallback, 1, ctx));
        }
    }
}

fn finalize_thermal_pill(
    cand: &TempCandidate<'_>,
    fallback_label: &str,
    member_count: usize,
    ctx: &OverviewContext<'_>,
) -> ThermalPillModel {
    let label = ctx
        .config
        .resolve_sensor_label(&cand.canonical_key, fallback_label)
        .to_owned();
    let formatted_temp = fmt_temp(Some(cand.sensor.value), ctx.config.units.temp, 0).to_string();

    let metric = MetricThresholdInput::new(cand.sensor.value, cand.warn_c, cand.crit_c);
    let colors = ctx.module_colors(ModuleId::Thermal, Some(metric));

    let ov = merged_module_override(&ctx.config.theme, ModuleId::Thermal);
    let stroke_threshold = is_threshold_override(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_override(ov.primary_text.as_ref());

    let accent_color = resolve_severity_color(
        colors.graph_stroke,
        colors.warn,
        colors.critical,
        cand.severity,
        stroke_threshold,
    );
    let value_color = resolve_severity_color(
        colors.primary_text,
        colors.warn,
        colors.critical,
        cand.severity,
        text_threshold,
    );
    let label_color = severity_color(cand.severity, colors, colors.secondary_text);

    ThermalPillModel {
        group: cand.group,
        canonical_key: cand.canonical_key.clone(),
        label,
        temp_celsius: cand.sensor.value,
        formatted_temp,
        warn_celsius: cand.warn_c,
        crit_celsius: cand.crit_c,
        severity: cand.severity,
        member_count,
        accent_color,
        label_color,
        value_color,
    }
}

fn compare_candidates_desc(a: &TempCandidate<'_>, b: &TempCandidate<'_>) -> std::cmp::Ordering {
    b.severity
        .cmp(&a.severity)
        .then_with(|| b.sensor.value.total_cmp(&a.sensor.value))
        .then_with(|| a.canonical_key.cmp(&b.canonical_key))
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn compare_candidate_refs_desc(
    a: &&TempCandidate<'_>,
    b: &&TempCandidate<'_>,
) -> std::cmp::Ordering {
    compare_candidates_desc(a, b)
}

fn candidate_is_hotter(a: &TempCandidate<'_>, b: &TempCandidate<'_>) -> bool {
    compare_candidates_desc(a, b) == std::cmp::Ordering::Less
}

fn pick_hottest_candidate<'a>(
    candidates: &'a [TempCandidate<'a>],
) -> Option<&'a TempCandidate<'a>> {
    candidates
        .iter()
        .min_by(|a, b| compare_candidates_desc(a, b))
}

fn pick_hottest_ref<'a>(candidates: &[&'a TempCandidate<'a>]) -> Option<&'a TempCandidate<'a>> {
    candidates
        .iter()
        .copied()
        .min_by(|a, b| compare_candidates_desc(a, b))
}

fn nvme_drive_fallback_label(device_id: &str, idx: usize) -> String {
    if let Some(rest) = device_id.strip_prefix("nvme")
        && !rest.is_empty()
        && rest.bytes().all(|b| b.is_ascii_digit())
    {
        return fl!("overview-fans-thermal-nvme-indexed", index = rest);
    }
    fl!("overview-fans-thermal-nvme-indexed", index = idx)
}

fn clean_fallback_temp_label(chip_name: &str, sensor_label: &str) -> String {
    let trimmed = sensor_label.trim();
    if !is_generic_channel_label(trimmed, "temp") {
        let stripped = trimmed
            .strip_suffix(" Temperature")
            .or_else(|| trimmed.strip_suffix(" Temp"))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(trimmed);
        return stripped.to_owned();
    }

    let lower = chip_name.trim().to_ascii_lowercase();
    if lower.starts_with("pch_") {
        return fl!("overview-fans-thermal-pch");
    }
    if lower == "acpitz" {
        return fl!("overview-fans-thermal-acpi");
    }
    if lower.starts_with("int340") {
        return fl!("overview-fans-thermal-board");
    }
    if matches!(
        lower.as_str(),
        "system76"
            | "system76_acpi"
            | "thinkpad"
            | "dell_smm"
            | "dell_ddv"
            | "asus_ec_sensors"
            | "asus-ec-sensors"
            | "cros_ec"
            | "applesmc"
            | "hp_wmi"
            | "acer_wmi"
            | "msi_ec"
            | "gigabyte_wmi"
    ) {
        return fl!("overview-fans-thermal-ec");
    }
    if lower.starts_with("bat") || lower.starts_with("sbs-") {
        return fl!("overview-fans-thermal-battery");
    }
    if matches!(
        lower.as_str(),
        "coretemp" | "k10temp" | "k8temp" | "zenpower" | "cpu_thermal" | "x86_pkg_temp"
    ) {
        return fl!("overview-cpu-title");
    }
    if matches!(
        lower.as_str(),
        "amdgpu" | "radeon" | "nouveau" | "i915" | "xe" | "nvidia"
    ) {
        return fl!("overview-gpu-title");
    }

    let cleaned = chip_name
        .trim()
        .strip_suffix("_hwmon")
        .or_else(|| chip_name.trim().strip_suffix("_thermal"))
        .unwrap_or_else(|| chip_name.trim());
    if cleaned.is_empty() {
        fl!("overview-fans-thermal-board")
    } else {
        cleaned.to_owned()
    }
}

pub(super) fn build_a11y_description(
    fans: &[FanGaugeModel],
    fan_overflow: Option<FanOverflowSummary>,
    raw_fan_count: usize,
    pills: &[ThermalPillModel],
    worst_severity: AlertSeverity,
) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(3);

    if fans.is_empty() {
        if raw_fan_count == 0 {
            parts.push(fl!("overview-fans-a11y-passive"));
        } else {
            parts.push(fl!("overview-fans-a11y-all-hidden"));
        }
    } else {
        let mut fan_items: Vec<String> = fans
            .iter()
            .map(|f| {
                fl!(
                    "overview-fans-a11y-fan-item",
                    label = f.label.as_str(),
                    rpm = f.rpm
                )
            })
            .collect();
        if let Some(ov) = fan_overflow {
            fan_items.push(fl!(
                "overview-fans-a11y-fan-overflow",
                count = ov.extra_count,
                max_rpm = ov.max_rpm
            ));
        }
        parts.push(fl!(
            "overview-fans-a11y-fans-list",
            items = fan_items.join(", ")
        ));
    }

    if !pills.is_empty() {
        let temp_items: Vec<String> = pills
            .iter()
            .map(|p| match p.severity {
                AlertSeverity::Normal => fl!(
                    "overview-fans-a11y-thermal-item",
                    label = p.label.as_str(),
                    temp = p.formatted_temp.as_str()
                ),
                AlertSeverity::Warn => fl!(
                    "overview-fans-a11y-thermal-item-warn",
                    label = p.label.as_str(),
                    temp = p.formatted_temp.as_str()
                ),
                AlertSeverity::Critical => fl!(
                    "overview-fans-a11y-thermal-item-critical",
                    label = p.label.as_str(),
                    temp = p.formatted_temp.as_str()
                ),
            })
            .collect();
        parts.push(fl!(
            "overview-fans-a11y-thermals-list",
            items = temp_items.join(", ")
        ));
    }

    let status = match worst_severity {
        AlertSeverity::Normal => fl!("overview-fans-a11y-open-tab"),
        AlertSeverity::Warn => fl!("overview-fans-a11y-open-tab-warn"),
        AlertSeverity::Critical => fl!("overview-fans-a11y-open-tab-critical"),
    };
    parts.push(status);

    parts.join(". ")
}

/// Trims and truncates `text` cleanly to at most `max_chars` Unicode scalar values, appending `'…'`.
pub(super) fn truncate_label(text: &str, max_chars: usize) -> String {
    truncate_ellipsis(text.trim(), max_chars)
}

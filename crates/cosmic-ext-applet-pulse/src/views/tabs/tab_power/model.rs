// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction and read-only battery/system-power formatting
//! for the Power detail tab.

use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, PresetSwatch, ResolvedModuleColors, Rgba8,
};
use pulse_telemetry::{
    BatterySnapshot, BatteryStatus, DrmGpuSnapshot, GpuPowerState, GpuVendor, GraphicsMode,
    NvidiaGpuSnapshot, PowerProfile, SystemSnapshot,
};

use crate::fl;
use crate::format::{fmt_percent, fmt_watts};
use crate::icons::PulseIcon;
use crate::views::overview::gpu_card::{has_vram, is_integrated_drm};
use crate::views::tabs::{TabContext, truncate_ellipsis};
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
    severity_color,
};

/// Maximum characters preserved for battery sysfs device names in card headers.
const MAX_BATTERY_NAME_CHARS: usize = 14;

/// Maximum characters preserved for battery hardware metadata (`manufacturer · model · tech`).
const MAX_HARDWARE_META_CHARS: usize = 44;

/// Maximum characters preserved for unrecognized custom profile or graphics mode strings.
const MAX_CUSTOM_LABEL_CHARS: usize = 18;

/// Maximum characters preserved for discrete GPU detail captions.
const MAX_DGPU_DETAIL_CHARS: usize = 42;

/// Battery health percentage at or above which health is considered nominal.
const HEALTH_OK_MIN_PCT: f32 = 80.0;

/// Battery health percentage below which health is flagged critical.
const HEALTH_WARN_MIN_PCT: f32 = 60.0;

/// Colored semantic pill badge model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BadgeModel {
    pub(super) label: String,
    pub(super) color: Rgba8,
}

/// Host AC mains adapter connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AcMainsState {
    Online,
    OnBattery,
    Unknown,
}

/// Combined discrete GPU runtime power state from `system76-power` and PCI runtime PM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DgpuPowerStatus {
    Active,
    SuspendedD3Cold,
    Transitioning,
    PoweredOff,
    NoneDetected,
}

/// Pure, unit-testable view model for one physically present system battery card.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct BatteryCardModel {
    pub(super) is_primary: bool,
    pub(super) title: String,
    pub(super) hardware_subtitle: Option<String>,
    pub(super) icon: PulseIcon,
    pub(super) icon_color: Rgba8,
    pub(super) accent_border: Option<Rgba8>,
    pub(super) status_badge: BadgeModel,
    pub(super) charge_text: String,
    pub(super) charge_color: Rgba8,
    pub(super) charge_ratio: f32,
    pub(super) charge_bar_fill: Rgba8,
    #[allow(dead_code)]
    pub(super) charge_severity: AlertSeverity,
    pub(super) low_alert_note: Option<String>,
    pub(super) wattage_text: String,
    pub(super) wattage_color: Rgba8,
    pub(super) eta_text: Option<String>,
    pub(super) electrical_text: Option<String>,
    pub(super) energy_stored_full_text: Option<String>,
    pub(super) energy_design_text: Option<String>,
    pub(super) health_text: String,
    pub(super) health_color: Rgba8,
    pub(super) health_ratio: Option<f32>,
    pub(super) cycle_count_text: String,
    pub(super) thresholds_text: Option<String>,
    pub(super) primary_text: Rgba8,
    pub(super) secondary_text: Rgba8,
}

/// Pure view model for the desktop (no present battery) empty-state card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DesktopEmptyModel {
    pub(super) title: String,
    pub(super) subtitle: String,
    pub(super) icon_color: Rgba8,
    pub(super) secondary_text: Rgba8,
}

/// Pure view model for the strictly read-only System Power Profile & Graphics card.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SystemPowerModel {
    pub(super) icon_color: Rgba8,
    pub(super) profile_badge: BadgeModel,
    pub(super) graphics_mode_badge: Option<BadgeModel>,
    #[allow(dead_code)]
    pub(super) dgpu_status: DgpuPowerStatus,
    pub(super) dgpu_badge: BadgeModel,
    pub(super) dgpu_detail: Option<String>,
    pub(super) thresholds_text: String,
    pub(super) thresholds_available: bool,
    pub(super) has_battery: bool,
    pub(super) battery_showed_thresholds: bool,
    pub(super) profile_available: bool,
    pub(super) cpu_governor: Option<String>,
    pub(super) cpu_epp: Option<String>,
    pub(super) gpu_power_draw_text: Option<String>,
    pub(super) primary_text: Rgba8,
    pub(super) secondary_text: Rgba8,
}

/// Complete, pure, unit-testable view model for `TabId::Power`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PowerTabModel {
    #[allow(dead_code)]
    pub(super) ac_state: AcMainsState,
    pub(super) ac_badge: BadgeModel,
    pub(super) batteries: Vec<BatteryCardModel>,
    pub(super) desktop_empty: Option<DesktopEmptyModel>,
    pub(super) system_power: SystemPowerModel,
}

#[derive(Debug, Clone, Copy)]
struct EvaluatedBatteryColors {
    resolved: ResolvedModuleColors,
    severity: AlertSeverity,
    icon_color: Rgba8,
    charge_bar_fill: Rgba8,
    charge_color: Rgba8,
    accent_border: Option<Rgba8>,
}

/// Builds the complete, pure [`PowerTabModel`] from `ctx`.
///
/// Strictly read-only: inspects `ctx.snapshot` and `ctx.config` without triggering
/// any hardware, sysfs, or D-Bus writes or queries.
pub(super) fn build_power_tab_model(ctx: &TabContext<'_>) -> PowerTabModel {
    let base_colors = ctx.module_colors(ModuleId::Battery, None);
    let ok_color = ctx.guarded_swatch(PresetSwatch::Ok);
    let accent_color = ctx.guarded_swatch(PresetSwatch::Accent);

    let (ac_state, ac_badge) = build_ac_mains_badge(
        ctx.snapshot.power.ac_online,
        ok_color,
        accent_color,
        base_colors.secondary_text,
    );

    let present_batteries: Vec<&BatterySnapshot> = ctx
        .snapshot
        .power
        .batteries
        .iter()
        .filter(|b| b.present)
        .collect();

    let batteries: Vec<BatteryCardModel> = present_batteries
        .iter()
        .enumerate()
        .map(|(idx, bat)| {
            build_battery_card_model(ctx, bat, idx, ctx.snapshot.power.ac_online, ok_color)
        })
        .collect();

    let desktop_empty = batteries.is_empty().then(|| DesktopEmptyModel {
        title: fl!("tab-power-desktop-empty-title"),
        subtitle: desktop_empty_subtitle(ac_state),
        icon_color: base_colors.secondary_text,
        secondary_text: base_colors.secondary_text,
    });

    let system_power =
        build_system_power_model(ctx, &base_colors, present_batteries.first().copied());

    PowerTabModel {
        ac_state,
        ac_badge,
        batteries,
        desktop_empty,
        system_power,
    }
}

fn build_ac_mains_badge(
    ac_online: Option<bool>,
    ok_color: Rgba8,
    accent_color: Rgba8,
    secondary_text: Rgba8,
) -> (AcMainsState, BadgeModel) {
    match ac_online {
        Some(true) => (
            AcMainsState::Online,
            BadgeModel {
                label: fl!("tab-power-ac-online"),
                color: ok_color,
            },
        ),
        Some(false) => (
            AcMainsState::OnBattery,
            BadgeModel {
                label: fl!("tab-power-ac-on-battery"),
                color: accent_color,
            },
        ),
        None => (
            AcMainsState::Unknown,
            BadgeModel {
                label: fl!("tab-power-ac-unknown"),
                color: secondary_text,
            },
        ),
    }
}

fn desktop_empty_subtitle(ac_state: AcMainsState) -> String {
    match ac_state {
        AcMainsState::Online => fl!("tab-power-desktop-empty-online"),
        AcMainsState::OnBattery => fl!("tab-power-desktop-empty-on-battery"),
        AcMainsState::Unknown => fl!("tab-power-desktop-empty-unknown"),
    }
}

fn evaluate_battery_colors(ctx: &TabContext<'_>, safe_cap: Option<f32>) -> EvaluatedBatteryColors {
    let severity = safe_cap.map_or(AlertSeverity::Normal, |cap| {
        ctx.config.alerts.battery_low.evaluate_low(cap)
    });
    let metric_input = safe_cap.map(|cap| {
        MetricThresholdInput::new(
            cap,
            ctx.config.alerts.battery_low.warn,
            ctx.config.alerts.battery_low.critical,
        )
    });

    let merged_ov = merged_module_override(&ctx.config.theme, ModuleId::Battery);
    let icon_custom_thresh = is_threshold_override(merged_ov.icon.as_ref());
    let stroke_custom_thresh = is_threshold_override(merged_ov.graph_stroke.as_ref());
    let text_custom_thresh = is_threshold_override(merged_ov.primary_text.as_ref());

    let resolved = ctx.module_colors(ModuleId::Battery, metric_input);

    let icon_color = resolve_severity_color(
        resolved.icon,
        resolved.warn,
        resolved.critical,
        severity,
        icon_custom_thresh,
    );
    let charge_bar_fill = resolve_severity_color(
        resolved.graph_stroke,
        resolved.warn,
        resolved.critical,
        severity,
        stroke_custom_thresh,
    );
    let charge_color = resolve_severity_color(
        resolved.primary_text,
        resolved.warn,
        resolved.critical,
        severity,
        text_custom_thresh,
    );
    let accent_border = severity_border(severity, resolved);

    EvaluatedBatteryColors {
        resolved,
        severity,
        icon_color,
        charge_bar_fill,
        charge_color,
        accent_border,
    }
}

fn build_battery_card_model(
    ctx: &TabContext<'_>,
    bat: &BatterySnapshot,
    idx: usize,
    ac_online: Option<bool>,
    ok_color: Rgba8,
) -> BatteryCardModel {
    let is_primary = idx == 0;
    let trimmed_name = bat.name.trim();
    let title = if trimmed_name.is_empty() {
        let index = idx + 1;
        fl!("tab-power-battery-numbered", index = index)
    } else {
        fl!(
            "tab-power-battery-named",
            name = truncate_ellipsis(trimmed_name, MAX_BATTERY_NAME_CHARS)
        )
    };

    let safe_cap = bat
        .capacity_percent
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 100.0));
    let eval = evaluate_battery_colors(ctx, safe_cap);

    let icon = if bat.status == BatteryStatus::Charging {
        PulseIcon::BatteryCharging
    } else {
        PulseIcon::Battery
    };

    let status_badge =
        build_battery_status_badge(bat.status, eval.severity, ok_color, &eval.resolved);
    let charge_text = fmt_percent(safe_cap, 0).to_string();
    let charge_ratio = safe_cap.map_or(0.0, |c| (c / 100.0).clamp(0.0, 1.0));
    let low_alert_note = build_low_battery_alert_note(
        eval.severity,
        bat.status,
        ctx.config.alerts.battery_low.warn,
        ctx.config.alerts.battery_low.critical,
    );

    let (wattage_text, wattage_color) = format_battery_wattage(
        bat.power_watts,
        bat.status,
        eval.severity,
        ok_color,
        &eval.resolved,
    );
    let eta_text = format_battery_eta(bat, ac_online);
    let electrical_text = format_voltage_current(bat.voltage_volts, bat.current_amps);
    let energy_stored_full_text = format_stored_full_wh(bat.energy_now_wh, bat.energy_full_wh);
    let energy_design_text = format_single_wh(bat.energy_full_design_wh);

    let (health_text, health_ratio, health_color) =
        format_battery_health(bat.health_percent, ok_color, &eval.resolved);
    let cycle_count_text = format_cycle_count(bat.cycle_count);
    let hardware_subtitle = format_battery_hardware_meta(
        bat.manufacturer.as_deref(),
        bat.model_name.as_deref(),
        bat.technology.as_deref(),
    );
    let thresholds_text =
        format_charge_thresholds(bat.charge_start_threshold, bat.charge_end_threshold);

    BatteryCardModel {
        is_primary,
        title,
        hardware_subtitle,
        icon,
        icon_color: eval.icon_color,
        accent_border: eval.accent_border,
        status_badge,
        charge_text,
        charge_color: eval.charge_color,
        charge_ratio,
        charge_bar_fill: eval.charge_bar_fill,
        charge_severity: eval.severity,
        low_alert_note,
        wattage_text,
        wattage_color,
        eta_text,
        electrical_text,
        energy_stored_full_text,
        energy_design_text,
        health_text,
        health_color,
        health_ratio,
        cycle_count_text,
        thresholds_text,
        primary_text: eval.resolved.primary_text,
        secondary_text: eval.resolved.secondary_text,
    }
}

fn build_battery_status_badge(
    status: BatteryStatus,
    charge_severity: AlertSeverity,
    ok_color: Rgba8,
    resolved: &ResolvedModuleColors,
) -> BadgeModel {
    match status {
        BatteryStatus::Charging => BadgeModel {
            label: fl!("tab-power-status-charging"),
            color: ok_color,
        },
        BatteryStatus::Discharging => BadgeModel {
            label: fl!("tab-power-status-discharging"),
            color: severity_color(charge_severity, *resolved, resolved.icon),
        },
        BatteryStatus::Full => BadgeModel {
            label: fl!("tab-power-status-full"),
            color: ok_color,
        },
        BatteryStatus::NotCharging => BadgeModel {
            label: fl!("tab-power-status-not-charging"),
            color: resolved.secondary_text,
        },
        BatteryStatus::Unknown => BadgeModel {
            label: fl!("tab-power-status-unknown"),
            color: resolved.secondary_text,
        },
    }
}

fn build_low_battery_alert_note(
    severity: AlertSeverity,
    status: BatteryStatus,
    warn_pct: f32,
    crit_pct: f32,
) -> Option<String> {
    let charging = status == BatteryStatus::Charging;
    match severity {
        AlertSeverity::Critical => {
            let percent = format!("{:.0}", crit_pct.clamp(0.0, 100.0));
            if charging {
                Some(fl!("tab-power-alert-critical-charging", percent = percent))
            } else {
                Some(fl!("tab-power-alert-critical", percent = percent))
            }
        }
        AlertSeverity::Warn => {
            let percent = format!("{:.0}", warn_pct.clamp(0.0, 100.0));
            if charging {
                Some(fl!("tab-power-alert-low-charging", percent = percent))
            } else {
                Some(fl!("tab-power-alert-low", percent = percent))
            }
        }
        AlertSeverity::Normal => None,
    }
}

fn format_battery_wattage(
    power_watts: Option<f32>,
    status: BatteryStatus,
    charge_severity: AlertSeverity,
    ok_color: Rgba8,
    resolved: &ResolvedModuleColors,
) -> (String, Rgba8) {
    let Some(raw) = power_watts.filter(|w| w.is_finite()) else {
        return (String::from("-- W"), resolved.secondary_text);
    };
    let mag = raw.abs();
    if mag < 0.05 {
        return (String::from("0.0 W"), resolved.secondary_text);
    }
    match status {
        BatteryStatus::Charging => (format!("+{mag:.1} W"), ok_color),
        BatteryStatus::Discharging => (
            format!("-{mag:.1} W"),
            severity_color(charge_severity, *resolved, resolved.primary_text),
        ),
        BatteryStatus::Full | BatteryStatus::NotCharging | BatteryStatus::Unknown => {
            (format!("{mag:.1} W"), resolved.secondary_text)
        }
    }
}

pub(super) fn format_eta_hm(secs: u64) -> String {
    if secs < 60 {
        return fl!("tab-power-duration-under-min");
    }
    let total_mins = secs / 60;
    let hours = total_mins / 60;
    let mins = total_mins % 60;
    if hours > 99 {
        fl!("tab-power-duration-over-99h")
    } else if hours > 0 {
        let mins_padded = format!("{mins:02}");
        fl!(
            "tab-power-duration-hours-mins",
            hours = hours,
            mins = mins_padded
        )
    } else {
        fl!("tab-power-duration-mins", mins = mins)
    }
}

fn format_battery_eta(bat: &BatterySnapshot, ac_online: Option<bool>) -> Option<String> {
    match bat.status {
        BatteryStatus::Discharging => bat
            .time_to_empty_secs
            .map(|s| fl!("tab-power-eta-remaining", duration = format_eta_hm(s))),
        BatteryStatus::Charging => bat
            .time_to_full_secs
            .map(|s| fl!("tab-power-eta-until-full", duration = format_eta_hm(s))),
        BatteryStatus::Full => Some(fl!("tab-power-eta-fully-charged")),
        BatteryStatus::NotCharging if ac_online == Some(true) => {
            Some(fl!("tab-power-eta-not-charging-ac"))
        }
        BatteryStatus::NotCharging | BatteryStatus::Unknown => None,
    }
}

fn format_voltage_current(voltage_volts: Option<f32>, current_amps: Option<f32>) -> Option<String> {
    let v = voltage_volts.filter(|x| x.is_finite() && *x > 0.0);
    let a = current_amps.filter(|x| x.is_finite()).map(f32::abs);
    match (v, a) {
        (Some(volts), Some(amps)) => Some(format!("{volts:.2} V · {amps:.2} A")),
        (Some(volts), None) => Some(format!("{volts:.2} V")),
        (None, Some(amps)) => Some(format!("{amps:.2} A")),
        (None, None) => None,
    }
}

fn format_stored_full_wh(now_wh: Option<f32>, full_wh: Option<f32>) -> Option<String> {
    let now = now_wh.filter(|v| v.is_finite() && *v >= 0.0);
    let full = full_wh.filter(|v| v.is_finite() && *v >= 0.0);
    match (now, full) {
        (Some(n), Some(f)) => Some(format!("{n:.1} / {f:.1} Wh")),
        (Some(n), None) => Some(format!("{n:.1} Wh")),
        (None, Some(f)) => Some(format!("-- / {f:.1} Wh")),
        (None, None) => None,
    }
}

fn format_single_wh(wh: Option<f32>) -> Option<String> {
    wh.filter(|v| v.is_finite() && *v >= 0.0)
        .map(|val| format!("{val:.1} Wh"))
}

fn format_battery_health(
    health_percent: Option<f32>,
    ok_color: Rgba8,
    resolved: &ResolvedModuleColors,
) -> (String, Option<f32>, Rgba8) {
    let Some(h) = health_percent.filter(|v| v.is_finite() && *v >= 0.0) else {
        return (fl!("tab-power-unavailable"), None, resolved.secondary_text);
    };
    let clamped_display = h.min(150.0);
    let ratio = (clamped_display / 100.0).clamp(0.0, 1.0);
    let color = if clamped_display >= HEALTH_OK_MIN_PCT {
        ok_color
    } else if clamped_display >= HEALTH_WARN_MIN_PCT {
        resolved.warn
    } else {
        resolved.critical
    };
    (format!("{clamped_display:.1}%"), Some(ratio), color)
}

pub(super) fn format_cycle_count(cycle_count: Option<u32>) -> String {
    match cycle_count {
        None => fl!("tab-power-cycles-not-reported"),
        Some(0) => fl!("tab-power-cycles-not-reported-zero"),
        Some(n) => fl!("tab-power-cycles-count", count = n),
    }
}

fn format_battery_hardware_meta(
    manufacturer: Option<&str>,
    model_name: Option<&str>,
    technology: Option<&str>,
) -> Option<String> {
    let mut parts: Vec<&str> = Vec::with_capacity(3);
    for field in [manufacturer, model_name, technology].into_iter().flatten() {
        let trimmed = field.trim();
        if !trimmed.is_empty() && !parts.contains(&trimmed) {
            parts.push(trimmed);
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(truncate_ellipsis(
            &parts.join(" · "),
            MAX_HARDWARE_META_CHARS,
        ))
    }
}

fn format_charge_thresholds(start: Option<u8>, end: Option<u8>) -> Option<String> {
    let s = start.filter(|&v| v <= 100);
    let e = end.filter(|&v| v <= 100);
    match (s, e) {
        (Some(start_pct), Some(end_pct)) => Some(fl!(
            "tab-power-thresholds-start-stop",
            start = start_pct,
            stop = end_pct
        )),
        (Some(start_pct), None) => Some(fl!("tab-power-thresholds-start-only", start = start_pct)),
        (None, Some(end_pct)) => Some(fl!("tab-power-thresholds-stop-only", stop = end_pct)),
        (None, None) => None,
    }
}

fn build_system_power_model(
    ctx: &TabContext<'_>,
    base_colors: &ResolvedModuleColors,
    primary_bat: Option<&BatterySnapshot>,
) -> SystemPowerModel {
    let ok_color = ctx.guarded_swatch(PresetSwatch::Ok);
    let accent_color = ctx.guarded_swatch(PresetSwatch::Accent);
    let warn_color = ctx.guarded_swatch(PresetSwatch::Warn);
    let gpu_color = ctx.guarded_swatch(PresetSwatch::Gpu);

    let has_battery = primary_bat.is_some();
    let battery_showed_thresholds = primary_bat.is_some_and(|b| {
        format_charge_thresholds(b.charge_start_threshold, b.charge_end_threshold).is_some()
    });
    let profile_available = ctx
        .snapshot
        .power
        .active_profile
        .as_ref()
        .is_some_and(|p| match p {
            PowerProfile::Other(raw) => !raw.trim().is_empty(),
            _ => true,
        });

    let profile_badge = build_power_profile_badge(
        ctx.snapshot.power.active_profile.as_ref(),
        has_battery,
        ok_color,
        accent_color,
        warn_color,
        base_colors.secondary_text,
    );

    let graphics_mode_badge = ctx.snapshot.power.graphics_mode.as_ref().and_then(|mode| {
        build_graphics_mode_badge(
            mode,
            ok_color,
            accent_color,
            gpu_color,
            warn_color,
            base_colors.secondary_text,
        )
    });

    let (dgpu_status, dgpu_badge, dgpu_detail) = build_dgpu_power_state(
        ctx.snapshot,
        ok_color,
        gpu_color,
        warn_color,
        base_colors.secondary_text,
    );

    let (sys_start, sys_end) = ctx
        .snapshot
        .power
        .charge_thresholds
        .map_or((None, None), |(s, e)| (Some(s), Some(e)));
    let resolved_thresholds = format_charge_thresholds(sys_start, sys_end).or_else(|| {
        primary_bat.and_then(|b| {
            format_charge_thresholds(b.charge_start_threshold, b.charge_end_threshold)
        })
    });

    let (thresholds_text, thresholds_available) = match resolved_thresholds {
        Some(text) => (text, true),
        None => (fl!("tab-power-thresholds-unsupported"), false),
    };

    let cpu_governor = ctx
        .snapshot
        .cpu
        .governor
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| truncate_ellipsis(s, 24));
    let cpu_epp = ctx
        .snapshot
        .cpu
        .energy_performance_preference
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| truncate_ellipsis(s, 24));
    let gpu_power_draw_text = aggregate_live_gpu_watts(ctx.snapshot);

    SystemPowerModel {
        icon_color: accent_color,
        profile_badge,
        graphics_mode_badge,
        dgpu_status,
        dgpu_badge,
        dgpu_detail,
        thresholds_text,
        thresholds_available,
        has_battery,
        battery_showed_thresholds,
        profile_available,
        cpu_governor,
        cpu_epp,
        gpu_power_draw_text,
        primary_text: base_colors.primary_text,
        secondary_text: base_colors.secondary_text,
    }
}

fn aggregate_live_gpu_watts(snap: &SystemSnapshot) -> Option<String> {
    let mut sum_w = 0.0_f32;
    let mut count = 0_usize;
    for nv in &snap.nvidia_gpus {
        if nv.power_state != GpuPowerState::SuspendedD3
            && let Some(w) = nv.power_draw_watts.filter(|v| v.is_finite() && *v >= 0.0)
        {
            sum_w += w;
            count += 1;
        }
    }
    for drm in &snap.drm_gpus {
        if !drm.is_virtual_display()
            && drm.power_state != GpuPowerState::SuspendedD3
            && let Some(w) = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0)
        {
            sum_w += w;
            count += 1;
        }
    }
    (count > 0).then(|| fmt_watts(Some(sum_w), 1).to_string())
}

fn build_power_profile_badge(
    profile: Option<&PowerProfile>,
    has_battery: bool,
    ok_color: Rgba8,
    accent_color: Rgba8,
    warn_color: Rgba8,
    secondary_text: Rgba8,
) -> BadgeModel {
    match profile {
        Some(PowerProfile::Performance) => BadgeModel {
            label: fl!("tab-power-profile-performance"),
            color: warn_color,
        },
        Some(PowerProfile::Balanced) => BadgeModel {
            label: fl!("tab-power-profile-balanced"),
            color: accent_color,
        },
        Some(PowerProfile::Battery) => BadgeModel {
            label: if has_battery {
                fl!("tab-power-profile-battery")
            } else {
                fl!("tab-power-profile-power-saver")
            },
            color: ok_color,
        },
        Some(PowerProfile::Other(raw)) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                BadgeModel {
                    label: fl!("tab-power-unavailable"),
                    color: secondary_text,
                }
            } else {
                BadgeModel {
                    label: truncate_ellipsis(trimmed, MAX_CUSTOM_LABEL_CHARS),
                    color: secondary_text,
                }
            }
        }
        None => BadgeModel {
            label: fl!("tab-power-unavailable"),
            color: secondary_text,
        },
    }
}

fn build_graphics_mode_badge(
    mode: &GraphicsMode,
    ok_color: Rgba8,
    accent_color: Rgba8,
    gpu_color: Rgba8,
    warn_color: Rgba8,
    secondary_text: Rgba8,
) -> Option<BadgeModel> {
    match mode {
        GraphicsMode::Integrated => Some(BadgeModel {
            label: fl!("tab-power-gfx-integrated"),
            color: ok_color,
        }),
        GraphicsMode::Hybrid => Some(BadgeModel {
            label: fl!("tab-power-gfx-hybrid"),
            color: accent_color,
        }),
        GraphicsMode::Nvidia => Some(BadgeModel {
            label: fl!("tab-power-gfx-nvidia"),
            color: gpu_color,
        }),
        GraphicsMode::Compute => Some(BadgeModel {
            label: fl!("tab-power-gfx-compute"),
            color: warn_color,
        }),
        GraphicsMode::Other(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(BadgeModel {
                    label: truncate_ellipsis(trimmed, MAX_CUSTOM_LABEL_CHARS),
                    color: secondary_text,
                })
            }
        }
    }
}

fn build_dgpu_power_state(
    snap: &SystemSnapshot,
    ok_color: Rgba8,
    gpu_color: Rgba8,
    warn_color: Rgba8,
    secondary_text: Rgba8,
) -> (DgpuPowerStatus, BadgeModel, Option<String>) {
    let primary_nv = select_primary_nvidia(snap);
    let primary_discrete_drm = if primary_nv.is_none() {
        select_discrete_drm(snap)
    } else {
        None
    };

    let detail = primary_nv
        .and_then(format_nvidia_detail)
        .or_else(|| primary_discrete_drm.and_then(format_drm_detail));

    // When `system76-power` explicitly reports discrete GPU power is off (e.g. Integrated mode),
    // surface `Powered Off` cleanly even if the PCI device has been removed from sysfs.
    if snap.power.dgpu_power_enabled == Some(false) {
        return (
            DgpuPowerStatus::PoweredOff,
            BadgeModel {
                label: fl!("tab-power-dgpu-powered-off"),
                color: secondary_text,
            },
            detail,
        );
    }

    let runtime_state = primary_nv
        .map(|g| g.power_state)
        .or_else(|| primary_discrete_drm.map(|g| g.power_state));

    if let Some(state) = runtime_state {
        return match state {
            GpuPowerState::Active | GpuPowerState::Unknown => (
                DgpuPowerStatus::Active,
                BadgeModel {
                    label: fl!("tab-power-dgpu-active"),
                    color: gpu_color,
                },
                detail,
            ),
            GpuPowerState::SuspendedD3 => (
                DgpuPowerStatus::SuspendedD3Cold,
                BadgeModel {
                    label: fl!("tab-power-dgpu-suspended-d3cold"),
                    color: ok_color,
                },
                detail,
            ),
            GpuPowerState::Transitioning => (
                DgpuPowerStatus::Transitioning,
                BadgeModel {
                    label: fl!("tab-power-dgpu-transitioning"),
                    color: warn_color,
                },
                detail,
            ),
        };
    }

    if snap.power.dgpu_power_enabled == Some(true) {
        (
            DgpuPowerStatus::Active,
            BadgeModel {
                label: fl!("tab-power-dgpu-active"),
                color: gpu_color,
            },
            None,
        )
    } else {
        (
            DgpuPowerStatus::NoneDetected,
            BadgeModel {
                label: fl!("tab-power-dgpu-none-detected"),
                color: secondary_text,
            },
            None,
        )
    }
}

fn select_primary_nvidia(snap: &SystemSnapshot) -> Option<&NvidiaGpuSnapshot> {
    snap.nvidia_gpus
        .iter()
        .find(|g| g.power_state == GpuPowerState::Active)
        .or_else(|| {
            snap.nvidia_gpus
                .iter()
                .find(|g| g.power_state == GpuPowerState::Transitioning)
        })
        .or_else(|| {
            snap.nvidia_gpus
                .iter()
                .find(|g| g.power_state == GpuPowerState::Unknown)
        })
        .or_else(|| snap.nvidia_gpus.first())
}

fn select_discrete_drm(snap: &SystemSnapshot) -> Option<&DrmGpuSnapshot> {
    let hw_count = snap
        .drm_gpus
        .iter()
        .filter(|g| !g.is_virtual_display())
        .count();
    let is_discrete = |g: &&DrmGpuSnapshot| {
        !g.is_virtual_display() && !is_integrated_drm(g) && (has_vram(g) || hw_count > 1)
    };
    snap.drm_gpus
        .iter()
        .find(|g| is_discrete(g) && g.power_state == GpuPowerState::Active)
        .or_else(|| {
            snap.drm_gpus
                .iter()
                .find(|g| is_discrete(g) && g.power_state == GpuPowerState::Transitioning)
        })
        .or_else(|| {
            snap.drm_gpus
                .iter()
                .find(|g| is_discrete(g) && g.power_state == GpuPowerState::Unknown)
        })
        .or_else(|| snap.drm_gpus.iter().find(is_discrete))
}

fn format_nvidia_detail(nv: &NvidiaGpuSnapshot) -> Option<String> {
    let name = nv.name.trim();
    let bdf = nv.pci_bus_id.trim();
    let raw = match (name.is_empty(), bdf.is_empty()) {
        (false, false) => format!("{name} · {bdf}"),
        (false, true) => name.to_owned(),
        (true, false) => fl!("tab-power-dgpu-nvidia-fallback", bdf = bdf),
        (true, true) => return None,
    };
    Some(truncate_ellipsis(&raw, MAX_DGPU_DETAIL_CHARS))
}

fn format_drm_detail(drm: &DrmGpuSnapshot) -> Option<String> {
    let vendor = match drm.vendor {
        GpuVendor::Amd => "AMD",
        GpuVendor::Intel => "Intel",
        GpuVendor::Nvidia => "NVIDIA",
        GpuVendor::Other(_) => "DRM",
    };
    let drv = drm.driver.trim();
    let id = if drm.pci_bus_id.trim().is_empty() {
        drm.card_name.trim()
    } else {
        drm.pci_bus_id.trim()
    };
    let raw = match (drv.is_empty(), id.is_empty()) {
        (false, false) => format!("{vendor} ({drv}) · {id}"),
        (false, true) => format!("{vendor} ({drv})"),
        (true, false) => fl!("tab-power-dgpu-vendor-fallback", vendor = vendor, id = id),
        (true, true) => return None,
    };
    Some(truncate_ellipsis(&raw, MAX_DGPU_DETAIL_CHARS))
}

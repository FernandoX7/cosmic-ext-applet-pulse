// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Power telemetry tab: AC mains status, per-battery charge, live wattage,
//! time remaining, health/cycles, read-only charge thresholds, and `system76-power` /
//! `UPower` power profile & switchable graphics status.

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, MetricThresholdInput, ModuleId, PresetSwatch, ResolvedModuleColors,
    Rgba8,
};
use pulse_telemetry::{
    BatterySnapshot, BatteryStatus, DrmGpuSnapshot, GpuPowerState, GpuVendor, GraphicsMode,
    NvidiaGpuSnapshot, PowerProfile, SystemSnapshot,
};

use crate::applet::Message;
use crate::fl;
use crate::format::fmt_percent;
use crate::icons::PulseIcon;
use crate::views::tabs::{
    TabContext, empty_state_card, kv_row, mono_text, section_card, section_card_with_accent,
    section_header, tab_scroll, truncate_ellipsis,
};
use crate::widgets::charts::{ThinProgressBarConfig, thin_progress_bar};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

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
struct BadgeModel {
    label: String,
    color: Rgba8,
}

/// Host AC mains adapter connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcMainsState {
    Online,
    OnBattery,
    Unknown,
}

/// Combined discrete GPU runtime power state from `system76-power` and PCI runtime PM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DgpuPowerStatus {
    Active,
    SuspendedD3Cold,
    Transitioning,
    PoweredOff,
    NoneDetected,
}

/// Pure, unit-testable view model for one physically present system battery card.
#[derive(Debug, Clone, PartialEq)]
struct BatteryCardModel {
    is_primary: bool,
    title: String,
    hardware_subtitle: Option<String>,
    icon: PulseIcon,
    icon_color: Rgba8,
    accent_border: Option<Rgba8>,
    status_badge: BadgeModel,
    charge_text: String,
    charge_color: Rgba8,
    charge_ratio: f32,
    charge_bar_fill: Rgba8,
    charge_severity: AlertSeverity,
    low_alert_note: Option<String>,
    wattage_text: String,
    wattage_color: Rgba8,
    eta_text: Option<String>,
    electrical_text: Option<String>,
    energy_stored_full_text: Option<String>,
    energy_design_text: Option<String>,
    health_text: String,
    health_color: Rgba8,
    health_ratio: Option<f32>,
    cycle_count_text: String,
    thresholds_text: Option<String>,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Pure view model for the desktop (no present battery) empty-state card.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DesktopEmptyModel {
    title: String,
    subtitle: String,
    icon_color: Rgba8,
    secondary_text: Rgba8,
}

/// Pure view model for the strictly read-only System Power Profile & Graphics card.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SystemPowerModel {
    icon_color: Rgba8,
    profile_badge: BadgeModel,
    graphics_mode_badge: Option<BadgeModel>,
    dgpu_status: DgpuPowerStatus,
    dgpu_badge: BadgeModel,
    dgpu_detail: Option<String>,
    thresholds_text: String,
    thresholds_available: bool,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Complete, pure, unit-testable view model for `TabId::Power`.
#[derive(Debug, Clone, PartialEq)]
struct PowerTabModel {
    ac_state: AcMainsState,
    ac_badge: BadgeModel,
    batteries: Vec<BatteryCardModel>,
    desktop_empty: Option<DesktopEmptyModel>,
    system_power: SystemPowerModel,
}

/// Renders the detailed Power telemetry tab wrapped in [`tab_scroll`].
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = build_power_tab_model(ctx);

    let mut body = widget::column::with_capacity(model.batteries.len() + 2)
        .spacing(8)
        .width(Length::Fill);

    if let Some(ref empty) = model.desktop_empty {
        body = body.push(empty_state_card(
            PulseIcon::Battery,
            empty.icon_color,
            empty.title.clone(),
            empty.subtitle.clone(),
            empty.secondary_text,
        ));
    } else {
        for bat in &model.batteries {
            body = body.push(render_battery_card(ctx, bat, &model.ac_badge));
        }
    }

    body = body.push(render_system_power_card(
        &model.system_power,
        model.desktop_empty.is_some().then_some(&model.ac_badge),
    ));

    tab_scroll(body)
}

// ============================================================================
// Frosted-Glass COSMIC View Rendering
// ============================================================================

fn render_battery_card<'a>(
    ctx: &TabContext<'a>,
    bat: &BatteryCardModel,
    ac_badge: &BadgeModel,
) -> Element<'a, Message> {
    let right_accessory = if bat.is_primary {
        widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(4)
            .push(status_badge(ac_badge.label.clone(), ac_badge.color))
            .push(status_badge(
                bat.status_badge.label.clone(),
                bat.status_badge.color,
            ))
            .into()
    } else {
        status_badge(bat.status_badge.label.clone(), bat.status_badge.color)
    };

    let mut content = widget::column::with_capacity(11)
        .spacing(6)
        .width(Length::Fill)
        .push(section_header(
            bat.icon,
            bat.icon_color,
            bat.title.clone(),
            Some(right_accessory),
        ));

    if let Some(ref hw) = bat.hardware_subtitle {
        content = content.push(
            widget::text::caption(hw.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(bat.secondary_text))),
        );
    }

    content = content.push(render_battery_hero_row(bat));

    // Primary battery uses its dedicated TabChartCaches slot; secondary batteries render
    // cleanly via lightweight container progress bars without reusing the same canvas::Cache.
    let charge_bar = if bat.is_primary {
        thin_progress_bar(
            ThinProgressBarConfig::simple(
                bat.charge_ratio,
                bat.charge_bar_fill,
                bat.secondary_text,
            ),
            &ctx.ui_state.caches.power_battery_bar,
            Length::Fill,
            7.0,
        )
    } else {
        container_progress_bar(
            bat.charge_ratio,
            bat.charge_bar_fill,
            bat.secondary_text,
            7.0,
        )
    };
    content = content.push(charge_bar);

    if let Some(ref alert_note) = bat.low_alert_note {
        content = content.push(
            widget::text::caption(alert_note.clone())
                .size(10.5)
                .font(font::semibold())
                .class(theme::Text::Color(rgba8_to_color(bat.charge_color))),
        );
    }

    content = content.push(render_battery_details_block(ctx, bat));

    section_card_with_accent(content, bat.accent_border)
}

fn render_battery_details_block<'a>(
    ctx: &TabContext<'a>,
    bat: &BatteryCardModel,
) -> Element<'a, Message> {
    let mut details = widget::column::with_capacity(6)
        .spacing(6)
        .width(Length::Fill);

    if let Some(ref electrical) = bat.electrical_text {
        details = details.push(kv_row(
            fl!("tab-power-label-voltage-current"),
            electrical.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    if let Some(ref stored_full) = bat.energy_stored_full_text {
        details = details.push(kv_row(
            fl!("tab-power-label-stored-full"),
            stored_full.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    if let Some(ref design) = bat.energy_design_text {
        details = details.push(kv_row(
            fl!("tab-power-label-design-capacity"),
            design.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    // Battery health block (percentage + bar + cycle count + per-battery read-only thresholds).
    details = details.push(render_battery_health_block(ctx, bat));

    details = details.push(kv_row(
        fl!("tab-power-label-cycle-count"),
        bat.cycle_count_text.clone(),
        bat.secondary_text,
        bat.primary_text,
    ));

    if let Some(ref thresholds) = bat.thresholds_text {
        details = details.push(kv_row(
            fl!("tab-power-label-charge-thresholds"),
            thresholds.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    details.into()
}

fn render_battery_hero_row<'a>(bat: &BatteryCardModel) -> Element<'a, Message> {
    let pct_widget = widget::text::title4(bat.charge_text.clone())
        .size(22.0)
        .font(font::mono())
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(bat.charge_color)));

    let mut right_col = widget::column::with_capacity(2)
        .spacing(2)
        .align_x(Horizontal::Right)
        .push(
            widget::text::caption(bat.wattage_text.clone())
                .size(13.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(bat.wattage_color))),
        );

    if let Some(ref eta) = bat.eta_text {
        right_col = right_col.push(
            widget::text::caption(eta.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(bat.secondary_text))),
        );
    }

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(pct_widget)
        .push(widget::space::horizontal().width(Length::Fill))
        .push(right_col)
        .into()
}

fn render_battery_health_block<'a>(
    ctx: &TabContext<'a>,
    bat: &BatteryCardModel,
) -> Element<'a, Message> {
    let header_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("tab-power-label-battery-health"))
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(bat.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(bat.health_text.clone(), 11.5, bat.health_color));

    let Some(ratio) = bat.health_ratio else {
        return header_row.into();
    };

    let bar = if bat.is_primary {
        thin_progress_bar(
            ThinProgressBarConfig::simple(ratio, bat.health_color, bat.secondary_text),
            &ctx.ui_state.caches.power_health_bar,
            Length::Fill,
            5.0,
        )
    } else {
        container_progress_bar(ratio, bat.health_color, bat.secondary_text, 5.0)
    };

    widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(header_row)
        .push(bar)
        .into()
}

fn render_system_power_card<'a>(
    sys: &SystemPowerModel,
    desktop_ac_badge: Option<&BadgeModel>,
) -> Element<'a, Message> {
    let header_right = desktop_ac_badge.map_or_else(
        || muted_caption(fl!("tab-power-badge-read-only"), sys.secondary_text),
        |ac| status_badge(ac.label.clone(), ac.color),
    );

    let mut content = widget::column::with_capacity(7)
        .spacing(7)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Pulse,
            sys.icon_color,
            fl!("tab-power-section-system-power"),
            Some(header_right),
        ))
        .push(badge_kv_row(
            fl!("tab-power-label-power-profile"),
            &sys.profile_badge,
            sys.secondary_text,
        ));

    if let Some(ref gfx) = sys.graphics_mode_badge {
        content = content.push(badge_kv_row(
            fl!("tab-power-label-graphics-mode"),
            gfx,
            sys.secondary_text,
        ));
    } else {
        content = content.push(kv_row(
            fl!("tab-power-label-graphics-mode"),
            fl!("tab-power-unavailable"),
            sys.secondary_text,
            sys.secondary_text,
        ));
    }

    content = content.push(badge_kv_row(
        fl!("tab-power-label-discrete-gpu"),
        &sys.dgpu_badge,
        sys.secondary_text,
    ));

    if let Some(ref detail) = sys.dgpu_detail {
        content = content.push(
            widget::text::caption(detail.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(sys.secondary_text))),
        );
    }

    content = content.push(kv_row(
        fl!("tab-power-label-charge-thresholds"),
        sys.thresholds_text.clone(),
        sys.secondary_text,
        if sys.thresholds_available {
            sys.primary_text
        } else {
            sys.secondary_text
        },
    ));

    section_card(content)
}

fn badge_kv_row<'a>(
    label: impl Into<String>,
    badge: &BadgeModel,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(label.into())
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(status_badge(badge.label.clone(), badge.color))
        .into()
}

/// Lightweight rounded progress bar for secondary batteries so they never alias
/// `TabChartCaches::power_battery_bar` or `power_health_bar`.
fn container_progress_bar<'a>(
    ratio: f32,
    fill: Rgba8,
    track: Rgba8,
    height_px: f32,
) -> Element<'a, Message> {
    let clamped = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let h = height_px.max(3.0);
    let radius = (h * 0.5).min(4.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let filled_parts = (clamped * 1_000.0).round() as u16;

    let fill_color = rgba8_to_color(fill);
    let track_rgba = rgba8_to_color(track);
    let track_color = Color {
        a: (track_rgba.a * 0.24).clamp(0.12, 0.36),
        ..track_rgba
    };

    let inner: Element<'a, Message> = if filled_parts == 0 {
        widget::space::horizontal().width(Length::Fill).into()
    } else if filled_parts >= 1_000 {
        widget::container(widget::space::horizontal().width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fixed(h))
            .class(theme::Container::custom(move |_theme| {
                cosmic::iced::widget::container::Style {
                    background: Some(Background::Color(fill_color)),
                    border: Border {
                        radius: radius.into(),
                        ..Border::default()
                    },
                    snap: true,
                    ..Default::default()
                }
            }))
            .into()
    } else {
        let rem_parts = 1_000_u16.saturating_sub(filled_parts);
        let fill_seg = widget::container(widget::space::horizontal().width(Length::Fill))
            .width(Length::FillPortion(filled_parts))
            .height(Length::Fixed(h))
            .class(theme::Container::custom(move |_theme| {
                cosmic::iced::widget::container::Style {
                    background: Some(Background::Color(fill_color)),
                    border: Border {
                        radius: radius.into(),
                        ..Border::default()
                    },
                    snap: true,
                    ..Default::default()
                }
            }));
        widget::row::with_capacity(2)
            .width(Length::Fill)
            .height(Length::Fixed(h))
            .push(fill_seg)
            .push(widget::space::horizontal().width(Length::FillPortion(rem_parts)))
            .into()
    };

    widget::container(inner)
        .width(Length::Fill)
        .height(Length::Fixed(h))
        .class(theme::Container::custom(move |_theme| {
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(track_color)),
                border: Border {
                    radius: radius.into(),
                    ..Border::default()
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

// ============================================================================
// Pure View Model Construction
// ============================================================================

/// Builds the complete, pure [`PowerTabModel`] from `ctx`.
///
/// Strictly read-only: inspects `ctx.snapshot` and `ctx.config` without triggering
/// any hardware, sysfs, or D-Bus writes or queries.
fn build_power_tab_model(ctx: &TabContext<'_>) -> PowerTabModel {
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

#[derive(Debug, Clone, Copy)]
struct EvaluatedBatteryColors {
    resolved: ResolvedModuleColors,
    severity: AlertSeverity,
    icon_color: Rgba8,
    charge_bar_fill: Rgba8,
    charge_color: Rgba8,
    accent_border: Option<Rgba8>,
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

    let merged_ov = ctx
        .config
        .theme
        .module_overrides
        .get(&ModuleId::Battery)
        .map_or_else(
            || ctx.config.theme.global_override.clone(),
            |ov| ov.merge_over(&ctx.config.theme.global_override),
        );
    let icon_custom_thresh = matches!(merged_ov.icon, Some(ColorSpec::Threshold { .. }));
    let stroke_custom_thresh = matches!(merged_ov.graph_stroke, Some(ColorSpec::Threshold { .. }));
    let text_custom_thresh = matches!(merged_ov.primary_text, Some(ColorSpec::Threshold { .. }));

    let resolved = ctx.module_colors(ModuleId::Battery, metric_input);

    let icon_color = if icon_custom_thresh {
        resolved.icon
    } else {
        severity_color(resolved.icon, &resolved, severity)
    };
    let charge_bar_fill = if stroke_custom_thresh {
        resolved.graph_stroke
    } else {
        severity_color(resolved.graph_stroke, &resolved, severity)
    };
    let charge_color = if text_custom_thresh {
        resolved.primary_text
    } else {
        severity_color(resolved.primary_text, &resolved, severity)
    };
    let accent_border = match severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(resolved.warn),
        AlertSeverity::Critical => Some(resolved.critical),
    };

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
            color: severity_color(resolved.icon, resolved, charge_severity),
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
            severity_color(resolved.primary_text, resolved, charge_severity),
        ),
        BatteryStatus::Full | BatteryStatus::NotCharging | BatteryStatus::Unknown => {
            (format!("{mag:.1} W"), resolved.secondary_text)
        }
    }
}

fn format_eta_hm(secs: u64) -> String {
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

fn format_cycle_count(cycle_count: Option<u32>) -> String {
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

    let profile_badge = build_power_profile_badge(
        ctx.snapshot.power.active_profile.as_ref(),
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

    SystemPowerModel {
        icon_color: accent_color,
        profile_badge,
        graphics_mode_badge,
        dgpu_status,
        dgpu_badge,
        dgpu_detail,
        thresholds_text,
        thresholds_available,
        primary_text: base_colors.primary_text,
        secondary_text: base_colors.secondary_text,
    }
}

fn build_power_profile_badge(
    profile: Option<&PowerProfile>,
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
            label: fl!("tab-power-profile-battery"),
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
    let is_discrete = |g: &&DrmGpuSnapshot| {
        !is_integrated_drm_driver(&g.driver)
            && (g.vram_total_bytes.is_some_and(|v| v > 0) || snap.drm_gpus.len() > 1)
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

fn is_integrated_drm_driver(driver: &str) -> bool {
    matches!(driver, "i915" | "xe")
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

const fn severity_color(
    base: Rgba8,
    resolved: &ResolvedModuleColors,
    severity: AlertSeverity,
) -> Rgba8 {
    match severity {
        AlertSeverity::Normal => base,
        AlertSeverity::Warn => resolved.warn,
        AlertSeverity::Critical => resolved.critical,
    }
}

#[cfg(test)]
mod tests {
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
            (Some(PowerProfile::Performance), "Performance"),
            (Some(PowerProfile::Balanced), "Balanced"),
            (Some(PowerProfile::Battery), "Battery"),
            (
                Some(PowerProfile::Other(String::from("CustomEco"))),
                "CustomEco",
            ),
            (
                Some(PowerProfile::Other(String::from("   "))),
                "Unavailable",
            ),
            (None, "Unavailable"),
        ];
        for (profile, expected) in profile_cases {
            let mut snap = SystemSnapshot::default();
            snap.power.active_profile = profile;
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
}

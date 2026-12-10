// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Alert threshold & desktop notification settings sub-tab (`SettingsTab::Alerts`).

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertThreshold, ColorResolver, ColorSpec, DeviceCapabilities, PresetSwatch, PulseConfig, Rgba8,
    TempUnit,
};
use pulse_telemetry::{HwmonSensor, SensorKind, SystemSnapshot};

use super::{AlertRuleTarget, SettingsContext, SettingsMessage};
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::tabs::truncate_ellipsis;
use crate::widgets::{bento_card, bento_card_header, muted_caption, rgba8_to_color, status_badge};

/// Minimum cooldown slider value in seconds.
const COOLDOWN_SLIDER_MIN_SECS: u64 = 10;

/// Maximum cooldown slider value in seconds.
const COOLDOWN_SLIDER_MAX_SECS: u64 = 600;

/// Step size for cooldown slider in seconds.
const COOLDOWN_SLIDER_STEP_SECS: u64 = 5;

/// Minimum temperature alert slider value in °C.
const TEMP_MIN_C: f32 = 30.0;

/// Maximum temperature alert slider value in °C.
const TEMP_MAX_C: f32 = 115.0;

/// Maximum characters preserved for custom sensor rule titles inside `416 px` inner width.
const MAX_RULE_TITLE_CHARS: usize = 24;

/// Maximum `NVMe` / DIMM quick-add chips shown above the sensor alert dropdown.
const MAX_QUICK_ADD_CHIPS: usize = 4;

/// Discovered `hwmon` sensor candidate eligible for adding a custom alert rule.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CandidateSensorAlert {
    pub(crate) canonical_key: String,
    pub(crate) display_name: String,
    pub(crate) chip_tag: String,
    pub(crate) kind: SensorKind,
    pub(crate) priority: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RuleKind {
    PercentHigh,
    PercentLow,
    TempHigh,
    FanRpmHigh,
    PowerWattsHigh,
    VoltageHigh,
    GenericHigh,
}

/// Pure resolved color bundle for Alerts Settings.
#[derive(Debug, Clone, Copy)]
struct AlertsColors {
    primary_text: Rgba8,
    secondary_text: Rgba8,
    accent: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    ok: Rgba8,
}

/// Renders the Alerts settings section (`SettingsTab::Alerts`) within `416 px` inner width.
pub(crate) fn view<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let colors = resolve_alerts_colors(ctx);

    let mut col = widget::column::with_capacity(4)
        .spacing(8)
        .width(Length::Fill);

    col = col.push(render_master_alerts_card(ctx, colors));
    col = col.push(render_builtin_rules_card(ctx, colors));
    col = col.push(render_custom_sensor_alerts_card(ctx, colors));

    col.into()
}

// ============================================================================
// Pure Threshold Conversion, Ordering Clamps & Candidate Discovery
// ============================================================================

/// Converts a Celsius threshold to the active display [`TempUnit`].
pub(crate) fn celsius_to_display(celsius: f32, unit: TempUnit) -> f32 {
    unit.convert_celsius(celsius)
}

/// Converts a displayed temperature value back into degrees Celsius for persisted storage.
pub(crate) fn display_to_celsius(display_val: f32, unit: TempUnit) -> f32 {
    if !display_val.is_finite() {
        return 75.0;
    }
    let raw_c = match unit {
        TempUnit::Celsius => display_val,
        TempUnit::Fahrenheit => (display_val - 32.0) * 5.0 / 9.0,
    };
    (raw_c * 10.0).round() / 10.0
}

/// Updates `warn` while preserving ordering (`warn <= critical` for high-is-bad,
/// `warn >= critical` for `BatteryLow`).
pub(crate) fn with_warn_clamped(
    rule: AlertThreshold,
    new_warn: f32,
    is_low_rule: bool,
) -> AlertThreshold {
    let warn = if new_warn.is_finite() {
        new_warn
    } else {
        rule.warn
    };
    let critical = if is_low_rule {
        rule.critical.min(warn)
    } else {
        rule.critical.max(warn)
    };
    AlertThreshold::new(warn, critical, rule.notify)
}

/// Updates `critical` while preserving ordering (`warn <= critical` for high-is-bad,
/// `warn >= critical` for `BatteryLow`).
pub(crate) fn with_critical_clamped(
    rule: AlertThreshold,
    new_crit: f32,
    is_low_rule: bool,
) -> AlertThreshold {
    let critical = if new_crit.is_finite() {
        new_crit
    } else {
        rule.critical
    };
    let warn = if is_low_rule {
        rule.warn.max(critical)
    } else {
        rule.warn.min(critical)
    };
    AlertThreshold::new(warn, critical, rule.notify)
}

/// Discovers `hwmon` sensors not yet present in `config.alerts.sensor_overrides`,
/// prioritizing `NVMe` & DDR5/DIMM temperature sensors first.
pub(crate) fn discover_candidate_sensor_alerts(
    snapshot: Option<&SystemSnapshot>,
    config: &PulseConfig,
) -> Vec<CandidateSensorAlert> {
    let Some(snap) = snapshot else {
        return Vec::new();
    };

    let mut candidates = Vec::new();
    for chip in &snap.hwmon.chips {
        let lower_chip = chip.chip_name.to_ascii_lowercase();
        let is_nvme_or_dimm = matches!(lower_chip.as_str(), "nvme" | "spd5118" | "jc42" | "ee1004");

        for sensor in &chip.sensors {
            let key = sensor.id.canonical_key();
            if config.is_sensor_hidden(&key) || config.alerts.sensor_overrides.contains_key(&key) {
                continue;
            }

            let channel_tag = format!("{}{}", sensor.id.kind.sysfs_prefix(), sensor.id.channel);
            let fallback_label = if sensor.label.trim().is_empty() {
                channel_tag.as_str()
            } else {
                sensor.label.trim()
            };
            let resolved_label = config.resolve_sensor_label(&key, fallback_label);
            let chip_tag = if lower_chip == "nvme" && !chip.device_id.is_empty() {
                chip.device_id.clone()
            } else if chip.device_id.is_empty() || chip.device_id == chip.chip_name {
                chip.chip_name.clone()
            } else {
                format!("{} {}", chip.chip_name, chip.device_id)
            };

            let priority = if is_nvme_or_dimm && sensor.id.kind == SensorKind::Temperature {
                0
            } else if sensor.id.kind == SensorKind::Temperature {
                1
            } else {
                2
            };

            candidates.push(CandidateSensorAlert {
                canonical_key: key,
                display_name: format!("{resolved_label} ({chip_tag} · {channel_tag})"),
                chip_tag,
                kind: sensor.id.kind,
                priority,
            });
        }
    }

    candidates.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.display_name.cmp(&b.display_name))
            .then_with(|| a.canonical_key.cmp(&b.canonical_key))
    });
    candidates
}

const fn default_threshold_for_kind(kind: SensorKind) -> AlertThreshold {
    match kind {
        SensorKind::Temperature => AlertThreshold::new(65.0, 80.0, true),
        SensorKind::Fan => AlertThreshold::new(4500.0, 5500.0, true),
        SensorKind::Power => AlertThreshold::new(100.0, 150.0, true),
        SensorKind::Voltage => AlertThreshold::new(5.0, 12.0, true),
        SensorKind::Current => AlertThreshold::new(20.0, 40.0, true),
        SensorKind::Pwm => AlertThreshold::new(85.0, 98.0, true),
    }
}

fn infer_sensor_kind(snapshot: Option<&SystemSnapshot>, canonical_key: &str) -> SensorKind {
    if let Some(sensor) = find_sensor(snapshot, canonical_key) {
        return sensor.id.kind;
    }
    let channel = canonical_key.rsplit('/').next().unwrap_or("");
    if channel.starts_with("fan") {
        SensorKind::Fan
    } else if channel.starts_with("power") {
        SensorKind::Power
    } else if channel.starts_with("in") {
        SensorKind::Voltage
    } else if channel.starts_with("curr") {
        SensorKind::Current
    } else if channel.starts_with("pwm") {
        SensorKind::Pwm
    } else {
        SensorKind::Temperature
    }
}

fn find_sensor<'a>(
    snapshot: Option<&'a SystemSnapshot>,
    canonical_key: &str,
) -> Option<&'a HwmonSensor> {
    snapshot?
        .hwmon
        .chips
        .iter()
        .flat_map(|c| c.sensors.iter())
        .find(|s| s.id.canonical_key() == canonical_key)
}

const fn rule_kind_for_sensor(kind: SensorKind) -> RuleKind {
    match kind {
        SensorKind::Temperature => RuleKind::TempHigh,
        SensorKind::Fan => RuleKind::FanRpmHigh,
        SensorKind::Power => RuleKind::PowerWattsHigh,
        SensorKind::Pwm => RuleKind::PercentHigh,
        SensorKind::Voltage => RuleKind::VoltageHigh,
        SensorKind::Current => RuleKind::GenericHigh,
    }
}

// ============================================================================
// UI Rendering (416 px Inner Width, Frosted-Glass Safe)
// ============================================================================

fn resolve_alerts_colors(ctx: &SettingsContext<'_>) -> AlertsColors {
    let resolver = ColorResolver::from_theme_config(ctx.popup_theme_ctx, &ctx.config.theme);
    AlertsColors {
        primary_text: resolve_swatch(&resolver, ctx.config, PresetSwatch::PrimaryText),
        secondary_text: resolve_swatch(&resolver, ctx.config, PresetSwatch::SecondaryText),
        accent: resolve_swatch(&resolver, ctx.config, PresetSwatch::Accent),
        warn: resolve_swatch(&resolver, ctx.config, PresetSwatch::Warn),
        critical: resolve_swatch(&resolver, ctx.config, PresetSwatch::Critical),
        ok: resolve_swatch(&resolver, ctx.config, PresetSwatch::Ok),
    }
}

fn resolve_swatch(resolver: &ColorResolver, config: &PulseConfig, swatch: PresetSwatch) -> Rgba8 {
    let spec = ColorSpec::Preset(swatch);
    if config.theme.contrast_guard_enabled {
        resolver.resolve_with_contrast_guard(
            &spec,
            None,
            resolver.theme().bg_base,
            f64::from(config.theme.effective_min_contrast_ratio()),
        )
    } else {
        resolver.resolve(&spec, None)
    }
}

fn render_master_alerts_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: AlertsColors,
) -> Element<'a, SettingsMessage> {
    let header = bento_card_header(
        PulseIcon::Thermal,
        colors.accent,
        fl!("settings-alerts-desktop-title"),
        Some(status_badge(
            if ctx.config.alerts.desktop_notifications {
                fl!("common-enabled")
            } else {
                fl!("settings-alerts-status-off")
            },
            if ctx.config.alerts.desktop_notifications {
                colors.ok
            } else {
                colors.secondary_text
            },
        )),
    );

    let master_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::column::with_capacity(2)
                .spacing(2)
                .width(Length::Fill)
                .push(
                    widget::text::caption(fl!("settings-alerts-enable-title"))
                        .size(12.0)
                        .font(font::semibold())
                        .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
                )
                .push(muted_caption(
                    fl!("settings-alerts-enable-desc"),
                    colors.secondary_text,
                )),
        )
        .push(
            widget::toggler(ctx.config.alerts.desktop_notifications)
                .size(20.0)
                .on_toggle(SettingsMessage::ToggleDesktopNotifications),
        );

    let test_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(muted_caption(
            fl!("settings-alerts-test-prompt"),
            colors.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(pill_button(
            fl!("settings-alerts-send-test"),
            true,
            fl!("settings-alerts-send-test-desc"),
            SettingsMessage::SendTestAlert,
        ));

    let mut col = widget::column::with_capacity(6)
        .spacing(7)
        .width(Length::Fill)
        .push(header)
        .push(master_row)
        .push(widget::divider::horizontal::light())
        .push(render_cooldown_controls(ctx, colors))
        .push(test_row);

    if let Some(status) = ctx.state.alert_test_status.as_ref() {
        let (msg, tone) = match status {
            Ok(ok_msg) => (ok_msg.as_str(), colors.ok),
            Err(err_msg) => (err_msg.as_str(), colors.critical),
        };
        col = col.push(inline_status_banner(msg, tone));
    }

    bento_card(col).into()
}

fn render_cooldown_controls<'a>(
    ctx: &SettingsContext<'a>,
    colors: AlertsColors,
) -> Element<'a, SettingsMessage> {
    let eff_cooldown = ctx.config.alerts.effective_cooldown_secs();
    #[allow(clippy::cast_possible_truncation)]
    let slider_cooldown =
        eff_cooldown.clamp(COOLDOWN_SLIDER_MIN_SECS, COOLDOWN_SLIDER_MAX_SECS) as u32;
    let cooldown_label = fl!("settings-alerts-cooldown");

    let cooldown_header = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(
            widget::text::caption(cooldown_label.clone())
                .size(11.5)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::caption(fl!("settings-seconds-short", value = eff_cooldown))
                .size(11.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        );

    #[allow(clippy::cast_possible_truncation)]
    let cooldown_slider = widget::slider(
        (COOLDOWN_SLIDER_MIN_SECS as u32)..=(COOLDOWN_SLIDER_MAX_SECS as u32),
        slider_cooldown,
        |v| SettingsMessage::SetAlertCooldownSecs(u64::from(v)),
    )
    .step(COOLDOWN_SLIDER_STEP_SECS as u32)
    .name(cooldown_label)
    .width(Length::Fill);

    widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(cooldown_header)
        .push(cooldown_slider)
        .into()
}

fn render_builtin_rules_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: AlertsColors,
) -> Element<'a, SettingsMessage> {
    let header = bento_card_header(
        PulseIcon::Cpu,
        colors.accent,
        fl!("settings-alerts-builtin-title"),
        None,
    );

    let caps = ctx.snapshot.map(DeviceCapabilities::from_snapshot);
    let temp_unit = ctx.config.units.temp;
    let rules: [(String, AlertRuleTarget, AlertThreshold, RuleKind, bool); 8] = [
        (
            fl!("settings-alerts-rule-cpu-usage"),
            AlertRuleTarget::CpuUsage,
            ctx.config.alerts.cpu_usage,
            RuleKind::PercentHigh,
            true,
        ),
        (
            fl!("settings-alerts-rule-cpu-temp"),
            AlertRuleTarget::CpuTemp,
            ctx.config.alerts.cpu_temp_c,
            RuleKind::TempHigh,
            caps.is_none_or(|c| c.has_cpu_temp),
        ),
        (
            fl!("settings-alerts-rule-gpu-usage"),
            AlertRuleTarget::GpuUsage,
            ctx.config.alerts.gpu_usage,
            RuleKind::PercentHigh,
            caps.is_none_or(|c| c.has_nvidia_gpu || c.has_hardware_drm_gpu),
        ),
        (
            fl!("settings-alerts-rule-gpu-temp"),
            AlertRuleTarget::GpuTemp,
            ctx.config.alerts.gpu_temp_c,
            RuleKind::TempHigh,
            caps.is_none_or(|c| c.has_nvidia_gpu || c.has_hardware_drm_gpu),
        ),
        (
            fl!("settings-alerts-rule-memory-usage"),
            AlertRuleTarget::MemoryUsage,
            ctx.config.alerts.memory_usage,
            RuleKind::PercentHigh,
            true,
        ),
        (
            fl!("settings-alerts-rule-swap-usage"),
            AlertRuleTarget::SwapUsage,
            ctx.config.alerts.swap_usage,
            RuleKind::PercentHigh,
            caps.is_none_or(|c| c.has_swap || c.has_zram || c.has_zswap),
        ),
        (
            fl!("settings-alerts-rule-disk-usage"),
            AlertRuleTarget::DiskUsage,
            ctx.config.alerts.disk_usage,
            RuleKind::PercentHigh,
            true,
        ),
        (
            fl!("settings-alerts-rule-battery-low"),
            AlertRuleTarget::BatteryLow,
            ctx.config.alerts.battery_low,
            RuleKind::PercentLow,
            caps.is_none_or(|c| c.has_battery),
        ),
    ];

    let mut col = widget::column::with_capacity(1 + rules.len() * 2)
        .spacing(7)
        .width(Length::Fill)
        .push(header);

    for (idx, (title, target, rule, kind, detected)) in rules.into_iter().enumerate() {
        if idx > 0 {
            col = col.push(widget::divider::horizontal::light());
        }
        col = col.push(render_threshold_rule_editor(
            &title, target, rule, kind, temp_unit, colors, None, detected,
        ));
    }

    bento_card(col).into()
}

fn render_custom_sensor_alerts_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: AlertsColors,
) -> Element<'a, SettingsMessage> {
    let header = bento_card_header(
        PulseIcon::Storage,
        colors.accent,
        fl!("settings-alerts-custom-title"),
        Some(status_badge(
            fl!(
                "settings-alerts-rule-count",
                count = ctx.config.alerts.sensor_overrides.len()
            ),
            colors.secondary_text,
        )),
    );

    let candidates = discover_candidate_sensor_alerts(ctx.snapshot, ctx.config);

    let mut col = widget::column::with_capacity(6 + ctx.config.alerts.sensor_overrides.len() * 2)
        .spacing(7)
        .width(Length::Fill)
        .push(header);

    if candidates.is_empty() {
        let has_any_hwmon = ctx
            .snapshot
            .is_some_and(|s| s.hwmon.chips.iter().any(|c| !c.sensors.is_empty()));
        let empty_msg = if ctx.snapshot.is_none() {
            fl!("settings-alerts-waiting-snapshot")
        } else if !has_any_hwmon {
            fl!("settings-alerts-no-hwmon-detected")
        } else {
            fl!("settings-alerts-all-configured")
        };
        col = col.push(muted_caption(empty_msg, colors.secondary_text));
    } else {
        col = col.push(render_candidate_picker(ctx, &candidates, colors));
    }

    if ctx.config.alerts.sensor_overrides.is_empty() {
        col = col.push(muted_caption(
            fl!("settings-alerts-no-custom-rules"),
            colors.secondary_text,
        ));
    } else {
        col = col.push(render_existing_sensor_rules(ctx, colors));
    }

    bento_card(col).into()
}

fn render_candidate_picker<'a>(
    ctx: &SettingsContext<'a>,
    candidates: &[CandidateSensorAlert],
    colors: AlertsColors,
) -> Element<'a, SettingsMessage> {
    let quick_nvme_dimm: Vec<&CandidateSensorAlert> = candidates
        .iter()
        .filter(|c| c.priority == 0)
        .take(MAX_QUICK_ADD_CHIPS)
        .collect();

    let selected_idx = ctx
        .state
        .selected_new_sensor_alert_key
        .as_deref()
        .and_then(|sel| candidates.iter().position(|c| c.canonical_key == sel))
        .unwrap_or(0);
    let active_candidate = &candidates[selected_idx];

    let mut col = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill);

    if !quick_nvme_dimm.is_empty() {
        let mut chips: Vec<Element<'a, SettingsMessage>> =
            Vec::with_capacity(quick_nvme_dimm.len());
        for cand in quick_nvme_dimm {
            let is_sel = cand.canonical_key == active_candidate.canonical_key;
            let raw_chip = fl!(
                "settings-alerts-quick-add-chip",
                sensor = cand.display_name.as_str()
            );
            let label = truncate_ellipsis(&raw_chip, 26);
            chips.push(pill_button(
                label,
                is_sel,
                fl!(
                    "settings-alerts-select-candidate-desc",
                    sensor = cand.display_name.as_str()
                ),
                SettingsMessage::SelectNewSensorAlertKey(Some(cand.canonical_key.clone())),
            ));
        }
        col = col.push(muted_caption(
            fl!("settings-alerts-quick-select-label"),
            colors.secondary_text,
        ));
        col = col.push(
            widget::flex_row(chips)
                .column_spacing(4)
                .row_spacing(4)
                .width(Length::Fill),
        );
    }

    let dropdown_labels: Vec<String> = candidates
        .iter()
        .map(|c| truncate_ellipsis(&c.display_name, 34))
        .collect();
    let candidate_keys: Vec<String> = candidates.iter().map(|c| c.canonical_key.clone()).collect();

    let picker_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::dropdown(dropdown_labels, Some(selected_idx), move |idx| {
                SettingsMessage::SelectNewSensorAlertKey(candidate_keys.get(idx).cloned())
            })
            .width(Length::Fill),
        )
        .push(pill_button(
            fl!("settings-alerts-add-sensor-rule"),
            true,
            fl!(
                "settings-alerts-add-sensor-rule-desc",
                sensor = active_candidate.display_name.as_str()
            ),
            SettingsMessage::UpdateAlertRule(
                AlertRuleTarget::Sensor(active_candidate.canonical_key.clone()),
                default_threshold_for_kind(active_candidate.kind),
            ),
        ));

    col.push(picker_row).into()
}

fn render_existing_sensor_rules<'a>(
    ctx: &SettingsContext<'a>,
    colors: AlertsColors,
) -> Element<'a, SettingsMessage> {
    let temp_unit = ctx.config.units.temp;
    let mut col = widget::column::with_capacity(ctx.config.alerts.sensor_overrides.len() * 2)
        .spacing(7)
        .width(Length::Fill);

    for (key, &rule) in &ctx.config.alerts.sensor_overrides {
        col = col.push(widget::divider::horizontal::light());
        let kind = infer_sensor_kind(ctx.snapshot, key);
        let fallback = find_sensor(ctx.snapshot, key)
            .map(|s| s.label.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(key.as_str());
        let label = ctx.config.resolve_sensor_label(key, fallback);
        let title = truncate_ellipsis(label, MAX_RULE_TITLE_CHARS);

        col = col.push(render_threshold_rule_editor(
            &title,
            AlertRuleTarget::Sensor(key.clone()),
            rule,
            rule_kind_for_sensor(kind),
            temp_unit,
            colors,
            Some(key.clone()),
            true,
        ));
    }
    col.into()
}

#[allow(clippy::too_many_arguments)]
fn render_threshold_rule_editor<'a>(
    title: &str,
    target: AlertRuleTarget,
    rule: AlertThreshold,
    kind: RuleKind,
    temp_unit: TempUnit,
    colors: AlertsColors,
    remove_sensor_key: Option<String>,
    detected_on_host: bool,
) -> Element<'a, SettingsMessage> {
    let mut header_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(title.to_owned())
                .size(11.5)
                .font(font::semibold())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(if detected_on_host {
                    colors.primary_text
                } else {
                    colors.secondary_text
                }))),
        );

    if !detected_on_host {
        header_row = header_row.push(status_badge(
            fl!("settings-common-not-detected"),
            colors.secondary_text,
        ));
    }

    header_row = header_row.push(widget::space::horizontal().width(Length::Fill));

    if let Some(sensor_key) = remove_sensor_key {
        header_row = header_row.push(pill_button(
            fl!("settings-alerts-remove"),
            false,
            fl!("settings-alerts-remove-desc", rule = title),
            SettingsMessage::RemoveSensorAlertRule(sensor_key),
        ));
    }

    let notify_target = target.clone();
    header_row = header_row.push(widget::toggler(rule.notify).size(18.0).on_toggle(
        move |notify| {
            SettingsMessage::UpdateAlertRule(
                notify_target.clone(),
                AlertThreshold { notify, ..rule },
            )
        },
    ));

    let warn_row = render_threshold_bound_row(
        title,
        fl!("settings-alerts-bound-warn"),
        colors.warn,
        true,
        target.clone(),
        rule,
        kind,
        temp_unit,
        colors.primary_text,
    );
    let crit_row = render_threshold_bound_row(
        title,
        fl!("settings-alerts-bound-crit"),
        colors.critical,
        false,
        target,
        rule,
        kind,
        temp_unit,
        colors.primary_text,
    );

    widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(header_row)
        .push(warn_row)
        .push(crit_row)
        .into()
}

#[allow(clippy::too_many_arguments)]
fn render_threshold_bound_row<'a>(
    rule_title: &str,
    label: String,
    label_color: Rgba8,
    is_warn: bool,
    target: AlertRuleTarget,
    rule: AlertThreshold,
    kind: RuleKind,
    temp_unit: TempUnit,
    value_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let is_low = kind == RuleKind::PercentLow;
    let (min_disp, max_disp, step_disp) = slider_bounds_for_rule(kind, temp_unit);
    let raw_val = if is_warn { rule.warn } else { rule.critical };
    let val_disp = match kind {
        RuleKind::TempHigh => celsius_to_display(raw_val, temp_unit).clamp(min_disp, max_disp),
        _ => raw_val.clamp(min_disp, max_disp),
    };

    let make_msg = move |next_disp: f32| {
        let val_stored = match kind {
            RuleKind::TempHigh => display_to_celsius(next_disp, temp_unit),
            _ => next_disp,
        };
        let updated = if is_warn {
            with_warn_clamped(rule, val_stored, is_low)
        } else {
            with_critical_clamped(rule, val_stored, is_low)
        };
        SettingsMessage::UpdateAlertRule(target.clone(), updated)
    };

    let dec_msg = make_msg((val_disp - step_disp).clamp(min_disp, max_disp));
    let inc_msg = make_msg((val_disp + step_disp).clamp(min_disp, max_disp));
    let formatted_val = format_rule_value(kind, temp_unit, val_disp);
    let slider_a11y_name = format!("{rule_title} — {label}");

    render_threshold_slider_row(
        label,
        slider_a11y_name,
        label_color,
        val_disp,
        min_disp,
        max_disp,
        step_disp,
        formatted_val,
        value_color,
        make_msg,
        move || dec_msg,
        move || inc_msg,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_threshold_slider_row<'a>(
    label: String,
    slider_a11y_name: String,
    label_color: Rgba8,
    value_disp: f32,
    min_disp: f32,
    max_disp: f32,
    step_disp: f32,
    formatted_val: String,
    value_color: Rgba8,
    on_slide: impl Fn(f32) -> SettingsMessage + 'a,
    on_dec: impl FnOnce() -> SettingsMessage,
    on_inc: impl FnOnce() -> SettingsMessage,
) -> Element<'a, SettingsMessage> {
    widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption(label.clone())
                .size(10.5)
                .font(font::semibold())
                .width(Length::Fixed(32.0))
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(label_color))),
        )
        .push(pill_button(
            "-",
            false,
            fl!("settings-alerts-decrease-desc", bound = label.clone()),
            on_dec(),
        ))
        .push(
            widget::slider(min_disp..=max_disp, value_disp, on_slide)
                .step(step_disp)
                .name(slider_a11y_name)
                .width(Length::Fill),
        )
        .push(pill_button(
            "+",
            false,
            fl!("settings-alerts-increase-desc", bound = label),
            on_inc(),
        ))
        .push(
            widget::container(
                widget::text::caption(formatted_val)
                    .size(11.0)
                    .font(font::mono())
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(value_color))),
            )
            .width(Length::Fixed(60.0))
            .align_x(Horizontal::Right),
        )
        .into()
}

fn slider_bounds_for_rule(kind: RuleKind, temp_unit: TempUnit) -> (f32, f32, f32) {
    match kind {
        RuleKind::PercentHigh | RuleKind::PercentLow => (0.0_f32, 100.0_f32, 1.0_f32),
        RuleKind::TempHigh => match temp_unit {
            TempUnit::Celsius => (TEMP_MIN_C, TEMP_MAX_C, 1.0_f32),
            TempUnit::Fahrenheit => (
                celsius_to_display(TEMP_MIN_C, TempUnit::Fahrenheit).round(),
                celsius_to_display(TEMP_MAX_C, TempUnit::Fahrenheit).round(),
                1.0_f32,
            ),
        },
        RuleKind::FanRpmHigh => (500.0_f32, 10_000.0_f32, 100.0_f32),
        RuleKind::PowerWattsHigh => (5.0_f32, 500.0_f32, 5.0_f32),
        RuleKind::VoltageHigh => (0.0_f32, 25.0_f32, 0.05_f32),
        RuleKind::GenericHigh => (0.0_f32, 200.0_f32, 1.0_f32),
    }
}

fn format_rule_value(kind: RuleKind, temp_unit: TempUnit, value_disp: f32) -> String {
    let value = format!("{value_disp:.0}");
    match kind {
        RuleKind::PercentHigh | RuleKind::PercentLow => {
            fl!("settings-alerts-val-percent", value = value)
        }
        RuleKind::TempHigh => match temp_unit {
            TempUnit::Celsius => fl!("settings-alerts-val-celsius", value = value),
            TempUnit::Fahrenheit => fl!("settings-alerts-val-fahrenheit", value = value),
        },
        RuleKind::FanRpmHigh => fl!("settings-alerts-val-rpm", value = value),
        RuleKind::PowerWattsHigh => fl!("settings-alerts-val-watts", value = value),
        RuleKind::VoltageHigh => format!("{value_disp:.2} V"),
        RuleKind::GenericHigh => value,
    }
}

fn inline_status_banner<'a>(message: &str, color: Rgba8) -> Element<'a, SettingsMessage> {
    widget::container(
        widget::text::caption(message.to_owned())
            .size(10.5)
            .class(theme::Text::Color(rgba8_to_color(color))),
    )
    .padding(Padding::from([5, 7]))
    .width(Length::Fill)
    .class(theme::Container::custom(move |theme| {
        let cosmic = theme.cosmic();
        let tint = rgba8_to_color(color);
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(tint.scale_alpha(0.12))),
            border: Border {
                color: tint.scale_alpha(if cosmic.is_high_contrast { 0.90 } else { 0.45 }),
                width: 1.0,
                radius: cosmic.corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    }))
    .into()
}

fn pill_button<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_description: impl Into<String>,
    on_press: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let text = label.into();
    widget::button::custom(
        widget::text::caption(text.clone())
            .size(10.5)
            .font(if active {
                font::semibold()
            } else {
                font::default()
            })
            .wrapping(Wrapping::None),
    )
    .name(text)
    .description(a11y_description.into())
    .selected(active)
    .padding(Padding::from([3, 7]))
    .on_press(on_press)
    .class(pill_button_class(active))
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointerState {
    Idle,
    Hovered,
    Pressed,
}

fn pill_button_style(
    active: bool,
    focused: bool,
    theme: &cosmic::Theme,
    pointer: PointerState,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let comp = &bg_layer.component;

    let mut s = widget::button::Style::new();
    s.border_radius = cosmic.corner_radii.radius_xs.into();

    if active {
        s.background = Some(Background::Color(cosmic.accent.base.into()));
        s.text_color = Some(cosmic.accent.on.into());
        s.icon_color = Some(cosmic.accent.on.into());
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = if focused {
            Color::from(cosmic.accent.on)
        } else if cosmic.is_high_contrast {
            Color::from(bg_layer.divider)
        } else {
            Color::from(cosmic.accent.base)
        };
    } else {
        let fill = match pointer {
            PointerState::Pressed => Color::from(comp.pressed),
            PointerState::Hovered => Color::from(comp.hover),
            PointerState::Idle if cosmic.is_high_contrast => Color::from(comp.base),
            PointerState::Idle if theme.transparent => {
                let base = Color::from(comp.base);
                Color {
                    a: base.a.min(0.48),
                    ..base
                }
            }
            PointerState::Idle => Color::from(comp.base).scale_alpha(0.75),
        };
        let border = if focused {
            Color::from(cosmic.accent.base)
        } else if cosmic.is_high_contrast {
            Color::from(bg_layer.divider)
        } else {
            let alpha = if pointer == PointerState::Idle {
                0.45
            } else {
                0.80
            };
            Color::from(bg_layer.divider).scale_alpha(alpha)
        };
        s.background = Some(Background::Color(fill));
        s.text_color = Some(comp.on.into());
        s.icon_color = Some(comp.on.into());
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = border;
    }
    s
}

fn pill_button_class(active: bool) -> theme::Button {
    theme::Button::Custom {
        active: Box::new(move |focused, theme| {
            pill_button_style(active, focused, theme, PointerState::Idle)
        }),
        disabled: Box::new(move |theme| {
            pill_button_style(active, false, theme, PointerState::Idle)
        }),
        hovered: Box::new(move |focused, theme| {
            pill_button_style(active, focused, theme, PointerState::Hovered)
        }),
        pressed: Box::new(move |focused, theme| {
            pill_button_style(active, focused, theme, PointerState::Pressed)
        }),
    }
}

#[cfg(test)]
mod tests {
    use pulse_config::ThemeContext;
    use pulse_telemetry::{HwmonChip, SensorId};

    use super::*;
    use crate::model::PanelFrame;
    use crate::views::settings::SettingsState;

    #[test]
    fn celsius_fahrenheit_alert_threshold_round_trip() {
        let c = 75.0_f32;
        let f = celsius_to_display(c, TempUnit::Fahrenheit);
        assert!((f - 167.0).abs() < 0.01);
        let back = display_to_celsius(f, TempUnit::Fahrenheit);
        assert!((back - c).abs() < 0.05);

        assert!((display_to_celsius(82.5, TempUnit::Celsius) - 82.5).abs() < f32::EPSILON);
    }

    #[test]
    fn threshold_ordering_clamp_enforces_high_and_low_invariants() {
        let high = AlertThreshold::new(75.0, 90.0, true);
        let pushed_warn = with_warn_clamped(high, 95.0, false);
        assert!((pushed_warn.warn - 95.0).abs() < f32::EPSILON);
        assert!((pushed_warn.critical - 95.0).abs() < f32::EPSILON);

        let pulled_crit = with_critical_clamped(high, 65.0, false);
        assert!((pulled_crit.warn - 65.0).abs() < f32::EPSILON);
        assert!((pulled_crit.critical - 65.0).abs() < f32::EPSILON);

        // BatteryLow: warn >= critical
        let low = AlertThreshold::new(20.0, 10.0, true);
        let pushed_low_warn = with_warn_clamped(low, 5.0, true);
        assert!((pushed_low_warn.warn - 5.0).abs() < f32::EPSILON);
        assert!((pushed_low_warn.critical - 5.0).abs() < f32::EPSILON);

        let pushed_low_crit = with_critical_clamped(low, 25.0, true);
        assert!((pushed_low_crit.warn - 25.0).abs() < f32::EPSILON);
        assert!((pushed_low_crit.critical - 25.0).abs() < f32::EPSILON);
    }

    #[test]
    fn discover_candidate_sensors_prioritizes_nvme_and_dimm_and_skips_configured() {
        let mut cfg = PulseConfig::default();
        let configured_key = String::from("acpitz/virtual/temp1");
        cfg.alerts
            .sensor_overrides
            .insert(configured_key, AlertThreshold::new(70.0, 85.0, true));

        let mut snap = SystemSnapshot::default();
        snap.hwmon.chips.push(HwmonChip {
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:00"),
            sensors: vec![HwmonSensor {
                id: SensorId {
                    chip_name: String::from("acpi_fan"),
                    device_id: String::from("INTC1063:00"),
                    kind: SensorKind::Fan,
                    channel: 1,
                },
                label: String::from("fan1"),
                value: 2000.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });
        snap.hwmon.chips.push(HwmonChip {
            chip_name: String::from("acpitz"),
            device_id: String::from("virtual"),
            sensors: vec![HwmonSensor {
                id: SensorId {
                    chip_name: String::from("acpitz"),
                    device_id: String::from("virtual"),
                    kind: SensorKind::Temperature,
                    channel: 1,
                },
                label: String::from("temp1"),
                value: 45.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });
        snap.hwmon.chips.push(HwmonChip {
            chip_name: String::from("nvme"),
            device_id: String::from("nvme0"),
            sensors: vec![HwmonSensor {
                id: SensorId {
                    chip_name: String::from("nvme"),
                    device_id: String::from("nvme0"),
                    kind: SensorKind::Temperature,
                    channel: 1,
                },
                label: String::from("Composite"),
                value: 39.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });
        snap.hwmon.chips.push(HwmonChip {
            chip_name: String::from("spd5118"),
            device_id: String::from("10-0050"),
            sensors: vec![HwmonSensor {
                id: SensorId {
                    chip_name: String::from("spd5118"),
                    device_id: String::from("10-0050"),
                    kind: SensorKind::Temperature,
                    channel: 1,
                },
                label: String::from("DIMM 0"),
                value: 40.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });

        let cands = discover_candidate_sensor_alerts(Some(&snap), &cfg);
        assert_eq!(cands.len(), 3);
        // Priority 0: nvme and spd5118 come before acpi_fan (priority 2)
        assert_eq!(cands[0].priority, 0);
        assert_eq!(cands[1].priority, 0);
        assert_eq!(cands[2].priority, 2);
        assert!(
            cands
                .iter()
                .all(|c| c.canonical_key != "acpitz/virtual/temp1")
        );
    }

    #[test]
    fn alerts_view_constructs_with_fahrenheit_overrides_and_status_banner() {
        let mut cfg = PulseConfig::default();
        cfg.alerts.desktop_notifications = true;
        cfg.units.temp = TempUnit::Fahrenheit;
        cfg.alerts.sensor_overrides.insert(
            String::from("nvme/nvme0/temp1"),
            AlertThreshold::new(65.0, 80.0, true),
        );
        let panel_frame = PanelFrame::default();
        let state = SettingsState {
            alert_test_status: Some(Ok(String::from("Sent via XDG Portal"))),
            ..SettingsState::default()
        };

        let ctx = SettingsContext {
            config: &cfg,
            snapshot: None,
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &[],
            panel_theme_ctx: ThemeContext::cosmic_dark(),
            popup_theme_ctx: ThemeContext::cosmic_dark(),
            state: &state,
            in_flatpak: false,
        };
        let _el = view(&ctx);
    }

    #[test]
    fn threshold_slider_value_slot_fits_max_fan_rpm_within_416px_popover() {
        let worst = format_rule_value(RuleKind::FanRpmHigh, TempUnit::Celsius, 10_000.0);
        assert_eq!(worst, "10000 RPM");
        // At 11.0 px monospace (~6.4 px/char), 9 chars = 57.6 px <= 60.0 px reserved slot.
        #[allow(clippy::cast_precision_loss)]
        let est_px = (worst.chars().count() as f32) * 6.4;
        assert!(
            est_px <= 60.0,
            "worst value {worst:?} ({est_px:.1}px) > 60px"
        );

        // 32px label + 4 + 22px '-' + 4 + slider + 4 + 22px '+' + 4 + 60px value = 152px fixed <= 392px.
        let fixed_chrome = 32.0 + 4.0 + 22.0 + 4.0 + 4.0 + 22.0 + 4.0 + 60.0;
        let card_inner_w = 416.0 - 4.0 - 20.0;
        assert!(card_inner_w - fixed_chrome >= 200.0);
    }
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Sensors, aliases, NIC visibility, and hardware probe settings sub-tab (`SettingsTab::Sensors`).

use std::collections::BTreeSet;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    ColorResolver, ColorSpec, DeviceCapabilities, PresetSwatch, PulseConfig, Rgba8, TempUnit,
};
use pulse_telemetry::{
    HwmonChip, HwmonSensor, InterfaceKind, LinkState, NetworkInterfaceSnapshot, SensorKind,
    SystemSnapshot,
};

use super::{SettingsContext, SettingsMessage};
use crate::fl;
use crate::format::fmt_temp;
use crate::icons::PulseIcon;
use crate::views::tabs::{is_sensor_pinned, truncate_ellipsis};
use crate::widgets::{
    bento_card, bento_card_header, bento_card_with_accent, muted_caption, rgba8_to_color,
    status_badge,
};

/// Maximum characters preserved for chip group headers inside the `416 px` inner width.
const MAX_CHIP_TITLE_CHARS: usize = 30;

/// Maximum characters preserved for sensor labels inside the `416 px` inner width.
const MAX_SENSOR_LABEL_CHARS: usize = 24;

/// Maximum characters preserved for raw sensor metadata subtitles inside the `416 px` inner width.
const MAX_SENSOR_META_CHARS: usize = 34;

/// Maximum characters preserved for NIC names inside the `416 px` inner width.
const MAX_NIC_NAME_CHARS: usize = 18;

/// Pure view-model entry for one discovered `hwmon` sensor in Sensors Settings.
#[derive(Debug, Clone, PartialEq)]
struct SensorSettingsItem {
    canonical_key: String,
    channel_tag: String,
    raw_label: String,
    resolved_label: String,
    custom_alias: Option<String>,
    formatted_value: String,
    fault: bool,
    hidden: bool,
    pinned: bool,
}

/// Pure view-model group for one `hwmon` chip card.
#[derive(Debug, Clone, PartialEq)]
struct ChipSettingsGroup {
    title: String,
    chip_name: String,
    device_id: String,
    sensors: Vec<SensorSettingsItem>,
}

/// Pure view-model entry for one network interface visibility row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NicSettingsItem {
    name: String,
    display_name: String,
    category_tag: String,
    link_label: String,
    link_up: bool,
    hidden: bool,
    present_in_snapshot: bool,
}

/// Complete pure, unit-testable model backing `settings/sensors.rs`.
#[derive(Debug, Clone, PartialEq)]
struct SensorsSettingsModel {
    query: String,
    total_hwmon_sensors: usize,
    matching_hwmon_sensors: usize,
    chips: Vec<ChipSettingsGroup>,
    offline_configured_keys: Vec<String>,
    nics: Vec<NicSettingsItem>,
    total_nics: usize,
    primary_text: Rgba8,
    secondary_text: Rgba8,
    accent: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    ok: Rgba8,
}

/// Renders the Sensors settings section (`SettingsTab::Sensors`) within `416 px` inner width.
pub(crate) fn view<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let model = build_sensors_settings_model(ctx);

    let mut col = widget::column::with_capacity(8 + model.chips.len())
        .spacing(8)
        .width(Length::Fill);

    col = col.push(render_search_bar(ctx, &model));
    if let Some(probes_card) = render_hardware_probes_card(ctx, &model) {
        col = col.push(probes_card);
    }
    col = col.push(render_nic_visibility_card(ctx, &model));
    col = col.push(render_hwmon_section(ctx, &model));

    col.into()
}

// ============================================================================
// Pure Model Construction & Search Filtering
// ============================================================================

fn build_sensors_settings_model(ctx: &SettingsContext<'_>) -> SensorsSettingsModel {
    let resolver = ColorResolver::from_theme_config(ctx.popup_theme_ctx, &ctx.config.theme);
    let primary_text = resolve_swatch(&resolver, ctx.config, PresetSwatch::PrimaryText);
    let secondary_text = resolve_swatch(&resolver, ctx.config, PresetSwatch::SecondaryText);
    let accent = resolve_swatch(&resolver, ctx.config, PresetSwatch::Accent);
    let warn = resolve_swatch(&resolver, ctx.config, PresetSwatch::Warn);
    let critical = resolve_swatch(&resolver, ctx.config, PresetSwatch::Critical);
    let ok = resolve_swatch(&resolver, ctx.config, PresetSwatch::Ok);

    let query = ctx.state.sensor_search.trim().to_lowercase();
    let (total_hwmon_sensors, matching_hwmon_sensors, seen_keys, chips) =
        build_hwmon_groups(ctx.snapshot, ctx.config, &query);
    let offline_configured_keys = collect_offline_sensor_keys(ctx.config, &seen_keys, &query);
    let (nics, total_nics) = build_nic_items(ctx.snapshot, ctx.config, &query);

    SensorsSettingsModel {
        query,
        total_hwmon_sensors,
        matching_hwmon_sensors,
        chips,
        offline_configured_keys,
        nics,
        total_nics,
        primary_text,
        secondary_text,
        accent,
        warn,
        critical,
        ok,
    }
}

fn build_hwmon_groups(
    snapshot: Option<&SystemSnapshot>,
    config: &PulseConfig,
    query: &str,
) -> (usize, usize, BTreeSet<String>, Vec<ChipSettingsGroup>) {
    let mut total_hwmon_sensors = 0_usize;
    let mut matching_hwmon_sensors = 0_usize;
    let mut seen_keys = BTreeSet::new();
    let mut chips = Vec::new();

    if let Some(snap) = snapshot {
        for chip in &snap.hwmon.chips {
            total_hwmon_sensors += chip.sensors.len();
            let chip_matches = matches_chip_query(chip, query);
            let mut sensors_out = Vec::new();

            for sensor in &chip.sensors {
                let key = sensor.id.canonical_key();
                seen_keys.insert(key.clone());

                let channel_tag = format!("{}{}", sensor.id.kind.sysfs_prefix(), sensor.id.channel);
                let raw_label = if sensor.label.trim().is_empty() {
                    channel_tag.clone()
                } else {
                    sensor.label.trim().to_owned()
                };
                let custom_alias = config
                    .sensor_aliases
                    .get(&key)
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty());
                let resolved_label = custom_alias.clone().unwrap_or_else(|| raw_label.clone());

                if !query.is_empty()
                    && !chip_matches
                    && !matches_sensor_query(&key, &channel_tag, &raw_label, &resolved_label, query)
                {
                    continue;
                }

                matching_hwmon_sensors += 1;
                sensors_out.push(SensorSettingsItem {
                    hidden: config.is_sensor_hidden(&key),
                    pinned: is_sensor_pinned(config, &key),
                    formatted_value: format_hwmon_reading(sensor, config.units.temp),
                    fault: sensor.fault,
                    canonical_key: key,
                    channel_tag,
                    raw_label,
                    resolved_label,
                    custom_alias,
                });
            }

            if !sensors_out.is_empty() {
                chips.push(ChipSettingsGroup {
                    title: truncate_ellipsis(&format_chip_title(chip), MAX_CHIP_TITLE_CHARS),
                    chip_name: chip.chip_name.clone(),
                    device_id: chip.device_id.clone(),
                    sensors: sensors_out,
                });
            }
        }
    }

    chips.sort_by(|a, b| {
        a.chip_name
            .to_ascii_lowercase()
            .cmp(&b.chip_name.to_ascii_lowercase())
            .then_with(|| a.device_id.cmp(&b.device_id))
    });

    (
        total_hwmon_sensors,
        matching_hwmon_sensors,
        seen_keys,
        chips,
    )
}

fn collect_offline_sensor_keys(
    config: &PulseConfig,
    seen_keys: &BTreeSet<String>,
    query: &str,
) -> Vec<String> {
    let mut offline_keys = BTreeSet::new();
    for key in &config.hidden_sensors {
        if !seen_keys.contains(key) {
            offline_keys.insert(key.clone());
        }
    }
    for (key, alias) in &config.sensor_aliases {
        if !alias.trim().is_empty() && !seen_keys.contains(key) {
            offline_keys.insert(key.clone());
        }
    }
    offline_keys
        .into_iter()
        .filter(|key| {
            if query.is_empty() {
                return true;
            }
            let alias = config.sensor_aliases.get(key).map_or("", String::as_str);
            key.to_ascii_lowercase().contains(query) || alias.to_ascii_lowercase().contains(query)
        })
        .collect()
}

fn build_nic_items(
    snapshot: Option<&SystemSnapshot>,
    config: &PulseConfig,
    query: &str,
) -> (Vec<NicSettingsItem>, usize) {
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    let mut total_nics = 0_usize;

    if let Some(snap) = snapshot {
        total_nics = snap.network.interfaces.len();
        for nic in &snap.network.interfaces {
            seen.insert(nic.name.clone());
            if !query.is_empty() && !matches_nic_query(nic, query) {
                continue;
            }
            items.push(NicSettingsItem {
                display_name: truncate_ellipsis(&nic.name, MAX_NIC_NAME_CHARS),
                name: nic.name.clone(),
                category_tag: nic_category_label(nic),
                link_label: link_state_label(nic.link_state),
                link_up: nic.link_state == LinkState::Up,
                hidden: config.is_nic_hidden(&nic.name),
                present_in_snapshot: true,
            });
        }
    }

    for hidden_name in &config.hidden_nics {
        if seen.contains(hidden_name) {
            continue;
        }
        if !query.is_empty() && !hidden_name.to_lowercase().contains(query) {
            continue;
        }
        items.push(NicSettingsItem {
            display_name: truncate_ellipsis(hidden_name, MAX_NIC_NAME_CHARS),
            name: hidden_name.clone(),
            category_tag: fl!("settings-sensors-nic-cat-saved"),
            link_label: fl!("settings-sensors-link-offline"),
            link_up: false,
            hidden: true,
            present_in_snapshot: false,
        });
    }

    items.sort_by(|a, b| a.name.cmp(&b.name));
    (items, total_nics)
}

fn matches_chip_query(chip: &HwmonChip, query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    chip.chip_name.to_ascii_lowercase().contains(query_lower)
        || chip.device_id.to_ascii_lowercase().contains(query_lower)
        || format_chip_title(chip)
            .to_ascii_lowercase()
            .contains(query_lower)
}

fn matches_sensor_query(
    canonical_key: &str,
    channel_tag: &str,
    raw_label: &str,
    resolved_label: &str,
    query_lower: &str,
) -> bool {
    canonical_key.to_ascii_lowercase().contains(query_lower)
        || channel_tag.to_ascii_lowercase().contains(query_lower)
        || raw_label.to_ascii_lowercase().contains(query_lower)
        || resolved_label.to_ascii_lowercase().contains(query_lower)
}

fn matches_nic_query(nic: &NetworkInterfaceSnapshot, query_lower: &str) -> bool {
    nic.name.to_lowercase().contains(query_lower)
        || nic
            .driver
            .as_deref()
            .is_some_and(|d| d.to_lowercase().contains(query_lower))
        || nic_category_label(nic).to_lowercase().contains(query_lower)
}

fn nic_category_label(nic: &NetworkInterfaceSnapshot) -> String {
    if nic.is_vpn || matches!(nic.kind, InterfaceKind::Vpn) {
        fl!("settings-sensors-nic-cat-vpn")
    } else if nic.is_virtual {
        fl!("settings-sensors-nic-cat-virtual")
    } else {
        fl!("settings-sensors-nic-cat-physical")
    }
}

fn link_state_label(state: LinkState) -> String {
    match state {
        LinkState::Up => fl!("settings-sensors-link-up"),
        LinkState::Down => fl!("settings-sensors-link-down"),
        LinkState::Dormant => fl!("settings-sensors-link-dormant"),
        LinkState::Unknown => fl!("common-unknown"),
    }
}

fn format_chip_title(chip: &HwmonChip) -> String {
    let raw_name = chip.chip_name.trim();
    let raw_dev = chip.device_id.trim();
    if raw_name.is_empty() {
        return if chip.hwmon_dir.is_empty() {
            String::from("hwmon")
        } else {
            chip.hwmon_dir.clone()
        };
    }
    let redundant = raw_dev.is_empty()
        || raw_dev.eq_ignore_ascii_case(raw_name)
        || raw_dev.eq_ignore_ascii_case("virtual")
        || (!chip.hwmon_dir.is_empty() && raw_dev.eq_ignore_ascii_case(&chip.hwmon_dir));
    if redundant {
        raw_name.to_owned()
    } else {
        format!("{raw_name} · {raw_dev}")
    }
}

fn format_hwmon_reading(sensor: &HwmonSensor, temp_unit: TempUnit) -> String {
    if sensor.fault {
        return fl!("settings-sensors-fault");
    }
    if !sensor.value.is_finite() {
        return String::from("--");
    }
    match sensor.id.kind {
        SensorKind::Temperature => fmt_temp(Some(sensor.value), temp_unit, 1).to_string(),
        SensorKind::Fan => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let rpm = sensor.value.max(0.0).round() as u32;
            fl!("settings-sensors-val-rpm", value = rpm)
        }
        SensorKind::Voltage => fl!(
            "settings-sensors-val-volts",
            value = format!("{:.2}", sensor.value)
        ),
        SensorKind::Current => fl!(
            "settings-sensors-val-amps",
            value = format!("{:.2}", sensor.value)
        ),
        SensorKind::Power => fl!(
            "settings-sensors-val-watts",
            value = format!("{:.1}", sensor.value)
        ),
        SensorKind::Pwm => fl!(
            "settings-sensors-val-percent",
            value = format!("{:.0}", sensor.value.clamp(0.0, 100.0))
        ),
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

// ============================================================================
// UI Rendering (416 px Inner Width, Frosted-Glass Safe)
// ============================================================================

fn render_search_bar<'a>(
    ctx: &SettingsContext<'a>,
    model: &SensorsSettingsModel,
) -> Element<'a, SettingsMessage> {
    let input = widget::text_input(
        fl!("settings-sensors-search-placeholder"),
        &ctx.state.sensor_search,
    )
    .on_input(SettingsMessage::SetSensorSearch)
    .size(11.5)
    .padding(Padding::from([5, 8]))
    .width(Length::Fill);

    let mut row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(input);

    if !ctx.state.sensor_search.is_empty() {
        row = row.push(pill_button(
            fl!("settings-sensors-clear"),
            false,
            fl!("settings-sensors-clear-search-desc"),
            SettingsMessage::SetSensorSearch(String::new()),
        ));
    }

    let mut content = widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(row);

    if !model.query.is_empty() {
        content = content.push(muted_caption(
            fl!(
                "settings-sensors-search-summary",
                matching = model.matching_hwmon_sensors,
                total = model.total_hwmon_sensors,
                nics = model.nics.len()
            ),
            model.secondary_text,
        ));
    }

    bento_card(content).into()
}

#[allow(clippy::too_many_lines)]
fn render_hardware_probes_card<'a>(
    ctx: &SettingsContext<'a>,
    model: &SensorsSettingsModel,
) -> Option<Element<'a, SettingsMessage>> {
    let caps = ctx.snapshot.map(DeviceCapabilities::from_snapshot);
    let has_nvidia = caps.is_none_or(|c| c.has_nvidia_gpu);
    let has_drm = caps.is_none_or(|c| c.has_hardware_drm_gpu);

    // Hide the GPU Probes card completely on VMs/headless hosts with zero hardware GPUs.
    if !has_nvidia && !has_drm {
        return None;
    }

    let header = bento_card_header(
        PulseIcon::Gpu,
        model.accent,
        fl!("settings-sensors-probes-title"),
        None,
    );

    let mut col = widget::column::with_capacity(5)
        .spacing(8)
        .width(Length::Fill)
        .push(header);

    if has_nvidia {
        let rtd3_row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(8)
            .width(Length::Fill)
            .push(
                widget::column::with_capacity(2)
                    .spacing(2)
                    .width(Length::Fill)
                    .push(
                        widget::text::caption(fl!("settings-sensors-rtd3-title"))
                            .size(12.0)
                            .font(font::semibold())
                            .class(theme::Text::Color(rgba8_to_color(model.primary_text))),
                    )
                    .push(muted_caption(
                        fl!("settings-sensors-rtd3-desc"),
                        model.secondary_text,
                    )),
            )
            .push(
                widget::toggler(ctx.config.rtd3_sleep_guard)
                    .size(20.0)
                    .on_toggle(SettingsMessage::ToggleRtd3SleepGuard),
            );
        col = col.push(rtd3_row);
    }

    if has_drm {
        if has_nvidia {
            col = col.push(widget::divider::horizontal::light());
        }

        let fdinfo_desc = if ctx.in_flatpak {
            fl!("settings-sensors-fdinfo-desc-flatpak")
        } else {
            fl!("settings-sensors-fdinfo-desc-native")
        };

        let mut fdinfo_row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(8)
            .width(Length::Fill)
            .push(
                widget::column::with_capacity(2)
                    .spacing(2)
                    .width(Length::Fill)
                    .push(
                        widget::text::caption(fl!("settings-sensors-fdinfo-title"))
                            .size(12.0)
                            .font(font::semibold())
                            .class(theme::Text::Color(rgba8_to_color(model.primary_text))),
                    )
                    .push(muted_caption(fdinfo_desc, model.secondary_text)),
            );

        // Do not render an interactive toggle under Flatpak where host `/proc/<pid>/fdinfo`
        // is isolated by the PID namespace.
        if !ctx.in_flatpak {
            fdinfo_row = fdinfo_row.push(
                widget::toggler(ctx.config.enable_gpu_fdinfo)
                    .size(20.0)
                    .on_toggle(SettingsMessage::ToggleGpuFdinfo),
            );
        }

        col = col.push(fdinfo_row);

        if ctx.in_flatpak {
            let warn_rgba = model.warn;
            col = col.push(
                widget::container(
                    widget::text::caption(fl!("settings-sensors-flatpak-fdinfo-warning"))
                        .size(10.5)
                        .class(theme::Text::Color(rgba8_to_color(warn_rgba))),
                )
                .padding(Padding::from([5, 7]))
                .width(Length::Fill)
                .class(theme::Container::custom(move |theme| {
                    let cosmic = theme.cosmic();
                    let warn_c = rgba8_to_color(warn_rgba);
                    cosmic::iced::widget::container::Style {
                        background: Some(Background::Color(warn_c.scale_alpha(0.12))),
                        border: Border {
                            color: warn_c.scale_alpha(if cosmic.is_high_contrast {
                                0.90
                            } else {
                                0.45
                            }),
                            width: 1.0,
                            radius: cosmic.corner_radii.radius_xs.into(),
                        },
                        snap: true,
                        ..Default::default()
                    }
                })),
            );
        }
    }

    Some(bento_card(col).into())
}

fn render_nic_visibility_card<'a>(
    ctx: &SettingsContext<'a>,
    model: &SensorsSettingsModel,
) -> Element<'a, SettingsMessage> {
    let header = bento_card_header(
        PulseIcon::Network,
        model.accent,
        fl!("settings-sensors-nics-title"),
        Some(status_badge(
            fl!("settings-sensors-nics-detected", count = model.total_nics),
            model.secondary_text,
        )),
    );

    let virt_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("settings-sensors-show-virtual-nics"))
                .size(11.5)
                .width(Length::Fill)
                .class(theme::Text::Color(rgba8_to_color(model.primary_text))),
        )
        .push(
            widget::toggler(ctx.config.show_virtual_nics)
                .size(18.0)
                .on_toggle(SettingsMessage::ToggleShowVirtualNics),
        );

    let vpn_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("settings-sensors-show-vpn-nics"))
                .size(11.5)
                .width(Length::Fill)
                .class(theme::Text::Color(rgba8_to_color(model.primary_text))),
        )
        .push(
            widget::toggler(ctx.config.show_vpn_nics)
                .size(18.0)
                .on_toggle(SettingsMessage::ToggleShowVpnNics),
        );

    let mut col = widget::column::with_capacity(4 + model.nics.len())
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(virt_row)
        .push(vpn_row);

    if !model.nics.is_empty() {
        col = col.push(widget::divider::horizontal::light());
        for nic in &model.nics {
            col = col.push(render_nic_row(nic, model));
        }
    } else if ctx.snapshot.is_none() {
        col = col.push(muted_caption(
            fl!("settings-sensors-nics-waiting"),
            model.secondary_text,
        ));
    } else if !model.query.is_empty() {
        col = col.push(muted_caption(
            fl!("settings-sensors-nics-no-match"),
            model.secondary_text,
        ));
    } else {
        col = col.push(muted_caption(
            fl!("settings-sensors-nics-empty"),
            model.secondary_text,
        ));
    }

    bento_card(col).into()
}

fn render_nic_row<'a>(
    nic: &NicSettingsItem,
    model: &SensorsSettingsModel,
) -> Element<'a, SettingsMessage> {
    let link_color = if nic.link_up {
        model.ok
    } else {
        model.secondary_text
    };
    let toggle_label = if nic.hidden {
        fl!("settings-sensors-hidden")
    } else {
        fl!("settings-sensors-visible")
    };
    let toggle_desc = if nic.hidden {
        fl!("settings-sensors-nic-show-desc", nic = nic.name.as_str())
    } else {
        fl!("settings-sensors-nic-hide-desc", nic = nic.name.as_str())
    };

    widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(nic.display_name.clone())
                .size(11.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(if nic.hidden {
                    model.secondary_text
                } else {
                    model.primary_text
                }))),
        )
        .push(status_badge(nic.category_tag.clone(), model.secondary_text))
        .push(status_badge(nic.link_label.clone(), link_color))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(pill_button(
            toggle_label,
            nic.hidden,
            toggle_desc,
            SettingsMessage::ToggleNicHidden(nic.name.clone()),
        ))
        .into()
}

fn render_hwmon_section<'a>(
    ctx: &SettingsContext<'a>,
    model: &SensorsSettingsModel,
) -> Element<'a, SettingsMessage> {
    let mut col = widget::column::with_capacity(2 + model.chips.len())
        .spacing(8)
        .width(Length::Fill);

    if ctx.snapshot.is_none() && model.offline_configured_keys.is_empty() {
        let empty = widget::column::with_capacity(2)
            .spacing(6)
            .width(Length::Fill)
            .push(bento_card_header(
                PulseIcon::Fan,
                model.accent,
                fl!("settings-sensors-hwmon-title"),
                None,
            ))
            .push(muted_caption(
                fl!("settings-sensors-hwmon-sampling"),
                model.secondary_text,
            ));
        return bento_card(empty).into();
    }

    if model.chips.is_empty() && model.offline_configured_keys.is_empty() {
        let msg = if model.total_hwmon_sensors == 0 {
            fl!("settings-sensors-hwmon-empty")
        } else {
            fl!("settings-sensors-hwmon-no-match")
        };
        let empty = widget::column::with_capacity(2)
            .spacing(6)
            .width(Length::Fill)
            .push(bento_card_header(
                PulseIcon::Fan,
                model.accent,
                fl!("settings-sensors-hwmon-title"),
                None,
            ))
            .push(muted_caption(msg, model.secondary_text));
        return bento_card(empty).into();
    }

    for chip in &model.chips {
        col = col.push(render_chip_card(ctx, chip, model));
    }

    if !model.offline_configured_keys.is_empty() {
        col = col.push(render_offline_configured_card(ctx, model));
    }

    col.into()
}

fn icon_for_chip_name(chip_name: &str) -> PulseIcon {
    let lower = chip_name.trim().to_ascii_lowercase();
    if lower.contains("fan")
        || lower.starts_with("corsair")
        || lower.starts_with("nzxt")
        || lower.starts_with("aquacomputer")
        || matches!(
            lower.as_str(),
            "octo" | "quadro" | "d5next" | "gigabyte_waterforce"
        )
    {
        return PulseIcon::Fan;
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
        return PulseIcon::Cpu;
    }
    if matches!(
        lower.as_str(),
        "amdgpu" | "radeon" | "nouveau" | "i915" | "xe" | "nvidia" | "panfrost" | "v3d" | "vc4"
    ) {
        return PulseIcon::Gpu;
    }
    if matches!(lower.as_str(), "spd5118" | "jc42" | "ee1004") {
        return PulseIcon::Memory;
    }
    if matches!(lower.as_str(), "nvme" | "drivetemp") {
        return PulseIcon::Storage;
    }
    if lower.starts_with("iwlwifi")
        || lower.starts_with("mt79")
        || lower.starts_with("ath")
        || lower.starts_with("rtw")
        || lower.starts_with("r8169")
        || lower.starts_with("igc")
        || lower.starts_with("e1000")
    {
        return PulseIcon::Network;
    }
    if lower.starts_with("ucsi")
        || lower.starts_with("bat")
        || lower.starts_with("sbs-")
        || lower.starts_with("hidpp_battery")
        || matches!(lower.as_str(), "ac" | "ac0" | "acad" | "adp0" | "adp1")
    {
        return PulseIcon::Battery;
    }
    PulseIcon::Thermal
}

fn render_chip_card<'a>(
    ctx: &SettingsContext<'a>,
    chip: &ChipSettingsGroup,
    model: &SensorsSettingsModel,
) -> Element<'a, SettingsMessage> {
    let count_badge = status_badge(
        fl!("settings-sensors-channel-count", count = chip.sensors.len()),
        model.secondary_text,
    );
    let chip_icon = icon_for_chip_name(&chip.chip_name);
    let header = bento_card_header(
        chip_icon,
        model.accent,
        chip.title.clone(),
        Some(count_badge),
    );

    let mut col = widget::column::with_capacity(1 + chip.sensors.len() * 2)
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    for (idx, sensor) in chip.sensors.iter().enumerate() {
        if idx > 0 {
            col = col.push(widget::divider::horizontal::light());
        }
        col = col.push(render_sensor_row(ctx, chip, sensor, model));
    }

    let has_fault = chip.sensors.iter().any(|s| s.fault);
    if has_fault {
        bento_card_with_accent(col, Some(model.critical)).into()
    } else {
        bento_card(col).into()
    }
}

fn render_sensor_row<'a>(
    ctx: &SettingsContext<'a>,
    chip: &ChipSettingsGroup,
    sensor: &SensorSettingsItem,
    model: &SensorsSettingsModel,
) -> Element<'a, SettingsMessage> {
    let display_name = truncate_ellipsis(&sensor.resolved_label, MAX_SENSOR_LABEL_CHARS);
    let name_color = if sensor.hidden {
        model.secondary_text
    } else {
        model.primary_text
    };

    let mut top_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(display_name)
                .size(11.5)
                .font(font::semibold())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(name_color))),
        );

    if sensor.custom_alias.is_some() {
        top_row = top_row.push(status_badge(
            fl!("settings-sensors-badge-aliased"),
            model.accent,
        ));
    }
    if sensor.fault {
        top_row = top_row.push(status_badge(fl!("settings-sensors-fault"), model.critical));
    }

    top_row = top_row
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::caption(sensor.formatted_value.clone())
                .size(11.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(if sensor.fault {
                    model.critical
                } else {
                    model.primary_text
                }))),
        );

    let raw_meta = truncate_ellipsis(
        &format!(
            "{} · {} ({})",
            chip.chip_name, sensor.raw_label, sensor.channel_tag
        ),
        MAX_SENSOR_META_CHARS,
    );

    let mut col = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(top_row)
        .push(muted_caption(raw_meta, model.secondary_text));

    let is_editing = ctx
        .state
        .editing_sensor_alias
        .as_ref()
        .is_some_and(|(k, _)| k == &sensor.canonical_key);

    if is_editing && let Some((_, draft)) = ctx.state.editing_sensor_alias.as_ref() {
        let editor_row = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(4)
            .width(Length::Fill)
            .push(
                widget::text_input(fl!("settings-sensors-alias-placeholder"), draft)
                    .on_input(SettingsMessage::UpdateSensorAliasDraft)
                    .on_submit(|_| SettingsMessage::CommitSensorAlias)
                    .size(11.5)
                    .width(Length::Fill),
            )
            .push(pill_button(
                fl!("common-save"),
                true,
                fl!("settings-sensors-alias-save-desc"),
                SettingsMessage::CommitSensorAlias,
            ))
            .push(pill_button(
                fl!("settings-sensors-clear"),
                false,
                fl!("settings-sensors-alias-clear-desc"),
                SettingsMessage::ClearSensorAlias(sensor.canonical_key.clone()),
            ));
        col = col.push(editor_row);
    } else {
        col = col.push(render_sensor_actions(sensor));
    }

    col.into()
}

fn render_sensor_actions<'a>(sensor: &SensorSettingsItem) -> Element<'a, SettingsMessage> {
    let initial_draft = sensor.custom_alias.clone().unwrap_or_default();
    let mut actions: Vec<Element<'a, SettingsMessage>> = Vec::with_capacity(4);
    actions.push(pill_button(
        fl!("settings-sensors-action-alias"),
        sensor.custom_alias.is_some(),
        fl!(
            "settings-sensors-action-alias-desc",
            sensor = sensor.resolved_label.as_str()
        ),
        SettingsMessage::BeginEditSensorAlias(sensor.canonical_key.clone(), initial_draft),
    ));
    if sensor.custom_alias.is_some() {
        actions.push(pill_button(
            fl!("common-reset"),
            false,
            fl!(
                "settings-sensors-action-reset-alias-desc",
                sensor = sensor.raw_label.as_str()
            ),
            SettingsMessage::ClearSensorAlias(sensor.canonical_key.clone()),
        ));
    }
    actions.push(pill_button(
        if sensor.hidden {
            fl!("settings-sensors-action-show")
        } else {
            fl!("settings-sensors-action-hide")
        },
        sensor.hidden,
        if sensor.hidden {
            fl!(
                "settings-sensors-action-show-desc",
                sensor = sensor.resolved_label.as_str()
            )
        } else {
            fl!(
                "settings-sensors-action-hide-desc",
                sensor = sensor.resolved_label.as_str()
            )
        },
        SettingsMessage::ToggleSensorHidden(sensor.canonical_key.clone()),
    ));
    actions.push(pill_button(
        if sensor.pinned {
            fl!("settings-sensors-action-pinned")
        } else {
            fl!("settings-sensors-action-pin")
        },
        sensor.pinned,
        if sensor.pinned {
            fl!(
                "settings-sensors-action-unpin-desc",
                sensor = sensor.resolved_label.as_str()
            )
        } else {
            fl!(
                "settings-sensors-action-pin-desc",
                sensor = sensor.resolved_label.as_str()
            )
        },
        SettingsMessage::TogglePinSensor {
            sensor_key: sensor.canonical_key.clone(),
            label: sensor.resolved_label.clone(),
        },
    ));

    widget::flex_row(actions)
        .column_spacing(4)
        .row_spacing(4)
        .width(Length::Fill)
        .into()
}

fn render_offline_configured_card<'a>(
    ctx: &SettingsContext<'a>,
    model: &SensorsSettingsModel,
) -> Element<'a, SettingsMessage> {
    let header = bento_card_header(
        PulseIcon::Thermal,
        model.secondary_text,
        fl!("settings-sensors-offline-title"),
        Some(status_badge(
            format!("{}", model.offline_configured_keys.len()),
            model.secondary_text,
        )),
    );

    let mut col = widget::column::with_capacity(1 + model.offline_configured_keys.len())
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    for key in &model.offline_configured_keys {
        let alias = ctx.config.sensor_aliases.get(key).map(|s| s.trim());
        let hidden = ctx.config.is_sensor_hidden(key);
        let title = alias.filter(|a| !a.is_empty()).map_or_else(
            || truncate_ellipsis(key, MAX_SENSOR_META_CHARS),
            |a| truncate_ellipsis(a, MAX_SENSOR_LABEL_CHARS),
        );

        let mut row = widget::row::with_capacity(4)
            .align_y(Alignment::Center)
            .spacing(4)
            .width(Length::Fill)
            .push(
                widget::text::caption(title)
                    .size(11.0)
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(model.primary_text))),
            )
            .push(widget::space::horizontal().width(Length::Fill));

        if alias.is_some_and(|a| !a.is_empty()) {
            row = row.push(pill_button(
                fl!("settings-sensors-action-reset-alias"),
                false,
                fl!(
                    "settings-sensors-action-reset-alias-desc",
                    sensor = key.as_str()
                ),
                SettingsMessage::ClearSensorAlias(key.clone()),
            ));
        }
        if hidden {
            row = row.push(pill_button(
                fl!("settings-sensors-action-unhide"),
                true,
                fl!(
                    "settings-sensors-action-unhide-key-desc",
                    sensor = key.as_str()
                ),
                SettingsMessage::ToggleSensorHidden(key.clone()),
            ));
        }
        col = col.push(row);
    }

    bento_card(col).into()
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
    use pulse_telemetry::SensorId;

    use super::*;
    use crate::model::PanelFrame;
    use crate::views::settings::SettingsState;

    fn sample_snapshot() -> SystemSnapshot {
        let mut snap = SystemSnapshot::default();
        snap.hwmon.chips.push(HwmonChip {
            hwmon_dir: String::from("hwmon3"),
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
                value: 2400.0,
                min: None,
                max: Some(5400.0),
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });
        snap.hwmon.chips.push(HwmonChip {
            hwmon_dir: String::from("hwmon5"),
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
                value: 41.5,
                min: None,
                max: Some(85.0),
                crit: Some(95.0),
                fault: false,
            }],
            ..Default::default()
        });
        snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("enp130s0"),
            kind: InterfaceKind::Ethernet,
            link_state: LinkState::Up,
            ..Default::default()
        });
        snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("docker0"),
            kind: InterfaceKind::Bridge,
            is_virtual: true,
            link_state: LinkState::Down,
            ..Default::default()
        });
        snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("tailscale0"),
            kind: InterfaceKind::Vpn,
            is_virtual: true,
            is_vpn: true,
            link_state: LinkState::Up,
            ..Default::default()
        });
        snap
    }

    #[test]
    fn sensor_search_filters_chips_aliases_and_nics_cleanly() {
        let mut cfg = PulseConfig::default();
        let fan_key = "acpi_fan/INTC1063:00/fan1";
        cfg.sensor_aliases
            .insert(fan_key.to_owned(), String::from("CPU Fan"));
        cfg.hidden_sensors
            .insert(String::from("spd5118/10-0050/temp1"));
        cfg.hidden_nics.insert(String::from("docker0"));

        let snap = sample_snapshot();
        let panel_frame = PanelFrame::default();
        let mut state = SettingsState::default();

        // Empty query shows all 2 chips and all 3 NICs with resolved alias/hidden/pin flags.
        let ctx_all = SettingsContext {
            config: &cfg,
            snapshot: Some(&snap),
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &[],
            panel_theme_ctx: ThemeContext::cosmic_dark(),
            popup_theme_ctx: ThemeContext::cosmic_dark(),
            state: &state,
            in_flatpak: false,
        };
        let m_all = build_sensors_settings_model(&ctx_all);
        assert_eq!(m_all.total_hwmon_sensors, 2);
        assert_eq!(m_all.matching_hwmon_sensors, 2);
        assert_eq!(m_all.chips.len(), 2);
        assert_eq!(m_all.chips[0].sensors[0].resolved_label, "CPU Fan");
        assert!(m_all.chips[1].sensors[0].hidden);
        assert_eq!(m_all.nics.len(), 3);
        assert!(
            m_all
                .nics
                .iter()
                .find(|n| n.name == "docker0")
                .expect("docker0")
                .hidden
        );

        // Search by custom alias matches CPU Fan only, excluding DIMM and NICs.
        state.sensor_search = String::from("  cpu fan ");
        let ctx_alias = SettingsContext {
            config: &cfg,
            snapshot: Some(&snap),
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &[],
            panel_theme_ctx: ThemeContext::cosmic_dark(),
            popup_theme_ctx: ThemeContext::cosmic_dark(),
            state: &state,
            in_flatpak: false,
        };
        let m_alias = build_sensors_settings_model(&ctx_alias);
        assert_eq!(m_alias.matching_hwmon_sensors, 1);
        assert_eq!(m_alias.chips.len(), 1);
        assert_eq!(m_alias.chips[0].sensors[0].canonical_key, fan_key);
        assert_eq!(m_alias.nics.len(), 0);

        // Search by NIC category matches tailscale0.
        state.sensor_search = String::from("vpn");
        let ctx_vpn = SettingsContext {
            config: &cfg,
            snapshot: Some(&snap),
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &[],
            panel_theme_ctx: ThemeContext::cosmic_dark(),
            popup_theme_ctx: ThemeContext::cosmic_dark(),
            state: &state,
            in_flatpak: false,
        };
        let m_vpn = build_sensors_settings_model(&ctx_vpn);
        assert_eq!(m_vpn.chips.len(), 0);
        assert_eq!(m_vpn.nics.len(), 1);
        assert_eq!(m_vpn.nics[0].name, "tailscale0");
    }

    #[test]
    fn sensors_view_constructs_in_native_and_flatpak_modes() {
        let cfg = PulseConfig::default();
        let snap = sample_snapshot();
        let panel_frame = PanelFrame::default();
        let state = SettingsState {
            editing_sensor_alias: Some((
                String::from("acpi_fan/INTC1063:00/fan1"),
                String::from("CPU Fan"),
            )),
            ..SettingsState::default()
        };

        let ctx_native = SettingsContext {
            config: &cfg,
            snapshot: Some(&snap),
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &[],
            panel_theme_ctx: ThemeContext::cosmic_dark(),
            popup_theme_ctx: ThemeContext::cosmic_dark(),
            state: &state,
            in_flatpak: false,
        };
        let _native_el = view(&ctx_native);

        let ctx_flatpak = SettingsContext {
            in_flatpak: true,
            ..ctx_native
        };
        let _flatpak_el = view(&ctx_flatpak);
    }
}

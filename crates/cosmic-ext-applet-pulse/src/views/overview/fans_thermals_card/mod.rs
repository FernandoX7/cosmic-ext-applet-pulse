// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Fan RPM semicircle gauges and grouped thermal summary pills.
//!
//! Renders every detected visible fan (up to [`crate::widgets::charts::MAX_OVERVIEW_FAN_GAUGES`] dedicated
//! `canvas::Cache` slots without aliasing, plus a compact overflow summary when more
//! than 6 visible fans exist) alongside Warn/Crit threshold-colored thermal pills for
//! DDR5 DIMMs (`spd5118`), `NVMe` drives (`nvme`), Wi-Fi (`iwlwifi*`, `mt79*`, `ath*`,
//! `rtw*`), and fallback board/chipset `hwmon` temperatures.

mod fans;
#[cfg(test)]
mod tests;
mod thermals;

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, theme, widget};
use pulse_config::{AlertSeverity, ModuleId, ResolvedModuleColors, Rgba8, TabId};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{SemicircleGaugeConfig, format_gauge_rpm, semicircle_gauge};
use crate::widgets::primitives::{
    semibold_text, severity_border, severity_color, single_line_text, tabular_value,
    tinted_metric_pill,
};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, muted_caption, rgba8_to_color, status_badge,
    tinted_icon,
};

#[cfg(test)]
use crate::widgets::charts::MAX_OVERVIEW_FAN_GAUGES;
#[cfg(test)]
use fans::*;
use fans::{FanGaugeModel, FanOverflowSummary, build_fan_gauges, fan_gauge_height_px};
#[cfg(test)]
use thermals::*;
use thermals::{ThermalPillModel, build_a11y_description, build_thermal_pills, truncate_label};

pub(crate) use fans::{has_duplicate_generic_fan_labels, is_generic_channel_label};

/// Maximum label characters rendered inside a half-width (`~89 px`) thermal pill.
const HALF_PILL_MAX_LABEL_CHARS: usize = 8;

/// Maximum label characters rendered inside a full-width (`184 px`) thermal pill.
const FULL_PILL_MAX_LABEL_CHARS: usize = 18;

/// Complete pure view model backing [`view`] so layout and classification stay unit-testable.
#[derive(Debug, Clone, PartialEq)]
struct FansThermalsCardModel {
    fans: Vec<FanGaugeModel>,
    fan_overflow: Option<FanOverflowSummary>,
    raw_fan_count: usize,
    thermal_pills: Vec<ThermalPillModel>,
    raw_temp_count: usize,
    worst_severity: AlertSeverity,
    peak_temp_formatted: Option<String>,
    accent_border: Option<Rgba8>,
    header_icon_color: Rgba8,
    fan_colors: ResolvedModuleColors,
    thermal_colors: ResolvedModuleColors,
    a11y_name: String,
    a11y_description: String,
}

/// Renders the Overview Fans & Thermals Bento card (clicking navigates to [`TabId::Sensors`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let model = build_card_model(ctx);

    let header_badge = build_header_badge(&model);

    let header_icon = if model.fans.is_empty() {
        PulseIcon::Thermal
    } else {
        PulseIcon::Fan
    };
    let mut content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            header_icon,
            model.header_icon_color,
            fl!("overview-fans-title"),
            header_badge,
        ));

    if model.fans.is_empty() && model.thermal_pills.is_empty() {
        // Balanced empty state for VMs/containers with zero fan and zero thermal sensors,
        // preserving Row 2 height parity with the Memory donut card.
        content = content.push(render_no_sensors_state(&model));
    } else if model.fans.is_empty() {
        // Fanless laptops & desktops without fan tachometers: promote thermals into richer
        // 2x2 tiles that fill Row 2 purposefully, with a quiet footer caption below.
        content = content.push(render_promoted_thermals_grid(&model));
        content = content.push(render_fans_section(&model, ctx));
    } else {
        content = content.push(render_fans_section(&model, ctx));
        content = content.push(render_thermals_section(&model));
    }

    bento_card_button_with_accent(
        content,
        model.a11y_name,
        model.a11y_description,
        model.accent_border,
        Message::SelectTab(TabId::Sensors),
    )
    .into()
}

fn build_header_badge<'a>(model: &FansThermalsCardModel) -> Option<Element<'a, Message>> {
    match model.worst_severity {
        AlertSeverity::Critical => Some(status_badge(
            fl!("overview-fans-badge-crit"),
            model.thermal_colors.critical,
        )),
        AlertSeverity::Warn => Some(status_badge(
            fl!("overview-fans-badge-warn"),
            model.thermal_colors.warn,
        )),
        AlertSeverity::Normal => model
            .peak_temp_formatted
            .as_ref()
            .map(|peak| status_badge(peak.clone(), model.thermal_colors.icon)),
    }
}

fn render_fans_section<'a>(
    model: &FansThermalsCardModel,
    ctx: &OverviewContext<'a>,
) -> Element<'a, Message> {
    if model.fans.is_empty() {
        let note = if model.raw_fan_count == 0 {
            fl!("overview-fans-passive-no-fans")
        } else {
            fl!("overview-fans-all-hidden")
        };
        return widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(5)
            .width(Length::Fill)
            .push(tinted_icon(
                PulseIcon::Fan,
                model.fan_colors.secondary_text,
                12.0,
            ))
            .push(muted_caption(note, model.fan_colors.secondary_text))
            .into();
    }

    let gauge_count = model.fans.len();
    let gauge_height = fan_gauge_height_px(gauge_count);
    let stroke_width = fans::fan_gauge_stroke_width(gauge_count);
    let single_fan = gauge_count == 1;

    let row_cap = gauge_count.div_ceil(2) + usize::from(model.fan_overflow.is_some());
    let mut grid = widget::column::with_capacity(row_cap)
        .spacing(4)
        .width(Length::Fill);

    for pair in model.fans.chunks(2) {
        match pair {
            [left, right] => {
                let row = widget::row::with_capacity(2)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(render_fan_gauge_cell(
                        left,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                        false,
                    ))
                    .push(render_fan_gauge_cell(
                        right,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                        false,
                    ));
                grid = grid.push(row);
            }
            [only] => {
                grid = grid.push(render_fan_gauge_cell(
                    only,
                    &model.fan_colors,
                    ctx,
                    Length::Fill,
                    gauge_height,
                    stroke_width,
                    single_fan,
                ));
            }
            _ => {}
        }
    }

    if let Some(overflow) = model.fan_overflow {
        let summary = fl!(
            "overview-fans-overflow",
            count = overflow.extra_count,
            max_rpm = overflow.max_rpm
        );
        grid = grid.push(
            widget::container(muted_caption(summary, model.fan_colors.secondary_text))
                .width(Length::Fill)
                .align_x(cosmic::iced::alignment::Horizontal::Center),
        );
    }

    grid.into()
}

fn render_fan_gauge_cell<'a>(
    fan: &FanGaugeModel,
    fan_colors: &ResolvedModuleColors,
    ctx: &OverviewContext<'a>,
    width: Length,
    gauge_height: f32,
    stroke_width: f32,
    show_pwm_suffix: bool,
) -> Element<'a, Message> {
    let sub_label = if show_pwm_suffix {
        fan.pwm_percent.filter(|p| p.is_finite()).map_or_else(
            || fan.display_label.clone(),
            |pwm| format!("{} · {:.0}%", fan.display_label, pwm.clamp(0.0, 100.0)),
        )
    } else {
        fan.display_label.clone()
    };

    widget::column::with_capacity(2)
        .align_x(Alignment::Center)
        .spacing(3)
        .width(width)
        .push(semicircle_gauge(
            SemicircleGaugeConfig {
                ratio: fan.ratio,
                stroke: fan.stroke,
                track: fan_colors.secondary_text,
                value_text: format_gauge_rpm(fan.rpm),
                value_color: fan.value_color,
                unit_text: Some(fl!("overview-fans-unit-rpm")),
                unit_color: fan_colors.secondary_text,
                stroke_width,
            },
            &ctx.caches.fan_gauges[fan.cache_slot],
            Length::Fill,
            gauge_height,
        ))
        .push(single_line_text(sub_label, 10.5, fan.label_color))
        .into()
}

fn render_thermals_section<'a>(model: &FansThermalsCardModel) -> Element<'a, Message> {
    if model.thermal_pills.is_empty() {
        let note = if model.raw_temp_count == 0 {
            fl!("overview-fans-no-board-thermals")
        } else {
            fl!("overview-fans-thermals-hidden")
        };
        return widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(5)
            .width(Length::Fill)
            .push(tinted_icon(
                PulseIcon::Thermal,
                model.thermal_colors.secondary_text,
                12.0,
            ))
            .push(muted_caption(note, model.thermal_colors.secondary_text))
            .into();
    }

    let row_cap = model.thermal_pills.len().div_ceil(2);
    let mut rows = widget::column::with_capacity(row_cap)
        .spacing(4)
        .width(Length::Fill);

    for pair in model.thermal_pills.chunks(2) {
        match pair {
            [left, right] => {
                let row = widget::row::with_capacity(2)
                    .spacing(5)
                    .width(Length::Fill)
                    .push(render_thermal_pill(
                        left,
                        Length::FillPortion(1),
                        HALF_PILL_MAX_LABEL_CHARS,
                    ))
                    .push(render_thermal_pill(
                        right,
                        Length::FillPortion(1),
                        HALF_PILL_MAX_LABEL_CHARS,
                    ));
                rows = rows.push(row);
            }
            [only] => {
                rows = rows.push(render_thermal_pill(
                    only,
                    Length::Fill,
                    FULL_PILL_MAX_LABEL_CHARS,
                ));
            }
            _ => {}
        }
    }

    rows.into()
}

fn render_no_sensors_state<'a>(model: &FansThermalsCardModel) -> Element<'a, Message> {
    let title = if model.raw_fan_count == 0 && model.raw_temp_count == 0 {
        fl!("overview-fans-vm-empty-title")
    } else {
        fl!("overview-fans-all-hidden")
    };
    let subtitle = if model.raw_fan_count == 0 && model.raw_temp_count == 0 {
        fl!("overview-fans-vm-empty-sub")
    } else {
        fl!("overview-fans-thermals-hidden")
    };

    let body = widget::column::with_capacity(3)
        .align_x(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(tinted_icon(
            PulseIcon::Thermal,
            model.thermal_colors.secondary_text,
            20.0,
        ))
        .push(semibold_text(
            title,
            11.5,
            model.thermal_colors.secondary_text,
        ))
        .push(muted_caption(subtitle, model.thermal_colors.secondary_text));

    widget::container(body)
        .width(Length::Fill)
        .height(Length::Fixed(118.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

fn render_promoted_thermals_grid<'a>(model: &FansThermalsCardModel) -> Element<'a, Message> {
    let row_cap = model.thermal_pills.len().div_ceil(2);
    let mut rows = widget::column::with_capacity(row_cap)
        .spacing(6)
        .width(Length::Fill);

    for pair in model.thermal_pills.chunks(2) {
        match pair {
            [left, right] => {
                rows = rows.push(
                    widget::row::with_capacity(2)
                        .spacing(6)
                        .width(Length::Fill)
                        .push(render_promoted_thermal_tile(
                            left,
                            Length::FillPortion(1),
                            11,
                        ))
                        .push(render_promoted_thermal_tile(
                            right,
                            Length::FillPortion(1),
                            11,
                        )),
                );
            }
            [only] => {
                rows = rows.push(render_promoted_thermal_tile(only, Length::Fill, 20));
            }
            _ => {}
        }
    }

    widget::container(rows)
        .width(Length::Fill)
        .height(Length::Fixed(96.0))
        .align_y(Vertical::Center)
        .into()
}

fn render_promoted_thermal_tile<'a>(
    pill: &ThermalPillModel,
    width: Length,
    max_label_chars: usize,
) -> Element<'a, Message> {
    let accent = pill.accent_color;
    let severity = pill.severity;
    let tile_content = widget::column::with_capacity(2)
        .spacing(2)
        .width(Length::Fill)
        .push(single_line_text(
            truncate_label(&pill.label, max_label_chars),
            10.0,
            pill.label_color,
        ))
        .push(tabular_value(
            pill.formatted_temp.clone(),
            13.5,
            pill.value_color,
        ));

    widget::container(tile_content)
        .width(width)
        .padding(Padding::from([6, 8]))
        .class(theme::Container::custom(move |cosmic_theme| {
            let accent_c = rgba8_to_color(accent);
            let fill_alpha = match severity {
                AlertSeverity::Critical => 0.22,
                AlertSeverity::Warn => 0.16,
                AlertSeverity::Normal => 0.09,
            };
            let border_alpha = match severity {
                AlertSeverity::Critical => 0.65,
                AlertSeverity::Warn => 0.45,
                AlertSeverity::Normal => 0.18,
            };
            let radius = cosmic_theme.cosmic().corner_radii.radius_xs;
            widget::container::Style {
                background: Some(Background::Color(Color {
                    a: fill_alpha,
                    ..accent_c
                })),
                border: Border {
                    color: Color {
                        a: border_alpha,
                        ..accent_c
                    },
                    width: 1.0,
                    radius: radius.into(),
                },
                ..widget::container::Style::default()
            }
        }))
        .into()
}

fn render_thermal_pill<'a>(
    pill: &ThermalPillModel,
    width: Length,
    max_label_chars: usize,
) -> Element<'a, Message> {
    tinted_metric_pill(
        truncate_label(&pill.label, max_label_chars),
        pill.formatted_temp.clone(),
        width,
        pill.severity,
        pill.accent_color,
        pill.label_color,
        pill.value_color,
    )
}

fn build_card_model(ctx: &OverviewContext<'_>) -> FansThermalsCardModel {
    let hwmon = &ctx.snapshot.hwmon;
    let fan_colors = ctx.module_colors(ModuleId::Fan, None);
    let thermal_colors = ctx.module_colors(ModuleId::Thermal, None);

    let (fans, fan_overflow) = build_fan_gauges(hwmon, ctx, &fan_colors);
    let thermal_pills = build_thermal_pills(hwmon, ctx);

    let raw_fan_count = hwmon.fans.len();
    let raw_temp_count = hwmon
        .all_temperatures()
        .filter(|(_, s)| !s.fault && s.value.is_finite())
        .count();

    let fan_worst = fans
        .iter()
        .map(|f| f.severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);
    let thermal_worst = thermal_pills
        .iter()
        .map(|p| p.severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);
    let worst_severity = fan_worst.max(thermal_worst);

    let peak_temp_formatted = thermal_pills
        .iter()
        .max_by(|a, b| a.temp_celsius.total_cmp(&b.temp_celsius))
        .map(|p| p.formatted_temp.clone());

    let accent_border = severity_border(worst_severity, thermal_colors);
    let header_icon_color = severity_color(worst_severity, thermal_colors, fan_colors.icon);

    let a11y_name = fl!("overview-fans-a11y-name");
    let a11y_description = build_a11y_description(
        &fans,
        fan_overflow,
        raw_fan_count,
        &thermal_pills,
        worst_severity,
    );

    FansThermalsCardModel {
        fans,
        fan_overflow,
        raw_fan_count,
        thermal_pills,
        raw_temp_count,
        worst_severity,
        peak_temp_formatted,
        accent_border,
        header_icon_color,
        fan_colors,
        thermal_colors,
        a11y_name,
        a11y_description,
    }
}

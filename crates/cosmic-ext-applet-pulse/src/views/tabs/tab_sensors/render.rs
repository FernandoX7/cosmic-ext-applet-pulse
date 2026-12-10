// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! COSMIC Frosted-Glass view renderers for `TabId::Sensors`.

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Color, Length, Padding};
use cosmic::{Element, widget};
use pulse_config::{AlertSeverity, ResolvedModuleColors, Rgba8};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::tabs::{
    TabContext, empty_state_card, filter_pill_button, mono_text, section_card,
    section_card_with_accent, section_header, tab_scroll,
};
use crate::widgets::charts::{SemicircleGaugeConfig, format_gauge_rpm, semicircle_gauge};
use crate::widgets::primitives::{
    inset_surface_class, semibold_text, severity_color, single_line_text, solid_rounded_box_class,
};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

use super::range::ratio_to_fill_units;
use super::{
    ChipGroupModel, FanSummaryModel, RANGE_BAR_SCALE_UNITS, SensorRowModel, SensorsTabModel,
};

/// Logical pixel height of the horizontal sensor range bar track.
const RANGE_BAR_TRACK_HEIGHT_PX: f32 = 6.0;

/// Logical pixel height of the range bar wrapper (accommodating crisp vertical threshold ticks).
const RANGE_BAR_TOTAL_HEIGHT_PX: f32 = 8.0;

/// Minimum separation between `max` and `crit` tick ratios before suppressing the overlapping `max` tick.
const TICK_OVERLAP_EPSILON: f32 = 0.02;

pub(super) fn render_sensors_tab<'a>(
    ctx: &TabContext<'a>,
    model: &SensorsTabModel,
) -> Element<'a, Message> {
    if model.is_empty() {
        let (title, subtitle) = if model.total_raw_sensors == 0 {
            (
                fl!("tab-sensors-empty-no-sensors-title"),
                fl!("tab-sensors-empty-no-sensors-subtitle"),
            )
        } else {
            (
                fl!("tab-sensors-empty-all-hidden-title"),
                fl!(
                    "tab-sensors-empty-all-hidden-subtitle",
                    count = model.total_raw_sensors
                ),
            )
        };
        return tab_scroll(empty_state_card(
            PulseIcon::Fan,
            model.fan_colors.icon,
            title,
            subtitle,
            model.fan_colors.secondary_text,
        ));
    }

    let capacity = model.chips.len()
        + usize::from(!model.fans.is_empty())
        + usize::from(model.hidden_sensor_count > 0);
    let mut body = widget::column::with_capacity(capacity)
        .spacing(8)
        .width(Length::Fill);

    if !model.fans.is_empty() {
        body = body.push(render_fans_summary_card(model, ctx));
    }

    for chip in &model.chips {
        body = body.push(render_chip_card(chip, model));
    }

    if model.hidden_sensor_count > 0 {
        body = body.push(
            widget::container(muted_caption(
                fl!(
                    "tab-sensors-hidden-count",
                    count = model.hidden_sensor_count
                ),
                model.fan_colors.secondary_text,
            ))
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .padding(Padding::from([2, 0])),
        );
    }

    tab_scroll(body)
}

fn render_fans_summary_card<'a>(
    model: &SensorsTabModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    let fan_count = model.fans.len();
    let count_label = fl!("tab-sensors-fans-count", count = fan_count);
    let header_icon_color = severity_color(
        model.fans_worst_severity,
        model.fan_colors,
        model.fan_colors.icon,
    );
    let badge_color = header_icon_color;

    let gauge_fans: Vec<&FanSummaryModel> = model
        .fans
        .iter()
        .filter(|f| f.cache_slot.is_some())
        .collect();
    let overflow_fans: Vec<&FanSummaryModel> = model
        .fans
        .iter()
        .filter(|f| f.cache_slot.is_none())
        .collect();

    let gauge_count = gauge_fans.len();
    let gauge_height = if gauge_count <= 2 { 54.0 } else { 46.0 };
    let stroke_width = if gauge_count <= 2 { 5.5 } else { 5.0 };

    let mut content =
        widget::column::with_capacity(2 + gauge_count.div_ceil(2) + overflow_fans.len())
            .spacing(8)
            .width(Length::Fill)
            .push(section_header(
                PulseIcon::Fan,
                header_icon_color,
                fl!("tab-sensors-section-fans"),
                Some(status_badge(count_label, badge_color)),
            ));

    for pair in gauge_fans.chunks(2) {
        match pair {
            [left, right] => {
                let row = widget::row::with_capacity(2)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(render_fan_gauge_tile(
                        left,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                    ))
                    .push(render_fan_gauge_tile(
                        right,
                        &model.fan_colors,
                        ctx,
                        Length::FillPortion(1),
                        gauge_height,
                        stroke_width,
                    ));
                content = content.push(row);
            }
            [only] => {
                content = content.push(render_fan_gauge_tile(
                    only,
                    &model.fan_colors,
                    ctx,
                    Length::Fill,
                    gauge_height,
                    stroke_width,
                ));
            }
            _ => {}
        }
    }

    for fan in overflow_fans {
        content = content.push(render_overflow_fan_row(fan));
    }

    section_card_with_accent(content, model.fans_accent_border)
}

fn render_fan_gauge_tile<'a>(
    fan: &FanSummaryModel,
    fan_colors: &ResolvedModuleColors,
    ctx: &TabContext<'a>,
    width: Length,
    gauge_height: f32,
    stroke_width: f32,
) -> Element<'a, Message> {
    let mut tile_col = widget::column::with_capacity(4)
        .align_x(Alignment::Center)
        .spacing(4)
        .width(Length::Fill);

    if let Some(slot) = fan.cache_slot
        && let Some(cache) = ctx.ui_state.caches.sensor_fan_gauges.get(slot)
    {
        tile_col = tile_col.push(semicircle_gauge(
            SemicircleGaugeConfig {
                ratio: fan.ratio,
                stroke: fan.stroke,
                track: fan_colors.secondary_text,
                value_text: format_gauge_rpm(fan.rpm),
                value_color: fan.value_color,
                unit_text: Some(String::from("RPM")),
                unit_color: fan_colors.secondary_text,
                stroke_width,
            },
            cache,
            Length::Fill,
            gauge_height,
        ));
    }

    tile_col = tile_col.push(semibold_text(
        fan.display_label.clone(),
        11.0,
        fan.label_color,
    ));

    let meta_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(mono_text(
            fan.subtitle.clone(),
            10.0,
            fan_colors.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(render_pin_button(
            &fan.canonical_key,
            &fan.label,
            fan.pinned,
            &fan.pin_a11y_description,
        ));

    tile_col = tile_col.push(meta_row);

    widget::container(tile_col)
        .width(width)
        .padding(Padding::from([6, 8]))
        .class(inset_surface_class())
        .into()
}

fn render_overflow_fan_row<'a>(fan: &FanSummaryModel) -> Element<'a, Message> {
    let reading = fan.pwm_percent.filter(|p| p.is_finite()).map_or_else(
        || format!("{} RPM", fan.rpm),
        |pwm| format!("{} RPM · {:.0}%", fan.rpm, pwm.clamp(0.0, 100.0)),
    );

    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(
            fan.display_label.clone(),
            11.0,
            fan.label_color,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(reading, 11.0, fan.value_color))
        .push(render_pin_button(
            &fan.canonical_key,
            &fan.label,
            fan.pinned,
            &fan.pin_a11y_description,
        ))
        .into()
}

fn render_chip_card<'a>(chip: &ChipGroupModel, model: &SensorsTabModel) -> Element<'a, Message> {
    let sensor_count = chip.sensors.len();
    let count_text = fl!("tab-sensors-chip-sensor-count", count = sensor_count);

    let mut right_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4);

    if let Some(ref tag) = chip.category_tag {
        right_row = right_row.push(muted_caption(tag.clone(), model.fan_colors.secondary_text));
    }

    match chip.worst_severity {
        AlertSeverity::Critical => {
            right_row = right_row.push(status_badge(
                fl!("tab-sensors-badge-crit"),
                model.thermal_colors.critical,
            ));
        }
        AlertSeverity::Warn => {
            right_row = right_row.push(status_badge(
                fl!("tab-sensors-badge-warn"),
                model.thermal_colors.warn,
            ));
        }
        AlertSeverity::Normal => {}
    }

    right_row = right_row.push(status_badge(count_text, chip.badge_color));

    let mut col = widget::column::with_capacity(1 + chip.sensors.len() * 2)
        .spacing(6)
        .width(Length::Fill)
        .push(section_header(
            chip.icon,
            chip.icon_color,
            chip.display_title.clone(),
            Some(right_row.into()),
        ));

    for (idx, sensor) in chip.sensors.iter().enumerate() {
        if idx > 0 {
            col = col.push(widget::divider::horizontal::light());
        }
        col = col.push(render_sensor_row(sensor));
    }

    if chip.accent_border.is_some() {
        section_card_with_accent(col, chip.accent_border)
    } else {
        section_card(col)
    }
}

fn render_sensor_row<'a>(row: &SensorRowModel) -> Element<'a, Message> {
    let mut top_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(
            row.display_label.clone(),
            11.5,
            row.label_color,
        ));

    if row.fault {
        top_row = top_row.push(status_badge(
            fl!("tab-sensors-badge-fault"),
            row.crit_tick_color,
        ));
    } else {
        match row.severity {
            AlertSeverity::Critical => {
                top_row = top_row.push(status_badge(
                    fl!("tab-sensors-badge-crit"),
                    row.crit_tick_color,
                ));
            }
            AlertSeverity::Warn => {
                top_row = top_row.push(status_badge(
                    fl!("tab-sensors-badge-warn"),
                    row.warn_tick_color,
                ));
            }
            AlertSeverity::Normal => {}
        }
    }

    top_row = top_row
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            row.formatted_value.clone(),
            11.5,
            row.value_color,
        ))
        .push(render_pin_button(
            &row.canonical_key,
            &row.label,
            row.pinned,
            &row.pin_a11y_description,
        ));

    let bounds_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(mono_text(
            row.range.bounds_caption.clone(),
            9.5,
            row.secondary_color,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(row.channel_tag.clone(), 9.5, row.secondary_color));

    widget::column::with_capacity(3)
        .spacing(3)
        .width(Length::Fill)
        .push(top_row)
        .push(render_range_bar(row))
        .push(bounds_row)
        .into()
}

fn render_pin_button<'a>(
    sensor_key: &str,
    label: &str,
    pinned: bool,
    a11y_description: &str,
) -> Element<'a, Message> {
    let pill_label = if pinned {
        fl!("tab-sensors-pinned")
    } else {
        fl!("tab-sensors-pin")
    };
    filter_pill_button(
        pill_label,
        pinned,
        a11y_description,
        Message::PinSensorToTopBar {
            sensor_key: sensor_key.to_owned(),
            label: label.to_owned(),
        },
    )
}

fn render_range_bar<'a>(row: &SensorRowModel) -> Element<'a, Message> {
    let fill_units = ratio_to_fill_units(row.range.fill_ratio);
    let fill_color = rgba8_to_color(row.bar_fill_color);
    let track_rgba = rgba8_to_color(row.bar_track_color);
    let track_color = Color {
        a: (track_rgba.a * 0.22).clamp(0.10, 0.30),
        ..track_rgba
    };

    let fill_bar: Element<'a, Message> = if fill_units == 0 {
        widget::space::horizontal().width(Length::Fill).into()
    } else if fill_units >= RANGE_BAR_SCALE_UNITS {
        widget::container(widget::space())
            .width(Length::Fill)
            .height(Length::Fill)
            .class(solid_rounded_box_class(fill_color, 3.0))
            .into()
    } else {
        let remainder = RANGE_BAR_SCALE_UNITS - fill_units;
        widget::row::with_capacity(2)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(
                widget::container(widget::space())
                    .width(Length::FillPortion(fill_units))
                    .height(Length::Fill)
                    .class(solid_rounded_box_class(fill_color, 3.0)),
            )
            .push(widget::space::horizontal().width(Length::FillPortion(remainder)))
            .into()
    };

    let track = widget::container(fill_bar)
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TRACK_HEIGHT_PX))
        .class(solid_rounded_box_class(track_color, 3.0));

    let centered_track = widget::container(track)
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX))
        .align_y(Vertical::Center);

    let show_max_tick = match (row.range.max_marker, row.range.crit_marker) {
        (Some(m), Some(c)) => (c - m).abs() >= TICK_OVERLAP_EPSILON,
        (Some(_), None) => true,
        _ => false,
    };

    if !show_max_tick && row.range.crit_marker.is_none() {
        return centered_track.into();
    }

    let mut stack = cosmic::iced::widget::Stack::new()
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX))
        .push(centered_track);

    if show_max_tick && let Some(max_ratio) = row.range.max_marker {
        stack = stack.push(render_threshold_tick(max_ratio, row.warn_tick_color));
    }
    if let Some(crit_ratio) = row.range.crit_marker {
        stack = stack.push(render_threshold_tick(crit_ratio, row.crit_tick_color));
    }

    stack.into()
}

fn render_threshold_tick<'a>(ratio: f32, color: Rgba8) -> Element<'a, Message> {
    let left_units = ratio_to_fill_units(ratio);
    let tick_color = rgba8_to_color(color);

    let tick = widget::container(widget::space())
        .width(Length::Fixed(2.0))
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX))
        .class(solid_rounded_box_class(tick_color, 1.0));

    let mut row = widget::row::with_capacity(3)
        .width(Length::Fill)
        .height(Length::Fixed(RANGE_BAR_TOTAL_HEIGHT_PX));

    if left_units > 0 {
        row = row.push(widget::space::horizontal().width(Length::FillPortion(left_units)));
    }
    row = row.push(tick);
    if left_units < RANGE_BAR_SCALE_UNITS {
        let right_units = RANGE_BAR_SCALE_UNITS - left_units;
        row = row.push(widget::space::horizontal().width(Length::FillPortion(right_units)));
    }

    row.into()
}

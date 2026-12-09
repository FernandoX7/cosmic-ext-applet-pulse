// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Fan RPM semicircle gauges and top system thermal highlights.
//!
//! Owned by the `fans_thermals_card` worker during Slice 5 parallel implementation.

use cosmic::iced::Length;
use cosmic::{Element, widget};
use pulse_config::{ModuleId, TabId};

use crate::applet::Message;
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{SemicircleGaugeConfig, semicircle_gauge};
use crate::widgets::{bento_card_button, bento_card_header};

/// Default fan RPM ceiling used when hardware does not report `max_rpm`.
const DEFAULT_FAN_MAX_RPM: f32 = 5_000.0;

/// Renders the Overview Fans & Thermals Bento card (clicking jumps to [`TabId::Sensors`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let fan_colors = ctx.module_colors(ModuleId::Fan, None);
    let primary_fan = ctx.snapshot.hwmon.fans.first();

    let (ratio, value_text, unit_text) = if let Some(fan) = primary_fan {
        #[allow(clippy::cast_precision_loss)]
        let max_rpm = fan
            .max_rpm
            .filter(|&m| m > 0)
            .map_or(DEFAULT_FAN_MAX_RPM, |m| m as f32);
        #[allow(clippy::cast_precision_loss)]
        let r = (fan.rpm as f32 / max_rpm).clamp(0.0, 1.0);
        (r, fan.rpm.to_string(), Some(String::from("RPM")))
    } else {
        (0.0, String::from("--"), Some(String::from("RPM")))
    };

    let content = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Fan,
            fan_colors.icon,
            "Fans & Thermals",
            None,
        ))
        .push(semicircle_gauge(
            SemicircleGaugeConfig {
                ratio,
                stroke: fan_colors.graph_stroke,
                track: fan_colors.secondary_text,
                value_text,
                value_color: fan_colors.primary_text,
                unit_text,
                unit_color: fan_colors.secondary_text,
                stroke_width: 6.0,
            },
            &ctx.caches.fan_gauges[0],
            Length::Fill,
            64.0,
        ));

    bento_card_button(
        content,
        "Fans and Thermals summary card",
        "Open detailed Fans and Sensors tab",
        Message::JumpToTab(TabId::Sensors),
    )
    .into()
}

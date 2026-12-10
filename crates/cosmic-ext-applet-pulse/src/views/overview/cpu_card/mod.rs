// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: CPU model, aggregate utilization, live boost/avg frequency,
//! package temperature threshold badge, cached 60s sparkline, and compact per-core bar grid.

mod model;
#[cfg(test)]
mod tests;

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, widget};
use pulse_config::{Rgba8, TabId};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{area_sparkline, per_core_bar_grid};
use crate::widgets::primitives::{hero_metric, single_line_text, tabular_value};
use crate::widgets::{bento_card_button_with_accent, bento_card_header, status_badge};

#[cfg(test)]
use crate::widgets::primitives::truncate_ellipsis;
#[cfg(test)]
use model::*;

pub(crate) use model::{
    clean_cpu_model_name, extract_package_temp_celsius, host_cpu_model, per_core_grid_config,
};

/// Height of the 60-second CPU utilization area sparkline in logical pixels.
const CPU_SPARKLINE_HEIGHT_PX: f32 = 38.0;

/// Height of the compact per-core utilization bar grid in logical pixels.
///
/// Sized so 24-core hybrid P/E CPUs (`2 × 12` layout) render crisp ~14 px vertical bars
/// while keeping Row 1 bottom-edge parity flush with [`super::gpu_card`].
const CPU_CORE_GRID_HEIGHT_PX: f32 = 32.0;

/// Renders the Overview CPU Bento card (clicking navigates to [`TabId::Cpu`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let card = model::build_cpu_card_model(ctx, host_cpu_model());

    let header = bento_card_header(
        PulseIcon::Cpu,
        card.colors.icon,
        fl!("overview-cpu-title"),
        card.temp_text
            .map(|t| status_badge(t, card.colors.temp_badge)),
    );

    let model_row = render_model_row(
        card.model_display,
        card.core_badge,
        card.colors.secondary_text,
    );

    let hero_row = render_hero_row(
        card.usage_text,
        card.primary_freq_text,
        card.secondary_meta_text,
        card.has_live_freq,
        card.colors,
    );

    let sparkline = area_sparkline(
        &card.sparkline_series,
        &card.sparkline_config,
        &ctx.caches.cpu_sparkline,
        Length::Fill,
        CPU_SPARKLINE_HEIGHT_PX,
    );

    let core_grid: Element<'a, Message> = if card.core_values.is_empty() {
        widget::container(single_line_text(
            fl!("overview-cpu-sampling-cores"),
            10.5,
            card.colors.secondary_text,
        ))
        .width(Length::Fill)
        .height(Length::Fixed(CPU_CORE_GRID_HEIGHT_PX))
        .align_y(Vertical::Center)
        .into()
    } else {
        per_core_bar_grid(
            &card.core_values,
            card.core_grid_config,
            &ctx.caches.cpu_core_grid,
            Length::Fill,
            CPU_CORE_GRID_HEIGHT_PX,
        )
    };

    let content = widget::column::with_capacity(5)
        .spacing(5)
        .width(Length::Fill)
        .push(header)
        .push(model_row)
        .push(hero_row)
        .push(sparkline)
        .push(core_grid);

    bento_card_button_with_accent(
        content,
        card.a11y_name,
        card.a11y_description,
        card.colors.card_accent_border,
        Message::SelectTab(TabId::Cpu),
    )
    .into()
}

fn render_model_row<'a>(
    model_display: String,
    core_badge: Option<String>,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(model_display, 10.5, secondary_color))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(badge) = core_badge {
        row = row.push(tabular_value(badge, 10.0, secondary_color));
    }

    row.into()
}

fn render_hero_row<'a>(
    usage_text: String,
    primary_freq_text: String,
    secondary_meta_text: Option<String>,
    has_live_freq: bool,
    colors: model::CpuCardColors,
) -> Element<'a, Message> {
    let freq_primary_color = if has_live_freq {
        colors.primary_text
    } else {
        colors.secondary_text
    };

    let mut freq_col = widget::column::with_capacity(2)
        .align_x(Horizontal::Right)
        .spacing(1)
        .push(tabular_value(primary_freq_text, 11.5, freq_primary_color));

    if let Some(meta) = secondary_meta_text {
        freq_col = freq_col.push(tabular_value(meta, 10.0, colors.secondary_text));
    }

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(hero_metric(usage_text, 22.0, colors.usage_text))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(freq_col)
        .into()
}

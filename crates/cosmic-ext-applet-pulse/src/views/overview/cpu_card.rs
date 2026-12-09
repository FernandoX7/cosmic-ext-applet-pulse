// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: CPU utilization, package temperature, 60s sparkline, and per-core bar grid.
//!
//! Owned by the `cpu_card` worker during Slice 5 parallel implementation.

use cosmic::iced::Length;
use cosmic::{Element, font, widget};
use pulse_config::{ModuleId, TabId};

use crate::applet::Message;
use crate::format::{fmt_percent, fmt_temp};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    AreaSparklineConfig, PerCoreBarGridConfig, PerCoreValues, SparklineSeries, area_sparkline,
    per_core_bar_grid,
};
use crate::widgets::{bento_card_button, bento_card_header};

/// Renders the Overview CPU Bento card (clicking jumps to [`TabId::Cpu`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let cpu = &ctx.snapshot.cpu;
    let colors = ctx.module_colors(ModuleId::Cpu, None);

    let usage_str = fmt_percent(cpu.usage_percent, 0).to_string();
    let temp_str = fmt_temp(cpu.coretemp.package_celsius, ctx.config.units.temp, 0).to_string();

    let series = SparklineSeries::from_iter_normalized(
        ctx.history_60s
            .iter()
            .map(|pt| pt.cpu_percent.unwrap_or(0.0)),
        100.0,
    );
    let core_vals =
        PerCoreValues::from_percentages(cpu.cores.iter().map(|c| c.usage_percent.unwrap_or(0.0)));

    let content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Cpu,
            colors.icon,
            "CPU",
            Some(widget::text::caption(temp_str).font(font::mono()).into()),
        ))
        .push(widget::text::title4(usage_str).font(font::mono()))
        .push(area_sparkline(
            &series,
            &AreaSparklineConfig::from_module_colors(colors),
            &ctx.caches.cpu_sparkline,
            Length::Fill,
            34.0,
        ))
        .push(per_core_bar_grid(
            &core_vals,
            PerCoreBarGridConfig::from_module_colors(colors),
            &ctx.caches.cpu_core_grid,
            Length::Fill,
            24.0,
        ));

    bento_card_button(
        content,
        "CPU summary card",
        "Open detailed CPU telemetry tab",
        Message::JumpToTab(TabId::Cpu),
    )
    .into()
}

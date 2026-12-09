// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Primary GPU utilization/D3cold status, 60s sparkline, and VRAM bar.
//!
//! Owned by the `gpu_card` worker during Slice 5 parallel implementation.

use cosmic::iced::Length;
use cosmic::{Element, font, widget};
use pulse_config::{ModuleId, TabId};
use pulse_telemetry::GpuPowerState;

use crate::applet::Message;
use crate::format::{fmt_percent, fmt_temp};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    AreaSparklineConfig, SparklineSeries, ThinProgressBarConfig, area_sparkline, thin_progress_bar,
};
use crate::widgets::{bento_card_button, bento_card_header, status_badge};

/// Renders the Overview GPU Bento card (clicking jumps to [`TabId::Gpu`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let colors = ctx.module_colors(ModuleId::Gpu, None);

    let (hero, badge, vram_ratio) = if let Some(nv) = ctx.snapshot.nvidia_gpus.first() {
        match nv.power_state {
            GpuPowerState::SuspendedD3 => (
                String::from("D3cold"),
                Some(status_badge("Asleep", colors.secondary_text)),
                0.0_f32,
            ),
            GpuPowerState::Transitioning => (
                String::from("Waking…"),
                Some(status_badge("PM", colors.warn)),
                0.0_f32,
            ),
            GpuPowerState::Active | GpuPowerState::Unknown => {
                #[allow(clippy::cast_precision_loss)]
                let pct = nv.gpu_util_percent.map(|v| v as f32);
                let vram_r = match (nv.vram_used_bytes, nv.vram_total_bytes) {
                    (Some(u), Some(t)) if t > 0 => {
                        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
                        {
                            (u as f64 / t as f64) as f32
                        }
                    }
                    _ => 0.0,
                };
                let temp = fmt_temp(nv.temperature_celsius, ctx.config.units.temp, 0).to_string();
                (
                    fmt_percent(pct, 0).to_string(),
                    Some(widget::text::caption(temp).font(font::mono()).into()),
                    vram_r,
                )
            }
        }
    } else if let Some(drm) = ctx.snapshot.drm_gpus.first() {
        let temp = fmt_temp(drm.temperature_celsius, ctx.config.units.temp, 0).to_string();
        (
            fmt_percent(drm.gpu_busy_percent, 0).to_string(),
            Some(widget::text::caption(temp).font(font::mono()).into()),
            0.0,
        )
    } else {
        (String::from("None"), None, 0.0)
    };

    let series = SparklineSeries::from_iter_normalized(
        ctx.history_60s
            .iter()
            .map(|pt| pt.gpu_percent.unwrap_or(0.0)),
        100.0,
    );

    let content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(PulseIcon::Gpu, colors.icon, "GPU", badge))
        .push(widget::text::title4(hero).font(font::mono()))
        .push(area_sparkline(
            &series,
            &AreaSparklineConfig::from_module_colors(colors),
            &ctx.caches.gpu_sparkline,
            Length::Fill,
            34.0,
        ))
        .push(thin_progress_bar(
            ThinProgressBarConfig::simple(vram_ratio, colors.graph_stroke, colors.secondary_text),
            &ctx.caches.gpu_vram_bar,
            Length::Fill,
            5.0,
        ));

    bento_card_button(
        content,
        "GPU summary card",
        "Open detailed GPU telemetry tab",
        Message::JumpToTab(TabId::Gpu),
    )
    .into()
}

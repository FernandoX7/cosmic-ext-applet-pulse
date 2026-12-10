// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Multi-GPU telemetry (NVIDIA NVML + Intel/AMD DRM),
//! PCI D3cold sleep awareness, 60s sparkline, and VRAM/GTT usage bar.

mod helpers;
mod model;
#[cfg(test)]
mod tests;

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, widget};
use pulse_config::TabId;

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{ThinProgressBarConfig, area_sparkline, thin_progress_bar};
use crate::widgets::primitives::{
    compact_stat_row, hero_metric, semibold_text, single_line_text, tabular_value,
};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, muted_caption, status_badge, tinted_icon,
};

#[cfg(test)]
use helpers::*;
#[cfg(test)]
use model::*;

pub(crate) use helpers::{
    compute_memory_ratio, drm_vendor_name, has_vram, is_awake_gpu, is_integrated_drm,
    starts_with_ascii_ci, strip_prefix_ascii_ci, strip_suffix_ascii_ci, vram_bar_color,
};

/// Renders the Overview GPU Bento card (clicking selects [`TabId::Gpu`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let card = model::build_gpu_card_model(ctx);
    let right_badge = card
        .header_badge
        .as_ref()
        .map(|badge| status_badge(badge.label.clone(), badge.color));

    // Balance total card height flush with Row 1's `cpu_card` across hybrid, single-GPU,
    // Intel clock-bar, D3cold sleep, and VM/no-GPU layouts (`visual + bars + footer == 75 px`).
    let visual_height = match (card.memory_bar.is_some(), card.footer_row.is_some()) {
        (true, true) => 29.0,
        (true, false) => 48.0,
        (false, true) => 56.0,
        (false, false) => 75.0,
    };

    let mut content = widget::column::with_capacity(6)
        .spacing(5)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Gpu,
            card.icon_color,
            fl!("overview-gpu-title"),
            right_badge,
        ));

    if card.mode == model::GpuCardMode::NoGpu {
        content = content.push(render_no_gpu_body(&card));
    } else {
        content = content
            .push(render_subtitle_row(&card))
            .push(render_hero_row(&card))
            .push(render_visual_slot(&card, ctx, visual_height));

        if let Some(ref mem_bar) = card.memory_bar {
            content = content.push(render_memory_bar(mem_bar, &card, &ctx.caches.gpu_vram_bar));
        }

        if let Some(ref footer) = card.footer_row {
            content = content.push(compact_stat_row(
                footer.left.clone(),
                footer.right.clone(),
                card.secondary_text_color,
                card.primary_text_color,
                10.5,
            ));
        }
    }

    bento_card_button_with_accent(
        content,
        card.a11y_name,
        card.a11y_description,
        card.accent_border,
        Message::SelectTab(TabId::Gpu),
    )
    .into()
}

fn render_no_gpu_body<'a>(card: &model::GpuCardModel) -> Element<'a, Message> {
    let mut inner = widget::column::with_capacity(3)
        .align_x(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(tinted_icon(PulseIcon::Gpu, card.secondary_text_color, 20.0))
        .push(semibold_text(
            card.hero_value.clone(),
            12.5,
            card.secondary_text_color,
        ));

    if let Some(ref footer) = card.footer_row {
        inner = inner.push(muted_caption(
            format!("{} · {}", footer.left, footer.right),
            card.secondary_text_color,
        ));
    }

    widget::container(inner)
        .width(Length::Fill)
        .height(Length::Fixed(118.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

fn render_visual_slot<'a>(
    card: &model::GpuCardModel,
    ctx: &OverviewContext<'a>,
    height_px: f32,
) -> Element<'a, Message> {
    if !card.sparkline.is_empty() {
        return area_sparkline(
            &card.sparkline,
            &card.sparkline_config,
            &ctx.caches.gpu_sparkline,
            Length::Fill,
            height_px,
        );
    }

    if let Some(ref clock_bar) = card.clock_bar {
        return widget::container(render_memory_bar(
            clock_bar,
            card,
            &ctx.caches.gpu_sparkline,
        ))
        .width(Length::Fill)
        .height(Length::Fixed(height_px))
        .align_y(Vertical::Center)
        .into();
    }

    let note = match card.mode {
        model::GpuCardMode::SleepingNvidiaOnly | model::GpuCardMode::SleepingDrm => {
            fl!("overview-gpu-wakes-on-demand")
        }
        model::GpuCardMode::TransitioningNvidiaOnly | model::GpuCardMode::TransitioningDrm => {
            fl!("overview-gpu-status-resuming")
        }
        _ => String::new(),
    };

    if note.is_empty() {
        return widget::space::vertical()
            .height(Length::Fixed(height_px))
            .into();
    }

    widget::container(muted_caption(note, card.secondary_text_color))
        .width(Length::Fill)
        .height(Length::Fixed(height_px))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

fn render_subtitle_row<'a>(card: &model::GpuCardModel) -> Element<'a, Message> {
    if let Some(ref right) = card.subtitle_right {
        widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(single_line_text(
                card.subtitle_left.clone(),
                10.5,
                card.secondary_text_color,
            ))
            .push(widget::space::horizontal().width(Length::Fill))
            .push(single_line_text(
                right.clone(),
                10.5,
                card.secondary_text_color,
            ))
            .into()
    } else {
        single_line_text(card.subtitle_left.clone(), 10.5, card.secondary_text_color)
    }
}

fn render_hero_row<'a>(card: &model::GpuCardModel) -> Element<'a, Message> {
    let hero_size = if card.hero_value.chars().count() > 8 {
        16.0
    } else {
        22.0
    };
    let mut row = widget::row::with_capacity(3)
        .align_y(Alignment::End)
        .spacing(6)
        .width(Length::Fill)
        .push(hero_metric(
            card.hero_value.clone(),
            hero_size,
            card.hero_color,
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref secondary) = card.hero_secondary {
        row = row.push(tabular_value(
            secondary.clone(),
            11.5,
            card.hero_secondary_color,
        ));
    }
    row.into()
}

fn render_memory_bar<'a>(
    mem_bar: &model::MemoryBarModel,
    card: &model::GpuCardModel,
    cache: &'a cosmic::iced::widget::canvas::Cache,
) -> Element<'a, Message> {
    let mem_header = compact_stat_row(
        mem_bar.label.clone(),
        mem_bar.usage_text.clone(),
        card.secondary_text_color,
        card.primary_text_color,
        10.5,
    );

    widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(mem_header)
        .push(thin_progress_bar(
            ThinProgressBarConfig::simple(
                mem_bar.ratio,
                mem_bar.fill_color,
                card.secondary_text_color,
            ),
            cache,
            Length::Fill,
            5.0,
        ))
        .into()
}

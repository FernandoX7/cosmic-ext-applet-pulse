// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Memory Active/Cache/Free segmented donut ring and Swap/ZRAM readout.
//!
//! Owned by the `memory_card` worker during Slice 5 parallel implementation.

use cosmic::iced::{Alignment, Length};
use cosmic::{Element, widget};
use pulse_config::{ModuleId, PresetSwatch, TabId};

use crate::applet::Message;
use crate::format::{fmt_bytes_compact, fmt_percent};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{DonutRingConfig, segmented_donut};
use crate::widgets::{bento_card_button, bento_card_header, muted_caption};

/// Renders the Overview Memory Bento card (clicking jumps to [`TabId::Memory`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let mem = &ctx.snapshot.memory;
    let colors = ctx.module_colors(ModuleId::Memory, None);
    let cache_color = ctx.resolver.palette().swatch(PresetSwatch::Accent);

    let (active_frac, cache_frac) = if mem.total_kib > 0 {
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let total = mem.total_kib as f64;
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let active = (mem.used_kib as f64 / total).clamp(0.0, 1.0) as f32;
        let cache_kib = mem.cached_kib.saturating_add(mem.buffers_kib);
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let cache = (cache_kib as f64 / total).clamp(0.0, 1.0 - f64::from(active)) as f32;
        (active, cache)
    } else {
        (0.0, 0.0)
    };

    let pct_str = if mem.total_kib > 0 {
        fmt_percent(Some(mem.usage_percent), 0).to_string()
    } else {
        String::from("--%")
    };
    let used_str = fmt_bytes_compact(
        mem.used_kib.saturating_mul(1024),
        ctx.config.units.size_standard,
        1,
    )
    .to_string();

    let donut = segmented_donut(
        DonutRingConfig::memory_active_cache_free(
            active_frac,
            cache_frac,
            colors.graph_stroke,
            cache_color,
            colors.secondary_text,
            colors.primary_text,
            colors.secondary_text,
            Some(pct_str),
            Some(used_str),
        ),
        &ctx.caches.memory_donut,
        66.0,
    );

    let summary = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(donut)
        .push(muted_caption(
            format!(
                "Total {}",
                fmt_bytes_compact(
                    mem.total_kib.saturating_mul(1024),
                    ctx.config.units.size_standard,
                    0,
                )
            ),
            colors.secondary_text,
        ));

    let content = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Memory,
            colors.icon,
            "Memory",
            None,
        ))
        .push(summary);

    bento_card_button(
        content,
        "Memory summary card",
        "Open detailed Memory and ZRAM tab",
        Message::JumpToTab(TabId::Memory),
    )
    .into()
}

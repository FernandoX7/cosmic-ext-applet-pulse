// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Memory `Active` / `Cache` / `Free` segmented donut ring,
//! live ZRAM compression summary, and disk swapfile / partition status readout.
//!
//! Designed for Pulse's 2-column Bento grid (`204 px` card / `184 px` inner width),
//! balanced vertically with [`super::fans_thermals_card`] and preserving native
//! COSMIC Frosted Glass translucency with zero redundant clip masks.

mod model;
#[cfg(test)]
mod tests;

use cosmic::iced::{Alignment, Length};
use cosmic::{Element, widget};
use pulse_config::{Rgba8, SizeStandard, TabId};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent, fmt_used_of_total};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    DonutRingConfig, ThinProgressBarConfig, segmented_donut, thin_progress_bar,
};
use crate::widgets::primitives::{metric_badge_row, swatch_legend_row, tabular_value};
use crate::widgets::{bento_card_button_with_accent, bento_card_header};

#[cfg(test)]
use model::*;

pub(crate) use model::{
    compute_memory_breakdown, percent_ratio_u64, pick_distinct_cache_color, unit_ratio_u64,
};

/// Square diameter (in logical pixels) of the Memory `Active` / `Cache` / `Free` donut ring.
///
/// Sized to keep Row 2 bottom-edge parity flush with [`super::fans_thermals_card`] while
/// preserving comfortable width for the 3-row Active/Cache/Free legend.
const MEMORY_DONUT_DIAMETER_PX: f32 = 70.0;

/// Renders the Overview Memory Bento card (clicking navigates to [`TabId::Memory`]).
#[allow(clippy::too_many_lines)]
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let mem = &ctx.snapshot.memory;
    let size_std = ctx.config.units.size_standard;

    let breakdown = model::compute_memory_breakdown(mem);
    let swap = model::summarize_swap(mem);
    let palette = model::resolve_memory_palette(ctx, &breakdown);

    let header_readout = fmt_used_of_total(
        breakdown.active_kib.saturating_mul(1024),
        breakdown.total_kib.saturating_mul(1024),
        size_std,
        1,
    )
    .to_string();

    let header = bento_card_header(
        PulseIcon::Memory,
        palette.icon,
        fl!("overview-memory-title"),
        Some(tabular_value(header_readout, 11.0, palette.hero_value_text)),
    );

    let hero_row = build_donut_legend_row(ctx, &breakdown, &palette, size_std);
    let zram_row = model::build_zram_row_model(&swap.zram, &palette, size_std);
    let disk_row = model::build_disk_swap_row_model(&swap.topology, &palette, ctx.config);
    let has_zswap = !swap.zram.present && (mem.zswap_kib > 0 || mem.zswapped_kib > 0);
    let collapse_no_swap =
        !swap.zram.present && !has_zswap && matches!(swap.topology, model::SwapTopology::NoSwap);

    let mut content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(hero_row);

    if let Some(swap_bar) = build_swap_bar(ctx, &swap, &palette, disk_row.bar_fill) {
        content = content.push(swap_bar);
    }

    let swap_rows = if collapse_no_swap {
        // Desktop with neither ZRAM nor disk swap: show a single clean status row rather than
        // stacking two redundant `Off` / `No swap` muted rows.
        widget::column::with_capacity(1)
            .spacing(4)
            .width(Length::Fill)
            .push(metric_badge_row(
                disk_row.row_label,
                disk_row.detail_text,
                disk_row.detail_color,
                disk_row.badge_label,
                disk_row.badge_color,
                palette.secondary_text,
            ))
    } else if has_zswap {
        let zswap_detail =
            Some(fmt_bytes_compact(mem.zswapped_kib.saturating_mul(1024), size_std, 1).to_string());
        let zswap_badge = if mem.zswap_kib > 0 && mem.zswapped_kib > 0 {
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            let ratio = (mem.zswapped_kib as f64 / mem.zswap_kib as f64) as f32;
            model::format_zram_ratio(ratio.is_finite().then_some(ratio))
        } else {
            fl!("common-active")
        };
        widget::column::with_capacity(2)
            .spacing(4)
            .width(Length::Fill)
            .push(metric_badge_row(
                fl!("overview-memory-zswap"),
                zswap_detail,
                palette.primary_text,
                zswap_badge,
                palette.cache_arc,
                palette.secondary_text,
            ))
            .push(metric_badge_row(
                disk_row.row_label,
                disk_row.detail_text,
                disk_row.detail_color,
                disk_row.badge_label,
                disk_row.badge_color,
                palette.secondary_text,
            ))
    } else {
        widget::column::with_capacity(2)
            .spacing(4)
            .width(Length::Fill)
            .push(metric_badge_row(
                fl!("overview-memory-zram"),
                zram_row.detail_text,
                zram_row.detail_color,
                zram_row.badge_label,
                zram_row.badge_color,
                palette.secondary_text,
            ))
            .push(metric_badge_row(
                disk_row.row_label,
                disk_row.detail_text,
                disk_row.detail_color,
                disk_row.badge_label,
                disk_row.badge_color,
                palette.secondary_text,
            ))
    };

    content = content.push(swap_rows);

    let a11y_description = model::build_a11y_description(&breakdown, &swap, size_std);

    bento_card_button_with_accent(
        content,
        fl!("overview-memory-a11y-name"),
        a11y_description,
        palette.card_accent_border,
        Message::SelectTab(TabId::Memory),
    )
    .into()
}

fn build_donut_legend_row<'a>(
    ctx: &OverviewContext<'a>,
    breakdown: &model::MemoryBreakdown,
    palette: &model::MemoryCardPalette,
    size_std: SizeStandard,
) -> Element<'a, Message> {
    let pct_str = fmt_percent(breakdown.usage_percent, 0).to_string();
    let donut = segmented_donut(
        DonutRingConfig::memory_active_cache_free(
            breakdown.active_frac,
            breakdown.cache_frac,
            palette.active_arc,
            palette.cache_arc,
            palette.free_track,
            palette.hero_value_text,
            palette.secondary_text,
            Some(pct_str),
            None,
        ),
        &ctx.caches.memory_donut,
        MEMORY_DONUT_DIAMETER_PX,
    );

    let has_mem = breakdown.total_kib > 0;
    let fmt_slice = |kib: u64| -> String {
        if has_mem {
            fmt_bytes_compact(kib.saturating_mul(1024), size_std, 1).to_string()
        } else {
            String::from("--")
        }
    };

    let legend = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(swatch_legend_row(
            palette.active_arc,
            false,
            fl!("overview-memory-legend-active"),
            fmt_slice(breakdown.active_kib),
            palette.primary_text,
            palette.secondary_text,
            10.5,
        ))
        .push(swatch_legend_row(
            palette.cache_arc,
            false,
            fl!("overview-memory-legend-cache"),
            fmt_slice(breakdown.cache_kib),
            palette.secondary_text,
            palette.secondary_text,
            10.5,
        ))
        .push(swatch_legend_row(
            palette.free_track,
            true,
            fl!("overview-memory-legend-free"),
            fmt_slice(breakdown.free_kib),
            palette.secondary_text,
            palette.secondary_text,
            10.5,
        ));

    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(donut)
        .push(legend)
        .into()
}

fn build_swap_bar<'a>(
    ctx: &OverviewContext<'a>,
    swap: &model::SwapSummary,
    palette: &model::MemoryCardPalette,
    disk_bar_fill: Rgba8,
) -> Option<Element<'a, Message>> {
    if swap.combined_total_kib == 0 {
        return None;
    }

    let (primary_fill, secondary_fill) = if swap.zram.present {
        (
            palette.cache_arc,
            swap.bar_secondary_ratio.map(|_| disk_bar_fill),
        )
    } else {
        (disk_bar_fill, None)
    };

    Some(thin_progress_bar(
        ThinProgressBarConfig {
            ratio: swap.bar_primary_ratio,
            fill: primary_fill,
            track: palette.free_track,
            secondary_ratio: swap.bar_secondary_ratio,
            secondary_fill,
        },
        &ctx.caches.memory_swap_bar,
        Length::Fill,
        4.0,
    ))
}

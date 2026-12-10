// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Frosted-Glass COSMIC widget rendering for the Memory detail tab.

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::tabs::{
    TabContext, history_range_toggle, kv_row, mono_text, section_card, section_card_with_accent,
    section_header, tab_scroll,
};
use crate::widgets::charts::{DonutRingConfig, area_sparkline, segmented_donut, thin_progress_bar};
use crate::widgets::primitives::{
    semibold_text, single_line_text, swatch_label_chip, swatch_legend_row, tabular_value,
    two_col_stat_row,
};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

use super::model::{
    DiskSwapDeviceModel, MemoryTabModel, MemoryTabPalette, ProcessRowModel, ProcessSectionModel,
    RamBreakdownRows, RamHeroModel, SwapLayout, SwapSectionModel, ZramDeviceModel,
};

/// Square diameter (in logical pixels) of the Hero RAM segmented donut ring.
const HERO_DONUT_DIAMETER_PX: f32 = 86.0;

/// Height (in logical pixels) of the toggleable `60s / 5m` RAM utilization sparkline.
const HISTORY_SPARKLINE_HEIGHT_PX: f32 = 52.0;

/// Height (in logical pixels) of the aggregate swap utilization thin progress bar.
const AGGREGATE_SWAP_BAR_HEIGHT_PX: f32 = 5.0;

pub(super) fn render_memory_tab<'a>(
    ctx: &TabContext<'a>,
    model: &MemoryTabModel,
) -> Element<'a, Message> {
    let mut sections = widget::column::with_capacity(4)
        .spacing(8)
        .width(Length::Fill)
        .push(render_hero_ram_card(ctx, &model.hero, &model.palette));

    if !model.zram_devices.is_empty() {
        sections = sections.push(render_zram_card(&model.zram_devices, &model.palette));
    }

    sections = sections.push(render_swap_card(ctx, &model.swap, &model.palette));
    sections = sections.push(render_processes_section(
        ctx,
        &model.processes,
        &model.palette,
    ));

    tab_scroll(sections)
}

fn render_hero_ram_card<'a>(
    ctx: &TabContext<'a>,
    hero: &RamHeroModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    // Only render the severity badge in the card header; pause state is already shown
    // prominently in the main popover header bar.
    let header_right = hero
        .status_badge_label
        .as_ref()
        .map(|label| status_badge(label.clone(), hero.status_badge_color));

    let header = section_header(
        PulseIcon::Memory,
        palette.icon,
        fl!("tab-memory-title"),
        header_right,
    );

    let donut = segmented_donut(
        DonutRingConfig::memory_active_cache_free(
            hero.breakdown.used_frac,
            hero.breakdown.cache_frac,
            palette.used_arc,
            palette.cache_arc,
            palette.free_track,
            palette.hero_value_text,
            palette.secondary_text,
            Some(hero.donut_center_primary.clone()),
            hero.donut_center_secondary.clone(),
        ),
        &ctx.ui_state.caches.memory_donut,
        HERO_DONUT_DIAMETER_PX,
    );

    let headline_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::body(hero.used_of_total_text.clone())
                .size(13.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.primary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(tabular_value(
            hero.usage_pct_text.clone(),
            12.5,
            palette.hero_value_text,
        ));

    let mut legend_col = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill);
    for item in &hero.donut_legend {
        legend_col = legend_col.push(swatch_legend_row(
            item.dot_color,
            item.is_track,
            item.label.clone(),
            item.value.clone(),
            item.value_color,
            palette.secondary_text,
            11.0,
        ));
    }

    let hero_summary = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(headline_row)
        .push(legend_col);

    let hero_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(12)
        .width(Length::Fill)
        .push(donut)
        .push(hero_summary);

    let breakdown_grid = render_breakdown_grid(&hero.rows, palette);
    let history_block = render_history_section(ctx, hero, palette);

    let content = widget::column::with_capacity(6)
        .spacing(8)
        .width(Length::Fill)
        .push(header)
        .push(hero_row)
        .push(widget::divider::horizontal::light())
        .push(breakdown_grid)
        .push(widget::divider::horizontal::light())
        .push(history_block);

    section_card_with_accent(content, palette.card_accent_border)
}

fn render_breakdown_grid<'a>(
    rows: &RamBreakdownRows,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let primary = palette.primary_text;
    let secondary = palette.secondary_text;

    let mut col = widget::column::with_capacity(5)
        .spacing(4)
        .width(Length::Fill)
        .push(two_col_stat_row(
            (
                fl!("tab-memory-label-active"),
                rows.active.as_str(),
                primary,
            ),
            (
                fl!("tab-memory-label-inactive"),
                rows.inactive.as_str(),
                primary,
            ),
            secondary,
        ))
        .push(two_col_stat_row(
            (
                fl!("tab-memory-label-cached"),
                rows.cached.as_str(),
                primary,
            ),
            (
                fl!("tab-memory-label-buffers"),
                rows.buffers.as_str(),
                primary,
            ),
            secondary,
        ))
        .push(two_col_stat_row(
            (
                fl!("tab-memory-label-available"),
                rows.available.as_str(),
                primary,
            ),
            (
                fl!("tab-memory-label-usable-total"),
                rows.usable_total.as_str(),
                primary,
            ),
            secondary,
        ))
        .push(kv_row(
            fl!("tab-memory-label-slab"),
            rows.slab.clone(),
            secondary,
            primary,
        ));

    match (&rows.shared, &rows.dirty) {
        (Some(shared), Some(dirty)) => {
            col = col.push(two_col_stat_row(
                (fl!("tab-memory-label-shared"), shared.as_str(), primary),
                (fl!("tab-memory-label-dirty"), dirty.as_str(), primary),
                secondary,
            ));
        }
        (Some(shared), None) => {
            col = col.push(kv_row(
                fl!("tab-memory-label-shared"),
                shared.clone(),
                secondary,
                primary,
            ));
        }
        (None, Some(dirty)) => {
            col = col.push(kv_row(
                fl!("tab-memory-label-dirty"),
                dirty.clone(),
                secondary,
                primary,
            ));
        }
        (None, None) => {}
    }

    if let Some(ref zswap) = rows.zswap {
        col = col.push(kv_row(
            fl!("tab-memory-label-zswap"),
            zswap.clone(),
            secondary,
            primary,
        ));
    }

    col.into()
}

fn render_history_section<'a>(
    ctx: &TabContext<'a>,
    hero: &RamHeroModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let mut header_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(semibold_text(
            fl!("tab-memory-section-history"),
            11.0,
            palette.secondary_text,
        ));

    if let Some(ref peak) = hero.history_peak_text {
        header_row = header_row.push(mono_text(peak.clone(), 10.5, palette.secondary_text));
    }

    header_row = header_row
        .push(widget::space::horizontal().width(Length::Fill))
        .push(history_range_toggle(
            hero.history_range,
            Message::SetMemoryHistoryRange,
        ));

    let chart: Element<'a, Message> = if hero.history_series.is_empty() {
        muted_caption(fl!("tab-memory-sampling-history"), palette.secondary_text)
    } else {
        area_sparkline(
            &hero.history_series,
            &hero.history_sparkline_config,
            &ctx.ui_state.caches.memory_sparkline,
            Length::Fill,
            HISTORY_SPARKLINE_HEIGHT_PX,
        )
    };

    widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(header_row)
        .push(chart)
        .into()
}

fn render_zram_card<'a>(
    devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let count_badge = (devices.len() > 1).then(|| {
        mono_text(
            fl!("tab-memory-zram-device-count", count = devices.len()),
            10.5,
            palette.secondary_text,
        )
    });

    let mut content = widget::column::with_capacity(1 + devices.len() * 2)
        .spacing(8)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Memory,
            palette.cache_arc,
            fl!("tab-memory-section-zram"),
            count_badge,
        ));

    for (idx, dev) in devices.iter().enumerate() {
        if idx > 0 {
            content = content.push(widget::divider::horizontal::light());
        }
        content = content.push(render_zram_device(dev, palette));
    }

    section_card(content)
}

fn render_zram_device<'a>(
    dev: &ZramDeviceModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let mut title_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(tabular_value(dev.name.clone(), 11.5, palette.primary_text));

    if let Some(ref alg) = dev.algorithm {
        title_row = title_row.push(status_badge(alg.clone(), palette.cache_arc));
    }

    title_row = title_row.push(widget::space::horizontal().width(Length::Fill));

    let ratio_color = if dev.is_idle {
        palette.ok_badge
    } else if dev.compression_ratio.is_some() {
        palette.cache_arc
    } else {
        palette.secondary_text
    };
    title_row = title_row.push(status_badge(dev.ratio_text.clone(), ratio_color));

    let savings_color = if dev.savings_bytes > 0 {
        palette.ok_badge
    } else {
        palette.secondary_text
    };

    let primary = palette.primary_text;
    let secondary = palette.secondary_text;

    let row1 = two_col_stat_row(
        (
            fl!("tab-memory-zram-disksize"),
            dev.disksize_text.as_str(),
            primary,
        ),
        (
            fl!("tab-memory-zram-priority"),
            dev.priority_text.as_deref().unwrap_or("--"),
            primary,
        ),
        secondary,
    );
    let row2 = two_col_stat_row(
        (
            fl!("tab-memory-zram-uncompressed"),
            dev.uncompressed_text.as_str(),
            primary,
        ),
        (
            fl!("tab-memory-zram-compressed"),
            dev.compressed_text.as_str(),
            primary,
        ),
        secondary,
    );
    let row3 = two_col_stat_row(
        (
            fl!("tab-memory-zram-allocator"),
            dev.allocator_ram_text.as_str(),
            primary,
        ),
        (
            fl!("tab-memory-zram-ram-saved"),
            dev.savings_text.as_str(),
            savings_color,
        ),
        secondary,
    );

    widget::column::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(title_row)
        .push(row1)
        .push(row2)
        .push(row3)
        .into()
}

fn render_swap_card<'a>(
    ctx: &TabContext<'a>,
    swap: &SwapSectionModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let header = section_header(
        PulseIcon::Storage,
        palette.icon,
        swap.card_title.clone(),
        Some(status_badge(
            swap.header_badge_label.clone(),
            swap.header_badge_color,
        )),
    );

    let mut col = widget::column::with_capacity(4 + swap.disk_devices.len())
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    if let (Some(bar_cfg), Some(readout)) = (swap.aggregate_bar, swap.aggregate_readout.as_ref()) {
        let bar_header = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(single_line_text(
                fl!("tab-memory-swap-total"),
                11.0,
                palette.secondary_text,
            ))
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(readout.clone(), 11.0, palette.primary_text));

        col = col.push(bar_header).push(thin_progress_bar(
            bar_cfg,
            &ctx.ui_state.caches.memory_swap_bar,
            Length::Fill,
            AGGREGATE_SWAP_BAR_HEIGHT_PX,
        ));

        if swap.aggregate_bar_stacked {
            let legend = widget::row::with_capacity(2)
                .align_y(Alignment::Center)
                .spacing(12)
                .push(swatch_label_chip(
                    palette.cache_arc,
                    fl!("tab-memory-swap-legend-zram"),
                    palette.secondary_text,
                ))
                .push(swatch_label_chip(
                    bar_cfg.secondary_fill.unwrap_or(palette.used_arc),
                    fl!("tab-memory-swap-legend-disk"),
                    palette.secondary_text,
                ));
            col = col.push(legend);
        }
    }

    if !swap.disk_devices.is_empty() {
        col = col.push(widget::divider::horizontal::light());
        for (idx, dev) in swap.disk_devices.iter().enumerate() {
            if idx > 0 {
                col = col.push(widget::divider::horizontal::light());
            }
            col = col.push(render_disk_swap_device(dev, palette));
        }
    } else if let Some(ref note) = swap.empty_note {
        col = col.push(muted_caption(note.clone(), palette.secondary_text));
    }

    if swap.layout == SwapLayout::DiskOnly {
        col = col.push(muted_caption(
            fl!("tab-memory-zram-not-configured"),
            palette.secondary_text,
        ));
    }

    section_card(col)
}

fn render_disk_swap_device<'a>(
    dev: &DiskSwapDeviceModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let mut top = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(tabular_value(
            dev.path_display.clone(),
            11.5,
            palette.primary_text,
        ))
        .push(status_badge(dev.kind_label.clone(), palette.secondary_text))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref prio) = dev.priority_text {
        top = top.push(mono_text(prio.clone(), 10.5, palette.secondary_text));
    }

    let bottom = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(mono_text(
            dev.used_of_total_text.clone(),
            11.0,
            palette.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            dev.usage_pct_text.clone(),
            11.0,
            dev.accent_color,
        ));

    widget::column::with_capacity(2)
        .spacing(2)
        .width(Length::Fill)
        .push(top)
        .push(bottom)
        .into()
}

fn render_processes_section<'a>(
    ctx: &TabContext<'a>,
    section: &ProcessSectionModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    match section {
        ProcessSectionModel::FlatpakSandbox => {
            let detail = fl!("tab-memory-flatpak-process-detail");
            flatpak_banner(Some(detail.as_str()), &ctx.resolver, ctx.config)
        }
        ProcessSectionModel::Native(rows) => {
            let right_note = (!rows.is_empty()).then(|| {
                single_line_text(
                    fl!("tab-memory-processes-col-rss-ram"),
                    10.5,
                    palette.secondary_text,
                )
            });

            let mut col = widget::column::with_capacity(2 + rows.len())
                .spacing(6)
                .width(Length::Fill)
                .push(section_header(
                    PulseIcon::Memory,
                    palette.icon,
                    fl!("tab-memory-section-top-processes"),
                    right_note,
                ));

            if rows.is_empty() {
                col = col.push(muted_caption(
                    fl!("tab-memory-sampling-processes"),
                    palette.secondary_text,
                ));
            } else {
                for (idx, proc_row) in rows.iter().enumerate() {
                    if idx > 0 {
                        col = col.push(widget::divider::horizontal::light());
                    }
                    col = col.push(render_process_row(proc_row, palette));
                }
            }

            section_card(col)
        }
    }
}

fn render_process_row<'a>(
    proc_row: &ProcessRowModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let left = widget::column::with_capacity(2)
        .spacing(1)
        .width(Length::Fill)
        .push(single_line_text(
            proc_row.name_display.clone(),
            11.5,
            palette.primary_text,
        ))
        .push(mono_text(
            proc_row.meta_line.clone(),
            10.0,
            palette.secondary_text,
        ));

    let pct_box = widget::container(mono_text(
        proc_row.memory_pct_text.clone(),
        11.0,
        palette.used_arc,
    ))
    .width(Length::Fixed(46.0))
    .align_x(Horizontal::Right);

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(left)
        .push(mono_text(
            proc_row.rss_text.clone(),
            11.5,
            palette.primary_text,
        ))
        .push(pct_box)
        .into()
}

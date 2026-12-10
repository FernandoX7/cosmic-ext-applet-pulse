// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! COSMIC Frosted-Glass view renderers for `TabId::Cpu`.

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Length, Padding};
use cosmic::{Element, widget};
use pulse_config::Rgba8;

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::tabs::{
    TabContext, history_range_toggle, kv_row, mono_text, section_card, section_card_with_accent,
    section_header, tab_scroll,
};
use crate::widgets::charts::{area_sparkline, per_core_bar_grid};
use crate::widgets::primitives::{
    hero_metric, inset_panel, inset_surface_class, semibold_text, single_line_text,
};
use crate::widgets::{BENTO_GRID_GAP, muted_caption, status_badge, tinted_icon};

use super::{
    BreakdownItemModel, CoreCellModel, CoreThermalMode, CoreThermalTileModel, CpuTabColors,
    CpuTabModel, TopProcessRowModel, TopProcessesSection,
};

/// Height of the CPU detail tab area sparkline in logical pixels.
const CPU_TAB_SPARKLINE_HEIGHT_PX: f32 = 54.0;

/// Height of the compact per-core utilization bar overview grid in logical pixels.
const CPU_TAB_CORE_BARS_HEIGHT_PX: f32 = 42.0;

pub(super) fn render_cpu_tab<'a>(
    ctx: &TabContext<'a>,
    model: &CpuTabModel,
) -> Element<'a, Message> {
    // On high-core-count workstations (> 24 logical threads, e.g. Threadripper/EPYC/Thelio
    // Astra), promote Top-5 CPU Processes above the long per-core matrix so it stays quickly
    // reachable without scrolling past 64–128 core cells.
    let promote_processes = model.per_core.cores.len() > 24;
    let mut body = widget::column::with_capacity(4)
        .spacing(BENTO_GRID_GAP)
        .width(Length::Fill)
        .push(render_summary_card(ctx, model))
        .push(render_scheduler_card(model));

    if promote_processes {
        body = body
            .push(render_processes_section(ctx, model))
            .push(render_per_core_card(ctx, model));
    } else {
        body = body
            .push(render_per_core_card(ctx, model))
            .push(render_processes_section(ctx, model));
    }

    tab_scroll(body)
}

fn render_summary_card<'a>(ctx: &TabContext<'a>, model: &CpuTabModel) -> Element<'a, Message> {
    let s = &model.summary;
    let colors = model.colors;

    let mut right_controls = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(6);
    if let Some(ref temp) = s.temp_text {
        right_controls = right_controls.push(status_badge(temp.clone(), colors.temp_badge));
    }
    right_controls = right_controls.push(history_range_toggle(
        s.history_range,
        Message::SetCpuHistoryRange,
    ));

    let header = section_header(
        PulseIcon::Cpu,
        colors.icon,
        fl!("tab-cpu-title"),
        Some(right_controls.into()),
    );

    let mut subtitle = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(
            s.model_display.clone(),
            10.5,
            colors.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref badge) = s.core_badge {
        subtitle = subtitle.push(mono_text(badge.clone(), 10.0, colors.secondary_text));
    }

    let mut hero_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(hero_metric(s.usage_text.clone(), 24.0, colors.usage_text))
        .push(widget::space::horizontal().width(Length::Fill));

    if s.has_max_freq || s.has_avg_freq {
        let freq_col = widget::column::with_capacity(2)
            .align_x(Horizontal::Right)
            .spacing(2)
            .push(render_labeled_freq(
                fl!("tab-cpu-freq-max"),
                &s.max_freq_text,
                s.has_max_freq,
                colors,
            ))
            .push(render_labeled_freq(
                fl!("tab-cpu-freq-avg"),
                &s.avg_freq_text,
                s.has_avg_freq,
                colors,
            ));
        hero_row = hero_row.push(freq_col);
    }

    let sparkline = area_sparkline(
        &s.sparkline_series,
        &s.sparkline_config,
        &ctx.ui_state.caches.cpu_sparkline,
        Length::Fill,
        CPU_TAB_SPARKLINE_HEIGHT_PX,
    );

    let sparkline_footer = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(single_line_text(
            s.sparkline_caption.clone(),
            10.0,
            colors.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    let breakdown_strip = render_breakdown_strip(&s.breakdown, colors.secondary_text);

    let content = widget::column::with_capacity(6)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(subtitle)
        .push(hero_row)
        .push(sparkline)
        .push(sparkline_footer)
        .push(breakdown_strip);

    section_card_with_accent(content, colors.card_accent_border)
}

fn render_labeled_freq<'a>(
    label: impl Into<String>,
    freq_text: &str,
    has_live: bool,
    colors: CpuTabColors,
) -> Element<'a, Message> {
    let value_color = if has_live {
        colors.primary_text
    } else {
        colors.secondary_text
    };
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(5)
        .push(single_line_text(label, 10.0, colors.secondary_text))
        .push(mono_text(freq_text.to_owned(), 11.0, value_color))
        .into()
}

fn render_breakdown_strip<'a>(
    items: &[BreakdownItemModel],
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(items.len())
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill);

    for item in items {
        let cell = widget::column::with_capacity(2)
            .align_x(Horizontal::Center)
            .spacing(1)
            .width(Length::Fill)
            .push(single_line_text(item.label.clone(), 9.5, secondary_color))
            .push(mono_text(item.value_text.clone(), 11.0, item.value_color));

        row = row.push(widget::container(cell).width(Length::FillPortion(1)));
    }

    inset_panel(row, [5, 6]).into()
}

fn render_scheduler_card<'a>(model: &CpuTabModel) -> Element<'a, Message> {
    let colors = model.colors;
    let mut col = widget::column::with_capacity(model.scheduler.rows.len() + 1)
        .spacing(5)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Cpu,
            colors.icon,
            fl!("tab-cpu-section-scheduler"),
            None,
        ));

    for row in &model.scheduler.rows {
        col = col.push(kv_row(
            row.label.clone(),
            row.value.clone(),
            colors.secondary_text,
            row.value_color,
        ));
    }

    section_card(col)
}

fn render_per_core_card<'a>(ctx: &TabContext<'a>, model: &CpuTabModel) -> Element<'a, Message> {
    let pc = &model.per_core;
    let colors = model.colors;

    let right_summary = pc
        .header_summary
        .as_ref()
        .map(|text| mono_text(text.clone(), 10.0, colors.secondary_text));

    let mut col = widget::column::with_capacity(6)
        .spacing(6)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Cpu,
            colors.icon,
            fl!("tab-cpu-section-per-core"),
            right_summary,
        ));

    if pc.cores.is_empty() {
        col = col.push(muted_caption(
            fl!("tab-cpu-sampling-per-core"),
            colors.secondary_text,
        ));
    } else {
        col = col.push(per_core_bar_grid(
            &pc.core_values,
            pc.core_grid_config,
            &ctx.ui_state.caches.cpu_core_bars,
            Length::Fill,
            CPU_TAB_CORE_BARS_HEIGHT_PX,
        ));

        let wide_id_slot = pc.cores.iter().any(|c| c.core_id >= 100);
        col = col.push(render_core_matrix(
            &pc.cores,
            wide_id_slot,
            colors.secondary_text,
        ));
    }

    match pc.thermal_mode {
        CoreThermalMode::InlinePerCore => {}
        CoreThermalMode::DedicatedSubGrid => {
            col = col.push(widget::divider::horizontal::default());
            if let Some(ref caption) = pc.thermal_caption {
                col = col.push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(5)
                        .width(Length::Fill)
                        .push(tinted_icon(PulseIcon::Thermal, colors.icon, 12.0))
                        .push(semibold_text(caption.clone(), 10.5, colors.secondary_text)),
                );
            }
            col = col.push(render_thermal_sub_grid(
                &pc.thermal_tiles,
                pc.thermal_grid_columns,
                colors.secondary_text,
            ));
        }
        CoreThermalMode::PackageFallback => {
            if let Some(ref caption) = pc.thermal_caption {
                col = col.push(muted_caption(caption.clone(), colors.secondary_text));
            }
        }
    }

    section_card(col)
}

fn render_core_matrix<'a>(
    cores: &[CoreCellModel],
    wide_id_slot: bool,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let row_count = cores.len().div_ceil(2);
    let mut matrix = widget::column::with_capacity(row_count)
        .spacing(4)
        .width(Length::Fill);

    for pair in cores.chunks(2) {
        let mut row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill);

        row = row.push(
            widget::container(render_core_cell(&pair[0], wide_id_slot, secondary_color))
                .width(Length::FillPortion(1)),
        );

        if let Some(second) = pair.get(1) {
            row = row.push(
                widget::container(render_core_cell(second, wide_id_slot, secondary_color))
                    .width(Length::FillPortion(1)),
            );
        } else {
            row = row.push(widget::space::horizontal().width(Length::FillPortion(1)));
        }

        matrix = matrix.push(row);
    }

    matrix.into()
}

fn render_core_cell<'a>(
    cell: &CoreCellModel,
    wide_id_slot: bool,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let id_width = if wide_id_slot { 34.0 } else { 26.0 };
    let id_el = widget::container(mono_text(cell.core_label.clone(), 10.5, secondary_color))
        .width(Length::Fixed(id_width));

    let row: Element<'a, Message> = if cell.online {
        let usage_el =
            widget::container(mono_text(cell.usage_text.clone(), 10.5, cell.usage_color))
                .width(Length::Fixed(31.0))
                .align_x(Horizontal::Right);

        let mut r = widget::row::with_capacity(5)
            .align_y(Alignment::Center)
            .spacing(4)
            .width(Length::Fill)
            .push(id_el)
            .push(usage_el)
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(cell.freq_text.clone(), 10.5, cell.freq_color));

        if let Some(ref temp_text) = cell.inline_temp_text {
            let temp_el =
                widget::container(mono_text(temp_text.clone(), 10.5, cell.inline_temp_color))
                    .width(Length::Fixed(35.0))
                    .align_x(Horizontal::Right);
            r = r.push(temp_el);
        }

        r.into()
    } else {
        widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(4)
            .width(Length::Fill)
            .push(id_el)
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(
                fl!("tab-cpu-core-offline"),
                10.0,
                secondary_color,
            ))
            .into()
    };

    inset_panel(row, [3, 6]).into()
}

fn render_thermal_sub_grid<'a>(
    tiles: &[CoreThermalTileModel],
    columns: usize,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let cols = columns.clamp(1, 3);
    let row_count = tiles.len().div_ceil(cols);
    let mut grid = widget::column::with_capacity(row_count)
        .spacing(4)
        .width(Length::Fill);

    for chunk in tiles.chunks(cols) {
        let mut row = widget::row::with_capacity(cols)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill);

        for tile in chunk {
            let tile_row = widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .spacing(4)
                .width(Length::Fill)
                .push(single_line_text(tile.label.clone(), 10.0, secondary_color))
                .push(widget::space::horizontal().width(Length::Fill))
                .push(mono_text(tile.temp_text.clone(), 10.5, tile.temp_color));

            let tile_box = widget::container(tile_row)
                .padding(Padding::from([3, 6]))
                .width(Length::FillPortion(1))
                .class(inset_surface_class());

            row = row.push(tile_box);
        }

        for _ in chunk.len()..cols {
            row = row.push(widget::space::horizontal().width(Length::FillPortion(1)));
        }

        grid = grid.push(row);
    }

    grid.into()
}

fn render_processes_section<'a>(ctx: &TabContext<'a>, model: &CpuTabModel) -> Element<'a, Message> {
    let colors = model.colors;

    match &model.processes {
        TopProcessesSection::FlatpakRestricted => {
            let detail = fl!("tab-cpu-flatpak-process-detail");
            flatpak_banner(Some(detail.as_str()), &ctx.resolver, ctx.config)
        }
        TopProcessesSection::Sampling => {
            let col = widget::column::with_capacity(2)
                .spacing(6)
                .width(Length::Fill)
                .push(section_header(
                    PulseIcon::Cpu,
                    colors.icon,
                    fl!("tab-cpu-section-top-processes"),
                    None,
                ))
                .push(muted_caption(
                    fl!("tab-cpu-sampling-processes"),
                    colors.secondary_text,
                ));
            section_card(col)
        }
        TopProcessesSection::Processes(rows) => render_processes_list_card(rows, colors),
    }
}

fn render_processes_list_card<'a>(
    rows: &[TopProcessRowModel],
    colors: CpuTabColors,
) -> Element<'a, Message> {
    let count_tag = mono_text(
        fl!("tab-cpu-top-count", count = rows.len().to_string()),
        10.0,
        colors.secondary_text,
    );

    let col_header = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(
            fl!("tab-cpu-col-process"),
            9.5,
            colors.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(single_line_text(
            fl!("tab-cpu-col-pid-threads-state"),
            9.5,
            colors.secondary_text,
        ))
        .push(
            widget::container(single_line_text(
                fl!("tab-cpu-col-cpu"),
                9.5,
                colors.secondary_text,
            ))
            .width(Length::Fixed(48.0))
            .align_x(Horizontal::Right),
        );

    let mut col = widget::column::with_capacity(rows.len() + 3)
        .spacing(4)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Cpu,
            colors.icon,
            fl!("tab-cpu-section-top-processes"),
            Some(count_tag),
        ))
        .push(col_header)
        .push(widget::divider::horizontal::default());

    for proc_row in rows {
        let r = widget::row::with_capacity(4)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(semibold_text(
                proc_row.name_display.clone(),
                11.0,
                colors.primary_text,
            ))
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(
                proc_row.meta_text.clone(),
                10.0,
                colors.secondary_text,
            ))
            .push(
                widget::container(mono_text(
                    proc_row.cpu_text.clone(),
                    11.0,
                    proc_row.cpu_color,
                ))
                .width(Length::Fixed(48.0))
                .align_x(Horizontal::Right)
                .align_y(Vertical::Center),
            );
        col = col.push(r);
    }

    section_card(col)
}

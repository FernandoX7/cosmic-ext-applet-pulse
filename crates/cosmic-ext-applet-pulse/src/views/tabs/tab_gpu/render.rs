// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! COSMIC Frosted-Glass view renderers for `TabId::Gpu`.

use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};
use pulse_config::Rgba8;

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::tabs::{
    TabContext, empty_state_card, filter_pill_button, kv_row, mono_text, section_card,
    section_card_with_accent, section_header, tab_scroll,
};
use crate::widgets::charts::{ThinProgressBarConfig, area_sparkline, thin_progress_bar};
use crate::widgets::primitives::{hero_metric, inline_ratio_bar, single_line_text, stat_cell};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

use super::{
    ActiveDrmModel, ActiveNvidiaModel, FdinfoEngineRow, FdinfoState, GpuDetailBody,
    GpuSelectorItem, GpuTabModel, SleepingGpuModel, VramBreakdownModel,
};

pub(super) fn render_gpu_tab<'a>(ctx: &TabContext<'a>, model: GpuTabModel) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(6)
        .spacing(8)
        .width(Length::Fill);

    if model.selectors.len() > 1 {
        col = col.push(render_gpu_selector_strip(&model.selectors));
    }

    match model.body {
        GpuDetailBody::Empty {
            icon_color,
            secondary_text,
        } => {
            col = col.push(empty_state_card(
                PulseIcon::Gpu,
                icon_color,
                fl!("tab-gpu-empty-title"),
                fl!("tab-gpu-empty-subtitle"),
                secondary_text,
            ));
        }
        GpuDetailBody::Sleeping(sleeping) => {
            col = col.push(render_sleeping_gpu_card(&sleeping));
        }
        GpuDetailBody::ActiveNvidia(nv) => {
            col = col.push(render_nvidia_hero_card(&nv, ctx));
            if let Some(ref vram) = nv.vram {
                col = col.push(render_vram_card(
                    vram,
                    nv.icon_color,
                    nv.primary_text,
                    nv.secondary_text,
                    &ctx.ui_state.caches.gpu_vram_bar,
                ));
            }
            col = col.push(render_nvidia_power_card(&nv, ctx));
            if let Some(clocks_card) = render_nvidia_clocks_pcie_card(&nv) {
                col = col.push(clocks_card);
            }
        }
        GpuDetailBody::ActiveDrm(drm) => {
            col = col.push(render_drm_hero_card(&drm, ctx));
            if let Some(ref vram) = drm.vram {
                col = col.push(render_vram_card(
                    vram,
                    drm.icon_color,
                    drm.primary_text,
                    drm.secondary_text,
                    &ctx.ui_state.caches.gpu_vram_bar,
                ));
            }
            col = col.push(render_drm_clocks_card(&drm));
            col = col.push(render_drm_fdinfo_card(&drm, ctx));
        }
    }

    tab_scroll(col)
}

fn render_gpu_selector_strip<'a>(items: &[GpuSelectorItem]) -> Element<'a, Message> {
    let pills: Vec<Element<'a, Message>> = items
        .iter()
        .map(|item| {
            filter_pill_button(
                item.label.clone(),
                item.selected,
                item.a11y_description.clone(),
                Message::SelectGpu(item.key.clone()),
            )
        })
        .collect();

    widget::flex_row(pills)
        .column_spacing(6)
        .row_spacing(6)
        .width(Length::Fill)
        .into()
}

fn render_sleeping_gpu_card<'a>(model: &SleepingGpuModel) -> Element<'a, Message> {
    let badge = status_badge(model.badge_label.clone(), model.badge_color);
    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        model.title.clone(),
        Some(badge),
    );

    let status_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(hero_metric(
            model.status_headline.clone(),
            18.0,
            model.badge_color,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            model.status_code.clone(),
            11.5,
            model.secondary_text,
        ));

    let note = muted_caption(model.explanation.clone(), model.secondary_text);

    let mut col = widget::column::with_capacity(4 + model.identity_rows.len())
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(status_row)
        .push(note);

    if !model.identity_rows.is_empty() {
        col = col.push(widget::divider::horizontal::default());
        for (label, value) in &model.identity_rows {
            col = col.push(kv_row(
                label.clone(),
                value.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
    }

    section_card_with_accent(col, model.accent_border)
}

fn render_nvidia_hero_card<'a>(
    model: &ActiveNvidiaModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    let mut badges = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(4);
    if let Some((ref p_label, p_color)) = model.pstate_badge {
        badges = badges.push(status_badge(p_label.clone(), p_color));
    }
    if let Some((ref t_label, t_color)) = model.temp_badge {
        badges = badges.push(status_badge(t_label.clone(), t_color));
    }
    let right_badges =
        (model.pstate_badge.is_some() || model.temp_badge.is_some()).then(|| Element::from(badges));

    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        model.title.clone(),
        right_badges,
    );

    let mut hero_row = widget::row::with_capacity(4)
        .align_y(Alignment::End)
        .spacing(6)
        .width(Length::Fill)
        .push(hero_metric(model.util_text.clone(), 24.0, model.util_color))
        .push(single_line_text(
            fl!("tab-gpu-hero-core"),
            11.0,
            model.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref mem_inline) = model.memory_util_inline {
        hero_row = hero_row.push(mono_text(mem_inline.clone(), 11.5, model.secondary_text));
    }

    let mut content = widget::column::with_capacity(5)
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    if !model.metadata_subtitle.is_empty() {
        content = content.push(single_line_text(
            model.metadata_subtitle.clone(),
            10.5,
            model.secondary_text,
        ));
    }

    content = content.push(hero_row);

    if let Some(ref throttle) = model.throttle {
        let throttle_row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(status_badge(fl!("tab-gpu-badge-throttled"), throttle.color))
            .push(
                widget::text::caption(throttle.summary.clone())
                    .size(10.5)
                    .font(font::semibold())
                    .class(theme::Text::Color(rgba8_to_color(throttle.color))),
            );
        content = content.push(throttle_row);
    }

    if let Some((ref series, ref cfg)) = model.sparkline {
        content = content.push(area_sparkline(
            series,
            cfg,
            &ctx.ui_state.caches.gpu_sparkline,
            Length::Fill,
            42.0,
        ));
    }

    section_card_with_accent(content, model.accent_border)
}

fn render_nvidia_power_card<'a>(
    model: &ActiveNvidiaModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    let power = &model.power;
    let icon_color = power
        .bar
        .as_ref()
        .map_or(model.icon_color, |b| b.fill_color);
    let header = section_header(
        PulseIcon::Thermal,
        icon_color,
        fl!("tab-gpu-section-power-cooling"),
        Some(mono_text(
            power.summary_right.clone(),
            11.5,
            model.primary_text,
        )),
    );

    let mut content = widget::column::with_capacity(7)
        .spacing(5)
        .width(Length::Fill)
        .push(header);

    if let Some(ref bar) = power.bar {
        content = content.push(thin_progress_bar(
            ThinProgressBarConfig::simple(bar.ratio, bar.fill_color, bar.track_color),
            &ctx.ui_state.caches.gpu_power_bar,
            Length::Fill,
            6.0,
        ));
    }

    if let Some(ref note) = power.unavailable_note {
        content = content.push(muted_caption(note.clone(), model.secondary_text));
    }

    content = content.push(kv_row(
        fl!("tab-gpu-label-power-draw"),
        power.draw_text.clone(),
        model.secondary_text,
        model.primary_text,
    ));

    if let Some(ref limit) = power.limit_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-power-limit"),
            limit.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    content = content.push(kv_row(
        fl!("tab-gpu-label-die-temp"),
        power.die_temp_text.clone(),
        model.secondary_text,
        model.primary_text,
    ));

    if let Some(ref hotspot) = power.hotspot_temp_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-hotspot-temp"),
            hotspot.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    if let Some(ref fan) = power.fan_speed_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-fan-speed"),
            fan.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    section_card(content)
}

fn render_nvidia_clocks_pcie_card<'a>(model: &ActiveNvidiaModel) -> Option<Element<'a, Message>> {
    let has_clocks = model.graphics_clock_text.is_some()
        || model.memory_clock_text.is_some()
        || model.sm_clock_text.is_some();
    let has_pcie = model.pcie_tx_text.is_some() || model.pcie_rx_text.is_some();
    let has_media = model.encoder_util_text.is_some() || model.decoder_util_text.is_some();

    if !has_clocks && !has_pcie && !has_media {
        return None;
    }

    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        fl!("tab-gpu-section-clocks-pcie-media"),
        None,
    );

    let mut content = widget::column::with_capacity(11)
        .spacing(5)
        .width(Length::Fill)
        .push(header);

    let mut has_prev_group = false;

    if has_clocks {
        if let Some(ref gfx) = model.graphics_clock_text {
            content = content.push(kv_row(
                fl!("tab-gpu-label-graphics-clock"),
                gfx.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
        if let Some(ref mem) = model.memory_clock_text {
            content = content.push(kv_row(
                fl!("tab-gpu-label-memory-clock"),
                mem.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
        if let Some(ref sm) = model.sm_clock_text {
            content = content.push(kv_row(
                fl!("tab-gpu-label-sm-clock"),
                sm.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
        has_prev_group = true;
    }

    if has_pcie {
        if has_prev_group {
            content = content.push(widget::divider::horizontal::default());
        }
        if let Some(ref tx) = model.pcie_tx_text {
            content = content.push(kv_row(
                fl!("tab-gpu-label-pcie-tx"),
                tx.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
        if let Some(ref rx) = model.pcie_rx_text {
            content = content.push(kv_row(
                fl!("tab-gpu-label-pcie-rx"),
                rx.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
        has_prev_group = true;
    }

    if has_media {
        if has_prev_group {
            content = content.push(widget::divider::horizontal::default());
        }
        if let Some(ref enc) = model.encoder_util_text {
            content = content.push(kv_row(
                fl!("tab-gpu-label-encoder-nvenc"),
                enc.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
        if let Some(ref dec) = model.decoder_util_text {
            content = content.push(kv_row(
                fl!("tab-gpu-label-decoder-nvdec"),
                dec.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
    }

    Some(section_card(content))
}

fn render_vram_card<'a>(
    vram: &VramBreakdownModel,
    icon_color: Rgba8,
    primary_text: Rgba8,
    secondary_text: Rgba8,
    cache: &'a cosmic::iced::widget::canvas::Cache,
) -> Element<'a, Message> {
    let header = section_header(
        PulseIcon::Memory,
        icon_color,
        vram.title.clone(),
        Some(mono_text(
            vram.bar.summary_right.clone(),
            11.5,
            primary_text,
        )),
    );

    let stats_row = widget::row::with_capacity(3)
        .spacing(8)
        .width(Length::Fill)
        .push(stat_cell(
            fl!("tab-gpu-vram-used"),
            &vram.used_text,
            secondary_text,
            primary_text,
        ))
        .push(stat_cell(
            fl!("tab-gpu-vram-free"),
            &vram.free_text,
            secondary_text,
            primary_text,
        ))
        .push(stat_cell(
            fl!("tab-gpu-vram-total"),
            &vram.total_text,
            secondary_text,
            primary_text,
        ));

    let mut content = widget::column::with_capacity(5)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(thin_progress_bar(
            ThinProgressBarConfig::simple(
                vram.bar.ratio,
                vram.bar.fill_color,
                vram.bar.track_color,
            ),
            cache,
            Length::Fill,
            6.0,
        ))
        .push(stats_row);

    if let Some(ref mem_util) = vram.memory_util_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-memory-controller"),
            mem_util.clone(),
            secondary_text,
            primary_text,
        ));
    }

    if let Some(ref gtt) = vram.gtt_summary {
        content = content.push(kv_row(
            fl!("tab-gpu-label-gtt-memory"),
            gtt.clone(),
            secondary_text,
            primary_text,
        ));
    }

    section_card(content)
}

fn render_drm_hero_card<'a>(model: &ActiveDrmModel, ctx: &TabContext<'a>) -> Element<'a, Message> {
    let mut badges = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(4);
    if let Some((ref drv_label, drv_color)) = model.driver_badge {
        badges = badges.push(status_badge(drv_label.clone(), drv_color));
    }
    if let Some((ref temp_label, temp_color)) = model.temp_badge {
        badges = badges.push(status_badge(temp_label.clone(), temp_color));
    }

    let right_accessory =
        (model.driver_badge.is_some() || model.temp_badge.is_some()).then(|| Element::from(badges));

    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        model.title.clone(),
        right_accessory,
    );

    let mut hero_row = widget::row::with_capacity(4)
        .align_y(Alignment::End)
        .spacing(6)
        .width(Length::Fill)
        .push(hero_metric(
            model.hero_value.clone(),
            24.0,
            model.hero_color,
        ))
        .push(single_line_text(
            model.hero_label.clone(),
            11.0,
            model.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref secondary) = model.hero_secondary {
        hero_row = hero_row.push(mono_text(secondary.clone(), 11.5, model.secondary_text));
    }

    let mut content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    if !model.metadata_subtitle.is_empty() {
        content = content.push(single_line_text(
            model.metadata_subtitle.clone(),
            10.5,
            model.secondary_text,
        ));
    }

    content = content.push(hero_row);

    if let Some((ref series, ref cfg)) = model.sparkline {
        content = content.push(area_sparkline(
            series,
            cfg,
            &ctx.ui_state.caches.gpu_sparkline,
            Length::Fill,
            40.0,
        ));
    }

    section_card_with_accent(content, model.accent_border)
}

fn render_drm_clocks_card<'a>(model: &ActiveDrmModel) -> Element<'a, Message> {
    let header = section_header(
        PulseIcon::Thermal,
        model.icon_color,
        fl!("tab-gpu-section-clocks-device"),
        None,
    );

    let mut content = widget::column::with_capacity(
        3 + model.clock_rows.len() + model.sensor_rows.len() + model.metadata_rows.len(),
    )
    .spacing(5)
    .width(Length::Fill)
    .push(header);

    let mut has_prev_group = !model.clock_rows.is_empty();
    for (label, value) in &model.clock_rows {
        content = content.push(kv_row(
            label.clone(),
            value.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    if !model.sensor_rows.is_empty() {
        if has_prev_group {
            content = content.push(widget::divider::horizontal::default());
        }
        for (label, value) in &model.sensor_rows {
            content = content.push(kv_row(
                label.clone(),
                value.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
        has_prev_group = true;
    }

    if !model.metadata_rows.is_empty() {
        if has_prev_group {
            content = content.push(widget::divider::horizontal::default());
        }
        for (label, value) in &model.metadata_rows {
            content = content.push(kv_row(
                label.clone(),
                value.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
    }

    section_card(content)
}

fn render_drm_fdinfo_card<'a>(
    model: &ActiveDrmModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    // Hide the opt-in toggle when isolated inside Flatpak (where `/proc/<pid>/fdinfo`
    // cannot observe host processes) so users are never shown an interactive dead switch.
    let right_accessory =
        (!matches!(model.fdinfo_state, FdinfoState::FlatpakIsolated)).then(|| {
            let toggle_label = if model.fdinfo_enabled {
                fl!("tab-gpu-fdinfo-on")
            } else {
                fl!("tab-gpu-fdinfo-off")
            };
            let toggle_desc = if model.fdinfo_enabled {
                fl!("tab-gpu-fdinfo-disable-desc")
            } else {
                fl!("tab-gpu-fdinfo-enable-desc")
            };
            filter_pill_button(
                toggle_label,
                model.fdinfo_enabled,
                toggle_desc,
                Message::ToggleGpuFdinfo(!model.fdinfo_enabled),
            )
        });

    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        fl!("tab-gpu-section-fdinfo"),
        right_accessory,
    );

    let mut content = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    match &model.fdinfo_state {
        FdinfoState::FlatpakIsolated => {
            let detail = fl!("tab-gpu-flatpak-fdinfo-detail");
            content = content.push(flatpak_banner(
                Some(detail.as_str()),
                &ctx.resolver,
                ctx.config,
            ));
        }
        FdinfoState::DisabledOptIn => {
            content = content.push(muted_caption(
                fl!("tab-gpu-fdinfo-disabled-note"),
                model.secondary_text,
            ));
        }
        FdinfoState::EnabledIdle => {
            content = content.push(muted_caption(
                fl!("tab-gpu-fdinfo-idle"),
                model.secondary_text,
            ));
        }
        FdinfoState::EnabledEngines(engines) => {
            let mut rows = widget::column::with_capacity(engines.len())
                .spacing(6)
                .width(Length::Fill);
            for engine in engines {
                rows = rows.push(render_fdinfo_engine_row(
                    engine,
                    model.primary_text,
                    model.secondary_text,
                ));
            }
            content = content.push(rows);
        }
    }

    section_card(content)
}

fn render_fdinfo_engine_row<'a>(
    engine: &FdinfoEngineRow,
    primary_text: Rgba8,
    secondary_text: Rgba8,
) -> Element<'a, Message> {
    let top = kv_row(
        engine.label.clone(),
        engine.busy_text.clone(),
        secondary_text,
        primary_text,
    );
    let bar = inline_ratio_bar(
        (engine.busy_percent / 100.0).clamp(0.0, 1.0),
        engine.fill_color,
        secondary_text,
        5.0,
        true,
    );

    widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(top)
        .push(bar)
        .into()
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Frosted-Glass COSMIC widget rendering for the Network detail tab.

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::settings::SettingsMessage;
use crate::views::tabs::{
    TabContext, empty_state_card, filter_pill_button, kv_row, mono_text, section_card,
    section_header, tab_scroll,
};
use crate::widgets::charts::{AreaSparklineConfig, area_sparkline};
use crate::widgets::primitives::{inline_ratio_bar, inset_panel, semibold_text, single_line_text};
use crate::widgets::{BENTO_GRID_GAP, muted_caption, rgba8_to_color, status_badge, tinted_icon};

use super::model::{
    FilterBarModel, NetTabBody, NetTabColors, NetTabModel, NicCardModel, NicCategory, NicLinkBadge,
    WifiDetailsModel,
};

/// Logical pixel height of each per-NIC dual-series RX/TX sparkline.
const NIC_SPARKLINE_HEIGHT_PX: f32 = 30.0;

/// Logical pixel height of the Wi-Fi horizontal signal strength bar.
const WIFI_SIGNAL_BAR_HEIGHT_PX: f32 = 5.0;

pub(super) fn render_net_tab<'a>(
    ctx: &TabContext<'a>,
    model: &NetTabModel,
) -> Element<'a, Message> {
    if let NetTabBody::EmptyNoInterfaces { title, subtitle } = &model.body {
        return tab_scroll(empty_state_card(
            PulseIcon::Network,
            model.colors.module.icon,
            title.clone(),
            subtitle.clone(),
            model.colors.module.secondary_text,
        ));
    }

    let capacity = match &model.body {
        NetTabBody::Interfaces(cards) => cards.len().saturating_add(1),
        NetTabBody::EmptyFilteredOut { .. } | NetTabBody::EmptyNoInterfaces { .. } => 2,
    };

    let mut col = widget::column::with_capacity(capacity)
        .spacing(BENTO_GRID_GAP)
        .width(Length::Fill)
        .push(render_aggregate_filter_card(
            &model.filter_bar,
            &model.colors,
        ));

    match &model.body {
        NetTabBody::Interfaces(cards) => {
            for card in cards {
                col = col.push(render_nic_card(ctx, card, &model.colors));
            }
        }
        NetTabBody::EmptyFilteredOut { title, subtitle } => {
            col = col.push(empty_state_card(
                PulseIcon::Network,
                model.colors.module.icon,
                title.clone(),
                subtitle.clone(),
                model.colors.module.secondary_text,
            ));
        }
        NetTabBody::EmptyNoInterfaces { .. } => {}
    }

    tab_scroll(col)
}

fn render_aggregate_filter_card<'a>(
    bar: &FilterBarModel,
    colors: &NetTabColors,
) -> Element<'a, Message> {
    let agg_rates = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(mono_text(bar.aggregate_rx_text.clone(), 11.5, colors.rx))
        .push(mono_text(bar.aggregate_tx_text.clone(), 11.5, colors.tx));

    let header = section_header(
        PulseIcon::Network,
        colors.module.icon,
        fl!("tab-net-section-network"),
        Some(agg_rates.into()),
    );

    let show_virtual_pill = bar.virtual_count > 0 || bar.show_virtual_nics;
    let show_vpn_pill = bar.vpn_count > 0 || bar.show_vpn_nics;
    let show_filter_row = show_virtual_pill || show_vpn_pill || bar.visible_count < bar.total_count;

    let mut content = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(muted_caption(
            bar.summary_caption.clone(),
            colors.module.secondary_text,
        ));

    if show_filter_row {
        let mut filter_row = widget::row::with_capacity(4)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill);

        if show_virtual_pill {
            filter_row = filter_row.push(filter_pill_button(
                bar.virtual_pill_label.clone(),
                bar.show_virtual_nics,
                bar.virtual_pill_a11y.clone(),
                Message::Settings(SettingsMessage::ToggleShowVirtualNics(
                    !bar.show_virtual_nics,
                )),
            ));
        }
        if show_vpn_pill {
            filter_row = filter_row.push(filter_pill_button(
                bar.vpn_pill_label.clone(),
                bar.show_vpn_nics,
                bar.vpn_pill_a11y.clone(),
                Message::Settings(SettingsMessage::ToggleShowVpnNics(!bar.show_vpn_nics)),
            ));
        }
        filter_row = filter_row
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(
                format!("{}/{}", bar.visible_count, bar.total_count),
                10.0,
                colors.module.secondary_text,
            ));

        content = content.push(filter_row);
    }

    section_card(content)
}

fn render_nic_card_header<'a>(card: &NicCardModel, colors: &NetTabColors) -> Element<'a, Message> {
    let nic_icon_color = match (card.category, card.link_badge) {
        (NicCategory::Physical, NicLinkBadge::Up) => colors.module.icon,
        (NicCategory::Vpn, NicLinkBadge::Up | NicLinkBadge::Unknown) => colors.accent,
        _ => colors.module.secondary_text,
    };

    let mut header_row = widget::row::with_capacity(6)
        .align_y(Alignment::Center)
        .spacing(5)
        .width(Length::Fill)
        .push(tinted_icon(PulseIcon::Network, nic_icon_color, 13.0))
        .push(semibold_text(
            card.display_name.clone(),
            12.0,
            colors.module.primary_text,
        ))
        .push(single_line_text(
            card.kind_driver_tag.clone(),
            10.5,
            colors.module.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref speed) = card.speed_badge {
        let speed_color = if card.link_badge == NicLinkBadge::Up {
            colors.module.icon
        } else {
            colors.module.secondary_text
        };
        header_row = header_row.push(status_badge(speed.clone(), speed_color));
    }

    header_row
        .push(status_badge(
            card.link_badge.label(),
            card.link_badge.color(colors),
        ))
        .into()
}

#[allow(clippy::too_many_lines)]
fn render_nic_card<'a>(
    ctx: &TabContext<'a>,
    card: &NicCardModel,
    colors: &NetTabColors,
) -> Element<'a, Message> {
    let header_row = render_nic_card_header(card, colors);

    if card.is_collapsed_offline {
        let mut compact = widget::column::with_capacity(3)
            .spacing(4)
            .width(Length::Fill)
            .push(header_row);
        if let Some(ref boot_text) = card.boot_totals_text {
            compact = compact.push(kv_row(
                fl!("tab-net-label-since-boot"),
                boot_text.clone(),
                colors.module.secondary_text,
                colors.module.secondary_text,
            ));
        }
        if let Some(ref err) = card.errors_drops {
            let err_color = if err.is_critical {
                colors.module.critical
            } else {
                colors.module.warn
            };
            compact = compact.push(kv_row(
                err.label.clone(),
                err.summary_text.clone(),
                colors.module.secondary_text,
                err_color,
            ));
        }
        return section_card(compact);
    }

    let mut rate_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(10)
        .width(Length::Fill)
        .push(mono_text(card.rx_rate_text.clone(), 12.0, colors.rx))
        .push(mono_text(card.tx_rate_text.clone(), 12.0, colors.tx))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref spark) = card.sparkline {
        rate_row = rate_row.push(mono_text(
            fl!(
                "tab-net-sparkline-max",
                ceiling = spark.ceiling_text.as_str()
            ),
            10.0,
            colors.module.secondary_text,
        ));
    }

    let mut col = widget::column::with_capacity(7)
        .spacing(5)
        .width(Length::Fill)
        .push(header_row)
        .push(rate_row);

    if let Some(ref spark) = card.sparkline {
        let mut spark_cfg = AreaSparklineConfig::from_module_colors(colors.module);
        spark_cfg.stroke = colors.rx;
        spark_cfg.stroke_width = 1.5;
        spark_cfg.show_midline = true;
        spark_cfg.highlight_latest_dot = true;
        spark_cfg.secondary = Some((spark.tx_series, colors.tx));

        col = col.push(area_sparkline(
            &spark.rx_series,
            &spark_cfg,
            &ctx.ui_state.caches.net_nic_sparklines[spark.cache_index],
            Length::Fill,
            NIC_SPARKLINE_HEIGHT_PX,
        ));
    }

    let session_value_color = if card.session_rx_bytes > 0 || card.session_tx_bytes > 0 {
        colors.module.primary_text
    } else {
        colors.module.secondary_text
    };
    col = col.push(kv_row(
        fl!("tab-net-label-session"),
        card.session_totals_text.clone(),
        colors.module.secondary_text,
        session_value_color,
    ));

    if let Some(ref boot_text) = card.boot_totals_text {
        col = col.push(kv_row(
            fl!("tab-net-label-since-boot"),
            boot_text.clone(),
            colors.module.secondary_text,
            colors.module.secondary_text,
        ));
    }

    if let Some(ref err) = card.errors_drops {
        let err_color = if err.is_critical {
            colors.module.critical
        } else {
            colors.module.warn
        };
        col = col.push(kv_row(
            err.label.clone(),
            err.summary_text.clone(),
            colors.module.secondary_text,
            err_color,
        ));
    }

    if let Some(ref wifi) = card.wifi {
        col = col.push(render_wifi_details_block(wifi, colors));
    }

    section_card(col)
}

fn render_wifi_details_block<'a>(
    wifi: &WifiDetailsModel,
    colors: &NetTabColors,
) -> Element<'a, Message> {
    let ssid_color = if wifi.is_connected {
        colors.module.primary_text
    } else {
        colors.module.secondary_text
    };

    let mut top_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(
            fl!("tab-net-kind-wifi"),
            10.0,
            colors.module.secondary_text,
        ))
        .push(
            widget::text::caption(wifi.ssid_display.clone())
                .font(if wifi.is_connected {
                    font::semibold()
                } else {
                    font::default()
                })
                .size(11.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(ssid_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(pct) = wifi.signal_percent {
        let pct_color = wifi
            .signal_tier
            .map_or(colors.module.primary_text, |t| t.color(colors));
        top_row = top_row.push(mono_text(format!("{pct}%"), 11.0, pct_color));
    }
    if let Some(ref dbm) = wifi.signal_dbm_text {
        top_row = top_row.push(mono_text(dbm.clone(), 10.0, colors.module.secondary_text));
    }

    let mut block = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(top_row);

    if let Some(pct) = wifi.signal_percent {
        let fill_color = wifi
            .signal_tier
            .map_or(colors.ok, |tier| tier.color(colors));
        block = block.push(inline_ratio_bar(
            f32::from(pct.min(100)) / 100.0,
            fill_color,
            colors.module.secondary_text,
            WIFI_SIGNAL_BAR_HEIGHT_PX,
            false,
        ));
    }

    if wifi.band_freq_text.is_some() || wifi.bitrate_text.is_some() {
        let mut radio_row = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill);

        if let Some(ref band_freq) = wifi.band_freq_text {
            radio_row = radio_row.push(mono_text(
                band_freq.clone(),
                10.0,
                colors.module.secondary_text,
            ));
        }

        radio_row = radio_row.push(widget::space::horizontal().width(Length::Fill));

        if let Some(ref bitrate) = wifi.bitrate_text {
            radio_row =
                radio_row.push(mono_text(bitrate.clone(), 10.0, colors.module.primary_text));
        }

        block = block.push(radio_row);
    }

    inset_panel(block, [6, 8]).into()
}

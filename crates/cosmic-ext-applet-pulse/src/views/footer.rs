// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Popover footer bar with a live no-wobble physical network `↓ / ↑` strip,
//! Customize Top Bar shortcut, and external System Monitor launcher.

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    ColorResolver, ColorSpec, NetUnit, PresetSwatch, PulseConfig, Rgba8, SizeStandard, TabId,
    ThemeContext,
};
use pulse_telemetry::{LinkState, SystemSnapshot};

use crate::applet::Message;
use crate::fl;
use crate::format::{PanelStr, fmt_net_rate};
use crate::icons::PulseIcon;
use crate::widgets::{rgba8_to_color, tinted_icon};

/// Decimal precision used for compact live network rates in the popover footer.
const FOOTER_NET_DECIMALS: u8 = 1;

/// Read-only view properties passed from `popup::view_popup` to [`view`].
#[derive(Debug)]
pub(crate) struct FooterProps<'a> {
    pub(crate) config: &'a PulseConfig,
    pub(crate) snapshot: Option<&'a SystemSnapshot>,
    pub(crate) theme_ctx: ThemeContext,
    pub(crate) active_tab: TabId,
    pub(crate) paused: bool,
}

/// Renders the Pulse popover footer bar inside the `416 px` inner popover width.
#[allow(clippy::too_many_lines)]
pub(crate) fn view<'a>(props: &FooterProps<'a>) -> Element<'a, Message> {
    let _ = props.paused;

    let resolver = ColorResolver::from_theme_config(props.theme_ctx, &props.config.theme);
    let rx_color = resolve_guarded_swatch(&resolver, props.config, PresetSwatch::NetworkDown);
    let tx_color = resolve_guarded_swatch(&resolver, props.config, PresetSwatch::NetworkUp);
    let muted_color = resolve_guarded_swatch(&resolver, props.config, PresetSwatch::SecondaryText);

    let net_rates = aggregate_visible_physical_net_rates(props.snapshot, props.config);
    let offline = is_physical_network_offline(props.snapshot, props.config, net_rates);

    let net_strip_content: Element<'a, Message> = if offline {
        widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(5)
            .push(tinted_icon(PulseIcon::Network, muted_color, 12.0))
            .push(
                widget::text::caption(fl!("footer-net-offline"))
                    .size(10.5)
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(muted_color))),
            )
            .into()
    } else {
        let (rx_str, tx_str) = format_net_rates_pair(
            net_rates,
            props.config.units.net,
            props.config.units.size_standard,
        );
        let slot_w =
            net_rate_slot_width_px(props.config.units.net, props.config.units.size_standard);

        let net_icon = tinted_icon(PulseIcon::Network, rx_color, 12.0);
        let rx_cell = widget::container(
            widget::text::caption(rx_str.as_str().to_owned())
                .font(font::mono())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(rx_color))),
        )
        .width(Length::Fixed(slot_w))
        .align_x(Horizontal::Left);

        let tx_cell = widget::container(
            widget::text::caption(tx_str.as_str().to_owned())
                .font(font::mono())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(tx_color))),
        )
        .width(Length::Fixed(slot_w))
        .align_x(Horizontal::Left);

        widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(4)
            .push(net_icon)
            .push(rx_cell)
            .push(tx_cell)
            .into()
    };

    let net_strip = widget::button::custom(net_strip_content)
        .name(fl!("header-tab-net"))
        .description(fl!("footer-net-strip-desc"))
        .on_press(Message::SelectTab(TabId::Network))
        .padding(Padding::from([3, 4]))
        .class(footer_net_button_class());

    let (primary_label, primary_desc, primary_msg) = if props.active_tab == TabId::Settings {
        (
            fl!("header-tab-overview"),
            fl!("footer-back-overview-desc"),
            Message::SelectTab(TabId::Overview),
        )
    } else {
        (
            fl!("footer-customize-top-bar"),
            fl!("footer-customize-top-bar-desc"),
            Message::OpenCustomizeTopBar,
        )
    };
    let customize_btn = widget::button::custom(
        widget::text::caption(primary_label.clone())
            .size(11.0)
            .font(font::default())
            .wrapping(Wrapping::None),
    )
    .name(primary_label)
    .description(primary_desc)
    .on_press(primary_msg)
    .padding(Padding::from([5, 7]))
    .class(footer_action_button_class());

    let monitor_label = fl!("footer-system-monitor");
    let custom_cmd = props.config.effective_system_monitor_command();
    let monitor_desc = if custom_cmd == "cosmic-monitor" {
        fl!("footer-system-monitor-desc")
    } else {
        fl!("footer-system-monitor-custom-desc", cmd = custom_cmd)
    };
    let monitor_btn = widget::button::custom(
        widget::text::caption(monitor_label.clone())
            .size(11.0)
            .font(font::default())
            .wrapping(Wrapping::None),
    )
    .name(monitor_label)
    .description(monitor_desc)
    .on_press(Message::LaunchSystemMonitor)
    .padding(Padding::from([5, 7]))
    .class(footer_action_button_class());

    let actions = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(6)
        .push(customize_btn)
        .push(monitor_btn);

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(net_strip)
        .push(widget::space::horizontal().width(Length::Fill))
        .push(actions)
        .into()
}

/// Aggregates receive and transmit throughput (bytes/sec) across all non-virtual, non-hidden
/// physical NICs.
pub(crate) fn aggregate_visible_physical_net_rates(
    snapshot: Option<&SystemSnapshot>,
    config: &PulseConfig,
) -> Option<(f64, f64)> {
    let net = &snapshot?.network;
    if net.interfaces.is_empty() {
        return Some((
            sanitize_rate(net.total_rx_bytes_per_sec),
            sanitize_rate(net.total_tx_bytes_per_sec),
        ));
    }

    let mut rx = 0.0_f64;
    let mut tx = 0.0_f64;
    for iface in net
        .interfaces
        .iter()
        .filter(|i| !i.is_virtual && !config.is_nic_hidden(&i.name))
    {
        rx += sanitize_rate(iface.rx_bytes_per_sec);
        tx += sanitize_rate(iface.tx_bytes_per_sec);
    }
    Some((rx, tx))
}

/// Returns `true` when `snapshot` reports physical interfaces yet zero visible physical NICs
/// have an active link or non-zero traffic.
fn is_physical_network_offline(
    snapshot: Option<&SystemSnapshot>,
    config: &PulseConfig,
    rates: Option<(f64, f64)>,
) -> bool {
    let Some(snap) = snapshot else {
        return false;
    };
    if snap.network.interfaces.is_empty() {
        return false;
    }
    if rates.is_some_and(|(rx, tx)| rx > 0.0 || tx > 0.0) {
        return false;
    }
    let has_up_visible_physical = snap.network.interfaces.iter().any(|iface| {
        !iface.is_virtual
            && !config.is_nic_hidden(&iface.name)
            && (iface.link_state == LinkState::Up
                || (iface.link_state == LinkState::Unknown && iface.carrier == Some(true)))
    });
    !has_up_visible_physical
}

/// Aggregates receive and transmit throughput (bytes/sec) across all non-virtual physical NICs.
///
/// Falls back to `snapshot.network.total_{rx,tx}_bytes_per_sec` when `interfaces` is empty
/// (e.g., compact synthetic snapshots), and returns `None` while awaiting the initial sample.
#[cfg(test)]
pub(crate) fn aggregate_physical_net_rates(
    snapshot: Option<&SystemSnapshot>,
) -> Option<(f64, f64)> {
    aggregate_visible_physical_net_rates(snapshot, &PulseConfig::default())
}

fn format_net_rates_pair(
    rates: Option<(f64, f64)>,
    net_unit: NetUnit,
    size_standard: SizeStandard,
) -> (PanelStr, PanelStr) {
    match rates {
        Some((rx, tx)) => (
            fmt_net_rate('↓', rx, net_unit, size_standard, FOOTER_NET_DECIMALS),
            fmt_net_rate('↑', tx, net_unit, size_standard, FOOTER_NET_DECIMALS),
        ),
        None => (
            PanelStr::from_str_trunc("↓--"),
            PanelStr::from_str_trunc("↑--"),
        ),
    }
}

/// Formats the footer's live `↓` and `↑` physical network rates honoring user unit settings.
#[cfg(test)]
pub(crate) fn format_footer_net_rates(
    snapshot: Option<&SystemSnapshot>,
    net_unit: NetUnit,
    size_standard: SizeStandard,
) -> (PanelStr, PanelStr) {
    format_net_rates_pair(
        aggregate_physical_net_rates(snapshot),
        net_unit,
        size_standard,
    )
}

/// Fixed logical pixel width reserved for each monospace `↓` / `↑` rate slot so live
/// digit changes never cause horizontal layout wobble in the footer.
pub(crate) const fn net_rate_slot_width_px(net_unit: NetUnit, size_standard: SizeStandard) -> f32 {
    match (net_unit, size_standard) {
        // Worst case: `"↓999.9 MiB/s"` (12 monospace chars at 10.5 px ≈ 75.6 px).
        (NetUnit::BytesPerSec, SizeStandard::Iec) => 78.0,
        // Worst case: `"↓999.9 MB/s"` / `"↓999.9 Mbps"` (11 chars at 10.5 px ≈ 69.3 px).
        (NetUnit::BytesPerSec, SizeStandard::Si) | (NetUnit::BitsPerSec, _) => 72.0,
        // Worst case: `"↓999.9M"` (7 chars at 10.5 px ≈ 44.1 px).
        (NetUnit::AutoCompact, _) => 48.0,
    }
}

fn sanitize_rate(bytes_per_sec: f64) -> f64 {
    if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
        bytes_per_sec
    } else {
        0.0
    }
}

fn resolve_guarded_swatch(
    resolver: &ColorResolver,
    config: &PulseConfig,
    swatch: PresetSwatch,
) -> Rgba8 {
    let spec = ColorSpec::Preset(swatch);
    if config.theme.contrast_guard_enabled {
        resolver.resolve_with_contrast_guard(
            &spec,
            None,
            resolver.theme().bg_base,
            f64::from(config.theme.effective_min_contrast_ratio()),
        )
    } else {
        resolver.resolve(&spec, None)
    }
}

fn footer_net_button_class() -> theme::Button {
    let make_style = |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let bg_layer = cosmic.background(theme.transparent);
        let comp = &bg_layer.component;

        let mut s = widget::button::Style::new();
        s.border_radius = cosmic.corner_radii.radius_xs.into();
        s.background = if pressed {
            Some(Background::Color(Color::from(comp.pressed)))
        } else if hovered {
            Some(Background::Color(Color::from(comp.hover)))
        } else {
            None
        };
        s.border_width = if focused { 1.5 } else { 0.0 };
        s.border_color = if focused {
            Color::from(cosmic.accent.base)
        } else {
            Color::TRANSPARENT
        };
        s
    };

    theme::Button::Custom {
        active: Box::new(move |focused, theme| make_style(focused, theme, false, false)),
        disabled: Box::new(move |theme| make_style(false, theme, false, false)),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

fn footer_action_button_style(
    focused: bool,
    theme: &cosmic::Theme,
    hovered: bool,
    pressed: bool,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let comp = &bg_layer.component;

    let fill = if pressed {
        Color::from(comp.pressed)
    } else if hovered {
        Color::from(comp.hover)
    } else if cosmic.is_high_contrast {
        Color::from(comp.base)
    } else if theme.transparent {
        let base = Color::from(comp.base);
        Color {
            a: base.a.min(0.50),
            ..base
        }
    } else {
        Color::from(comp.base).scale_alpha(0.80)
    };

    let border_color = if focused {
        Color::from(cosmic.accent.base)
    } else if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(if hovered { 0.80 } else { 0.45 })
    };

    let mut s = widget::button::Style::new();
    s.background = Some(Background::Color(fill));
    s.text_color = Some(comp.on.into());
    s.icon_color = Some(comp.on.into());
    s.border_radius = cosmic.corner_radii.radius_xs.into();
    s.border_width = if focused { 1.5 } else { 1.0 };
    s.border_color = border_color;
    s
}

fn footer_action_button_class() -> theme::Button {
    theme::Button::Custom {
        active: Box::new(|focused, theme| footer_action_button_style(focused, theme, false, false)),
        disabled: Box::new(|theme| footer_action_button_style(false, theme, false, false)),
        hovered: Box::new(|focused, theme| footer_action_button_style(focused, theme, true, false)),
        pressed: Box::new(|focused, theme| footer_action_button_style(focused, theme, true, true)),
    }
}

#[cfg(test)]
mod tests {
    use pulse_telemetry::NetworkInterfaceSnapshot;

    use super::*;

    #[test]
    fn aggregate_physical_net_rates_excludes_virtual_and_handles_fallback() {
        assert_eq!(aggregate_physical_net_rates(None), None);

        // Fallback to pre-aggregated totals when `interfaces` list is empty.
        let mut fallback_snap = SystemSnapshot::default();
        fallback_snap.network.total_rx_bytes_per_sec = 2048.0;
        fallback_snap.network.total_tx_bytes_per_sec = 512.0;
        assert_eq!(
            aggregate_physical_net_rates(Some(&fallback_snap)),
            Some((2048.0, 512.0))
        );

        // Physical interfaces sum cleanly while VPN/loopback/virtual NICs are excluded.
        let mut multi_snap = SystemSnapshot::default();
        multi_snap.network.interfaces = vec![
            NetworkInterfaceSnapshot {
                name: String::from("enp130s0"),
                is_virtual: false,
                rx_bytes_per_sec: 1_000_000.0,
                tx_bytes_per_sec: 250_000.0,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("wlp131s0f0"),
                is_virtual: false,
                rx_bytes_per_sec: 500_000.0,
                tx_bytes_per_sec: 125_000.0,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("tailscale0"),
                is_virtual: true,
                is_vpn: true,
                rx_bytes_per_sec: 9_999_999.0,
                tx_bytes_per_sec: 9_999_999.0,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("lo"),
                is_virtual: true,
                rx_bytes_per_sec: 4_000_000.0,
                tx_bytes_per_sec: 4_000_000.0,
                ..Default::default()
            },
        ];
        assert_eq!(
            aggregate_physical_net_rates(Some(&multi_snap)),
            Some((1_500_000.0, 375_000.0))
        );

        // Non-finite or negative rates sanitize cleanly to 0.0.
        let mut nan_snap = SystemSnapshot::default();
        nan_snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("eth0"),
            is_virtual: false,
            rx_bytes_per_sec: f64::NAN,
            tx_bytes_per_sec: -42.0,
            ..Default::default()
        });
        assert_eq!(
            aggregate_physical_net_rates(Some(&nan_snap)),
            Some((0.0, 0.0))
        );
    }

    #[test]
    fn footer_net_formatting_honors_unit_and_size_standard_configs() {
        let (rx_none, tx_none) =
            format_footer_net_rates(None, NetUnit::BytesPerSec, SizeStandard::Iec);
        assert_eq!(rx_none.as_str(), "↓--");
        assert_eq!(tx_none.as_str(), "↑--");

        let mut snap = SystemSnapshot::default();
        snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("enp1s0"),
            is_virtual: false,
            rx_bytes_per_sec: 1024.0 * 1024.0,
            tx_bytes_per_sec: 512.0 * 1024.0,
            ..Default::default()
        });

        let (rx_iec, tx_iec) =
            format_footer_net_rates(Some(&snap), NetUnit::BytesPerSec, SizeStandard::Iec);
        assert_eq!(rx_iec.as_str(), "↓1.0 MiB/s");
        assert_eq!(tx_iec.as_str(), "↑512.0 KiB/s");

        let (rx_si, tx_si) =
            format_footer_net_rates(Some(&snap), NetUnit::BytesPerSec, SizeStandard::Si);
        assert_eq!(rx_si.as_str(), "↓1.0 MB/s");
        assert_eq!(tx_si.as_str(), "↑524.3 kB/s");

        let (rx_bits, tx_bits) =
            format_footer_net_rates(Some(&snap), NetUnit::BitsPerSec, SizeStandard::Iec);
        assert_eq!(rx_bits.as_str(), "↓8.4 Mbps");
        assert_eq!(tx_bits.as_str(), "↑4.2 Mbps");

        let (rx_compact, tx_compact) =
            format_footer_net_rates(Some(&snap), NetUnit::AutoCompact, SizeStandard::Iec);
        assert_eq!(rx_compact.as_str(), "↓1.0M");
        assert_eq!(tx_compact.as_str(), "↑512.0K");
    }

    #[test]
    fn footer_layout_fits_inside_416px_inner_width() {
        let worst_slot_w = net_rate_slot_width_px(NetUnit::BytesPerSec, SizeStandard::Iec);
        // 12 px network icon + 4 px gap + rx slot + 4 px gap + tx slot.
        let net_strip_px = 12.0 + 4.0 + worst_slot_w + 4.0 + worst_slot_w;
        // Conservative sans-serif button widths at 11.0 px + 14 px horizontal padding + 2 px borders.
        let customize_btn_px = 17.0 * 6.0 + 16.0;
        let monitor_btn_px = 14.0 * 6.0 + 16.0;
        let total_px = net_strip_px + 6.0 + customize_btn_px + 6.0 + monitor_btn_px;
        assert!(
            total_px <= 416.0,
            "worst-case footer width {total_px:.1}px exceeds 416px inner popup width"
        );
    }

    #[test]
    fn footer_view_constructs_across_dark_light_and_paused_states() {
        let cfg = PulseConfig::default();
        let snap = SystemSnapshot::default();
        for theme_ctx in [ThemeContext::cosmic_dark(), ThemeContext::cosmic_light()] {
            for paused in [false, true] {
                let _el = view(&FooterProps {
                    config: &cfg,
                    snapshot: Some(&snap),
                    theme_ctx,
                    active_tab: TabId::Overview,
                    paused,
                });
            }
        }
    }
}

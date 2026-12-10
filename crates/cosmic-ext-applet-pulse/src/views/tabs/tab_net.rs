// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Network telemetry tab: aggregate physical RX/TX summary, Virtual/Container &
//! VPN/Tailscale filters, per-NIC diagnostic cards with dual-series RX/TX sparklines,
//! session & boot byte totals, error/drop counters, and conditional Wi-Fi radio metadata.

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    ModuleId, NetUnit, PresetSwatch, PulseConfig, ResolvedModuleColors, Rgba8, SizeStandard,
};
use pulse_telemetry::{InterfaceKind, LinkState, NetworkInterfaceSnapshot, WifiInfo};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_net_rate};
use crate::icons::PulseIcon;
use crate::views::settings::SettingsMessage;
use crate::views::tabs::{
    TabContext, empty_state_card, filter_pill_button, kv_row, mono_text, section_card,
    section_header, tab_scroll, truncate_ellipsis,
};
use crate::widgets::charts::{
    AreaSparklineConfig, MAX_TAB_NET_SPARKLINES, SparklineSeries, area_sparkline,
};
use crate::widgets::{BENTO_GRID_GAP, muted_caption, rgba8_to_color, status_badge, tinted_icon};

/// Logical pixel height of each per-NIC dual-series RX/TX sparkline.
const NIC_SPARKLINE_HEIGHT_PX: f32 = 30.0;

/// Minimum auto-scale ceiling (`64 KiB/s`) for per-NIC sparklines so idle keepalive traffic
/// does not pin the graph to full height.
const NIC_SPARKLINE_MIN_CEILING_BPS: f64 = 64.0 * 1024.0;

/// Logical pixel height of the Wi-Fi horizontal signal strength bar.
const WIFI_SIGNAL_BAR_HEIGHT_PX: f32 = 5.0;

/// Maximum displayed character count for an interface name before UTF-8 ellipsis truncation.
const MAX_NIC_NAME_CHARS: usize = 16;

/// Maximum displayed character count for the `kind · driver` tag when a speed badge is shown.
const MAX_KIND_DRIVER_CHARS_WITH_SPEED: usize = 18;

/// Maximum displayed character count for the `kind · driver` tag when no speed badge is shown.
const MAX_KIND_DRIVER_CHARS_NO_SPEED: usize = 24;

/// Maximum displayed character count for a Wi-Fi SSID before UTF-8 ellipsis truncation.
const MAX_SSID_CHARS: usize = 26;

/// Signal quality percentage threshold (`>= 70%`) considered strong / nominal.
const WIFI_SIGNAL_GOOD_PCT: u8 = 70;

/// Signal quality percentage threshold (`>= 40%`) considered fair (below is weak).
const WIFI_SIGNAL_FAIR_PCT: u8 = 40;

/// Decimal precision used for throughput rates on the Network tab.
const NET_RATE_DECIMALS: u8 = 1;

/// Decimal precision used for session and boot byte totals on the Network tab.
const NET_BYTES_DECIMALS: u8 = 1;

/// Total RX+TX error count at or above which the error readout escalates to critical color.
const ERROR_CRITICAL_THRESHOLD: u64 = 100;

/// Disjoint interface visibility category used for filtering and smart ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NicCategory {
    Physical,
    Vpn,
    Virtual,
}

/// Semantic operational link state badge displayed on each NIC diagnostic card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NicLinkBadge {
    Up,
    LowerLayerDown,
    Dormant,
    Down,
    Unknown,
}

impl NicLinkBadge {
    fn label(self) -> String {
        match self {
            Self::Up => fl!("tab-net-link-up"),
            Self::LowerLayerDown => fl!("tab-net-link-lower-layer-down"),
            Self::Dormant => fl!("tab-net-link-dormant"),
            Self::Down => fl!("tab-net-link-down"),
            Self::Unknown => fl!("tab-net-link-unknown"),
        }
    }

    const fn color(self, colors: &NetTabColors) -> Rgba8 {
        match self {
            Self::Up => colors.ok,
            Self::LowerLayerDown | Self::Dormant => colors.module.warn,
            Self::Down | Self::Unknown => colors.module.secondary_text,
        }
    }
}

/// Semantic Wi-Fi signal quality tier driving signal bar and percentage tinting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WifiSignalTier {
    Good,
    Fair,
    Weak,
}

impl WifiSignalTier {
    const fn from_percent(percent: u8) -> Self {
        if percent >= WIFI_SIGNAL_GOOD_PCT {
            Self::Good
        } else if percent >= WIFI_SIGNAL_FAIR_PCT {
            Self::Fair
        } else {
            Self::Weak
        }
    }

    const fn color(self, colors: &NetTabColors) -> Rgba8 {
        match self {
            Self::Good => colors.ok,
            Self::Fair => colors.module.warn,
            Self::Weak => colors.module.critical,
        }
    }
}

/// WCAG-guarded color bundle resolved once per frame for the Network tab.
#[derive(Debug, Clone, Copy, PartialEq)]
struct NetTabColors {
    module: ResolvedModuleColors,
    rx: Rgba8,
    tx: Rgba8,
    ok: Rgba8,
    accent: Rgba8,
}

/// Prepared dual-series RX/TX sparkline data and cache index (`0..MAX_TAB_NET_SPARKLINES`).
#[derive(Debug, Clone, PartialEq)]
struct NicSparklineModel {
    cache_index: usize,
    rx_series: SparklineSeries,
    tx_series: SparklineSeries,
    ceiling_bps: f64,
    ceiling_text: String,
}

/// Non-zero interface error and/or packet-drop counter readout.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NicErrorCountersModel {
    label: String,
    summary_text: String,
    total_errors: u64,
    total_drops: u64,
    is_critical: bool,
}

/// Pure presentation model for the optional Wi-Fi radio details block.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WifiDetailsModel {
    ssid_display: String,
    ssid_full: Option<String>,
    is_connected: bool,
    signal_percent: Option<u8>,
    signal_tier: Option<WifiSignalTier>,
    signal_dbm_text: Option<String>,
    band_freq_text: Option<String>,
    bitrate_text: Option<String>,
}

/// Pure presentation model for a single visible NIC diagnostic card.
#[derive(Debug, Clone, PartialEq)]
struct NicCardModel {
    name: String,
    display_name: String,
    category: NicCategory,
    is_primary: bool,
    kind_driver_tag: String,
    speed_badge: Option<String>,
    link_badge: NicLinkBadge,
    rx_bps: f64,
    tx_bps: f64,
    rx_rate_text: String,
    tx_rate_text: String,
    sparkline: Option<NicSparklineModel>,
    session_rx_bytes: u64,
    session_tx_bytes: u64,
    session_totals_text: String,
    boot_rx_bytes: u64,
    boot_tx_bytes: u64,
    boot_totals_text: Option<String>,
    errors_drops: Option<NicErrorCountersModel>,
    wifi: Option<WifiDetailsModel>,
}

/// Pure presentation model for the top aggregate throughput & NIC filter bar.
#[derive(Debug, Clone, PartialEq)]
struct FilterBarModel {
    aggregate_rx_bps: f64,
    aggregate_tx_bps: f64,
    aggregate_rx_text: String,
    aggregate_tx_text: String,
    summary_caption: String,
    physical_count: usize,
    virtual_count: usize,
    vpn_count: usize,
    visible_count: usize,
    total_count: usize,
    show_virtual_nics: bool,
    show_vpn_nics: bool,
    virtual_pill_label: String,
    virtual_pill_a11y: String,
    vpn_pill_label: String,
    vpn_pill_a11y: String,
}

/// Content state rendered below (or instead of) the top aggregate & filter bar.
#[derive(Debug, Clone, PartialEq)]
enum NetTabBody {
    Interfaces(Vec<NicCardModel>),
    EmptyNoInterfaces { title: String, subtitle: String },
    EmptyFilteredOut { title: String, subtitle: String },
}

/// Complete, pure, unit-testable view model for `TabId::Network`.
#[derive(Debug, Clone, PartialEq)]
struct NetTabModel {
    colors: NetTabColors,
    filter_bar: FilterBarModel,
    body: NetTabBody,
}

/// Renders the detailed Network telemetry tab (`TabId::Network`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = build_net_tab_model(ctx);
    render_net_tab(ctx, &model)
}

// ============================================================================
// Pure View-Model Construction
// ============================================================================

fn build_net_tab_model(ctx: &TabContext<'_>) -> NetTabModel {
    let module = ctx.module_colors(ModuleId::Network, None);
    let colors = NetTabColors {
        module,
        rx: module.graph_stroke,
        tx: ctx.guarded_swatch(PresetSwatch::NetworkUp),
        ok: ctx.guarded_swatch(PresetSwatch::Ok),
        accent: ctx.guarded_swatch(PresetSwatch::Accent),
    };

    let net = &ctx.snapshot.network;
    let net_unit = ctx.config.units.net;
    let size_std = ctx.config.units.size_standard;
    let show_virtual = ctx.config.show_virtual_nics;
    let show_vpn = ctx.config.show_vpn_nics;

    let mut physical_count = 0_usize;
    let mut vpn_count = 0_usize;
    let mut virtual_count = 0_usize;

    for nic in &net.interfaces {
        match classify_nic_category(nic) {
            NicCategory::Physical => physical_count += 1,
            NicCategory::Vpn => vpn_count += 1,
            NicCategory::Virtual => virtual_count += 1,
        }
    }

    let primary_name = net.primary_interface.as_deref();
    let mut visible: Vec<&NetworkInterfaceSnapshot> = net
        .interfaces
        .iter()
        .filter(|nic| is_nic_visible(nic, ctx.config))
        .collect();

    visible.sort_by(|a, b| compare_nics_smart(a, b, primary_name));

    let total_count = net.interfaces.len();
    let visible_count = visible.len();

    let agg_down_bps = sanitize_rate(net.total_rx_bytes_per_sec);
    let agg_up_bps = sanitize_rate(net.total_tx_bytes_per_sec);
    let agg_down_text =
        fmt_net_rate('↓', agg_down_bps, net_unit, size_std, NET_RATE_DECIMALS).to_string();
    let agg_up_text =
        fmt_net_rate('↑', agg_up_bps, net_unit, size_std, NET_RATE_DECIMALS).to_string();

    let summary_caption = build_summary_caption(
        primary_name,
        physical_count,
        vpn_count,
        virtual_count,
        net.interfaces.iter().filter(|n| {
            classify_nic_category(n) == NicCategory::Physical
                && classify_link_badge(n) == NicLinkBadge::Up
        }),
    );

    let (virtual_pill_label, virtual_pill_a11y) =
        build_virtual_filter_pill(virtual_count, show_virtual);
    let (vpn_pill_label, vpn_pill_a11y) = build_vpn_filter_pill(vpn_count, show_vpn);

    let filter_bar = FilterBarModel {
        aggregate_rx_bps: agg_down_bps,
        aggregate_tx_bps: agg_up_bps,
        aggregate_rx_text: agg_down_text,
        aggregate_tx_text: agg_up_text,
        summary_caption,
        physical_count,
        virtual_count,
        vpn_count,
        visible_count,
        total_count,
        show_virtual_nics: show_virtual,
        show_vpn_nics: show_vpn,
        virtual_pill_label,
        virtual_pill_a11y,
        vpn_pill_label,
        vpn_pill_a11y,
    };

    let body = if total_count == 0 {
        NetTabBody::EmptyNoInterfaces {
            title: fl!("tab-net-empty-no-interfaces-title"),
            subtitle: fl!("tab-net-empty-no-interfaces-subtitle"),
        }
    } else if visible.is_empty() {
        NetTabBody::EmptyFilteredOut {
            title: fl!("tab-net-empty-filtered-title"),
            subtitle: build_filtered_empty_subtitle(
                if show_virtual { 0 } else { virtual_count },
                if show_vpn { 0 } else { vpn_count },
            ),
        }
    } else {
        let cards = visible
            .into_iter()
            .enumerate()
            .map(|(idx, nic)| build_nic_card_model(ctx, nic, idx, primary_name))
            .collect();
        NetTabBody::Interfaces(cards)
    };

    NetTabModel {
        colors,
        filter_bar,
        body,
    }
}

fn build_nic_card_model(
    ctx: &TabContext<'_>,
    nic: &NetworkInterfaceSnapshot,
    visible_idx: usize,
    primary_name: Option<&str>,
) -> NicCardModel {
    let net_unit = ctx.config.units.net;
    let size_std = ctx.config.units.size_standard;
    let category = classify_nic_category(nic);
    let link_badge = classify_link_badge(nic);
    let is_primary =
        category == NicCategory::Physical && primary_name.is_some_and(|p| p == nic.name);

    let speed_badge = nic.speed_mbps.and_then(format_link_speed);
    let kind_driver_raw = format_kind_driver_tag(nic);
    let max_tag_chars = if speed_badge.is_some() {
        MAX_KIND_DRIVER_CHARS_WITH_SPEED
    } else {
        MAX_KIND_DRIVER_CHARS_NO_SPEED
    };
    let kind_driver_tag = truncate_ellipsis(&kind_driver_raw, max_tag_chars);

    let rx_bps = sanitize_rate(nic.rx_bytes_per_sec);
    let tx_bps = sanitize_rate(nic.tx_bytes_per_sec);
    let rx_rate_text = fmt_net_rate('↓', rx_bps, net_unit, size_std, NET_RATE_DECIMALS).to_string();
    let tx_rate_text = fmt_net_rate('↑', tx_bps, net_unit, size_std, NET_RATE_DECIMALS).to_string();

    let sparkline = if visible_idx < MAX_TAB_NET_SPARKLINES {
        Some(build_nic_sparkline(
            ctx,
            nic,
            visible_idx,
            rx_bps,
            tx_bps,
            net_unit,
            size_std,
        ))
    } else {
        None
    };

    let (session_down_bytes, session_up_bytes) = ctx.ui_state.nic_session_bytes(nic);
    let session_totals_text = format_byte_pair(session_down_bytes, session_up_bytes, size_std);

    let boot_totals_text = if nic.rx_bytes_total > 0 || nic.tx_bytes_total > 0 {
        Some(format_byte_pair(
            nic.rx_bytes_total,
            nic.tx_bytes_total,
            size_std,
        ))
    } else {
        None
    };

    let errors_drops = build_error_counters(nic);
    let wifi = nic.wifi.as_ref().map(build_wifi_details_model);

    NicCardModel {
        name: nic.name.clone(),
        display_name: truncate_ellipsis(&nic.name, MAX_NIC_NAME_CHARS),
        category,
        is_primary,
        kind_driver_tag,
        speed_badge,
        link_badge,
        rx_bps,
        tx_bps,
        rx_rate_text,
        tx_rate_text,
        sparkline,
        session_rx_bytes: session_down_bytes,
        session_tx_bytes: session_up_bytes,
        session_totals_text,
        boot_rx_bytes: nic.rx_bytes_total,
        boot_tx_bytes: nic.tx_bytes_total,
        boot_totals_text,
        errors_drops,
        wifi,
    }
}

fn build_nic_sparkline(
    ctx: &TabContext<'_>,
    nic: &NetworkInterfaceSnapshot,
    cache_index: usize,
    rx_bps: f64,
    tx_bps: f64,
    net_unit: NetUnit,
    size_std: SizeStandard,
) -> NicSparklineModel {
    let (rx_series, tx_series, ceiling_bps) = match ctx.ui_state.nic_histories.get(&nic.name) {
        Some(history) if !history.is_empty() => SparklineSeries::from_iter_pair_auto_scale(
            history.iter().copied(),
            NIC_SPARKLINE_MIN_CEILING_BPS,
        ),
        _ => SparklineSeries::from_iter_pair_auto_scale(
            std::iter::once((rx_bps, tx_bps)),
            NIC_SPARKLINE_MIN_CEILING_BPS,
        ),
    };

    let ceiling_text = format_rate_ceiling(ceiling_bps, net_unit, size_std);
    NicSparklineModel {
        cache_index,
        rx_series,
        tx_series,
        ceiling_bps,
        ceiling_text,
    }
}

fn build_error_counters(nic: &NetworkInterfaceSnapshot) -> Option<NicErrorCountersModel> {
    let total_errors = nic.rx_errors.saturating_add(nic.tx_errors);
    let total_drops = nic.rx_drops.saturating_add(nic.tx_drops);
    if total_errors == 0 && total_drops == 0 {
        return None;
    }

    let (label, summary_text) = match (total_errors > 0, total_drops > 0) {
        (true, true) => (
            fl!("tab-net-errors-and-drops"),
            fl!(
                "tab-net-errors-drops-summary",
                rx_err = nic.rx_errors,
                tx_err = nic.tx_errors,
                rx_drop = nic.rx_drops,
                tx_drop = nic.tx_drops
            ),
        ),
        (true, false) => (
            fl!("tab-net-errors"),
            format!("↓{}  ↑{}", nic.rx_errors, nic.tx_errors),
        ),
        (false, true) => (
            fl!("tab-net-drops"),
            format!("↓{}  ↑{}", nic.rx_drops, nic.tx_drops),
        ),
        (false, false) => unreachable!(),
    };

    Some(NicErrorCountersModel {
        label,
        summary_text,
        total_errors,
        total_drops,
        is_critical: total_errors >= ERROR_CRITICAL_THRESHOLD,
    })
}

fn build_wifi_details_model(wifi: &WifiInfo) -> WifiDetailsModel {
    let ssid_full = wifi
        .ssid
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let is_connected = ssid_full.is_some();
    let ssid_display = ssid_full.as_deref().map_or_else(
        || fl!("tab-net-wifi-disconnected"),
        |s| truncate_ellipsis(s, MAX_SSID_CHARS),
    );

    let signal_percent = wifi.signal_percent.map(|p| p.min(100));
    let signal_tier = signal_percent.map(WifiSignalTier::from_percent);
    let signal_dbm_text = wifi.signal_dbm.map(|dbm| format!("{dbm} dBm"));
    let band_freq_text = wifi.frequency_mhz.and_then(format_wifi_band_and_freq);
    let bitrate_text = wifi.bitrate_kbps.and_then(format_wifi_bitrate);

    WifiDetailsModel {
        ssid_display,
        ssid_full,
        is_connected,
        signal_percent,
        signal_tier,
        signal_dbm_text,
        band_freq_text,
        bitrate_text,
    }
}

// ============================================================================
// Pure Classification, Sorting & Formatting Helpers
// ============================================================================

const fn classify_nic_category(nic: &NetworkInterfaceSnapshot) -> NicCategory {
    if nic.is_vpn {
        NicCategory::Vpn
    } else if nic.is_virtual {
        NicCategory::Virtual
    } else {
        NicCategory::Physical
    }
}

fn is_nic_visible(nic: &NetworkInterfaceSnapshot, config: &PulseConfig) -> bool {
    if config.is_nic_hidden(&nic.name) {
        return false;
    }
    match classify_nic_category(nic) {
        NicCategory::Physical => true,
        NicCategory::Vpn => config.show_vpn_nics,
        NicCategory::Virtual => config.show_virtual_nics,
    }
}

const fn classify_link_badge(nic: &NetworkInterfaceSnapshot) -> NicLinkBadge {
    match (nic.link_state, nic.carrier) {
        (LinkState::Up | LinkState::Unknown, Some(false)) => NicLinkBadge::LowerLayerDown,
        (LinkState::Up, _) => NicLinkBadge::Up,
        (LinkState::Dormant, _) => NicLinkBadge::Dormant,
        (LinkState::Down, _) => NicLinkBadge::Down,
        (LinkState::Unknown, Some(true))
            if nic.is_vpn || matches!(nic.kind, InterfaceKind::Loopback) =>
        {
            NicLinkBadge::Up
        }
        (LinkState::Unknown, _) => NicLinkBadge::Unknown,
    }
}

/// Deterministic smart ordering:
/// 0. Primary active physical NIC
/// 1. Other active physical NICs
/// 2. Active / non-down VPN tunnels
/// 3. Down / dormant / no-carrier physical NICs
/// 4. Down VPN tunnels
/// 5. Active non-loopback virtual / container interfaces
/// 6. Down non-loopback virtual / container interfaces
/// 7. Loopback (`lo`)
fn smart_sort_tier(nic: &NetworkInterfaceSnapshot, primary_name: Option<&str>) -> u8 {
    let badge = classify_link_badge(nic);
    match classify_nic_category(nic) {
        NicCategory::Physical => {
            let is_active = badge == NicLinkBadge::Up;
            if is_active && primary_name.is_some_and(|p| p == nic.name) {
                0
            } else if is_active {
                1
            } else {
                3
            }
        }
        NicCategory::Vpn => {
            if matches!(badge, NicLinkBadge::Down | NicLinkBadge::LowerLayerDown) {
                4
            } else {
                2
            }
        }
        NicCategory::Virtual => {
            if nic.kind == InterfaceKind::Loopback {
                7
            } else if matches!(badge, NicLinkBadge::Down | NicLinkBadge::LowerLayerDown) {
                6
            } else {
                5
            }
        }
    }
}

const fn kind_sort_rank(kind: InterfaceKind) -> u8 {
    match kind {
        InterfaceKind::Ethernet => 0,
        InterfaceKind::Wifi => 1,
        InterfaceKind::Other => 2,
        InterfaceKind::Vpn => 3,
        InterfaceKind::Bridge => 4,
        InterfaceKind::Virtual => 5,
        InterfaceKind::Loopback => 6,
    }
}

fn compare_nics_smart(
    a: &NetworkInterfaceSnapshot,
    b: &NetworkInterfaceSnapshot,
    primary_name: Option<&str>,
) -> std::cmp::Ordering {
    smart_sort_tier(a, primary_name)
        .cmp(&smart_sort_tier(b, primary_name))
        .then_with(|| kind_sort_rank(a.kind).cmp(&kind_sort_rank(b.kind)))
        .then_with(|| b.speed_mbps.unwrap_or(0).cmp(&a.speed_mbps.unwrap_or(0)))
        .then_with(|| a.name.cmp(&b.name))
}

fn format_kind_driver_tag(nic: &NetworkInterfaceSnapshot) -> String {
    let kind_label = if nic.is_vpn {
        fl!("tab-net-kind-vpn")
    } else {
        match nic.kind {
            InterfaceKind::Ethernet => fl!("tab-net-kind-ethernet"),
            InterfaceKind::Wifi => fl!("tab-net-kind-wifi"),
            InterfaceKind::Vpn => fl!("tab-net-kind-vpn"),
            InterfaceKind::Bridge => fl!("tab-net-kind-bridge"),
            InterfaceKind::Virtual => fl!("tab-net-kind-virtual"),
            InterfaceKind::Loopback => fl!("tab-net-kind-loopback"),
            InterfaceKind::Other => fl!("tab-net-kind-other"),
        }
    };

    match nic
        .driver
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
    {
        Some(driver) => format!("{kind_label} · {driver}"),
        None => kind_label,
    }
}

fn format_link_speed(speed_mbps: u32) -> Option<String> {
    if speed_mbps == 0 {
        return None;
    }
    if speed_mbps > 1_000 {
        if speed_mbps.is_multiple_of(1_000) {
            Some(format!("{} Gbps", speed_mbps / 1_000))
        } else {
            let gbps = f64::from(speed_mbps) / 1_000.0;
            Some(format!("{gbps:.1} Gbps"))
        }
    } else {
        Some(format!("{speed_mbps} Mbps"))
    }
}

const fn classify_wifi_band(freq_mhz: u32) -> Option<&'static str> {
    match freq_mhz {
        2_400..=2_500 => Some("2.4 GHz"),
        4_900..=5_924 => Some("5 GHz"),
        5_925..=7_125 => Some("6 GHz"),
        57_000..=71_000 => Some("60 GHz"),
        _ => None,
    }
}

fn format_wifi_band_and_freq(freq_mhz: u32) -> Option<String> {
    if freq_mhz == 0 {
        return None;
    }
    match classify_wifi_band(freq_mhz) {
        Some(band) => Some(format!("{band} ({freq_mhz} MHz)")),
        None => Some(format!("{freq_mhz} MHz")),
    }
}

fn format_wifi_bitrate(bitrate_kbps: u32) -> Option<String> {
    if bitrate_kbps == 0 {
        return None;
    }
    if bitrate_kbps >= 1_000 {
        if bitrate_kbps.is_multiple_of(1_000) {
            Some(format!("{} Mbps", bitrate_kbps / 1_000))
        } else {
            let mbps = f64::from(bitrate_kbps) / 1_000.0;
            Some(format!("{mbps:.1} Mbps"))
        }
    } else {
        Some(format!("{bitrate_kbps} kbps"))
    }
}

fn format_byte_pair(rx_bytes: u64, tx_bytes: u64, size_std: SizeStandard) -> String {
    let rx = fmt_bytes_compact(rx_bytes, size_std, NET_BYTES_DECIMALS);
    let tx = fmt_bytes_compact(tx_bytes, size_std, NET_BYTES_DECIMALS);
    format!("↓{}  ↑{}", rx.as_str(), tx.as_str())
}

fn format_rate_ceiling(ceiling_bps: f64, net_unit: NetUnit, size_std: SizeStandard) -> String {
    let formatted = fmt_net_rate('↑', ceiling_bps, net_unit, size_std, NET_RATE_DECIMALS);
    formatted
        .as_str()
        .strip_prefix('↑')
        .unwrap_or(formatted.as_str())
        .to_owned()
}

fn build_summary_caption<'a>(
    primary_name: Option<&str>,
    physical_count: usize,
    vpn_count: usize,
    virtual_count: usize,
    active_physical: impl Iterator<Item = &'a NetworkInterfaceSnapshot>,
) -> String {
    let active_phys_count = active_physical.count();
    let mut parts: Vec<String> = Vec::with_capacity(4);
    if let Some(primary) = primary_name.filter(|s| !s.is_empty()) {
        parts.push(fl!(
            "tab-net-summary-primary",
            name = truncate_ellipsis(primary, MAX_NIC_NAME_CHARS)
        ));
    } else if physical_count > 0 {
        parts.push(fl!(
            "tab-net-summary-physical-up",
            active = active_phys_count,
            total = physical_count
        ));
    } else {
        parts.push(fl!("tab-net-summary-no-physical"));
    }

    if physical_count > 0 {
        parts.push(fl!("tab-net-summary-phys-count", count = physical_count));
    }
    if vpn_count > 0 {
        parts.push(fl!("tab-net-summary-vpn-count", count = vpn_count));
    }
    if virtual_count > 0 {
        parts.push(fl!("tab-net-summary-virtual-count", count = virtual_count));
    }
    parts.join(" · ")
}

fn build_virtual_filter_pill(virtual_count: usize, show_virtual: bool) -> (String, String) {
    let label = if virtual_count == 0 {
        fl!("tab-net-filter-virtual-count", count = 0usize)
    } else if show_virtual {
        fl!("tab-net-filter-virtual-count", count = virtual_count)
    } else {
        fl!("tab-net-filter-virtual-hidden", count = virtual_count)
    };

    let a11y = if virtual_count == 0 {
        fl!("tab-net-filter-virtual-a11y-empty")
    } else if show_virtual {
        fl!("tab-net-filter-virtual-a11y-hide", count = virtual_count)
    } else {
        fl!("tab-net-filter-virtual-a11y-show", count = virtual_count)
    };

    (label, a11y)
}

fn build_vpn_filter_pill(vpn_count: usize, show_vpn: bool) -> (String, String) {
    let label = if vpn_count == 0 {
        fl!("tab-net-filter-vpn-count", count = 0usize)
    } else if show_vpn {
        fl!("tab-net-filter-vpn-count", count = vpn_count)
    } else {
        fl!("tab-net-filter-vpn-hidden", count = vpn_count)
    };

    let a11y = if vpn_count == 0 {
        fl!("tab-net-filter-vpn-a11y-empty")
    } else if show_vpn {
        fl!("tab-net-filter-vpn-a11y-hide", count = vpn_count)
    } else {
        fl!("tab-net-filter-vpn-a11y-show", count = vpn_count)
    };

    (label, a11y)
}

fn build_filtered_empty_subtitle(hidden_virtual: usize, hidden_vpn: usize) -> String {
    match (hidden_virtual, hidden_vpn) {
        (v, n) if v > 0 && n > 0 => fl!(
            "tab-net-empty-filtered-both",
            virtual_count = v,
            vpn_count = n
        ),
        (v, 0) if v > 0 => fl!("tab-net-empty-filtered-virtual", count = v),
        (0, n) if n > 0 => fl!("tab-net-empty-filtered-vpn", count = n),
        _ => fl!("tab-net-empty-filtered-generic"),
    }
}

fn sanitize_rate(bytes_per_sec: f64) -> f64 {
    if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
        bytes_per_sec
    } else {
        0.0
    }
}

// ============================================================================
// Frosted-Glass COSMIC UI Rendering
// ============================================================================

fn render_net_tab<'a>(ctx: &TabContext<'a>, model: &NetTabModel) -> Element<'a, Message> {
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

    let filter_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(filter_pill_button(
            bar.virtual_pill_label.clone(),
            bar.show_virtual_nics,
            bar.virtual_pill_a11y.clone(),
            Message::Settings(SettingsMessage::ToggleShowVirtualNics(
                !bar.show_virtual_nics,
            )),
        ))
        .push(filter_pill_button(
            bar.vpn_pill_label.clone(),
            bar.show_vpn_nics,
            bar.vpn_pill_a11y.clone(),
            Message::Settings(SettingsMessage::ToggleShowVpnNics(!bar.show_vpn_nics)),
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            format!("{}/{}", bar.visible_count, bar.total_count),
            10.0,
            colors.module.secondary_text,
        ));

    let content = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(muted_caption(
            bar.summary_caption.clone(),
            colors.module.secondary_text,
        ))
        .push(filter_row);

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
        .push(
            widget::text::caption(card.display_name.clone())
                .font(font::semibold())
                .size(12.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(
                    colors.module.primary_text,
                ))),
        )
        .push(
            widget::text::caption(card.kind_driver_tag.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(
                    colors.module.secondary_text,
                ))),
        )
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

fn render_nic_card<'a>(
    ctx: &TabContext<'a>,
    card: &NicCardModel,
    colors: &NetTabColors,
) -> Element<'a, Message> {
    let header_row = render_nic_card_header(card, colors);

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
        .push(
            widget::text::caption(fl!("tab-net-kind-wifi"))
                .size(10.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(
                    colors.module.secondary_text,
                ))),
        )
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
        block = block.push(wifi_signal_bar(
            pct,
            fill_color,
            colors.module.secondary_text,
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

    widget::container(block)
        .width(Length::Fill)
        .padding(Padding::from([6, 8]))
        .class(theme::Container::custom(wifi_subpanel_style))
        .into()
}

fn wifi_signal_bar<'a>(percent: u8, fill_color: Rgba8, track_color: Rgba8) -> Element<'a, Message> {
    let clamped = percent.min(100);
    let fill_rgba = rgba8_to_color(fill_color);
    let radius = WIFI_SIGNAL_BAR_HEIGHT_PX * 0.5;

    let fill_segment = |width: Length| {
        widget::container(widget::space())
            .width(width)
            .height(Length::Fill)
            .class(theme::Container::custom(move |_theme| {
                cosmic::iced::widget::container::Style {
                    background: Some(Background::Color(fill_rgba)),
                    border: Border {
                        radius: radius.into(),
                        ..Border::default()
                    },
                    snap: true,
                    ..Default::default()
                }
            }))
    };

    let bar_inner: Element<'a, Message> = match clamped {
        0 => widget::space::horizontal().width(Length::Fill).into(),
        100 => fill_segment(Length::Fill).into(),
        pct => widget::row::with_capacity(2)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(fill_segment(Length::FillPortion(u16::from(pct))))
            .push(widget::space::horizontal().width(Length::FillPortion(u16::from(100 - pct))))
            .into(),
    };

    let track_rgba = rgba8_to_color(track_color);
    let track_bg = Color {
        a: (track_rgba.a * 0.24).clamp(0.12, 0.36),
        ..track_rgba
    };

    widget::container(bar_inner)
        .width(Length::Fill)
        .height(Length::Fixed(WIFI_SIGNAL_BAR_HEIGHT_PX))
        .class(theme::Container::custom(move |_theme| {
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(track_bg)),
                border: Border {
                    radius: radius.into(),
                    ..Border::default()
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn wifi_subpanel_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if theme.transparent {
        Color {
            a: (base.a * 0.55).min(0.32),
            ..base
        }
    } else {
        base.scale_alpha(0.55)
    };
    let border = if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.38)
    };

    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        text_color: Some(bg_layer.component.on.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: cosmic.corner_radii.radius_xs.into(),
        },
        snap: true,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use pulse_config::{PulseConfig, ThemeContext};
    use pulse_telemetry::SystemSnapshot;

    use super::*;
    use crate::views::tabs::TabUiState;

    fn make_ctx<'a>(
        config: &'a PulseConfig,
        snapshot: &'a SystemSnapshot,
        ui_state: &'a TabUiState,
    ) -> TabContext<'a> {
        TabContext::new(
            config,
            snapshot,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            ui_state,
            false,
            false,
        )
    }

    fn workstation_mixed_snapshot() -> SystemSnapshot {
        let mut snap = SystemSnapshot::default();
        snap.network.primary_interface = Some(String::from("enp130s0"));
        snap.network.total_rx_bytes_per_sec = 12.5 * 1024.0 * 1024.0;
        snap.network.total_tx_bytes_per_sec = 2.0 * 1024.0 * 1024.0;
        snap.network.interfaces = vec![
            NetworkInterfaceSnapshot {
                name: String::from("lo"),
                kind: InterfaceKind::Loopback,
                is_virtual: true,
                is_vpn: false,
                link_state: LinkState::Unknown,
                carrier: Some(true),
                rx_bytes_total: 1024 * 64,
                tx_bytes_total: 1024 * 64,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("docker0"),
                kind: InterfaceKind::Bridge,
                is_virtual: true,
                is_vpn: false,
                link_state: LinkState::Down,
                carrier: Some(false),
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("veth9f4e2a"),
                kind: InterfaceKind::Virtual,
                is_virtual: true,
                is_vpn: false,
                link_state: LinkState::Up,
                carrier: Some(true),
                rx_bytes_per_sec: 8192.0,
                tx_bytes_per_sec: 4096.0,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("tailscale0"),
                kind: InterfaceKind::Vpn,
                is_virtual: true,
                is_vpn: true,
                link_state: LinkState::Unknown,
                carrier: Some(true),
                rx_bytes_per_sec: 256.0 * 1024.0,
                tx_bytes_per_sec: 64.0 * 1024.0,
                rx_bytes_total: 50 * 1024 * 1024,
                tx_bytes_total: 12 * 1024 * 1024,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("wlp131s0f0"),
                kind: InterfaceKind::Wifi,
                is_virtual: false,
                is_vpn: false,
                link_state: LinkState::Up,
                carrier: Some(true),
                driver: Some(String::from("iwlwifi")),
                rx_bytes_per_sec: 2.5 * 1024.0 * 1024.0,
                tx_bytes_per_sec: 512.0 * 1024.0,
                rx_bytes_total: 2 * 1024 * 1024 * 1024,
                tx_bytes_total: 512 * 1024 * 1024,
                wifi: Some(WifiInfo {
                    ssid: Some(String::from("StudioMesh-5G")),
                    signal_percent: Some(84),
                    signal_dbm: Some(-52),
                    frequency_mhz: Some(5_320),
                    bitrate_kbps: Some(1_170_000),
                }),
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("enp130s0"),
                kind: InterfaceKind::Ethernet,
                is_virtual: false,
                is_vpn: false,
                link_state: LinkState::Up,
                carrier: Some(true),
                speed_mbps: Some(2_500),
                driver: Some(String::from("igc")),
                rx_bytes_per_sec: 10.0 * 1024.0 * 1024.0,
                tx_bytes_per_sec: 1.5 * 1024.0 * 1024.0,
                rx_bytes_total: 18 * 1024 * 1024 * 1024,
                tx_bytes_total: 4 * 1024 * 1024 * 1024,
                ..Default::default()
            },
        ];
        snap
    }

    #[test]
    fn mixed_nics_sort_filter_and_render_with_wifi_virtual_and_vpn_toggles() {
        let mut cfg = PulseConfig::default();
        let snap = workstation_mixed_snapshot();
        let mut ui = TabUiState::new();
        ui.record_snapshot(&snap);

        // Default filters: show_virtual_nics = false, show_vpn_nics = true.
        let ctx = make_ctx(&cfg, &snap, &ui);
        let model = build_net_tab_model(&ctx);
        assert_eq!(model.filter_bar.physical_count, 2);
        assert_eq!(model.filter_bar.vpn_count, 1);
        assert_eq!(model.filter_bar.virtual_count, 3);
        assert_eq!(model.filter_bar.visible_count, 3);
        assert_eq!(model.filter_bar.total_count, 6);
        assert_eq!(model.filter_bar.aggregate_rx_text, "↓12.5 MiB/s");
        assert_eq!(model.filter_bar.aggregate_tx_text, "↑2.0 MiB/s");
        assert_eq!(model.filter_bar.virtual_pill_label, "Virtual (3 hidden)");
        assert_eq!(model.filter_bar.vpn_pill_label, "VPN (1)");

        let NetTabBody::Interfaces(ref cards) = model.body else {
            panic!("expected visible interface cards");
        };
        let names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["enp130s0", "wlp131s0f0", "tailscale0"]);

        // Ethernet primary card metadata.
        assert!(cards[0].is_primary);
        assert_eq!(cards[0].kind_driver_tag, "Ethernet · igc");
        assert_eq!(cards[0].speed_badge.as_deref(), Some("2.5 Gbps"));
        assert_eq!(cards[0].link_badge, NicLinkBadge::Up);
        assert!(cards[0].wifi.is_none());

        // Wi-Fi card metadata & radio block.
        assert_eq!(cards[1].kind_driver_tag, "Wi-Fi · iwlwifi");
        let wifi = cards[1].wifi.as_ref().expect("Wi-Fi block present");
        assert!(wifi.is_connected);
        assert_eq!(wifi.ssid_display, "StudioMesh-5G");
        assert_eq!(wifi.signal_percent, Some(84));
        assert_eq!(wifi.signal_tier, Some(WifiSignalTier::Good));
        assert_eq!(wifi.signal_dbm_text.as_deref(), Some("-52 dBm"));
        assert_eq!(wifi.band_freq_text.as_deref(), Some("5 GHz (5320 MHz)"));
        assert_eq!(wifi.bitrate_text.as_deref(), Some("1170 Mbps"));

        // Tailscale VPN card metadata.
        assert_eq!(cards[2].kind_driver_tag, "VPN");
        assert_eq!(cards[2].link_badge, NicLinkBadge::Up);
        assert!(cards[2].wifi.is_none());

        // Smoke-test widget tree construction before mutating `cfg`.
        drop(view(&ctx));

        // Toggle Virtual/Containers ON: all 6 NICs visible, sorted smartly with `lo` last.
        cfg.show_virtual_nics = true;
        let ctx_virt = make_ctx(&cfg, &snap, &ui);
        let model_virt = build_net_tab_model(&ctx_virt);
        assert_eq!(model_virt.filter_bar.visible_count, 6);
        assert_eq!(model_virt.filter_bar.virtual_pill_label, "Virtual (3)");
        let NetTabBody::Interfaces(ref all_cards) = model_virt.body else {
            panic!("expected all 6 cards");
        };
        let all_names: Vec<&str> = all_cards.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            all_names,
            vec![
                "enp130s0",
                "wlp131s0f0",
                "tailscale0",
                "veth9f4e2a",
                "docker0",
                "lo",
            ]
        );
        drop(view(&ctx_virt));

        // Toggle Virtual OFF and VPN OFF: only physical NICs remain.
        cfg.show_virtual_nics = false;
        cfg.show_vpn_nics = false;
        let ctx_phys = make_ctx(&cfg, &snap, &ui);
        let model_phys = build_net_tab_model(&ctx_phys);
        assert_eq!(model_phys.filter_bar.visible_count, 2);
        assert_eq!(model_phys.filter_bar.vpn_pill_label, "VPN (1 hidden)");
        let NetTabBody::Interfaces(ref phys_cards) = model_phys.body else {
            panic!("expected 2 physical cards");
        };
        assert_eq!(phys_cards.len(), 2);
        assert_eq!(phys_cards[0].name, "enp130s0");
        assert_eq!(phys_cards[1].name, "wlp131s0f0");
        drop(view(&ctx_phys));

        // Hiding a specific NIC via `config.hidden_nics` excludes it regardless of category.
        cfg.hidden_nics.insert(String::from("wlp131s0f0"));
        let ctx_hidden_nic = make_ctx(&cfg, &snap, &ui);
        let model_hidden_nic = build_net_tab_model(&ctx_hidden_nic);
        assert_eq!(model_hidden_nic.filter_bar.visible_count, 1);
        let NetTabBody::Interfaces(ref remaining_cards) = model_hidden_nic.body else {
            panic!("expected 1 remaining physical card");
        };
        assert_eq!(remaining_cards[0].name, "enp130s0");
    }

    #[test]
    fn session_byte_deltas_boot_totals_and_error_drop_counters_format_cleanly() {
        let mut cfg = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("enp1s0"),
            kind: InterfaceKind::Ethernet,
            link_state: LinkState::Up,
            rx_bytes_total: 100 * 1024 * 1024,
            tx_bytes_total: 20 * 1024 * 1024,
            rx_errors: 2,
            tx_errors: 1,
            rx_drops: 12,
            tx_drops: 3,
            ..Default::default()
        });

        let mut ui = TabUiState::new();
        ui.record_snapshot(&snap);

        // Advance byte counters by +10 MiB RX and +2.5 MiB TX during open session.
        snap.network.interfaces[0].rx_bytes_total += 10 * 1024 * 1024;
        snap.network.interfaces[0].tx_bytes_total += 2_560 * 1024;
        ui.record_snapshot(&snap);

        let ctx_iec = make_ctx(&cfg, &snap, &ui);
        let model_iec = build_net_tab_model(&ctx_iec);
        let NetTabBody::Interfaces(ref cards) = model_iec.body else {
            panic!("expected interface card");
        };
        let card = &cards[0];
        assert_eq!(card.session_rx_bytes, 10 * 1024 * 1024);
        assert_eq!(card.session_tx_bytes, 2_560 * 1024);
        assert_eq!(card.session_totals_text, "↓10.0MiB  ↑2.5MiB");
        assert_eq!(
            card.boot_totals_text.as_deref(),
            Some("↓110.0MiB  ↑22.5MiB")
        );

        let err = card.errors_drops.as_ref().expect("errors/drops present");
        assert_eq!(err.label, "Errors / Drops");
        assert_eq!(err.summary_text, "Err ↓2 ↑1 · Drop ↓12 ↑3");
        assert_eq!(err.total_errors, 3);
        assert_eq!(err.total_drops, 15);
        assert!(!err.is_critical);

        // Switch to SI units and critical error threshold.
        cfg.units.size_standard = SizeStandard::Si;
        snap.network.interfaces[0].rx_errors = 120;
        snap.network.interfaces[0].rx_drops = 0;
        snap.network.interfaces[0].tx_drops = 0;
        let ctx_si = make_ctx(&cfg, &snap, &ui);
        let model_si = build_net_tab_model(&ctx_si);
        let NetTabBody::Interfaces(ref si_cards) = model_si.body else {
            panic!("expected interface card");
        };
        assert_eq!(si_cards[0].session_totals_text, "↓10.5MB  ↑2.6MB");
        let err_si = si_cards[0].errors_drops.as_ref().expect("errors present");
        assert_eq!(err_si.label, "Errors");
        assert_eq!(err_si.summary_text, "↓120  ↑1");
        assert!(err_si.is_critical);
        let _el = view(&ctx_si);
    }

    #[test]
    fn dual_sparkline_extraction_and_max_nic_sparkline_cap_work_safely() {
        let mut cfg = PulseConfig::default();
        cfg.units.net = NetUnit::BitsPerSec;
        cfg.units.size_standard = SizeStandard::Iec;

        let mut snap = SystemSnapshot::default();
        let mut ui = TabUiState::new();

        // Create 10 visible physical NICs (> MAX_TAB_NET_SPARKLINES == 8).
        for i in 0..10_u32 {
            let name = format!("eth{i}");
            snap.network.interfaces.push(NetworkInterfaceSnapshot {
                name: name.clone(),
                kind: InterfaceKind::Ethernet,
                link_state: LinkState::Up,
                speed_mbps: Some(1_000),
                rx_bytes_per_sec: 500_000.0,
                tx_bytes_per_sec: 125_000.0,
                ..Default::default()
            });
            let mut history = VecDeque::new();
            history.push_back((250_000.0, 50_000.0));
            history.push_back((1_000_000.0, 500_000.0));
            history.push_back((500_000.0, 250_000.0));
            ui.nic_histories.insert(name, history);
        }

        let ctx = make_ctx(&cfg, &snap, &ui);
        let model = build_net_tab_model(&ctx);
        let NetTabBody::Interfaces(ref cards) = model.body else {
            panic!("expected 10 cards");
        };
        assert_eq!(cards.len(), 10);

        for (idx, card) in cards.iter().enumerate() {
            if idx < MAX_TAB_NET_SPARKLINES {
                let spark = card
                    .sparkline
                    .as_ref()
                    .expect("NIC within sparkline budget has sparkline");
                assert_eq!(spark.cache_index, idx);
                assert_eq!(spark.rx_series.len(), 3);
                assert_eq!(spark.tx_series.len(), 3);
                assert!((spark.ceiling_bps - 1_000_000.0).abs() < f64::EPSILON);
                assert_eq!(spark.ceiling_text, "8.0 Mbps");
                // Peak RX = 1.0, corresponding TX = 0.5 under shared auto-scale ceiling.
                assert!((spark.rx_series.as_slice()[1] - 1.0).abs() < 0.001);
                assert!((spark.tx_series.as_slice()[1] - 0.5).abs() < 0.001);
            } else {
                assert!(
                    card.sparkline.is_none(),
                    "NIC beyond MAX_TAB_NET_SPARKLINES must degrade to text-only"
                );
            }
        }

        // Verify full UI renders cleanly with 10 NICs and no cache index panic.
        let _el = view(&ctx);
    }

    #[test]
    fn desktop_without_wifi_omits_wifi_block_and_handles_link_states_and_speeds() {
        let cfg = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        snap.network.primary_interface = Some(String::from("enp4s0"));
        snap.network.interfaces = vec![
            NetworkInterfaceSnapshot {
                name: String::from("enp4s0"),
                kind: InterfaceKind::Ethernet,
                link_state: LinkState::Up,
                carrier: Some(true),
                speed_mbps: Some(1_000),
                driver: Some(String::from("r8169")),
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("enp5s0"),
                kind: InterfaceKind::Ethernet,
                link_state: LinkState::Up,
                carrier: Some(false),
                speed_mbps: Some(10_000),
                driver: Some(String::from("atlantic")),
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("enp6s0"),
                kind: InterfaceKind::Ethernet,
                link_state: LinkState::Dormant,
                speed_mbps: Some(0),
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("enp7s0"),
                kind: InterfaceKind::Ethernet,
                link_state: LinkState::Down,
                carrier: Some(false),
                ..Default::default()
            },
        ];

        let ui = TabUiState::new();
        let ctx = make_ctx(&cfg, &snap, &ui);
        let model = build_net_tab_model(&ctx);
        let NetTabBody::Interfaces(ref cards) = model.body else {
            panic!("expected desktop Ethernet cards");
        };

        assert_eq!(cards.len(), 4);
        assert!(cards.iter().all(|c| c.wifi.is_none()));

        assert_eq!(cards[0].name, "enp4s0");
        assert_eq!(cards[0].speed_badge.as_deref(), Some("1000 Mbps"));
        assert_eq!(cards[0].link_badge, NicLinkBadge::Up);

        let enp5 = cards.iter().find(|c| c.name == "enp5s0").unwrap();
        assert_eq!(enp5.speed_badge.as_deref(), Some("10 Gbps"));
        assert_eq!(enp5.link_badge, NicLinkBadge::LowerLayerDown);
        assert_eq!(enp5.link_badge.label(), "LowerLayerDown");

        let enp6 = cards.iter().find(|c| c.name == "enp6s0").unwrap();
        assert!(enp6.speed_badge.is_none());
        assert_eq!(enp6.link_badge, NicLinkBadge::Dormant);

        let enp7 = cards.iter().find(|c| c.name == "enp7s0").unwrap();
        assert_eq!(enp7.link_badge, NicLinkBadge::Down);
        assert!(enp7.boot_totals_text.is_none());

        let _el = view(&ctx);
    }

    #[test]
    fn wifi_metadata_handles_bands_signal_tiers_bitrates_and_disconnected_state() {
        let disconnected = build_wifi_details_model(&WifiInfo {
            ssid: Some(String::from("   ")),
            signal_percent: Some(22),
            signal_dbm: Some(-84),
            frequency_mhz: Some(2_437),
            bitrate_kbps: Some(54_000),
        });
        assert!(!disconnected.is_connected);
        assert_eq!(disconnected.ssid_display, "Disconnected");
        assert_eq!(disconnected.signal_percent, Some(22));
        assert_eq!(disconnected.signal_tier, Some(WifiSignalTier::Weak));
        assert_eq!(disconnected.signal_dbm_text.as_deref(), Some("-84 dBm"));
        assert_eq!(
            disconnected.band_freq_text.as_deref(),
            Some("2.4 GHz (2437 MHz)")
        );
        assert_eq!(disconnected.bitrate_text.as_deref(), Some("54 Mbps"));

        let wifi6e = build_wifi_details_model(&WifiInfo {
            ssid: Some(String::from("Café-6E-ExtremelyLongNetworkNameForTesting")),
            signal_percent: Some(140),
            signal_dbm: None,
            frequency_mhz: Some(6_175),
            bitrate_kbps: Some(866_700),
        });
        assert!(wifi6e.is_connected);
        assert!(wifi6e.ssid_display.ends_with('…'));
        assert!(wifi6e.ssid_display.chars().count() <= MAX_SSID_CHARS);
        assert_eq!(wifi6e.signal_percent, Some(100));
        assert_eq!(wifi6e.signal_tier, Some(WifiSignalTier::Good));
        assert_eq!(wifi6e.band_freq_text.as_deref(), Some("6 GHz (6175 MHz)"));
        assert_eq!(wifi6e.bitrate_text.as_deref(), Some("866.7 Mbps"));

        let fair = build_wifi_details_model(&WifiInfo {
            ssid: None,
            signal_percent: Some(55),
            signal_dbm: Some(-68),
            frequency_mhz: Some(0),
            bitrate_kbps: Some(500),
        });
        assert_eq!(fair.ssid_display, "Disconnected");
        assert_eq!(fair.signal_tier, Some(WifiSignalTier::Fair));
        assert!(fair.band_freq_text.is_none());
        assert_eq!(fair.bitrate_text.as_deref(), Some("500 kbps"));
        assert_eq!(format_link_speed(2_500).as_deref(), Some("2.5 Gbps"));
        assert_eq!(format_link_speed(100).as_deref(), Some("100 Mbps"));
        assert!(format_link_speed(0).is_none());
    }

    #[test]
    fn empty_no_interfaces_and_all_filtered_out_states_render_cleanly() {
        let mut cfg = PulseConfig::default();
        let ui = TabUiState::new();

        // 1. No interfaces detected at all.
        let mut empty_snap = SystemSnapshot::default();
        empty_snap.network.total_rx_bytes_per_sec = f64::NAN;
        empty_snap.network.total_tx_bytes_per_sec = -42.0;
        let ctx_empty = make_ctx(&cfg, &empty_snap, &ui);
        let model_empty = build_net_tab_model(&ctx_empty);
        assert_eq!(model_empty.filter_bar.aggregate_rx_bps, 0.0);
        assert_eq!(model_empty.filter_bar.aggregate_tx_bps, 0.0);
        assert!(matches!(
            model_empty.body,
            NetTabBody::EmptyNoInterfaces { .. }
        ));
        drop(view(&ctx_empty));

        // 2. Interfaces exist, but all are hidden by Virtual & VPN filters.
        let mut hidden_snap = SystemSnapshot::default();
        hidden_snap.network.interfaces = vec![
            NetworkInterfaceSnapshot {
                name: String::from("lo"),
                kind: InterfaceKind::Loopback,
                is_virtual: true,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("docker0"),
                kind: InterfaceKind::Bridge,
                is_virtual: true,
                ..Default::default()
            },
            NetworkInterfaceSnapshot {
                name: String::from("tailscale0"),
                kind: InterfaceKind::Vpn,
                is_virtual: true,
                is_vpn: true,
                ..Default::default()
            },
        ];
        cfg.show_virtual_nics = false;
        cfg.show_vpn_nics = false;

        let ctx_hidden = make_ctx(&cfg, &hidden_snap, &ui);
        let model_hidden = build_net_tab_model(&ctx_hidden);
        assert_eq!(model_hidden.filter_bar.visible_count, 0);
        assert_eq!(model_hidden.filter_bar.total_count, 3);
        match &model_hidden.body {
            NetTabBody::EmptyFilteredOut { title, subtitle } => {
                assert_eq!(title, "All Interfaces Hidden");
                assert!(subtitle.contains("2 virtual"));
                assert!(subtitle.contains("1 VPN"));
            }
            other => panic!("expected EmptyFilteredOut, got {other:?}"),
        }
        let _el_hidden = view(&ctx_hidden);
    }

    #[test]
    fn compact_units_drops_only_single_sample_fallback_and_light_theme_render() {
        let mut cfg = PulseConfig::default();
        cfg.units.net = NetUnit::AutoCompact;
        cfg.units.size_standard = SizeStandard::Iec;

        let mut snap = SystemSnapshot::default();
        snap.network.total_rx_bytes_per_sec = 2.0 * 1024.0 * 1024.0;
        snap.network.total_tx_bytes_per_sec = 512.0 * 1024.0;
        snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("wlp2s0"),
            kind: InterfaceKind::Wifi,
            link_state: LinkState::Up,
            carrier: Some(true),
            rx_bytes_per_sec: 2.0 * 1024.0 * 1024.0,
            tx_bytes_per_sec: 512.0 * 1024.0,
            rx_drops: 7,
            wifi: Some(WifiInfo {
                ssid: Some(String::from("Lab-60G")),
                signal_percent: Some(0),
                signal_dbm: Some(-95),
                frequency_mhz: Some(60_480),
                bitrate_kbps: Some(0),
            }),
            ..Default::default()
        });

        // Empty `nic_histories` triggers single-sample fallback cleanly.
        let ui = TabUiState::new();
        let ctx = TabContext::new(
            &cfg,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_light(),
            &ui,
            true,
            false,
        );
        let model = build_net_tab_model(&ctx);
        assert_eq!(model.filter_bar.aggregate_rx_text, "↓2.0M");
        assert_eq!(model.filter_bar.aggregate_tx_text, "↑512.0K");

        let NetTabBody::Interfaces(ref cards) = model.body else {
            panic!("expected Wi-Fi card");
        };
        let card = &cards[0];
        let spark = card.sparkline.as_ref().expect("fallback sparkline present");
        assert_eq!(spark.rx_series.len(), 1);
        assert_eq!(spark.ceiling_text, "2.0M");

        let drops = card.errors_drops.as_ref().expect("drops counter present");
        assert_eq!(drops.label, "Drops");
        assert_eq!(drops.summary_text, "↓7  ↑0");
        assert!(!drops.is_critical);

        let wifi = card.wifi.as_ref().expect("Wi-Fi block present");
        assert_eq!(wifi.signal_percent, Some(0));
        assert_eq!(wifi.signal_tier, Some(WifiSignalTier::Weak));
        assert_eq!(wifi.band_freq_text.as_deref(), Some("60 GHz (60480 MHz)"));
        assert!(wifi.bitrate_text.is_none());
        assert_eq!(format_wifi_band_and_freq(915).as_deref(), Some("915 MHz"));

        drop(view(&ctx));
    }
}

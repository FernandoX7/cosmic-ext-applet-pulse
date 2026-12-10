// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure view-model construction, smart interface ordering, and Wi-Fi/rate formatting
//! for the Network detail tab.

use std::cmp::Ordering;

use pulse_config::{
    ModuleId, NetUnit, PresetSwatch, PulseConfig, ResolvedModuleColors, Rgba8, SizeStandard,
};
use pulse_telemetry::{InterfaceKind, LinkState, NetworkInterfaceSnapshot, WifiInfo};

use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_net_rate};
use crate::views::overview::storage_card::sanitize_rate;
use crate::views::tabs::{TabContext, truncate_ellipsis};
use crate::widgets::charts::{MAX_TAB_NET_SPARKLINES, SparklineSeries};

/// Minimum auto-scale ceiling (`64 KiB/s`) for per-NIC sparklines so idle keepalive traffic
/// does not pin the graph to full height.
const NIC_SPARKLINE_MIN_CEILING_BPS: f64 = 64.0 * 1024.0;

/// Maximum displayed character count for an interface name before UTF-8 ellipsis truncation.
const MAX_NIC_NAME_CHARS: usize = 16;

/// Maximum displayed character count for the `kind · driver` tag when a speed badge is shown.
const MAX_KIND_DRIVER_CHARS_WITH_SPEED: usize = 18;

/// Maximum displayed character count for the `kind · driver` tag when no speed badge is shown.
const MAX_KIND_DRIVER_CHARS_NO_SPEED: usize = 24;

/// Maximum displayed character count for a Wi-Fi SSID before UTF-8 ellipsis truncation.
pub(super) const MAX_SSID_CHARS: usize = 26;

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
pub(super) enum NicCategory {
    Physical,
    Vpn,
    Virtual,
}

/// Semantic operational link state badge displayed on each NIC diagnostic card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NicLinkBadge {
    Up,
    LowerLayerDown,
    Dormant,
    Down,
    Unknown,
}

impl NicLinkBadge {
    pub(super) fn label(self) -> String {
        match self {
            Self::Up => fl!("tab-net-link-up"),
            Self::LowerLayerDown => fl!("tab-net-link-lower-layer-down"),
            Self::Dormant => fl!("tab-net-link-dormant"),
            Self::Down => fl!("tab-net-link-down"),
            Self::Unknown => fl!("tab-net-link-unknown"),
        }
    }

    pub(super) const fn color(self, colors: &NetTabColors) -> Rgba8 {
        match self {
            Self::Up => colors.ok,
            Self::LowerLayerDown | Self::Dormant => colors.module.warn,
            Self::Down | Self::Unknown => colors.module.secondary_text,
        }
    }
}

/// Semantic Wi-Fi signal quality tier driving signal bar and percentage tinting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WifiSignalTier {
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

    pub(super) const fn color(self, colors: &NetTabColors) -> Rgba8 {
        match self {
            Self::Good => colors.ok,
            Self::Fair => colors.module.warn,
            Self::Weak => colors.module.critical,
        }
    }
}

/// WCAG-guarded color bundle resolved once per frame for the Network tab.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct NetTabColors {
    pub(super) module: ResolvedModuleColors,
    pub(super) rx: Rgba8,
    pub(super) tx: Rgba8,
    pub(super) ok: Rgba8,
    pub(super) accent: Rgba8,
}

/// Prepared dual-series RX/TX sparkline data and cache index (`0..MAX_TAB_NET_SPARKLINES`).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct NicSparklineModel {
    pub(super) cache_index: usize,
    pub(super) rx_series: SparklineSeries,
    pub(super) tx_series: SparklineSeries,
    #[allow(dead_code)]
    pub(super) ceiling_bps: f64,
    pub(super) ceiling_text: String,
}

/// Non-zero interface error and/or packet-drop counter readout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NicErrorCountersModel {
    pub(super) label: String,
    pub(super) summary_text: String,
    #[allow(dead_code)]
    pub(super) total_errors: u64,
    #[allow(dead_code)]
    pub(super) total_drops: u64,
    pub(super) is_critical: bool,
}

/// Pure presentation model for the optional Wi-Fi radio details block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct WifiDetailsModel {
    pub(super) ssid_display: String,
    #[allow(dead_code)]
    pub(super) ssid_full: Option<String>,
    pub(super) is_connected: bool,
    pub(super) signal_percent: Option<u8>,
    pub(super) signal_tier: Option<WifiSignalTier>,
    pub(super) signal_dbm_text: Option<String>,
    pub(super) band_freq_text: Option<String>,
    pub(super) bitrate_text: Option<String>,
}

/// Pure presentation model for a single visible NIC diagnostic card.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct NicCardModel {
    #[allow(dead_code)]
    pub(super) name: String,
    pub(super) display_name: String,
    pub(super) category: NicCategory,
    #[allow(dead_code)]
    pub(super) is_primary: bool,
    pub(super) kind_driver_tag: String,
    pub(super) speed_badge: Option<String>,
    pub(super) link_badge: NicLinkBadge,
    #[allow(dead_code)]
    pub(super) rx_bps: f64,
    #[allow(dead_code)]
    pub(super) tx_bps: f64,
    pub(super) rx_rate_text: String,
    pub(super) tx_rate_text: String,
    pub(super) sparkline: Option<NicSparklineModel>,
    pub(super) session_rx_bytes: u64,
    pub(super) session_tx_bytes: u64,
    pub(super) session_totals_text: String,
    #[allow(dead_code)]
    pub(super) boot_rx_bytes: u64,
    #[allow(dead_code)]
    pub(super) boot_tx_bytes: u64,
    pub(super) boot_totals_text: Option<String>,
    pub(super) errors_drops: Option<NicErrorCountersModel>,
    pub(super) wifi: Option<WifiDetailsModel>,
    /// `true` when the interface is offline (`Down` / `No Carrier`) with zero active traffic
    /// or session counters, allowing a compact collapsed card without a blank 30 px sparkline.
    pub(super) is_collapsed_offline: bool,
}

/// Pure presentation model for the top aggregate throughput & NIC filter bar.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct FilterBarModel {
    #[allow(dead_code)]
    pub(super) aggregate_rx_bps: f64,
    #[allow(dead_code)]
    pub(super) aggregate_tx_bps: f64,
    pub(super) aggregate_rx_text: String,
    pub(super) aggregate_tx_text: String,
    pub(super) summary_caption: String,
    #[allow(dead_code)]
    pub(super) physical_count: usize,
    #[allow(dead_code)]
    pub(super) virtual_count: usize,
    #[allow(dead_code)]
    pub(super) vpn_count: usize,
    pub(super) visible_count: usize,
    pub(super) total_count: usize,
    pub(super) show_virtual_nics: bool,
    pub(super) show_vpn_nics: bool,
    pub(super) virtual_pill_label: String,
    pub(super) virtual_pill_a11y: String,
    pub(super) vpn_pill_label: String,
    pub(super) vpn_pill_a11y: String,
}

/// Content state rendered below (or instead of) the top aggregate & filter bar.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum NetTabBody {
    Interfaces(Vec<NicCardModel>),
    EmptyNoInterfaces { title: String, subtitle: String },
    EmptyFilteredOut { title: String, subtitle: String },
}

/// Complete, pure, unit-testable view model for `TabId::Network`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct NetTabModel {
    pub(super) colors: NetTabColors,
    pub(super) filter_bar: FilterBarModel,
    pub(super) body: NetTabBody,
}

struct NicSortEntry<'a> {
    tier: u8,
    kind_rank: u8,
    speed_mbps: u32,
    nic: &'a NetworkInterfaceSnapshot,
}

fn compare_nic_sort_entries(a: &NicSortEntry<'_>, b: &NicSortEntry<'_>) -> Ordering {
    a.tier
        .cmp(&b.tier)
        .then_with(|| a.kind_rank.cmp(&b.kind_rank))
        .then_with(|| b.speed_mbps.cmp(&a.speed_mbps))
        .then_with(|| a.nic.name.cmp(&b.nic.name))
}

fn collect_sorted_visible_nics<'a>(
    interfaces: &'a [NetworkInterfaceSnapshot],
    config: &PulseConfig,
    primary_name: Option<&str>,
) -> Vec<NicSortEntry<'a>> {
    let mut visible: Vec<NicSortEntry<'_>> = interfaces
        .iter()
        .filter(|nic| is_nic_visible(nic, config))
        .map(|nic| NicSortEntry {
            tier: smart_sort_tier(nic, primary_name),
            kind_rank: kind_sort_rank(nic.kind),
            speed_mbps: nic.speed_mbps.unwrap_or(0),
            nic,
        })
        .collect();
    visible.sort_unstable_by(compare_nic_sort_entries);
    visible
}

pub(super) fn build_net_tab_model(ctx: &TabContext<'_>) -> NetTabModel {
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
    let visible = collect_sorted_visible_nics(&net.interfaces, ctx.config, primary_name);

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
            .map(|(idx, entry)| build_nic_card_model(ctx, entry.nic, idx, primary_name))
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

    let (session_down_bytes, session_up_bytes) = ctx.ui_state.nic_session_bytes(nic);
    let is_collapsed_offline = matches!(
        link_badge,
        NicLinkBadge::Down | NicLinkBadge::LowerLayerDown
    ) && rx_bps == 0.0
        && tx_bps == 0.0
        && session_down_bytes == 0
        && session_up_bytes == 0;

    let sparkline = if !is_collapsed_offline && visible_idx < MAX_TAB_NET_SPARKLINES {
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
    let wifi = nic
        .wifi
        .as_ref()
        .map(|w| build_wifi_details_model_with_link(w, nic.link_state));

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
        is_collapsed_offline,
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

#[cfg(test)]
pub(super) fn build_wifi_details_model(wifi: &WifiInfo) -> WifiDetailsModel {
    build_wifi_details_model_with_link(wifi, LinkState::Down)
}

pub(super) fn build_wifi_details_model_with_link(
    wifi: &WifiInfo,
    link_state: LinkState,
) -> WifiDetailsModel {
    let ssid_full = wifi
        .ssid
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let has_radio_link = link_state == LinkState::Up;
    let is_connected = ssid_full.is_some() || has_radio_link;
    let ssid_display = match ssid_full.as_deref() {
        Some(s) => truncate_ellipsis(s, MAX_SSID_CHARS),
        None if has_radio_link => fl!("tab-net-wifi-hidden"),
        None => fl!("tab-net-wifi-disconnected"),
    };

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

/// Deterministic smart ordering tier:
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

pub(super) fn format_link_speed(speed_mbps: u32) -> Option<String> {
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

pub(super) fn format_wifi_band_and_freq(freq_mhz: u32) -> Option<String> {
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

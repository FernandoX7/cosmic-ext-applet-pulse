// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use pulse_config::{NetUnit, SizeStandard};
use pulse_telemetry::{InterfaceKind, LinkState, NetworkInterfaceSnapshot, WifiInfo};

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
    assert_eq!(enp5.link_badge.label(), "No Carrier");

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

#[test]
fn hidden_ssid_wifi_up_and_offline_idle_nic_collapse_cleanly() {
    let hidden = build_wifi_details_model_with_link(
        &WifiInfo {
            ssid: None,
            signal_percent: Some(74),
            signal_dbm: Some(-61),
            frequency_mhz: Some(5_180),
            bitrate_kbps: Some(433_300),
        },
        LinkState::Up,
    );
    assert!(hidden.is_connected);
    assert_eq!(hidden.ssid_display, "Hidden Network");
    assert_eq!(hidden.signal_tier, Some(WifiSignalTier::Good));

    let cfg = PulseConfig::default();
    let mut snap = SystemSnapshot::default();
    snap.network.interfaces.push(NetworkInterfaceSnapshot {
        name: String::from("enp3s0"),
        kind: InterfaceKind::Ethernet,
        link_state: LinkState::Down,
        carrier: Some(false),
        rx_bytes_per_sec: 0.0,
        tx_bytes_per_sec: 0.0,
        ..Default::default()
    });
    let ui = TabUiState::new();
    let ctx = make_ctx(&cfg, &snap, &ui);
    let model = build_net_tab_model(&ctx);
    let NetTabBody::Interfaces(ref cards) = model.body else {
        panic!("expected offline card");
    };
    assert_eq!(cards.len(), 1);
    assert!(cards[0].is_collapsed_offline);
    assert!(cards[0].sparkline.is_none());
    drop(view(&ctx));
}

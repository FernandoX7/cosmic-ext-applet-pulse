// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use std::sync::Arc;
use std::time::{Duration, Instant};

use cosmic::applet::cosmic_panel_config::CosmicPanelBackground;
use cosmic::applet::token::subscription::{TokenRequest, TokenUpdate};
use cosmic::cctk::sctk::reexports::calloop;
use cosmic::iced::window;
use cosmic::{Application as _, Core};
use pulse_config::{ClickBehavior, PollMask, PulseConfig, Rgba8, TabId, ThemeContext};
use pulse_telemetry::{CoretempMode, HistoryPoint, SystemSnapshot};

use crate::bridge::BridgeEvent;
use crate::model::build_panel_frame;
use crate::top_bar::compute_panel_budget_px;
use crate::views::settings::{SettingsMessage, SettingsState, SettingsTab};
use crate::views::tabs::{HistoryRange, TabUiState};
use crate::widgets::charts::OverviewChartCaches;

use super::update::navigation::{NavAction, PopoverNavState};
use super::update::popup::{
    MonitorLaunchAction, TokenUpdateAction, apply_popup_anchor_dimensions,
    build_system_monitor_command,
};
use super::update::telemetry::{apply_popup_state, should_accept_bridge_frame};
use super::update::{ThemeAppearance, apply_panel_background, apply_theme_appearance_change};
use super::*;

#[test]
fn click_behavior_resolves_overview_default_and_jump_to_pill_tab() {
    assert_eq!(
        resolve_click_target_tab(ClickBehavior::OpenOverview, Some(TabId::Gpu)),
        TabId::Overview
    );
    assert_eq!(
        resolve_click_target_tab(ClickBehavior::OpenOverview, None),
        TabId::Overview
    );
    assert_eq!(
        resolve_click_target_tab(ClickBehavior::JumpToTab(TabId::Cpu), Some(TabId::Gpu)),
        TabId::Gpu
    );
    assert_eq!(
        resolve_click_target_tab(ClickBehavior::JumpToTab(TabId::Sensors), None),
        TabId::Sensors
    );
}

#[test]
fn panel_custom_background_updates_backdrop_and_darkness_flag() {
    let dark_ctx = ThemeContext::cosmic_dark();
    let light_panel =
        apply_panel_background(dark_ctx, &CosmicPanelBackground::Color([0.95, 0.95, 0.95]));
    assert!(!light_panel.is_dark);
    assert_eq!(light_panel.bg_base, Rgba8::rgb(242, 242, 242));

    let dark_panel = apply_panel_background(
        ThemeContext::cosmic_light(),
        &CosmicPanelBackground::Color([0.08, 0.08, 0.10]),
    );
    assert!(dark_panel.is_dark);
}

#[test]
fn popover_nav_open_overview_uses_unified_toggle_without_single_pill_highlight() {
    let mut nav = PopoverNavState::default();
    let popup_id = window::Id::unique();

    // Clicking GPU pill under OpenOverview opens Overview with no single-pill highlight.
    assert_eq!(
        nav.on_pill_clicked(2, TabId::Gpu, ClickBehavior::OpenOverview),
        NavAction::Open {
            tab: TabId::Overview,
            active_pill: None,
        }
    );
    nav.on_opened(popup_id, TabId::Overview, None);
    assert!(nav.is_open());
    assert_eq!(nav.active_pill, None);

    // Switching tabs inside popover keeps active_pill cleared under OpenOverview.
    assert_eq!(
        nav.on_select_tab(TabId::Memory, ClickBehavior::OpenOverview),
        NavAction::Resync
    );
    assert_eq!(nav.active_tab, TabId::Memory);
    assert_eq!(nav.active_pill, None);

    // Selecting the already-active tab is a no-op.
    assert_eq!(
        nav.on_select_tab(TabId::Memory, ClickBehavior::OpenOverview),
        NavAction::None
    );

    // Clicking any pill while open under OpenOverview closes the popover cleanly.
    assert_eq!(
        nav.on_pill_clicked(0, TabId::Cpu, ClickBehavior::OpenOverview),
        NavAction::Close(popup_id)
    );
    assert!(!nav.is_open());
    assert_eq!(nav.active_pill, None);
}

#[test]
fn popover_nav_jump_to_tab_switches_pills_handles_shared_tab_and_reclick_closes() {
    let mut nav = PopoverNavState::default();
    let popup_id = window::Id::unique();
    let jump = ClickBehavior::default();
    assert_eq!(jump, ClickBehavior::JumpToTab(TabId::Overview));

    // First click on CPU pill (0) opens directly on CPU tab.
    assert_eq!(
        nav.on_pill_clicked(0, TabId::Cpu, jump),
        NavAction::Open {
            tab: TabId::Cpu,
            active_pill: Some(0),
        }
    );
    nav.on_opened(popup_id, TabId::Cpu, Some(0));

    // Clicking GPU pill (2) while open switches tab & active_pill in-place without closing.
    assert_eq!(nav.on_pill_clicked(2, TabId::Gpu, jump), NavAction::Resync);
    assert_eq!(nav.active_tab, TabId::Gpu);
    assert_eq!(nav.active_pill, Some(2));

    // Clicking Temps pill (3) switches to Sensors; clicking sibling Fans pill (4) targeting the
    // same Sensors tab stays open and shifts active_pill without a redundant Resync.
    assert_eq!(
        nav.on_pill_clicked(3, TabId::Sensors, jump),
        NavAction::Resync
    );
    assert_eq!(nav.active_tab, TabId::Sensors);
    assert_eq!(nav.active_pill, Some(3));
    assert_eq!(
        nav.on_pill_clicked(4, TabId::Sensors, jump),
        NavAction::None
    );
    assert!(nav.is_open());
    assert_eq!(nav.active_tab, TabId::Sensors);
    assert_eq!(nav.active_pill, Some(4));

    // Selecting Settings tab inside popover clears stale active_pill so clicking
    // Memory pill jumps straight to Memory rather than closing.
    assert_eq!(nav.on_select_tab(TabId::Settings, jump), NavAction::Resync);
    assert_eq!(nav.active_tab, TabId::Settings);
    assert_eq!(nav.active_pill, None);

    assert_eq!(
        nav.on_pill_clicked(5, TabId::Memory, jump),
        NavAction::Resync
    );
    assert_eq!(nav.active_tab, TabId::Memory);
    assert_eq!(nav.active_pill, Some(5));

    // Re-clicking the active Memory pill (5) now closes the popover.
    assert_eq!(
        nav.on_pill_clicked(5, TabId::Memory, jump),
        NavAction::Close(popup_id)
    );
    assert!(!nav.is_open());
    assert_eq!(nav.active_pill, None);
}

#[test]
fn popover_nav_sync_active_pill_tracks_tabs_shared_pills_reorders_shedding_and_modes() {
    let mut nav = PopoverNavState::default();
    let popup_id = window::Id::unique();
    let jump = ClickBehavior::JumpToTab(TabId::Overview);
    let visible = [
        (0, TabId::Cpu),
        (2, TabId::Gpu),
        (4, TabId::Sensors),
        (5, TabId::Sensors),
        (6, TabId::Memory),
    ];

    // Closed popover never highlights a pill.
    nav.sync_active_pill_for_visible(jump, visible);
    assert_eq!(nav.active_pill, None);

    // Open on CPU (0), then switch to GPU inside popover -> highlight syncs to GPU (2).
    nav.on_opened(popup_id, TabId::Cpu, Some(0));
    assert_eq!(nav.on_select_tab(TabId::Gpu, jump), NavAction::Resync);
    nav.sync_active_pill_for_visible(jump, visible);
    assert_eq!(nav.active_pill, Some(2));

    // Selecting Overview or a tab without a visible pill clears active_pill cleanly.
    assert_eq!(nav.on_select_tab(TabId::Overview, jump), NavAction::Resync);
    nav.sync_active_pill_for_visible(jump, visible);
    assert_eq!(nav.active_pill, None);

    assert_eq!(nav.on_select_tab(TabId::Power, jump), NavAction::Resync);
    nav.sync_active_pill_for_visible(jump, visible);
    assert_eq!(nav.active_pill, None);

    // Shared-tab pills: clicking Fans (5) keeps (5) highlighted across syncs instead of snapping
    // back to Temps (4), while reordering Sensors to index 1 follows it cleanly.
    assert_eq!(
        nav.on_pill_clicked(5, TabId::Sensors, jump),
        NavAction::Resync
    );
    nav.sync_active_pill_for_visible(jump, visible);
    assert_eq!(nav.active_pill, Some(5));

    let reordered = [(0, TabId::Cpu), (1, TabId::Sensors), (2, TabId::Gpu)];
    nav.sync_active_pill_for_visible(jump, reordered);
    assert_eq!(nav.active_pill, Some(1));

    // Space-shedding the active Sensors pill clears active_pill cleanly.
    let shed = [(0, TabId::Cpu), (2, TabId::Gpu)];
    nav.sync_active_pill_for_visible(jump, shed);
    assert_eq!(nav.active_pill, None);

    // Switching live to OpenOverview clears active_pill even when a matching pill is visible.
    nav.on_opened(popup_id, TabId::Gpu, Some(2));
    nav.sync_active_pill_for_visible(ClickBehavior::OpenOverview, visible);
    assert_eq!(nav.active_pill, None);
}

#[test]
fn popover_nav_handles_fallback_and_unrelated_close_events() {
    let mut nav = PopoverNavState::default();
    let popup_id = window::Id::unique();
    let stale_id = window::Id::unique();
    let jump = ClickBehavior::JumpToTab(TabId::Sensors);

    // Fallback click uses JumpToTab's configured fallback tab.
    assert_eq!(
        nav.on_fallback_clicked(jump),
        NavAction::Open {
            tab: TabId::Sensors,
            active_pill: None,
        }
    );
    nav.on_opened(popup_id, TabId::Sensors, Some(6));

    // Unrelated PopupClosed event must NOT tear down the live popup.
    assert!(!nav.on_popup_closed(stale_id));
    assert!(nav.is_open());

    // Matching PopupClosed event clears state cleanly.
    assert!(nav.on_popup_closed(popup_id));
    assert!(!nav.is_open());
    assert_eq!(nav.on_close_requested(), None);
}

#[test]
fn popup_anchor_dimensions_adapt_to_horizontal_and_vertical_panels() {
    let mut horiz = cosmic::iced::Rectangle {
        x: 0,
        y: 0,
        width: 32,
        height: 32,
    };
    apply_popup_anchor_dimensions(&mut horiz, true, 248.4);
    assert_eq!(horiz.width, 248);
    assert_eq!(horiz.height, 32);

    let mut vert = cosmic::iced::Rectangle {
        x: 0,
        y: 0,
        width: 36,
        height: 36,
    };
    apply_popup_anchor_dimensions(&mut vert, false, 214.6);
    assert_eq!(vert.width, 36);
    assert_eq!(vert.height, 215);

    // Fallback icon (0.0 major extent) leaves single-icon anchor intact.
    apply_popup_anchor_dimensions(&mut vert, false, 0.0);
    assert_eq!(vert.height, 215);

    // Extreme values clamp cleanly into [16, 4096].
    apply_popup_anchor_dimensions(&mut vert, false, 4.0);
    assert_eq!(vert.height, 16);
    apply_popup_anchor_dimensions(&mut horiz, true, 9999.0);
    assert_eq!(horiz.width, 4096);
}

#[test]
fn bridge_frame_filters_stale_generations_and_preserves_open_popup_snapshot() {
    assert!(should_accept_bridge_frame(3, 3));
    assert!(!should_accept_bridge_frame(2, 3));
    assert!(!should_accept_bridge_frame(4, 3));

    let mut slot: Option<Box<SystemSnapshot>> = None;
    let mut hist: Vec<HistoryPoint> = Vec::new();
    let mut snap1 = SystemSnapshot::default();
    snap1.cpu.usage_percent = Some(42.0);
    let h1 = vec![HistoryPoint::from_snapshot(&snap1)];
    let mut snap2 = SystemSnapshot::default();
    snap2.cpu.usage_percent = Some(77.0);
    let h2 = vec![
        HistoryPoint::from_snapshot(&snap1),
        HistoryPoint::from_snapshot(&snap2),
    ];

    // Closed popover ignores snapshots & history.
    assert!(!apply_popup_state(
        &mut slot,
        &mut hist,
        false,
        false,
        Some(Box::new(snap1.clone())),
        Some(h1.clone()),
    ));
    assert!(slot.is_none());
    assert_eq!(hist.len(), 0);

    // Open popover accepts fresh snapshot & history.
    assert!(apply_popup_state(
        &mut slot,
        &mut hist,
        true,
        false,
        Some(Box::new(snap1)),
        Some(h1),
    ));
    assert_eq!(slot.as_ref().and_then(|s| s.cpu.usage_percent), Some(42.0));
    assert_eq!(hist.len(), 1);

    // Stale in-flight closed-state `None` frame must NOT wipe an open popover's snapshot.
    assert!(!apply_popup_state(
        &mut slot, &mut hist, true, false, None, None
    ));
    assert_eq!(slot.as_ref().and_then(|s| s.cpu.usage_percent), Some(42.0));
    assert_eq!(hist.len(), 1);

    // Paused popover freezes current snapshot & history without dropping them.
    assert!(!apply_popup_state(
        &mut slot,
        &mut hist,
        true,
        true,
        Some(Box::new(snap2.clone())),
        Some(h2.clone()),
    ));
    assert_eq!(slot.as_ref().and_then(|s| s.cpu.usage_percent), Some(42.0));
    assert_eq!(hist.len(), 1);

    // Unpaused open-state snapshot replaces cleanly.
    assert!(apply_popup_state(
        &mut slot,
        &mut hist,
        true,
        false,
        Some(Box::new(snap2)),
        Some(h2),
    ));
    assert_eq!(slot.as_ref().and_then(|s| s.cpu.usage_percent), Some(77.0));
    assert_eq!(hist.len(), 2);
}

#[test]
fn theme_appearance_changes_bump_generation_and_clear_overview_caches() {
    let mut appearance = ThemeAppearance {
        panel: ThemeContext::cosmic_dark(),
        popup: ThemeContext::cosmic_dark(),
        is_high_contrast: false,
        frosted_applets: false,
    };
    let mut generation = 0_u64;
    let mut caches = OverviewChartCaches::new();
    let snap = SystemSnapshot::default();
    let hist = vec![HistoryPoint::from_snapshot(&snap)];

    // Seed caches on generation 0; identical snapshot produces zero invalidation.
    let _ = caches.invalidate_for_update(&snap, &hist, generation);
    assert!(!caches.invalidate_for_update(&snap, &hist, generation).any());

    // Identical appearance is a no-op (does not churn generation or clear caches).
    let same = appearance;
    assert!(!apply_theme_appearance_change(
        &mut appearance,
        same,
        &mut generation,
        &mut caches,
    ));
    assert_eq!(generation, 0);
    assert!(!caches.invalidate_for_update(&snap, &hist, generation).any());

    // 1. Dark -> Light desktop transition while panel stays locked to Dark.
    let light_desktop = ThemeAppearance {
        panel: ThemeContext::cosmic_dark(),
        popup: ThemeContext::cosmic_light(),
        is_high_contrast: false,
        frosted_applets: false,
    };
    assert!(apply_theme_appearance_change(
        &mut appearance,
        light_desktop,
        &mut generation,
        &mut caches,
    ));
    assert_eq!(generation, 1);
    let after_light = caches.invalidate_for_update(&snap, &hist, generation);
    assert!(after_light.cpu_sparkline && after_light.memory_donut);

    // 2. Accent color change.
    let mut accent_changed = appearance;
    accent_changed.popup.accent = Rgba8::rgb(0xFF, 0x66, 0x33);
    assert!(apply_theme_appearance_change(
        &mut appearance,
        accent_changed,
        &mut generation,
        &mut caches,
    ));
    assert_eq!(generation, 2);
    assert!(
        caches
            .invalidate_for_update(&snap, &hist, generation)
            .gpu_sparkline
    );

    // 3. High-Contrast toggle (even if base palette colors match).
    let mut hc_enabled = appearance;
    hc_enabled.is_high_contrast = true;
    assert!(apply_theme_appearance_change(
        &mut appearance,
        hc_enabled,
        &mut generation,
        &mut caches,
    ));
    assert_eq!(generation, 3);
    assert!(
        caches
            .invalidate_for_update(&snap, &hist, generation)
            .fan_gauges[0]
    );

    // 4. Frosted Glass (`frosted_applets`) toggle.
    let mut frosted = appearance;
    frosted.frosted_applets = true;
    assert!(apply_theme_appearance_change(
        &mut appearance,
        frosted,
        &mut generation,
        &mut caches,
    ));
    assert_eq!(generation, 4);
    assert!(
        caches
            .invalidate_for_update(&snap, &hist, generation)
            .storage_mount_bars[5]
    );
}

fn test_applet() -> PulseApplet {
    let config = Arc::new(PulseConfig::default());
    let appearance = ThemeAppearance {
        panel: ThemeContext::cosmic_dark(),
        popup: ThemeContext::cosmic_dark(),
        is_high_contrast: false,
        frosted_applets: false,
    };
    let empty_snap = SystemSnapshot::default();
    let empty_ring = pulse_telemetry::RingBuffer::with_capacity(0);
    let (panel_frame, _, _) =
        build_panel_frame(&empty_snap, &empty_ring, &config, appearance.panel, 0);

    let core = Core::default();
    let initial_fit = compute_top_bar_fit(&core, &config, false, None);
    let last_synced_bounds = core.applet.suggested_bounds;
    let mut color_studio = crate::widgets::color_studio::ColorStudioState::default();
    color_studio.sync_from_config(appearance.panel, &config.theme);
    let settings_ui = SettingsState {
        sysmon_cmd_draft: config.system_monitor_command.clone().unwrap_or_default(),
        color_studio,
        panel_fit: Some(initial_fit),
        ..SettingsState::default()
    };

    PulseApplet {
        core,
        nav: PopoverNavState::default(),
        config,
        config_handler: None,
        config_dirty: false,
        config_save_seq: 0,
        last_local_save_at: None,
        allow_disk_persist: false,
        appearance,
        render_generation: 0,
        poller: None,
        panel_frame,
        visual_caches: Vec::new(),
        overview_caches: OverviewChartCaches::new(),
        popup_snapshot: None,
        popup_history: Vec::new(),
        popup_history_300s: Vec::new(),
        tab_ui: TabUiState::new(),
        paused: false,
        settings_ui,
        token_tx: None,
        monitor_launch_seq: 0,
        pending_monitor_launch: None,
        popup_safe_budget_px: None,
        last_synced_bounds,
    }
}

fn drain_calloop_channel(rx: calloop::channel::Channel<TokenRequest>) -> (Vec<TokenRequest>, bool) {
    let mut event_loop =
        calloop::EventLoop::<(Vec<TokenRequest>, bool)>::try_new().expect("calloop event loop");
    event_loop
        .handle()
        .insert_source(rx, |event, (), state| match event {
            calloop::channel::Event::Msg(req) => state.0.push(req),
            calloop::channel::Event::Closed => state.1 = true,
        })
        .expect("insert channel source");

    let mut state = (Vec::new(), false);
    event_loop
        .dispatch(Some(Duration::from_millis(5)), &mut state)
        .expect("dispatch calloop channel");
    state
}

#[test]
fn system_monitor_command_construction_for_native_and_flatpak() {
    assert!(!crate::sandbox::detect_flatpak(false, false));
    assert!(crate::sandbox::detect_flatpak(true, false));
    assert!(crate::sandbox::detect_flatpak(false, true));

    // Native without token.
    let native_no_tok = build_system_monitor_command("cosmic-monitor", false, None);
    assert_eq!(native_no_tok.program, "cosmic-monitor");
    assert_eq!(native_no_tok.args, Vec::<String>::new());
    assert_eq!(native_no_tok.envs, Vec::<(&str, String)>::new());

    // Native with blank/whitespace token treats token as absent.
    let native_blank = build_system_monitor_command("cosmic-monitor", false, Some("   "));
    assert_eq!(native_blank.envs, Vec::<(&str, String)>::new());

    // Native with valid XDG activation token sets both env vars.
    let native_with_tok =
        build_system_monitor_command("cosmic-monitor", false, Some("xdg-token-42"));
    assert_eq!(native_with_tok.program, "cosmic-monitor");
    assert_eq!(native_with_tok.args, Vec::<String>::new());
    assert_eq!(
        native_with_tok.envs,
        vec![
            ("XDG_ACTIVATION_TOKEN", String::from("xdg-token-42")),
            ("DESKTOP_STARTUP_ID", String::from("xdg-token-42")),
        ]
    );

    // Flatpak without token spawns via `flatpak-spawn --host cosmic-monitor`.
    let flatpak_no_tok = build_system_monitor_command("cosmic-monitor", true, None);
    assert_eq!(flatpak_no_tok.program, "flatpak-spawn");
    assert_eq!(flatpak_no_tok.args, vec!["--host", "cosmic-monitor"]);
    assert_eq!(flatpak_no_tok.envs, Vec::<(&str, String)>::new());

    // Flatpak with token forwards both env vars via `--env=...` before `cosmic-monitor`.
    let flatpak_with_tok =
        build_system_monitor_command("cosmic-monitor", true, Some("xdg-token-99"));
    assert_eq!(flatpak_with_tok.program, "flatpak-spawn");
    assert_eq!(
        flatpak_with_tok.args,
        vec![
            "--host",
            "--env=XDG_ACTIVATION_TOKEN=xdg-token-99",
            "--env=DESKTOP_STARTUP_ID=xdg-token-99",
            "cosmic-monitor",
        ]
    );
    assert_eq!(flatpak_with_tok.envs, Vec::<(&str, String)>::new());

    // Custom command override splits ASCII whitespace arguments cleanly (never `sh -c`).
    let custom_native =
        build_system_monitor_command("  btop   --utf-force  --preset 1 ", false, None);
    assert_eq!(custom_native.program, "btop");
    assert_eq!(custom_native.args, vec!["--utf-force", "--preset", "1"]);

    let custom_flatpak = build_system_monitor_command("htop --tree", true, Some("tok-7"));
    assert_eq!(custom_flatpak.program, "flatpak-spawn");
    assert_eq!(
        custom_flatpak.args,
        vec![
            "--host",
            "--env=XDG_ACTIVATION_TOKEN=tok-7",
            "--env=DESKTOP_STARTUP_ID=tok-7",
            "htop",
            "--tree",
        ]
    );
}

#[test]
fn finish_popup_close_clears_token_tx_and_closes_calloop_channel() {
    let mut applet = test_applet();
    let popup_id = window::Id::unique();
    applet.nav.on_opened(popup_id, TabId::Overview, None);

    let (tx, rx) = calloop::channel::channel::<TokenRequest>();
    assert_eq!(
        applet.handle_activation_token_update(TokenUpdate::Init(tx)),
        TokenUpdateAction::None
    );
    assert!(applet.token_tx.is_some());

    // Closing the popup MUST clear `token_tx` so `wayland_handler` receives `Event::Closed`
    // and terminates its OS thread + Wayland connection cleanly.
    applet.nav.clear_closed();
    applet.finish_popup_close();
    assert!(applet.token_tx.is_none());

    let (msgs, closed) = drain_calloop_channel(rx);
    assert_eq!(msgs.len(), 0);
    assert!(
        closed,
        "dropping token_tx in finish_popup_close must close the calloop channel"
    );
}

#[test]
fn stale_token_init_while_closed_is_dropped_immediately() {
    let mut applet = test_applet();
    assert!(!applet.nav.is_open());

    let (tx, rx) = calloop::channel::channel::<TokenRequest>();
    assert_eq!(
        applet.handle_activation_token_update(TokenUpdate::Init(tx)),
        TokenUpdateAction::None
    );
    assert!(applet.token_tx.is_none());

    let (msgs, closed) = drain_calloop_channel(rx);
    assert_eq!(msgs.len(), 0);
    assert!(
        closed,
        "stale TokenUpdate::Init while popup is closed must drop sender immediately"
    );
}

#[test]
fn system_monitor_launch_token_flow_handles_token_timeout_dedup_and_fallbacks() {
    let mut applet = test_applet();
    let popup_id = window::Id::unique();
    applet.nav.on_opened(popup_id, TabId::Overview, None);

    // 1. Without an initialized `token_tx`, launch proceeds cleanly without a token.
    assert_eq!(
        applet.begin_system_monitor_launch(),
        MonitorLaunchAction::SpawnNow(None)
    );

    // 2. With live `token_tx`, clicking sends a `TokenRequest` and awaits token/timeout.
    let (tx, rx) = calloop::channel::channel::<TokenRequest>();
    assert_eq!(
        applet.handle_activation_token_update(TokenUpdate::Init(tx)),
        TokenUpdateAction::None
    );
    let action = applet.begin_system_monitor_launch();
    let MonitorLaunchAction::AwaitToken { exec_tag } = action else {
        panic!("expected AwaitToken, got {action:?}");
    };
    assert_eq!(exec_tag, "cosmic-monitor#1");

    // Rapid duplicate click while awaiting token is debounced.
    assert_eq!(
        applet.begin_system_monitor_launch(),
        MonitorLaunchAction::AlreadyPending
    );

    // Compositor reply delivers the token and clears pending state.
    assert_eq!(
        applet.handle_activation_token_update(TokenUpdate::ActivationToken {
            token: Some(String::from("tok-live-1")),
            exec: exec_tag.clone(),
        }),
        TokenUpdateAction::SpawnSystemMonitor(Some(String::from("tok-live-1")))
    );

    // Subsequent fallback timeout for the same sequence is ignored (no double-launch).
    assert_eq!(
        applet.handle_activation_token_update(TokenUpdate::ActivationToken {
            token: None,
            exec: exec_tag,
        }),
        TokenUpdateAction::None
    );

    // 3. `TokenUpdate::Finished` while waiting falls back to spawning without token.
    let MonitorLaunchAction::AwaitToken { exec_tag: exec2 } = applet.begin_system_monitor_launch()
    else {
        panic!("expected second AwaitToken");
    };
    assert_eq!(exec2, "cosmic-monitor#2");
    assert_eq!(
        applet.handle_activation_token_update(TokenUpdate::Finished),
        TokenUpdateAction::SpawnSystemMonitor(None)
    );
    assert!(applet.token_tx.is_none());

    // Verify both `TokenRequest` messages were sent with canonical `APP_ID`.
    let (reqs, closed) = drain_calloop_channel(rx);
    assert!(closed);
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].app_id, APP_ID);
    assert_eq!(reqs[0].exec, "cosmic-monitor#1");
    assert_eq!(reqs[1].app_id, APP_ID);
    assert_eq!(reqs[1].exec, "cosmic-monitor#2");

    // 4. If the receiver side already closed, `tx.send` fails and falls back cleanly.
    let (dead_tx, dead_rx) = calloop::channel::channel::<TokenRequest>();
    drop(dead_rx);
    assert_eq!(
        applet.handle_activation_token_update(TokenUpdate::Init(dead_tx)),
        TokenUpdateAction::None
    );
    assert_eq!(
        applet.begin_system_monitor_launch(),
        MonitorLaunchAction::SpawnNow(None)
    );
    assert!(applet.token_tx.is_none());
}

#[test]
fn tab_ui_messages_bridge_frame_and_popup_close_preserve_zero_leak_state() {
    let mut applet = test_applet();
    let popup_id = window::Id::unique();
    applet.nav.on_opened(popup_id, TabId::Cpu, None);

    let _ = applet.update(Message::SetCpuHistoryRange(HistoryRange::Min5));
    assert_eq!(applet.tab_ui.cpu_history_range, HistoryRange::Min5);

    let _ = applet.update(Message::SetMemoryHistoryRange(HistoryRange::Min5));
    assert_eq!(applet.tab_ui.memory_history_range, HistoryRange::Min5);

    let _ = applet.update(Message::SelectGpu(String::from("0000:02:00.0")));
    assert_eq!(
        applet.tab_ui.selected_gpu_key.as_deref(),
        Some("0000:02:00.0")
    );

    let _ = applet.update(Message::Settings(SettingsMessage::ToggleShowVirtualNics(
        true,
    )));
    assert!(applet.config.show_virtual_nics);

    let _ = applet.update(Message::Settings(SettingsMessage::ToggleShowVpnNics(false)));
    assert!(!applet.config.show_vpn_nics);

    // Bridge frame populates 300s history, per-disk/NIC rolling histories, and clears smart_refreshing.
    applet.tab_ui.smart_refreshing = true;
    let mut snap = SystemSnapshot::default();
    snap.storage.disks.push(pulse_telemetry::DiskIoSnapshot {
        name: String::from("nvme0n1"),
        read_bytes_per_sec: 4096.0,
        write_bytes_per_sec: 1024.0,
        ..Default::default()
    });
    snap.network
        .interfaces
        .push(pulse_telemetry::NetworkInterfaceSnapshot {
            name: String::from("enp1s0"),
            rx_bytes_per_sec: 2048.0,
            tx_bytes_per_sec: 512.0,
            rx_bytes_total: 1000,
            tx_bytes_total: 500,
            ..Default::default()
        });
    let pt = HistoryPoint::from_snapshot(&snap);
    let _ = applet.handle_bridge_event(BridgeEvent::Frame {
        panel: applet.panel_frame.clone(),
        dirty_visuals: crate::model::DirtyVisualMask::NONE,
        popup_snapshot: Some(Box::new(snap)),
        popup_history: Some(vec![pt]),
        popup_history_300s: Some(vec![pt, pt]),
        smart_updated: true,
        smart_refresh_done: true,
    });
    assert_eq!(applet.popup_history_300s.len(), 2);
    assert_eq!(applet.tab_ui.disk_histories.len(), 1);
    assert_eq!(applet.tab_ui.nic_histories.len(), 1);
    assert_eq!(applet.tab_ui.nic_session_baselines.len(), 1);
    assert!(applet.tab_ui.smart_last_refreshed_at.is_some());
    assert!(!applet.tab_ui.smart_refreshing);

    // Switching away from Cpu/Memory drops transient 300s history buffer immediately.
    let _ = applet.update(Message::SelectTab(TabId::Storage));
    assert_eq!(applet.popup_history_300s.len(), 0);

    // Closing popup clears & shrinks all transient histories and baselines (0-leak RSS).
    applet.nav.clear_closed();
    applet.finish_popup_close();
    assert!(applet.popup_snapshot.is_none());
    assert_eq!(applet.popup_history.len(), 0);
    assert_eq!(applet.popup_history_300s.len(), 0);
    assert_eq!(applet.tab_ui.disk_histories.len(), 0);
    assert_eq!(applet.tab_ui.nic_histories.len(), 0);
    assert_eq!(applet.tab_ui.nic_session_baselines.len(), 0);
    assert!(!applet.tab_ui.smart_refreshing);

    // Stale-generation frame carrying `smart_refresh_done` still clears `smart_refreshing`
    // without accepting the stale panel frame.
    applet.render_generation = 7;
    applet.tab_ui.smart_refreshing = true;
    applet.tab_ui.smart_last_refreshed_at = None;
    let mut stale_panel = applet.panel_frame.clone();
    stale_panel.generation = 6;
    let _ = applet.handle_bridge_event(BridgeEvent::Frame {
        panel: stale_panel,
        dirty_visuals: crate::model::DirtyVisualMask::NONE,
        popup_snapshot: None,
        popup_history: None,
        popup_history_300s: None,
        smart_updated: true,
        smart_refresh_done: true,
    });
    assert!(!applet.tab_ui.smart_refreshing);
    assert!(applet.tab_ui.smart_last_refreshed_at.is_some());
}

#[test]
fn live_config_mutation_rebuilds_panel_frame_caches_and_poll_plan_immediately() {
    let mut applet = test_applet();
    applet.sync_visual_cache_count(false);
    assert_eq!(applet.panel_frame.entries.len(), applet.visual_caches.len());

    let initial_gen = applet.render_generation;
    let initial_items = applet.config.top_bar.items.len();

    // Apply Minimalist preset -> shrinks items, bumps generation, rebuilds `panel_frame` &
    // `visual_caches` synchronously in lockstep.
    let _ = applet.update(Message::Settings(SettingsMessage::ApplyPreset(
        pulse_config::LayoutPreset::Minimalist,
    )));
    assert_eq!(
        applet.config.top_bar.items.len(),
        pulse_config::LayoutPreset::Minimalist.items().len()
    );
    assert_ne!(applet.config.top_bar.items.len(), initial_items);
    assert_eq!(applet.panel_frame.entries.len(), applet.visual_caches.len());
    assert_eq!(applet.panel_frame.generation, applet.render_generation);
    assert!(applet.render_generation > initial_gen);
    assert!(!applet.config_dirty);
    assert!(applet.last_local_save_at.is_some());

    // MoveItemUp / MoveItemDown tracks `expanded_module_idx` across swaps.
    let _ = applet.update(Message::Settings(SettingsMessage::ToggleExpandItem(0)));
    assert_eq!(applet.settings_ui.expanded_module_idx, Some(0));
    let _ = applet.update(Message::Settings(SettingsMessage::MoveItemDown(0)));
    assert_eq!(applet.settings_ui.expanded_module_idx, Some(1));
    let _ = applet.update(Message::Settings(SettingsMessage::MoveItemUp(1)));
    assert_eq!(applet.settings_ui.expanded_module_idx, Some(0));
    let _ = applet.update(Message::Settings(SettingsMessage::RemoveItem(0)));
    assert_eq!(applet.settings_ui.expanded_module_idx, None);
    assert_eq!(applet.panel_frame.entries.len(), applet.visual_caches.len());
}

#[test]
fn debounce_coalesces_ticks_suppresses_watch_echo_and_flushes_on_popup_close() {
    let mut applet = test_applet();
    let popup_id = window::Id::unique();
    applet.nav.on_opened(popup_id, TabId::Settings, None);

    // Two rapid slider mutations produce increasing save sequence numbers.
    let _ = applet.update(Message::Settings(SettingsMessage::SetPillRadius(12.0)));
    let seq1 = applet.config_save_seq;
    assert!(applet.config_dirty);
    assert!((applet.config.top_bar.pill_radius - 12.0).abs() < f32::EPSILON);

    let _ = applet.update(Message::Settings(SettingsMessage::SetPillRadius(16.0)));
    let seq2 = applet.config_save_seq;
    assert!(seq2 > seq1);
    assert!(applet.config_dirty);

    // Stale tick `seq1` MUST NOT clear `config_dirty`.
    let _ = applet.update(Message::Settings(SettingsMessage::DebouncedSaveTick(seq1)));
    assert!(applet.config_dirty);

    // While `config_dirty == true`, `watch_config` echo MUST be suppressed.
    let stale_external = PulseConfig::default();
    applet.handle_config_changed(stale_external.clone());
    assert!((applet.config.top_bar.pill_radius - 16.0).abs() < f32::EPSILON);

    // Populate transient buffers, then close popover: `finish_popup_close` flushes
    // dirty config AND clears transient buffers.
    applet.settings_ui.config_export_text = String::from("(large: 1)");
    applet.settings_ui.color_studio.bundle_io_text = String::from("(bundle: 1)");
    applet.settings_ui.reset_confirm_armed = true;
    applet.nav.clear_closed();
    applet.finish_popup_close();
    assert!(!applet.config_dirty);
    assert!(applet.last_local_save_at.is_some());
    assert_eq!(applet.settings_ui.config_export_text, "");
    assert_eq!(applet.settings_ui.color_studio.bundle_io_text, "");
    assert!(!applet.settings_ui.reset_confirm_armed);

    // Within 500ms of `last_local_save_at`, `watch_config` echo MUST still be suppressed.
    applet.handle_config_changed(stale_external);
    assert!((applet.config.top_bar.pill_radius - 16.0).abs() < f32::EPSILON);

    // Once outside the 500ms echo window, an external config update applies and re-syncs drafts.
    applet.last_local_save_at = Instant::now().checked_sub(Duration::from_secs(1));
    let mut external = PulseConfig {
        system_monitor_command: Some(String::from("btop")),
        ..PulseConfig::default()
    };
    external.theme.palette = pulse_config::PaletteId::Dracula;
    applet.handle_config_changed(external);
    assert_eq!(applet.settings_ui.sysmon_cmd_draft, "btop");
    assert_eq!(
        applet.config.theme.palette,
        pulse_config::PaletteId::Dracula
    );
}

#[test]
fn settings_tab_expands_poll_plan_by_active_section_only_when_open() {
    let mut applet = test_applet();
    applet.config = Arc::new(PulseConfig {
        top_bar: pulse_config::TopBarConfig {
            items: pulse_config::LayoutPreset::Minimalist.items(),
            ..Default::default()
        },
        ..PulseConfig::default()
    });

    let closed_plan = applet.effective_poll_plan(false, None);
    assert!(!closed_plan.mask.contains(PollMask::HWMON_SLOW));
    assert!(!closed_plan.mask.contains(PollMask::NETWORK_IO));
    assert_eq!(closed_plan.coretemp_mode, CoretempMode::PackageOnly);

    // TopBar without sensor picker keeps Minimalist mask.
    applet.settings_ui.active_tab = SettingsTab::TopBar;
    applet.settings_ui.show_add_sensor_picker = false;
    let top_bar_plan = applet.effective_poll_plan(true, Some(TabId::Settings));
    assert!(!top_bar_plan.mask.contains(PollMask::HWMON_SLOW));

    // TopBar with sensor picker expands HWMON_SLOW + AllCores.
    applet.settings_ui.show_add_sensor_picker = true;
    let picker_plan = applet.effective_poll_plan(true, Some(TabId::Settings));
    assert!(picker_plan.mask.contains(PollMask::HWMON_SLOW));
    assert_eq!(picker_plan.coretemp_mode, CoretempMode::AllCores);

    // Sensors section expands HWMON_SLOW + NETWORK_IO + AllCores.
    applet.settings_ui.active_tab = SettingsTab::Sensors;
    let sensors_plan = applet.effective_poll_plan(true, Some(TabId::Settings));
    assert!(
        sensors_plan
            .mask
            .contains(PollMask::HWMON_SLOW | PollMask::NETWORK_IO)
    );
    assert_eq!(sensors_plan.coretemp_mode, CoretempMode::AllCores);

    // Alerts section expands HWMON_SLOW.
    applet.settings_ui.active_tab = SettingsTab::Alerts;
    let alerts_plan = applet.effective_poll_plan(true, Some(TabId::Settings));
    assert!(alerts_plan.mask.contains(PollMask::HWMON_SLOW));

    // General section does not spuriously expand slow hwmon.
    applet.settings_ui.active_tab = SettingsTab::General;
    let general_plan = applet.effective_poll_plan(true, Some(TabId::Settings));
    assert!(!general_plan.mask.contains(PollMask::HWMON_SLOW));
}

#[test]
fn color_studio_mru_records_only_on_explicit_commit_and_sysmon_draft_commits() {
    let mut applet = test_applet();
    let drag_color = Rgba8::rgb(0x11, 0x22, 0x33);
    let (h, s, v, a) = drag_color.to_hsva();

    // Slider drag updates theme live (debounced) WITHOUT recording MRU.
    let _ = applet.update(Message::Settings(SettingsMessage::SetEditorHsva(
        h, s, v, a,
    )));
    assert_eq!(applet.config.top_bar.recent_hex_colors, [] as [Rgba8; 0]);

    // Explicit swatch pick or hex commit records into MRU.
    let swatch = Rgba8::rgb(0x2D, 0xD4, 0xBF);
    let _ = applet.update(Message::Settings(SettingsMessage::PickSwatch(swatch)));
    assert_eq!(applet.config.top_bar.recent_hex_colors, vec![swatch]);

    let _ = applet.update(Message::Settings(SettingsMessage::SetEditorHexInput(
        String::from("#FF8800"),
    )));
    let _ = applet.update(Message::Settings(SettingsMessage::CommitEditorHex));
    assert_eq!(
        applet.config.top_bar.recent_hex_colors,
        vec![Rgba8::rgb(0xFF, 0x88, 0x00), swatch]
    );

    // System monitor draft commits & resets cleanly.
    let _ = applet.update(Message::Settings(SettingsMessage::SetSystemMonitorDraft(
        String::from("  htop --tree "),
    )));
    let _ = applet.update(Message::Settings(
        SettingsMessage::CommitSystemMonitorCommand,
    ));
    assert_eq!(
        applet.config.system_monitor_command.as_deref(),
        Some("htop --tree")
    );
    assert_eq!(applet.settings_ui.sysmon_cmd_draft, "htop --tree");

    let _ = applet.update(Message::Settings(SettingsMessage::ConfirmResetDefaults));
    assert!(applet.config.system_monitor_command.is_none());
    assert_eq!(applet.settings_ui.sysmon_cmd_draft, "");
}

#[test]
fn popup_safe_width_guard_prevents_expansion_and_reconciles_live_bounds_and_polling() {
    let mut applet = test_applet();
    applet.core.applet.panel_type = cosmic::applet::PanelType::Panel;
    applet.core.applet.anchor = cosmic::applet::cosmic_panel_config::PanelAnchor::Top;
    applet.core.applet.suggested_bounds = None;
    let _ = applet.sync_panel_fit_state();
    assert_eq!(
        applet.current_panel_fit().budget_px,
        crate::top_bar::DEFAULT_HORIZONTAL_PANEL_BUDGET_PX
    );

    // 1. Compositor shrinks suggested_bounds to 190 px (only CPU fits; GPU/Mem/Net shed).
    //    Closed poll plan MUST prune GPU_NVML, GPU_DRM, MEMORY, and NETWORK_IO!
    applet.core.applet.suggested_bounds = Some(cosmic::iced::Size::new(190.0, 32.0));
    applet.reconcile_live_bounds();

    let tight_fit = applet
        .settings_ui
        .panel_fit
        .clone()
        .expect("panel_fit must sync");
    assert_eq!(tight_fit.budget_px, 188.0);
    assert!(tight_fit.used_px <= 188.0);
    assert!(tight_fit.shed_count() >= 3);
    let closed_plan = applet.effective_poll_plan(false, None);
    assert!(closed_plan.mask.contains(PollMask::CPU));
    assert!(!closed_plan.mask.contains(PollMask::GPU_NVML));
    assert!(!closed_plan.mask.contains(PollMask::GPU_DRM));
    assert!(!closed_plan.mask.contains(PollMask::MEMORY));
    assert!(!closed_plan.mask.contains(PollMask::NETWORK_IO));

    // 2. Open Settings popup under 190 px bounds -> locks safe open-popup ceiling to 188 px.
    let popup_id = window::Id::unique();
    applet.nav.on_opened(popup_id, TabId::Settings, None);
    applet.popup_safe_budget_px = Some(compute_panel_budget_px(&applet.core, false, None));
    let _ = applet.sync_panel_fit_state();
    assert_eq!(applet.popup_safe_budget_px, Some(188.0));

    // Clicking PowerBar + Large font inside open Settings MUST NOT expand past 188 px!
    let _ = applet.update(Message::Settings(SettingsMessage::ApplyPreset(
        pulse_config::LayoutPreset::PowerBar,
    )));
    let _ = applet.update(Message::Settings(SettingsMessage::SetFontScale(
        pulse_config::FontScale::Large,
    )));
    let locked_fit = applet.current_panel_fit();
    assert_eq!(locked_fit.budget_px, 188.0);
    assert!(locked_fit.used_px <= 188.0);

    // Even if suggested_bounds transiently clears to None while popup is attached,
    // the popup-safe width guard keeps the panel strip capped at 188 px!
    applet.core.applet.suggested_bounds = None;
    applet.reconcile_live_bounds();
    assert_eq!(applet.popup_safe_budget_px, Some(188.0));
    assert_eq!(applet.current_panel_fit().budget_px, 188.0);

    // If compositor tightens further to 60 px while open, lock ratchets downward -> icon fallback!
    applet.core.applet.suggested_bounds = Some(cosmic::iced::Size::new(60.0, 32.0));
    applet.reconcile_live_bounds();
    assert_eq!(applet.popup_safe_budget_px, Some(58.0));
    let shrunk_fit = applet.current_panel_fit();
    assert!(shrunk_fit.uses_icon_fallback);
    assert_eq!(shrunk_fit.visible_indices, [] as [usize; 0]);

    // 3. Closing popup releases lock and restores full live budget (and closed GPU polling).
    applet.core.applet.suggested_bounds = None;
    applet.nav.clear_closed();
    applet.finish_popup_close();
    assert_eq!(applet.popup_safe_budget_px, None);
    let restored_fit = applet
        .settings_ui
        .panel_fit
        .clone()
        .expect("panel_fit refreshed on close");
    assert_eq!(
        restored_fit.budget_px,
        crate::top_bar::DEFAULT_HORIZONTAL_PANEL_BUDGET_PX
    );
    assert!(!restored_fit.uses_icon_fallback);
    assert!(
        applet
            .effective_poll_plan(false, None)
            .mask
            .contains(PollMask::GPU_NVML)
    );
}

#[test]
fn bridge_frame_selectively_invalidates_active_tab_and_guards_overview_caches() {
    let mut applet = test_applet();
    let popup_id = window::Id::unique();
    applet.nav.on_opened(popup_id, TabId::Overview, None);

    let mut snap = SystemSnapshot::default();
    snap.cpu.usage_percent = Some(25.0);
    snap.memory.total_kib = 32 * 1024 * 1024;
    snap.memory.used_kib = 16 * 1024 * 1024;
    snap.memory.available_kib = 16 * 1024 * 1024;
    snap.memory.usage_percent = 50.0;
    let pt = HistoryPoint::from_snapshot(&snap);

    // Frame 1 on Overview primes `overview_caches`; steady Frame 2 clears nothing on Overview.
    let _ = applet.handle_bridge_event(BridgeEvent::Frame {
        panel: applet.panel_frame.clone(),
        dirty_visuals: crate::model::DirtyVisualMask::NONE,
        popup_snapshot: Some(Box::new(snap.clone())),
        popup_history: Some(vec![pt]),
        popup_history_300s: None,
        smart_updated: false,
        smart_refresh_done: false,
    });
    let steady_overview = applet.overview_caches.invalidate_for_update(
        applet.popup_snapshot.as_deref().unwrap(),
        &applet.popup_history,
        applet.render_generation,
    );
    assert!(
        !steady_overview.any(),
        "Frame 1 on Overview must have primed overview_caches"
    );

    // Switch to CPU tab -> Frame with changed CPU usage MUST NOT touch overview_caches.
    let _ = applet.update(Message::SelectTab(TabId::Cpu));
    assert_eq!(applet.nav.active_tab, TabId::Cpu);
    let mut snap_cpu_changed = snap.clone();
    snap_cpu_changed.cpu.usage_percent = Some(82.0);
    let pt_cpu = HistoryPoint::from_snapshot(&snap_cpu_changed);
    let _ = applet.handle_bridge_event(BridgeEvent::Frame {
        panel: applet.panel_frame.clone(),
        dirty_visuals: crate::model::DirtyVisualMask::NONE,
        popup_snapshot: Some(Box::new(snap_cpu_changed.clone())),
        popup_history: Some(vec![pt, pt_cpu]),
        popup_history_300s: Some(vec![pt, pt_cpu]),
        smart_updated: false,
        smart_refresh_done: false,
    });
    // Because overview_caches was skipped while on TabId::Cpu, calling invalidate_for_update
    // directly still sees the CPU delta relative to the Overview snapshot!
    let overview_delta = applet.overview_caches.invalidate_for_update(
        applet.popup_snapshot.as_deref().unwrap(),
        &applet.popup_history,
        applet.render_generation,
    );
    assert!(
        overview_delta.cpu_sparkline,
        "overview_caches must not advance while active_tab != TabId::Overview"
    );
    // Meanwhile, tab_ui.caches WAS primed for TabId::Cpu -> identical tick reports no invalidation.
    let steady_cpu = applet.tab_ui.invalidate_caches_for_active_tab(
        TabId::Cpu,
        applet.popup_snapshot.as_deref().unwrap(),
        &applet.popup_history,
        &applet.popup_history_300s,
        Some(&applet.config),
        applet.render_generation,
    );
    assert!(
        !steady_cpu.any(),
        "active CPU tab caches must be primed by BridgeEvent::Frame"
    );

    // Switching back to Overview clears overview_caches so Overview redraws fresh immediately
    // even if the next snapshot matches the pre-switch fingerprint.
    let _ = applet.update(Message::SelectTab(TabId::Overview));
    assert_eq!(applet.nav.active_tab, TabId::Overview);
    let after_return = applet.overview_caches.invalidate_for_update(
        applet.popup_snapshot.as_deref().unwrap(),
        &applet.popup_history,
        applet.render_generation,
    );
    assert!(
        after_return.any(),
        "switching back to TabId::Overview must reset overview_caches for a fresh render"
    );
}

#[test]
fn applet_pill_clicks_sync_tabs_and_respect_live_click_behavior_changes() {
    let mut applet = test_applet();
    assert_eq!(
        applet.config.click_behavior,
        ClickBehavior::JumpToTab(TabId::Overview)
    );

    let find_pill = |applet: &PulseApplet, target: TabId| -> usize {
        applet
            .panel_frame
            .entries
            .iter()
            .find_map(|entry| match entry {
                crate::model::PanelEntry::Pill(pill)
                    if pill.visible && pill.target_tab == target =>
                {
                    Some(pill.item_index)
                }
                _ => None,
            })
            .expect("expected visible pill for target tab")
    };

    let cpu_idx = find_pill(&applet, TabId::Cpu);
    let gpu_idx = find_pill(&applet, TabId::Gpu);
    let mem_idx = find_pill(&applet, TabId::Memory);

    // Simulate popover opened via clicking the CPU pill.
    let popup_id = window::Id::unique();
    applet.nav.on_opened(popup_id, TabId::Cpu, Some(cpu_idx));
    applet.sync_active_pill();
    assert_eq!(applet.nav.active_tab, TabId::Cpu);
    assert_eq!(applet.nav.active_pill, Some(cpu_idx));

    // Clicking GPU pill while open switches in-place to GPU and highlights GPU pill.
    let _ = applet.update(Message::PillClicked {
        pill_index: gpu_idx,
        target_tab: TabId::Gpu,
    });
    assert!(applet.nav.is_open());
    assert_eq!(applet.nav.active_tab, TabId::Gpu);
    assert_eq!(applet.nav.active_pill, Some(gpu_idx));

    // Selecting Memory tab inside popover syncs top-bar active highlight to the Memory pill.
    let _ = applet.update(Message::SelectTab(TabId::Memory));
    assert!(applet.nav.is_open());
    assert_eq!(applet.nav.active_tab, TabId::Memory);
    assert_eq!(applet.nav.active_pill, Some(mem_idx));

    // Selecting Overview clears active_pill; clicking CPU pill from Overview jumps to CPU.
    let _ = applet.update(Message::SelectTab(TabId::Overview));
    assert_eq!(applet.nav.active_tab, TabId::Overview);
    assert_eq!(applet.nav.active_pill, None);

    let _ = applet.update(Message::PillClicked {
        pill_index: cpu_idx,
        target_tab: TabId::Cpu,
    });
    assert!(applet.nav.is_open());
    assert_eq!(applet.nav.active_tab, TabId::Cpu);
    assert_eq!(applet.nav.active_pill, Some(cpu_idx));

    // Opening Settings clears active_pill; clicking GPU pill jumps straight back to GPU.
    let _ = applet.update(Message::OpenSettings);
    assert_eq!(applet.nav.active_tab, TabId::Settings);
    assert_eq!(applet.nav.active_pill, None);

    let _ = applet.update(Message::PillClicked {
        pill_index: gpu_idx,
        target_tab: TabId::Gpu,
    });
    assert_eq!(applet.nav.active_tab, TabId::Gpu);
    assert_eq!(applet.nav.active_pill, Some(gpu_idx));

    // Switching live to OpenOverview clears single-pill highlight immediately, and clicking
    // any pill closes the popover cleanly.
    let _ = applet.update(Message::Settings(SettingsMessage::SetClickBehavior(
        ClickBehavior::OpenOverview,
    )));
    assert!(applet.nav.is_open());
    assert_eq!(applet.nav.active_pill, None);

    let _ = applet.update(Message::PillClicked {
        pill_index: cpu_idx,
        target_tab: TabId::Cpu,
    });
    assert!(!applet.nav.is_open());
    assert_eq!(applet.nav.active_pill, None);
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Core `libcosmic` COSMIC panel applet controller for Pulse.

use std::any::TypeId;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use cosmic::app::Task;
use cosmic::applet::cosmic_panel_config::CosmicPanelBackground;
use cosmic::applet::token::subscription::{
    TokenRequest, TokenUpdate, activation_token_subscription,
};
use cosmic::cctk::sctk::reexports::calloop;
use cosmic::cosmic_config::{Config as CosmicConfig, CosmicConfigEntry as _};
use cosmic::iced::widget::canvas;
use cosmic::iced::{Color, Subscription, window};
use cosmic::surface::action::{LiveSettings, app_popup, destroy_popup};
use cosmic::{Application, Core, Element, widget};
use pulse_config::{
    APP_ID, AlertThreshold, ClickBehavior, MAX_ALERT_COOLDOWN_SECS, MAX_CONFIG_CONTRAST_RATIO,
    MAX_PILL_PADDING, MAX_PILL_RADIUS, MAX_POLL_MS, MAX_SMART_CACHE_SECS, MIN_ALERT_COOLDOWN_SECS,
    MIN_CONFIG_CONTRAST_RATIO, MIN_POLL_MS, MIN_SMART_CACHE_SECS, PollMask, PollPlan, PulseConfig,
    Rgba8, TabId, ThemeContext, TopBarFitPlan, WCAG_AA,
};
use pulse_telemetry::{CoretempMode, HistoryPoint, SystemSnapshot};

use crate::alerts::{build_test_alert_event, dispatch_alert_dbus};
use crate::bridge::{self, BridgeEvent, PollerHandle, PollerSchedule};
use crate::fl;
use crate::model::{PanelFrame, build_panel_frame};
use crate::popup::{PopupViewProps, popup_positioner_limits, view_popup};
use crate::top_bar::{
    compute_panel_budget_px, compute_top_bar_fit, view_top_bar, visible_horizontal_bar_width_px,
    visible_vertical_bar_height_px,
};
use crate::views::settings::{AlertRuleTarget, SettingsMessage, SettingsState, SettingsTab};
use crate::views::tabs::{HistoryRange, TabUiState, toggle_pin_sensor_item};
use crate::widgets::charts::OverviewChartCaches;
use crate::widgets::color_studio::{
    ColorElement, apply_graph_fill_alpha_to_all, apply_target_color_to_all, auto_fix_contrast,
    effective_panel_surface, export_theme_text, import_theme_text, read_graph_fill_alpha,
    reset_all_colors_to_palette, reset_module_colors, write_graph_fill_alpha,
    write_target_override_spec,
};

/// Messages handled by [`PulseApplet`].
#[derive(Debug, Clone)]
pub enum Message {
    /// A specific top-bar pill was clicked by the user.
    PillClicked {
        /// Index into `config.top_bar.items`.
        pill_index: usize,
        /// Natural tab associated with the clicked telemetry module.
        target_tab: TabId,
    },
    /// The fallback Pulse icon button was clicked (when all pills are hidden).
    FallbackClicked,
    /// User selected a navigation tab inside the popover window (tab bar or Bento card click).
    SelectTab(TabId),
    /// User toggled live telemetry pause/resume in the popover header.
    TogglePause,
    /// User clicked the Settings shortcut in the popover header.
    OpenSettings,
    /// User clicked "Customize Top Bar" in the popover footer.
    OpenCustomizeTopBar,
    /// User clicked "System Monitor" in the popover footer (`cosmic-monitor` / `flatpak-spawn`).
    LaunchSystemMonitor,
    /// XDG activation token lifecycle event for launching external COSMIC apps.
    ActivationToken(TokenUpdate),
    /// User explicitly closed the popover (close button or Escape).
    ClosePopup,
    /// Wayland/SCTK notification that a popup window closed.
    PopupClosed(window::Id),
    /// Telemetry bridge handshake or dirty frame delivery.
    Bridge(BridgeEvent),
    /// Live configuration update pushed from `cosmic-config` v1.
    ConfigChanged(Box<PulseConfig>),
    /// User switched the CPU detail tab sparkline window (`60s` vs `5m`).
    #[allow(dead_code)]
    SetCpuHistoryRange(HistoryRange),
    /// User switched the Memory detail tab sparkline window (`60s` vs `5m`).
    #[allow(dead_code)]
    SetMemoryHistoryRange(HistoryRange),
    /// User selected a specific GPU (PCI BDF or DRM card name) on the GPU tab.
    #[allow(dead_code)]
    SelectGpu(String),
    /// User toggled opt-in Tier-2 `/proc/<pid>/fdinfo` DRM engine profiling on the GPU tab.
    #[allow(dead_code)]
    ToggleGpuFdinfo(bool),
    /// User toggled pinning a canonical `hwmon` sensor to the COSMIC top bar from the Sensors tab.
    #[allow(dead_code)]
    PinSensorToTopBar {
        /// Canonical cross-reboot sensor key (`SensorId::canonical_key()`).
        sensor_key: String,
        /// Friendly display label for the pinned pill.
        label: String,
    },
    /// User requested an immediate `UDisks2` SMART cache invalidation and refresh on the Storage tab.
    #[allow(dead_code)]
    RefreshSmart,
    /// Inline Settings & Customization Studio action.
    Settings(SettingsMessage),
}

/// Action returned by [`PopoverNavState`] transitions for [`PulseApplet`] to execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavAction {
    /// No state change occurred.
    None,
    /// Open a new floating popover window on `tab` anchored to `active_pill`.
    Open {
        tab: TabId,
        active_pill: Option<usize>,
    },
    /// Close and destroy the currently open popover window `id`.
    Close(window::Id),
    /// Popover stayed open on a new tab; immediately resync telemetry polling schedule.
    Resync,
}

/// Pure click/tab/popover navigation state machine owned by [`PulseApplet`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct PopoverNavState {
    popup: Option<window::Id>,
    active_tab: TabId,
    active_pill: Option<usize>,
}

impl Default for PopoverNavState {
    fn default() -> Self {
        Self {
            popup: None,
            active_tab: TabId::Overview,
            active_pill: None,
        }
    }
}

impl PopoverNavState {
    const fn is_open(&self) -> bool {
        self.popup.is_some()
    }

    fn on_opened(&mut self, id: window::Id, tab: TabId, active_pill: Option<usize>) {
        self.popup = Some(id);
        self.active_tab = tab;
        self.active_pill = active_pill;
    }

    fn clear_closed(&mut self) {
        self.popup = None;
        self.active_pill = None;
    }

    fn on_pill_clicked(
        &mut self,
        pill_index: usize,
        target_tab: TabId,
        click_behavior: ClickBehavior,
    ) -> NavAction {
        if let Some(id) = self.popup {
            let should_close = self.active_pill == Some(pill_index)
                || click_behavior == ClickBehavior::OpenOverview;
            if should_close {
                self.clear_closed();
                NavAction::Close(id)
            } else {
                self.active_tab = target_tab;
                self.active_pill = Some(pill_index);
                NavAction::Resync
            }
        } else {
            let initial_tab = resolve_click_target_tab(click_behavior, Some(target_tab));
            NavAction::Open {
                tab: initial_tab,
                active_pill: Some(pill_index),
            }
        }
    }

    fn on_fallback_clicked(&mut self, click_behavior: ClickBehavior) -> NavAction {
        if let Some(id) = self.popup {
            self.clear_closed();
            NavAction::Close(id)
        } else {
            let initial_tab = resolve_click_target_tab(click_behavior, None);
            NavAction::Open {
                tab: initial_tab,
                active_pill: None,
            }
        }
    }

    fn on_select_tab(&mut self, tab: TabId, click_behavior: ClickBehavior) -> NavAction {
        if self.active_tab == tab {
            return NavAction::None;
        }
        self.active_tab = tab;
        if matches!(click_behavior, ClickBehavior::JumpToTab(_)) {
            // Keep pill highlight aligned with the viewed tab so clicking the
            // previously-opened pill jumps back instead of unexpectedly closing.
            self.active_pill = None;
        }
        NavAction::Resync
    }

    fn on_close_requested(&mut self) -> Option<window::Id> {
        let id = self.popup?;
        self.clear_closed();
        Some(id)
    }

    fn on_popup_closed(&mut self, id: window::Id) -> bool {
        if self.popup == Some(id) {
            self.clear_closed();
            true
        } else {
            false
        }
    }

    fn clamp_active_pill(&mut self, item_count: usize) {
        if self.active_pill.is_some_and(|idx| idx >= item_count) {
            self.active_pill = None;
        }
    }
}

/// Tracked COSMIC appearance state covering both panel and popover surfaces.
///
/// Tracking `popup`, `is_high_contrast`, and `frosted_applets` alongside `panel` ensures
/// toggling Light/Dark, accent color, High-Contrast, or COSMIC Frosted Glass always bumps
/// `render_generation` and clears `overview_caches` (even when the panel overrides its own
/// background to Dark/Light or when live telemetry updates are paused).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ThemeAppearance {
    /// Theme context for the top-bar pills over `core.applet.background`.
    panel: ThemeContext,
    /// Theme context for the floating popover (always tracks the live desktop theme).
    popup: ThemeContext,
    /// Whether COSMIC high-contrast mode is enabled.
    is_high_contrast: bool,
    /// Whether COSMIC Frosted Glass applet blur (`theme.frosted_applets`) is enabled.
    frosted_applets: bool,
}

impl ThemeAppearance {
    fn from_applet(core: &Core, system_override: Option<&cosmic::cosmic_theme::Theme>) -> Self {
        let active_fallback;
        let sys_theme = if let Some(override_theme) = system_override {
            override_theme
        } else {
            active_fallback = cosmic::theme::active();
            active_fallback.cosmic()
        };
        Self {
            panel: theme_context_for_applet(core, Some(sys_theme)),
            popup: theme_context_from_cosmic(sys_theme),
            is_high_contrast: sys_theme.is_high_contrast,
            frosted_applets: sys_theme.frosted_applets,
        }
    }
}

/// Applies a [`ThemeAppearance`] transition, bumping `render_generation` and clearing all
/// Overview canvas caches whenever Light/Dark, accent, High-Contrast, or Frosted Glass changes.
///
/// Returns `true` if appearance changed.
fn apply_theme_appearance_change(
    current: &mut ThemeAppearance,
    next: ThemeAppearance,
    render_generation: &mut u64,
    overview_caches: &mut OverviewChartCaches,
) -> bool {
    if *current == next {
        return false;
    }
    *current = next;
    *render_generation = render_generation.wrapping_add(1);
    overview_caches.clear_all();
    true
}

/// Persistence cadence for live configuration mutations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PersistMode {
    Immediate,
    Debounced250ms,
}

/// Main state for the Pulse COSMIC panel applet.
pub(crate) struct PulseApplet {
    core: Core,
    nav: PopoverNavState,
    config: Arc<PulseConfig>,
    config_handler: Option<CosmicConfig>,
    config_dirty: bool,
    config_save_seq: u64,
    last_local_save_at: Option<Instant>,
    allow_disk_persist: bool,
    appearance: ThemeAppearance,
    render_generation: u64,
    poller: Option<PollerHandle>,
    panel_frame: PanelFrame,
    visual_caches: Vec<canvas::Cache>,
    overview_caches: OverviewChartCaches,
    popup_snapshot: Option<Box<SystemSnapshot>>,
    popup_history: Vec<HistoryPoint>,
    popup_history_300s: Vec<HistoryPoint>,
    tab_ui: TabUiState,
    paused: bool,
    settings_ui: SettingsState,
    /// Channel sender for Wayland XDG activation tokens (strictly scoped to open popover).
    token_tx: Option<calloop::channel::Sender<TokenRequest>>,
    /// Monotonic sequence number correlating pending System Monitor token requests.
    monitor_launch_seq: u64,
    /// In-flight System Monitor token request sequence awaiting compositor response or timeout.
    pending_monitor_launch: Option<u64>,
    /// Safe major-axis budget locked when opening a popover (ratchets down if compositor
    /// shrinks bounds, never grows while attached, cleared on close).
    popup_safe_budget_px: Option<f32>,
    /// Last `core.applet.suggested_bounds` reconciled into `settings_ui.panel_fit` and poller.
    last_synced_bounds: Option<cosmic::iced::Size>,
}

impl PulseApplet {
    fn current_panel_fit(&self) -> TopBarFitPlan {
        compute_top_bar_fit(
            &self.core,
            &self.config,
            self.nav.is_open(),
            self.popup_safe_budget_px,
        )
    }

    fn effective_poll_plan_for_fit(
        &self,
        fit: &TopBarFitPlan,
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        let mut poll_plan = self
            .config
            .required_poll_plan_for_fit(fit, popover_open, active_tab);
        if popover_open && active_tab == Some(TabId::Settings) {
            match self.settings_ui.active_tab {
                SettingsTab::Sensors => {
                    poll_plan.mask |= PollMask::HWMON_SLOW | PollMask::NETWORK_IO;
                    poll_plan.coretemp_mode = CoretempMode::AllCores;
                }
                SettingsTab::Alerts => {
                    poll_plan.mask |= PollMask::HWMON_SLOW;
                }
                SettingsTab::TopBar if self.settings_ui.show_add_sensor_picker => {
                    poll_plan.mask |= PollMask::HWMON_SLOW;
                    poll_plan.coretemp_mode = CoretempMode::AllCores;
                }
                SettingsTab::TopBar | SettingsTab::Colors | SettingsTab::General => {}
            }
        }
        poll_plan
    }

    fn effective_poll_plan(&self, popover_open: bool, active_tab: Option<TabId>) -> PollPlan {
        let fit = self.current_panel_fit();
        self.effective_poll_plan_for_fit(&fit, popover_open, active_tab)
    }

    /// Synchronizes `popup_safe_budget_px`, `last_synced_bounds`, and `settings_ui.panel_fit`
    /// with live `core.applet.suggested_bounds` and config.
    fn sync_panel_fit_state(&mut self) -> (TopBarFitPlan, bool) {
        if self.nav.is_open() {
            let live_budget = compute_panel_budget_px(&self.core, false, None);
            self.popup_safe_budget_px = Some(match self.popup_safe_budget_px {
                Some(locked) => locked.min(live_budget),
                None => live_budget,
            });
        }
        let fit = self.current_panel_fit();
        let bounds_changed = self.last_synced_bounds != self.core.applet.suggested_bounds;
        let fit_changed = self.settings_ui.panel_fit.as_ref() != Some(&fit);
        self.last_synced_bounds = self.core.applet.suggested_bounds;
        self.settings_ui.panel_fit = Some(fit.clone());
        (fit, bounds_changed || fit_changed)
    }

    /// Detects silent `libcosmic` updates to `core.applet.suggested_bounds` and reconciles
    /// `settings_ui.panel_fit` and `PollerSchedule` (pruning or restoring space-shed polls).
    fn reconcile_live_bounds(&mut self) {
        if self.last_synced_bounds == self.core.applet.suggested_bounds
            && self.settings_ui.panel_fit.is_some()
        {
            return;
        }
        let popover_open = self.nav.is_open();
        let active_tab = popover_open.then_some(self.nav.active_tab);
        let prev_plan =
            self.settings_ui.panel_fit.as_ref().map(|prev_fit| {
                self.effective_poll_plan_for_fit(prev_fit, popover_open, active_tab)
            });
        let (fit, changed) = self.sync_panel_fit_state();
        if !changed {
            return;
        }
        let next_plan = self.effective_poll_plan_for_fit(&fit, popover_open, active_tab);
        if prev_plan != Some(next_plan) {
            let expanded = prev_plan.is_none_or(|prev| {
                !prev.mask.contains(next_plan.mask)
                    || (prev.coretemp_mode != next_plan.coretemp_mode
                        && next_plan.coretemp_mode == CoretempMode::AllCores)
            });
            self.sync_schedule(expanded);
        }
    }

    fn sync_schedule(&self, immediate: bool) {
        let Some(ref poller) = self.poller else {
            return;
        };
        let popover_open = self.nav.is_open();
        let active_tab = popover_open.then_some(self.nav.active_tab);
        let poll_plan = self.effective_poll_plan(popover_open, active_tab);
        let interval = Duration::from_millis(self.config.effective_poll_ms(popover_open));
        let smart_cache_ttl = self.config.effective_smart_cache_duration();

        poller.update_schedule(
            PollerSchedule {
                poll_plan,
                interval,
                popover_open,
                active_tab,
                smart_cache_ttl,
                config: Arc::clone(&self.config),
                theme_ctx: self.appearance.panel,
                generation: self.render_generation,
            },
            immediate,
        );
    }

    fn open_popup(&mut self, tab: TabId, active_pill: Option<usize>) -> Task<Message> {
        let Some(main_window) = self.core.main_window_id() else {
            return Task::none();
        };
        let new_id = window::Id::unique();
        self.nav.on_opened(new_id, tab, active_pill);
        // Lock the safe open-popup width ceiling before rendering any Settings edits so
        // widening presets or adding pills while the popup is attached can never force
        // `cosmic-panel` to overflow-evict Pulse's parent surface.
        self.popup_safe_budget_px = Some(compute_panel_budget_px(&self.core, false, None));
        let _ = self.sync_panel_fit_state();
        // Refresh live desktop theme appearance across re-opens and ensure overview canvases
        // start clean with the latest Light/Dark/High-Contrast/Frosted Glass WCAG colors.
        let latest_appearance = ThemeAppearance::from_applet(&self.core, None);
        if apply_theme_appearance_change(
            &mut self.appearance,
            latest_appearance,
            &mut self.render_generation,
            &mut self.overview_caches,
        ) {
            self.settings_ui
                .color_studio
                .sync_from_config(self.appearance.panel, &self.config.theme);
            self.sync_visual_cache_count(true);
            self.rebuild_panel_frame_sync();
        } else {
            self.overview_caches.clear_all();
        }
        self.tab_ui.caches.clear_all();
        self.sync_schedule(true);

        // Route popup creation through `Action::Surface(app_popup(...))` so `libcosmic`
        // registers `SurfaceIdWrapper::Popup(new_id)` in `surface_views`, enabling native
        // COSMIC Frosted Glass compositor blur, rounded blur corners (`radius_m`), and live
        // blur/theme toggling while still rendering via `PulseApplet::view_window`.
        cosmic::task::message(cosmic::Action::Surface(app_popup::<Self>(
            |_| LiveSettings::default(),
            move |app| {
                let mut popup_settings =
                    app.core
                        .applet
                        .get_popup_settings(main_window, new_id, None, None, None);
                // Override libcosmic@3479b2fd's hard 360 px width clamp so the 2-column Bento
                // grid and Slice 7's RGBA Color/Hex Studio fit comfortably at 440 px (420–460 px).
                popup_settings.positioner.size_limits = popup_positioner_limits();
                let is_horizontal = app.core.applet.is_horizontal();
                let fit = app.current_panel_fit();
                let bar_major_px = if is_horizontal {
                    visible_horizontal_bar_width_px(&app.panel_frame, Some(&fit))
                } else {
                    let (icon_w, _) = app.core.applet.suggested_size(true);
                    let (_, pad_minor) = app.core.applet.suggested_padding(true);
                    let panel_width = f32::from(icon_w.saturating_add(pad_minor.saturating_mul(2)));
                    visible_vertical_bar_height_px(
                        &app.panel_frame,
                        Some(&fit),
                        f32::from(icon_w),
                        panel_width,
                    )
                };
                apply_popup_anchor_dimensions(
                    &mut popup_settings.positioner.anchor_rect,
                    is_horizontal,
                    bar_major_px,
                );
                popup_settings
            },
            None,
        )))
    }

    fn close_popup_task(id: window::Id) -> Task<Message> {
        cosmic::task::message(cosmic::Action::Surface(destroy_popup(id)))
    }

    fn finish_popup_close(&mut self) {
        if self.config_dirty {
            self.persist_config_now();
        }
        self.popup_snapshot = None;
        self.popup_history.clear();
        self.popup_history.shrink_to_fit();
        self.popup_history_300s.clear();
        self.popup_history_300s.shrink_to_fit();
        self.paused = false;
        self.token_tx = None;
        self.popup_safe_budget_px = None;
        self.overview_caches.clear_all();
        self.tab_ui.clear_transient_on_close();
        self.settings_ui.clear_transient_on_close();
        let _ = self.sync_panel_fit_state();
        self.sync_schedule(false);
        // Release transient popup layout/snapshot/canvas heap pages immediately back to the OS.
        crate::trim_heap();
    }

    fn execute_nav_action(&mut self, action: NavAction) -> Task<Message> {
        match action {
            NavAction::None => Task::none(),
            NavAction::Open { tab, active_pill } => self.open_popup(tab, active_pill),
            NavAction::Close(id) => {
                self.finish_popup_close();
                Self::close_popup_task(id)
            }
            NavAction::Resync => {
                self.sync_schedule(true);
                Task::none()
            }
        }
    }

    fn sync_visual_cache_count(&mut self, clear_all: bool) {
        let target_len = self.config.top_bar.items.len();
        if self.visual_caches.len() != target_len {
            self.visual_caches
                .resize_with(target_len, canvas::Cache::new);
        }
        if clear_all {
            for cache in &self.visual_caches {
                cache.clear();
            }
        }
    }

    fn rebuild_panel_frame_sync(&mut self) {
        let empty_snap;
        let snap = if let Some(s) = self.popup_snapshot.as_deref() {
            s
        } else {
            empty_snap = SystemSnapshot::default();
            &empty_snap
        };
        let mut ring = pulse_telemetry::RingBuffer::with_capacity(self.popup_history.len());
        for &pt in &self.popup_history {
            ring.push(pt);
        }
        let (frame, _, _) = build_panel_frame(
            snap,
            &ring,
            &self.config,
            self.appearance.panel,
            self.render_generation,
        );
        self.panel_frame = frame;
    }

    fn persist_config_now(&mut self) {
        self.config_save_seq = self.config_save_seq.wrapping_add(1);
        if let Some(ref handler) = self.config_handler {
            let _ = self.config.write_entry(handler);
        } else if self.allow_disk_persist {
            let _ = self.config.save();
        }
        self.config_dirty = false;
        self.last_local_save_at = Some(Instant::now());
    }

    fn schedule_debounced_save(&mut self) -> Task<Message> {
        self.config_dirty = true;
        self.config_save_seq = self.config_save_seq.wrapping_add(1);
        let seq = self.config_save_seq;
        Task::perform(
            async move {
                tokio::time::sleep(Duration::from_millis(250)).await;
                seq
            },
            |seq| cosmic::Action::App(Message::Settings(SettingsMessage::DebouncedSaveTick(seq))),
        )
    }

    fn apply_config_mutation(
        &mut self,
        persist_mode: PersistMode,
        mutate: impl FnOnce(&mut PulseConfig),
    ) -> Task<Message> {
        let mut updated = (*self.config).clone();
        mutate(&mut updated);
        updated.top_bar.normalize_recent_hex_colors();
        if updated == *self.config {
            return Task::none();
        }
        self.config = Arc::new(updated);
        self.nav.clamp_active_pill(self.config.top_bar.items.len());
        self.render_generation = self.render_generation.wrapping_add(1);
        self.sync_visual_cache_count(true);
        self.rebuild_panel_frame_sync();
        self.overview_caches.clear_all();
        self.tab_ui.caches.clear_all();
        let _ = self.sync_panel_fit_state();
        self.sync_schedule(true);

        match persist_mode {
            PersistMode::Immediate => {
                self.persist_config_now();
                Task::none()
            }
            PersistMode::Debounced250ms => self.schedule_debounced_save(),
        }
    }

    fn handle_bridge_event(&mut self, event: BridgeEvent) -> Task<Message> {
        match event {
            BridgeEvent::Ready(handle) => {
                self.poller = Some(handle);
                let _ = self.sync_panel_fit_state();
                self.sync_schedule(true);
                Task::none()
            }
            BridgeEvent::Alerts(events) => {
                if !self.config.alerts.desktop_notifications || events.is_empty() {
                    return Task::none();
                }
                let tasks = events.into_iter().map(|ev| {
                    cosmic::iced::Task::future(async move {
                        let _ = dispatch_alert_dbus(ev).await;
                    })
                    .discard()
                });
                Task::batch(tasks)
            }
            BridgeEvent::Frame {
                panel,
                dirty_visuals,
                popup_snapshot,
                popup_history,
                popup_history_300s,
                smart_updated,
                smart_refresh_done,
            } => {
                self.reconcile_live_bounds();
                // Settle one-shot SMART refresh completion before generation filtering so a
                // concurrent config/theme generation bump never wedges `smart_refreshing = true`.
                if smart_updated {
                    self.tab_ui.smart_last_refreshed_at = Some(Instant::now());
                    self.tab_ui.smart_refreshing = false;
                } else if smart_refresh_done {
                    self.tab_ui.smart_refreshing = false;
                }
                if !should_accept_bridge_frame(panel.generation, self.render_generation) {
                    return Task::none();
                }
                self.panel_frame = panel;
                self.sync_visual_cache_count(false);
                for (idx, cache) in self.visual_caches.iter().enumerate() {
                    if dirty_visuals.is_dirty(idx) {
                        cache.clear();
                    }
                }
                if apply_popup_state(
                    &mut self.popup_snapshot,
                    &mut self.popup_history,
                    self.nav.is_open(),
                    self.paused,
                    popup_snapshot,
                    popup_history,
                ) && let Some(ref snap) = self.popup_snapshot
                {
                    if let Some(history_300s) = popup_history_300s {
                        self.popup_history_300s = history_300s;
                    } else if !matches!(self.nav.active_tab, TabId::Cpu | TabId::Memory)
                        && !self.popup_history_300s.is_empty()
                    {
                        self.popup_history_300s.clear();
                        self.popup_history_300s.shrink_to_fit();
                    }
                    self.tab_ui.record_snapshot(snap);
                    self.tab_ui.caches.clear_all();
                    let _ = self.overview_caches.invalidate_for_update(
                        snap,
                        &self.popup_history,
                        self.render_generation,
                    );
                }
                Task::none()
            }
        }
    }

    fn open_settings_tab(&mut self, focus_top_bar: bool) -> Task<Message> {
        let prev_section = self.settings_ui.active_tab;
        if focus_top_bar {
            self.settings_ui.active_tab = SettingsTab::TopBar;
        }
        let action = self
            .nav
            .on_select_tab(TabId::Settings, self.config.click_behavior);
        let task = self.execute_nav_action(action);
        if action == NavAction::None && focus_top_bar && prev_section != SettingsTab::TopBar {
            self.sync_schedule(true);
        }
        task
    }

    fn handle_select_tab(&mut self, tab: TabId) -> Task<Message> {
        if !matches!(tab, TabId::Cpu | TabId::Memory) && !self.popup_history_300s.is_empty() {
            self.popup_history_300s.clear();
            self.popup_history_300s.shrink_to_fit();
        }
        self.tab_ui.caches.clear_all();
        let action = self.nav.on_select_tab(tab, self.config.click_behavior);
        self.execute_nav_action(action)
    }

    fn handle_config_changed(&mut self, next_config: PulseConfig) {
        if self.config_dirty
            || self
                .last_local_save_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(500))
        {
            return;
        }
        if next_config == *self.config {
            return;
        }
        self.config = Arc::new(next_config);
        self.settings_ui.sysmon_cmd_draft = self
            .config
            .system_monitor_command
            .clone()
            .unwrap_or_default();
        self.settings_ui
            .color_studio
            .sync_from_config(self.appearance.panel, &self.config.theme);
        self.nav.clamp_active_pill(self.config.top_bar.items.len());
        self.render_generation = self.render_generation.wrapping_add(1);
        self.sync_visual_cache_count(true);
        self.rebuild_panel_frame_sync();
        self.overview_caches.clear_all();
        self.tab_ui.caches.clear_all();
        let _ = self.sync_panel_fit_state();
        self.sync_schedule(true);
    }

    fn handle_toggle_gpu_fdinfo(&mut self, enabled: bool) -> Task<Message> {
        self.apply_config_mutation(PersistMode::Immediate, |cfg| {
            cfg.enable_gpu_fdinfo = enabled;
        })
    }

    fn handle_pin_sensor_to_top_bar(&mut self, sensor_key: String, label: &str) -> Task<Message> {
        self.apply_config_mutation(PersistMode::Immediate, |cfg| {
            let _ = toggle_pin_sensor_item(&mut cfg.top_bar.items, sensor_key, label);
        })
    }

    fn handle_refresh_smart(&mut self) {
        if let Some(ref poller) = self.poller
            && poller.force_refresh_smart()
        {
            self.tab_ui.smart_refreshing = true;
        }
    }

    fn refresh_theme_appearance(&mut self, next: ThemeAppearance) {
        if apply_theme_appearance_change(
            &mut self.appearance,
            next,
            &mut self.render_generation,
            &mut self.overview_caches,
        ) {
            self.settings_ui
                .color_studio
                .sync_from_config(self.appearance.panel, &self.config.theme);
            self.tab_ui.caches.clear_all();
            self.sync_visual_cache_count(true);
            self.rebuild_panel_frame_sync();
            self.sync_schedule(true);
        }
    }

    #[allow(clippy::too_many_lines)]
    fn handle_settings_message(&mut self, msg: SettingsMessage) -> Task<Message> {
        match msg {
            // Navigation & Persistence
            SettingsMessage::SelectSection(tab) => {
                if self.settings_ui.active_tab != tab {
                    self.settings_ui.active_tab = tab;
                    self.sync_schedule(true);
                }
                Task::none()
            }
            SettingsMessage::DebouncedSaveTick(seq) => {
                if self.config_dirty && seq == self.config_save_seq {
                    self.persist_config_now();
                }
                Task::none()
            }
            SettingsMessage::ClipboardCopied(status) => {
                match self.settings_ui.active_tab {
                    SettingsTab::Colors => {
                        self.settings_ui.color_studio.bundle_status = Some(Ok(status));
                    }
                    _ => {
                        self.settings_ui.config_status = Some(Ok(status));
                    }
                }
                Task::none()
            }
            SettingsMessage::ClipboardReadForThemeBundle(opt_text) => {
                match opt_text {
                    Some(text) if !text.trim().is_empty() => {
                        self.settings_ui.color_studio.bundle_io_text = text;
                        self.settings_ui.color_studio.bundle_status =
                            Some(Ok(fl!("applet-pasted-theme-bundle")));
                    }
                    _ => {
                        self.settings_ui.color_studio.bundle_status =
                            Some(Err(fl!("applet-clipboard-empty")));
                    }
                }
                Task::none()
            }
            SettingsMessage::ClipboardReadForHex(opt_text) => {
                let Some(raw) = opt_text else {
                    self.settings_ui.color_studio.hex_error = Some(fl!("applet-clipboard-empty"));
                    return Task::none();
                };
                match self.settings_ui.color_studio.apply_hex_input(&raw) {
                    Ok(rgba) => {
                        let target = self.settings_ui.color_studio.target;
                        if target.element() == ColorElement::GraphFill {
                            return Task::none();
                        }
                        let spec = self.settings_ui.color_studio.build_color_spec();
                        self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                            write_target_override_spec(&mut cfg.theme, target, Some(spec));
                            cfg.top_bar.record_recent_hex_color(rgba);
                        })
                    }
                    Err(_) => Task::none(),
                }
            }

            // Top-Bar Composer
            SettingsMessage::ApplyPreset(preset) => {
                self.settings_ui.expanded_module_idx = None;
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.apply_preset(preset);
                })
            }
            SettingsMessage::MoveItemUp(idx) => {
                if idx == 0 || idx >= self.config.top_bar.items.len() {
                    return Task::none();
                }
                if self.settings_ui.expanded_module_idx == Some(idx) {
                    self.settings_ui.expanded_module_idx = Some(idx - 1);
                } else if self.settings_ui.expanded_module_idx == Some(idx - 1) {
                    self.settings_ui.expanded_module_idx = Some(idx);
                }
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if idx > 0 && idx < cfg.top_bar.items.len() {
                        cfg.top_bar.items.swap(idx - 1, idx);
                    }
                })
            }
            SettingsMessage::MoveItemDown(idx) => {
                if idx + 1 >= self.config.top_bar.items.len() {
                    return Task::none();
                }
                if self.settings_ui.expanded_module_idx == Some(idx) {
                    self.settings_ui.expanded_module_idx = Some(idx + 1);
                } else if self.settings_ui.expanded_module_idx == Some(idx + 1) {
                    self.settings_ui.expanded_module_idx = Some(idx);
                }
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if idx + 1 < cfg.top_bar.items.len() {
                        cfg.top_bar.items.swap(idx, idx + 1);
                    }
                })
            }
            SettingsMessage::ToggleItemEnabled(idx, enabled) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if let Some(item) = cfg.top_bar.items.get_mut(idx) {
                        item.set_enabled(enabled);
                    }
                })
            }
            SettingsMessage::RemoveItem(idx) => {
                if idx >= self.config.top_bar.items.len() {
                    return Task::none();
                }
                self.settings_ui.expanded_module_idx = match self.settings_ui.expanded_module_idx {
                    Some(exp) if exp == idx => None,
                    Some(exp) if exp > idx => Some(exp - 1),
                    other => other,
                };
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if idx < cfg.top_bar.items.len() {
                        cfg.top_bar.items.remove(idx);
                    }
                })
            }
            SettingsMessage::ToggleExpandItem(idx) => {
                if self.settings_ui.expanded_module_idx == Some(idx) {
                    self.settings_ui.expanded_module_idx = None;
                } else if idx < self.config.top_bar.items.len() {
                    self.settings_ui.expanded_module_idx = Some(idx);
                }
                Task::none()
            }
            SettingsMessage::ToggleAddModulePicker => {
                self.settings_ui.show_add_module_picker = !self.settings_ui.show_add_module_picker;
                Task::none()
            }
            SettingsMessage::ToggleAddSensorPicker => {
                self.settings_ui.show_add_sensor_picker = !self.settings_ui.show_add_sensor_picker;
                self.sync_schedule(true);
                Task::none()
            }
            SettingsMessage::AddItem(item) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.items.push(item);
                })
            }
            SettingsMessage::UpdateItem(idx, item) => {
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    if let Some(slot) = cfg.top_bar.items.get_mut(idx) {
                        *slot = item;
                    }
                })
            }
            SettingsMessage::SetContainerStyle(style) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.container_style = style;
                })
            }
            SettingsMessage::SetPillRadius(radius) => {
                let clamped = if radius.is_finite() {
                    radius.clamp(0.0, MAX_PILL_RADIUS)
                } else {
                    pulse_config::DEFAULT_PILL_RADIUS
                };
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.top_bar.pill_radius = clamped;
                })
            }
            SettingsMessage::SetPillPadding(pad) => {
                let clamped = pad.min(MAX_PILL_PADDING);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.top_bar.pill_padding = clamped;
                })
            }
            SettingsMessage::SetFontScale(scale) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.font_scale = scale;
                })
            }
            SettingsMessage::SetClickBehavior(behavior) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.click_behavior = behavior;
                })
            }

            // Color & Hex Studio
            SettingsMessage::SelectPalette(palette) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.theme.palette = palette;
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::ToggleExpandModuleColors(opt_mod) => {
                self.settings_ui.color_studio.expanded_module = opt_mod;
                Task::none()
            }
            SettingsMessage::SelectColorTarget(target) => {
                self.settings_ui.color_studio.target = target;
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                Task::none()
            }
            SettingsMessage::ApplyColorSpec(target, spec) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                });
                if self.settings_ui.color_studio.target == target {
                    self.settings_ui
                        .color_studio
                        .sync_from_config(self.appearance.panel, &self.config.theme);
                }
                task
            }
            SettingsMessage::ApplyTargetColorToAll(el) => {
                let task = if el == ColorElement::GraphFill {
                    let alpha = read_graph_fill_alpha(
                        &self.config.theme,
                        self.settings_ui.color_studio.target.module(),
                    );
                    self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                        apply_graph_fill_alpha_to_all(&mut cfg.theme, alpha);
                    })
                } else {
                    let spec = self.settings_ui.color_studio.build_color_spec();
                    self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                        apply_target_color_to_all(&mut cfg.theme, el, spec);
                    })
                };
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::ResetModuleColors(scope) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    reset_module_colors(&mut cfg.theme, scope);
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::ResetAllColorsToPalette => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    reset_all_colors_to_palette(&mut cfg.theme);
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::SetEditorHsva(h, s, v, a) => {
                let _rgba = self.settings_ui.color_studio.set_hsva(h, s, v, a);
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                })
            }
            SettingsMessage::SetEditorHexInput(raw) => {
                self.settings_ui.color_studio.set_hex_input_live(raw);
                Task::none()
            }
            SettingsMessage::CommitEditorHex => {
                let raw = self.settings_ui.color_studio.hex_input.clone();
                match self.settings_ui.color_studio.apply_hex_input(&raw) {
                    Ok(rgba) => {
                        let target = self.settings_ui.color_studio.target;
                        if target.element() == ColorElement::GraphFill {
                            return Task::none();
                        }
                        let spec = self.settings_ui.color_studio.build_color_spec();
                        self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                            write_target_override_spec(&mut cfg.theme, target, Some(spec));
                            cfg.top_bar.record_recent_hex_color(rgba);
                        })
                    }
                    Err(_) => Task::none(),
                }
            }
            SettingsMessage::PickSwatch(rgba) => {
                self.settings_ui.color_studio.set_active_rgba_for_stop(rgba);
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                    cfg.top_bar.record_recent_hex_color(rgba);
                })
            }
            SettingsMessage::CopyEditorHex => {
                let hex = self.settings_ui.color_studio.active_rgba.to_hex_string();
                let msg = fl!("applet-copied-hex", hex = hex.as_str());
                cosmic::iced::clipboard::write(hex).chain(Task::done(cosmic::Action::App(
                    Message::Settings(SettingsMessage::ClipboardCopied(msg)),
                )))
            }
            SettingsMessage::PasteEditorHex => cosmic::iced::clipboard::read().map(|opt| {
                cosmic::Action::App(Message::Settings(SettingsMessage::ClipboardReadForHex(opt)))
            }),
            SettingsMessage::ToggleThresholdEditor(enabled) => {
                self.settings_ui.color_studio.set_threshold_editing(
                    enabled,
                    self.appearance.panel,
                    &self.config.theme,
                );
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                })
            }
            SettingsMessage::SelectThresholdStop(stop) => {
                self.settings_ui.color_studio.select_threshold_stop(stop);
                Task::none()
            }
            SettingsMessage::SetThresholdMode(mode) => {
                self.settings_ui.color_studio.threshold_mode = mode;
                let target = self.settings_ui.color_studio.target;
                if !self.settings_ui.color_studio.threshold_editing
                    || target.element() == ColorElement::GraphFill
                {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                })
            }
            SettingsMessage::SetGraphFillAlpha(scope, alpha) => {
                let task = self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    write_graph_fill_alpha(&mut cfg.theme, scope, alpha);
                });
                if self.settings_ui.color_studio.target.element() == ColorElement::GraphFill
                    && self.settings_ui.color_studio.target.module() == scope
                {
                    self.settings_ui
                        .color_studio
                        .sync_from_config(self.appearance.panel, &self.config.theme);
                }
                task
            }
            SettingsMessage::ToggleContrastGuard(enabled) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.theme.contrast_guard_enabled = enabled;
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::SetMinContrastRatio(ratio) => {
                #[allow(clippy::cast_possible_truncation)]
                let fallback = WCAG_AA as f32;
                let clamped = if ratio.is_finite() {
                    ratio.clamp(MIN_CONFIG_CONTRAST_RATIO, MAX_CONFIG_CONTRAST_RATIO)
                } else {
                    fallback
                };
                let task = self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.theme.min_contrast_ratio = clamped;
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::AutoAdjustCurrentColor => {
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let panel_surface = effective_panel_surface(self.appearance.panel, &self.config);
                let min_ratio = f64::from(self.config.theme.effective_min_contrast_ratio());
                let fixed = auto_fix_contrast(
                    self.settings_ui.color_studio.active_rgba,
                    panel_surface,
                    min_ratio,
                );
                self.settings_ui
                    .color_studio
                    .set_active_rgba_for_stop(fixed);
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                    cfg.top_bar.record_recent_hex_color(fixed);
                })
            }
            SettingsMessage::SetThemeBundleName(name) => {
                self.settings_ui.color_studio.bundle_name = name;
                Task::none()
            }
            SettingsMessage::SetThemeBundleFormat(fmt) => {
                self.settings_ui.color_studio.bundle_format = fmt;
                Task::none()
            }
            SettingsMessage::SetThemeBundleText(text) => {
                self.settings_ui.color_studio.bundle_io_text = text;
                Task::none()
            }
            SettingsMessage::ExportThemeBundle => {
                let default_name = fl!("applet-custom-theme-name");
                let name = if self.settings_ui.color_studio.bundle_name.trim().is_empty() {
                    default_name.as_str()
                } else {
                    self.settings_ui.color_studio.bundle_name.as_str()
                };
                match export_theme_text(
                    name,
                    &self.config.theme,
                    self.settings_ui.color_studio.bundle_format,
                ) {
                    Ok(text) => {
                        self.settings_ui.color_studio.bundle_io_text = text;
                        self.settings_ui.color_studio.bundle_status =
                            Some(Ok(fl!("applet-exported-theme-bundle")));
                    }
                    Err(err) => {
                        self.settings_ui.color_studio.bundle_status =
                            Some(Err(crate::localize::theme_bundle_error_message(&err)));
                    }
                }
                Task::none()
            }
            SettingsMessage::CopyThemeBundle => {
                if self
                    .settings_ui
                    .color_studio
                    .bundle_io_text
                    .trim()
                    .is_empty()
                {
                    let default_name = fl!("applet-custom-theme-name");
                    let name = if self.settings_ui.color_studio.bundle_name.trim().is_empty() {
                        default_name.as_str()
                    } else {
                        self.settings_ui.color_studio.bundle_name.as_str()
                    };
                    match export_theme_text(
                        name,
                        &self.config.theme,
                        self.settings_ui.color_studio.bundle_format,
                    ) {
                        Ok(text) => self.settings_ui.color_studio.bundle_io_text = text,
                        Err(err) => {
                            self.settings_ui.color_studio.bundle_status =
                                Some(Err(crate::localize::theme_bundle_error_message(&err)));
                            return Task::none();
                        }
                    }
                }
                let text = self.settings_ui.color_studio.bundle_io_text.clone();
                cosmic::iced::clipboard::write(text).chain(Task::done(cosmic::Action::App(
                    Message::Settings(SettingsMessage::ClipboardCopied(fl!(
                        "applet-copied-theme-bundle"
                    ))),
                )))
            }
            SettingsMessage::PasteThemeBundle => cosmic::iced::clipboard::read().map(|opt| {
                cosmic::Action::App(Message::Settings(
                    SettingsMessage::ClipboardReadForThemeBundle(opt),
                ))
            }),
            SettingsMessage::ImportThemeBundle => {
                let raw = self.settings_ui.color_studio.bundle_io_text.clone();
                match import_theme_text(&raw) {
                    Ok(imported_theme) => {
                        let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                            cfg.theme = imported_theme;
                        });
                        self.settings_ui
                            .color_studio
                            .sync_from_config(self.appearance.panel, &self.config.theme);
                        self.settings_ui.color_studio.bundle_status =
                            Some(Ok(fl!("applet-imported-theme-bundle")));
                        task
                    }
                    Err(err) => {
                        self.settings_ui.color_studio.bundle_status =
                            Some(Err(crate::localize::theme_bundle_error_message(&err)));
                        Task::none()
                    }
                }
            }

            // Sensors
            SettingsMessage::SetSensorSearch(query) => {
                self.settings_ui.sensor_search = query;
                Task::none()
            }
            SettingsMessage::BeginEditSensorAlias(key, draft) => {
                self.settings_ui.editing_sensor_alias = Some((key, draft));
                Task::none()
            }
            SettingsMessage::UpdateSensorAliasDraft(draft) => {
                if let Some((_, ref mut cur)) = self.settings_ui.editing_sensor_alias {
                    *cur = draft;
                }
                Task::none()
            }
            SettingsMessage::CommitSensorAlias => {
                let Some((key, draft)) = self.settings_ui.editing_sensor_alias.take() else {
                    return Task::none();
                };
                let trimmed = draft.trim().to_owned();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if trimmed.is_empty() {
                        cfg.sensor_aliases.remove(&key);
                    } else {
                        cfg.sensor_aliases.insert(key, trimmed);
                    }
                })
            }
            SettingsMessage::ClearSensorAlias(key) => {
                if self
                    .settings_ui
                    .editing_sensor_alias
                    .as_ref()
                    .is_some_and(|(k, _)| k == &key)
                {
                    self.settings_ui.editing_sensor_alias = None;
                }
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.sensor_aliases.remove(&key);
                })
            }
            SettingsMessage::ToggleSensorHidden(key) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if !cfg.hidden_sensors.remove(&key) {
                        cfg.hidden_sensors.insert(key);
                    }
                })
            }
            SettingsMessage::TogglePinSensor { sensor_key, label } => {
                self.handle_pin_sensor_to_top_bar(sensor_key, &label)
            }
            SettingsMessage::ToggleNicHidden(nic) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if !cfg.hidden_nics.remove(&nic) {
                        cfg.hidden_nics.insert(nic);
                    }
                })
            }
            SettingsMessage::ToggleShowVirtualNics(show) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.show_virtual_nics = show;
                })
            }
            SettingsMessage::ToggleShowVpnNics(show) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.show_vpn_nics = show;
                })
            }
            SettingsMessage::ToggleRtd3SleepGuard(enabled) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.rtd3_sleep_guard = enabled;
                })
            }
            SettingsMessage::ToggleGpuFdinfo(enabled) => self.handle_toggle_gpu_fdinfo(enabled),

            // Alerts
            SettingsMessage::ToggleDesktopNotifications(enabled) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.alerts.desktop_notifications = enabled;
                })
            }
            SettingsMessage::SetAlertCooldownSecs(secs) => {
                let clamped = secs.clamp(MIN_ALERT_COOLDOWN_SECS, MAX_ALERT_COOLDOWN_SECS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.alerts.cooldown_secs = clamped;
                })
            }
            SettingsMessage::UpdateAlertRule(target, rule) => {
                let is_low = matches!(target, AlertRuleTarget::BatteryLow);
                let sanitized = sanitize_alert_threshold(rule, is_low);
                let immediate = match &target {
                    AlertRuleTarget::CpuUsage => {
                        self.config.alerts.cpu_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::CpuTemp => {
                        self.config.alerts.cpu_temp_c.notify != sanitized.notify
                    }
                    AlertRuleTarget::GpuUsage => {
                        self.config.alerts.gpu_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::GpuTemp => {
                        self.config.alerts.gpu_temp_c.notify != sanitized.notify
                    }
                    AlertRuleTarget::MemoryUsage => {
                        self.config.alerts.memory_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::SwapUsage => {
                        self.config.alerts.swap_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::DiskUsage => {
                        self.config.alerts.disk_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::BatteryLow => {
                        self.config.alerts.battery_low.notify != sanitized.notify
                    }
                    AlertRuleTarget::Sensor(key) => {
                        if self.settings_ui.selected_new_sensor_alert_key.as_deref()
                            == Some(key.as_str())
                        {
                            self.settings_ui.selected_new_sensor_alert_key = None;
                        }
                        self.config
                            .alerts
                            .sensor_overrides
                            .get(key)
                            .is_none_or(|prev| prev.notify != sanitized.notify)
                    }
                };
                let mode = if immediate {
                    PersistMode::Immediate
                } else {
                    PersistMode::Debounced250ms
                };
                self.apply_config_mutation(mode, move |cfg| match target {
                    AlertRuleTarget::CpuUsage => cfg.alerts.cpu_usage = sanitized,
                    AlertRuleTarget::CpuTemp => cfg.alerts.cpu_temp_c = sanitized,
                    AlertRuleTarget::GpuUsage => cfg.alerts.gpu_usage = sanitized,
                    AlertRuleTarget::GpuTemp => cfg.alerts.gpu_temp_c = sanitized,
                    AlertRuleTarget::MemoryUsage => cfg.alerts.memory_usage = sanitized,
                    AlertRuleTarget::SwapUsage => cfg.alerts.swap_usage = sanitized,
                    AlertRuleTarget::DiskUsage => cfg.alerts.disk_usage = sanitized,
                    AlertRuleTarget::BatteryLow => cfg.alerts.battery_low = sanitized,
                    AlertRuleTarget::Sensor(key) => {
                        cfg.alerts.sensor_overrides.insert(key, sanitized);
                    }
                })
            }
            SettingsMessage::SelectNewSensorAlertKey(key) => {
                self.settings_ui.selected_new_sensor_alert_key = key;
                Task::none()
            }
            SettingsMessage::RemoveSensorAlertRule(key) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.alerts.sensor_overrides.remove(&key);
                })
            }
            SettingsMessage::SendTestAlert => {
                let event = build_test_alert_event(&self.config);
                Task::perform(
                    async move {
                        dispatch_alert_dbus(event).await.map(|backend| {
                            fl!("applet-sent-test-alert", backend = backend.display_name())
                        })
                    },
                    |res| {
                        cosmic::Action::App(Message::Settings(
                            SettingsMessage::AlertDispatchFinished(res),
                        ))
                    },
                )
            }
            SettingsMessage::AlertDispatchFinished(res) => {
                self.settings_ui.alert_test_status = Some(res);
                Task::none()
            }

            // General
            SettingsMessage::SetClosedPollMs(ms) => {
                let clamped = ms.clamp(MIN_POLL_MS, MAX_POLL_MS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.closed_poll_ms = clamped;
                })
            }
            SettingsMessage::SetOpenPollMs(ms) => {
                let clamped = ms.clamp(MIN_POLL_MS, MAX_POLL_MS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.open_poll_ms = clamped;
                })
            }
            SettingsMessage::SetSmartCacheSecs(secs) => {
                let clamped = secs.clamp(MIN_SMART_CACHE_SECS, MAX_SMART_CACHE_SECS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.smart_cache_secs = clamped;
                })
            }
            SettingsMessage::SetTempUnit(unit) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.units.temp = unit;
                })
            }
            SettingsMessage::SetSizeStandard(std) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.units.size_standard = std;
                })
            }
            SettingsMessage::SetNetUnit(unit) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.units.net = unit;
                })
            }
            SettingsMessage::SetSystemMonitorDraft(draft) => {
                self.settings_ui.sysmon_cmd_draft = draft;
                Task::none()
            }
            SettingsMessage::CommitSystemMonitorCommand => {
                let trimmed = self.settings_ui.sysmon_cmd_draft.trim();
                if trimmed.contains(['\0', '\n', '\r']) {
                    self.settings_ui.config_status = Some(Err(fl!("applet-sysmon-invalid-chars")));
                    return Task::none();
                }
                let next_val = (!trimmed.is_empty()).then(|| trimmed.to_owned());
                self.settings_ui.sysmon_cmd_draft = next_val.clone().unwrap_or_default();
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.system_monitor_command = next_val;
                });
                self.settings_ui.config_status = Some(Ok(fl!(
                    "applet-sysmon-set",
                    command = self.config.effective_system_monitor_command(),
                )));
                task
            }
            SettingsMessage::ExportFullConfig => {
                match self.config.to_ron_pretty() {
                    Ok(ron) => {
                        self.settings_ui.config_export_text = ron;
                        self.settings_ui.config_status = Some(Ok(fl!("applet-exported-config")));
                    }
                    Err(err) => {
                        self.settings_ui.config_status = Some(Err(fl!(
                            "applet-export-config-failed",
                            error = err.to_string(),
                        )));
                    }
                }
                Task::none()
            }
            SettingsMessage::CopyFullConfig => {
                if self.settings_ui.config_export_text.is_empty() {
                    match self.config.to_ron_pretty() {
                        Ok(ron) => self.settings_ui.config_export_text = ron,
                        Err(err) => {
                            self.settings_ui.config_status = Some(Err(fl!(
                                "applet-export-config-failed",
                                error = err.to_string(),
                            )));
                            return Task::none();
                        }
                    }
                }
                let text = self.settings_ui.config_export_text.clone();
                cosmic::iced::clipboard::write(text).chain(Task::done(cosmic::Action::App(
                    Message::Settings(SettingsMessage::ClipboardCopied(fl!(
                        "applet-copied-config"
                    ))),
                )))
            }
            SettingsMessage::ArmResetDefaults(armed) => {
                self.settings_ui.reset_confirm_armed = armed;
                Task::none()
            }
            SettingsMessage::ConfirmResetDefaults => {
                self.settings_ui.reset_confirm_armed = false;
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    *cfg = PulseConfig::default();
                });
                self.settings_ui.sysmon_cmd_draft.clear();
                self.settings_ui.editing_sensor_alias = None;
                self.settings_ui.expanded_module_idx = None;
                self.settings_ui.selected_new_sensor_alert_key = None;
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                self.settings_ui.config_status = Some(Ok(fl!("applet-reset-defaults-done")));
                task
            }
        }
    }

    fn begin_system_monitor_launch(&mut self) -> MonitorLaunchAction {
        if self.pending_monitor_launch.is_some() {
            return MonitorLaunchAction::AlreadyPending;
        }
        let Some(ref tx) = self.token_tx else {
            return MonitorLaunchAction::SpawnNow(None);
        };

        self.monitor_launch_seq = self.monitor_launch_seq.wrapping_add(1);
        let seq = self.monitor_launch_seq;
        let exec_tag = format_monitor_exec_tag(seq);
        let req = TokenRequest {
            app_id: Self::APP_ID.to_owned(),
            exec: exec_tag.clone(),
        };

        if tx.send(req).is_ok() {
            self.pending_monitor_launch = Some(seq);
            MonitorLaunchAction::AwaitToken { exec_tag }
        } else {
            self.token_tx = None;
            MonitorLaunchAction::SpawnNow(None)
        }
    }

    fn handle_launch_system_monitor(&mut self) -> Task<Message> {
        match self.begin_system_monitor_launch() {
            MonitorLaunchAction::AlreadyPending => Task::none(),
            MonitorLaunchAction::AwaitToken { exec_tag } => Task::perform(
                async move {
                    tokio::time::sleep(TOKEN_REQUEST_TIMEOUT).await;
                    TokenUpdate::ActivationToken {
                        token: None,
                        exec: exec_tag,
                    }
                },
                |update| cosmic::Action::App(Message::ActivationToken(update)),
            ),
            MonitorLaunchAction::SpawnNow(token) => spawn_system_monitor_task(
                self.config.effective_system_monitor_command(),
                token.as_deref(),
            ),
        }
    }

    fn handle_activation_token_update(&mut self, update: TokenUpdate) -> TokenUpdateAction {
        match update {
            TokenUpdate::Init(tx) => {
                if self.nav.is_open() {
                    self.token_tx = Some(tx);
                } else {
                    // Drop immediately while closed so `wayland_handler` sees `Event::Closed`
                    // and exits cleanly instead of leaking an OS thread + Wayland connection.
                    drop(tx);
                    self.token_tx = None;
                }
                TokenUpdateAction::None
            }
            TokenUpdate::Finished => {
                self.token_tx = None;
                if self.pending_monitor_launch.take().is_some() {
                    TokenUpdateAction::SpawnSystemMonitor(None)
                } else {
                    TokenUpdateAction::None
                }
            }
            TokenUpdate::ActivationToken { token, exec } => {
                if matches_pending_monitor_exec(self.pending_monitor_launch, &exec) {
                    self.pending_monitor_launch = None;
                    TokenUpdateAction::SpawnSystemMonitor(token)
                } else {
                    TokenUpdateAction::None
                }
            }
        }
    }
}

impl Application for PulseApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let config_handler = PulseConfig::config_handler().ok();
        let config = Arc::new(
            config_handler
                .as_ref()
                .map_or_else(PulseConfig::default, PulseConfig::load_from_config),
        );
        let appearance = ThemeAppearance::from_applet(&core, None);

        // Build a deterministic placeholder panel frame immediately so fixed slots
        // reserve their exact zero-wobble dimensions on the very first layout pass.
        let empty_snap = SystemSnapshot::default();
        let empty_ring = pulse_telemetry::RingBuffer::with_capacity(0);
        let (panel_frame, _, _) =
            build_panel_frame(&empty_snap, &empty_ring, &config, appearance.panel, 0);

        let mut visual_caches = Vec::with_capacity(config.top_bar.items.len());
        visual_caches.resize_with(config.top_bar.items.len(), canvas::Cache::new);

        let mut color_studio = crate::widgets::color_studio::ColorStudioState::default();
        color_studio.sync_from_config(appearance.panel, &config.theme);
        let initial_fit = compute_top_bar_fit(&core, &config, false, None);
        let last_synced_bounds = core.applet.suggested_bounds;
        let settings_ui = SettingsState {
            sysmon_cmd_draft: config.system_monitor_command.clone().unwrap_or_default(),
            color_studio,
            panel_fit: Some(initial_fit),
            ..SettingsState::default()
        };

        let app = Self {
            core,
            nav: PopoverNavState::default(),
            config,
            config_handler,
            config_dirty: false,
            config_save_seq: 0,
            last_local_save_at: None,
            allow_disk_persist: true,
            appearance,
            render_generation: 0,
            poller: None,
            panel_frame,
            visual_caches,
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
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Self::Message> {
        Some(Message::PopupClosed(id))
    }

    fn on_escape(&mut self) -> Task<Self::Message> {
        if let Some(id) = self.nav.on_close_requested() {
            self.finish_popup_close();
            Self::close_popup_task(id)
        } else {
            Task::none()
        }
    }

    fn on_applet_settings(&mut self) -> Task<Self::Message> {
        self.appearance = ThemeAppearance::from_applet(&self.core, None);
        self.settings_ui
            .color_studio
            .sync_from_config(self.appearance.panel, &self.config.theme);
        self.render_generation = self.render_generation.wrapping_add(1);
        self.sync_visual_cache_count(true);
        self.rebuild_panel_frame_sync();
        self.overview_caches.clear_all();
        self.tab_ui.caches.clear_all();
        let _ = self.sync_panel_fit_state();
        self.sync_schedule(true);
        Task::none()
    }

    fn system_theme_update(
        &mut self,
        _keys: &[&'static str],
        new_theme: &cosmic::cosmic_theme::Theme,
    ) -> Task<Self::Message> {
        self.refresh_theme_appearance(ThemeAppearance::from_applet(&self.core, Some(new_theme)));
        Task::none()
    }

    fn system_theme_mode_update(
        &mut self,
        _keys: &[&'static str],
        new_mode: &cosmic::cosmic_theme::ThemeMode,
    ) -> Task<Self::Message> {
        // `libcosmic` invokes `system_theme_mode_update` BEFORE updating `cosmic::theme::active()`,
        // so derive the target system theme from `new_mode.is_dark` immediately.
        let mode_theme = if new_mode.is_dark {
            cosmic::theme::system_dark()
        } else {
            cosmic::theme::system_light()
        };
        self.refresh_theme_appearance(ThemeAppearance::from_applet(
            &self.core,
            Some(mode_theme.cosmic()),
        ));
        Task::none()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let telemetry_bridge = bridge::subscription().map(Message::Bridge);

        let config_watch = self
            .core
            .watch_config::<PulseConfig>(Self::APP_ID)
            .map(|update| Message::ConfigChanged(Box::new(update.config)));

        // Strictly gate `activation_token_subscription` to open popover windows so
        // `wayland_handler`'s OS thread and Wayland connection never live while closed.
        if let Some(popup_id) = self.nav.popup {
            let token_sub = activation_token_subscription((TypeId::of::<Self>(), popup_id))
                .map(Message::ActivationToken);
            Subscription::batch([telemetry_bridge, config_watch, token_sub])
        } else {
            Subscription::batch([telemetry_bridge, config_watch])
        }
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::PillClicked {
                pill_index,
                target_tab,
            } => {
                let action =
                    self.nav
                        .on_pill_clicked(pill_index, target_tab, self.config.click_behavior);
                self.execute_nav_action(action)
            }
            Message::FallbackClicked => {
                let action = self.nav.on_fallback_clicked(self.config.click_behavior);
                self.execute_nav_action(action)
            }
            Message::SelectTab(tab) => self.handle_select_tab(tab),
            Message::TogglePause => {
                self.paused = !self.paused;
                if !self.paused && self.nav.is_open() {
                    self.sync_schedule(true);
                }
                Task::none()
            }
            Message::OpenSettings => self.open_settings_tab(false),
            Message::OpenCustomizeTopBar => self.open_settings_tab(true),
            Message::LaunchSystemMonitor => self.handle_launch_system_monitor(),
            Message::ActivationToken(update) => match self.handle_activation_token_update(update) {
                TokenUpdateAction::SpawnSystemMonitor(token) => spawn_system_monitor_task(
                    self.config.effective_system_monitor_command(),
                    token.as_deref(),
                ),
                TokenUpdateAction::None => Task::none(),
            },
            Message::ClosePopup => {
                if let Some(id) = self.nav.on_close_requested() {
                    self.finish_popup_close();
                    Self::close_popup_task(id)
                } else {
                    Task::none()
                }
            }
            Message::PopupClosed(id) => {
                if self.nav.on_popup_closed(id) {
                    self.finish_popup_close();
                }
                Task::none()
            }
            Message::Bridge(event) => self.handle_bridge_event(event),
            Message::ConfigChanged(next_config) => {
                self.handle_config_changed(*next_config);
                Task::none()
            }
            Message::SetCpuHistoryRange(range) => {
                self.tab_ui.cpu_history_range = range;
                self.tab_ui.caches.cpu_sparkline.clear();
                Task::none()
            }
            Message::SetMemoryHistoryRange(range) => {
                self.tab_ui.memory_history_range = range;
                self.tab_ui.caches.memory_sparkline.clear();
                Task::none()
            }
            Message::SelectGpu(gpu_key) => {
                self.tab_ui.selected_gpu_key = Some(gpu_key);
                self.tab_ui.caches.gpu_sparkline.clear();
                self.tab_ui.caches.gpu_power_bar.clear();
                self.tab_ui.caches.gpu_vram_bar.clear();
                Task::none()
            }
            Message::ToggleGpuFdinfo(enabled) => self.handle_toggle_gpu_fdinfo(enabled),
            Message::PinSensorToTopBar { sensor_key, label } => {
                self.handle_pin_sensor_to_top_bar(sensor_key, &label)
            }
            Message::RefreshSmart => {
                self.handle_refresh_smart();
                Task::none()
            }
            Message::Settings(settings_msg) => self.handle_settings_message(settings_msg),
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let fit = self.current_panel_fit();
        view_top_bar(
            &self.core,
            &self.panel_frame,
            &fit,
            &self.visual_caches,
            self.nav.active_pill,
            self.nav.is_open(),
            |pill_index, target_tab| Message::PillClicked {
                pill_index,
                target_tab,
            },
            Message::FallbackClicked,
        )
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Self::Message> {
        if self.nav.popup != Some(id) {
            return widget::space().into();
        }
        let panel_fit = self.current_panel_fit();
        view_popup(&PopupViewProps {
            core: &self.core,
            config: &self.config,
            snapshot: self.popup_snapshot.as_deref(),
            history_60s: &self.popup_history,
            history_300s: &self.popup_history_300s,
            theme_ctx: self.appearance.popup,
            panel_theme_ctx: self.appearance.panel,
            panel_frame: &self.panel_frame,
            panel_fit,
            visual_caches: &self.visual_caches,
            active_tab: self.nav.active_tab,
            paused: self.paused,
            overview_caches: &self.overview_caches,
            tab_ui: &self.tab_ui,
            settings_state: &self.settings_ui,
            in_flatpak: crate::sandbox::is_flatpak(),
        })
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

/// Accepts a [`BridgeEvent::Frame`] only when its generation matches the applet's active
/// config/theme generation, discarding stale frames queued before a live reload.
const fn should_accept_bridge_frame(frame_generation: u64, current_generation: u64) -> bool {
    frame_generation == current_generation
}

/// Applies incoming popover snapshot and 60s history without allowing a stale closed-state
/// `None` frame to wipe out loaded data, and freezes updates while `paused` is `true`.
///
/// Returns `true` when new popup state was accepted (triggering selective cache invalidation).
fn apply_popup_state(
    snapshot_slot: &mut Option<Box<SystemSnapshot>>,
    history_slot: &mut Vec<HistoryPoint>,
    popover_open: bool,
    paused: bool,
    incoming_snapshot: Option<Box<SystemSnapshot>>,
    incoming_history: Option<Vec<HistoryPoint>>,
) -> bool {
    if !popover_open || paused {
        return false;
    }
    let Some(snap) = incoming_snapshot else {
        return false;
    };
    *snapshot_slot = Some(snap);
    if let Some(history) = incoming_history {
        *history_slot = history;
    }
    true
}

/// Updates `anchor_rect`'s major-axis extent (`width` for horizontal panels, `height` for
/// vertical side panels) so `xdg_positioner` centers the floating popover over the full bar.
fn apply_popup_anchor_dimensions(
    anchor_rect: &mut cosmic::iced::Rectangle<i32>,
    is_horizontal: bool,
    bar_major_px: f32,
) {
    if bar_major_px > 0.0 {
        #[allow(clippy::cast_possible_truncation)]
        let anchor_extent = bar_major_px.round().clamp(16.0, 4096.0) as i32;
        if is_horizontal {
            anchor_rect.width = anchor_extent;
        } else {
            anchor_rect.height = anchor_extent;
        }
    }
}

/// Resolves the initial popover tab for a panel click according to [`ClickBehavior`].
pub(crate) fn resolve_click_target_tab(
    click_behavior: ClickBehavior,
    pill_tab: Option<TabId>,
) -> TabId {
    match click_behavior {
        ClickBehavior::OpenOverview => TabId::Overview,
        ClickBehavior::JumpToTab(configured_default) => pill_tab.unwrap_or(configured_default),
    }
}

fn color_to_rgba8(color: Color) -> Rgba8 {
    Rgba8::from_rgba_f32([color.r, color.g, color.b, color.a])
}

fn theme_context_from_cosmic(c: &cosmic::cosmic_theme::Theme) -> ThemeContext {
    ThemeContext {
        accent: color_to_rgba8(Color::from(c.accent.base)),
        on_bg: color_to_rgba8(Color::from(c.on_bg_color())),
        bg_base: color_to_rgba8(Color::from(c.bg_color())),
        is_dark: c.is_dark,
    }
}

/// Applies panel-specific [`CosmicPanelBackground`] overrides (e.g. Dark/Light panel
/// independent of desktop theme, or custom RGB panel surface) onto a base [`ThemeContext`].
fn apply_panel_background(mut ctx: ThemeContext, bg: &CosmicPanelBackground) -> ThemeContext {
    if let CosmicPanelBackground::Color([r, g, b]) = *bg {
        let custom_bg = Rgba8::from_rgba_f32([r, g, b, 1.0]);
        let lum = pulse_config::relative_luminance(custom_bg);
        ctx.bg_base = custom_bg;
        ctx.is_dark = lum < 0.35;
    }
    ctx
}

fn theme_context_for_applet(
    core: &Core,
    system_override: Option<&cosmic::cosmic_theme::Theme>,
) -> ThemeContext {
    let base = match core.applet.background {
        CosmicPanelBackground::Dark | CosmicPanelBackground::Light => {
            let panel_theme = core.applet.theme().unwrap_or_else(cosmic::theme::active);
            theme_context_from_cosmic(panel_theme.cosmic())
        }
        CosmicPanelBackground::ThemeDefault | CosmicPanelBackground::Color(_) => {
            if let Some(theme) = system_override {
                theme_context_from_cosmic(theme)
            } else {
                let active = cosmic::theme::active();
                theme_context_from_cosmic(active.cosmic())
            }
        }
    };
    apply_panel_background(base, &core.applet.background)
}

/// Native COSMIC System Monitor executable launched strictly on user click.
const SYSTEM_MONITOR_EXEC: &str = "cosmic-monitor";

/// Flatpak host-launch helper used only when Pulse runs inside a Flatpak sandbox.
const FLATPAK_SPAWN_EXEC: &str = "flatpak-spawn";

/// Maximum time to wait for a Wayland XDG activation token before spawning without one.
const TOKEN_REQUEST_TIMEOUT: Duration = Duration::from_millis(500);

/// State transition outcome for [`PulseApplet::begin_system_monitor_launch`].
#[derive(Debug, PartialEq, Eq)]
enum MonitorLaunchAction {
    /// A token request is already in flight; ignore duplicate rapid clicks.
    AlreadyPending,
    /// Waiting on Wayland compositor token response (or timeout fallback) tagged by `exec_tag`.
    AwaitToken { exec_tag: String },
    /// Token channel unavailable or closed; launch immediately with optional token.
    SpawnNow(Option<String>),
}

/// State transition outcome for [`PulseApplet::handle_activation_token_update`].
#[derive(Debug, PartialEq, Eq)]
enum TokenUpdateAction {
    /// No external process launch should occur.
    None,
    /// Launch `cosmic-monitor` with an optional Wayland XDG activation token.
    SpawnSystemMonitor(Option<String>),
}

/// Pure, testable command specification for launching the external system monitor
/// (`cosmic-monitor` or user override) natively or via `flatpak-spawn --host`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SystemMonitorCommandSpec {
    program: String,
    args: Vec<String>,
    envs: Vec<(&'static str, String)>,
}

impl SystemMonitorCommandSpec {
    fn into_std_command(self) -> Command {
        let mut cmd = Command::new(self.program);
        cmd.args(self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for (key, value) in self.envs {
            cmd.env(key, value);
        }
        cmd
    }
}

fn sanitize_alert_threshold(rule: AlertThreshold, is_low_rule: bool) -> AlertThreshold {
    let (fallback_warn, fallback_crit) = if is_low_rule {
        (20.0, 10.0)
    } else {
        (75.0, 90.0)
    };
    let warn = if rule.warn.is_finite() {
        rule.warn
    } else {
        fallback_warn
    };
    let raw_crit = if rule.critical.is_finite() {
        rule.critical
    } else {
        fallback_crit
    };
    let critical = if is_low_rule {
        raw_crit.min(warn)
    } else {
        raw_crit.max(warn)
    };
    AlertThreshold::new(warn, critical, rule.notify)
}

fn format_monitor_exec_tag(seq: u64) -> String {
    format!("{SYSTEM_MONITOR_EXEC}#{seq}")
}

fn matches_pending_monitor_exec(pending: Option<u64>, exec: &str) -> bool {
    let Some(expected_seq) = pending else {
        return false;
    };
    if exec == SYSTEM_MONITOR_EXEC {
        return true;
    }
    exec.strip_prefix(SYSTEM_MONITOR_EXEC)
        .and_then(|rest| rest.strip_prefix('#'))
        .and_then(|num| num.parse::<u64>().ok())
        .is_some_and(|seq| seq == expected_seq)
}

/// Builds the Flatpak-aware command specification for launching the configured system monitor
/// command (splitting whitespace arguments without invoking a shell).
fn build_system_monitor_command(
    command_line: &str,
    is_flatpak: bool,
    activation_token: Option<&str>,
) -> SystemMonitorCommandSpec {
    let mut parts = command_line.split_ascii_whitespace();
    let base_program = parts.next().unwrap_or(SYSTEM_MONITOR_EXEC);
    let extra_args: Vec<&str> = parts.collect();
    let token = activation_token
        .map(str::trim)
        .filter(|tok| !tok.is_empty());

    if is_flatpak {
        let mut args = Vec::with_capacity(4 + extra_args.len());
        args.push(String::from("--host"));
        if let Some(tok) = token {
            args.push(format!("--env=XDG_ACTIVATION_TOKEN={tok}"));
            args.push(format!("--env=DESKTOP_STARTUP_ID={tok}"));
        }
        args.push(base_program.to_owned());
        args.extend(extra_args.into_iter().map(str::to_owned));
        SystemMonitorCommandSpec {
            program: String::from(FLATPAK_SPAWN_EXEC),
            args,
            envs: Vec::new(),
        }
    } else {
        let mut envs = Vec::with_capacity(2);
        if let Some(tok) = token {
            envs.push(("XDG_ACTIVATION_TOKEN", tok.to_owned()));
            envs.push(("DESKTOP_STARTUP_ID", tok.to_owned()));
        }
        SystemMonitorCommandSpec {
            program: base_program.to_owned(),
            args: extra_args.into_iter().map(str::to_owned).collect(),
            envs,
        }
    }
}

/// Spawns the configured system monitor (or `flatpak-spawn --host ...`) on the existing
/// Tokio runtime and reaps the child cleanly with zero zombies and zero extra OS threads.
fn spawn_system_monitor_task(command_line: &str, token: Option<&str>) -> Task<Message> {
    let spec = build_system_monitor_command(command_line, crate::sandbox::is_flatpak(), token);
    cosmic::iced::Task::future(async move {
        let mut cmd = spec.into_std_command();
        if let Ok(child) = cmd.spawn() {
            reap_child_async(child).await;
        }
    })
    .discard()
}

/// Opens a Linux `pidfd` for an unreaped child PID so Tokio's existing `epoll` reactor can
/// await process exit with zero extra OS threads and zero periodic polling wakeups.
#[cfg(target_os = "linux")]
fn open_pidfd(pid: u32) -> Option<std::os::fd::OwnedFd> {
    use std::os::fd::FromRawFd;
    use std::os::raw::{c_int, c_long};

    // Universal Linux kernel syscall number (`__NR_pidfd_open = 434` across architectures since 5.3).
    const SYS_PIDFD_OPEN: c_long = 434;
    const PIDFD_FLAGS: c_long = 0;

    unsafe extern "C" {
        fn syscall(number: c_long, ...) -> c_long;
    }

    let pid_arg = c_int::try_from(pid).ok()?;
    // SAFETY: `pidfd_open(pid, 0)` is a read-only Linux syscall returning either a fresh owned
    // file descriptor (`>= 0`) for our unreaped child PID or `-1` on error.
    let raw_fd = unsafe { syscall(SYS_PIDFD_OPEN, c_long::from(pid_arg), PIDFD_FLAGS) };
    let fd = c_int::try_from(raw_fd).ok()?;
    if fd < 0 {
        return None;
    }
    // SAFETY: `fd >= 0` is a newly created file descriptor owned exclusively by this caller.
    Some(unsafe { std::os::fd::OwnedFd::from_raw_fd(fd) })
}

/// Asynchronously reaps a spawned child process on the existing Tokio runtime with zero zombies
/// and zero extra OS threads.
async fn reap_child_async(mut child: Child) {
    if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
        return;
    }

    // SAFETY: `pidfd` is a valid, exclusively owned `OwnedFd` moved into `AsyncFd`, so it remains
    // open and refers to the same file description for the entire lifetime of the `AsyncFd`.
    #[cfg(target_os = "linux")]
    if let Some(pidfd) = open_pidfd(child.id())
        && let Ok(async_fd) = unsafe {
            tokio::io::unix::AsyncFd::register_with_interest(pidfd, tokio::io::Interest::READABLE)
        }
    {
        if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
            return;
        }
        while let Ok(mut guard) = async_fd.readable().await {
            if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
                return;
            }
            guard.clear_ready();
        }
    }

    // Fallback when `pidfd_open` is unavailable (e.g., restrictive seccomp policy):
    // non-blocking `try_wait` backoff on the existing Tokio timer wheel.
    let mut delay = Duration::from_millis(100);
    loop {
        if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
            return;
        }
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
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
    fn popover_nav_open_overview_opens_overview_and_reclick_closes() {
        let mut nav = PopoverNavState::default();
        let popup_id = window::Id::unique();

        // Clicking GPU pill under OpenOverview opens Overview anchored to pill 2.
        assert_eq!(
            nav.on_pill_clicked(2, TabId::Gpu, ClickBehavior::OpenOverview),
            NavAction::Open {
                tab: TabId::Overview,
                active_pill: Some(2),
            }
        );
        nav.on_opened(popup_id, TabId::Overview, Some(2));
        assert!(nav.is_open());

        // Switching tabs inside popover keeps active_pill under OpenOverview.
        assert_eq!(
            nav.on_select_tab(TabId::Memory, ClickBehavior::OpenOverview),
            NavAction::Resync
        );
        assert_eq!(nav.active_tab, TabId::Memory);
        assert_eq!(nav.active_pill, Some(2));

        // Selecting the already-active tab is a no-op.
        assert_eq!(
            nav.on_select_tab(TabId::Memory, ClickBehavior::OpenOverview),
            NavAction::None
        );

        // Clicking any pill while open under OpenOverview closes the popover.
        assert_eq!(
            nav.on_pill_clicked(0, TabId::Cpu, ClickBehavior::OpenOverview),
            NavAction::Close(popup_id)
        );
        assert!(!nav.is_open());
        assert_eq!(nav.active_pill, None);
    }

    #[test]
    fn popover_nav_jump_to_tab_switches_pills_clears_stale_pill_and_reclick_closes() {
        let mut nav = PopoverNavState::default();
        let popup_id = window::Id::unique();
        let jump = ClickBehavior::JumpToTab(TabId::Overview);

        // First click on CPU pill (0) opens directly on CPU tab.
        assert_eq!(
            nav.on_pill_clicked(0, TabId::Cpu, jump),
            NavAction::Open {
                tab: TabId::Cpu,
                active_pill: Some(0),
            }
        );
        nav.on_opened(popup_id, TabId::Cpu, Some(0));

        // Clicking Memory pill (4) while open switches tab & active_pill without closing.
        assert_eq!(
            nav.on_pill_clicked(4, TabId::Memory, jump),
            NavAction::Resync
        );
        assert_eq!(nav.active_tab, TabId::Memory);
        assert_eq!(nav.active_pill, Some(4));

        // Selecting Settings tab inside popover clears stale active_pill so clicking
        // Memory pill again jumps back to Memory rather than closing.
        assert_eq!(nav.on_select_tab(TabId::Settings, jump), NavAction::Resync);
        assert_eq!(nav.active_tab, TabId::Settings);
        assert_eq!(nav.active_pill, None);

        assert_eq!(
            nav.on_pill_clicked(4, TabId::Memory, jump),
            NavAction::Resync
        );
        assert_eq!(nav.active_tab, TabId::Memory);
        assert_eq!(nav.active_pill, Some(4));

        // Re-clicking the active Memory pill (4) now closes the popover.
        assert_eq!(
            nav.on_pill_clicked(4, TabId::Memory, jump),
            NavAction::Close(popup_id)
        );
        assert!(!nav.is_open());
        assert_eq!(nav.active_pill, None);
    }

    #[test]
    fn popover_nav_handles_fallback_config_shrink_and_unrelated_close_events() {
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

        // Config shrink clearing out-of-bounds active_pill while preserving in-bounds index.
        nav.clamp_active_pill(7);
        assert_eq!(nav.active_pill, Some(6));
        nav.clamp_active_pill(4);
        assert_eq!(nav.active_pill, None);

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

    fn drain_calloop_channel(
        rx: calloop::channel::Channel<TokenRequest>,
    ) -> (Vec<TokenRequest>, bool) {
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
        let MonitorLaunchAction::AwaitToken { exec_tag: exec2 } =
            applet.begin_system_monitor_launch()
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
}

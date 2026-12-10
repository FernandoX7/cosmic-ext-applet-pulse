// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Core `libcosmic` COSMIC panel applet controller for Pulse.
//!
//! Coordinates [`PulseApplet`] lifecycle (`init`, `subscription`, `update`, `view`,
//! `view_window`) while delegating state transitions to focused domain reducers under
//! [`update`].

#[cfg(test)]
mod tests;
mod update;

use std::any::TypeId;
use std::sync::Arc;
use std::time::Instant;

use cosmic::app::Task;
use cosmic::applet::token::subscription::{
    TokenRequest, TokenUpdate, activation_token_subscription,
};
use cosmic::cctk::sctk::reexports::calloop;
use cosmic::cosmic_config::Config as CosmicConfig;
use cosmic::iced::widget::canvas;
use cosmic::iced::{Subscription, window};
use cosmic::{Application, Core, Element, widget};
use pulse_config::{APP_ID, PulseConfig, TabId};
use pulse_telemetry::{HistoryPoint, SystemSnapshot};

use crate::bridge::{self, BridgeEvent, PollerHandle};
use crate::model::{PanelFrame, build_panel_frame};
use crate::popup::{PopupViewProps, view_popup};
use crate::top_bar::{compute_top_bar_fit, view_top_bar};
use crate::views::settings::{SettingsMessage, SettingsState};
use crate::views::tabs::{HistoryRange, TabUiState};
use crate::widgets::charts::OverviewChartCaches;

#[allow(unused_imports)]
pub(crate) use update::navigation::resolve_click_target_tab;

use update::ThemeAppearance;
use update::navigation::PopoverNavState;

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
    SetCpuHistoryRange(HistoryRange),
    /// User switched the Memory detail tab sparkline window (`60s` vs `5m`).
    SetMemoryHistoryRange(HistoryRange),
    /// User selected a specific GPU (PCI BDF or DRM card name) on the GPU tab.
    SelectGpu(String),
    /// User toggled opt-in Tier-2 `/proc/<pid>/fdinfo` DRM engine profiling on the GPU tab.
    ToggleGpuFdinfo(bool),
    /// User toggled pinning a canonical `hwmon` sensor to the COSMIC top bar from the Sensors tab.
    PinSensorToTopBar {
        /// Canonical cross-reboot sensor key (`SensorId::canonical_key()`).
        sensor_key: String,
        /// Friendly display label for the pinned pill.
        label: String,
    },
    /// User requested an immediate `UDisks2` SMART cache invalidation and refresh on the Storage tab.
    RefreshSmart,
    /// Inline Settings & Customization Studio action.
    Settings(SettingsMessage),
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
        update::dispatch_message(self, message)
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

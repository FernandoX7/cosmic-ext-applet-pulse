// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Core `libcosmic` COSMIC panel applet controller for Pulse.

use std::sync::Arc;
use std::time::Duration;

use cosmic::app::Task;
use cosmic::applet::cosmic_panel_config::CosmicPanelBackground;
use cosmic::iced::platform_specific::shell::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::widget::canvas;
use cosmic::iced::{Color, Subscription, window};
use cosmic::{Application, Core, Element, widget};
use pulse_config::{APP_ID, ClickBehavior, PulseConfig, Rgba8, TabId, ThemeContext};
use pulse_telemetry::SystemSnapshot;

use crate::bridge::{self, BridgeEvent, PollerHandle, PollerSchedule};
use crate::model::{PanelFrame, build_panel_frame};
use crate::popup::view_popup;
use crate::top_bar::{
    view_top_bar, visible_horizontal_bar_width_px, visible_vertical_bar_height_px,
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
    /// User selected a navigation tab inside the popover window.
    SelectTab(TabId),
    /// User explicitly closed the popover (close button or Escape).
    ClosePopup,
    /// Wayland/SCTK notification that a popup window closed.
    PopupClosed(window::Id),
    /// Telemetry bridge handshake or dirty frame delivery.
    Bridge(BridgeEvent),
    /// Live configuration update pushed from `cosmic-config` v1.
    ConfigChanged(Box<PulseConfig>),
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

/// Main state for the Pulse COSMIC panel applet.
pub(crate) struct PulseApplet {
    core: Core,
    nav: PopoverNavState,
    config: Arc<PulseConfig>,
    theme_ctx: ThemeContext,
    render_generation: u64,
    poller: Option<PollerHandle>,
    panel_frame: PanelFrame,
    visual_caches: Vec<canvas::Cache>,
    popup_snapshot: Option<Box<SystemSnapshot>>,
}

impl PulseApplet {
    fn sync_schedule(&self, immediate: bool) {
        let Some(ref poller) = self.poller else {
            return;
        };
        let popover_open = self.nav.is_open();
        let active_tab = popover_open.then_some(self.nav.active_tab);
        let poll_plan = self.config.required_poll_mask(popover_open, active_tab);
        let interval = Duration::from_millis(self.config.effective_poll_ms(popover_open));
        let smart_cache_ttl = self.config.effective_smart_cache_duration();

        poller.update_schedule(
            PollerSchedule {
                poll_plan,
                interval,
                popover_open,
                smart_cache_ttl,
                config: Arc::clone(&self.config),
                theme_ctx: self.theme_ctx,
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
        self.sync_schedule(true);

        let mut popup_settings =
            self.core
                .applet
                .get_popup_settings(main_window, new_id, None, None, None);
        let is_horizontal = self.core.applet.is_horizontal();
        let bar_major_px = if is_horizontal {
            visible_horizontal_bar_width_px(&self.panel_frame)
        } else {
            let (icon_w, _) = self.core.applet.suggested_size(true);
            let (_, pad_minor) = self.core.applet.suggested_padding(true);
            let panel_width = f32::from(icon_w.saturating_add(pad_minor.saturating_mul(2)));
            visible_vertical_bar_height_px(&self.panel_frame, f32::from(icon_w), panel_width)
        };
        apply_popup_anchor_dimensions(
            &mut popup_settings.positioner.anchor_rect,
            is_horizontal,
            bar_major_px,
        );
        get_popup(popup_settings)
    }

    fn finish_popup_close(&mut self) {
        self.popup_snapshot = None;
        self.sync_schedule(false);
        // Release transient popup layout/snapshot heap pages immediately back to the OS.
        crate::trim_heap();
    }

    fn execute_nav_action(&mut self, action: NavAction) -> Task<Message> {
        match action {
            NavAction::None => Task::none(),
            NavAction::Open { tab, active_pill } => self.open_popup(tab, active_pill),
            NavAction::Close(id) => {
                self.finish_popup_close();
                destroy_popup(id)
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

    fn refresh_theme_context(&mut self, next: ThemeContext) {
        if self.theme_ctx != next {
            self.theme_ctx = next;
            self.render_generation = self.render_generation.wrapping_add(1);
            self.sync_visual_cache_count(true);
            self.sync_schedule(true);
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
        let config = Arc::new(PulseConfig::load());
        let theme_ctx = theme_context_for_applet(&core, None);

        // Build a deterministic placeholder panel frame immediately so fixed slots
        // reserve their exact zero-wobble dimensions on the very first layout pass.
        let empty_snap = SystemSnapshot::default();
        let empty_ring = pulse_telemetry::RingBuffer::with_capacity(0);
        let (panel_frame, _, _) =
            build_panel_frame(&empty_snap, &empty_ring, &config, theme_ctx, 0);

        let mut visual_caches = Vec::with_capacity(config.top_bar.items.len());
        visual_caches.resize_with(config.top_bar.items.len(), canvas::Cache::new);

        let app = Self {
            core,
            nav: PopoverNavState::default(),
            config,
            theme_ctx,
            render_generation: 0,
            poller: None,
            panel_frame,
            visual_caches,
            popup_snapshot: None,
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Self::Message> {
        Some(Message::PopupClosed(id))
    }

    fn on_escape(&mut self) -> Task<Self::Message> {
        if let Some(id) = self.nav.on_close_requested() {
            self.finish_popup_close();
            destroy_popup(id)
        } else {
            Task::none()
        }
    }

    fn on_applet_settings(&mut self) -> Task<Self::Message> {
        self.theme_ctx = theme_context_for_applet(&self.core, None);
        self.render_generation = self.render_generation.wrapping_add(1);
        self.sync_visual_cache_count(true);
        self.sync_schedule(true);
        Task::none()
    }

    fn system_theme_update(
        &mut self,
        _keys: &[&'static str],
        new_theme: &cosmic::cosmic_theme::Theme,
    ) -> Task<Self::Message> {
        self.refresh_theme_context(theme_context_for_applet(&self.core, Some(new_theme)));
        Task::none()
    }

    fn system_theme_mode_update(
        &mut self,
        _keys: &[&'static str],
        _new_theme: &cosmic::cosmic_theme::ThemeMode,
    ) -> Task<Self::Message> {
        self.refresh_theme_context(theme_context_for_applet(&self.core, None));
        Task::none()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let telemetry_bridge = bridge::subscription().map(Message::Bridge);

        let config_watch = self
            .core
            .watch_config::<PulseConfig>(Self::APP_ID)
            .map(|update| Message::ConfigChanged(Box::new(update.config)));

        Subscription::batch([telemetry_bridge, config_watch])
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
            Message::SelectTab(tab) => {
                let action = self.nav.on_select_tab(tab, self.config.click_behavior);
                self.execute_nav_action(action)
            }
            Message::ClosePopup => {
                if let Some(id) = self.nav.on_close_requested() {
                    self.finish_popup_close();
                    destroy_popup(id)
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
            Message::Bridge(event) => match event {
                BridgeEvent::Ready(handle) => {
                    self.poller = Some(handle);
                    self.sync_schedule(true);
                    Task::none()
                }
                BridgeEvent::Frame {
                    panel,
                    dirty_visuals,
                    popup_snapshot,
                } => {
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
                    apply_popup_snapshot(
                        &mut self.popup_snapshot,
                        self.nav.is_open(),
                        popup_snapshot,
                    );
                    Task::none()
                }
            },
            Message::ConfigChanged(next_config) => {
                if *next_config == *self.config {
                    return Task::none();
                }
                self.config = Arc::new(*next_config);
                self.nav.clamp_active_pill(self.config.top_bar.items.len());
                self.render_generation = self.render_generation.wrapping_add(1);
                self.sync_visual_cache_count(true);
                self.sync_schedule(true);
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        view_top_bar(
            &self.core,
            &self.panel_frame,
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
        view_popup(
            &self.core,
            &self.config,
            self.popup_snapshot.as_deref(),
            self.nav.active_tab,
            Message::SelectTab,
            Message::ClosePopup,
        )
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

/// Applies an incoming popover snapshot without allowing a stale closed-state `None` frame
/// queued before `open_popup` to wipe out an already-loaded snapshot while the popover is open.
fn apply_popup_snapshot(
    slot: &mut Option<Box<SystemSnapshot>>,
    popover_open: bool,
    incoming: Option<Box<SystemSnapshot>>,
) {
    if popover_open && let Some(snap) = incoming {
        *slot = Some(snap);
    }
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
        let mut snap1 = SystemSnapshot::default();
        snap1.cpu.usage_percent = Some(42.0);
        let mut snap2 = SystemSnapshot::default();
        snap2.cpu.usage_percent = Some(77.0);

        // Closed popover ignores snapshots.
        apply_popup_snapshot(&mut slot, false, Some(Box::new(snap1.clone())));
        assert!(slot.is_none());

        // Open popover accepts fresh snapshot.
        apply_popup_snapshot(&mut slot, true, Some(Box::new(snap1)));
        assert_eq!(slot.as_ref().and_then(|s| s.cpu.usage_percent), Some(42.0));

        // Stale in-flight closed-state `None` frame must NOT wipe an open popover's snapshot.
        apply_popup_snapshot(&mut slot, true, None);
        assert_eq!(slot.as_ref().and_then(|s| s.cpu.usage_percent), Some(42.0));

        // Subsequent open-state snapshot replaces cleanly.
        apply_popup_snapshot(&mut slot, true, Some(Box::new(snap2)));
        assert_eq!(slot.as_ref().and_then(|s| s.cpu.usage_percent), Some(77.0));
    }
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Message dispatch, live configuration persistence, and theme-appearance coordination
//! for [`PulseApplet`].

pub(super) mod navigation;
pub(super) mod popup;
pub(super) mod settings;
pub(super) mod telemetry;

use std::sync::Arc;
use std::time::{Duration, Instant};

use cosmic::Core;
use cosmic::app::Task;
use cosmic::applet::cosmic_panel_config::CosmicPanelBackground;
use cosmic::cosmic_config::CosmicConfigEntry as _;
use cosmic::iced::Color;
use cosmic::iced::widget::canvas;
use pulse_config::{PulseConfig, Rgba8, ThemeContext};
use pulse_telemetry::SystemSnapshot;

use crate::model::build_panel_frame;
use crate::views::settings::SettingsMessage;
use crate::widgets::charts::OverviewChartCaches;

use super::{Message, PulseApplet};
use popup::{TokenUpdateAction, spawn_system_monitor_task};

/// Persistence cadence for live configuration mutations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PersistMode {
    Immediate,
    Debounced250ms,
}

/// Tracked COSMIC appearance state covering both panel and popover surfaces.
///
/// Tracking `popup`, `is_high_contrast`, and `frosted_applets` alongside `panel` ensures
/// toggling Light/Dark, accent color, High-Contrast, or COSMIC Frosted Glass always bumps
/// `render_generation` and clears `overview_caches` (even when the panel overrides its own
/// background to Dark/Light or when live telemetry updates are paused).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ThemeAppearance {
    /// Theme context for the top-bar pills over `core.applet.background`.
    pub(super) panel: ThemeContext,
    /// Theme context for the floating popover (always tracks the live desktop theme).
    pub(super) popup: ThemeContext,
    /// Whether COSMIC high-contrast mode is enabled.
    pub(super) is_high_contrast: bool,
    /// Whether COSMIC Frosted Glass applet blur (`theme.frosted_applets`) is enabled.
    pub(super) frosted_applets: bool,
}

impl ThemeAppearance {
    pub(super) fn from_applet(
        core: &Core,
        system_override: Option<&cosmic::cosmic_theme::Theme>,
    ) -> Self {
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

/// Dispatches an incoming [`Message`] to the appropriate domain reducer on [`PulseApplet`].
pub(super) fn dispatch_message(app: &mut PulseApplet, message: Message) -> Task<Message> {
    match message {
        Message::PillClicked {
            pill_index,
            target_tab,
        } => {
            let action = app
                .nav
                .on_pill_clicked(pill_index, target_tab, app.config.click_behavior);
            app.execute_nav_action(action)
        }
        Message::FallbackClicked => {
            let action = app.nav.on_fallback_clicked(app.config.click_behavior);
            app.execute_nav_action(action)
        }
        Message::SelectTab(tab) => app.handle_select_tab(tab),
        Message::TogglePause => app.handle_toggle_pause(),
        Message::OpenSettings => app.open_settings_tab(false),
        Message::OpenCustomizeTopBar => app.open_settings_tab(true),
        Message::LaunchSystemMonitor => app.handle_launch_system_monitor(),
        Message::ActivationToken(update) => match app.handle_activation_token_update(update) {
            TokenUpdateAction::SpawnSystemMonitor(token) => spawn_system_monitor_task(
                app.config.effective_system_monitor_command(),
                token.as_deref(),
            ),
            TokenUpdateAction::None => Task::none(),
        },
        Message::ClosePopup => {
            if let Some(id) = app.nav.on_close_requested() {
                app.finish_popup_close();
                PulseApplet::close_popup_task(id)
            } else {
                Task::none()
            }
        }
        Message::PopupClosed(id) => {
            if app.nav.on_popup_closed(id) {
                app.finish_popup_close();
            }
            Task::none()
        }
        Message::Bridge(event) => app.handle_bridge_event(event),
        Message::ConfigChanged(next_config) => {
            app.handle_config_changed(*next_config);
            Task::none()
        }
        Message::SetCpuHistoryRange(range) => app.handle_set_cpu_history_range(range),
        Message::SetMemoryHistoryRange(range) => app.handle_set_memory_history_range(range),
        Message::SelectGpu(gpu_key) => app.handle_select_gpu(gpu_key),
        Message::ToggleGpuFdinfo(enabled) => app.handle_toggle_gpu_fdinfo(enabled),
        Message::PinSensorToTopBar { sensor_key, label } => {
            app.handle_pin_sensor_to_top_bar(sensor_key, &label)
        }
        Message::RefreshSmart => {
            app.handle_refresh_smart();
            Task::none()
        }
        Message::Settings(settings_msg) => app.handle_settings_message(settings_msg),
    }
}

/// Applies a [`ThemeAppearance`] transition, bumping `render_generation` and clearing all
/// Overview canvas caches whenever Light/Dark, accent, High-Contrast, or Frosted Glass changes.
///
/// Returns `true` if appearance changed.
pub(super) fn apply_theme_appearance_change(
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
pub(super) fn apply_panel_background(
    mut ctx: ThemeContext,
    bg: &CosmicPanelBackground,
) -> ThemeContext {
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

impl PulseApplet {
    pub(super) fn sync_visual_cache_count(&mut self, clear_all: bool) {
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

    pub(super) fn rebuild_panel_frame_sync(&mut self) {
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

    pub(super) fn persist_config_now(&mut self) {
        self.config_save_seq = self.config_save_seq.wrapping_add(1);
        if let Some(ref handler) = self.config_handler {
            let _ = self.config.write_entry(handler);
        } else if self.allow_disk_persist {
            let _ = self.config.save();
        }
        self.config_dirty = false;
        self.last_local_save_at = Some(Instant::now());
    }

    pub(super) fn schedule_debounced_save(&mut self) -> Task<Message> {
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

    pub(super) fn apply_config_mutation(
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

    pub(super) fn handle_config_changed(&mut self, next_config: PulseConfig) {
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

    pub(super) fn refresh_theme_appearance(&mut self, next: ThemeAppearance) {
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
}

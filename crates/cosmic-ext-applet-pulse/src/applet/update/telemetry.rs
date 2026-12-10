// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Telemetry bridge frame ingestion, selective active-tab canvas cache invalidation,
//! alert dispatch, and detail-tab telemetry control reducers for [`PulseApplet`].

use std::time::Instant;

use cosmic::app::Task;
use pulse_config::TabId;
use pulse_telemetry::{HistoryPoint, SystemSnapshot};

use crate::alerts::dispatch_alert_dbus;
use crate::bridge::BridgeEvent;
use crate::views::tabs::{HistoryRange, toggle_pin_sensor_item};

use super::super::{Message, PulseApplet};
use super::PersistMode;

/// Accepts a [`BridgeEvent::Frame`] only when its generation matches the applet's active
/// config/theme generation, discarding stale frames queued before a live reload.
pub(in crate::applet) const fn should_accept_bridge_frame(
    frame_generation: u64,
    current_generation: u64,
) -> bool {
    frame_generation == current_generation
}

/// Applies incoming popover snapshot and 60s history without allowing a stale closed-state
/// `None` frame to wipe out loaded data, and freezes updates while `paused` is `true`.
///
/// Returns `true` when new popup state was accepted (triggering selective cache invalidation).
pub(in crate::applet) fn apply_popup_state(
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

impl PulseApplet {
    pub(in crate::applet) fn handle_bridge_event(&mut self, event: BridgeEvent) -> Task<Message> {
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
                let prev_hidden = self.panel_frame.runtime_hidden_flags(&self.config);
                self.panel_frame = panel;
                let next_hidden = self.panel_frame.runtime_hidden_flags(&self.config);
                if prev_hidden != next_hidden {
                    let _ = self.sync_panel_fit_state();
                    self.sync_schedule(false);
                }
                if self.nav.is_open() {
                    self.sync_active_pill();
                }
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
                    let _ = self.tab_ui.invalidate_caches_for_active_tab(
                        self.nav.active_tab,
                        snap,
                        &self.popup_history,
                        &self.popup_history_300s,
                        Some(&self.config),
                        self.render_generation,
                    );
                    if self.nav.active_tab == TabId::Overview {
                        let _ = self.overview_caches.invalidate_for_update(
                            snap,
                            &self.popup_history,
                            self.render_generation,
                        );
                    }
                }
                Task::none()
            }
        }
    }

    pub(super) fn handle_set_cpu_history_range(&mut self, range: HistoryRange) -> Task<Message> {
        self.tab_ui.cpu_history_range = range;
        self.tab_ui.caches.cpu_sparkline.clear();
        Task::none()
    }

    pub(super) fn handle_set_memory_history_range(&mut self, range: HistoryRange) -> Task<Message> {
        self.tab_ui.memory_history_range = range;
        self.tab_ui.caches.memory_sparkline.clear();
        Task::none()
    }

    pub(super) fn handle_select_gpu(&mut self, gpu_key: String) -> Task<Message> {
        self.tab_ui.selected_gpu_key = Some(gpu_key);
        self.tab_ui.caches.gpu_sparkline.clear();
        self.tab_ui.caches.gpu_power_bar.clear();
        self.tab_ui.caches.gpu_vram_bar.clear();
        Task::none()
    }

    pub(super) fn handle_toggle_gpu_fdinfo(&mut self, enabled: bool) -> Task<Message> {
        self.apply_config_mutation(PersistMode::Immediate, |cfg| {
            cfg.enable_gpu_fdinfo = enabled;
        })
    }

    pub(super) fn handle_pin_sensor_to_top_bar(
        &mut self,
        sensor_key: String,
        label: &str,
    ) -> Task<Message> {
        self.apply_config_mutation(PersistMode::Immediate, |cfg| {
            let _ = toggle_pin_sensor_item(&mut cfg.top_bar.items, sensor_key, label);
        })
    }

    pub(super) fn handle_refresh_smart(&mut self) {
        if let Some(ref poller) = self.poller
            && poller.force_refresh_smart()
        {
            self.tab_ui.smart_refreshing = true;
        }
    }
}

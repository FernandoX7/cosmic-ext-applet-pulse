// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure click/tab/popover navigation state machine and tab-switching reducer for [`PulseApplet`].

use cosmic::app::Task;
use cosmic::iced::window;
use pulse_config::{ClickBehavior, TabId};

use crate::views::settings::SettingsTab;

use super::super::{Message, PulseApplet};

/// Action returned by [`PopoverNavState`] transitions for [`PulseApplet`] to execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::applet) enum NavAction {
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
pub(in crate::applet) struct PopoverNavState {
    pub(in crate::applet) popup: Option<window::Id>,
    pub(in crate::applet) active_tab: TabId,
    pub(in crate::applet) active_pill: Option<usize>,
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
    pub(in crate::applet) const fn is_open(&self) -> bool {
        self.popup.is_some()
    }

    pub(in crate::applet) fn on_opened(
        &mut self,
        id: window::Id,
        tab: TabId,
        active_pill: Option<usize>,
    ) {
        self.popup = Some(id);
        self.active_tab = tab;
        self.active_pill = active_pill;
    }

    pub(in crate::applet) fn clear_closed(&mut self) {
        self.popup = None;
        self.active_pill = None;
    }

    pub(in crate::applet) fn on_pill_clicked(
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

    pub(in crate::applet) fn on_fallback_clicked(
        &mut self,
        click_behavior: ClickBehavior,
    ) -> NavAction {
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

    pub(in crate::applet) fn on_select_tab(
        &mut self,
        tab: TabId,
        click_behavior: ClickBehavior,
    ) -> NavAction {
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

    pub(in crate::applet) fn on_close_requested(&mut self) -> Option<window::Id> {
        let id = self.popup?;
        self.clear_closed();
        Some(id)
    }

    pub(in crate::applet) fn on_popup_closed(&mut self, id: window::Id) -> bool {
        if self.popup == Some(id) {
            self.clear_closed();
            true
        } else {
            false
        }
    }

    pub(in crate::applet) fn clamp_active_pill(&mut self, item_count: usize) {
        if self.active_pill.is_some_and(|idx| idx >= item_count) {
            self.active_pill = None;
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

impl PulseApplet {
    pub(super) fn execute_nav_action(&mut self, action: NavAction) -> Task<Message> {
        match action {
            NavAction::None => Task::none(),
            NavAction::Open { tab, active_pill } => self.open_popup(tab, active_pill),
            NavAction::Close(id) => {
                self.finish_popup_close();
                Self::close_popup_task(id)
            }
            NavAction::Resync => {
                self.on_active_tab_changed();
                self.sync_schedule(true);
                Task::none()
            }
        }
    }

    /// Cleans transient buffers and invalidates the newly active tab's canvas caches so
    /// switching back to `Overview` (whose caches are skipped while on detail tabs) or to any
    /// diagnostic tab immediately renders fresh geometry even while paused.
    fn on_active_tab_changed(&mut self) {
        if !matches!(self.nav.active_tab, TabId::Cpu | TabId::Memory)
            && !self.popup_history_300s.is_empty()
        {
            self.popup_history_300s.clear();
            self.popup_history_300s.shrink_to_fit();
        }
        if self.nav.active_tab == TabId::Overview {
            self.overview_caches.clear_all();
        } else {
            self.tab_ui.caches.clear_all();
        }
    }

    pub(super) fn open_settings_tab(&mut self, focus_top_bar: bool) -> Task<Message> {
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

    pub(super) fn handle_select_tab(&mut self, tab: TabId) -> Task<Message> {
        if !matches!(tab, TabId::Cpu | TabId::Memory) && !self.popup_history_300s.is_empty() {
            self.popup_history_300s.clear();
            self.popup_history_300s.shrink_to_fit();
        }
        let action = self.nav.on_select_tab(tab, self.config.click_behavior);
        self.execute_nav_action(action)
    }

    pub(super) fn handle_toggle_pause(&mut self) -> Task<Message> {
        self.paused = !self.paused;
        if !self.paused && self.nav.is_open() {
            self.sync_schedule(true);
        }
        Task::none()
    }
}

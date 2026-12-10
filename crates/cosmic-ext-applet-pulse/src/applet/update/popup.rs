// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Popover lifecycle, panel space-budget guard, poller schedule reconciliation, and
//! popover-scoped System Monitor launch (`activation_token_subscription` + `pidfd_open` reaping).

use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use cosmic::Application as _;
use cosmic::app::Task;
use cosmic::applet::token::subscription::{TokenRequest, TokenUpdate};
use cosmic::iced::window;
use cosmic::surface::action::{LiveSettings, app_popup, destroy_popup};
use pulse_config::{PollMask, PollPlan, TabId, TopBarFitPlan};
use pulse_telemetry::CoretempMode;

use crate::bridge::PollerSchedule;
use crate::popup::popup_positioner_limits;
use crate::top_bar::{
    compute_panel_budget_px, compute_top_bar_fit_for_frame, visible_horizontal_bar_width_px,
    visible_vertical_bar_height_px,
};
use crate::views::settings::SettingsTab;

use super::super::{Message, PulseApplet};
use super::{ThemeAppearance, apply_theme_appearance_change};

/// Native COSMIC System Monitor executable launched strictly on user click.
const SYSTEM_MONITOR_EXEC: &str = "cosmic-monitor";

/// Flatpak host-launch helper used only when Pulse runs inside a Flatpak sandbox.
const FLATPAK_SPAWN_EXEC: &str = "flatpak-spawn";

/// Maximum time to wait for a Wayland XDG activation token before spawning without one.
const TOKEN_REQUEST_TIMEOUT: Duration = Duration::from_millis(500);

/// State transition outcome for [`PulseApplet::begin_system_monitor_launch`].
#[derive(Debug, PartialEq, Eq)]
pub(in crate::applet) enum MonitorLaunchAction {
    /// A token request is already in flight; ignore duplicate rapid clicks.
    AlreadyPending,
    /// Waiting on Wayland compositor token response (or timeout fallback) tagged by `exec_tag`.
    AwaitToken { exec_tag: String },
    /// Token channel unavailable or closed; launch immediately with optional token.
    SpawnNow(Option<String>),
}

/// State transition outcome for [`PulseApplet::handle_activation_token_update`].
#[derive(Debug, PartialEq, Eq)]
pub(in crate::applet) enum TokenUpdateAction {
    /// No external process launch should occur.
    None,
    /// Launch `cosmic-monitor` with an optional Wayland XDG activation token.
    SpawnSystemMonitor(Option<String>),
}

/// Pure, testable command specification for launching the external system monitor
/// (`cosmic-monitor` or user override) natively or via `flatpak-spawn --host`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::applet) struct SystemMonitorCommandSpec {
    pub(in crate::applet) program: String,
    pub(in crate::applet) args: Vec<String>,
    pub(in crate::applet) envs: Vec<(&'static str, String)>,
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

impl PulseApplet {
    pub(in crate::applet) fn current_panel_fit(&self) -> TopBarFitPlan {
        compute_top_bar_fit_for_frame(
            &self.core,
            &self.config,
            Some(&self.panel_frame),
            self.nav.is_open(),
            self.popup_safe_budget_px,
        )
    }

    pub(super) fn effective_poll_plan_for_fit(
        &self,
        fit: &TopBarFitPlan,
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        let transient_hidden = self.panel_frame.transient_hidden_indices(&self.config);
        let caps = self
            .popup_snapshot
            .as_deref()
            .map(pulse_config::DeviceCapabilities::from_snapshot);
        let mut poll_plan = self.config.required_poll_plan_for_fit_with_context(
            fit,
            &transient_hidden,
            caps.as_ref(),
            popover_open,
            active_tab,
        );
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

    pub(in crate::applet) fn effective_poll_plan(
        &self,
        popover_open: bool,
        active_tab: Option<TabId>,
    ) -> PollPlan {
        let fit = self.current_panel_fit();
        self.effective_poll_plan_for_fit(&fit, popover_open, active_tab)
    }

    /// Synchronizes `popup_safe_budget_px`, `last_synced_bounds`, and `settings_ui.panel_fit`
    /// with live `core.applet.suggested_bounds` and config.
    pub(in crate::applet) fn sync_panel_fit_state(&mut self) -> (TopBarFitPlan, bool) {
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
        self.sync_active_pill_for_fit(&fit);
        (fit, bounds_changed || fit_changed)
    }

    /// Detects silent `libcosmic` updates to `core.applet.suggested_bounds` and reconciles
    /// `settings_ui.panel_fit` and `PollerSchedule` (pruning or restoring space-shed polls).
    pub(in crate::applet) fn reconcile_live_bounds(&mut self) {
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

    pub(in crate::applet) fn sync_schedule(&self, immediate: bool) {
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

    pub(super) fn open_popup(&mut self, tab: TabId, active_pill: Option<usize>) -> Task<Message> {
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

    pub(in crate::applet) fn close_popup_task(id: window::Id) -> Task<Message> {
        cosmic::task::message(cosmic::Action::Surface(destroy_popup(id)))
    }

    pub(in crate::applet) fn finish_popup_close(&mut self) {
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

    pub(in crate::applet) fn begin_system_monitor_launch(&mut self) -> MonitorLaunchAction {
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

    pub(super) fn handle_launch_system_monitor(&mut self) -> Task<Message> {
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

    pub(in crate::applet) fn handle_activation_token_update(
        &mut self,
        update: TokenUpdate,
    ) -> TokenUpdateAction {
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

/// Updates `anchor_rect`'s major-axis extent (`width` for horizontal panels, `height` for
/// vertical side panels) so `xdg_positioner` centers the floating popover over the full bar.
pub(in crate::applet) fn apply_popup_anchor_dimensions(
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
pub(in crate::applet) fn build_system_monitor_command(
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
///
/// When the default `"cosmic-monitor"` binary is unavailable on minimal/non-Pop!_OS COSMIC
/// installations, falls back read-only across common Linux desktop system monitors.
pub(super) fn spawn_system_monitor_task(command_line: &str, token: Option<&str>) -> Task<Message> {
    let is_flatpak = crate::sandbox::is_flatpak();
    let trimmed = command_line.trim();
    let is_default = trimmed.is_empty() || trimmed == SYSTEM_MONITOR_EXEC;
    let primary = build_system_monitor_command(command_line, is_flatpak, token);
    let fallbacks: Vec<SystemMonitorCommandSpec> = if is_default && !is_flatpak {
        ["gnome-system-monitor", "missioncenter", "resources"]
            .into_iter()
            .map(|bin| build_system_monitor_command(bin, false, token))
            .collect()
    } else {
        Vec::new()
    };

    cosmic::iced::Task::future(async move {
        let mut cmd = primary.into_std_command();
        match cmd.spawn() {
            Ok(child) => {
                reap_child_async(child).await;
            }
            Err(_) => {
                for spec in fallbacks {
                    let mut fb_cmd = spec.into_std_command();
                    if let Ok(child) = fb_cmd.spawn() {
                        reap_child_async(child).await;
                        break;
                    }
                }
            }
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

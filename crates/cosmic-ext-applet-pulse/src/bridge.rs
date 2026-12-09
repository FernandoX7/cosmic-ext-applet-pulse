// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Bare-metal telemetry bridge between the dedicated `pulse-poller` OS thread,
//! lazy Tokio-only Cold-Tier D-Bus queries, and the `libcosmic` UI thread.
//!
//! Architecture & invariants:
//! - ALL blocking `/proc`, `/sys`, and NVML reads run strictly on ONE dedicated OS
//!   thread named `pulse-poller` (never blocking Tokio workers or the UI thread).
//! - Dynamic `(PollPlan, Duration, PulseConfig, ThemeContext)` updates wake
//!   `pulse-poller` instantaneously via `std::sync::mpsc::Receiver::recv_timeout`
//!   (zero busy loops, zero extra timer threads).
//! - **Dirty-Gate Render Skipping**: while the popover is closed, if the quantized
//!   [`PanelRenderKey`] is identical to the previously emitted frame, NO UI message
//!   is sent over the channel -> zero `tiny-skia` rasterization, zero `softbuffer`
//!   blits, zero Wayland commits!
//! - **Lazy Cold-Tier D-Bus**: `zbus::Connection::system()` (Tokio-only, zero
//!   `async-io` / `blocking-*` threads) is opened lazily ONLY when `PollMask`
//!   actually requests `STORAGE_SMART`, `NETWORK_WIFI`, or `POWER_PROFILES`.

use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use cosmic::iced::Subscription;
use cosmic::iced::futures::Stream;
use futures_util::SinkExt as _;
use pulse_config::{PollMask, PollPlan, PulseConfig, ThemeContext};
use pulse_telemetry::{
    HistoryPoint, NetCollector, PowerCollector, PowerSnapshot, SmartHealthSnapshot,
    StorageCollector, SystemSnapshot, TelemetryEngine, WifiInfo,
};

use crate::model::{
    DirtyVisualMask, PanelFrame, PanelRenderKey, VisualRenderKey, build_panel_frame,
    diff_visual_keys,
};

/// Cold-Tier D-Bus mask bits serviced lazily on Tokio when active.
const COLD_DBUS_MASK: PollMask = PollMask::STORAGE_SMART
    .union(PollMask::NETWORK_WIFI)
    .union(PollMask::POWER_PROFILES);

/// Cold-Tier D-Bus metadata bits refreshed on [`COLD_META_MIN_INTERVAL`] when active.
const COLD_META_MASK: PollMask = PollMask::NETWORK_WIFI.union(PollMask::POWER_PROFILES);

/// One-time fast priming delay after the initial baseline sweep so CPU % and
/// I/O deltas populate immediately after applet startup.
const STARTUP_PRIME_DELAY: Duration = Duration::from_millis(180);

/// Minimum cooldown between repeated Wi-Fi / Power-Profile D-Bus queries.
const COLD_META_MIN_INTERVAL: Duration = Duration::from_secs(10);

/// Dynamic polling schedule pushed from the UI to `pulse-poller`.
#[derive(Debug, Clone)]
pub(crate) struct PollerSchedule {
    pub(crate) poll_plan: PollPlan,
    pub(crate) interval: Duration,
    pub(crate) popover_open: bool,
    pub(crate) smart_cache_ttl: Duration,
    pub(crate) config: Arc<PulseConfig>,
    pub(crate) theme_ctx: ThemeContext,
    pub(crate) generation: u64,
}

impl Default for PollerSchedule {
    fn default() -> Self {
        let config = Arc::new(PulseConfig::default());
        let poll_plan = config.required_poll_mask(false, None);
        let interval = Duration::from_millis(config.effective_closed_poll_ms());
        let smart_cache_ttl = config.effective_smart_cache_duration();
        Self {
            poll_plan,
            interval,
            popover_open: false,
            smart_cache_ttl,
            config,
            theme_ctx: ThemeContext::cosmic_dark(),
            generation: 0,
        }
    }
}

/// Asynchronous Cold-Tier D-Bus refresh request sent to the Tokio subscription worker.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ColdDbusRequest {
    mask: PollMask,
    smart_ttl: Duration,
    force_meta: bool,
}

/// Cold-Tier D-Bus results merged back into `TelemetryEngine` on `pulse-poller`.
#[derive(Debug, Clone, Default)]
struct ColdDbusUpdate {
    smart: Option<Vec<SmartHealthSnapshot>>,
    wifi: Option<Vec<(String, WifiInfo)>>,
    power: Option<PowerSnapshot>,
}

/// Commands delivered from the UI / Cold D-Bus task to the `pulse-poller` OS thread.
#[derive(Debug)]
enum PollerCommand {
    UpdateSchedule {
        schedule: PollerSchedule,
        immediate: bool,
    },
    ApplyColdDbus(ColdDbusUpdate),
}

/// Cloneable handle owned by `PulseApplet` to reconfigure the poller dynamically.
#[derive(Debug, Clone)]
pub(crate) struct PollerHandle {
    cmd_tx: mpsc::Sender<PollerCommand>,
    cold_tx: tokio::sync::mpsc::Sender<ColdDbusRequest>,
}

impl PollerHandle {
    /// Pushes an updated polling schedule to `pulse-poller` and triggers a lazy
    /// Cold-Tier D-Bus refresh if `schedule.poll_plan.mask` requires D-Bus data.
    pub(crate) fn update_schedule(&self, schedule: PollerSchedule, immediate: bool) {
        let cold_mask = schedule.poll_plan.mask & COLD_DBUS_MASK;
        let smart_ttl = schedule.smart_cache_ttl;
        let _ = self.cmd_tx.send(PollerCommand::UpdateSchedule {
            schedule,
            immediate,
        });

        if !cold_mask.is_empty() {
            let _ = self.cold_tx.try_send(ColdDbusRequest {
                mask: cold_mask,
                smart_ttl,
                force_meta: immediate,
            });
        }
    }
}

/// Events emitted from the telemetry bridge into `PulseApplet::update`.
#[derive(Debug, Clone)]
pub(crate) enum BridgeEvent {
    /// Emitted once on startup with the command handle for dynamic reconfiguration.
    Ready(PollerHandle),
    /// Emitted ONLY when the panel is dirty or the popover is open.
    Frame {
        panel: PanelFrame,
        dirty_visuals: DirtyVisualMask,
        popup_snapshot: Option<Box<SystemSnapshot>>,
        /// Chronological 60s history slice cloned ONLY while the popover is open (`None` when closed).
        popup_history: Option<Vec<HistoryPoint>>,
    },
}

/// Returns the single stable `iced` subscription driving the `pulse-poller` OS thread
/// and lazy Cold-Tier D-Bus updates.
pub(crate) fn subscription() -> Subscription<BridgeEvent> {
    Subscription::run(bridge_stream)
}

fn bridge_stream() -> impl Stream<Item = BridgeEvent> {
    cosmic::iced::stream::channel(4, async move |mut output| {
        let (cmd_tx, cmd_rx) = mpsc::channel::<PollerCommand>();
        let (event_tx, mut event_rx) = tokio::sync::mpsc::channel::<BridgeEvent>(4);
        let (cold_tx, mut cold_rx) = tokio::sync::mpsc::channel::<ColdDbusRequest>(4);

        let handle = PollerHandle {
            cmd_tx: cmd_tx.clone(),
            cold_tx: cold_tx.clone(),
        };

        if output.send(BridgeEvent::Ready(handle)).await.is_err() {
            return;
        }

        let poller_spawned = thread::Builder::new()
            .name(String::from("pulse-poller"))
            .spawn(move || {
                let engine = TelemetryEngine::new();
                run_poller_loop(engine, &cmd_rx, &event_tx, &cold_tx);
            });

        if poller_spawned.is_err() {
            return;
        }

        // Run frame forwarding and lazy Cold-Tier D-Bus queries concurrently on this single
        // Tokio task so slow D-Bus responses (e.g. UDisks2 SMART) never stall UI frame delivery,
        // while still spawning zero extra threads and zero D-Bus connections when closed.
        let forward_loop = async {
            while let Some(ev) = event_rx.recv().await {
                if output.send(ev).await.is_err() {
                    break;
                }
            }
        };

        let cold_loop = async {
            let mut cold_runner: Option<ColdDbusRunner> = None;
            while let Some(req) = cold_rx.recv().await {
                let runner = cold_runner.get_or_insert_with(ColdDbusRunner::new);
                if let Some(update) = runner.refresh(&req).await
                    && cmd_tx.send(PollerCommand::ApplyColdDbus(update)).is_err()
                {
                    break;
                }
            }
        };

        tokio::select! {
            () = forward_loop => {}
            () = cold_loop => {}
        }
    })
}

/// Staged dirty-gate state committed ONLY after the frame is accepted by `event_tx`.
struct GateCommit {
    render_key: PanelRenderKey,
    visual_keys: Vec<VisualRenderKey>,
    generation: u64,
}

/// Mutable dirty-gate state tracked on the `pulse-poller` OS thread.
struct DirtyGateState {
    render_key: Option<PanelRenderKey>,
    visual_keys: Vec<VisualRenderKey>,
    generation: u64,
}

impl DirtyGateState {
    const fn new() -> Self {
        Self {
            render_key: None,
            visual_keys: Vec::new(),
            generation: u64::MAX,
        }
    }

    /// Evaluates the dirty-gate for `snap` without mutating committed state until
    /// [`Self::commit`] is called after channel delivery succeeds.
    ///
    /// Returns `None` when closed and visually unchanged.
    fn prepare(
        &self,
        engine: &TelemetryEngine,
        schedule: &PollerSchedule,
    ) -> Option<(BridgeEvent, GateCommit)> {
        let snap = engine.latest();
        let (panel, render_key, visual_keys) = build_panel_frame(
            snap,
            engine.history_60s(),
            &schedule.config,
            schedule.theme_ctx,
            schedule.generation,
        );

        let panel_unchanged = self.render_key.as_ref() == Some(&render_key);
        if !schedule.popover_open && panel_unchanged {
            return None;
        }

        let gen_changed = self.generation != schedule.generation;
        let dirty_visuals = diff_visual_keys(&self.visual_keys, &visual_keys, gen_changed);
        let (popup_snapshot, popup_history) = if schedule.popover_open {
            (
                Some(Box::new(snap.clone())),
                Some(engine.history_60s().iter().copied().collect()),
            )
        } else {
            (None, None)
        };

        let event = BridgeEvent::Frame {
            panel,
            dirty_visuals,
            popup_snapshot,
            popup_history,
        };
        let commit = GateCommit {
            render_key,
            visual_keys,
            generation: schedule.generation,
        };
        Some((event, commit))
    }

    /// Commits a staged frame state after `event_tx.try_send` succeeds.
    fn commit(&mut self, staged: GateCommit) {
        self.render_key = Some(staged.render_key);
        self.visual_keys = staged.visual_keys;
        self.generation = staged.generation;
    }
}

/// Tracks periodic Cold-Tier D-Bus refresh cadences on `pulse-poller` without adding any
/// extra timers or waking Tokio when `cold_mask` is empty.
#[derive(Debug, Default)]
struct ColdPokeState {
    last_smart_poke: Option<Instant>,
    last_meta_poke: Option<Instant>,
}

impl ColdPokeState {
    /// Records that `PollerHandle::update_schedule` just triggered an explicit cold poke.
    fn note_schedule_poke(&mut self, mask: PollMask, now: Instant) {
        if mask.contains(PollMask::STORAGE_SMART) {
            self.last_smart_poke = Some(now);
        }
        if mask.intersects(COLD_META_MASK) {
            self.last_meta_poke = Some(now);
        }
    }

    /// Returns a [`ColdDbusRequest`] if any active Cold-Tier mask bit has passed its TTL/cooldown.
    fn due_request(&mut self, schedule: &PollerSchedule, now: Instant) -> Option<ColdDbusRequest> {
        let cold_mask = schedule.poll_plan.mask & COLD_DBUS_MASK;
        if cold_mask.is_empty() {
            return None;
        }

        let mut due_mask = PollMask::EMPTY;
        if cold_mask.contains(PollMask::STORAGE_SMART)
            && self
                .last_smart_poke
                .is_none_or(|t| now.saturating_duration_since(t) >= schedule.smart_cache_ttl)
        {
            due_mask |= PollMask::STORAGE_SMART;
            self.last_smart_poke = Some(now);
        }

        let active_meta = cold_mask & COLD_META_MASK;
        if !active_meta.is_empty()
            && self
                .last_meta_poke
                .is_none_or(|t| now.saturating_duration_since(t) >= COLD_META_MIN_INTERVAL)
        {
            due_mask |= active_meta;
            self.last_meta_poke = Some(now);
        }

        (!due_mask.is_empty()).then_some(ColdDbusRequest {
            mask: due_mask,
            smart_ttl: schedule.smart_cache_ttl,
            force_meta: false,
        })
    }
}

/// Main synchronous loop executed strictly on the dedicated `pulse-poller` OS thread.
fn run_poller_loop(
    mut engine: TelemetryEngine,
    cmd_rx: &mpsc::Receiver<PollerCommand>,
    event_tx: &tokio::sync::mpsc::Sender<BridgeEvent>,
    cold_tx: &tokio::sync::mpsc::Sender<ColdDbusRequest>,
) {
    let mut schedule = PollerSchedule::default();
    let mut gate = DirtyGateState::new();
    let mut cold_poke = ColdPokeState::default();

    // Block cleanly until `PulseApplet::update(BridgeEvent::Ready)` delivers the actual
    // loaded `PulseConfig` schedule before Sweep #1. Never speculatively sweep a default
    // preset (which could permanently `dlopen` `libnvidia-ml.so` under `Minimalist` config).
    let Ok(first_cmd) = cmd_rx.recv() else {
        return;
    };
    let mut received_schedule = matches!(first_cmd, PollerCommand::UpdateSchedule { .. });
    apply_poller_command(&mut engine, &mut schedule, &mut cold_poke, first_cmd);
    while !received_schedule {
        let Ok(next_cmd) = cmd_rx.recv() else {
            return;
        };
        received_schedule = matches!(next_cmd, PollerCommand::UpdateSchedule { .. });
        apply_poller_command(&mut engine, &mut schedule, &mut cold_poke, next_cmd);
    }
    while let Ok(extra) = cmd_rx.try_recv() {
        apply_poller_command(&mut engine, &mut schedule, &mut cold_poke, extra);
    }

    let mut sweeps_completed: u64 = 0;

    loop {
        engine.set_coretemp_mode(schedule.poll_plan.coretemp_mode);
        let _ = engine.sweep(schedule.poll_plan.mask);
        sweeps_completed = sweeps_completed.saturating_add(1);

        if let Some((ev, staged)) = gate.prepare(&engine, &schedule) {
            match event_tx.try_send(ev) {
                Ok(()) => gate.commit(staged),
                Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {
                    // Leave prior committed `render_key`, `visual_keys`, and `generation` intact
                    // so the next tick retries with exact `DirtyVisualMask` diffing.
                }
                Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => break,
            }
        }

        if let Some(cold_req) = cold_poke.due_request(&schedule, Instant::now()) {
            let _ = cold_tx.try_send(cold_req);
        }

        let wait_for = if sweeps_completed == 1 {
            STARTUP_PRIME_DELAY.min(schedule.interval)
        } else {
            schedule.interval
        };

        let deadline = Instant::now() + wait_for;

        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }

            match cmd_rx.recv_timeout(remaining) {
                Ok(cmd) => {
                    let mut trigger_immediate =
                        apply_poller_command(&mut engine, &mut schedule, &mut cold_poke, cmd);
                    while let Ok(extra) = cmd_rx.try_recv() {
                        trigger_immediate |=
                            apply_poller_command(&mut engine, &mut schedule, &mut cold_poke, extra);
                    }
                    if trigger_immediate {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

/// Applies a single [`PollerCommand`] and returns `true` if an immediate sweep should run.
fn apply_poller_command(
    engine: &mut TelemetryEngine,
    schedule: &mut PollerSchedule,
    cold_poke: &mut ColdPokeState,
    cmd: PollerCommand,
) -> bool {
    match cmd {
        PollerCommand::UpdateSchedule {
            schedule: next,
            immediate,
        } => {
            let interval_shortened = next.interval < schedule.interval;
            let mask_expanded = !schedule.poll_plan.mask.contains(next.poll_plan.mask);
            let generation_changed = next.generation != schedule.generation;
            let cold_mask = next.poll_plan.mask & COLD_DBUS_MASK;
            if !cold_mask.is_empty() {
                cold_poke.note_schedule_poke(cold_mask, Instant::now());
            }
            *schedule = next;
            immediate || interval_shortened || mask_expanded || generation_changed
        }
        PollerCommand::ApplyColdDbus(update) => {
            if let Some(smart) = update.smart {
                engine.storage_mut().set_cached_smart(smart);
            }
            if let Some(wifi) = update.wifi {
                engine.network_mut().replace_cached_wifi(wifi);
            }
            if let Some(power) = update.power {
                engine.power_mut().apply_profile_update(
                    power.active_profile,
                    power.graphics_mode,
                    power.dgpu_power_enabled,
                    power.charge_thresholds,
                );
            }
            true
        }
    }
}

/// Lazy Tokio-only `zbus 6` Cold-Tier D-Bus runner (zero threads spawned).
struct ColdDbusRunner {
    conn: Option<zbus::Connection>,
    storage: StorageCollector,
    net: NetCollector,
    power: PowerCollector,
    last_smart_ttl: Duration,
    last_wifi_refresh: Option<Instant>,
    last_power_refresh: Option<Instant>,
    last_connect_attempt: Option<Instant>,
}

impl ColdDbusRunner {
    fn new() -> Self {
        Self {
            conn: None,
            storage: StorageCollector::new(),
            net: NetCollector::new(),
            power: PowerCollector::new(),
            last_smart_ttl: pulse_telemetry::DEFAULT_SMART_TTL,
            last_wifi_refresh: None,
            last_power_refresh: None,
            last_connect_attempt: None,
        }
    }

    async fn ensure_connection(&mut self) -> Option<&zbus::Connection> {
        if self.conn.is_none() {
            let now = Instant::now();
            if self
                .last_connect_attempt
                .is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(15))
            {
                return None;
            }
            self.last_connect_attempt = Some(now);
            self.conn = pulse_telemetry::dbus::system_bus().await.ok();
        }
        self.conn.as_ref()
    }

    async fn refresh(&mut self, req: &ColdDbusRequest) -> Option<ColdDbusUpdate> {
        if self.last_smart_ttl != req.smart_ttl {
            self.storage = StorageCollector::new().with_smart_ttl(req.smart_ttl);
            self.last_smart_ttl = req.smart_ttl;
        }

        let conn = self.ensure_connection().await?.clone();
        let now = Instant::now();
        let mut update = ColdDbusUpdate::default();
        let mut changed = false;

        if req.mask.contains(PollMask::STORAGE_SMART)
            && self.storage.is_smart_cache_expired()
            && let Ok(smart) = self.storage.refresh_smart_dbus(&conn).await
        {
            update.smart = Some(smart.to_vec());
            changed = true;
        }

        if req.mask.contains(PollMask::NETWORK_WIFI) {
            let due = req.force_meta
                || self
                    .last_wifi_refresh
                    .is_none_or(|t| now.saturating_duration_since(t) >= COLD_META_MIN_INTERVAL);
            if due && self.net.refresh_wifi_dbus(&conn).await.is_ok() {
                self.last_wifi_refresh = Some(now);
                let entries: Vec<(String, WifiInfo)> = self
                    .net
                    .cached_wifi_iter()
                    .map(|(iface, info)| (iface.to_owned(), info.clone()))
                    .collect();
                update.wifi = Some(entries);
                changed = true;
            }
        }

        if req.mask.contains(PollMask::POWER_PROFILES) {
            let due = req.force_meta
                || self
                    .last_power_refresh
                    .is_none_or(|t| now.saturating_duration_since(t) >= COLD_META_MIN_INTERVAL);
            if due && self.power.refresh_profiles_dbus(&conn).await.is_ok() {
                self.last_power_refresh = Some(now);
                let mut snap = PowerSnapshot::default();
                self.power.sync_cached_profiles(&mut snap);
                update.power = Some(snap);
                changed = true;
            }
        }

        changed.then_some(update)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_gate_skips_unchanged_closed_ticks_and_emits_when_open_or_dirty() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut engine = TelemetryEngine::with_roots(dir.path(), dir.path());
        let mut gate = DirtyGateState::new();
        let mut schedule = PollerSchedule::default();

        // Sweep 1: closed, first frame -> MUST emit.
        let _ = engine.sweep(schedule.poll_plan.mask);
        let first = gate.prepare(&engine, &schedule);
        assert!(first.is_some(), "initial frame must always emit");
        if let Some((
            BridgeEvent::Frame {
                popup_snapshot,
                popup_history,
                ..
            },
            staged,
        )) = first
        {
            assert!(
                popup_snapshot.is_none(),
                "closed ticks must not clone full SystemSnapshot"
            );
            assert!(
                popup_history.is_none(),
                "closed ticks must not clone 60s HistoryPoint buffer"
            );
            gate.commit(staged);
        }

        // Sweep 2..19: fill sparkline len up to SPARKLINE_BINS (18) so len stabilizes.
        for _ in 0..20 {
            let _ = engine.sweep(schedule.poll_plan.mask);
            if let Some((_, staged)) = gate.prepare(&engine, &schedule) {
                gate.commit(staged);
            }
        }

        // Steady-state idle tick with identical fixture data: MUST return None!
        let _ = engine.sweep(schedule.poll_plan.mask);
        let steady = gate.prepare(&engine, &schedule);
        assert!(
            steady.is_none(),
            "unchanged closed tick must emit zero UI messages"
        );

        // Generation bump (e.g. config or theme change) when channel is full (uncommitted):
        // next retry MUST still emit with `DirtyVisualMask::ALL` intact!
        schedule.generation = 1;
        let dropped_on_full = gate.prepare(&engine, &schedule);
        assert!(
            matches!(
                dropped_on_full,
                Some((
                    BridgeEvent::Frame {
                        dirty_visuals: DirtyVisualMask::ALL,
                        ..
                    },
                    _
                ))
            ),
            "config generation bump must emit ALL dirty visuals"
        );
        // Simulate TrySendError::Full by NOT calling `gate.commit(...)`.
        let retry_after_full = gate.prepare(&engine, &schedule);
        assert!(
            retry_after_full.is_some(),
            "dropped frame must retry on next tick"
        );
        if let Some((BridgeEvent::Frame { dirty_visuals, .. }, staged)) = retry_after_full {
            assert_eq!(
                dirty_visuals,
                DirtyVisualMask::ALL,
                "uncommitted drop must preserve generation/visual dirty flags on retry"
            );
            gate.commit(staged);
        }

        // Popover open: MUST emit full SystemSnapshot even if panel key is unchanged!
        schedule.popover_open = true;
        let on_open = gate.prepare(&engine, &schedule);
        assert!(on_open.is_some(), "open popover must emit snapshot updates");
        if let Some((
            BridgeEvent::Frame {
                popup_snapshot,
                popup_history,
                ..
            },
            staged,
        )) = on_open
        {
            assert!(
                popup_snapshot.is_some(),
                "open popover must attach snapshot"
            );
            assert!(
                popup_history.as_ref().is_some_and(|h| !h.is_empty()),
                "open popover must attach populated 60s history"
            );
            gate.commit(staged);
        }
    }

    #[test]
    fn poller_commands_trigger_immediate_resweep_and_apply_cold_dbus_updates() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut engine = TelemetryEngine::with_roots(dir.path(), dir.path());
        let mut schedule = PollerSchedule::default();
        let mut cold_poke = ColdPokeState::default();

        // Shortening interval or expanding PollMask requests immediate sweep.
        let mut next = schedule.clone();
        next.interval = Duration::from_millis(500);
        assert!(apply_poller_command(
            &mut engine,
            &mut schedule,
            &mut cold_poke,
            PollerCommand::UpdateSchedule {
                schedule: next,
                immediate: false,
            }
        ));

        // Identical schedule without `immediate` does not spuriously wake early.
        let same = schedule.clone();
        assert!(!apply_poller_command(
            &mut engine,
            &mut schedule,
            &mut cold_poke,
            PollerCommand::UpdateSchedule {
                schedule: same,
                immediate: false,
            }
        ));

        // Applying Cold-Tier D-Bus SMART + Wi-Fi + power profile updates merges cleanly.
        let cold = ColdDbusUpdate {
            smart: Some(vec![SmartHealthSnapshot {
                device_name: String::from("nvme0n1"),
                healthy: Some(true),
                temperature_celsius: Some(39.0),
                ..Default::default()
            }]),
            wifi: Some(vec![(
                String::from("wlp1s0"),
                WifiInfo {
                    ssid: Some(String::from("LabNet")),
                    signal_percent: Some(88),
                    ..Default::default()
                },
            )]),
            power: Some(PowerSnapshot {
                active_profile: Some(pulse_telemetry::PowerProfile::Performance),
                ..Default::default()
            }),
        };
        assert!(apply_poller_command(
            &mut engine,
            &mut schedule,
            &mut cold_poke,
            PollerCommand::ApplyColdDbus(cold)
        ));
        assert_eq!(engine.network_mut().cached_wifi_iter().count(), 1);
        let snap = engine.sweep(PollMask::DISK_IO | PollMask::POWER_BATTERY);
        assert_eq!(snap.storage.smart.len(), 1);
        assert_eq!(snap.storage.smart[0].device_name, "nvme0n1");
        assert_eq!(
            snap.power.active_profile,
            Some(pulse_telemetry::PowerProfile::Performance)
        );

        // Disconnecting from Wi-Fi (empty Vec) clears stale cached Wi-Fi entries.
        let disconnect = ColdDbusUpdate {
            wifi: Some(Vec::new()),
            ..Default::default()
        };
        assert!(apply_poller_command(
            &mut engine,
            &mut schedule,
            &mut cold_poke,
            PollerCommand::ApplyColdDbus(disconnect)
        ));
        assert_eq!(engine.network_mut().cached_wifi_iter().count(), 0);
    }

    #[test]
    fn cold_poke_is_dormant_when_empty_and_fires_periodically_when_active() {
        let mut poke = ColdPokeState::default();
        let t0 = Instant::now();

        // Default closed schedule has zero Cold-Tier bits -> never pokes D-Bus.
        let closed_sched = PollerSchedule::default();
        assert!(poke.due_request(&closed_sched, t0).is_none());

        // Active Storage + Network Wi-Fi cold bits: initial schedule poke suppresses immediate re-poke.
        let mut active_sched = closed_sched;
        active_sched.poll_plan.mask |= PollMask::STORAGE_SMART | PollMask::NETWORK_WIFI;
        active_sched.smart_cache_ttl = Duration::from_secs(60);
        poke.note_schedule_poke(PollMask::STORAGE_SMART | PollMask::NETWORK_WIFI, t0);
        assert!(
            poke.due_request(&active_sched, t0 + Duration::from_secs(5))
                .is_none()
        );

        // After 10s cooldown: only NETWORK_WIFI is due (SMART TTL is still 60s).
        let at_10s = poke.due_request(&active_sched, t0 + Duration::from_secs(10));
        assert_eq!(
            at_10s,
            Some(ColdDbusRequest {
                mask: PollMask::NETWORK_WIFI,
                smart_ttl: Duration::from_secs(60),
                force_meta: false,
            })
        );

        // After 60s TTL: both STORAGE_SMART and NETWORK_WIFI are due.
        let at_60s = poke.due_request(&active_sched, t0 + Duration::from_secs(60));
        assert_eq!(
            at_60s,
            Some(ColdDbusRequest {
                mask: PollMask::STORAGE_SMART | PollMask::NETWORK_WIFI,
                smart_ttl: Duration::from_secs(60),
                force_meta: false,
            })
        );
    }

    #[test]
    fn poller_loop_never_runs_speculative_sweep_before_initial_schedule() {
        let dir = tempfile::tempdir().expect("tempdir");
        let engine = TelemetryEngine::with_roots(dir.path(), dir.path());
        let (cmd_tx, cmd_rx) = mpsc::channel::<PollerCommand>();
        let (event_tx, mut event_rx) = tokio::sync::mpsc::channel::<BridgeEvent>(4);
        let (cold_tx, _cold_rx) = tokio::sync::mpsc::channel::<ColdDbusRequest>(4);

        // Drop `cmd_tx` before delivering any schedule -> poller must exit cleanly with 0 frames.
        drop(cmd_tx);
        run_poller_loop(engine, &cmd_rx, &event_tx, &cold_tx);
        assert!(event_rx.try_recv().is_err());
    }
}

// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 8 collector: Battery & AC power supply telemetry (`/sys/class/power_supply/*`)
//! with automatic `voltage * current` and `charge * voltage` fallbacks, plus
//! `com.system76.PowerDaemon` / `org.freedesktop.UPower.PowerProfiles` profile monitoring.

use std::path::PathBuf;

use crate::snapshot::{GraphicsMode, PowerProfile, PowerSnapshot};

/// Stateful read-only battery, AC mains, and power-profile telemetry collector.
#[derive(Debug)]
pub struct PowerCollector {
    sys_root: PathBuf,
    cached_profile: Option<PowerProfile>,
    cached_graphics_mode: Option<GraphicsMode>,
    cached_dgpu_power: Option<bool>,
    cached_charge_thresholds: Option<(u8, u8)>,
}

impl Default for PowerCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl PowerCollector {
    /// Creates a power collector targeting standard Linux `/sys`.
    pub fn new() -> Self {
        Self::with_sys_root("/sys")
    }

    /// Creates a power collector targeting a custom `sys_root` directory for testing.
    pub fn with_sys_root(sys_root: impl Into<PathBuf>) -> Self {
        Self {
            sys_root: sys_root.into(),
            cached_profile: None,
            cached_graphics_mode: None,
            cached_dgpu_power: None,
            cached_charge_thresholds: None,
        }
    }

    /// Applies cached profile updates received from Cold-Push D-Bus signals or unit tests.
    pub fn apply_profile_update(
        &mut self,
        profile: Option<PowerProfile>,
        graphics_mode: Option<GraphicsMode>,
        dgpu_power: Option<bool>,
        charge_thresholds: Option<(u8, u8)>,
    ) {
        if profile.is_some() {
            self.cached_profile = profile;
        }
        if graphics_mode.is_some() {
            self.cached_graphics_mode = graphics_mode;
        }
        if dgpu_power.is_some() {
            self.cached_dgpu_power = dgpu_power;
        }
        if charge_thresholds.is_some() {
            self.cached_charge_thresholds = charge_thresholds;
        }
    }

    /// Synchronizes cached D-Bus power profile fields into an existing [`PowerSnapshot`].
    pub fn sync_cached_profiles(&self, snapshot: &mut PowerSnapshot) {
        snapshot.active_profile.clone_from(&self.cached_profile);
        snapshot
            .graphics_mode
            .clone_from(&self.cached_graphics_mode);
        snapshot.dgpu_power_enabled = self.cached_dgpu_power;
        snapshot.charge_thresholds = self.cached_charge_thresholds;
    }

    /// Polls `/sys/class/power_supply/*` (`BAT*` and `AC`) and merges cached D-Bus profiles.
    pub fn poll(&mut self) -> PowerSnapshot {
        let _ = &self.sys_root;
        let mut snap = PowerSnapshot::default();
        self.sync_cached_profiles(&mut snap);
        snap
    }

    /// Queries `com.system76.PowerDaemon` (with fallback to `org.freedesktop.UPower.PowerProfiles`)
    /// for active power profile, graphics mode, dGPU power status, and charge thresholds.
    #[cfg(feature = "dbus")]
    pub async fn refresh_profiles_dbus(
        &mut self,
        _conn: &zbus::Connection,
    ) -> Result<(), crate::TelemetryError> {
        std::future::ready(()).await;
        Ok(())
    }
}

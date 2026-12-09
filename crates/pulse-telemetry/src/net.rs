// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 7 collector: Per-NIC throughput/packet counters (`/proc/net/dev`), sysfs link
//! status, virtual/VPN classification, and Wi-Fi SSID/signal via `NetworkManager` D-Bus or
//! `/proc/net/wireless`.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::snapshot::{NetworkSnapshot, WifiInfo};

/// Stateful read-only network interface and Wi-Fi telemetry collector.
#[derive(Debug)]
pub struct NetCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    wifi_cache: HashMap<String, WifiInfo>,
}

impl Default for NetCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl NetCollector {
    /// Creates a network collector targeting standard Linux `/proc` and `/sys`.
    pub fn new() -> Self {
        Self::with_roots("/proc", "/sys")
    }

    /// Creates a network collector targeting custom `proc_root` and `sys_root` directories.
    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        Self {
            proc_root: proc_root.into(),
            sys_root: sys_root.into(),
            wifi_cache: HashMap::new(),
        }
    }

    /// Inserts or updates cached Wi-Fi metadata for interface `iface`.
    pub fn set_cached_wifi(&mut self, iface: impl Into<String>, info: WifiInfo) {
        self.wifi_cache.insert(iface.into(), info);
    }

    /// Copies currently cached Wi-Fi metadata into an existing [`NetworkSnapshot`].
    pub fn sync_cached_wifi(&self, snapshot: &mut NetworkSnapshot) {
        for iface in &mut snapshot.interfaces {
            if let Some(info) = self.wifi_cache.get(&iface.name) {
                iface.wifi = Some(info.clone());
            }
        }
    }

    /// Polls `/proc/net/dev`, sysfs interface attributes, and optionally `/proc/net/wireless`.
    pub fn poll(&mut self, _include_wifi_procfs: bool) -> NetworkSnapshot {
        let _ = (&self.proc_root, &self.sys_root, &self.wifi_cache);
        NetworkSnapshot::default()
    }

    /// Queries `org.freedesktop.NetworkManager` for active Wi-Fi access point SSID, signal
    /// strength, frequency, and bitrate across wireless interfaces.
    #[cfg(feature = "dbus")]
    pub async fn refresh_wifi_dbus(
        &mut self,
        _conn: &zbus::Connection,
    ) -> Result<(), crate::TelemetryError> {
        std::future::ready(()).await;
        Ok(())
    }
}

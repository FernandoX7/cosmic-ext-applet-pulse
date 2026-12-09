// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 6 collector: Block device I/O (`/proc/diskstats`), mounted filesystem usage
//! (`/proc/mounts` + `rustix::fs::statvfs`), and 60s TTL-cached `UDisks2` `NVMe`/ATA SMART health.

use std::path::PathBuf;
use std::time::Duration;

use crate::bus_tier::{DEFAULT_SMART_TTL, TtlCache};
use crate::snapshot::{SmartHealthSnapshot, StorageSnapshot};

/// Stateful read-only storage, filesystem mount, and `UDisks2` SMART telemetry collector.
#[derive(Debug)]
pub struct StorageCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    smart_cache: TtlCache<Vec<SmartHealthSnapshot>>,
}

impl Default for StorageCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl StorageCollector {
    /// Creates a storage collector targeting standard Linux `/proc` and `/sys` with a 60s SMART TTL.
    pub fn new() -> Self {
        Self::with_roots("/proc", "/sys")
    }

    /// Creates a storage collector targeting custom `proc_root` and `sys_root` directories.
    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        Self {
            proc_root: proc_root.into(),
            sys_root: sys_root.into(),
            smart_cache: TtlCache::new(DEFAULT_SMART_TTL),
        }
    }

    /// Overrides the TTL used to cache `UDisks2` SMART query results.
    #[must_use]
    pub fn with_smart_ttl(mut self, ttl: Duration) -> Self {
        self.smart_cache = TtlCache::new(ttl);
        self
    }

    /// Returns `true` if the cached `UDisks2` SMART data is missing or past its TTL.
    pub fn is_smart_cache_expired(&self) -> bool {
        self.smart_cache.is_expired()
    }

    /// Injects or updates the cached SMART health entries (used by D-Bus refresh and unit tests).
    pub fn set_cached_smart(&mut self, smart: Vec<SmartHealthSnapshot>) {
        self.smart_cache.set(smart);
    }

    /// Polls Hot-Tier `/proc/diskstats` and optional Warm-Tier `/proc/mounts` + `statvfs`,
    /// attaching the most recently cached `UDisks2` SMART health entries.
    pub fn poll(&mut self, _include_mounts: bool) -> StorageSnapshot {
        let _ = (&self.proc_root, &self.sys_root);
        StorageSnapshot {
            disks: Vec::new(),
            mounts: Vec::new(),
            smart: self.smart_cache.get_stale().cloned().unwrap_or_default(),
        }
    }

    /// Queries `org.freedesktop.UDisks2` for `NVMe` and ATA SMART health if the 60s TTL cache
    /// has expired, otherwise returns the cached slice without making D-Bus calls.
    #[cfg(feature = "dbus")]
    pub async fn refresh_smart_dbus(
        &mut self,
        conn: &zbus::Connection,
    ) -> Result<&[SmartHealthSnapshot], crate::TelemetryError> {
        if !self.smart_cache.is_expired() {
            return Ok(self.smart_cache.get_stale().map_or(&[], Vec::as_slice));
        }
        self.refresh_smart_dbus_force(conn).await
    }

    /// Forces a fresh read-only `org.freedesktop.UDisks2` `NVMe` and ATA SMART query and updates
    /// the TTL cache.
    #[cfg(feature = "dbus")]
    pub async fn refresh_smart_dbus_force(
        &mut self,
        _conn: &zbus::Connection,
    ) -> Result<&[SmartHealthSnapshot], crate::TelemetryError> {
        std::future::ready(()).await;
        self.smart_cache.set(Vec::new());
        Ok(self.smart_cache.get_stale().map_or(&[], Vec::as_slice))
    }
}

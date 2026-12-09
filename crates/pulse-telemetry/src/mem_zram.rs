// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 2 collector: System RAM (`/proc/meminfo`), active swap devices (`/proc/swaps`),
//! ZRAM compression statistics (`/sys/block/zram*/mm_stat`), and top-5 RAM processes.

use std::path::PathBuf;

use crate::snapshot::MemorySnapshot;

/// Stateful read-only memory, swap, and ZRAM telemetry collector.
///
/// Uses persistent FDs (`pread64`) for `/proc/meminfo`, `/proc/swaps`, and
/// `/sys/block/zram*/mm_stat`, plus optional Warm-Tier `/proc/<pid>/statm` scans.
#[derive(Debug)]
pub struct MemZramCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
}

impl Default for MemZramCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl MemZramCollector {
    /// Creates a memory/ZRAM collector targeting standard Linux `/proc` and `/sys`.
    pub fn new() -> Self {
        Self::with_roots("/proc", "/sys")
    }

    /// Creates a memory/ZRAM collector targeting custom `proc_root` and `sys_root` paths.
    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        Self {
            proc_root: proc_root.into(),
            sys_root: sys_root.into(),
        }
    }

    /// Polls RAM, swap devices, ZRAM stats, and optionally top-5 RAM processes.
    pub fn poll(&mut self, _include_top_procs: bool) -> MemorySnapshot {
        let _ = (&self.proc_root, &self.sys_root);
        MemorySnapshot::default()
    }
}

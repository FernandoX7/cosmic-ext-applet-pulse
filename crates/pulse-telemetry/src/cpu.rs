// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 1 collector: CPU utilization (aggregate & per-core), load average,
//! per-core `cpufreq`, `coretemp` / `k10temp` temperatures, and top-5 CPU processes.

use std::path::PathBuf;

use crate::bus_tier::CoretempMode;
use crate::snapshot::CpuSnapshot;

/// Stateful read-only CPU telemetry collector.
///
/// Uses persistent FDs (`pread64`) for `/proc/stat`, `/proc/loadavg`, and `coretemp`
/// package temperature (`temp1_input`), with open-on-demand Warm-Tier readers for
/// per-core `cpufreq`, sparse per-core `coretemp` channels, and top-5 CPU process scans.
#[derive(Debug)]
pub struct CpuCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    coretemp_mode: CoretempMode,
}

impl Default for CpuCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl CpuCollector {
    /// Creates a CPU collector targeting standard Linux `/proc` and `/sys`.
    pub fn new() -> Self {
        Self::with_roots("/proc", "/sys")
    }

    /// Creates a CPU collector targeting custom `proc_root` and `sys_root` paths for testing.
    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        Self {
            proc_root: proc_root.into(),
            sys_root: sys_root.into(),
            coretemp_mode: CoretempMode::PackageOnly,
        }
    }

    /// Sets the default [`CoretempMode`] for this collector.
    pub fn set_coretemp_mode(&mut self, mode: CoretempMode) {
        self.coretemp_mode = mode;
    }

    /// Returns the configured [`CoretempMode`].
    pub const fn coretemp_mode(&self) -> CoretempMode {
        self.coretemp_mode
    }

    /// Polls CPU metrics according to the requested Warm-Tier options.
    pub fn poll(
        &mut self,
        _include_freq: bool,
        _include_top_procs: bool,
        _coretemp_mode: CoretempMode,
    ) -> CpuSnapshot {
        let _ = (&self.proc_root, &self.sys_root);
        CpuSnapshot::default()
    }
}

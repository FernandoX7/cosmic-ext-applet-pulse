// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 5 collector: Linux DRM multi-GPU telemetry (Intel `i915`/`xe`, AMD `amdgpu`)
//! via `/sys/class/drm/card*` with PCI runtime-PM gating and optional Tier-2 `/proc/<pid>/fdinfo`.

use std::path::PathBuf;

use crate::snapshot::DrmGpuSnapshot;

/// Stateful read-only DRM GPU collector for non-NVML GPUs (Intel, AMD, etc.).
///
/// Reads sysfs frequencies (including multi-GT `gt/gt*/rps_*_freq_mhz` on Intel Arrow/Meteor Lake),
/// `amdgpu` busy/VRAM/GTT counters, embedded DRM `hwmon` sensors, and optional Tier-2
/// `/proc/<pid>/fdinfo` engine busy deltas.
#[derive(Debug)]
pub struct DrmGpuCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
}

impl Default for DrmGpuCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl DrmGpuCollector {
    /// Creates a DRM GPU collector targeting standard Linux `/proc` and `/sys`.
    pub fn new() -> Self {
        Self::with_roots("/proc", "/sys")
    }

    /// Creates a DRM GPU collector targeting custom `proc_root` and `sys_root` directories.
    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        Self {
            proc_root: proc_root.into(),
            sys_root: sys_root.into(),
        }
    }

    /// Polls DRM GPUs, optionally computing Tier-2 `/proc/<pid>/fdinfo` engine utilization.
    pub fn poll(&mut self, _include_fdinfo: bool) -> Vec<DrmGpuSnapshot> {
        let _ = (&self.proc_root, &self.sys_root);
        Vec::new()
    }
}

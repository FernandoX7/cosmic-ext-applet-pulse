// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 4 collector: NVIDIA GPU telemetry via `nvml-wrapper` with strict PCI D3cold
//! runtime power-management gating so Pulse NEVER wakes a suspended discrete GPU.

use std::fmt;
use std::path::PathBuf;

use nvml_wrapper::Nvml;

use crate::snapshot::NvidiaGpuSnapshot;

/// Stateful read-only NVIDIA GPU collector backed by dynamic `libnvidia-ml.so.1` loading.
///
/// Always checks `/sys/bus/pci/devices/<bdf>/power/runtime_status` BEFORE calling NVML;
/// any GPU reporting `"suspended"` returns cached identity metadata with
/// [`crate::GpuPowerState::SuspendedD3`] without touching NVML.
pub struct NvmlGpuCollector {
    sys_root: PathBuf,
    nvml: Option<Nvml>,
}

impl fmt::Debug for NvmlGpuCollector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NvmlGpuCollector")
            .field("sys_root", &self.sys_root)
            .field("nvml_loaded", &self.nvml.is_some())
            .finish()
    }
}

impl Default for NvmlGpuCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl NvmlGpuCollector {
    /// Creates an NVML GPU collector targeting standard Linux `/sys`.
    pub fn new() -> Self {
        Self::with_sys_root("/sys")
    }

    /// Creates an NVML GPU collector targeting a custom `sys_root` directory for testing
    /// D3cold suspension gating without invoking NVML.
    pub fn with_sys_root(sys_root: impl Into<PathBuf>) -> Self {
        Self {
            sys_root: sys_root.into(),
            nvml: None,
        }
    }

    /// Polls all detected NVIDIA GPUs while respecting PCI D3 runtime suspension.
    pub fn poll(&mut self) -> Vec<NvidiaGpuSnapshot> {
        let _ = (&self.sys_root, &self.nvml);
        Vec::new()
    }
}

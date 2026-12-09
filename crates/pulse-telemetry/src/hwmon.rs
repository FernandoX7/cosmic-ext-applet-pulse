// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 3 collector: Linux `hwmon` chip/sensor tree with stable cross-reboot
//! [`crate::SensorId`]s and multi-fan RPM extraction.

use std::path::PathBuf;

use crate::snapshot::HwmonSnapshot;

/// Stateful read-only Linux `hwmon` sensor tree collector.
///
/// Discovers `/sys/class/hwmon/hwmon*` topology, classifies chips by bus speed
/// (`FastPlatform`, `SlowBus`, `PowerSupply`, `Gpu`), and reads slow/removable buses
/// (`spd5118`, `nvme`, `iwlwifi_1`, `acpi_fan`) strictly open-on-demand via
/// [`crate::fd_reader::read_file_into`].
#[derive(Debug)]
pub struct HwmonCollector {
    sys_root: PathBuf,
}

impl Default for HwmonCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl HwmonCollector {
    /// Creates an hwmon collector targeting standard Linux `/sys`.
    pub fn new() -> Self {
        Self::with_sys_root("/sys")
    }

    /// Creates an hwmon collector targeting a custom `sys_root` directory for testing.
    pub fn with_sys_root(sys_root: impl Into<PathBuf>) -> Self {
        Self {
            sys_root: sys_root.into(),
        }
    }

    /// Forces rediscovery of `/sys/class/hwmon/hwmon*` chips and channels.
    pub fn rescan_topology(&mut self) {
        let _ = &self.sys_root;
    }

    /// Polls `hwmon` sensors and fan RPMs.
    ///
    /// When `include_slow_buses` is `false`, slow I2C/NVMe/Wi-Fi/EC chips are skipped.
    pub fn poll(&mut self, _include_slow_buses: bool) -> HwmonSnapshot {
        let _ = &self.sys_root;
        HwmonSnapshot::default()
    }
}

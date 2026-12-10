// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Derived hardware capability model for adaptive cross-device UX.
//!
//! [`DeviceCapabilities`] summarizes which telemetry capabilities are actually exposed by the
//! current Linux host using ONLY the existing [`SystemSnapshot`] (zero extra syscalls, zero
//! GUI dependencies). Top-bar budgeting, Overview Bento cards, detail tabs, and Settings panes
//! consult this struct so non-System76 desktops, Intel iGPU-only laptops, AMD APUs, ARM64
//! workstations, VMs, and Flatpak sandboxes always look intentional and never show broken walls
//! of `--` or `Unavailable`.

use pulse_telemetry::{DiskKind, GpuPowerState, InterfaceKind, SystemSnapshot};

use crate::top_bar::{FanSensorTarget, GpuSelector, TopBarItem};

/// Hardware capabilities detected from the latest [`SystemSnapshot`].
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceCapabilities {
    /// Host exposes a CPU package or per-core thermal sensor.
    pub has_cpu_temp: bool,
    /// Host exposes per-core/CCD CPU thermal sensors.
    pub has_per_core_temps: bool,
    /// Host exposes `cpufreq` frequencies or scaling metadata (`governor`/`scaling_driver`).
    pub has_cpufreq: bool,
    /// Total logical CPU threads reported.
    pub core_count: usize,
    /// Host has at least one NVIDIA GPU queried via NVML.
    pub has_nvidia_gpu: bool,
    /// Host has an NVIDIA GPU with active PCI runtime PM (`power/runtime_status != "unsupported"`).
    pub has_rtd3_nvidia_gpu: bool,
    /// Host has at least one hardware DRM GPU (excluding `simpledrm`, `virtio_gpu`, `vmwgfx`, etc.).
    pub has_hardware_drm_gpu: bool,
    /// Host has at least one integrated DRM GPU/APU.
    pub has_integrated_drm_gpu: bool,
    /// Host has at least one discrete GPU (NVIDIA or discrete AMD/Intel/Nouveau DRM).
    pub has_discrete_gpu: bool,
    /// Host exposes at least one live GPU metric (NVIDIA GPU or hardware DRM GPU with
    /// busy %, temperature, clock, VRAM/GTT, or power).
    pub has_any_gpu_metrics: bool,
    /// Host exposes GPU utilization % or GPU temperature on at least one GPU.
    pub has_gpu_util_or_temp: bool,
    /// Host exposes at least one `hwmon` fan tachometer sensor.
    pub has_fans: bool,
    /// Host exposes at least one `hwmon` temperature sensor.
    pub has_thermals: bool,
    /// Host exposes any `hwmon` sensor channel.
    pub has_hwmon_sensors: bool,
    /// Host has at least one physically present system battery (`BAT*` with `present == true`).
    pub has_battery: bool,
    /// Count of physically present system batteries.
    pub battery_count: usize,
    /// Host exposes a power profile daemon (`system76-power` or `UPower.PowerProfiles`).
    pub has_power_profile: bool,
    /// Host exposes switchable graphics mode (`com.system76.PowerDaemon.GetGraphics`).
    pub has_graphics_mode: bool,
    /// Host has swap configured (`SwapTotal > 0`).
    pub has_swap: bool,
    /// Host has active ZRAM devices.
    pub has_zram: bool,
    /// Host has active Linux `zswap` usage.
    pub has_zswap: bool,
    /// Host has at least one non-virtual block storage device.
    pub has_physical_storage: bool,
    /// Host has at least one `UDisks2` SMART entry.
    pub has_smart: bool,
    /// Host has at least one active physical network link.
    pub has_active_network: bool,
    /// Host has at least one physical Wi-Fi interface.
    pub has_wifi: bool,
}

impl DeviceCapabilities {
    /// Derives host capabilities from a [`SystemSnapshot`] with zero heap allocations or I/O.
    pub fn from_snapshot(snap: &SystemSnapshot) -> Self {
        let has_cpu_temp =
            snap.cpu.coretemp.package_celsius.is_some() || !snap.cpu.coretemp.core_temps.is_empty();
        let has_per_core_temps = !snap.cpu.coretemp.core_temps.is_empty();
        let has_cpufreq = snap.cpu.avg_freq_mhz.is_some()
            || snap.cpu.max_freq_mhz.is_some()
            || snap.cpu.governor.is_some()
            || snap.cpu.scaling_driver.is_some();
        let core_count = snap.cpu.cores.len();

        let has_nvidia_gpu = !snap.nvidia_gpus.is_empty();
        let has_rtd3_nvidia_gpu = snap
            .nvidia_gpus
            .iter()
            .any(|g| g.power_state != GpuPowerState::Unknown);
        let has_hardware_drm_gpu = snap.drm_gpus.iter().any(|g| !g.is_virtual_display());
        let has_integrated_drm_gpu = snap
            .drm_gpus
            .iter()
            .any(|g| !g.is_virtual_display() && g.is_integrated_gpu());
        let has_discrete_gpu = has_nvidia_gpu
            || snap
                .drm_gpus
                .iter()
                .any(|g| !g.is_virtual_display() && !g.is_integrated_gpu());

        let has_drm_metrics = snap.drm_gpus.iter().any(|g| {
            !g.is_virtual_display()
                && (g.gpu_busy_percent.is_some()
                    || g.temperature_celsius.is_some()
                    || g.act_freq_mhz.is_some()
                    || g.cur_freq_mhz.is_some()
                    || g.gt_freqs
                        .iter()
                        .any(|gt| gt.act_freq_mhz.is_some() || gt.cur_freq_mhz.is_some())
                    || g.vram_total_bytes.is_some()
                    || g.gtt_total_bytes.is_some()
                    || g.power_watts.is_some()
                    || matches!(
                        g.power_state,
                        GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning
                    ))
        });
        let has_any_gpu_metrics = has_nvidia_gpu || has_drm_metrics;
        let has_gpu_util_or_temp = has_nvidia_gpu
            || snap.drm_gpus.iter().any(|g| {
                !g.is_virtual_display()
                    && (g.gpu_busy_percent.is_some() || g.temperature_celsius.is_some())
            });

        let has_fans = !snap.hwmon.fans.is_empty();
        let has_thermals = snap.hwmon.all_temperatures().next().is_some();
        let has_hwmon_sensors = snap.hwmon.chips.iter().any(|c| !c.sensors.is_empty());

        let battery_count = snap.power.batteries.iter().filter(|b| b.present).count();
        let has_battery = battery_count > 0;
        let has_power_profile = snap.power.active_profile.is_some();
        let has_graphics_mode = snap.power.graphics_mode.is_some();

        let has_swap = snap.memory.swap_total_kib > 0;
        let has_zram = !snap.memory.zram_devices.is_empty();
        let has_kernel_zswap = snap.memory.zswap_kib > 0 || snap.memory.zswapped_kib > 0;

        let has_physical_storage = snap
            .storage
            .disks
            .iter()
            .any(|d| d.kind != DiskKind::Virtual);
        let has_smart = !snap.storage.smart.is_empty();

        let has_active_network = snap.network.primary_interface.is_some();
        let has_wifi = snap
            .network
            .interfaces
            .iter()
            .any(|i| i.kind == InterfaceKind::Wifi);

        Self {
            has_cpu_temp,
            has_per_core_temps,
            has_cpufreq,
            core_count,
            has_nvidia_gpu,
            has_rtd3_nvidia_gpu,
            has_hardware_drm_gpu,
            has_integrated_drm_gpu,
            has_discrete_gpu,
            has_any_gpu_metrics,
            has_gpu_util_or_temp,
            has_fans,
            has_thermals,
            has_hwmon_sensors,
            has_battery,
            battery_count,
            has_power_profile,
            has_graphics_mode,
            has_swap,
            has_zram,
            has_zswap: has_kernel_zswap,
            has_physical_storage,
            has_smart,
            has_active_network,
            has_wifi,
        }
    }

    /// Returns `true` when `item` depends on a hardware subsystem that is not present on this host
    /// (used for contextual badges in Settings -> Top Bar).
    pub fn is_top_bar_item_unsupported(&self, item: &TopBarItem) -> bool {
        match item {
            TopBarItem::Battery(_) => !self.has_battery,
            TopBarItem::Gpu(cfg) => match cfg.selector {
                GpuSelector::Dgpu => !self.has_discrete_gpu,
                GpuSelector::Igpu => !self.has_integrated_drm_gpu && !self.has_hardware_drm_gpu,
                GpuSelector::Auto | GpuSelector::Both => !self.has_any_gpu_metrics,
            },
            TopBarItem::FanSensor(cfg) => match &cfg.target {
                FanSensorTarget::MaxFan | FanSensorTarget::AllFans => {
                    self.has_hwmon_sensors && !self.has_fans
                }
                FanSensorTarget::SpecificSensor(_) => false,
            },
            TopBarItem::Cpu(_)
            | TopBarItem::Memory(_)
            | TopBarItem::Storage(_)
            | TopBarItem::Network(_)
            | TopBarItem::Separator(_) => false,
        }
    }
}

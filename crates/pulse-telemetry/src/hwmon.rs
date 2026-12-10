// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 3 collector: Linux `hwmon` chip/sensor tree with stable cross-reboot
//! [`crate::SensorId`]s and multi-fan RPM extraction.
//!
//! # Bus-Tier Safety
//! - Single-pass `/sys/class/hwmon/hwmon*` topology discovery caches chip metadata and
//!   channel paths without opening or reading any sensor value files during discovery.
//! - Chips are classified into [`HwmonBusClass`] (`FastPlatform`, `SlowBus`, `PowerSupply`,
//!   `Gpu`, `Other`). When [`HwmonCollector::poll`] is invoked with `include_slow_buses = false`,
//!   slow/removable Warm-Tier chips (`spd5118`, `nvme`, `iwlwifi*`, `acpi_fan`, `jc42`, `lm75`,
//!   etc.) are completely skipped with zero sysfs I/O.
//! - Every sensor read uses open-on-demand stack-buffered `pread64` helpers from
//!   [`crate::fd_reader`] — persistent file descriptors are NEVER held on slow or removable
//!   hwmon nodes, eliminating stale-FD errors across suspend/resume and hotplug events.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::fd_reader;
use crate::snapshot::{
    FanReading, HwmonBusClass, HwmonChip, HwmonSensor, HwmonSnapshot, SensorId, SensorKind,
};

/// Minimum plausible temperature threshold in millidegrees Celsius (`-50.0 °C`).
pub const TEMP_BOUND_MIN_MILLIDEGREES: i64 = -50_000;

/// Maximum plausible temperature threshold in millidegrees Celsius (`200.0 °C`).
pub const TEMP_BOUND_MAX_MILLIDEGREES: i64 = 200_000;

/// Stateful read-only Linux `hwmon` sensor tree collector.
///
/// Discovers `/sys/class/hwmon/hwmon*` topology, classifies chips by bus speed
/// (`FastPlatform`, `SlowBus`, `PowerSupply`, `Gpu`), and reads slow/removable buses
/// (`spd5118`, `nvme`, `iwlwifi_1`, `acpi_fan`) strictly open-on-demand via
/// [`crate::fd_reader::read_file_into`].
#[derive(Debug)]
pub struct HwmonCollector {
    sys_root: PathBuf,
    topology_scanned: bool,
    chips: Vec<CachedChip>,
}

#[derive(Debug, Clone)]
struct CachedChip {
    hwmon_dir: String,
    chip_name: String,
    device_id: String,
    device_path: Option<String>,
    bus_class: HwmonBusClass,
    channels: Vec<ChannelPaths>,
}

#[derive(Debug, Clone)]
struct ChannelPaths {
    kind: SensorKind,
    channel: u32,
    input: Option<PathBuf>,
    average: Option<PathBuf>,
    pwm: Option<PathBuf>,
    label: Option<PathBuf>,
    min: Option<PathBuf>,
    max: Option<PathBuf>,
    cap: Option<PathBuf>,
    crit: Option<PathBuf>,
    emergency: Option<PathBuf>,
    target: Option<PathBuf>,
    fault: Option<PathBuf>,
}

impl ChannelPaths {
    const fn new(kind: SensorKind, channel: u32) -> Self {
        Self {
            kind,
            channel,
            input: None,
            average: None,
            pwm: None,
            label: None,
            min: None,
            max: None,
            cap: None,
            crit: None,
            emergency: None,
            target: None,
            fault: None,
        }
    }

    const fn has_primary_source(&self) -> bool {
        match self.kind {
            SensorKind::Power => self.input.is_some() || self.average.is_some(),
            SensorKind::Pwm => self.pwm.is_some(),
            SensorKind::Temperature
            | SensorKind::Fan
            | SensorKind::Voltage
            | SensorKind::Current => self.input.is_some(),
        }
    }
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
            topology_scanned: false,
            chips: Vec::new(),
        }
    }

    /// Forces rediscovery of `/sys/class/hwmon/hwmon*` chips and channels.
    ///
    /// Performs a single-pass directory scan and resolves stable `device_id`s from
    /// `hwmon*/device` symlinks without opening or reading any sensor value attributes.
    pub fn rescan_topology(&mut self) {
        self.topology_scanned = true;
        let mut chips = discover_topology(&self.sys_root.join("class/hwmon"));
        append_missing_thermal_zones(&self.sys_root.join("class/thermal"), &mut chips);
        self.chips = chips;
    }

    /// Polls `hwmon` sensors and fan RPMs.
    ///
    /// When `include_slow_buses` is `false`, slow I2C/NVMe/Wi-Fi/EC chips
    /// ([`HwmonBusClass::SlowBus`]) are skipped with zero sysfs I/O.
    pub fn poll(&mut self, include_slow_buses: bool) -> HwmonSnapshot {
        if !self.topology_scanned {
            self.rescan_topology();
        }

        let mut chips_out = Vec::with_capacity(self.chips.len());
        let mut fans_out = Vec::new();

        for cached in &self.chips {
            if !include_slow_buses && cached.bus_class == HwmonBusClass::SlowBus {
                continue;
            }
            if cached.bus_class == HwmonBusClass::Gpu
                && is_pci_device_suspended(cached.device_path.as_deref())
            {
                continue;
            }

            let (sensors, mut chip_fans) = poll_chip_channels(cached);
            if sensors.is_empty() {
                continue;
            }

            fans_out.append(&mut chip_fans);
            chips_out.push(HwmonChip {
                hwmon_dir: cached.hwmon_dir.clone(),
                chip_name: cached.chip_name.clone(),
                device_id: cached.device_id.clone(),
                device_path: cached.device_path.clone(),
                bus_class: cached.bus_class,
                sensors,
            });
        }

        HwmonSnapshot {
            chips: chips_out,
            fans: fans_out,
        }
    }
}

/// Converts a sysfs temperature threshold in millidegrees Celsius to degrees Celsius,
/// returning `None` for bogus or unconfigured sentinel values outside
/// `[-50_000, 200_000]` m°C (such as `NVMe` `65261850` or `-273150`).
pub fn filter_temp_bound_millidegrees(millidegrees: i64) -> Option<f32> {
    if !(TEMP_BOUND_MIN_MILLIDEGREES..=TEMP_BOUND_MAX_MILLIDEGREES).contains(&millidegrees) {
        return None;
    }
    Some(milli_to_unit(millidegrees))
}

/// Classifies an `hwmon` chip into a [`HwmonBusClass`] based on its driver `name`
/// and optional canonical backing sysfs device path.
pub fn classify_bus_class(chip_name: &str, device_path: Option<&str>) -> HwmonBusClass {
    if matches!(
        chip_name,
        "coretemp"
            | "k10temp"
            | "k8temp"
            | "zenpower"
            | "zenpower3"
            | "zenpower5"
            | "fam15h_power"
            | "amd_energy"
            | "acpitz"
            | "x86_pkg_temp"
            | "cpu_thermal"
            | "soc_thermal"
            | "ampere_smpro"
            | "smpro_hwmon"
            | "scmi_sensors"
            | "scpi_sensors"
            | "brcm_avs_thermal"
            | "raspberrypi_hwmon"
            | "macsmc_hwmon"
    ) || chip_name.starts_with("pch_")
        || chip_name.starts_with("int340")
    {
        return HwmonBusClass::FastPlatform;
    }

    if matches!(
        chip_name,
        "amdgpu" | "radeon" | "nouveau" | "i915" | "xe" | "nvidia" | "panfrost" | "v3d" | "vc4"
    ) {
        return HwmonBusClass::Gpu;
    }

    if matches!(chip_name, "AC" | "AC0" | "ACAD" | "ADP0" | "ADP1")
        || chip_name.starts_with("BAT")
        || chip_name.starts_with("ucsi_")
        || chip_name.starts_with("ucsi-")
        || chip_name.starts_with("hidpp_battery")
        || chip_name.starts_with("sbs-")
        || device_path.is_some_and(|p| p.contains("/power_supply/"))
    {
        return HwmonBusClass::PowerSupply;
    }

    if is_known_slow_bus_driver(chip_name)
        || device_path
            .is_some_and(|p| p.contains("/i2c-") || p.contains("/nvme/") || p.contains("/usb"))
    {
        return HwmonBusClass::SlowBus;
    }

    if device_path.is_some_and(|p| p.contains("/drm/")) {
        return HwmonBusClass::Gpu;
    }

    HwmonBusClass::Other
}

fn is_known_slow_bus_driver(chip_name: &str) -> bool {
    matches!(
        chip_name,
        "spd5118"
            | "jc42"
            | "ee1004"
            | "lm75"
            | "lm75a"
            | "lm77"
            | "lm78"
            | "lm80"
            | "lm83"
            | "lm85"
            | "lm87"
            | "lm90"
            | "lm92"
            | "lm93"
            | "lm95241"
            | "lm95245"
            | "tmp102"
            | "tmp103"
            | "tmp108"
            | "tmp401"
            | "tmp421"
            | "tmp464"
            | "adt7470"
            | "adt7475"
            | "emc1403"
            | "emc2103"
            | "emc2305"
            | "ina209"
            | "ina219"
            | "ina226"
            | "ina238"
            | "ina3221"
            | "max6650"
            | "max6697"
            | "pct2075"
            | "sht3x"
            | "sht4x"
            | "w83781d"
            | "w83795"
            | "nvme"
            | "drivetemp"
            | "acpi_fan"
            | "thinkpad"
            | "dell_smm"
            | "dell_ddv"
            | "hp"
            | "hp_wmi"
            | "asus"
            | "asus_ec_sensors"
            | "asus-ec-sensors"
            | "asus_wmi_sensors"
            | "asus-wmi-sensors"
            | "asusec"
            | "gigabyte_wmi"
            | "msi_ec"
            | "system76"
            | "system76_acpi"
            | "cros_ec"
            | "applesmc"
            | "acer_wmi"
            | "uniwill"
            | "lenovo_ec"
            | "legion_hwmon"
            | "ideapad"
            | "samsung"
            | "lg_laptop"
            | "clevo"
            | "corsaircpro"
            | "corsair-cpro"
            | "corsairpsu"
            | "kraken2"
            | "nzxt_kraken2"
            | "nzxt_kraken3"
            | "nzxtkraken3"
            | "nzxt_smart2"
            | "aquacomputer_d5next"
            | "steamdeck_hwmon"
            | "oxp_sensors"
            | "gpd_fan"
            | "ath10k_hwmon"
            | "ath11k_hwmon"
            | "ath12k_hwmon"
    ) || chip_name.starts_with("iwlwifi")
        || chip_name.starts_with("mt79")
        || chip_name.starts_with("rtw88")
        || chip_name.starts_with("rtw89")
        || chip_name.starts_with("nct6")
        || chip_name.starts_with("nct7")
        || chip_name.starts_with("it86")
        || chip_name.starts_with("it87")
        || chip_name.starts_with("f718")
        || chip_name.starts_with("w83627")
        || chip_name.starts_with("tuxedo")
}

fn discover_topology(hwmon_root: &Path) -> Vec<CachedChip> {
    let Ok(entries) = fs::read_dir(hwmon_root) else {
        return Vec::new();
    };

    let mut chips = Vec::new();

    for entry in entries.flatten() {
        let dir_os = entry.file_name();
        let Some(hwmon_dir) = dir_os.to_str() else {
            continue;
        };
        if !hwmon_dir.starts_with("hwmon") {
            continue;
        }

        let hwmon_path = entry.path();
        if !hwmon_path.is_dir() {
            continue;
        }

        let channels = discover_channels(&hwmon_path);
        if channels.is_empty() {
            continue;
        }

        let mut name_buf = [0_u8; 128];
        let chip_name = fd_reader::read_sysfs_trimmed(hwmon_path.join("name"), &mut name_buf)
            .filter(|s| !s.is_empty())
            .map_or_else(|| hwmon_dir.to_owned(), str::to_owned);

        let (device_id, device_path) = resolve_device_identity(&hwmon_path, hwmon_dir);
        let bus_class = classify_bus_class(&chip_name, device_path.as_deref());

        chips.push(CachedChip {
            hwmon_dir: hwmon_dir.to_owned(),
            chip_name,
            device_id,
            device_path,
            bus_class,
            channels,
        });
    }

    sort_and_disambiguate_chips(&mut chips);
    chips
}

fn sort_and_disambiguate_chips(chips: &mut [CachedChip]) {
    chips.sort_by(|a, b| {
        a.chip_name
            .cmp(&b.chip_name)
            .then_with(|| a.device_id.cmp(&b.device_id))
            .then_with(|| parse_hwmon_index(&a.hwmon_dir).cmp(&parse_hwmon_index(&b.hwmon_dir)))
            .then_with(|| a.hwmon_dir.cmp(&b.hwmon_dir))
    });

    // Guarantee globally unique `(chip_name, device_id)` pairs even under pathological
    // sysfs layouts where two hwmon instances share the same chip name and device basename.
    let mut i = 0;
    let mut had_collision = false;
    while i < chips.len() {
        let mut j = i + 1;
        while j < chips.len()
            && chips[j].chip_name == chips[i].chip_name
            && chips[j].device_id == chips[i].device_id
        {
            j += 1;
        }
        if j - i > 1 {
            had_collision = true;
            for chip in &mut chips[i..j] {
                chip.device_id = format!("{}:{}", chip.device_id, chip.hwmon_dir);
            }
        }
        i = j;
    }

    if had_collision {
        chips.sort_by(|a, b| {
            a.chip_name
                .cmp(&b.chip_name)
                .then_with(|| a.device_id.cmp(&b.device_id))
                .then_with(|| a.hwmon_dir.cmp(&b.hwmon_dir))
        });
    }
}

fn parse_hwmon_index(dir_name: &str) -> Option<u32> {
    dir_name.strip_prefix("hwmon")?.parse::<u32>().ok()
}

fn resolve_device_identity(hwmon_path: &Path, hwmon_dir: &str) -> (String, Option<String>) {
    let device_link = hwmon_path.join("device");
    let is_symlink =
        fs::symlink_metadata(&device_link).is_ok_and(|meta| meta.file_type().is_symlink());

    if is_symlink {
        if let Ok(canonical) = fs::canonicalize(&device_link) {
            let device_path = canonical.to_string_lossy().into_owned();
            if let Some(name) = canonical
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|s| !s.is_empty())
            {
                return (name.to_owned(), Some(device_path));
            }
            return (hwmon_dir.to_owned(), Some(device_path));
        }

        if let Ok(target) = fs::read_link(&device_link)
            && let Some(name) = target
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|s| !s.is_empty())
        {
            return (name.to_owned(), None);
        }
    }

    (hwmon_dir.to_owned(), None)
}

fn discover_channels(hwmon_path: &Path) -> Vec<ChannelPaths> {
    let Ok(entries) = fs::read_dir(hwmon_path) else {
        return Vec::new();
    };

    let mut by_channel: BTreeMap<(SensorKind, u32), ChannelPaths> = BTreeMap::new();

    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(fname_str) = fname.to_str() else {
            continue;
        };
        let Some((kind, channel, attr)) = parse_attr_filename(fname_str) else {
            continue;
        };

        let ch = by_channel
            .entry((kind, channel))
            .or_insert_with(|| ChannelPaths::new(kind, channel));

        let path = entry.path();
        match (kind, attr) {
            (SensorKind::Pwm, "") => ch.pwm = Some(path),
            (_, "input") => ch.input = Some(path),
            (SensorKind::Power, "average") => ch.average = Some(path),
            (_, "label") => ch.label = Some(path),
            (_, "min") => ch.min = Some(path),
            (_, "max") => ch.max = Some(path),
            (SensorKind::Power, "cap") => ch.cap = Some(path),
            (_, "crit") => ch.crit = Some(path),
            (SensorKind::Temperature, "emergency") => ch.emergency = Some(path),
            (SensorKind::Fan, "target") => ch.target = Some(path),
            (_, "fault") => ch.fault = Some(path),
            _ => {}
        }
    }

    by_channel
        .into_values()
        .filter(ChannelPaths::has_primary_source)
        .collect()
}

fn parse_attr_filename(name: &str) -> Option<(SensorKind, u32, &str)> {
    const PREFIXES: &[(&str, SensorKind)] = &[
        ("temp", SensorKind::Temperature),
        ("fan", SensorKind::Fan),
        ("in", SensorKind::Voltage),
        ("curr", SensorKind::Current),
        ("power", SensorKind::Power),
        ("pwm", SensorKind::Pwm),
    ];

    for &(prefix, kind) in PREFIXES {
        let Some(rest) = name.strip_prefix(prefix) else {
            continue;
        };
        let digit_len = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digit_len == 0 {
            return None;
        }
        let channel: u32 = rest[..digit_len].parse().ok()?;
        let tail = &rest[digit_len..];
        if tail.is_empty() {
            return (kind == SensorKind::Pwm).then_some((kind, channel, ""));
        }
        let attr = tail.strip_prefix('_')?;
        if attr.is_empty() {
            return None;
        }
        return Some((kind, channel, attr));
    }

    None
}

fn poll_chip_channels(chip: &CachedChip) -> (Vec<HwmonSensor>, Vec<FanReading>) {
    let mut sensors = Vec::with_capacity(chip.channels.len());
    let mut fans = Vec::new();
    let mut pwms: Vec<(u32, f32)> = Vec::new();

    for ch in &chip.channels {
        let id = SensorId {
            chip_name: chip.chip_name.clone(),
            device_id: chip.device_id.clone(),
            kind: ch.kind,
            channel: ch.channel,
        };

        match ch.kind {
            SensorKind::Temperature => {
                if let Some(sensor) = poll_temperature_channel(id, ch) {
                    sensors.push(sensor);
                }
            }
            SensorKind::Fan => {
                if let Some((sensor, fan)) = poll_fan_channel(id, chip, ch) {
                    sensors.push(sensor);
                    fans.push(fan);
                }
            }
            SensorKind::Voltage | SensorKind::Current => {
                if let Some(sensor) = poll_milli_channel(id, ch) {
                    sensors.push(sensor);
                }
            }
            SensorKind::Power => {
                if let Some(sensor) = poll_power_channel(id, ch) {
                    sensors.push(sensor);
                }
            }
            SensorKind::Pwm => {
                if let Some(sensor) = poll_pwm_channel(id, ch) {
                    pwms.push((ch.channel, sensor.value));
                    sensors.push(sensor);
                }
            }
        }
    }

    if !pwms.is_empty() {
        for fan in &mut fans {
            if let Some(&(_, pct)) = pwms.iter().find(|&&(ch_idx, _)| ch_idx == fan.id.channel) {
                fan.pwm_percent = Some(pct);
            }
        }
    }

    (sensors, fans)
}

/// Maximum plausible tachometer RPM before treating a Super-I/O register glitch as invalid.
const MAX_PLAUSIBLE_FAN_RPM: u64 = 50_000;

fn poll_temperature_channel(id: SensorId, ch: &ChannelPaths) -> Option<HwmonSensor> {
    let raw_input = ch.input.as_deref().and_then(fd_reader::read_sysfs_i64)?;
    // Discard unwired Super-I/O thermistor sentinels (e.g. -128 °C / 255 °C on AUXTIN pins).
    let value = filter_temp_bound_millidegrees(raw_input)?;

    let label = read_channel_label(ch.label.as_deref(), id.kind, id.channel);
    let min = ch
        .min
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .and_then(filter_temp_bound_millidegrees);
    let max = ch
        .max
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .and_then(filter_temp_bound_millidegrees);
    let crit = ch
        .crit
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .and_then(filter_temp_bound_millidegrees)
        .or_else(|| {
            ch.emergency
                .as_deref()
                .and_then(fd_reader::read_sysfs_i64)
                .and_then(filter_temp_bound_millidegrees)
        });
    let fault = read_fault_flag(ch.fault.as_deref());

    Some(HwmonSensor {
        id,
        label,
        value,
        min,
        max,
        crit,
        fault,
    })
}

fn poll_fan_channel(
    id: SensorId,
    chip: &CachedChip,
    ch: &ChannelPaths,
) -> Option<(HwmonSensor, FanReading)> {
    let raw_rpm = ch.input.as_deref().and_then(fd_reader::read_sysfs_u64)?;
    if raw_rpm > MAX_PLAUSIBLE_FAN_RPM {
        return None;
    }
    let rpm = u32::try_from(raw_rpm).unwrap_or(u32::MAX);

    let label = read_channel_label(ch.label.as_deref(), id.kind, id.channel);
    let min_rpm = ch
        .min
        .as_deref()
        .and_then(fd_reader::read_sysfs_u64)
        .filter(|&v| v <= MAX_PLAUSIBLE_FAN_RPM)
        .map(|v| u32::try_from(v).unwrap_or(u32::MAX));
    let max_rpm = ch
        .max
        .as_deref()
        .and_then(fd_reader::read_sysfs_u64)
        .filter(|&v| v <= MAX_PLAUSIBLE_FAN_RPM)
        .map(|v| u32::try_from(v).unwrap_or(u32::MAX));
    let target_rpm = ch
        .target
        .as_deref()
        .and_then(fd_reader::read_sysfs_u64)
        .filter(|&v| v <= MAX_PLAUSIBLE_FAN_RPM)
        .map(|v| u32::try_from(v).unwrap_or(u32::MAX));
    let fault = read_fault_flag(ch.fault.as_deref());

    #[allow(clippy::cast_precision_loss)]
    let sensor = HwmonSensor {
        id: id.clone(),
        label: label.clone(),
        value: rpm as f32,
        min: min_rpm.map(|v| v as f32),
        max: max_rpm.map(|v| v as f32),
        crit: None,
        fault,
    };

    let fan = FanReading {
        id,
        chip_name: chip.chip_name.clone(),
        device_id: chip.device_id.clone(),
        label,
        rpm,
        min_rpm,
        max_rpm,
        target_rpm,
        pwm_percent: None,
        fault,
    };

    Some((sensor, fan))
}

fn poll_milli_channel(id: SensorId, ch: &ChannelPaths) -> Option<HwmonSensor> {
    let raw_input = ch.input.as_deref().and_then(fd_reader::read_sysfs_i64)?;
    let value = milli_to_unit(raw_input);

    let label = read_channel_label(ch.label.as_deref(), id.kind, id.channel);
    let min = ch
        .min
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .map(milli_to_unit);
    let max = ch
        .max
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .map(milli_to_unit);
    let crit = ch
        .crit
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .map(milli_to_unit);
    let fault = read_fault_flag(ch.fault.as_deref());

    Some(HwmonSensor {
        id,
        label,
        value,
        min,
        max,
        crit,
        fault,
    })
}

fn poll_power_channel(id: SensorId, ch: &ChannelPaths) -> Option<HwmonSensor> {
    let raw_uw = ch
        .input
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .or_else(|| ch.average.as_deref().and_then(fd_reader::read_sysfs_i64))?;
    let value = micro_to_unit(raw_uw);

    let label = read_channel_label(ch.label.as_deref(), id.kind, id.channel);
    let min = ch
        .min
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .map(micro_to_unit);
    let max = ch
        .max
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .or_else(|| ch.cap.as_deref().and_then(fd_reader::read_sysfs_i64))
        .map(micro_to_unit);
    let crit = ch
        .crit
        .as_deref()
        .and_then(fd_reader::read_sysfs_i64)
        .map(micro_to_unit);
    let fault = read_fault_flag(ch.fault.as_deref());

    Some(HwmonSensor {
        id,
        label,
        value,
        min,
        max,
        crit,
        fault,
    })
}

fn poll_pwm_channel(id: SensorId, ch: &ChannelPaths) -> Option<HwmonSensor> {
    let raw_pwm = ch.pwm.as_deref().and_then(fd_reader::read_sysfs_u64)?;
    let value = normalize_pwm_percent(raw_pwm);
    let label = read_channel_label(ch.label.as_deref(), id.kind, id.channel);

    Some(HwmonSensor {
        id,
        label,
        value,
        min: None,
        max: None,
        crit: None,
        fault: false,
    })
}

fn read_channel_label(path: Option<&Path>, kind: SensorKind, channel: u32) -> String {
    if let Some(label_path) = path {
        let mut buf = [0_u8; 128];
        if let Some(label) = fd_reader::read_sysfs_trimmed(label_path, &mut buf)
            && !label.is_empty()
        {
            return label.to_owned();
        }
    }
    format!("{}{}", kind.sysfs_prefix(), channel)
}

fn read_fault_flag(path: Option<&Path>) -> bool {
    path.and_then(fd_reader::read_sysfs_u64)
        .is_some_and(|val| val != 0)
}

fn is_pci_device_suspended(device_path: Option<&str>) -> bool {
    let Some(dev_path) = device_path else {
        return false;
    };
    let status_path = Path::new(dev_path).join("power/runtime_status");
    let mut buf = [0_u8; 32];
    let Some(raw) = fd_reader::read_sysfs_trimmed(&status_path, &mut buf) else {
        return false;
    };
    matches!(raw, "suspended" | "suspending" | "resuming")
}

/// Appends `/sys/class/thermal/thermal_zone*` temperature sensors that are NOT already bridged
/// into `/sys/class/hwmon` (notably Linux `x86_pkg_temp` which sets `no_hwmon = true`, plus
/// ARM64/ACPI thermal zones on kernels without `CONFIG_THERMAL_HWMON`).
fn append_missing_thermal_zones(thermal_root: &Path, chips: &mut Vec<CachedChip>) {
    let Ok(entries) = fs::read_dir(thermal_root) else {
        return;
    };

    let mut zones: Vec<(u32, String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let os_name = entry.file_name();
            let dir_name = os_name.to_str()?;
            let idx = dir_name.strip_prefix("thermal_zone")?.parse::<u32>().ok()?;
            let path = entry.path();
            if !path.is_dir() {
                return None;
            }
            Some((idx, dir_name.to_owned(), path))
        })
        .collect();
    zones.sort_by_key(|(idx, _, _)| *idx);

    let mut type_buf = [0_u8; 128];
    let mut added_any = false;

    for (idx, zone_dir_name, zone_path) in zones {
        let temp_path = zone_path.join("temp");
        if !temp_path.is_file() {
            continue;
        }
        let Some(zone_type) = fd_reader::read_sysfs_trimmed(zone_path.join("type"), &mut type_buf)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };

        // Skip thermal zones whose driver/type is already bridged into `/sys/class/hwmon`.
        let already_bridged = chips.iter().any(|c| {
            c.chip_name.eq_ignore_ascii_case(zone_type)
                || c.device_id == zone_dir_name
                || c.device_path
                    .as_deref()
                    .is_some_and(|p| p.ends_with(&zone_dir_name))
        });
        if already_bridged {
            continue;
        }

        let mut ch = ChannelPaths::new(SensorKind::Temperature, 1);
        ch.input = Some(temp_path);
        ch.label = Some(zone_path.join("type"));
        let mut trip_buf = [0_u8; 64];
        for i in 0..8_u32 {
            let Some(trip_type) = fd_reader::read_sysfs_trimmed(
                zone_path.join(format!("trip_point_{i}_type")),
                &mut trip_buf,
            ) else {
                break;
            };
            if trip_type.eq_ignore_ascii_case("critical") {
                ch.crit = Some(zone_path.join(format!("trip_point_{i}_temp")));
                break;
            }
        }

        let bus_class = classify_bus_class(zone_type, None);
        chips.push(CachedChip {
            hwmon_dir: zone_dir_name.clone(),
            chip_name: zone_type.to_owned(),
            device_id: format!("tz{idx}"),
            device_path: Some(zone_path.to_string_lossy().into_owned()),
            bus_class,
            channels: vec![ch],
        });
        added_any = true;
    }

    if added_any {
        sort_and_disambiguate_chips(chips);
    }
}

fn milli_to_unit(milli: i64) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let scaled = milli as f64 / 1_000.0;
    #[allow(clippy::cast_possible_truncation)]
    {
        scaled as f32
    }
}

fn micro_to_unit(micro: i64) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let scaled = micro as f64 / 1_000_000.0;
    #[allow(clippy::cast_possible_truncation)]
    {
        scaled as f32
    }
}

fn normalize_pwm_percent(raw: u64) -> f32 {
    let clamped = raw.min(255);
    #[allow(clippy::cast_precision_loss)]
    let pct = (clamped as f64 / 255.0) * 100.0;
    #[allow(clippy::cast_possible_truncation)]
    (pct as f32).clamp(0.0, 100.0)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::*;

    fn create_mock_chip(
        sys_root: &Path,
        hwmon_dir: &str,
        chip_name: &str,
        device_rel_path: Option<&str>,
        attrs: &[(&str, &str)],
    ) -> PathBuf {
        let dir = sys_root.join("class/hwmon").join(hwmon_dir);
        fs::create_dir_all(&dir).expect("create hwmon dir");
        fs::write(dir.join("name"), format!("{chip_name}\n")).expect("write chip name");

        if let Some(rel_dev) = device_rel_path {
            let dev_dir = sys_root.join("devices").join(rel_dev);
            fs::create_dir_all(&dev_dir).expect("create backing device dir");
            symlink(&dev_dir, dir.join("device")).expect("symlink device");
        }

        for &(attr_name, val) in attrs {
            fs::write(dir.join(attr_name), val).expect("write attr");
        }

        dir
    }

    fn populate_duplicate_chips_fixture(root: &Path) {
        // Deliberately assign hwmon numbers out of device_id order to prove stable sorting.
        create_mock_chip(
            root,
            "hwmon12",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0053"),
            &[("temp1_input", "52250\n"), ("temp1_max", "55000\n")],
        );
        create_mock_chip(
            root,
            "hwmon9",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0050"),
            &[("temp1_input", "45500\n"), ("temp1_max", "55000\n")],
        );
        create_mock_chip(
            root,
            "hwmon11",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0052"),
            &[("temp1_input", "51750\n"), ("temp1_max", "55000\n")],
        );
        create_mock_chip(
            root,
            "hwmon10",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0051"),
            &[("temp1_input", "47000\n"), ("temp1_max", "55000\n")],
        );
        create_mock_chip(
            root,
            "hwmon2",
            "acpi_fan",
            Some("pci0000:00/PNP0C09:00/INTC1063:01"),
            &[("fan1_input", "0\n")],
        );
        create_mock_chip(
            root,
            "hwmon1",
            "acpi_fan",
            Some("pci0000:00/PNP0C09:00/INTC1063:00"),
            &[("fan1_input", "2189\n")],
        );
        create_mock_chip(
            root,
            "hwmon5",
            "nvme",
            Some("pci0000:00/0000:01:00.0/nvme/nvme1"),
            &[
                ("temp1_input", "31850\n"),
                ("temp1_label", "Composite\n"),
                ("temp2_input", "33850\n"),
                ("temp2_label", "Sensor 1\n"),
            ],
        );
        create_mock_chip(
            root,
            "hwmon6",
            "nvme",
            Some("pci0000:00/0000:03:00.0/nvme/nvme0"),
            &[("temp1_input", "46850\n"), ("temp1_label", "Composite\n")],
        );
        create_mock_chip(
            root,
            "hwmon8",
            "ucsi_source_psy_USBC000:002",
            Some("platform/USBC000:00/power_supply/ucsi-source-psy-USBC000:002"),
            &[("in0_input", "0\n"), ("curr1_input", "0\n")],
        );
        create_mock_chip(
            root,
            "hwmon7",
            "ucsi_source_psy_USBC000:001",
            Some("platform/USBC000:00/power_supply/ucsi-source-psy-USBC000:001"),
            &[("in0_input", "5000\n"), ("curr1_input", "500\n")],
        );
    }

    #[test]
    fn duplicate_chips_produce_globally_unique_stable_sensor_ids_and_deterministic_order() {
        let dir = tempfile::tempdir().expect("tempdir");
        populate_duplicate_chips_fixture(dir.path());

        let mut collector = HwmonCollector::with_sys_root(dir.path());
        let snap = collector.poll(true);

        assert_eq!(snap.chips.len(), 10);

        let mut seen_ids: HashSet<SensorId> = HashSet::new();
        let mut keys = Vec::new();
        for chip in &snap.chips {
            for sensor in &chip.sensors {
                assert!(
                    seen_ids.insert(sensor.id.clone()),
                    "duplicate SensorId found: {}",
                    sensor.id
                );
                keys.push(sensor.id.canonical_key());
            }
        }

        assert_eq!(
            keys,
            vec![
                "acpi_fan/INTC1063:00/fan1",
                "acpi_fan/INTC1063:01/fan1",
                "nvme/nvme0/temp1",
                "nvme/nvme1/temp1",
                "nvme/nvme1/temp2",
                "spd5118/10-0050/temp1",
                "spd5118/10-0051/temp1",
                "spd5118/10-0052/temp1",
                "spd5118/10-0053/temp1",
                "ucsi_source_psy_USBC000:001/ucsi-source-psy-USBC000:001/in0",
                "ucsi_source_psy_USBC000:001/ucsi-source-psy-USBC000:001/curr1",
                "ucsi_source_psy_USBC000:002/ucsi-source-psy-USBC000:002/in0",
                "ucsi_source_psy_USBC000:002/ucsi-source-psy-USBC000:002/curr1",
            ]
        );

        // Verify stability across reboot renumbering: swap hwmon indices in a second fixture.
        let dir2 = tempfile::tempdir().expect("tempdir 2");
        create_mock_chip(
            dir2.path(),
            "hwmon30",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0050"),
            &[("temp1_input", "45500\n")],
        );
        create_mock_chip(
            dir2.path(),
            "hwmon3",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0053"),
            &[("temp1_input", "52250\n")],
        );
        let mut collector2 = HwmonCollector::with_sys_root(dir2.path());
        let snap2 = collector2.poll(true);
        let spd_ids: Vec<String> = snap2
            .chips
            .iter()
            .flat_map(|c| c.sensors.iter().map(|s| s.id.canonical_key()))
            .collect();
        assert_eq!(
            spd_ids,
            vec!["spd5118/10-0050/temp1", "spd5118/10-0053/temp1"]
        );
    }

    #[test]
    fn spd5118_partial_attribute_failures_preserve_valid_temp_input() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();

        let hwmon_dir = create_mock_chip(
            root,
            "hwmon11",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0052"),
            &[
                ("temp1_input", "51750\n"),
                ("temp1_min", "0\n"),
                ("temp1_max", "corrupted\n"),
            ],
        );

        // Simulate kernel ENXIO/ENOENT/EISDIR failures on auxiliary attributes (works even as root).
        symlink("/nonexistent/enxio", hwmon_dir.join("temp1_max_alarm"))
            .expect("dangling alarm symlink");
        symlink("/nonexistent/enxio", hwmon_dir.join("temp1_crit")).expect("dangling crit symlink");
        fs::create_dir(hwmon_dir.join("temp1_label")).expect("unreadable label dir");
        fs::create_dir(hwmon_dir.join("temp1_fault")).expect("unreadable fault dir");

        // Also add a second broken channel whose input fails; temp1 must remain intact.
        symlink("/nonexistent/eio", hwmon_dir.join("temp2_input")).expect("dangling temp2_input");

        let mut collector = HwmonCollector::with_sys_root(root);
        let snap = collector.poll(true);

        assert_eq!(snap.chips.len(), 1);
        let chip = &snap.chips[0];
        assert_eq!(chip.chip_name, "spd5118");
        assert_eq!(chip.device_id, "10-0052");
        assert_eq!(chip.bus_class, HwmonBusClass::SlowBus);
        assert_eq!(chip.sensors.len(), 1);

        let sensor = &chip.sensors[0];
        assert_eq!(sensor.id.canonical_key(), "spd5118/10-0052/temp1");
        assert_eq!(sensor.label, "temp1");
        assert!((sensor.value - 51.75).abs() < 1e-4);
        assert_eq!(sensor.min, Some(0.0));
        assert_eq!(sensor.max, None);
        assert_eq!(sensor.crit, None);
        assert!(!sensor.fault);
    }

    #[test]
    fn nvme_sentinel_bound_filter_rejects_bogus_thresholds_and_accepts_boundaries() {
        // Direct boundary verification.
        assert_eq!(filter_temp_bound_millidegrees(65_261_850), None);
        assert_eq!(filter_temp_bound_millidegrees(-273_150), None);
        assert_eq!(filter_temp_bound_millidegrees(-50_001), None);
        assert_eq!(filter_temp_bound_millidegrees(200_001), None);
        assert_eq!(filter_temp_bound_millidegrees(-50_000), Some(-50.0));
        assert_eq!(filter_temp_bound_millidegrees(200_000), Some(200.0));
        assert_eq!(filter_temp_bound_millidegrees(0), Some(0.0));
        assert_eq!(filter_temp_bound_millidegrees(83_850), Some(83.85));

        // End-to-end mock NVMe fixture matching live Bonobo WS hwmon5.
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        create_mock_chip(
            root,
            "hwmon5",
            "nvme",
            Some("pci0000:00/0000:01:00.0/nvme/nvme1"),
            &[
                ("temp1_input", "31850\n"),
                ("temp1_label", "Composite\n"),
                ("temp1_min", "-273150\n"),
                ("temp1_max", "83850\n"),
                ("temp1_crit", "87850\n"),
                ("temp2_input", "33850\n"),
                ("temp2_label", "Sensor 1\n"),
                ("temp2_min", "-273150\n"),
                ("temp2_max", "65261850\n"),
                ("temp3_input", "31850\n"),
                ("temp3_label", "Sensor 2\n"),
                ("temp3_min", "-50000\n"),
                ("temp3_max", "200000\n"),
                ("temp3_emergency", "65261850\n"),
                ("temp4_input", "40000\n"),
                ("temp4_min", "-50001\n"),
                ("temp4_max", "200001\n"),
                ("temp4_emergency", "115000\n"),
            ],
        );

        let mut collector = HwmonCollector::with_sys_root(root);
        let snap = collector.poll(true);

        assert_eq!(snap.chips.len(), 1);
        let sensors = &snap.chips[0].sensors;
        assert_eq!(sensors.len(), 4);

        // temp1: valid max/crit, bogus min filtered out
        assert_eq!(sensors[0].label, "Composite");
        assert!((sensors[0].value - 31.85).abs() < 1e-4);
        assert_eq!(sensors[0].min, None);
        assert_eq!(sensors[0].max, Some(83.85));
        assert_eq!(sensors[0].crit, Some(87.85));

        // temp2: bogus min and max both filtered out, valid input preserved
        assert_eq!(sensors[1].label, "Sensor 1");
        assert!((sensors[1].value - 33.85).abs() < 1e-4);
        assert_eq!(sensors[1].min, None);
        assert_eq!(sensors[1].max, None);
        assert_eq!(sensors[1].crit, None);

        // temp3: exact inclusive boundaries -50_000 / 200_000 accepted, bogus emergency filtered
        assert_eq!(sensors[2].label, "Sensor 2");
        assert!((sensors[2].value - 31.85).abs() < 1e-4);
        assert_eq!(sensors[2].min, Some(-50.0));
        assert_eq!(sensors[2].max, Some(200.0));
        assert_eq!(sensors[2].crit, None);

        // temp4: just-outside boundaries rejected, valid emergency maps to crit fallback
        assert!((sensors[3].value - 40.0).abs() < 1e-4);
        assert_eq!(sensors[3].min, None);
        assert_eq!(sensors[3].max, None);
        assert_eq!(sensors[3].crit, Some(115.0));
    }

    #[test]
    fn dual_acpi_fans_preserve_zero_rpm_and_pwm_pairing_works() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();

        create_mock_chip(
            root,
            "hwmon1",
            "acpi_fan",
            Some("pci0000:00/PNP0C09:00/INTC1063:00"),
            &[("fan1_input", "2207\n")],
        );
        let fan2_dir = create_mock_chip(
            root,
            "hwmon2",
            "acpi_fan",
            Some("pci0000:00/PNP0C09:00/INTC1063:01"),
            &[("fan1_input", "0\n")],
        );
        // Unreadable auxiliary fan1_target must never discard fan1_input.
        symlink("/nonexistent/eio", fan2_dir.join("fan1_target")).expect("dangling fan1_target");

        create_mock_chip(
            root,
            "hwmon3",
            "nct6798",
            Some("platform/nct6775.656"),
            &[
                ("fan1_input", "1500\n"),
                ("fan1_label", "CPU Fan\n"),
                ("fan1_min", "400\n"),
                ("fan1_max", "3200\n"),
                ("pwm1", "255\n"),
                ("pwm1_enable", "2\n"),
                ("fan2_input", "0\n"),
                ("fan2_label", "Chassis Fan\n"),
                ("pwm2", "0\n"),
            ],
        );

        let mut collector = HwmonCollector::with_sys_root(root);
        let snap = collector.poll(true);

        assert_eq!(snap.fans.len(), 4);

        // Dual acpi_fan (active RPM + 0 RPM)
        assert_eq!(snap.fans[0].id.canonical_key(), "acpi_fan/INTC1063:00/fan1");
        assert_eq!(snap.fans[0].rpm, 2207);
        assert_eq!(snap.fans[0].pwm_percent, None);

        assert_eq!(snap.fans[1].id.canonical_key(), "acpi_fan/INTC1063:01/fan1");
        assert_eq!(snap.fans[1].rpm, 0);
        assert_eq!(snap.fans[1].pwm_percent, None);

        // Super-I/O fans with paired PWM duty cycles
        assert_eq!(snap.fans[2].label, "CPU Fan");
        assert_eq!(snap.fans[2].rpm, 1500);
        assert_eq!(snap.fans[2].min_rpm, Some(400));
        assert_eq!(snap.fans[2].max_rpm, Some(3200));
        assert_eq!(snap.fans[2].pwm_percent, Some(100.0));

        assert_eq!(snap.fans[3].label, "Chassis Fan");
        assert_eq!(snap.fans[3].rpm, 0);
        assert_eq!(snap.fans[3].pwm_percent, Some(0.0));

        // Ensure pwm1_enable was not misparsed as a sensor channel.
        let nct_chip = snap
            .chips
            .iter()
            .find(|c| c.chip_name == "nct6798")
            .expect("nct6798 chip");
        let pwm_count = nct_chip
            .sensors
            .iter()
            .filter(|s| s.id.kind == SensorKind::Pwm)
            .count();
        assert_eq!(pwm_count, 2);
    }

    fn populate_mixed_bus_fixture(root: &Path) {
        // FastPlatform + PowerSupply + active GPU + suspended GPU
        create_mock_chip(
            root,
            "hwmon13",
            "coretemp",
            Some("platform/coretemp.0"),
            &[
                ("temp1_input", "45000\n"),
                ("temp1_label", "Package id 0\n"),
            ],
        );
        create_mock_chip(
            root,
            "hwmon3",
            "acpitz",
            Some("virtual/thermal/thermal_zone0"),
            &[("temp1_input", "43000\n")],
        );
        create_mock_chip(
            root,
            "hwmon4",
            "BAT0",
            Some("LNXSYSTM:00/power_supply/BAT0"),
            &[("in0_input", "16662\n"), ("curr1_input", "0\n")],
        );
        create_mock_chip(
            root,
            "hwmon15",
            "amdgpu",
            Some("pci0000:00/0000:03:00.0"),
            &[("temp1_input", "51000\n")],
        );
        fs::create_dir_all(root.join("devices/pci0000:00/0000:03:00.0/power")).expect("power dir");
        fs::write(
            root.join("devices/pci0000:00/0000:03:00.0/power/runtime_status"),
            "active\n",
        )
        .expect("write active");

        create_mock_chip(
            root,
            "hwmon16",
            "amdgpu",
            Some("pci0000:00/0000:04:00.0"),
            &[("temp1_input", "40000\n")],
        );
        fs::create_dir_all(root.join("devices/pci0000:00/0000:04:00.0/power")).expect("power dir");
        fs::write(
            root.join("devices/pci0000:00/0000:04:00.0/power/runtime_status"),
            "suspended\n",
        )
        .expect("write suspended");

        // SlowBus chips: spd5118, nvme, iwlwifi_1, acpi_fan, jc42, lm75, unknown i2c
        create_mock_chip(
            root,
            "hwmon9",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0050"),
            &[("temp1_input", "46000\n")],
        );
        create_mock_chip(
            root,
            "hwmon5",
            "nvme",
            Some("pci0000:00/0000:01:00.0/nvme/nvme0"),
            &[("temp1_input", "35000\n")],
        );
        create_mock_chip(
            root,
            "hwmon14",
            "iwlwifi_1",
            Some("virtual/thermal/thermal_zone8"),
            &[("temp1_input", "42000\n")],
        );
        create_mock_chip(
            root,
            "hwmon1",
            "acpi_fan",
            Some("pci0000:00/PNP0C09:00/INTC1063:00"),
            &[("fan1_input", "2100\n")],
        );
        create_mock_chip(
            root,
            "hwmon17",
            "jc42",
            Some("pci0000:00/i2c-1/1-0018"),
            &[("temp1_input", "38000\n")],
        );
        create_mock_chip(
            root,
            "hwmon18",
            "lm75",
            Some("pci0000:00/i2c-2/2-0048"),
            &[("temp1_input", "39000\n")],
        );
        create_mock_chip(
            root,
            "hwmon19",
            "custom_board_sensor",
            Some("pci0000:00/i2c-5/5-004c"),
            &[("temp1_input", "37000\n")],
        );
    }

    #[test]
    fn include_slow_buses_false_skips_all_slow_bus_chips_cleanly() {
        let dir = tempfile::tempdir().expect("tempdir");
        populate_mixed_bus_fixture(dir.path());

        let mut collector = HwmonCollector::with_sys_root(dir.path());

        // Panel-closed tick: ZERO slow-bus chips read, suspended GPU skipped.
        let fast_snap = collector.poll(false);
        let fast_names: Vec<&str> = fast_snap
            .chips
            .iter()
            .map(|c| c.chip_name.as_str())
            .collect();
        assert_eq!(fast_names, vec!["BAT0", "acpitz", "amdgpu", "coretemp"]);
        assert_eq!(fast_snap.fans.len(), 0);
        assert!(
            fast_snap
                .chips
                .iter()
                .all(|c| c.bus_class != HwmonBusClass::SlowBus)
        );
        let amdgpu = fast_snap
            .chips
            .iter()
            .find(|c| c.chip_name == "amdgpu")
            .expect("active amdgpu");
        assert_eq!(amdgpu.device_id, "0000:03:00.0");

        // Popup-open tick: all 7 slow-bus chips appear alongside fast chips.
        let full_snap = collector.poll(true);
        assert_eq!(full_snap.chips.len(), 11);
        assert_eq!(full_snap.fans.len(), 1);
        assert_eq!(full_snap.fans[0].rpm, 2100);
        let slow_count = full_snap
            .chips
            .iter()
            .filter(|c| c.bus_class == HwmonBusClass::SlowBus)
            .count();
        assert_eq!(slow_count, 7);
    }

    #[test]
    fn slow_bus_reads_are_open_on_demand_across_inode_replacement() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();

        let hwmon_dir = create_mock_chip(
            root,
            "hwmon9",
            "spd5118",
            Some("pci0000:80/i2c-10/10-0050"),
            &[("temp1_input", "45000\n")],
        );

        let mut collector = HwmonCollector::with_sys_root(root);
        let snap1 = collector.poll(true);
        assert!((snap1.chips[0].sensors[0].value - 45.0).abs() < 1e-4);

        // Atomically replace temp1_input with a brand-new inode via rename.
        // An open-on-demand reader immediately observes the new inode without stale-FD reads.
        let staging = hwmon_dir.join("temp1_input.new");
        fs::write(&staging, "52500\n").expect("write staging");
        fs::rename(&staging, hwmon_dir.join("temp1_input")).expect("replace inode");

        let snap2 = collector.poll(true);
        assert!((snap2.chips[0].sensors[0].value - 52.5).abs() < 1e-4);
    }

    #[test]
    fn parse_attr_filename_and_bus_classification_cover_edge_cases() {
        assert_eq!(
            parse_attr_filename("temp46_input"),
            Some((SensorKind::Temperature, 46, "input"))
        );
        assert_eq!(
            parse_attr_filename("in0_input"),
            Some((SensorKind::Voltage, 0, "input"))
        );
        assert_eq!(
            parse_attr_filename("power1_average"),
            Some((SensorKind::Power, 1, "average"))
        );
        assert_eq!(parse_attr_filename("pwm1"), Some((SensorKind::Pwm, 1, "")));
        assert_eq!(
            parse_attr_filename("pwm1_enable"),
            Some((SensorKind::Pwm, 1, "enable"))
        );
        assert_eq!(parse_attr_filename("power"), None);
        assert_eq!(parse_attr_filename("intrusion0_alarm"), None);
        assert_eq!(parse_attr_filename("temp1"), None);
        assert_eq!(parse_attr_filename("temp1_"), None);
        assert_eq!(parse_attr_filename("name"), None);

        assert_eq!(
            classify_bus_class("coretemp", Some("/sys/devices/platform/coretemp.0")),
            HwmonBusClass::FastPlatform
        );
        assert_eq!(
            classify_bus_class("spd5118", Some("/sys/devices/pci0000:80/i2c-10/10-0050")),
            HwmonBusClass::SlowBus
        );
        assert_eq!(
            classify_bus_class(
                "iwlwifi_1",
                Some("/sys/devices/virtual/thermal/thermal_zone8")
            ),
            HwmonBusClass::SlowBus
        );
        assert_eq!(classify_bus_class("acpi_fan", None), HwmonBusClass::SlowBus);
        assert_eq!(classify_bus_class("jc42", None), HwmonBusClass::SlowBus);
        assert_eq!(classify_bus_class("lm75", None), HwmonBusClass::SlowBus);
        assert_eq!(classify_bus_class("BAT0", None), HwmonBusClass::PowerSupply);
        assert_eq!(classify_bus_class("xe", None), HwmonBusClass::Gpu);
        assert_eq!(
            classify_bus_class("mystery_virtual", None),
            HwmonBusClass::Other
        );
    }

    #[test]
    fn supports_voltage_current_power_average_cap_fault_and_skips_empty_chips() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();

        // Empty chip like Bonobo WS hwmon0 (AC) with a sysfs `power/` subdirectory.
        let ac_dir = create_mock_chip(
            root,
            "hwmon0",
            "AC",
            Some("platform/ACPI0003:00/power_supply/AC"),
            &[],
        );
        fs::create_dir_all(ac_dir.join("power")).expect("power subdir");

        // Rich multi-domain chip with voltage, current, power_input, power_average fallback, fault.
        let multi_dir = create_mock_chip(
            root,
            "hwmon1",
            "corsairpsu",
            Some("pci0000:00/usb1/1-3"),
            &[
                ("temp1_input", "36500\n"),
                ("temp1_fault", "1\n"),
                ("in0_input", "12050\n"),
                ("in0_label", "+12V\n"),
                ("in0_min", "11400\n"),
                ("in0_max", "12600\n"),
                ("curr1_input", "8500\n"),
                ("curr1_label", "+12V Rail\n"),
                ("curr1_max", "50000\n"),
                ("power1_input", "102500000\n"),
                ("power1_average", "100000000\n"),
                ("power1_cap", "750000000\n"),
                ("power1_label", "Total Output\n"),
                ("power2_average", "12340000\n"),
                ("power2_label", "+5V Rail\n"),
            ],
        );
        // Make power2_input fail so it falls back to power2_average.
        symlink("/nonexistent/enodata", multi_dir.join("power2_input"))
            .expect("dangling power2_input");

        let mut collector = HwmonCollector::with_sys_root(root);
        let snap = collector.poll(true);

        // AC chip has no sensor files -> omitted.
        assert_eq!(snap.chips.len(), 1);
        let chip = &snap.chips[0];
        assert_eq!(chip.chip_name, "corsairpsu");
        assert_eq!(chip.bus_class, HwmonBusClass::SlowBus);
        assert_eq!(chip.sensors.len(), 5);

        // temp1 with fault = true
        assert_eq!(chip.sensors[0].id.kind, SensorKind::Temperature);
        assert!((chip.sensors[0].value - 36.5).abs() < 1e-4);
        assert!(chip.sensors[0].fault);

        // in0 voltage (mV -> V)
        assert_eq!(chip.sensors[1].id.kind, SensorKind::Voltage);
        assert_eq!(chip.sensors[1].id.channel, 0);
        assert_eq!(chip.sensors[1].label, "+12V");
        assert!((chip.sensors[1].value - 12.05).abs() < 1e-4);
        assert_eq!(chip.sensors[1].min, Some(11.4));
        assert_eq!(chip.sensors[1].max, Some(12.6));

        // curr1 current (mA -> A)
        assert_eq!(chip.sensors[2].id.kind, SensorKind::Current);
        assert!((chip.sensors[2].value - 8.5).abs() < 1e-4);
        assert_eq!(chip.sensors[2].max, Some(50.0));

        // power1 prefers input over average, uses cap fallback for max (uW -> W)
        assert_eq!(chip.sensors[3].id.kind, SensorKind::Power);
        assert_eq!(chip.sensors[3].id.channel, 1);
        assert!((chip.sensors[3].value - 102.5).abs() < 1e-3);
        assert_eq!(chip.sensors[3].max, Some(750.0));

        // power2 falls back to power2_average when power2_input fails
        assert_eq!(chip.sensors[4].id.kind, SensorKind::Power);
        assert_eq!(chip.sensors[4].id.channel, 2);
        assert!((chip.sensors[4].value - 12.34).abs() < 1e-3);
    }

    #[test]
    fn fallback_device_id_and_topology_rescan_work() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();

        // Chip without `device` symlink falls back to hwmon directory name.
        create_mock_chip(
            root,
            "hwmon7",
            "virtual_sensor",
            None,
            &[("temp1_input", "30000\n")],
        );

        let mut collector = HwmonCollector::with_sys_root(root);
        let snap1 = collector.poll(true);
        assert_eq!(snap1.chips.len(), 1);
        assert_eq!(snap1.chips[0].device_id, "hwmon7");
        assert_eq!(snap1.chips[0].device_path, None);
        assert!((snap1.chips[0].sensors[0].value - 30.0).abs() < 1e-4);

        // Updating existing sensor value is immediately reflected without rescanning.
        fs::write(root.join("class/hwmon/hwmon7/temp1_input"), "35500\n").expect("update temp");
        // Hotplugging a new chip is not discovered until `rescan_topology()` is called.
        create_mock_chip(
            root,
            "hwmon8",
            "virtual_sensor",
            None,
            &[("temp1_input", "41000\n")],
        );

        let snap2 = collector.poll(true);
        assert_eq!(snap2.chips.len(), 1);
        assert!((snap2.chips[0].sensors[0].value - 35.5).abs() < 1e-4);

        collector.rescan_topology();
        let snap3 = collector.poll(true);
        assert_eq!(snap3.chips.len(), 2);
        assert_eq!(snap3.chips[0].device_id, "hwmon7");
        assert_eq!(snap3.chips[1].device_id, "hwmon8");
    }

    #[test]
    fn colliding_device_ids_are_disambiguated_for_global_uniqueness() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();

        create_mock_chip(
            root,
            "hwmon1",
            "dup_chip",
            Some("platform/shared_dev"),
            &[("temp1_input", "40000\n")],
        );
        create_mock_chip(
            root,
            "hwmon2",
            "dup_chip",
            Some("platform/shared_dev"),
            &[("temp1_input", "41000\n")],
        );

        let mut collector = HwmonCollector::with_sys_root(root);
        let snap = collector.poll(true);
        assert_eq!(snap.chips.len(), 2);
        assert_eq!(snap.chips[0].device_id, "shared_dev:hwmon1");
        assert_eq!(snap.chips[1].device_id, "shared_dev:hwmon2");
        assert_ne!(snap.chips[0].sensors[0].id, snap.chips[1].sensors[0].id);
    }

    #[test]
    fn live_sysfs_hwmon_poll_has_unique_ids_and_valid_temp_bounds() {
        let mut collector = HwmonCollector::new();

        let fast_snap = collector.poll(false);
        assert!(
            fast_snap
                .chips
                .iter()
                .all(|c| c.bus_class != HwmonBusClass::SlowBus),
            "poll(false) must never return SlowBus chips"
        );

        let full_snap = collector.poll(true);
        let mut ids = HashSet::new();
        for chip in &full_snap.chips {
            for sensor in &chip.sensors {
                assert!(
                    ids.insert(sensor.id.clone()),
                    "duplicate live SensorId: {}",
                    sensor.id
                );
                if sensor.id.kind == SensorKind::Temperature {
                    for bound in [sensor.min, sensor.max, sensor.crit].into_iter().flatten() {
                        assert!(
                            (-50.0..=200.0).contains(&bound),
                            "sentinel temperature bound leaked on {}: {bound}",
                            sensor.id
                        );
                    }
                }
            }
        }
    }
}

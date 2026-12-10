// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 8 collector: Battery & AC power supply telemetry (`/sys/class/power_supply/*`)
//! with automatic `voltage * current` and `charge * voltage` fallbacks, plus
//! `com.system76.PowerDaemon` / `org.freedesktop.UPower.PowerProfiles` profile monitoring.
//!
//! # Bus-Tier Contract
//! - **Hot Tier (`poll`)**: Reads dynamic `BAT*` and `Mains` sysfs nodes via
//!   [`PersistentFile`] (`pread64` into a reusable stack buffer, zero per-tick allocations)
//!   and merges cached D-Bus power profile state with zero D-Bus I/O.
//! - **Cold / Push Tier (`refresh_profiles_dbus`, `apply_profile_update`)**: Queries
//!   `com.system76.PowerDaemon` and falls back to `org.freedesktop.UPower.PowerProfiles`
//!   (or legacy `net.hadess.PowerProfiles`) over a shared Tokio-only `zbus::Connection`,
//!   caching results for Hot-Tier snapshots.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::fd_reader::{
    PersistentFile, parse_i64_ascii, parse_u64_ascii, read_sysfs_i64, read_sysfs_trimmed,
    read_sysfs_u64, trim_ascii,
};
use crate::snapshot::{BatterySnapshot, BatteryStatus, GraphicsMode, PowerProfile, PowerSnapshot};

/// Refresh cadence for ACPI `Mains/online` on Hot-Tier ticks when battery status is unchanged.
///
/// On laptops with ACPI Embedded Controllers (e.g. Bonobo WS), reading `AC/online` executes
/// AML `_PSR` synchronously (~160 µs). Any battery `status` transition bypasses this interval
/// and refreshes `AC/online` immediately.
const AC_REFRESH_INTERVAL: Duration = Duration::from_secs(5);

/// Micro-unit divisor (`µV -> V`, `µA -> A`, `µW -> W`, `µWh -> Wh`).
const MICRO_SCALE: f64 = 1_000_000.0;

/// Pico-unit divisor (`µV * µA -> W`, `µAh * µV -> Wh`).
const PICO_SCALE: f64 = 1_000_000_000_000.0;

/// Seconds per hour for battery runtime / charge time estimates.
const SECS_PER_HOUR: f64 = 3_600.0;

/// Minimum non-zero power draw (Watts) required to compute a meaningful ETA.
const MIN_POWER_WATTS_FOR_ETA: f64 = 1e-6;

/// Upper bound on computed ETA seconds to guard against near-zero denominator blowups.
const MAX_ETA_SECS: f64 = 1e15;

#[cfg(feature = "dbus")]
const DBUS_PROPERTIES_IFACE: &str = "org.freedesktop.DBus.Properties";

#[cfg(feature = "dbus")]
const S76_POWER_DEST: &str = "com.system76.PowerDaemon";
#[cfg(feature = "dbus")]
const S76_POWER_PATH: &str = "/com/system76/PowerDaemon";
#[cfg(feature = "dbus")]
const S76_POWER_IFACE: &str = "com.system76.PowerDaemon";

#[cfg(feature = "dbus")]
const UPOWER_PROFILES_DEST: &str = "org.freedesktop.UPower.PowerProfiles";
#[cfg(feature = "dbus")]
const UPOWER_PROFILES_PATH: &str = "/org/freedesktop/UPower/PowerProfiles";
#[cfg(feature = "dbus")]
const UPOWER_PROFILES_IFACE: &str = "org.freedesktop.UPower.PowerProfiles";

#[cfg(feature = "dbus")]
const HADESS_PROFILES_DEST: &str = "net.hadess.PowerProfiles";
#[cfg(feature = "dbus")]
const HADESS_PROFILES_PATH: &str = "/net/hadess/PowerProfiles";
#[cfg(feature = "dbus")]
const HADESS_PROFILES_IFACE: &str = "net.hadess.PowerProfiles";

/// Classification of a `/sys/class/power_supply/*` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SupplyKind {
    /// Host AC mains adapter (`type == "Mains"`, system-scoped).
    Mains,
    /// Host system battery (`type == "Battery"`, system-scoped or unscoped).
    SystemBattery,
    /// USB-C UCSI power delivery node, peripheral HID battery (`scope == "Device"`), or unknown.
    Ignored,
}

/// Persistent Hot-Tier handle for a host AC mains power supply.
#[derive(Debug)]
struct MainsEntry {
    online: PersistentFile,
}

/// Static (or rarely changing) sysfs attributes cached once per topology discovery.
#[derive(Debug, Default)]
struct BatteryStaticInfo {
    charge_full_uah: Option<u64>,
    charge_full_design_uah: Option<u64>,
    energy_full_uwh: Option<u64>,
    energy_full_design_uwh: Option<u64>,
    voltage_min_design_uv: Option<u64>,
    cycle_count: Option<u32>,
    manufacturer: Option<String>,
    model_name: Option<String>,
    technology: Option<String>,
    charge_start_threshold: Option<u8>,
    charge_end_threshold: Option<u8>,
}

/// Persistent Hot-Tier file handles and cached static metadata for one system battery.
#[derive(Debug)]
struct BatteryEntry {
    name: String,
    dir: PathBuf,
    was_present: bool,
    static_info: BatteryStaticInfo,
    status: Option<PersistentFile>,
    present: Option<PersistentFile>,
    capacity: Option<PersistentFile>,
    voltage_now: Option<PersistentFile>,
    current_now: Option<PersistentFile>,
    power_now: Option<PersistentFile>,
    charge_now: Option<PersistentFile>,
    energy_now: Option<PersistentFile>,
}

/// Raw dynamic measurements read on a single Hot-Tier tick for one battery.
#[derive(Debug, Default)]
struct RawBatterySample {
    status: BatteryStatus,
    present: bool,
    capacity_raw: Option<u64>,
    voltage_now_uv: Option<u64>,
    current_now_ua: Option<i64>,
    power_now_uw: Option<i64>,
    charge_now_uah: Option<u64>,
    energy_now_uwh: Option<u64>,
}

/// Stateful read-only battery, AC mains, and power-profile telemetry collector.
#[derive(Debug)]
pub struct PowerCollector {
    sys_root: PathBuf,
    topology_discovered: bool,
    mains: Vec<MainsEntry>,
    batteries: Vec<BatteryEntry>,
    cached_ac_online: Option<bool>,
    ac_refreshed_at: Option<Instant>,
    last_bat_statuses: Vec<BatteryStatus>,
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
            topology_discovered: false,
            mains: Vec::new(),
            batteries: Vec::new(),
            cached_ac_online: None,
            ac_refreshed_at: None,
            last_bat_statuses: Vec::new(),
            cached_profile: None,
            cached_graphics_mode: None,
            cached_dgpu_power: None,
            cached_charge_thresholds: None,
        }
    }

    /// Rescans `<sys_root>/class/power_supply/*`, reopening persistent descriptors and
    /// refreshing cached static battery attributes.
    pub fn rescan_topology(&mut self) {
        self.mains.clear();
        self.batteries.clear();
        self.cached_ac_online = None;
        self.ac_refreshed_at = None;
        self.last_bat_statuses.clear();
        self.topology_discovered = true;

        let psy_root = self.sys_root.join("class").join("power_supply");
        let Ok(read_dir) = fs::read_dir(&psy_root) else {
            return;
        };

        let mut entries: Vec<(String, PathBuf)> = read_dir
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                if !path.is_dir() {
                    return None;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                Some((name, path))
            })
            .collect();

        entries.sort_by(|a, b| a.0.cmp(&b.0));

        let mut type_buf = [0_u8; 64];
        let mut scope_buf = [0_u8; 64];
        let mut usb_pd_mains_candidates: Vec<PathBuf> = Vec::new();

        for (name, dir) in entries {
            let Some(supply_type) = read_sysfs_trimmed(dir.join("type"), &mut type_buf) else {
                continue;
            };
            let scope = read_sysfs_trimmed(dir.join("scope"), &mut scope_buf);

            match classify_power_supply(&name, supply_type, scope) {
                SupplyKind::Mains => {
                    if let Some(online) = open_persistent_if_present(&dir.join("online")) {
                        self.mains.push(MainsEntry { online });
                    }
                }
                SupplyKind::SystemBattery => {
                    let static_info = read_battery_static_info(&dir);
                    let initial_present =
                        read_sysfs_u64(dir.join("present")).is_none_or(|v| v != 0);
                    self.batteries.push(BatteryEntry {
                        name,
                        dir: dir.clone(),
                        was_present: initial_present,
                        static_info,
                        status: open_persistent_if_present(&dir.join("status")),
                        present: open_persistent_if_present(&dir.join("present")),
                        capacity: open_persistent_if_present(&dir.join("capacity")),
                        voltage_now: open_persistent_if_present(&dir.join("voltage_now")),
                        current_now: open_persistent_if_present(&dir.join("current_now")),
                        power_now: open_persistent_if_present(&dir.join("power_now")),
                        charge_now: open_persistent_if_present(&dir.join("charge_now")),
                        energy_now: open_persistent_if_present(&dir.join("energy_now")),
                    });
                }
                SupplyKind::Ignored => {
                    if is_system_usb_pd_charger(&name, supply_type, scope) {
                        usb_pd_mains_candidates.push(dir);
                    }
                }
            }
        }

        // On USB-C-only laptops/Chromebooks/ARM64 boards without a legacy ACPI `Mains` node
        // (e.g. `cros-usbpd-charger`, `qcom-smbchg`), fall back to system-scoped USB-PD chargers.
        if self.mains.is_empty() {
            for dir in usb_pd_mains_candidates {
                if let Some(online) = open_persistent_if_present(&dir.join("online")) {
                    self.mains.push(MainsEntry { online });
                }
            }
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
        self.poll_fast(true)
    }

    /// Hot-Tier power poll with optional ACPI `AC/online` throttling.
    ///
    /// When `force_ac_refresh` is `false`, `Mains/online` (which executes an ~160 µs ACPI EC
    /// `_PSR` read on laptops) is refreshed on the first poll, immediately whenever any battery's
    /// charging status changes, or every `AC_REFRESH_INTERVAL` (5 s).
    pub fn poll_fast(&mut self, force_ac_refresh: bool) -> PowerSnapshot {
        if !self.topology_discovered {
            self.rescan_topology();
        }

        let now = Instant::now();
        let mut buf = [0_u8; 64];

        let mut batteries = Vec::with_capacity(self.batteries.len());
        let fallback_thresholds = self.cached_charge_thresholds;
        let mut status_changed = self.last_bat_statuses.len() != self.batteries.len();

        for (idx, entry) in self.batteries.iter_mut().enumerate() {
            let mut sample = poll_battery_entry(entry, &mut buf);
            // If a removable battery bay transitioned from absent to present (e.g. ThinkPad BAT1
            // snapped in after boot), reload static metadata and open newly populated sysfs nodes.
            if sample.present && !entry.was_present {
                reopen_battery_entry_after_insert(entry);
                sample = poll_battery_entry(entry, &mut buf);
            } else if force_ac_refresh && sample.present {
                // Refresh mutable firmware charge thresholds when detail/Power views are open.
                refresh_battery_thresholds(&entry.dir, &mut entry.static_info);
            }
            entry.was_present = sample.present;

            let bat_snap = compute_battery_snapshot(
                &entry.name,
                &entry.static_info,
                &sample,
                fallback_thresholds,
            );
            if !status_changed
                && self
                    .last_bat_statuses
                    .get(idx)
                    .is_some_and(|&prev| prev != bat_snap.status)
            {
                status_changed = true;
            }
            batteries.push(bat_snap);
        }

        if status_changed {
            self.last_bat_statuses.clear();
            self.last_bat_statuses
                .extend(batteries.iter().map(|b| b.status));
        }

        let ac_due = force_ac_refresh
            || status_changed
            || self
                .ac_refreshed_at
                .is_none_or(|t| now.saturating_duration_since(t) >= AC_REFRESH_INTERVAL);

        let ac_online = if self.mains.is_empty() {
            None
        } else if ac_due {
            let fresh = poll_mains_online(&mut self.mains, &mut buf);
            self.cached_ac_online = fresh;
            self.ac_refreshed_at = Some(now);
            fresh
        } else {
            self.cached_ac_online
        };

        let mut snap = PowerSnapshot {
            ac_online,
            batteries,
            ..Default::default()
        };
        self.sync_cached_profiles(&mut snap);
        // Mirror per-battery sysfs thresholds into `PowerSnapshot.charge_thresholds` when no
        // daemon-provided thresholds exist (non-System76 ThinkPad/Framework/ASUS/Dell laptops).
        if snap.charge_thresholds.is_none()
            && let Some(pair) = snap.batteries.iter().find_map(|b| {
                if !b.present {
                    return None;
                }
                match (b.charge_start_threshold, b.charge_end_threshold) {
                    (Some(start), Some(end)) => Some((start, end)),
                    _ => None,
                }
            })
        {
            snap.charge_thresholds = Some(pair);
        }
        snap
    }

    /// Queries `com.system76.PowerDaemon` (with fallback to `org.freedesktop.UPower.PowerProfiles`
    /// and legacy `net.hadess.PowerProfiles`) for active power profile, graphics mode, dGPU power
    /// status, and optional charge thresholds.
    #[cfg(feature = "dbus")]
    pub async fn refresh_profiles_dbus(
        &mut self,
        conn: &zbus::Connection,
    ) -> Result<(), crate::TelemetryError> {
        let mut any_success = false;
        let mut last_err: Option<zbus::Error> = None;

        let mut s76_profile: Option<PowerProfile> = None;
        let mut s76_available = true;

        // 1. Primary: com.system76.PowerDaemon
        match call_s76_string(conn, "GetProfile").await {
            Ok(raw) => {
                any_success = true;
                s76_profile = parse_non_empty_profile(&raw);
            }
            Err(err) => {
                if is_service_unavailable(&err) {
                    s76_available = false;
                }
                last_err = Some(err);
            }
        }

        if s76_available {
            match call_s76_string(conn, "GetGraphics").await {
                Ok(raw) => {
                    any_success = true;
                    if let Some(mode) = parse_non_empty_graphics(&raw) {
                        self.cached_graphics_mode = Some(mode);
                    }
                }
                Err(err) => {
                    if is_service_unavailable(&err) {
                        s76_available = false;
                    }
                    last_err = Some(err);
                }
            }
        }

        if s76_available {
            match call_s76_bool(conn, "GetGraphicsPower").await {
                Ok(enabled) => {
                    any_success = true;
                    self.cached_dgpu_power = Some(enabled);
                }
                Err(err) => {
                    if is_service_unavailable(&err) {
                        s76_available = false;
                    }
                    last_err = Some(err);
                }
            }
        }

        if s76_available {
            // Firmware without charge threshold support (such as Bonobo WS) returns a D-Bus
            // error for GetChargeThresholds; handle gracefully as `None`.
            match call_s76_charge_thresholds(conn).await {
                Ok((start, end)) if start <= 100 && end <= 100 => {
                    any_success = true;
                    self.cached_charge_thresholds = Some((start, end));
                }
                Ok(_) | Err(_) => {
                    self.cached_charge_thresholds = None;
                }
            }
        }

        // 2. Fallback: org.freedesktop.UPower.PowerProfiles -> net.hadess.PowerProfiles
        if let Some(profile) = s76_profile {
            self.cached_profile = Some(profile);
        } else {
            match query_upower_active_profile(conn).await {
                Ok(Some(profile)) => {
                    any_success = true;
                    self.cached_profile = Some(profile);
                }
                Ok(None) => {
                    any_success = true;
                }
                Err(err) => {
                    last_err = Some(err);
                }
            }
        }

        if any_success {
            Ok(())
        } else if let Some(err) = last_err {
            Err(crate::TelemetryError::Dbus(err))
        } else {
            Err(crate::TelemetryError::Unavailable(
                "no power profile D-Bus service available",
            ))
        }
    }
}

/// Classifies a `power_supply` entry by `name`, `type`, and optional `scope`.
///
/// Entries explicitly scoped to a peripheral or connected device (`scope == "Device"`,
/// such as USB-C UCSI ports or Bluetooth/HID peripheral batteries) or matching known
/// wireless peripheral prefixes are ignored.
fn classify_power_supply(name: &str, supply_type: &str, scope: Option<&str>) -> SupplyKind {
    if let Some(scope_val) = scope {
        let trimmed = scope_val.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("System") {
            return SupplyKind::Ignored;
        }
    }

    if is_known_peripheral_battery_name(name) {
        return SupplyKind::Ignored;
    }

    match supply_type.trim() {
        "Mains" => SupplyKind::Mains,
        "Battery" => SupplyKind::SystemBattery,
        _ => SupplyKind::Ignored,
    }
}

fn is_known_peripheral_battery_name(name: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "hidpp_battery",
        "hid-",
        "wacom_battery",
        "ps-controller",
        "sony_controller",
        "nintendo_switch_controller",
    ];
    let lower = name.to_ascii_lowercase();
    PREFIXES.iter().any(|p| lower.starts_with(p))
}

fn is_system_usb_pd_charger(name: &str, supply_type: &str, scope: Option<&str>) -> bool {
    if let Some(scope_val) = scope {
        let trimmed = scope_val.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("System") {
            return false;
        }
    }
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("ucsi-source-psy") || lower.starts_with("ucsi_source_psy") {
        return false;
    }
    matches!(
        supply_type.trim(),
        "USB" | "USB_PD" | "USB_PD_DRP" | "USB_DCP" | "USB_CDP"
    )
}

/// Opens a [`PersistentFile`] eagerly if `path` exists; returns `None` on `NotFound` or
/// `PermissionDenied` so absent/restricted sysfs attributes incur zero per-tick syscalls.
fn open_persistent_if_present(path: &Path) -> Option<PersistentFile> {
    match PersistentFile::open(path) {
        Ok(pf) => Some(pf),
        Err(err)
            if matches!(
                err.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
            ) =>
        {
            None
        }
        Err(_) => Some(PersistentFile::new_lazy(path)),
    }
}

fn reopen_battery_entry_after_insert(entry: &mut BatteryEntry) {
    entry.static_info = read_battery_static_info(&entry.dir);
    if entry.status.is_none() {
        entry.status = open_persistent_if_present(&entry.dir.join("status"));
    }
    if entry.capacity.is_none() {
        entry.capacity = open_persistent_if_present(&entry.dir.join("capacity"));
    }
    if entry.voltage_now.is_none() {
        entry.voltage_now = open_persistent_if_present(&entry.dir.join("voltage_now"));
    }
    if entry.current_now.is_none() {
        entry.current_now = open_persistent_if_present(&entry.dir.join("current_now"));
    }
    if entry.power_now.is_none() {
        entry.power_now = open_persistent_if_present(&entry.dir.join("power_now"));
    }
    if entry.charge_now.is_none() {
        entry.charge_now = open_persistent_if_present(&entry.dir.join("charge_now"));
    }
    if entry.energy_now.is_none() {
        entry.energy_now = open_persistent_if_present(&entry.dir.join("energy_now"));
    }
}

fn refresh_battery_thresholds(dir: &Path, static_info: &mut BatteryStaticInfo) {
    static_info.charge_start_threshold = read_threshold_percent(&[
        &dir.join("charge_control_start_threshold"),
        &dir.join("charge_start_threshold"),
    ]);
    static_info.charge_end_threshold = read_threshold_percent(&[
        &dir.join("charge_control_end_threshold"),
        &dir.join("charge_end_threshold"),
        &dir.join("charge_stop_threshold"),
    ]);
}

/// Reads static battery attributes once during topology discovery.
fn read_battery_static_info(dir: &Path) -> BatteryStaticInfo {
    let mut str_buf = [0_u8; 128];

    let manufacturer = read_non_empty_sysfs_string(&dir.join("manufacturer"), &mut str_buf);
    let model_name = read_non_empty_sysfs_string(&dir.join("model_name"), &mut str_buf);
    let technology = read_non_empty_sysfs_string(&dir.join("technology"), &mut str_buf);

    let cycle_count = read_sysfs_i64(dir.join("cycle_count")).and_then(|v| u32::try_from(v).ok());

    let charge_start_threshold = read_threshold_percent(&[
        &dir.join("charge_control_start_threshold"),
        &dir.join("charge_start_threshold"),
    ]);
    let charge_end_threshold = read_threshold_percent(&[
        &dir.join("charge_control_end_threshold"),
        &dir.join("charge_end_threshold"),
        &dir.join("charge_stop_threshold"),
    ]);

    BatteryStaticInfo {
        charge_full_uah: read_sysfs_u64(dir.join("charge_full")),
        charge_full_design_uah: read_sysfs_u64(dir.join("charge_full_design")),
        energy_full_uwh: read_sysfs_u64(dir.join("energy_full")),
        energy_full_design_uwh: read_sysfs_u64(dir.join("energy_full_design")),
        voltage_min_design_uv: read_sysfs_u64(dir.join("voltage_min_design")),
        cycle_count,
        manufacturer,
        model_name,
        technology,
        charge_start_threshold,
        charge_end_threshold,
    }
}

fn read_non_empty_sysfs_string(path: &Path, buf: &mut [u8]) -> Option<String> {
    read_sysfs_trimmed(path, buf)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn read_threshold_percent(candidates: &[&Path]) -> Option<u8> {
    candidates
        .iter()
        .find_map(read_sysfs_u64)
        .and_then(|v| u8::try_from(v).ok())
        .filter(|&pct| pct <= 100)
}

fn poll_mains_online(mains: &mut [MainsEntry], buf: &mut [u8; 64]) -> Option<bool> {
    let mut saw_any = false;
    for entry in mains {
        let Ok(bytes) = entry.online.read_single_into(buf) else {
            continue;
        };
        let Some(val) = parse_u64_ascii(bytes) else {
            continue;
        };
        saw_any = true;
        if val != 0 {
            return Some(true);
        }
    }
    saw_any.then_some(false)
}

fn poll_battery_entry(entry: &mut BatteryEntry, buf: &mut [u8; 64]) -> RawBatterySample {
    let explicit_present = entry
        .present
        .as_mut()
        .map(|pf| pf.read_single_into(buf).ok().and_then(parse_u64_ascii));

    if matches!(explicit_present, Some(Some(0) | None)) {
        return RawBatterySample {
            present: false,
            ..Default::default()
        };
    }

    let status = read_pf_str(&mut entry.status, buf)
        .map_or(BatteryStatus::Unknown, BatteryStatus::parse_sysfs);
    let capacity_raw = read_pf_u64(&mut entry.capacity, buf);
    let voltage_now_uv = read_pf_u64(&mut entry.voltage_now, buf);
    let current_now_ua = read_pf_i64(&mut entry.current_now, buf);
    let power_now_uw = read_pf_i64(&mut entry.power_now, buf);
    let charge_now_uah = read_pf_u64(&mut entry.charge_now, buf);
    let energy_now_uwh = read_pf_u64(&mut entry.energy_now, buf);

    let present = match explicit_present {
        Some(Some(_)) => true,
        Some(None) => false,
        None => {
            status != BatteryStatus::Unknown
                || capacity_raw.is_some()
                || voltage_now_uv.is_some()
                || charge_now_uah.is_some()
                || energy_now_uwh.is_some()
        }
    };

    RawBatterySample {
        status,
        present,
        capacity_raw,
        voltage_now_uv,
        current_now_ua,
        power_now_uw,
        charge_now_uah,
        energy_now_uwh,
    }
}

fn read_pf_u64(pf: &mut Option<PersistentFile>, buf: &mut [u8; 64]) -> Option<u64> {
    let bytes = pf.as_mut()?.read_single_into(buf).ok()?;
    parse_u64_ascii(bytes)
}

fn read_pf_i64(pf: &mut Option<PersistentFile>, buf: &mut [u8; 64]) -> Option<i64> {
    let bytes = pf.as_mut()?.read_single_into(buf).ok()?;
    parse_i64_ascii(bytes)
}

fn read_pf_str<'a>(pf: &mut Option<PersistentFile>, buf: &'a mut [u8; 64]) -> Option<&'a str> {
    let bytes = pf.as_mut()?.read_single_into(buf).ok()?;
    std::str::from_utf8(trim_ascii(bytes)).ok()
}

/// Computes a complete [`BatterySnapshot`] from static sysfs metadata and a raw Hot-Tier sample,
/// applying `voltage * current` and `charge * voltage` fallbacks when `power_now`/`energy_*`
/// attributes are absent.
#[allow(clippy::too_many_lines)]
fn compute_battery_snapshot(
    name: &str,
    static_info: &BatteryStaticInfo,
    sample: &RawBatterySample,
    fallback_thresholds: Option<(u8, u8)>,
) -> BatterySnapshot {
    let charge_start_threshold = static_info
        .charge_start_threshold
        .or_else(|| fallback_thresholds.map(|(start, _)| start));
    let charge_end_threshold = static_info
        .charge_end_threshold
        .or_else(|| fallback_thresholds.map(|(_, end)| end));

    if !sample.present {
        return BatterySnapshot {
            name: name.to_owned(),
            status: BatteryStatus::Unknown,
            present: false,
            cycle_count: static_info.cycle_count,
            manufacturer: static_info.manufacturer.clone(),
            model_name: static_info.model_name.clone(),
            technology: static_info.technology.clone(),
            charge_start_threshold,
            charge_end_threshold,
            ..Default::default()
        };
    }

    // Instantaneous power uses live `voltage_now` (fallback `voltage_min_design`), while
    // `charge_* -> Wh` capacities prefer nominal `voltage_min_design` (matching UPower) so
    // full/design Wh values do not drift ~20-25% as Li-ion terminal voltage sags during discharge.
    let power_voltage_uv = sample
        .voltage_now_uv
        .filter(|&v| v > 0)
        .or_else(|| static_info.voltage_min_design_uv.filter(|&v| v > 0));
    let energy_voltage_uv = static_info
        .voltage_min_design_uv
        .filter(|&v| v > 0)
        .or_else(|| sample.voltage_now_uv.filter(|&v| v > 0));

    let power_watts_f64 = compute_power_watts(sample, power_voltage_uv);
    let energy_now_wh_f64 = compute_energy_wh(
        sample.energy_now_uwh,
        sample.charge_now_uah,
        energy_voltage_uv,
    );
    let energy_full_wh_f64 = compute_energy_wh(
        static_info.energy_full_uwh,
        static_info.charge_full_uah,
        energy_voltage_uv,
    );
    let energy_full_design_wh_f64 = compute_energy_wh(
        static_info.energy_full_design_uwh,
        static_info.charge_full_design_uah,
        energy_voltage_uv,
    );

    let health_percent = compute_ratio_percent(
        static_info.energy_full_uwh,
        static_info.energy_full_design_uwh,
    )
    .or_else(|| {
        compute_ratio_percent(
            static_info.charge_full_uah,
            static_info.charge_full_design_uah,
        )
    });

    let capacity_percent =
        compute_capacity_percent(sample, static_info, energy_now_wh_f64, energy_full_wh_f64);

    let time_to_empty_secs = (sample.status == BatteryStatus::Discharging)
        .then(|| {
            estimate_time_to_empty_secs(
                energy_now_wh_f64,
                power_watts_f64,
                sample.charge_now_uah,
                sample.current_now_ua,
            )
        })
        .flatten();

    let time_to_full_secs = (sample.status == BatteryStatus::Charging)
        .then(|| {
            estimate_time_to_full_secs(
                energy_now_wh_f64,
                energy_full_wh_f64,
                power_watts_f64,
                sample.charge_now_uah,
                static_info.charge_full_uah,
                sample.current_now_ua,
            )
        })
        .flatten();

    BatterySnapshot {
        name: name.to_owned(),
        status: sample.status,
        present: true,
        capacity_percent,
        power_watts: power_watts_f64.map(f64_to_f32),
        energy_now_wh: energy_now_wh_f64.map(f64_to_f32),
        energy_full_wh: energy_full_wh_f64.map(f64_to_f32),
        energy_full_design_wh: energy_full_design_wh_f64.map(f64_to_f32),
        health_percent,
        voltage_volts: sample.voltage_now_uv.map(micro_u64_to_f32),
        current_amps: sample
            .current_now_ua
            .map(|ua| micro_u64_to_f32(ua.unsigned_abs())),
        cycle_count: static_info.cycle_count,
        time_to_empty_secs,
        time_to_full_secs,
        manufacturer: static_info.manufacturer.clone(),
        model_name: static_info.model_name.clone(),
        technology: static_info.technology.clone(),
        charge_start_threshold,
        charge_end_threshold,
    }
}

/// Computes power draw/charge in Watts: prefers `power_now` (µW / `1e6`), else falls back
/// to `(voltage_ref * |current_now|) / 1e12`.
fn compute_power_watts(sample: &RawBatterySample, voltage_ref_uv: Option<u64>) -> Option<f64> {
    if let Some(power_uw) = sample.power_now_uw {
        return Some(micro_u64_to_f64(power_uw.unsigned_abs()));
    }
    let current_ua = sample.current_now_ua?.unsigned_abs();
    if let Some(v_uv) = voltage_ref_uv {
        Some(pico_product_to_f64(v_uv, current_ua))
    } else if current_ua == 0 && sample.voltage_now_uv == Some(0) {
        Some(0.0)
    } else {
        None
    }
}

/// Computes energy in Wh: prefers native `energy_*` (µWh / `1e6`), else falls back
/// to `(charge_* * voltage_ref) / 1e12`.
fn compute_energy_wh(
    energy_uwh: Option<u64>,
    charge_uah: Option<u64>,
    voltage_ref_uv: Option<u64>,
) -> Option<f64> {
    if let Some(uwh) = energy_uwh {
        return Some(micro_u64_to_f64(uwh));
    }
    let charge = charge_uah?;
    let voltage = voltage_ref_uv?;
    Some(pico_product_to_f64(charge, voltage))
}

/// Computes state-of-charge percentage `[0.0, 100.0]`: prefers sysfs `capacity`, then
/// `energy_now / energy_full`, then `charge_now / charge_full`.
fn compute_capacity_percent(
    sample: &RawBatterySample,
    static_info: &BatteryStaticInfo,
    energy_now_wh: Option<f64>,
    energy_full_wh: Option<f64>,
) -> Option<f32> {
    if let Some(raw) = sample.capacity_raw {
        #[allow(clippy::cast_precision_loss)]
        return Some(f64_to_f32((raw as f64).clamp(0.0, 100.0)));
    }
    if let (Some(now), Some(full)) = (energy_now_wh, energy_full_wh)
        && full > 0.0
    {
        return Some(f64_to_f32(((now / full) * 100.0).clamp(0.0, 100.0)));
    }
    compute_ratio_percent(sample.charge_now_uah, static_info.charge_full_uah)
        .map(|pct| pct.clamp(0.0, 100.0))
}

fn estimate_time_to_empty_secs(
    energy_now_wh: Option<f64>,
    power_watts: Option<f64>,
    charge_now_uah: Option<u64>,
    current_now_ua: Option<i64>,
) -> Option<u64> {
    if let (Some(en_wh), Some(pw)) = (energy_now_wh, power_watts) {
        return (pw > MIN_POWER_WATTS_FOR_ETA)
            .then(|| hours_to_secs(en_wh / pw))
            .flatten();
    }
    if power_watts.is_some() {
        return None;
    }
    let ch_uah = charge_now_uah?;
    let cur_ua = current_now_ua?.unsigned_abs();
    if cur_ua == 0 {
        return None;
    }
    #[allow(clippy::cast_precision_loss)]
    hours_to_secs(ch_uah as f64 / cur_ua as f64)
}

fn estimate_time_to_full_secs(
    energy_now_wh: Option<f64>,
    energy_full_wh: Option<f64>,
    power_watts: Option<f64>,
    charge_now_uah: Option<u64>,
    charge_full_uah: Option<u64>,
    current_now_ua: Option<i64>,
) -> Option<u64> {
    if let (Some(en_now), Some(en_full), Some(pw)) = (energy_now_wh, energy_full_wh, power_watts) {
        if pw <= MIN_POWER_WATTS_FOR_ETA {
            return None;
        }
        let remaining_wh = (en_full - en_now).max(0.0);
        return hours_to_secs(remaining_wh / pw);
    }
    if power_watts.is_some() {
        return None;
    }
    let ch_now = charge_now_uah?;
    let ch_full = charge_full_uah?;
    let cur_ua = current_now_ua?.unsigned_abs();
    if cur_ua == 0 {
        return None;
    }
    let remaining_uah = ch_full.saturating_sub(ch_now);
    #[allow(clippy::cast_precision_loss)]
    hours_to_secs(remaining_uah as f64 / cur_ua as f64)
}

fn hours_to_secs(hours: f64) -> Option<u64> {
    if !hours.is_finite() || hours < 0.0 {
        return None;
    }
    let secs = (hours * SECS_PER_HOUR).round();
    if !secs.is_finite() || secs < 0.0 || secs > MAX_ETA_SECS {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some(secs as u64)
}

fn compute_ratio_percent(numerator: Option<u64>, denominator: Option<u64>) -> Option<f32> {
    let num = numerator?;
    let den = denominator?;
    if den == 0 {
        return None;
    }
    #[allow(clippy::cast_precision_loss)]
    let pct = (num as f64 / den as f64) * 100.0;
    pct.is_finite().then(|| f64_to_f32(pct))
}

fn micro_u64_to_f64(raw: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        raw as f64 / MICRO_SCALE
    }
}

fn micro_u64_to_f32(raw: u64) -> f32 {
    f64_to_f32(micro_u64_to_f64(raw))
}

fn pico_product_to_f64(lhs: u64, rhs: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        (lhs as f64 * rhs as f64) / PICO_SCALE
    }
}

fn f64_to_f32(val: f64) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    {
        val as f32
    }
}

#[cfg(feature = "dbus")]
fn parse_non_empty_profile(raw: &str) -> Option<PowerProfile> {
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| PowerProfile::parse(trimmed))
}

#[cfg(feature = "dbus")]
fn parse_non_empty_graphics(raw: &str) -> Option<GraphicsMode> {
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| GraphicsMode::parse(trimmed))
}

#[cfg(feature = "dbus")]
fn is_service_unavailable(err: &zbus::Error) -> bool {
    matches!(
        err,
        zbus::Error::FDO(fdo_err)
            if matches!(
                fdo_err.as_ref(),
                zbus::fdo::Error::ServiceUnknown(_)
                    | zbus::fdo::Error::NameHasNoOwner(_)
                    | zbus::fdo::Error::AccessDenied(_)
            )
    ) || matches!(
        err,
        zbus::Error::MethodError(name, _, _)
            if matches!(
                name.as_str(),
                "org.freedesktop.DBus.Error.ServiceUnknown"
                    | "org.freedesktop.DBus.Error.NameHasNoOwner"
                    | "org.freedesktop.DBus.Error.AccessDenied"
            )
    )
}

#[cfg(feature = "dbus")]
async fn call_s76_string(conn: &zbus::Connection, method: &str) -> Result<String, zbus::Error> {
    let reply = conn
        .call_method(
            Some(S76_POWER_DEST),
            S76_POWER_PATH,
            Some(S76_POWER_IFACE),
            method,
            &(),
        )
        .await?;
    reply.body().deserialize::<String>()
}

#[cfg(feature = "dbus")]
async fn call_s76_bool(conn: &zbus::Connection, method: &str) -> Result<bool, zbus::Error> {
    let reply = conn
        .call_method(
            Some(S76_POWER_DEST),
            S76_POWER_PATH,
            Some(S76_POWER_IFACE),
            method,
            &(),
        )
        .await?;
    reply.body().deserialize::<bool>()
}

#[cfg(feature = "dbus")]
async fn call_s76_charge_thresholds(conn: &zbus::Connection) -> Result<(u8, u8), zbus::Error> {
    let reply = conn
        .call_method(
            Some(S76_POWER_DEST),
            S76_POWER_PATH,
            Some(S76_POWER_IFACE),
            "GetChargeThresholds",
            &(),
        )
        .await?;
    reply.body().deserialize::<(u8, u8)>()
}

#[cfg(feature = "dbus")]
async fn query_upower_active_profile(
    conn: &zbus::Connection,
) -> Result<Option<PowerProfile>, zbus::Error> {
    match read_active_profile_property(
        conn,
        UPOWER_PROFILES_DEST,
        UPOWER_PROFILES_PATH,
        UPOWER_PROFILES_IFACE,
    )
    .await
    {
        Ok(raw) => Ok(parse_non_empty_profile(&raw)),
        Err(primary_err) => match read_active_profile_property(
            conn,
            HADESS_PROFILES_DEST,
            HADESS_PROFILES_PATH,
            HADESS_PROFILES_IFACE,
        )
        .await
        {
            Ok(raw) => Ok(parse_non_empty_profile(&raw)),
            Err(_) => Err(primary_err),
        },
    }
}

#[cfg(feature = "dbus")]
async fn read_active_profile_property(
    conn: &zbus::Connection,
    dest: &'static str,
    path: &'static str,
    iface: &'static str,
) -> Result<String, zbus::Error> {
    let reply = conn
        .call_method(
            Some(dest),
            path,
            Some(DBUS_PROPERTIES_IFACE),
            "Get",
            &(iface, "ActiveProfile"),
        )
        .await?;
    let variant: zbus::OwnedVariant = reply.body().deserialize()?;
    String::try_from(variant)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;
    use std::path::Path;

    use super::*;

    fn write_attr(dir: &Path, name: &str, value: &str) {
        fs::create_dir_all(dir).expect("create supply dir");
        let path = dir.join(name);
        let mut f = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .expect("open attr");
        f.write_all(value.as_bytes()).expect("write attr");
        f.flush().expect("flush attr");
    }

    fn assert_approx(actual: Option<f32>, expected: f32, tol: f32, label: &str) {
        let got = actual.unwrap_or_else(|| panic!("{label}: expected Some({expected}), got None"));
        assert!(
            (got - expected).abs() <= tol,
            "{label}: expected {expected} ± {tol}, got {got}"
        );
    }

    #[test]
    fn bat0_charge_only_fallback_math_and_persistent_updates() {
        let root = tempfile::tempdir().expect("tempdir");
        let psy = root.path().join("class/power_supply");

        // Mains AC adapter
        let ac = psy.join("AC");
        write_attr(&ac, "type", "Mains\n");
        write_attr(&ac, "online", "0\n");

        // Bonobo WS style BAT0: charge_*/current_now/voltage_now ONLY (NO power_now or energy_*)
        let bat = psy.join("BAT0");
        write_attr(&bat, "type", "Battery\n");
        write_attr(&bat, "present", "1\n");
        write_attr(&bat, "status", "Discharging\n");
        write_attr(&bat, "capacity", "82\n");
        write_attr(&bat, "charge_now", "4719100\n");
        write_attr(&bat, "charge_full", "5755000\n");
        write_attr(&bat, "charge_full_design", "6280000\n");
        // Negative current_now while discharging must use unsigned magnitude
        write_attr(&bat, "current_now", "-1500000\n");
        write_attr(&bat, "voltage_now", "16000000\n");
        write_attr(&bat, "voltage_min_design", "15200000\n");
        write_attr(&bat, "cycle_count", "0\n");
        write_attr(&bat, "manufacturer", "Notebook\n");
        write_attr(&bat, "model_name", "BAT\n");
        write_attr(&bat, "technology", "Li-ion\n");

        let mut collector = PowerCollector::with_sys_root(root.path());
        let snap = collector.poll();

        assert_eq!(snap.ac_online, Some(false));
        assert_eq!(snap.batteries.len(), 1);

        let b = &snap.batteries[0];
        assert_eq!(b.name, "BAT0");
        assert!(b.present);
        assert_eq!(b.status, BatteryStatus::Discharging);
        assert_approx(b.capacity_percent, 82.0, 1e-4, "capacity");
        assert_approx(b.voltage_volts, 16.0, 1e-4, "voltage_volts");
        assert_approx(b.current_amps, 1.5, 1e-4, "current_amps");

        // (16_000_000 * 1_500_000) / 1e12 = 24.0 W (live voltage_now * |current_now|)
        assert_approx(b.power_watts, 24.0, 1e-4, "power_watts");
        // Charge -> Wh uses nominal voltage_min_design (15.2 V, matching UPower) to avoid ~25% Wh drift:
        // (4_719_100 * 15_200_000) / 1e12 = 71.73032 Wh
        assert_approx(b.energy_now_wh, 71.73032, 1e-3, "energy_now_wh");
        // (5_755_000 * 15_200_000) / 1e12 = 87.476 Wh
        assert_approx(b.energy_full_wh, 87.476, 1e-3, "energy_full_wh");
        // (6_280_000 * 15_200_000) / 1e12 = 95.456 Wh
        assert_approx(
            b.energy_full_design_wh,
            95.456,
            1e-3,
            "energy_full_design_wh",
        );
        // 5_755_000 / 6_280_000 * 100 = 91.64013 %
        assert_approx(b.health_percent, 91.64013, 1e-3, "health_percent");

        // 71.73032 / 24.0 * 3600 = 10759.548 -> 10760 s
        assert_eq!(b.time_to_empty_secs, Some(10_760));
        assert_eq!(b.time_to_full_secs, None);
        assert_eq!(b.cycle_count, Some(0));
        assert_eq!(b.manufacturer.as_deref(), Some("Notebook"));
        assert_eq!(b.model_name.as_deref(), Some("BAT"));
        assert_eq!(b.technology.as_deref(), Some("Li-ion"));

        // Mutate dynamic files in place to verify PersistentFile pread64 offset-0 refresh.
        write_attr(&ac, "online", "1\n");
        write_attr(&bat, "status", "Full\n");
        write_attr(&bat, "capacity", "100\n");
        write_attr(&bat, "charge_now", "5755000\n");
        write_attr(&bat, "current_now", "0\n");
        write_attr(&bat, "voltage_now", "16662000\n");

        let snap2 = collector.poll();
        assert_eq!(snap2.ac_online, Some(true));
        let b2 = &snap2.batteries[0];
        assert_eq!(b2.status, BatteryStatus::Full);
        assert_approx(b2.capacity_percent, 100.0, 1e-4, "capacity full");
        assert_approx(b2.power_watts, 0.0, 1e-5, "power full");
        // Uses nominal voltage_min_design (15.2 V) so Wh stays stable across voltage swings:
        // (5_755_000 * 15_200_000) / 1e12 = 87.476 Wh (matching energy_full_wh).
        assert_approx(b2.energy_now_wh, 87.476, 1e-3, "energy_now full");
        assert_eq!(b2.time_to_empty_secs, None);
        assert_eq!(b2.time_to_full_secs, None);
    }

    #[test]
    fn voltage_now_zero_falls_back_to_voltage_min_design() {
        let root = tempfile::tempdir().expect("tempdir");
        let bat = root.path().join("class/power_supply/BAT0");
        write_attr(&bat, "type", "Battery\n");
        write_attr(&bat, "present", "1\n");
        write_attr(&bat, "status", "Discharging\n");
        write_attr(&bat, "capacity", "60\n");
        write_attr(&bat, "charge_now", "3000000\n");
        write_attr(&bat, "charge_full", "5000000\n");
        write_attr(&bat, "charge_full_design", "6000000\n");
        write_attr(&bat, "current_now", "1000000\n");
        write_attr(&bat, "voltage_now", "0\n");
        write_attr(&bat, "voltage_min_design", "15200000\n");

        let mut collector = PowerCollector::with_sys_root(root.path());
        let snap = collector.poll();
        assert_eq!(snap.batteries.len(), 1);
        let b = &snap.batteries[0];

        // Uses voltage_min_design (15.2 V) when voltage_now == 0.
        assert_approx(b.energy_now_wh, 45.6, 1e-3, "energy_now_wh fallback");
        assert_approx(b.energy_full_wh, 76.0, 1e-3, "energy_full_wh fallback");
        assert_approx(
            b.energy_full_design_wh,
            91.2,
            1e-3,
            "energy_full_design_wh fallback",
        );
        assert_approx(b.power_watts, 15.2, 1e-3, "power_watts fallback");
        // 45.6 Wh / 15.2 W = 3.0 h = 10800 s
        assert_eq!(b.time_to_empty_secs, Some(10_800));
        assert_eq!(b.time_to_full_secs, None);
    }

    #[test]
    fn native_energy_and_power_statuses_eta_health_and_thresholds() {
        let root = tempfile::tempdir().expect("tempdir");
        let bat = root.path().join("class/power_supply/BAT0");
        write_attr(&bat, "type", "Battery\n");
        write_attr(&bat, "present", "1\n");
        write_attr(&bat, "status", "Charging\n");
        write_attr(&bat, "capacity", "33\n");
        write_attr(&bat, "power_now", "50000000\n");
        write_attr(&bat, "energy_now", "25000000\n");
        write_attr(&bat, "energy_full", "75000000\n");
        write_attr(&bat, "energy_full_design", "80000000\n");
        write_attr(&bat, "voltage_now", "12400000\n");
        write_attr(&bat, "cycle_count", "42\n");
        write_attr(&bat, "charge_control_start_threshold", "40\n");
        write_attr(&bat, "charge_control_end_threshold", "80\n");

        let mut collector = PowerCollector::with_sys_root(root.path());

        // Charging: (75 - 25) / 50 = 1.0 h = 3600 s
        let snap_chg = collector.poll();
        let b = &snap_chg.batteries[0];
        assert_eq!(b.status, BatteryStatus::Charging);
        assert_approx(b.power_watts, 50.0, 1e-4, "native power_watts");
        assert_approx(b.energy_now_wh, 25.0, 1e-4, "native energy_now_wh");
        assert_approx(b.energy_full_wh, 75.0, 1e-4, "native energy_full_wh");
        assert_approx(
            b.energy_full_design_wh,
            80.0,
            1e-4,
            "native energy_full_design_wh",
        );
        assert_approx(b.health_percent, 93.75, 1e-4, "native health_percent");
        assert_eq!(b.time_to_full_secs, Some(3_600));
        assert_eq!(b.time_to_empty_secs, None);
        assert_eq!(b.cycle_count, Some(42));
        assert_eq!(b.charge_start_threshold, Some(40));
        assert_eq!(b.charge_end_threshold, Some(80));

        // Discharging: 25 / 50 = 0.5 h = 1800 s
        write_attr(&bat, "status", "Discharging\n");
        let snap_dis = collector.poll();
        assert_eq!(snap_dis.batteries[0].status, BatteryStatus::Discharging);
        assert_eq!(snap_dis.batteries[0].time_to_empty_secs, Some(1_800));
        assert_eq!(snap_dis.batteries[0].time_to_full_secs, None);

        // Discharging with zero power must not divide by zero
        write_attr(&bat, "power_now", "0\n");
        let snap_zero = collector.poll();
        assert_approx(snap_zero.batteries[0].power_watts, 0.0, 1e-5, "zero power");
        assert_eq!(snap_zero.batteries[0].time_to_empty_secs, None);
        assert_eq!(snap_zero.batteries[0].time_to_full_secs, None);

        // Not charging (threshold hold)
        write_attr(&bat, "status", "Not charging\n");
        write_attr(&bat, "power_now", "15000000\n");
        let snap_hold = collector.poll();
        assert_eq!(snap_hold.batteries[0].status, BatteryStatus::NotCharging);
        assert_eq!(snap_hold.batteries[0].time_to_empty_secs, None);
        assert_eq!(snap_hold.batteries[0].time_to_full_secs, None);

        // Full
        write_attr(&bat, "status", "Full\n");
        let snap_full = collector.poll();
        assert_eq!(snap_full.batteries[0].status, BatteryStatus::Full);
        assert_eq!(snap_full.batteries[0].time_to_empty_secs, None);
        assert_eq!(snap_full.batteries[0].time_to_full_secs, None);

        // Physically absent battery bay
        write_attr(&bat, "present", "0\n");
        let snap_absent = collector.poll();
        assert!(!snap_absent.batteries[0].present);
        assert_eq!(snap_absent.batteries[0].status, BatteryStatus::Unknown);
        assert_eq!(snap_absent.batteries[0].capacity_percent, None);
        assert_eq!(snap_absent.batteries[0].energy_now_wh, None);
    }

    #[test]
    fn desktop_no_battery_and_multi_mains_edge_cases() {
        // Case 1: Desktop with no /sys/class/power_supply directory at all.
        let empty_root = tempfile::tempdir().expect("tempdir");
        let mut empty_collector = PowerCollector::with_sys_root(empty_root.path());
        let empty_snap = empty_collector.poll();
        assert_eq!(empty_snap.ac_online, None);
        assert_eq!(empty_snap.batteries, Vec::new());

        // Case 2: Desktop with Mains adapter(s) and zero batteries.
        let root = tempfile::tempdir().expect("tempdir");
        let ac0 = root.path().join("class/power_supply/AC0");
        let ac1 = root.path().join("class/power_supply/AC1");
        write_attr(&ac0, "type", "Mains\n");
        write_attr(&ac0, "online", "0\n");
        write_attr(&ac1, "type", "Mains\n");
        write_attr(&ac1, "online", "1\n");

        let mut collector = PowerCollector::with_sys_root(root.path());
        let snap = collector.poll();
        assert_eq!(snap.ac_online, Some(true));
        assert_eq!(snap.batteries, Vec::new());

        // Both Mains offline -> ac_online = Some(false).
        write_attr(&ac1, "online", "0\n");
        let snap_off = collector.poll();
        assert_eq!(snap_off.ac_online, Some(false));
        assert_eq!(snap_off.batteries, Vec::new());
    }

    #[test]
    fn rescan_topology_discovers_hotplugged_supplies_and_negative_power_now() {
        let root = tempfile::tempdir().expect("tempdir");
        let mut collector = PowerCollector::with_sys_root(root.path());

        let initial = collector.poll();
        assert_eq!(initial.batteries, Vec::new());

        // Hotplug a battery reporting signed negative power_now while discharging.
        let bat = root.path().join("class/power_supply/BAT0");
        write_attr(&bat, "type", "Battery\n");
        write_attr(&bat, "present", "1\n");
        write_attr(&bat, "status", "Discharging\n");
        write_attr(&bat, "capacity", "105\n");
        write_attr(&bat, "power_now", "-20000000\n");
        write_attr(&bat, "energy_now", "40000000\n");
        write_attr(&bat, "energy_full", "40000000\n");

        collector.rescan_topology();
        collector.apply_profile_update(None, None, None, Some((45, 85)));

        let snap = collector.poll();
        assert_eq!(snap.batteries.len(), 1);
        let b = &snap.batteries[0];
        assert_approx(b.capacity_percent, 100.0, 1e-4, "clamped capacity");
        assert_approx(b.power_watts, 20.0, 1e-4, "abs power_now");
        // 40 Wh / 20 W = 2 h = 7200 s
        assert_eq!(b.time_to_empty_secs, Some(7_200));
        // Inherits cached D-Bus thresholds when sysfs thresholds are absent.
        assert_eq!(b.charge_start_threshold, Some(45));
        assert_eq!(b.charge_end_threshold, Some(85));

        // Trickle charging when energy_now >= energy_full -> 0s remaining.
        write_attr(&bat, "status", "Charging\n");
        let snap_trickle = collector.poll();
        assert_eq!(snap_trickle.batteries[0].time_to_full_secs, Some(0));
    }

    #[test]
    fn classify_power_supply_handles_types_and_scopes() {
        assert_eq!(
            classify_power_supply("AC", "Mains", None),
            SupplyKind::Mains
        );
        assert_eq!(
            classify_power_supply("ACAD", "Mains\n", Some("System\n")),
            SupplyKind::Mains
        );
        assert_eq!(
            classify_power_supply("BAT0", "Battery", None),
            SupplyKind::SystemBattery
        );
        assert_eq!(
            classify_power_supply("BAT1", "Battery", Some("system")),
            SupplyKind::SystemBattery
        );
        assert_eq!(
            classify_power_supply("BAT_DEV", "Battery", Some("Device")),
            SupplyKind::Ignored
        );
        assert_eq!(
            classify_power_supply("hidpp_battery_0", "Battery", None),
            SupplyKind::Ignored
        );
        assert_eq!(
            classify_power_supply("ucsi-source-psy", "USB", Some("Device")),
            SupplyKind::Ignored
        );
        assert_eq!(
            classify_power_supply("usb0", "USB", None),
            SupplyKind::Ignored
        );
        assert_eq!(
            classify_power_supply("ups0", "UPS", None),
            SupplyKind::Ignored
        );
    }

    #[test]
    fn filters_ucsi_and_device_scoped_peripheral_batteries() {
        let root = tempfile::tempdir().expect("tempdir");
        let psy = root.path().join("class/power_supply");

        // System AC Mains
        let ac = psy.join("AC");
        write_attr(&ac, "type", "Mains\n");
        write_attr(&ac, "online", "1\n");

        // System battery without scope file (standard ACPI BAT0)
        let bat0 = psy.join("BAT0");
        write_attr(&bat0, "type", "Battery\n");
        write_attr(&bat0, "present", "1\n");
        write_attr(&bat0, "status", "Full\n");
        write_attr(&bat0, "capacity", "100\n");

        // Secondary system battery with explicit System scope
        let bat1 = psy.join("BAT1");
        write_attr(&bat1, "type", "Battery\n");
        write_attr(&bat1, "scope", "System\n");
        write_attr(&bat1, "present", "1\n");
        write_attr(&bat1, "status", "Full\n");
        write_attr(&bat1, "capacity", "95\n");

        // USB-C UCSI power delivery source (must be ignored for BOTH batteries and ac_online)
        let ucsi1 = psy.join("ucsi-source-psy-USBC000:001");
        write_attr(&ucsi1, "type", "USB\n");
        write_attr(&ucsi1, "scope", "Device\n");
        write_attr(&ucsi1, "online", "1\n");
        write_attr(&ucsi1, "status", "Not charging\n");

        // Peripheral Bluetooth/HID mouse battery (type=Battery but scope=Device -> ignored)
        let hid_mouse = psy.join("hidpp_battery_0");
        write_attr(&hid_mouse, "type", "Battery\n");
        write_attr(&hid_mouse, "scope", "Device\n");
        write_attr(&hid_mouse, "present", "1\n");
        write_attr(&hid_mouse, "status", "Discharging\n");
        write_attr(&hid_mouse, "capacity", "45\n");

        // Peripheral game controller battery (scope=Device -> ignored)
        let gamepad = psy.join("sony_controller_battery_aa:bb:cc");
        write_attr(&gamepad, "type", "Battery\n");
        write_attr(&gamepad, "scope", "Device\n");
        write_attr(&gamepad, "capacity", "70\n");

        let mut collector = PowerCollector::with_sys_root(root.path());
        let snap = collector.poll();

        let names: Vec<&str> = snap.batteries.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, vec!["BAT0", "BAT1"]);
        assert_eq!(snap.ac_online, Some(true));

        // Taking AC offline must yield ac_online == Some(false) even though UCSI has online=1.
        write_attr(&ac, "online", "0\n");
        let snap2 = collector.poll();
        assert_eq!(snap2.ac_online, Some(false));
    }

    #[test]
    fn poll_fast_caches_ac_until_battery_status_changes_or_forced() {
        let root = tempfile::tempdir().expect("tempdir");
        let ac = root.path().join("class/power_supply/AC");
        let bat = root.path().join("class/power_supply/BAT0");
        write_attr(&ac, "type", "Mains\n");
        write_attr(&ac, "online", "1\n");
        write_attr(&bat, "type", "Battery\n");
        write_attr(&bat, "present", "1\n");
        write_attr(&bat, "status", "Full\n");
        write_attr(&bat, "capacity", "100\n");

        let mut collector = PowerCollector::with_sys_root(root.path());
        let s1 = collector.poll_fast(false);
        assert_eq!(s1.ac_online, Some(true));

        // While BAT0 status is unchanged and < 5s elapsed, Hot-Tier poll_fast(false) reuses
        // cached AC state (avoiding the ~160 us ACPI EC `_PSR` transaction).
        write_attr(&ac, "online", "0\n");
        let s2 = collector.poll_fast(false);
        assert_eq!(s2.ac_online, Some(true));

        // As soon as BAT0 status transitions (e.g. Full -> Discharging), AC refreshes immediately.
        write_attr(&bat, "status", "Discharging\n");
        let s3 = collector.poll_fast(false);
        assert_eq!(s3.ac_online, Some(false));
        assert_eq!(s3.batteries[0].status, BatteryStatus::Discharging);
    }

    #[test]
    fn apply_profile_update_and_sync_cached_profiles_merge_without_dbus() {
        let root = tempfile::tempdir().expect("tempdir");
        let mut collector = PowerCollector::with_sys_root(root.path());

        let initial = collector.poll();
        assert_eq!(initial.active_profile, None);
        assert_eq!(initial.graphics_mode, None);
        assert_eq!(initial.dgpu_power_enabled, None);
        assert_eq!(initial.charge_thresholds, None);

        // Full cached update (e.g. after initial D-Bus query).
        collector.apply_profile_update(
            Some(PowerProfile::Balanced),
            Some(GraphicsMode::Nvidia),
            Some(true),
            Some((40, 80)),
        );

        let polled = collector.poll();
        assert_eq!(polled.active_profile, Some(PowerProfile::Balanced));
        assert_eq!(polled.graphics_mode, Some(GraphicsMode::Nvidia));
        assert_eq!(polled.dgpu_power_enabled, Some(true));
        assert_eq!(polled.charge_thresholds, Some((40, 80)));

        // Partial Cold-Push signal update (PowerProfileSwitch): preserves other cached fields.
        collector.apply_profile_update(Some(PowerProfile::Performance), None, None, None);

        let mut target = PowerSnapshot::default();
        collector.sync_cached_profiles(&mut target);
        assert_eq!(target.active_profile, Some(PowerProfile::Performance));
        assert_eq!(target.graphics_mode, Some(GraphicsMode::Nvidia));
        assert_eq!(target.dgpu_power_enabled, Some(true));
        assert_eq!(target.charge_thresholds, Some((40, 80)));
    }

    #[test]
    fn handles_missing_capacity_negative_cycle_count_and_zero_design_safely() {
        let root = tempfile::tempdir().expect("tempdir");
        let bat = root.path().join("class/power_supply/BAT0");
        write_attr(&bat, "type", "Battery\n");
        write_attr(&bat, "status", "Discharging\n");
        write_attr(&bat, "charge_now", "2500000\n");
        write_attr(&bat, "charge_full", "5000000\n");
        write_attr(&bat, "charge_full_design", "0\n");
        write_attr(&bat, "current_now", "500000\n");
        write_attr(&bat, "cycle_count", "-1\n");
        write_attr(&bat, "manufacturer", "   \n");

        let mut collector = PowerCollector::with_sys_root(root.path());
        let snap = collector.poll();
        let b = &snap.batteries[0];

        assert!(b.present);
        // Derived capacity fallback: 2_500_000 / 5_000_000 * 100 = 50%
        assert_approx(b.capacity_percent, 50.0, 1e-4, "derived capacity");
        // Zero design capacity must not produce NaN/Inf
        assert_eq!(b.health_percent, None);
        // Negative cycle_count sentinel maps to None
        assert_eq!(b.cycle_count, None);
        // Whitespace-only manufacturer maps to None
        assert_eq!(b.manufacturer, None);
        // Charge/current fallback ETA works even without voltage: 2.5 Ah / 0.5 A = 5 h = 18000 s
        assert_eq!(b.time_to_empty_secs, Some(18_000));
    }

    #[test]
    fn live_host_power_supply_smoke_test() {
        let mut collector = PowerCollector::new();
        let snap = collector.poll();

        // Must never report USB-C UCSI or HID device batteries.
        assert!(
            snap.batteries
                .iter()
                .all(|b| !b.name.starts_with("ucsi") && !b.name.starts_with("hid")),
            "unexpected non-system battery in {:?}",
            snap.batteries
        );

        // If host has BAT0, verify fallback energy/power computation populated cleanly.
        if Path::new("/sys/class/power_supply/BAT0").is_dir() {
            let bat0 = snap
                .batteries
                .iter()
                .find(|b| b.name == "BAT0")
                .expect("BAT0 should be discovered on live host");
            if bat0.present {
                assert!(bat0.capacity_percent.is_some());
                assert!(bat0.energy_now_wh.is_some());
                assert!(bat0.energy_full_wh.is_some());
                assert!(bat0.energy_full_design_wh.is_some());
                assert!(bat0.power_watts.is_some());
                assert!(bat0.health_percent.is_some());
            }
        }
    }

    #[cfg(feature = "dbus")]
    #[tokio::test]
    async fn live_dbus_refresh_profiles_handles_unsupported_thresholds_gracefully() {
        let Ok(conn) = zbus::Connection::system().await else {
            return;
        };

        let mut collector = PowerCollector::new();
        if collector.refresh_profiles_dbus(&conn).await.is_ok() {
            let mut snap = PowerSnapshot::default();
            collector.sync_cached_profiles(&mut snap);
            assert!(
                snap.active_profile.is_some()
                    || snap.graphics_mode.is_some()
                    || snap.dgpu_power_enabled.is_some(),
                "successful D-Bus refresh should populate at least one field"
            );
        }

        // Also directly exercise the UPower.PowerProfiles fallback property reader when available.
        if let Ok(profile) = query_upower_active_profile(&conn).await {
            assert!(
                profile.is_some(),
                "UPower ActiveProfile should be non-empty"
            );
        }
    }
}

// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 7 collector: Per-NIC throughput/packet counters (`/proc/net/dev`), sysfs link
//! status, virtual/VPN classification, and Wi-Fi SSID/signal via `NetworkManager` D-Bus or
//! `/proc/net/wireless`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::fd_reader::{
    DEFAULT_STACK_BUF_SIZE, PersistentFile, parse_i64_ascii, parse_u64_ascii, read_file_into,
    read_sysfs_i64, read_sysfs_u64, split_ascii_whitespace, split_lines, trim_ascii,
};
use crate::snapshot::{
    InterfaceKind, LinkState, NetworkInterfaceSnapshot, NetworkSnapshot, WifiInfo,
};

/// `ARPHRD_ETHER` (`<linux/if_arp.h>`).
const ARPHRD_ETHER: u32 = 1;
/// `ARPHRD_PPP` (`<linux/if_arp.h>`).
const ARPHRD_PPP: u32 = 512;
/// `ARPHRD_TUNNEL` (`<linux/if_arp.h>`).
const ARPHRD_TUNNEL: u32 = 768;
/// `ARPHRD_TUNNEL6` (`<linux/if_arp.h>`).
const ARPHRD_TUNNEL6: u32 = 769;
/// `ARPHRD_LOOPBACK` (`<linux/if_arp.h>`).
const ARPHRD_LOOPBACK: u32 = 772;
/// `ARPHRD_IPGRE` (`<linux/if_arp.h>`).
const ARPHRD_IPGRE: u32 = 778;
/// `ARPHRD_IP6GRE` (`<linux/if_arp.h>`).
const ARPHRD_IP6GRE: u32 = 823;
/// `ARPHRD_NONE` (`<linux/if_arp.h>` — TUN, `WireGuard`, Tailscale).
const ARPHRD_NONE: u32 = 65_534;

/// Legacy 16-bit `SPEED_UNKNOWN` sentinel returned by some older NIC drivers.
const SPEED_UNKNOWN_U16: i64 = u16::MAX as i64;
/// 32-bit `SPEED_UNKNOWN` sentinel returned by Linux `ethtool` when speed is unset.
const SPEED_UNKNOWN_U32: i64 = u32::MAX as i64;

/// Periodic refresh cadence for physical link `speed` (which invokes kernel `rtnl_lock` + ethtool).
/// Link-state or carrier transitions bypass this timer and refresh `speed` immediately.
const SPEED_REFRESH_INTERVAL: Duration = Duration::from_secs(5);

/// Stack buffer size for open-on-demand `/proc/net/wireless` reads.
const WIRELESS_STACK_BUF_SIZE: usize = 4096;

#[cfg(feature = "dbus")]
const NM_BUS_NAME: &str = "org.freedesktop.NetworkManager";
#[cfg(feature = "dbus")]
const NM_MANAGER_PATH: &str = "/org/freedesktop/NetworkManager";
#[cfg(feature = "dbus")]
const NM_MANAGER_IFACE: &str = "org.freedesktop.NetworkManager";
#[cfg(feature = "dbus")]
const NM_DEVICE_IFACE: &str = "org.freedesktop.NetworkManager.Device";
#[cfg(feature = "dbus")]
const NM_WIRELESS_IFACE: &str = "org.freedesktop.NetworkManager.Device.Wireless";
#[cfg(feature = "dbus")]
const NM_ACCESS_POINT_IFACE: &str = "org.freedesktop.NetworkManager.AccessPoint";
#[cfg(feature = "dbus")]
const DBUS_PROPERTIES_IFACE: &str = "org.freedesktop.DBus.Properties";
#[cfg(feature = "dbus")]
const NM_DEVICE_TYPE_WIFI: u32 = 2;

/// Previous monotonic counter snapshot for a single network interface.
#[derive(Debug, Clone, Copy)]
struct PrevCounters {
    rx_bytes: u64,
    tx_bytes: u64,
    rx_packets: u64,
    tx_packets: u64,
    sampled_at: Instant,
    last_seen_gen: u64,
}

/// Cached static topology + persistent dynamic link handles for a single interface.
#[derive(Debug)]
struct CachedIfaceMeta {
    kind: InterfaceKind,
    is_virtual: bool,
    is_vpn: bool,
    driver: Option<String>,
    link_state: LinkState,
    carrier: Option<bool>,
    speed_mbps: Option<u32>,
    speed_refreshed_at: Instant,
    operstate_fd: Option<PersistentFile>,
    carrier_fd: Option<PersistentFile>,
    last_seen_gen: u64,
}

/// Hardware backing classification derived from `/sys/class/net/<iface>/device`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeviceBacking {
    /// `/sys/class/net/<iface>/device` exists (physical PCI/USB/SDIO hardware).
    Physical,
    /// `/sys/class/net/<iface>` exists without a `device` link (`/sys/devices/virtual/net`).
    Virtual,
    /// `/sys/class/net/<iface>` directory is absent (e.g. minimal fixture without sysfs).
    Unknown,
}

/// Sysfs hints used to classify a network interface into [`InterfaceKind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SysfsClassHints {
    backing: DeviceBacking,
    arphrd_type: Option<u32>,
    has_wireless: bool,
    has_bridge: bool,
}

/// Zero-allocation parsed counter row from a single line of `/proc/net/dev`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RawNetDevRow<'a> {
    name: &'a str,
    rx_bytes: u64,
    rx_packets: u64,
    rx_errors: u64,
    rx_drops: u64,
    tx_bytes: u64,
    tx_packets: u64,
    tx_errors: u64,
    tx_drops: u64,
}

/// Stateful read-only network interface and Wi-Fi telemetry collector.
#[derive(Debug)]
pub struct NetCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    proc_dev_fd: PersistentFile,
    dev_overflow_buf: Vec<u8>,
    sys_path_buf: PathBuf,
    prev_counters: HashMap<String, PrevCounters>,
    meta_cache: HashMap<String, CachedIfaceMeta>,
    wifi_cache: HashMap<String, WifiInfo>,
    wifi_bssid_cache: HashMap<String, String>,
    dbus_wifi_synced: bool,
    poll_gen: u64,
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
        let proc_root = proc_root.into();
        let sys_root = sys_root.into();
        let proc_dev_path = proc_root.join("net").join("dev");

        Self {
            proc_root,
            sys_root,
            proc_dev_fd: PersistentFile::new_lazy(proc_dev_path),
            dev_overflow_buf: Vec::new(),
            sys_path_buf: PathBuf::with_capacity(96),
            prev_counters: HashMap::new(),
            meta_cache: HashMap::new(),
            wifi_cache: HashMap::new(),
            wifi_bssid_cache: HashMap::new(),
            dbus_wifi_synced: false,
            poll_gen: 0,
        }
    }

    /// Inserts or updates cached Wi-Fi metadata for interface `iface`.
    pub fn set_cached_wifi(&mut self, iface: impl Into<String>, info: WifiInfo) {
        self.wifi_cache.insert(iface.into(), info);
    }

    /// Replaces the entire cached Wi-Fi metadata map with `entries` and marks D-Bus Wi-Fi
    /// synchronization active so disconnected wireless interfaces clear stale AP metadata.
    pub fn replace_cached_wifi(&mut self, entries: impl IntoIterator<Item = (String, WifiInfo)>) {
        self.wifi_cache.clear();
        self.wifi_cache.extend(entries);
        self.dbus_wifi_synced = true;
    }

    /// Iterates over all cached `(interface_name, WifiInfo)` pairs populated by
    /// `NetworkManager` D-Bus or [`Self::set_cached_wifi`].
    pub fn cached_wifi_iter(&self) -> impl Iterator<Item = (&str, &WifiInfo)> {
        self.wifi_cache.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Returns the most recently cached Access Point BSSID (`HwAddress`) for `iface`, if queried
    /// via `NetworkManager`.
    pub fn cached_wifi_bssid(&self, iface: &str) -> Option<&str> {
        self.wifi_bssid_cache.get(iface).map(String::as_str)
    }

    /// Copies currently cached Wi-Fi metadata into an existing [`NetworkSnapshot`].
    pub fn sync_cached_wifi(&self, snapshot: &mut NetworkSnapshot) {
        for iface in &mut snapshot.interfaces {
            if let Some(cached) = self.wifi_cache.get(&iface.name) {
                iface.wifi = merge_wifi_info(Some(cached), iface.wifi.as_ref());
            } else if self.dbus_wifi_synced && iface.kind == InterfaceKind::Wifi {
                // NetworkManager confirmed this wireless device is no longer associated with an AP.
                // Clear stale NM fields while preserving any procfs-only dBm reading if present.
                if let Some(existing) = iface.wifi.as_mut() {
                    existing.ssid = None;
                    existing.frequency_mhz = None;
                    existing.bitrate_kbps = None;
                    if existing.signal_dbm.is_none() {
                        iface.wifi = None;
                    }
                }
            }
        }
    }

    /// Polls `/proc/net/dev`, sysfs interface attributes, and optionally `/proc/net/wireless`.
    pub fn poll(&mut self, include_wifi_procfs: bool) -> NetworkSnapshot {
        self.poll_at(include_wifi_procfs, Instant::now())
    }

    /// Deterministic variant of [`Self::poll`] using caller-supplied monotonic timestamp `now`.
    fn poll_at(&mut self, include_wifi_procfs: bool, now: Instant) -> NetworkSnapshot {
        let mut stack_buf = [0_u8; DEFAULT_STACK_BUF_SIZE];
        let Ok(bytes) = self.proc_dev_fd.read_into(&mut stack_buf) else {
            self.prev_counters.clear();
            self.meta_cache.clear();
            return NetworkSnapshot::default();
        };
        let stack_len = bytes.len();
        let mut use_overflow = stack_len == DEFAULT_STACK_BUF_SIZE;

        if use_overflow
            && self
                .proc_dev_fd
                .read_all_into(&mut self.dev_overflow_buf)
                .is_err()
        {
            // Fall back to whatever fit in the stack buffer if overflow reread failed.
            use_overflow = false;
        }

        let proc_wireless = if include_wifi_procfs {
            self.read_proc_net_wireless()
        } else {
            HashMap::new()
        };

        let raw_bytes: &[u8] = if use_overflow {
            &self.dev_overflow_buf
        } else {
            &stack_buf[..stack_len]
        };

        self.poll_gen = self.poll_gen.wrapping_add(1);
        let current_gen = self.poll_gen;
        let mut interfaces = Vec::with_capacity(self.meta_cache.len().max(4));
        let mut agg_receive_bps = 0.0_f64;
        let mut agg_transmit_bps = 0.0_f64;

        for line in split_lines(raw_bytes) {
            let Some(row) = parse_proc_net_dev_line(line) else {
                continue;
            };

            let rates =
                compute_and_store_rates(&mut self.prev_counters, row.name, row, now, current_gen);
            let meta = refresh_interface_meta(
                &self.sys_root,
                &mut self.sys_path_buf,
                &mut self.meta_cache,
                row.name,
                now,
                current_gen,
            );
            let cached_wifi = if meta.link_state == LinkState::Down {
                None
            } else {
                self.wifi_cache.get(row.name)
            };
            let wifi = merge_wifi_info(cached_wifi, proc_wireless.get(row.name));

            if !meta.is_virtual {
                agg_receive_bps += rates.rx_bps;
                agg_transmit_bps += rates.tx_bps;
            }

            interfaces.push(build_iface_snapshot(
                row.name.to_owned(),
                row,
                rates,
                meta,
                wifi,
            ));
        }

        // Evict disappeared/ephemeral interfaces (e.g. stopped container `veth*` or unplugged USB
        // Wi-Fi dongles) so state maps stay bounded and never replay stale SSIDs on replug.
        self.prev_counters
            .retain(|_, v| v.last_seen_gen == current_gen);
        self.meta_cache
            .retain(|_, v| v.last_seen_gen == current_gen);
        self.wifi_cache
            .retain(|name, _| self.meta_cache.contains_key(name));
        self.wifi_bssid_cache
            .retain(|name, _| self.meta_cache.contains_key(name));

        interfaces.sort_by(|a, b| {
            interface_sort_rank(a.kind)
                .cmp(&interface_sort_rank(b.kind))
                .then_with(|| a.name.cmp(&b.name))
        });

        let primary_interface = select_primary_interface(&interfaces);

        NetworkSnapshot {
            interfaces,
            total_rx_bytes_per_sec: agg_receive_bps,
            total_tx_bytes_per_sec: agg_transmit_bps,
            primary_interface,
        }
    }

    /// Reads `/proc/net/wireless` on demand when `include_wifi_procfs == true`.
    fn read_proc_net_wireless(&self) -> HashMap<String, WifiInfo> {
        let path = self.proc_root.join("net").join("wireless");
        let mut buf = [0_u8; WIRELESS_STACK_BUF_SIZE];
        let Ok(bytes) = read_file_into(&path, &mut buf) else {
            return HashMap::new();
        };
        parse_proc_net_wireless(bytes)
    }

    /// Queries `org.freedesktop.NetworkManager` for active Wi-Fi access point SSID, signal
    /// strength, frequency, and bitrate across wireless interfaces.
    ///
    /// Handles absent `NetworkManager` gracefully (returning `Ok(())` without mutating or
    /// erroring out Hot-Tier polling).
    #[cfg(feature = "dbus")]
    pub async fn refresh_wifi_dbus(
        &mut self,
        conn: &zbus::Connection,
    ) -> Result<(), crate::TelemetryError> {
        use zbus::{OwnedObjectPath, OwnedVariant};

        let reply = match conn
            .call_method(
                Some(NM_BUS_NAME),
                NM_MANAGER_PATH,
                Some(NM_MANAGER_IFACE),
                "GetDevices",
                &(),
            )
            .await
        {
            Ok(msg) => msg,
            Err(err) if is_nm_absent_error(&err) => {
                // NetworkManager is not running on this host (e.g. systemd-networkd only).
                // Leave hot polling unaffected and let `/proc/net/wireless` fallback apply.
                return Ok(());
            }
            Err(err) => return Err(crate::TelemetryError::Dbus(err)),
        };

        let devices: Vec<OwnedObjectPath> = reply.body().deserialize()?;
        let mut fresh_wifi: HashMap<String, WifiInfo> = HashMap::new();
        let mut fresh_bssids: HashMap<String, String> = HashMap::new();

        for device_path in devices {
            let Some(device_type) =
                get_nm_property::<u32>(conn, &device_path, NM_DEVICE_IFACE, "DeviceType").await
            else {
                continue;
            };
            if device_type != NM_DEVICE_TYPE_WIFI {
                continue;
            }

            let Some(iface_name) =
                get_nm_property::<String>(conn, &device_path, NM_DEVICE_IFACE, "Interface").await
            else {
                continue;
            };
            if iface_name.is_empty() {
                continue;
            }

            let Some(ap_path) = get_nm_property::<OwnedObjectPath>(
                conn,
                &device_path,
                NM_WIRELESS_IFACE,
                "ActiveAccessPoint",
            )
            .await
            else {
                continue;
            };
            if ap_path.as_str() == "/" || ap_path.as_str().is_empty() {
                continue;
            }

            let dev_bitrate =
                get_nm_property::<u32>(conn, &device_path, NM_WIRELESS_IFACE, "Bitrate").await;

            let Ok(ap_reply) = conn
                .call_method(
                    Some(NM_BUS_NAME),
                    ap_path.as_ref(),
                    Some(DBUS_PROPERTIES_IFACE),
                    "GetAll",
                    &(NM_ACCESS_POINT_IFACE,),
                )
                .await
            else {
                continue;
            };

            let Ok(props) = ap_reply
                .body()
                .deserialize::<HashMap<String, OwnedVariant>>()
            else {
                continue;
            };

            let (wifi_info, bssid) = parse_nm_ap_properties(props, dev_bitrate);
            fresh_wifi.insert(iface_name.clone(), wifi_info);
            if let Some(hw_addr) = bssid {
                fresh_bssids.insert(iface_name, hw_addr);
            }
        }

        self.wifi_cache = fresh_wifi;
        self.wifi_bssid_cache = fresh_bssids;
        self.dbus_wifi_synced = true;
        Ok(())
    }
}

/// Computed per-second interface throughput and packet rates over the latest interval.
#[derive(Debug, Clone, Copy, Default)]
struct ComputedRates {
    rx_bps: f64,
    tx_bps: f64,
    rx_pps: f64,
    tx_pps: f64,
}

fn compute_and_store_rates(
    prev_counters: &mut HashMap<String, PrevCounters>,
    name: &str,
    row: RawNetDevRow<'_>,
    now: Instant,
    current_gen: u64,
) -> ComputedRates {
    if let Some(prev) = prev_counters.get_mut(name) {
        let dt = now.saturating_duration_since(prev.sampled_at).as_secs_f64();
        let rates = ComputedRates {
            rx_bps: delta_rate(prev.rx_bytes, row.rx_bytes, dt),
            tx_bps: delta_rate(prev.tx_bytes, row.tx_bytes, dt),
            rx_pps: delta_rate(prev.rx_packets, row.rx_packets, dt),
            tx_pps: delta_rate(prev.tx_packets, row.tx_packets, dt),
        };
        prev.rx_bytes = row.rx_bytes;
        prev.tx_bytes = row.tx_bytes;
        prev.rx_packets = row.rx_packets;
        prev.tx_packets = row.tx_packets;
        prev.sampled_at = now;
        prev.last_seen_gen = current_gen;
        return rates;
    }

    prev_counters.insert(
        name.to_owned(),
        PrevCounters {
            rx_bytes: row.rx_bytes,
            tx_bytes: row.tx_bytes,
            rx_packets: row.rx_packets,
            tx_packets: row.tx_packets,
            sampled_at: now,
            last_seen_gen: current_gen,
        },
    );

    ComputedRates::default()
}

fn build_iface_snapshot(
    name: String,
    row: RawNetDevRow<'_>,
    rates: ComputedRates,
    meta: &CachedIfaceMeta,
    wifi: Option<WifiInfo>,
) -> NetworkInterfaceSnapshot {
    NetworkInterfaceSnapshot {
        name,
        kind: meta.kind,
        is_virtual: meta.is_virtual,
        is_vpn: meta.is_vpn,
        link_state: meta.link_state,
        carrier: meta.carrier,
        speed_mbps: meta.speed_mbps,
        driver: meta.driver.clone(),
        rx_bytes_per_sec: rates.rx_bps,
        tx_bytes_per_sec: rates.tx_bps,
        rx_packets_per_sec: rates.rx_pps,
        tx_packets_per_sec: rates.tx_pps,
        rx_bytes_total: row.rx_bytes,
        tx_bytes_total: row.tx_bytes,
        rx_packets_total: row.rx_packets,
        tx_packets_total: row.tx_packets,
        rx_errors: row.rx_errors,
        tx_errors: row.tx_errors,
        rx_drops: row.rx_drops,
        tx_drops: row.tx_drops,
        wifi,
    }
}

// ============================================================================
// Pure Sysfs Helpers (Zero-Allocation Stack Buffers & Persistent Link FDs)
// ============================================================================

/// Refreshes sysfs metadata for `iface`, serving static topology from `meta_cache` while
/// updating live link state via persistent `operstate`/`carrier` FDs (`pread64`).
fn refresh_interface_meta<'a>(
    sys_root: &Path,
    sys_path_buf: &mut PathBuf,
    meta_cache: &'a mut HashMap<String, CachedIfaceMeta>,
    iface: &str,
    now: Instant,
    current_gen: u64,
) -> &'a CachedIfaceMeta {
    if meta_cache.contains_key(iface) {
        if let Some(cached) = meta_cache.get_mut(iface) {
            cached.last_seen_gen = current_gen;

            let link_state = read_operstate_fd(cached.operstate_fd.as_mut());
            let carrier = read_carrier_fd(cached.carrier_fd.as_mut());
            let link_changed = cached.link_state != link_state || cached.carrier != carrier;
            cached.link_state = link_state;
            cached.carrier = carrier;

            let periodic_speed_due = !cached.is_virtual
                && cached.kind != InterfaceKind::Wifi
                && link_state == LinkState::Up
                && now.saturating_duration_since(cached.speed_refreshed_at)
                    >= SPEED_REFRESH_INTERVAL;

            if link_changed || periodic_speed_due {
                sys_path_buf.clear();
                sys_path_buf.push(sys_root);
                sys_path_buf.push("class");
                sys_path_buf.push("net");
                sys_path_buf.push(iface);
                cached.speed_mbps = read_speed_mbps(sys_path_buf);
                cached.speed_refreshed_at = now;
            }
        }
        return &meta_cache[iface];
    }

    sys_path_buf.clear();
    sys_path_buf.push(sys_root);
    sys_path_buf.push("class");
    sys_path_buf.push("net");
    sys_path_buf.push(iface);

    // First sighting of this interface: probe static sysfs topology once and cache it.
    let sysfs_exists = fs::symlink_metadata(&*sys_path_buf).is_ok();
    let (hints, driver, mut operstate_fd, mut carrier_fd) = if sysfs_exists {
        let arphrd_type = read_arphrd_type(sys_path_buf);
        let has_wireless = path_child_exists(sys_path_buf, "wireless")
            || path_child_exists(sys_path_buf, "phy80211");
        let has_bridge = path_child_exists(sys_path_buf, "bridge");
        let has_device = path_child_exists(sys_path_buf, "device");
        let backing = if has_device {
            DeviceBacking::Physical
        } else {
            DeviceBacking::Virtual
        };
        let driver = if has_device {
            read_driver_name(sys_path_buf)
        } else {
            None
        };
        let oper_fd = PersistentFile::open(sys_path_buf.join("operstate")).ok();
        let carr_fd = PersistentFile::open(sys_path_buf.join("carrier")).ok();
        (
            SysfsClassHints {
                backing,
                arphrd_type,
                has_wireless,
                has_bridge,
            },
            driver,
            oper_fd,
            carr_fd,
        )
    } else {
        (
            SysfsClassHints {
                backing: DeviceBacking::Unknown,
                arphrd_type: None,
                has_wireless: false,
                has_bridge: false,
            },
            None,
            None,
            None,
        )
    };

    let (kind, is_virtual, is_vpn) = classify_interface(iface, hints);
    let link_state = read_operstate_fd(operstate_fd.as_mut());
    let carrier = read_carrier_fd(carrier_fd.as_mut());
    let speed_mbps = if sysfs_exists {
        read_speed_mbps(sys_path_buf)
    } else {
        None
    };

    meta_cache
        .entry(iface.to_owned())
        .or_insert(CachedIfaceMeta {
            kind,
            is_virtual,
            is_vpn,
            driver,
            link_state,
            carrier,
            speed_mbps,
            speed_refreshed_at: now,
            operstate_fd,
            carrier_fd,
            last_seen_gen: current_gen,
        })
}

fn read_operstate_fd(fd: Option<&mut PersistentFile>) -> LinkState {
    let Some(pf) = fd else {
        return LinkState::Unknown;
    };
    let mut buf = [0_u8; 32];
    let Ok(bytes) = pf.read_single_into(&mut buf) else {
        return LinkState::Unknown;
    };
    std::str::from_utf8(trim_ascii(bytes)).map_or(LinkState::Unknown, LinkState::parse_operstate)
}

fn read_carrier_fd(fd: Option<&mut PersistentFile>) -> Option<bool> {
    let pf = fd?;
    let mut buf = [0_u8; 16];
    let bytes = pf.read_single_into(&mut buf).ok()?;
    match parse_u64_ascii(bytes)? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

fn path_child_exists(base: &mut PathBuf, child: &str) -> bool {
    base.push(child);
    let exists = fs::symlink_metadata(&*base).is_ok();
    base.pop();
    exists
}

fn read_speed_mbps(base: &mut PathBuf) -> Option<u32> {
    base.push("speed");
    let speed = read_sysfs_i64(&*base).and_then(parse_speed_mbps);
    base.pop();
    speed
}

fn read_arphrd_type(base: &mut PathBuf) -> Option<u32> {
    base.push("type");
    let arphrd = read_sysfs_u64(&*base).and_then(|v| u32::try_from(v).ok());
    base.pop();
    arphrd
}

fn read_driver_name(iface_dir: &Path) -> Option<String> {
    let driver_link = iface_dir.join("device").join("driver");
    if let Ok(target) = fs::read_link(&driver_link)
        && let Some(name) = target.file_name().and_then(|s| s.to_str())
        && !name.is_empty()
    {
        return Some(name.to_owned());
    }

    // Fallback: parse `DRIVER=<name>` from `<iface>/device/uevent`.
    let uevent_path = iface_dir.join("device").join("uevent");
    let mut buf = [0_u8; 1024];
    let bytes = read_file_into(&uevent_path, &mut buf).ok()?;
    for line in split_lines(bytes) {
        if let Some(rest) = line.strip_prefix(b"DRIVER=") {
            let trimmed = trim_ascii(rest);
            if !trimmed.is_empty()
                && let Ok(driver) = std::str::from_utf8(trimmed)
            {
                return Some(driver.to_owned());
            }
        }
    }
    None
}

// ============================================================================
// Pure Parsers, Classification & Merging
// ============================================================================

/// Parses a single `/proc/net/dev` data line without heap allocations.
fn parse_proc_net_dev_line(line: &[u8]) -> Option<RawNetDevRow<'_>> {
    let colon = line.iter().rposition(|&b| b == b':')?;
    let name_bytes = trim_ascii(&line[..colon]);
    if name_bytes.is_empty() {
        return None;
    }
    let name = std::str::from_utf8(name_bytes).ok()?;

    let mut fields = split_ascii_whitespace(&line[colon + 1..]);
    let rx_bytes = parse_u64_ascii(fields.next()?)?;
    let rx_packets = parse_u64_ascii(fields.next()?)?;
    let rx_errors = parse_u64_ascii(fields.next()?)?;
    let rx_drops = parse_u64_ascii(fields.next()?)?;
    // Validate remaining 4 RX columns (fifo, frame, compressed, multicast) exist and are numeric.
    let _rx_fifo = parse_u64_ascii(fields.next()?)?;
    let _rx_frame = parse_u64_ascii(fields.next()?)?;
    let _rx_compressed = parse_u64_ascii(fields.next()?)?;
    let _rx_multicast = parse_u64_ascii(fields.next()?)?;

    let tx_bytes = parse_u64_ascii(fields.next()?)?;
    let tx_packets = parse_u64_ascii(fields.next()?)?;
    let tx_errors = parse_u64_ascii(fields.next()?)?;
    let tx_drops = parse_u64_ascii(fields.next()?)?;

    Some(RawNetDevRow {
        name,
        rx_bytes,
        rx_packets,
        rx_errors,
        rx_drops,
        tx_bytes,
        tx_packets,
        tx_errors,
        tx_drops,
    })
}

/// Parses Linux `/proc/net/wireless` bytes into per-interface fallback [`WifiInfo`] entries.
fn parse_proc_net_wireless(bytes: &[u8]) -> HashMap<String, WifiInfo> {
    let mut out = HashMap::new();
    for line in split_lines(bytes) {
        if let Some((iface, info)) = parse_proc_net_wireless_line(line) {
            out.insert(iface.to_owned(), info);
        }
    }
    out
}

/// Parses a single `/proc/net/wireless` data row (`<iface>: <status> <link> <level> <noise> ...`).
fn parse_proc_net_wireless_line(line: &[u8]) -> Option<(&str, WifiInfo)> {
    let colon = line.iter().rposition(|&b| b == b':')?;
    let name_bytes = trim_ascii(&line[..colon]);
    if name_bytes.is_empty() {
        return None;
    }
    let name = std::str::from_utf8(name_bytes).ok()?;

    let mut fields = split_ascii_whitespace(&line[colon + 1..]);
    let _status = fields.next()?;
    let link_raw = parse_wext_int(fields.next()?)?;
    let level_raw = parse_wext_int(fields.next()?)?;

    let signal_dbm = if (-120..0).contains(&level_raw) {
        i32::try_from(level_raw).ok()
    } else if (136..=255).contains(&level_raw) {
        // Legacy WEXT unsigned 8-bit dBm offset (`level - 256`).
        i32::try_from(level_raw - 256).ok()
    } else {
        None
    };

    let signal_percent = if link_raw > 0 {
        let pct = if link_raw <= 70 {
            // Standard Linux `cfg80211` WEXT compat reports link quality on `[0, 70]`.
            ((link_raw * 100) + 35) / 70
        } else {
            link_raw
        };
        u8::try_from(pct.clamp(0, 100)).ok()
    } else {
        signal_dbm.and_then(|dbm| u8::try_from(((dbm + 100) * 2).clamp(0, 100)).ok())
    };

    if signal_percent.is_none() && signal_dbm.is_none() {
        return None;
    }

    Some((
        name,
        WifiInfo {
            ssid: None,
            signal_percent,
            signal_dbm,
            frequency_mhz: None,
            bitrate_kbps: None,
        },
    ))
}

/// Parses a `/proc/net/wireless` integer field that may carry a trailing WEXT updated-flag dot
/// (e.g. `b"54."` or `b"-56."`).
fn parse_wext_int(tok: &[u8]) -> Option<i64> {
    let stripped = tok.strip_suffix(b".").unwrap_or(tok);
    parse_i64_ascii(stripped)
}

/// Normalizes a sysfs `/sys/class/net/<iface>/speed` integer into Mbps, mapping negative /
/// zero / `SPEED_UNKNOWN` sentinels to `None`.
fn parse_speed_mbps(raw: i64) -> Option<u32> {
    if raw <= 0 || raw == SPEED_UNKNOWN_U16 || raw == SPEED_UNKNOWN_U32 {
        return None;
    }
    u32::try_from(raw).ok()
}

/// Computes a guarded per-second rate from monotonic counter samples.
///
/// Returns `0.0` on non-positive elapsed intervals or counter resets/wraps (`curr < prev`).
fn delta_rate(prev: u64, curr: u64, elapsed_secs: f64) -> f64 {
    if !elapsed_secs.is_finite() || elapsed_secs <= 0.0 {
        return 0.0;
    }
    let Some(delta) = curr.checked_sub(prev) else {
        return 0.0;
    };
    #[allow(clippy::cast_precision_loss)]
    let rate = delta as f64 / elapsed_secs;
    if rate.is_finite() && rate >= 0.0 {
        rate
    } else {
        0.0
    }
}

/// Decodes raw 802.11 SSID bytes (up to 32 octets) into an optional UTF-8 string.
///
/// Returns `None` for empty or all-NUL hidden SSIDs, and applies lossy UTF-8 decoding for
/// non-UTF-8 SSID byte sequences.
pub fn decode_ssid_bytes(raw: &[u8]) -> Option<String> {
    if raw.is_empty() || raw.iter().all(|&b| b == 0) {
        return None;
    }
    let trimmed_nul = raw.split(|&b| b == 0).next().unwrap_or(raw);
    if trimmed_nul.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(trimmed_nul).into_owned())
}

/// Merges a primary [`WifiInfo`] (e.g. `NetworkManager` D-Bus) with an optional fallback
/// (e.g. `/proc/net/wireless`), preserving `signal_dbm` when absent from `NetworkManager`.
fn merge_wifi_info(primary: Option<&WifiInfo>, fallback: Option<&WifiInfo>) -> Option<WifiInfo> {
    match (primary, fallback) {
        (Some(p), Some(f)) => Some(WifiInfo {
            ssid: p.ssid.clone().or_else(|| f.ssid.clone()),
            signal_percent: p.signal_percent.or(f.signal_percent),
            signal_dbm: p.signal_dbm.or(f.signal_dbm),
            frequency_mhz: p.frequency_mhz.or(f.frequency_mhz),
            bitrate_kbps: p.bitrate_kbps.or(f.bitrate_kbps),
        }),
        (Some(p), None) => Some(p.clone()),
        (None, Some(f)) => Some(f.clone()),
        (None, None) => None,
    }
}

/// Classifies an interface into `(kind, is_virtual, is_vpn)` using sysfs topology hints and
/// Linux naming conventions.
fn classify_interface(name: &str, hints: SysfsClassHints) -> (InterfaceKind, bool, bool) {
    // 1. Loopback (`lo`, `ARPHRD_LOOPBACK == 772`).
    if name == "lo" || hints.arphrd_type == Some(ARPHRD_LOOPBACK) {
        return (InterfaceKind::Loopback, true, false);
    }

    // 2. VPN / tunnel interfaces (`tailscale*`, `wg*`, `tun*`, `tap*`, `utun*`, `nordlynx*`,
    //    `mullvad*`, `proton*`, `zt*`, `ARPHRD_NONE == 65534` on virtual backing, PPP/GRE/IPIP).
    //    Exclude `DeviceBacking::Physical` from `ARPHRD_NONE` so physical 4G/5G WWAN modems
    //    (`wwan0`, `wwp*` using `qmi_wwan` raw_ip / `cdc_mbim`) stay physical.
    if is_vpn_name(name)
        || (hints.backing != DeviceBacking::Physical && is_vpn_arphrd_type(hints.arphrd_type))
    {
        return (InterfaceKind::Vpn, true, true);
    }

    // 3. Software bridge / container bridge (`docker*`, `br-*`, `virbr*`, `podman*`, or sysfs `bridge`).
    if hints.has_bridge || is_bridge_name(name) {
        return (InterfaceKind::Bridge, true, false);
    }

    // 4. Known container / virtual interface prefixes (`veth*`, `cni*`, `flannel*`, `cali*`,
    //    `kube*`, `cilium*`, `dummy*`, etc.).
    if is_virtual_name(name) {
        return (InterfaceKind::Virtual, true, false);
    }

    // 5. Physical Wi-Fi (`wireless`/`phy80211` sysfs node, or `wl*` when sysfs is unavailable).
    if hints.has_wireless || (hints.backing != DeviceBacking::Virtual && is_wifi_name(name)) {
        return (InterfaceKind::Wifi, false, false);
    }

    // 6. Any remaining interface present in sysfs without a backing `device` symlink (e.g. VLAN
    //    subinterfaces like `enp130s0.100`, custom bridges, macvlan, or dummy devices).
    if hints.backing == DeviceBacking::Virtual {
        return (InterfaceKind::Virtual, true, false);
    }

    // 7. Physical Ethernet (`device` exists with `ARPHRD_ETHER`, or `en*`/`eth*` without sysfs).
    if (hints.backing == DeviceBacking::Physical
        && matches!(hints.arphrd_type, None | Some(ARPHRD_ETHER)))
        || (hints.backing == DeviceBacking::Unknown && is_ethernet_name(name))
    {
        return (InterfaceKind::Ethernet, false, false);
    }

    // 8. Unclassified physical or unknown interface.
    (InterfaceKind::Other, false, false)
}

fn is_vpn_arphrd_type(arphrd: Option<u32>) -> bool {
    matches!(
        arphrd,
        Some(
            ARPHRD_NONE
                | ARPHRD_PPP
                | ARPHRD_TUNNEL
                | ARPHRD_TUNNEL6
                | ARPHRD_IPGRE
                | ARPHRD_IP6GRE
        )
    )
}

fn is_vpn_name(name: &str) -> bool {
    const VPN_PREFIXES: &[&str] = &[
        "tailscale",
        "wg",
        "tun",
        "tap",
        "utun",
        "nordlynx",
        "mullvad",
        "proton",
        "openvpn",
        "wireguard",
        "ppp",
        "cscotun",
        "cloudflarewarp",
        "zt",
        "ham",
    ];
    let lower = name.to_ascii_lowercase();
    VPN_PREFIXES.iter().any(|p| lower.starts_with(p))
}

fn is_bridge_name(name: &str) -> bool {
    const BRIDGE_PREFIXES: &[&str] = &[
        "docker", "br-", "virbr", "podman", "lxcbr", "lxdbr", "incusbr", "vmbr", "waydroid",
    ];
    BRIDGE_PREFIXES.iter().any(|p| name.starts_with(p))
}

fn is_virtual_name(name: &str) -> bool {
    const VIRTUAL_PREFIXES: &[&str] = &[
        "veth", "cni", "flannel", "cali", "kube", "cilium", "weave", "dummy", "vnet", "ifb",
        "vxlan", "geneve", "macvlan", "ipvlan", "sit", "ip6tnl", "gre", "bond", "team", "p2p-",
    ];
    VIRTUAL_PREFIXES.iter().any(|p| name.starts_with(p))
}

fn is_wifi_name(name: &str) -> bool {
    const WIFI_PREFIXES: &[&str] = &["wlp", "wlan", "wlo", "wls", "wlx"];
    WIFI_PREFIXES.iter().any(|p| name.starts_with(p))
}

fn is_ethernet_name(name: &str) -> bool {
    const ETH_PREFIXES: &[&str] = &["eth", "enp", "eno", "ens", "enx", "enP", "em", "usb"];
    ETH_PREFIXES.iter().any(|p| name.starts_with(p))
}

const fn interface_sort_rank(kind: InterfaceKind) -> u8 {
    match kind {
        InterfaceKind::Ethernet => 0,
        InterfaceKind::Wifi => 1,
        InterfaceKind::Other => 2,
        InterfaceKind::Vpn => 3,
        InterfaceKind::Bridge => 4,
        InterfaceKind::Virtual => 5,
        InterfaceKind::Loopback => 6,
    }
}

/// Selects the best active physical interface name when at least one physical link is up
/// (or reports `operstate == "unknown"` with active physical carrier, as on USB gadget/RNDIS NICs).
fn select_primary_interface(interfaces: &[NetworkInterfaceSnapshot]) -> Option<String> {
    interfaces
        .iter()
        .filter(|iface| {
            !iface.is_virtual
                && (iface.link_state == LinkState::Up
                    || (iface.link_state == LinkState::Unknown && iface.carrier == Some(true)))
        })
        .max_by(|a, b| {
            let up_rank = |i: &NetworkInterfaceSnapshot| u8::from(i.link_state == LinkState::Up);
            let carrier_rank = |i: &NetworkInterfaceSnapshot| u8::from(i.carrier != Some(false));
            let kind_rank = |i: &NetworkInterfaceSnapshot| match i.kind {
                InterfaceKind::Ethernet => 2_u8,
                InterfaceKind::Wifi => 1_u8,
                _ => 0_u8,
            };
            let total_bytes =
                |i: &NetworkInterfaceSnapshot| i.rx_bytes_total.saturating_add(i.tx_bytes_total);

            up_rank(a)
                .cmp(&up_rank(b))
                .then_with(|| carrier_rank(a).cmp(&carrier_rank(b)))
                .then_with(|| kind_rank(a).cmp(&kind_rank(b)))
                .then_with(|| a.speed_mbps.unwrap_or(0).cmp(&b.speed_mbps.unwrap_or(0)))
                .then_with(|| total_bytes(a).cmp(&total_bytes(b)))
                .then_with(|| b.name.cmp(&a.name))
        })
        .map(|iface| iface.name.clone())
}

/// Builds a [`WifiInfo`] and optional AP BSSID from extracted `NetworkManager` `AccessPoint` fields.
#[cfg(any(feature = "dbus", test))]
fn build_nm_wifi_info(
    ssid_raw: Option<&[u8]>,
    strength: Option<u8>,
    frequency_mhz: Option<u32>,
    max_bitrate_kbps: Option<u32>,
    dev_bitrate_kbps: Option<u32>,
    hw_address: Option<&str>,
) -> (WifiInfo, Option<String>) {
    let ssid = ssid_raw.and_then(decode_ssid_bytes);
    let signal_percent = strength.map(|s| s.min(100));
    let frequency_mhz = frequency_mhz.filter(|&f| f > 0);
    // Prefer the interface's actual current negotiated bitrate (`Device.Wireless.Bitrate`),
    // falling back to the AP's advertised ceiling (`AccessPoint.MaxBitrate`) when unavailable.
    let bitrate_kbps = dev_bitrate_kbps
        .filter(|&b| b > 0)
        .or_else(|| max_bitrate_kbps.filter(|&b| b > 0));
    let bssid = hw_address
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    (
        WifiInfo {
            ssid,
            signal_percent,
            signal_dbm: None,
            frequency_mhz,
            bitrate_kbps,
        },
        bssid,
    )
}

#[cfg(feature = "dbus")]
async fn get_nm_property<T>(
    conn: &zbus::Connection,
    path: &zbus::OwnedObjectPath,
    iface: &str,
    prop: &str,
) -> Option<T>
where
    T: TryFrom<zbus::OwnedVariant>,
{
    let reply = conn
        .call_method(
            Some(NM_BUS_NAME),
            path.as_ref(),
            Some(DBUS_PROPERTIES_IFACE),
            "Get",
            &(iface, prop),
        )
        .await
        .ok()?;
    let val: zbus::OwnedVariant = reply.body().deserialize().ok()?;
    T::try_from(val).ok()
}

#[cfg(feature = "dbus")]
fn parse_nm_ap_properties(
    mut props: HashMap<String, zbus::OwnedVariant>,
    dev_bitrate_kbps: Option<u32>,
) -> (WifiInfo, Option<String>) {
    let ssid_bytes = props
        .remove("Ssid")
        .and_then(|v| Vec::<u8>::try_from(v).ok());
    let strength = props.remove("Strength").and_then(|v| u8::try_from(v).ok());
    let frequency_mhz = props
        .remove("Frequency")
        .and_then(|v| u32::try_from(v).ok());
    let max_bitrate_kbps = props
        .remove("MaxBitrate")
        .and_then(|v| u32::try_from(v).ok());
    let hw_address = props
        .remove("HwAddress")
        .and_then(|v| String::try_from(v).ok());

    build_nm_wifi_info(
        ssid_bytes.as_deref(),
        strength,
        frequency_mhz,
        max_bitrate_kbps,
        dev_bitrate_kbps,
        hw_address.as_deref(),
    )
}

#[cfg(feature = "dbus")]
fn is_nm_absent_error(err: &zbus::Error) -> bool {
    match err {
        zbus::Error::MethodError(name, _, _) => matches!(
            name.as_str(),
            "org.freedesktop.DBus.Error.ServiceUnknown"
                | "org.freedesktop.DBus.Error.NameHasNoOwner"
                | "org.freedesktop.DBus.Error.UnknownObject"
                | "org.freedesktop.DBus.Error.UnknownInterface"
                | "org.freedesktop.DBus.Error.AccessDenied"
        ),
        zbus::Error::FDO(fdo_err) => matches!(
            fdo_err.as_ref(),
            zbus::fdo::Error::ServiceUnknown(_)
                | zbus::fdo::Error::NameHasNoOwner(_)
                | zbus::fdo::Error::UnknownObject(_)
                | zbus::fdo::Error::UnknownInterface(_)
                | zbus::fdo::Error::AccessDenied(_)
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, Instant};

    use super::*;

    const PROC_NET_DEV_HEADER: &str = "\
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
";

    fn write_file(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(path, content).expect("write fixture file");
    }

    struct SysIfaceFixture<'a> {
        name: &'a str,
        operstate: &'a str,
        arphrd_type: u32,
        speed: Option<&'a str>,
        carrier: Option<&'a str>,
        driver: Option<&'a str>,
        backing: DeviceBacking,
        has_wireless: bool,
        has_bridge: bool,
    }

    impl<'a> SysIfaceFixture<'a> {
        const fn ethernet(
            name: &'a str,
            operstate: &'a str,
            speed: Option<&'a str>,
            carrier: Option<&'a str>,
            driver: Option<&'a str>,
        ) -> Self {
            Self {
                name,
                operstate,
                arphrd_type: ARPHRD_ETHER,
                speed,
                carrier,
                driver,
                backing: DeviceBacking::Physical,
                has_wireless: false,
                has_bridge: false,
            }
        }

        const fn wifi(name: &'a str, operstate: &'a str, driver: Option<&'a str>) -> Self {
            Self {
                name,
                operstate,
                arphrd_type: ARPHRD_ETHER,
                speed: None,
                carrier: Some("1"),
                driver,
                backing: DeviceBacking::Physical,
                has_wireless: true,
                has_bridge: false,
            }
        }

        const fn vpn(name: &'a str) -> Self {
            Self {
                name,
                operstate: "unknown",
                arphrd_type: ARPHRD_NONE,
                speed: Some("-1"),
                carrier: Some("1"),
                driver: None,
                backing: DeviceBacking::Virtual,
                has_wireless: false,
                has_bridge: false,
            }
        }

        const fn loopback() -> Self {
            Self {
                name: "lo",
                operstate: "unknown",
                arphrd_type: ARPHRD_LOOPBACK,
                speed: None,
                carrier: Some("1"),
                driver: None,
                backing: DeviceBacking::Virtual,
                has_wireless: false,
                has_bridge: false,
            }
        }

        const fn virtual_nic(name: &'a str, speed: Option<&'a str>) -> Self {
            Self {
                name,
                operstate: "up",
                arphrd_type: ARPHRD_ETHER,
                speed,
                carrier: Some("1"),
                driver: None,
                backing: DeviceBacking::Virtual,
                has_wireless: false,
                has_bridge: false,
            }
        }
    }

    fn setup_sys_iface(sys_root: &Path, fx: &SysIfaceFixture<'_>) {
        let dir = sys_root.join("class").join("net").join(fx.name);
        fs::create_dir_all(&dir).expect("create net iface dir");
        write_file(&dir.join("operstate"), &format!("{}\n", fx.operstate));
        write_file(&dir.join("type"), &format!("{}\n", fx.arphrd_type));
        if let Some(s) = fx.speed {
            write_file(&dir.join("speed"), &format!("{s}\n"));
        }
        if let Some(c) = fx.carrier {
            write_file(&dir.join("carrier"), &format!("{c}\n"));
        }
        if fx.backing == DeviceBacking::Physical {
            let dev_dir = dir.join("device");
            fs::create_dir_all(&dev_dir).expect("create device dir");
            if let Some(drv) = fx.driver {
                write_file(&dev_dir.join("uevent"), &format!("DRIVER={drv}\n"));
            }
        }
        if fx.has_wireless {
            fs::create_dir_all(dir.join("wireless")).expect("create wireless dir");
            fs::create_dir_all(dir.join("phy80211")).expect("create phy80211 dir");
        }
        if fx.has_bridge {
            fs::create_dir_all(dir.join("bridge")).expect("create bridge dir");
        }
    }

    fn find_iface<'a>(snap: &'a NetworkSnapshot, name: &str) -> &'a NetworkInterfaceSnapshot {
        snap.interfaces
            .iter()
            .find(|i| i.name == name)
            .expect("expected interface in snapshot")
    }

    #[test]
    fn parses_proc_net_dev_lines_including_adjacent_colon_and_aliases() {
        // Header lines must be rejected cleanly.
        assert!(parse_proc_net_dev_line(b"Inter-|   Receive |  Transmit").is_none());
        assert!(parse_proc_net_dev_line(b" face |bytes packets").is_none());
        assert!(parse_proc_net_dev_line(b"").is_none());

        // Standard Bonobo WS Ethernet line.
        let eth = parse_proc_net_dev_line(
            b"enp130s0: 368501074  583942    3 14257    0     0          0    211969 184453501  207628    4    5    0     0       0          0",
        )
        .expect("parse standard line");
        assert_eq!(eth.name, "enp130s0");
        assert_eq!(eth.rx_bytes, 368_501_074);
        assert_eq!(eth.rx_packets, 583_942);
        assert_eq!(eth.rx_errors, 3);
        assert_eq!(eth.rx_drops, 14_257);
        assert_eq!(eth.tx_bytes, 184_453_501);
        assert_eq!(eth.tx_packets, 207_628);
        assert_eq!(eth.tx_errors, 4);
        assert_eq!(eth.tx_drops, 5);

        // Huge rx_bytes directly abutting colon (no whitespace) + alias colon in name.
        let huge = parse_proc_net_dev_line(
            b"eth0:0:987654321098765 100 1 2 0 0 0 0 123456789012345 50 6 7 0 0 0 0",
        )
        .expect("parse huge counter and colon alias");
        assert_eq!(huge.name, "eth0:0");
        assert_eq!(huge.rx_bytes, 987_654_321_098_765);
        assert_eq!(huge.tx_bytes, 123_456_789_012_345);
        assert_eq!(huge.tx_errors, 6);
        assert_eq!(huge.tx_drops, 7);

        // Malformed numeric columns must fail cleanly.
        assert!(parse_proc_net_dev_line(b"eth0: notanumber 1 2 3 4 5 6 7 8 9 10 11").is_none());
    }

    #[test]
    fn computes_monotonic_rates_and_guards_against_counter_reset_and_zero_dt() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        setup_sys_iface(
            &sys_root,
            &SysIfaceFixture::ethernet("enp130s0", "up", Some("1000"), Some("1"), Some("igc")),
        );
        setup_sys_iface(&sys_root, &SysIfaceFixture::vpn("tailscale0"));
        setup_sys_iface(&sys_root, &SysIfaceFixture::loopback());

        let dev_path = proc_root.join("net").join("dev");
        let write_dev = |eth_line: &str, vpn_line: &str, lo_line: &str| {
            write_file(
                &dev_path,
                &format!("{PROC_NET_DEV_HEADER}{eth_line}\n{vpn_line}\n{lo_line}\n"),
            );
        };

        write_dev(
            "enp130s0: 10000 100 0 1 0 0 0 0 20000 200 0 2 0 0 0 0",
            "tailscale0: 5000 50 0 0 0 0 0 0 6000 60 0 0 0 0 0 0",
            "lo: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0",
        );

        let mut collector = NetCollector::with_roots(&proc_root, &sys_root);
        let t0 = Instant::now();

        // First sample has zero baseline rates.
        let s1 = collector.poll_at(false, t0);
        assert_eq!(s1.interfaces.len(), 3);
        assert!((s1.total_rx_bytes_per_sec - 0.0).abs() < f64::EPSILON);
        assert!((s1.total_tx_bytes_per_sec - 0.0).abs() < f64::EPSILON);
        assert_eq!(s1.primary_interface.as_deref(), Some("enp130s0"));

        // Second sample +2 seconds later: physical + VPN + loopback all moved.
        write_dev(
            "enp130s0: 14000 140 1 2 0 0 0 0 26000 260 2 3 0 0 0 0",
            "tailscale0: 9000 90 0 0 0 0 0 0 10000 100 0 0 0 0 0 0",
            "lo: 5000 50 0 0 0 0 0 0 5000 50 0 0 0 0 0 0",
        );
        let s2 = collector.poll_at(false, t0 + Duration::from_secs(2));
        let eth = find_iface(&s2, "enp130s0");
        assert!((eth.rx_bytes_per_sec - 2000.0).abs() < 1e-6);
        assert!((eth.tx_bytes_per_sec - 3000.0).abs() < 1e-6);
        assert!((eth.rx_packets_per_sec - 20.0).abs() < 1e-6);
        assert!((eth.tx_packets_per_sec - 30.0).abs() < 1e-6);
        assert_eq!(
            (eth.rx_errors, eth.rx_drops, eth.tx_errors, eth.tx_drops),
            (1, 2, 2, 3)
        );

        // VPN tracks its own rates, while aggregate totals count physical interfaces only.
        let vpn = find_iface(&s2, "tailscale0");
        assert!((vpn.rx_bytes_per_sec - 2000.0).abs() < 1e-6);
        assert!((s2.total_rx_bytes_per_sec - 2000.0).abs() < 1e-6);
        assert!((s2.total_tx_bytes_per_sec - 3000.0).abs() < 1e-6);

        // Zero elapsed time must yield 0.0 (never NaN/Inf).
        let s_zero = collector.poll_at(false, t0 + Duration::from_secs(2));
        assert!((find_iface(&s_zero, "enp130s0").rx_bytes_per_sec - 0.0).abs() < f64::EPSILON);

        // Counter reset (`curr < prev`) yields 0.0 and resets baseline cleanly.
        write_dev(
            "enp130s0: 500 5 0 0 0 0 0 0 600 6 0 0 0 0 0 0",
            "tailscale0: 9000 90 0 0 0 0 0 0 10000 100 0 0 0 0 0 0",
            "lo: 5000 50 0 0 0 0 0 0 5000 50 0 0 0 0 0 0",
        );
        let s3 = collector.poll_at(false, t0 + Duration::from_secs(3));
        assert!((find_iface(&s3, "enp130s0").rx_bytes_per_sec - 0.0).abs() < f64::EPSILON);
        assert!((find_iface(&s3, "enp130s0").tx_bytes_per_sec - 0.0).abs() < f64::EPSILON);

        // Tick after reset computes delta from new baseline.
        write_dev(
            "enp130s0: 1500 15 0 0 0 0 0 0 2600 26 0 0 0 0 0 0",
            "tailscale0: 9000 90 0 0 0 0 0 0 10000 100 0 0 0 0 0 0",
            "lo: 5000 50 0 0 0 0 0 0 5000 50 0 0 0 0 0 0",
        );
        let s4 = collector.poll_at(false, t0 + Duration::from_secs(4));
        assert!((find_iface(&s4, "enp130s0").rx_bytes_per_sec - 1000.0).abs() < 1e-6);
        assert!((find_iface(&s4, "enp130s0").tx_bytes_per_sec - 2000.0).abs() < 1e-6);
    }

    #[test]
    fn classifies_physical_wifi_vpn_bridge_virtual_and_loopback_interfaces() {
        let physical_eth = SysfsClassHints {
            backing: DeviceBacking::Physical,
            arphrd_type: Some(ARPHRD_ETHER),
            has_wireless: false,
            has_bridge: false,
        };
        let physical_wifi = SysfsClassHints {
            backing: DeviceBacking::Physical,
            arphrd_type: Some(ARPHRD_ETHER),
            has_wireless: true,
            has_bridge: false,
        };
        let virtual_ether = SysfsClassHints {
            backing: DeviceBacking::Virtual,
            arphrd_type: Some(ARPHRD_ETHER),
            has_wireless: false,
            has_bridge: false,
        };
        let virtual_bridge = SysfsClassHints {
            backing: DeviceBacking::Virtual,
            arphrd_type: Some(ARPHRD_ETHER),
            has_wireless: false,
            has_bridge: true,
        };
        let arphrd_none = SysfsClassHints {
            backing: DeviceBacking::Virtual,
            arphrd_type: Some(ARPHRD_NONE),
            has_wireless: false,
            has_bridge: false,
        };
        let loopback = SysfsClassHints {
            backing: DeviceBacking::Virtual,
            arphrd_type: Some(ARPHRD_LOOPBACK),
            has_wireless: false,
            has_bridge: false,
        };

        // Physical NICs (visible by default).
        assert_eq!(
            classify_interface("enp130s0", physical_eth),
            (InterfaceKind::Ethernet, false, false)
        );
        assert_eq!(
            classify_interface("enp213s0", physical_eth),
            (InterfaceKind::Ethernet, false, false)
        );
        assert_eq!(
            classify_interface("wlp131s0f0", physical_wifi),
            (InterfaceKind::Wifi, false, false)
        );

        // Loopback.
        assert_eq!(
            classify_interface("lo", loopback),
            (InterfaceKind::Loopback, true, false)
        );

        // VPNs (is_vpn = true, is_virtual = true).
        for vpn in [
            "tailscale0",
            "wg0",
            "tun0",
            "tap0",
            "utun3",
            "nordlynx",
            "mullvad-us1",
            "proton0",
        ] {
            assert_eq!(
                classify_interface(vpn, arphrd_none),
                (InterfaceKind::Vpn, true, true),
                "expected VPN classification for {vpn}"
            );
        }
        // Arbitrary name with `type == 65534` (`ARPHRD_NONE`) is also classified as VPN.
        assert_eq!(
            classify_interface("corp0", arphrd_none),
            (InterfaceKind::Vpn, true, true)
        );

        // Software bridges (hidden by default: is_virtual = true, is_vpn = false).
        for bridge in ["docker0", "br-a1b2c3d4", "virbr0", "podman0"] {
            assert_eq!(
                classify_interface(bridge, virtual_bridge),
                (InterfaceKind::Bridge, true, false),
                "expected Bridge classification for {bridge}"
            );
        }
        // Bridge detected via sysfs `bridge` dir even for custom name.
        assert_eq!(
            classify_interface("mybridge", virtual_bridge),
            (InterfaceKind::Bridge, true, false)
        );

        // Container / virtual NICs (hidden by default: is_virtual = true, is_vpn = false).
        for virt in [
            "veth4f8a1b",
            "cni0",
            "flannel.1",
            "cali9a8b7c",
            "kube-ipvs0",
            "enp130s0.100",
        ] {
            assert_eq!(
                classify_interface(virt, virtual_ether),
                (InterfaceKind::Virtual, true, false),
                "expected Virtual classification for {virt}"
            );
        }
    }

    #[test]
    fn handles_speed_sentinels_and_refreshes_link_state_transitions_with_cached_topology() {
        assert_eq!(parse_speed_mbps(-1), None);
        assert_eq!(parse_speed_mbps(0), None);
        assert_eq!(parse_speed_mbps(65_535), None);
        assert_eq!(parse_speed_mbps(4_294_967_295), None);
        assert_eq!(parse_speed_mbps(1000), Some(1000));
        assert_eq!(parse_speed_mbps(2500), Some(2500));
        assert_eq!(parse_speed_mbps(10_000), Some(10_000));

        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        // Mirror Bonobo WS layout: enp130s0 up 1000M, enp213s0 down -1, wlp131s0f0 up (no speed).
        for fx in [
            SysIfaceFixture::ethernet("enp130s0", "up", Some("1000"), Some("1"), Some("igc")),
            SysIfaceFixture::ethernet("enp213s0", "down", Some("-1"), Some("0"), Some("igc")),
            SysIfaceFixture::wifi("wlp131s0f0", "up", Some("iwlwifi")),
            SysIfaceFixture::virtual_nic("veth01", Some("10000")),
        ] {
            setup_sys_iface(&sys_root, &fx);
        }

        let dev_path = proc_root.join("net").join("dev");
        write_file(
            &dev_path,
            &format!(
                "{PROC_NET_DEV_HEADER}\
                 enp130s0: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0\n\
                 enp213s0: 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0\n\
                 wlp131s0f0: 500 5 0 0 0 0 0 0 500 5 0 0 0 0 0 0\n\
                 veth01: 100 1 0 0 0 0 0 0 100 1 0 0 0 0 0 0\n"
            ),
        );

        let mut collector = NetCollector::with_roots(&proc_root, &sys_root);
        let t0 = Instant::now();
        let snap1 = collector.poll_at(false, t0);

        let eth1 = find_iface(&snap1, "enp130s0");
        assert_eq!(
            (eth1.link_state, eth1.carrier, eth1.speed_mbps),
            (LinkState::Up, Some(true), Some(1000))
        );
        assert_eq!(eth1.driver.as_deref(), Some("igc"));

        let eth2 = find_iface(&snap1, "enp213s0");
        assert_eq!(
            (eth2.link_state, eth2.carrier, eth2.speed_mbps),
            (LinkState::Down, Some(false), None)
        );

        let wifi = find_iface(&snap1, "wlp131s0f0");
        assert_eq!((wifi.kind, wifi.speed_mbps), (InterfaceKind::Wifi, None));
        assert_eq!(wifi.driver.as_deref(), Some("iwlwifi"));
        assert_eq!(snap1.primary_interface.as_deref(), Some("enp130s0"));

        // Plug cable into enp213s0, unplug enp130s0, and remove ephemeral veth01.
        write_file(&sys_root.join("class/net/enp130s0/operstate"), "down\n");
        write_file(&sys_root.join("class/net/enp130s0/carrier"), "0\n");
        write_file(&sys_root.join("class/net/enp130s0/speed"), "-1\n");
        write_file(&sys_root.join("class/net/enp213s0/operstate"), "up\n");
        write_file(&sys_root.join("class/net/enp213s0/carrier"), "1\n");
        write_file(&sys_root.join("class/net/enp213s0/speed"), "2500\n");
        write_file(
            &dev_path,
            &format!(
                "{PROC_NET_DEV_HEADER}\
                 enp130s0: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0\n\
                 enp213s0: 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0\n\
                 wlp131s0f0: 500 5 0 0 0 0 0 0 500 5 0 0 0 0 0 0\n"
            ),
        );

        let snap2 = collector.poll_at(false, t0 + Duration::from_secs(1));
        assert_eq!(find_iface(&snap2, "enp130s0").link_state, LinkState::Down);
        assert_eq!(find_iface(&snap2, "enp130s0").speed_mbps, None);
        assert_eq!(find_iface(&snap2, "enp213s0").link_state, LinkState::Up);
        assert_eq!(find_iface(&snap2, "enp213s0").speed_mbps, Some(2500));
        assert_eq!(snap2.primary_interface.as_deref(), Some("enp213s0"));
        assert!(!collector.meta_cache.contains_key("veth01"));
        assert!(!collector.prev_counters.contains_key("veth01"));
    }

    #[test]
    fn handles_zero_nic_empty_header_only_and_missing_proc_net_dev() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        // 1. Missing /proc/net/dev.
        let mut collector = NetCollector::with_roots(&proc_root, &sys_root);
        let missing = collector.poll(true);
        assert_eq!(missing.interfaces.len(), 0);
        assert!((missing.total_rx_bytes_per_sec - 0.0).abs() < f64::EPSILON);
        assert!(missing.primary_interface.is_none());

        // 2. Completely empty /proc/net/dev.
        let dev_path = proc_root.join("net").join("dev");
        write_file(&dev_path, "");
        let empty = collector.poll(false);
        assert_eq!(empty.interfaces.len(), 0);
        assert!(empty.primary_interface.is_none());

        // 3. Header-only /proc/net/dev (zero NICs).
        write_file(&dev_path, PROC_NET_DEV_HEADER);
        let header_only = collector.poll(false);
        assert_eq!(header_only.interfaces.len(), 0);
        assert!(header_only.primary_interface.is_none());
    }

    #[test]
    fn parses_proc_net_wireless_including_empty_bonobo_file_and_wext_dots() {
        // Header-only `/proc/net/wireless` as observed on Bonobo WS with `iwlwifi`.
        let empty_wireless = b"\
Inter-| sta-|   Quality        |   Discarded packets               | Missed | WE
 face | tus | link level noise |  nwid  crypt   frag  retry   misc | beacon | 22
";
        assert_eq!(parse_proc_net_wireless(empty_wireless).len(), 0);

        // Standard WEXT rows with trailing dots, unsigned dBm offset, and dBm-only fallback.
        let sample = b"\
Inter-| sta-|   Quality        |   Discarded packets               | Missed | WE
 face | tus | link level noise |  nwid  crypt   frag  retry   misc | beacon | 22
 wlp131s0f0: 0000   54.  -56.  -256        0      0      0      0      0        0
 wlan0: 0000   70   198.  -256        0      0      0      0      0        0
 wlan1: 0000    0   -75.  -256        0      0      0      0      0        0
";
        let parsed = parse_proc_net_wireless(sample);
        assert_eq!(parsed.len(), 3);

        let wlp = parsed.get("wlp131s0f0").expect("wlp131s0f0");
        assert_eq!(wlp.ssid, None);
        assert_eq!(wlp.signal_percent, Some(77)); // (54 * 100 + 35) / 70
        assert_eq!(wlp.signal_dbm, Some(-56));

        let wlan0 = parsed.get("wlan0").expect("wlan0");
        assert_eq!(wlan0.signal_percent, Some(100));
        assert_eq!(wlan0.signal_dbm, Some(-58)); // 198 - 256

        let wlan1 = parsed.get("wlan1").expect("wlan1");
        assert_eq!(wlan1.signal_percent, Some(50)); // (-75 + 100) * 2
        assert_eq!(wlan1.signal_dbm, Some(-75));
    }

    #[test]
    fn decodes_ssid_bytes_and_merges_cached_nm_wifi_with_procfs_fallback() {
        assert_eq!(
            decode_ssid_bytes(b"ATTWXFCdi2").as_deref(),
            Some("ATTWXFCdi2")
        );
        assert_eq!(
            decode_ssid_bytes("Café-5G".as_bytes()).as_deref(),
            Some("Café-5G")
        );
        assert_eq!(decode_ssid_bytes(b""), None);
        assert_eq!(decode_ssid_bytes(&[0, 0, 0, 0]), None);
        // Invalid UTF-8 bytes decode lossily without panicking.
        let lossy = decode_ssid_bytes(&[b'A', 0xff, b'B']).expect("lossy ssid");
        assert!(lossy.starts_with('A'));
        assert!(lossy.ends_with('B'));
        assert!(lossy.contains('\u{FFFD}'));

        let (nm_wifi, bssid) = build_nm_wifi_info(
            Some(&[65, 84, 84, 87, 88, 70, 67, 100, 105, 50]),
            Some(56),
            Some(5320),
            Some(1_170_000),
            Some(245_000),
            Some("78:BB:5C:87:F1:48"),
        );
        assert_eq!(nm_wifi.ssid.as_deref(), Some("ATTWXFCdi2"));
        assert_eq!(nm_wifi.signal_percent, Some(56));
        assert_eq!(nm_wifi.signal_dbm, None);
        assert_eq!(nm_wifi.frequency_mhz, Some(5320));
        // Prefers actual negotiated Device.Wireless.Bitrate over AP MaxBitrate.
        assert_eq!(nm_wifi.bitrate_kbps, Some(245_000));
        assert_eq!(bssid.as_deref(), Some("78:BB:5C:87:F1:48"));

        // Falls back to AP MaxBitrate when negotiated bitrate is 0 / unavailable.
        let (fallback_wifi, _) =
            build_nm_wifi_info(None, Some(70), Some(2437), Some(300_000), Some(0), None);
        assert_eq!(fallback_wifi.bitrate_kbps, Some(300_000));

        // End-to-end fixture merge: procfs supplies `signal_dbm`, NM cache supplies SSID/freq/bitrate.
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        setup_sys_iface(
            &sys_root,
            &SysIfaceFixture::wifi("wlp131s0f0", "up", Some("iwlwifi")),
        );
        write_file(
            &proc_root.join("net/dev"),
            &format!(
                "{PROC_NET_DEV_HEADER}\
                 wlp131s0f0: 5000 50 0 0 0 0 0 0 2000 20 0 0 0 0 0 0\n"
            ),
        );
        write_file(
            &proc_root.join("net/wireless"),
            "\
Inter-| sta-|   Quality        |   Discarded packets               | Missed | WE
 face | tus | link level noise |  nwid  crypt   frag  retry   misc | beacon | 22
 wlp131s0f0: 0000   54.  -58.  -256        0      0      0      0      0        0
",
        );

        let mut collector = NetCollector::with_roots(&proc_root, &sys_root);
        // First poll without NM cache falls back to `/proc/net/wireless`.
        let mut snap = collector.poll(true);
        let wifi_only_proc = snap.interfaces[0].wifi.as_ref().expect("procfs wifi");
        assert_eq!(wifi_only_proc.ssid, None);
        assert_eq!(wifi_only_proc.signal_percent, Some(77));
        assert_eq!(wifi_only_proc.signal_dbm, Some(-58));

        // Cache NM info and sync into existing snapshot: keeps procfs `signal_dbm` while enriching!
        collector.set_cached_wifi("wlp131s0f0", nm_wifi);
        collector.sync_cached_wifi(&mut snap);
        let merged = snap.interfaces[0].wifi.as_ref().expect("merged wifi");
        assert_eq!(merged.ssid.as_deref(), Some("ATTWXFCdi2"));
        assert_eq!(merged.signal_percent, Some(56));
        assert_eq!(merged.signal_dbm, Some(-58));
        assert_eq!(merged.frequency_mhz, Some(5320));
        assert_eq!(merged.bitrate_kbps, Some(245_000));

        // Primary interface falls back to Wi-Fi when it is the only active physical NIC.
        assert_eq!(snap.primary_interface.as_deref(), Some("wlp131s0f0"));
    }

    #[cfg(feature = "dbus")]
    #[test]
    fn parses_network_manager_ap_property_map_values() {
        use zbus::{OwnedVariant, Variant};

        let mut props: HashMap<String, OwnedVariant> = HashMap::new();
        props.insert(
            String::from("Ssid"),
            OwnedVariant::try_from(Variant::from(vec![
                65_u8, 84, 84, 87, 88, 70, 67, 100, 105, 50,
            ]))
            .expect("ssid owned variant"),
        );
        props.insert(String::from("Strength"), OwnedVariant::from(59_u8));
        props.insert(String::from("Frequency"), OwnedVariant::from(5320_u32));
        props.insert(
            String::from("MaxBitrate"),
            OwnedVariant::from(1_170_000_u32),
        );
        props.insert(
            String::from("HwAddress"),
            OwnedVariant::try_from(Variant::from("78:BB:5C:87:F1:48"))
                .expect("hwaddr owned variant"),
        );

        let (wifi, bssid) = parse_nm_ap_properties(props, Some(245_000));
        assert_eq!(wifi.ssid.as_deref(), Some("ATTWXFCdi2"));
        assert_eq!(wifi.signal_percent, Some(59));
        assert_eq!(wifi.signal_dbm, None);
        assert_eq!(wifi.frequency_mhz, Some(5320));
        assert_eq!(wifi.bitrate_kbps, Some(245_000));
        assert_eq!(bssid.as_deref(), Some("78:BB:5C:87:F1:48"));
    }

    #[test]
    fn polls_live_linux_proc_net_dev_without_panicking() {
        if !Path::new("/proc/net/dev").exists() {
            return;
        }
        let mut collector = NetCollector::new();
        let snap = collector.poll(true);
        assert!(
            snap.interfaces
                .iter()
                .any(|i| i.name == "lo" && i.kind == InterfaceKind::Loopback && i.is_virtual)
        );
    }

    #[test]
    fn primary_interface_is_none_when_all_physical_links_are_down() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        setup_sys_iface(
            &sys_root,
            &SysIfaceFixture::ethernet("enp130s0", "down", Some("-1"), Some("0"), Some("igc")),
        );
        setup_sys_iface(&sys_root, &SysIfaceFixture::vpn("tailscale0"));
        setup_sys_iface(&sys_root, &SysIfaceFixture::loopback());

        write_file(
            &proc_root.join("net/dev"),
            &format!(
                "{PROC_NET_DEV_HEADER}\
                 enp130s0: 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0\n\
                 tailscale0: 100 1 0 0 0 0 0 0 100 1 0 0 0 0 0 0\n\
                 lo: 100 1 0 0 0 0 0 0 100 1 0 0 0 0 0 0\n"
            ),
        );

        let mut collector = NetCollector::with_roots(&proc_root, &sys_root);
        let snap = collector.poll(false);
        assert_eq!(snap.primary_interface, None);
    }

    #[test]
    fn sync_cached_wifi_clears_stale_nm_ssid_after_disconnect() {
        let mut collector = NetCollector::new();
        collector.dbus_wifi_synced = true;

        let mut snap = NetworkSnapshot {
            interfaces: vec![NetworkInterfaceSnapshot {
                name: String::from("wlp131s0f0"),
                kind: InterfaceKind::Wifi,
                wifi: Some(WifiInfo {
                    ssid: Some(String::from("OldWifi")),
                    signal_percent: Some(60),
                    signal_dbm: None,
                    frequency_mhz: Some(5320),
                    bitrate_kbps: Some(866_700),
                }),
                ..Default::default()
            }],
            ..Default::default()
        };

        collector.sync_cached_wifi(&mut snap);
        assert_eq!(snap.interfaces[0].wifi, None);
    }

    #[test]
    fn replace_cached_wifi_updates_iterator_and_clears_disconnected_interfaces() {
        let mut collector = NetCollector::new();
        collector.replace_cached_wifi([(
            String::from("wlp131s0f0"),
            WifiInfo {
                ssid: Some(String::from("PulseWiFi")),
                signal_percent: Some(74),
                ..Default::default()
            },
        )]);

        let entries: Vec<_> = collector.cached_wifi_iter().collect();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "wlp131s0f0");
        assert_eq!(entries[0].1.ssid.as_deref(), Some("PulseWiFi"));

        // Replacing with an empty iterator clears cache and triggers disconnect cleanup on sync.
        collector.replace_cached_wifi(std::iter::empty());
        assert_eq!(collector.cached_wifi_iter().count(), 0);

        let mut snap = NetworkSnapshot {
            interfaces: vec![NetworkInterfaceSnapshot {
                name: String::from("wlp131s0f0"),
                kind: InterfaceKind::Wifi,
                wifi: Some(WifiInfo {
                    ssid: Some(String::from("PulseWiFi")),
                    signal_percent: Some(74),
                    ..Default::default()
                }),
                ..Default::default()
            }],
            ..Default::default()
        };
        collector.sync_cached_wifi(&mut snap);
        assert_eq!(snap.interfaces[0].wifi, None);
    }

    #[cfg(feature = "dbus")]
    #[test]
    fn recognises_network_manager_absent_errors() {
        let err = zbus::Error::FDO(Box::new(zbus::fdo::Error::ServiceUnknown(String::from(
            "org.freedesktop.NetworkManager",
        ))));
        assert!(is_nm_absent_error(&err));

        let no_owner = zbus::Error::FDO(Box::new(zbus::fdo::Error::NameHasNoOwner(String::from(
            "org.freedesktop.NetworkManager",
        ))));
        assert!(is_nm_absent_error(&no_owner));

        let other = zbus::Error::IncorrectType;
        assert!(!is_nm_absent_error(&other));
    }

    #[cfg(feature = "dbus")]
    #[tokio::test]
    async fn refresh_wifi_dbus_handles_live_system_bus_gracefully() {
        let Ok(conn) = zbus::Connection::system().await else {
            return;
        };
        let mut collector = NetCollector::new();
        collector
            .refresh_wifi_dbus(&conn)
            .await
            .expect("refresh_wifi_dbus succeeds or handles absent NM gracefully");
        let mut snap = collector.poll(true);
        collector.sync_cached_wifi(&mut snap);
        // If any Wi-Fi interface has cached NM metadata, verify BSSID/SSID invariants.
        for iface in &snap.interfaces {
            if iface.kind == InterfaceKind::Wifi
                && let Some(wifi) = &iface.wifi
                && let Some(sig) = wifi.signal_percent
            {
                assert!(sig <= 100);
            }
        }
    }
}

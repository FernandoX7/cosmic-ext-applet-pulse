// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 6 collector: Block device I/O (`/proc/diskstats`), mounted filesystem usage
//! (`/proc/self/mounts` + `rustix::fs::statvfs`), and 60s TTL-cached `UDisks2` `NVMe`/ATA SMART
//! health.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rustix::fs::{StatVfs, StatVfsMountFlags, statvfs};

use crate::bus_tier::{DEFAULT_SMART_TTL, TtlCache};
use crate::fd_reader::{
    DEFAULT_STACK_BUF_SIZE, PersistentFile, parse_u64_ascii, read_file_all_into,
    read_sysfs_trimmed, read_sysfs_u64, split_ascii_whitespace, split_lines,
};
use crate::snapshot::{
    DiskIoSnapshot, DiskKind, MountSnapshot, SmartHealthSnapshot, StorageSnapshot,
};

/// Linux kernel sector size in bytes for `/proc/diskstats` and `/sys/block/*/size`.
const SECTOR_BYTES: u64 = 512;

/// Zero-Kelvin offset to degrees Celsius.
#[cfg(any(feature = "dbus", test))]
const KELVIN_OFFSET: f64 = 273.15;

#[cfg(feature = "dbus")]
const UDISKS2_SERVICE: &str = "org.freedesktop.UDisks2";
#[cfg(feature = "dbus")]
const UDISKS2_ROOT_PATH: &str = "/org/freedesktop/UDisks2";
#[cfg(feature = "dbus")]
const DBUS_OBJECT_MANAGER_IFACE: &str = "org.freedesktop.DBus.ObjectManager";
#[cfg(feature = "dbus")]
const UDISKS2_BLOCK_IFACE: &str = "org.freedesktop.UDisks2.Block";
#[cfg(feature = "dbus")]
const UDISKS2_PARTITION_IFACE: &str = "org.freedesktop.UDisks2.Partition";
#[cfg(feature = "dbus")]
const UDISKS2_DRIVE_IFACE: &str = "org.freedesktop.UDisks2.Drive";
#[cfg(feature = "dbus")]
const UDISKS2_NVME_CTRL_IFACE: &str = "org.freedesktop.UDisks2.NVMe.Controller";
#[cfg(feature = "dbus")]
const UDISKS2_ATA_IFACE: &str = "org.freedesktop.UDisks2.Drive.Ata";

/// Raw cumulative counters parsed from a single `/proc/diskstats` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DiskStatSample {
    reads_completed: u64,
    sectors_read: u64,
    writes_completed: u64,
    sectors_written: u64,
    io_in_progress: u64,
    time_doing_io_ms: u64,
}

/// Cached per-device static metadata read on demand from `/sys/block/<name>`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DiskStaticMeta {
    model: Option<String>,
    dm_name: Option<String>,
    backing_disks: Vec<String>,
    kind: DiskKind,
    size_bytes: u64,
    is_partition: bool,
}

/// Parsed entry from `/proc/self/mounts` or `/proc/mounts` prior to `statvfs`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RawMountEntry {
    device: String,
    mount_point: String,
    fs_type: String,
    read_only: bool,
}

/// Stateful read-only storage, filesystem mount, and `UDisks2` SMART telemetry collector.
#[derive(Debug)]
pub struct StorageCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    in_flatpak: bool,
    diskstats_file: PersistentFile,
    diskstats_buf: Vec<u8>,
    mounts_buf: Vec<u8>,
    poll_generation: u64,
    prev_diskstats: HashMap<String, (u64, DiskStatSample)>,
    prev_poll_at: Option<Instant>,
    disk_meta_cache: HashMap<String, DiskStaticMeta>,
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
        let proc_root = proc_root.into();
        let sys_root = sys_root.into();
        let diskstats_file = PersistentFile::new_lazy(proc_root.join("diskstats"));

        Self {
            proc_root,
            sys_root,
            in_flatpak: is_running_in_flatpak(),
            diskstats_file,
            diskstats_buf: Vec::with_capacity(DEFAULT_STACK_BUF_SIZE),
            mounts_buf: Vec::new(),
            poll_generation: 0,
            prev_diskstats: HashMap::new(),
            prev_poll_at: None,
            disk_meta_cache: HashMap::new(),
            smart_cache: TtlCache::new(DEFAULT_SMART_TTL),
        }
    }

    /// Overrides detected Flatpak sandbox status for deterministic testing.
    #[cfg(test)]
    #[must_use]
    const fn with_flatpak(mut self, in_flatpak: bool) -> Self {
        self.in_flatpak = in_flatpak;
        self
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

    /// Invalidates the cached `UDisks2` SMART health entries so the next refresh queries D-Bus
    /// immediately without waiting for the TTL window to elapse.
    pub fn invalidate_smart_cache(&mut self) {
        self.smart_cache.invalidate();
    }

    /// Polls Hot-Tier `/proc/diskstats` and optional Warm-Tier `/proc/mounts` + `statvfs`,
    /// attaching the most recently cached `UDisks2` SMART health entries.
    pub fn poll(&mut self, include_mounts: bool) -> StorageSnapshot {
        self.poll_at(include_mounts, Instant::now())
    }

    /// Deterministic internal polling entry point parameterized by monotonic `now`.
    fn poll_at(&mut self, include_mounts: bool, now: Instant) -> StorageSnapshot {
        let disks = self.poll_diskstats_at(now);
        let mounts = if include_mounts {
            self.poll_mounts()
        } else {
            Vec::new()
        };

        StorageSnapshot {
            disks,
            mounts,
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
        conn: &zbus::Connection,
    ) -> Result<&[SmartHealthSnapshot], crate::TelemetryError> {
        let smart = query_udisks2_smart_dbus(conn).await?;
        self.smart_cache.set(smart);
        Ok(self.smart_cache.get_stale().map_or(&[], Vec::as_slice))
    }

    /// Reads `/proc/diskstats` via persistent FD (`pread64`) and computes throughput, IOPS,
    /// busy percentage, and cumulative byte counters for whole physical block devices.
    fn poll_diskstats_at(&mut self, now: Instant) -> Vec<DiskIoSnapshot> {
        if self
            .diskstats_file
            .read_all_into(&mut self.diskstats_buf)
            .is_err()
        {
            return Vec::new();
        }

        let elapsed_secs = self
            .prev_poll_at
            .map(|prev| now.saturating_duration_since(prev).as_secs_f64())
            .filter(|&secs| secs > 0.0);

        self.poll_generation = self.poll_generation.wrapping_add(1);
        let poll_gen = self.poll_generation;
        let mut disks = Vec::new();

        // Parse lines straight from the reused buffer with zero steady-state map key allocations.
        for line in split_lines(&self.diskstats_buf) {
            let Some((name, sample)) = parse_diskstats_line(line) else {
                continue;
            };
            if !is_whole_block_device_name(name) {
                continue;
            }

            // Optical drives (`sr*`) are checked dynamically so empty trays stay hidden while
            // newly inserted media appears without restarting the collector.
            let prev_sample = self.prev_diskstats.get(name).map(|&(_, prev)| prev);
            let snapshot = if name.starts_with("sr") {
                let fresh = read_disk_static_meta(&self.sys_root, name);
                if fresh.size_bytes == 0 || fresh.is_partition {
                    continue;
                }
                build_disk_io_snapshot(name, &fresh, sample, prev_sample, elapsed_secs)
            } else {
                if !self.disk_meta_cache.contains_key(name) {
                    let loaded = read_disk_static_meta(&self.sys_root, name);
                    self.disk_meta_cache.insert(name.to_owned(), loaded);
                }
                let Some(meta) = self.disk_meta_cache.get(name) else {
                    continue;
                };
                if meta.is_partition {
                    continue;
                }
                build_disk_io_snapshot(name, meta, sample, prev_sample, elapsed_secs)
            };

            if let Some(entry) = self.prev_diskstats.get_mut(name) {
                *entry = (poll_gen, sample);
            } else {
                self.prev_diskstats
                    .insert(name.to_owned(), (poll_gen, sample));
            }
            disks.push(snapshot);
        }

        // Prune removed / hot-unplugged devices so stale counters or cached metadata never leak.
        self.prev_diskstats
            .retain(|_, (seen_gen, _)| *seen_gen == poll_gen);
        self.disk_meta_cache
            .retain(|name, _| self.prev_diskstats.contains_key(name));
        self.prev_poll_at = Some(now);

        disks.sort_by(|a, b| a.name.cmp(&b.name));
        disks
    }

    /// Reads `/proc/self/mounts` (falling back to `/proc/mounts`) on demand, filters pseudo
    /// filesystems, deduplicates bind mounts, and queries capacities via `rustix::fs::statvfs`.
    fn poll_mounts(&mut self) -> Vec<MountSnapshot> {
        let self_mounts = self.proc_root.join("self/mounts");
        let fallback_mounts = self.proc_root.join("mounts");

        let read_ok = read_file_all_into(&self_mounts, &mut self.mounts_buf).is_ok()
            || read_file_all_into(&fallback_mounts, &mut self.mounts_buf).is_ok();
        if !read_ok {
            return Vec::new();
        }

        let raw_entries = parse_proc_mounts(&self.mounts_buf, self.in_flatpak);
        let deduped = deduplicate_mounts(raw_entries, self.in_flatpak);

        let mut mounts = Vec::with_capacity(deduped.len());
        for entry in deduped {
            let Ok(stat) = statvfs(entry.mount_point.as_str()) else {
                continue;
            };
            if let Some(snap) = mount_snapshot_from_statvfs(entry, &stat) {
                mounts.push(snap);
            }
        }
        mounts
    }
}

// ============================================================================
// Hot Tier: /proc/diskstats Parsing & Block Device Classification
// ============================================================================

/// Parses a single `/proc/diskstats` line directly from ASCII bytes without heap allocations.
fn parse_diskstats_line(line: &[u8]) -> Option<(&str, DiskStatSample)> {
    let mut tokens = split_ascii_whitespace(line);

    let _major = parse_u64_ascii(tokens.next()?)?;
    let _minor = parse_u64_ascii(tokens.next()?)?;
    let name = std::str::from_utf8(tokens.next()?).ok()?;
    if name.is_empty() {
        return None;
    }

    let reads_completed = parse_u64_ascii(tokens.next()?)?;
    let _reads_merged = parse_u64_ascii(tokens.next()?)?;
    let sectors_read = parse_u64_ascii(tokens.next()?)?;
    let _ms_reading = parse_u64_ascii(tokens.next()?)?;
    let writes_completed = parse_u64_ascii(tokens.next()?)?;
    let _writes_merged = parse_u64_ascii(tokens.next()?)?;
    let sectors_written = parse_u64_ascii(tokens.next()?)?;
    let _ms_writing = parse_u64_ascii(tokens.next()?)?;
    let io_in_progress = parse_u64_ascii(tokens.next()?)?;
    let time_doing_io_ms = parse_u64_ascii(tokens.next()?)?;

    Some((
        name,
        DiskStatSample {
            reads_completed,
            sectors_read,
            writes_completed,
            sectors_written,
            io_in_progress,
            time_doing_io_ms,
        },
    ))
}

/// Computes a [`DiskIoSnapshot`] from current and optional previous `/proc/diskstats` samples.
fn build_disk_io_snapshot(
    name: &str,
    meta: &DiskStaticMeta,
    current: DiskStatSample,
    previous: Option<DiskStatSample>,
    elapsed_secs: Option<f64>,
) -> DiskIoSnapshot {
    let total_bytes_read = current.sectors_read.saturating_mul(SECTOR_BYTES);
    let total_bytes_written = current.sectors_written.saturating_mul(SECTOR_BYTES);

    let (read_bytes_per_sec, write_bytes_per_sec, read_iops, write_iops, busy_percent) =
        if let (Some(prev), Some(secs)) = (previous, elapsed_secs) {
            let d_reads = current.reads_completed.saturating_sub(prev.reads_completed);
            let d_sectors_read = current.sectors_read.saturating_sub(prev.sectors_read);
            let d_writes = current
                .writes_completed
                .saturating_sub(prev.writes_completed);
            let d_sectors_written = current.sectors_written.saturating_sub(prev.sectors_written);
            let d_io_ms = current
                .time_doing_io_ms
                .saturating_sub(prev.time_doing_io_ms);

            #[allow(clippy::cast_precision_loss)]
            let read_bps = (d_sectors_read.saturating_mul(SECTOR_BYTES) as f64) / secs;
            #[allow(clippy::cast_precision_loss)]
            let write_bps = (d_sectors_written.saturating_mul(SECTOR_BYTES) as f64) / secs;
            #[allow(clippy::cast_precision_loss)]
            let r_iops = (d_reads as f64) / secs;
            #[allow(clippy::cast_precision_loss)]
            let w_iops = (d_writes as f64) / secs;
            #[allow(clippy::cast_precision_loss)]
            let busy_pct_f64 = ((d_io_ms as f64) / (secs * 1_000.0) * 100.0).clamp(0.0, 100.0);
            #[allow(clippy::cast_possible_truncation)]
            let busy_pct = busy_pct_f64 as f32;

            (read_bps, write_bps, r_iops, w_iops, Some(busy_pct))
        } else {
            (0.0, 0.0, 0.0, 0.0, None)
        };

    DiskIoSnapshot {
        name: name.to_owned(),
        model: meta.model.clone(),
        dm_name: meta.dm_name.clone(),
        backing_disks: meta.backing_disks.clone(),
        kind: meta.kind,
        size_bytes: meta.size_bytes,
        read_bytes_per_sec,
        write_bytes_per_sec,
        read_iops,
        write_iops,
        io_in_progress: current.io_in_progress,
        busy_percent,
        total_bytes_read,
        total_bytes_written,
    }
}

/// Returns `true` when `name` matches a whole Linux block device eligible for I/O monitoring,
/// excluding `loop*`, `ram*`, `zram*`, `nbd*`, legacy floppies, multipath sub-controllers, and
/// disk partitions (`nvme0n1p1`, `sda1`, `vda2`, `mmcblk0p1`, `mmcblk0boot0`, `md0p1`, etc.).
fn is_whole_block_device_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }

    // Explicitly excluded virtual / memory / loopback devices.
    if name.starts_with("loop")
        || name.starts_with("ram")
        || name.starts_with("zram")
        || name.starts_with("nbd")
    {
        return false;
    }
    if let Some(rest) = name.strip_prefix("fd")
        && is_non_empty_digits(rest)
    {
        return false;
    }

    // NVMe namespaces: keep `nvme<ctrl>n<ns>`, exclude `nvme0n1p1` and hidden multipath `nvme0c0n1`.
    if let Some(rest) = name.strip_prefix("nvme") {
        let (ctrl, after_ctrl) = split_leading_digits(rest);
        if ctrl.is_empty() {
            return false;
        }
        let Some(ns) = after_ctrl.strip_prefix('n') else {
            return false;
        };
        return is_non_empty_digits(ns);
    }

    // MMC/SD cards: keep `mmcblk<N>`, exclude `mmcblk0p1`, `mmcblk0boot0`, `mmcblk0rpmb`.
    if let Some(rest) = name.strip_prefix("mmcblk") {
        return is_non_empty_digits(rest);
    }

    // Device-mapper (`dm-0`), MD RAID (`md0`), optical (`sr0`), and bcache (`bcache0`).
    for prefix in ["dm-", "md", "sr", "bcache"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            return is_non_empty_digits(rest);
        }
    }

    // SCSI/SATA/USB (`sd*`), VirtIO (`vd*`), Xen (`xvd*`), IDE (`hd*`), DASD (`dasd*`):
    // whole devices consist purely of lowercase letters after the prefix; trailing digits are partitions.
    for prefix in ["xvd", "dasd", "sd", "vd", "hd"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            return !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_lowercase());
        }
    }

    // Fallback for uncommon whole devices (e.g. `pmem0`, `rbd0`): exclude `...p<digits>` partitions.
    !has_p_digit_partition_suffix(name)
}

fn is_non_empty_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn split_leading_digits(s: &str) -> (&str, &str) {
    let idx = s
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(s.len());
    s.split_at(idx)
}

fn has_p_digit_partition_suffix(name: &str) -> bool {
    let bytes = name.as_bytes();
    let mut i = bytes.len();
    while i > 0 && bytes[i - 1].is_ascii_digit() {
        i -= 1;
    }
    i < bytes.len() && i >= 2 && bytes[i - 1] == b'p' && bytes[i - 2].is_ascii_digit()
}

/// Reads static metadata for `name` from `<sys_root>/block/<name>` using open-on-demand helpers.
fn read_disk_static_meta(sys_root: &Path, name: &str) -> DiskStaticMeta {
    let block_dir = sys_root.join("block").join(name);
    let is_partition = block_dir.join("partition").exists();

    let size_bytes = read_sysfs_u64(block_dir.join("size"))
        .map_or(0, |sectors| sectors.saturating_mul(SECTOR_BYTES));

    let mut model_buf = [0_u8; 256];
    let dm_name = if name.starts_with("dm-") {
        read_sysfs_trimmed(block_dir.join("dm/name"), &mut model_buf)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    } else {
        None
    };

    let model = read_sysfs_trimmed(block_dir.join("device/model"), &mut model_buf)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            read_sysfs_trimmed(block_dir.join("device/name"), &mut model_buf)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        })
        .or_else(|| dm_name.clone());

    let rotational = read_sysfs_u64(block_dir.join("queue/rotational"));
    let kind = classify_disk_kind(name, rotational);
    let backing_disks = if kind == DiskKind::Virtual {
        resolve_backing_physical_disks(sys_root, name)
    } else {
        Vec::new()
    };

    DiskStaticMeta {
        model,
        dm_name,
        backing_disks,
        kind,
        size_bytes,
        is_partition,
    }
}

/// Recursively resolves `<sys_root>/block/<name>/slaves/*` for stacked virtual volumes
/// (Pop!_OS LUKS + LVM `dm-1` -> `dm-0` -> `nvme0n1p3` -> `nvme0n1`, MD RAID, bcache) into
/// deduplicated, sorted underlying whole-disk names.
fn resolve_backing_physical_disks(sys_root: &Path, root_name: &str) -> Vec<String> {
    const MAX_SLAVE_DEPTH: usize = 8;
    let mut visited = Vec::new();
    let mut stack = vec![(root_name.to_owned(), 0_usize)];
    let mut backing = Vec::new();

    while let Some((curr, depth)) = stack.pop() {
        if depth >= MAX_SLAVE_DEPTH || visited.iter().any(|v| v == &curr) {
            continue;
        }
        visited.push(curr.clone());

        let slaves_dir = sys_root.join("block").join(&curr).join("slaves");
        let Ok(entries) = std::fs::read_dir(&slaves_dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let os_name = entry.file_name();
            let Some(slave_name) = os_name.to_str() else {
                continue;
            };
            if slave_name.is_empty() {
                continue;
            }
            let whole = strip_partition_suffix_to_whole_disk(slave_name);
            let slave_has_slaves = sys_root
                .join("block")
                .join(whole)
                .join("slaves")
                .read_dir()
                .ok()
                .and_then(|mut it| it.next())
                .is_some();

            if slave_has_slaves {
                stack.push((whole.to_owned(), depth + 1));
            } else if !whole.starts_with("dm-")
                && !whole.starts_with("md")
                && !backing.iter().any(|b| b == whole)
            {
                backing.push(whole.to_owned());
            }
        }
    }

    backing.sort_unstable();
    backing
}

/// Strips a Linux partition suffix from a block device name (`nvme0n1p3` -> `nvme0n1`,
/// `mmcblk0p2` -> `mmcblk0`, `sda2` -> `sda`, `vda1` -> `vda`).
fn strip_partition_suffix_to_whole_disk(name: &str) -> &str {
    if has_p_digit_partition_suffix(name)
        && let Some(p_idx) = name.rfind('p')
    {
        return &name[..p_idx];
    }
    if (name.starts_with("sd")
        || name.starts_with("vd")
        || name.starts_with("xvd")
        || name.starts_with("hd"))
        && let Some(idx) = name.bytes().rposition(|b| !b.is_ascii_digit())
        && idx + 1 < name.len()
    {
        return &name[..=idx];
    }
    name
}

/// Classifies a block device into [`DiskKind`] from its name and `queue/rotational` sysfs flag.
fn classify_disk_kind(name: &str, rotational: Option<u64>) -> DiskKind {
    if name.starts_with("nvme") {
        return DiskKind::Nvme;
    }
    if name.starts_with("dm-")
        || name.starts_with("md")
        || name.starts_with("bcache")
        || name.starts_with("loop")
        || name.starts_with("zram")
        || name.starts_with("ram")
        || name.strip_prefix("zd").is_some_and(is_non_empty_digits)
    {
        return DiskKind::Virtual;
    }
    match rotational {
        Some(0) => DiskKind::Ssd,
        Some(1) => DiskKind::Hdd,
        _ if name.starts_with("vd") || name.starts_with("xvd") => DiskKind::Virtual,
        _ if name.starts_with("mmcblk") => DiskKind::Ssd,
        _ => DiskKind::Other,
    }
}

// ============================================================================
// Warm Tier: /proc/mounts Octal Unescaping, Filtering & statvfs
// ============================================================================

/// Detects whether the current process is executing inside a Flatpak sandbox.
fn is_running_in_flatpak() -> bool {
    std::env::var_os("FLATPAK_ID").is_some() || Path::new("/.flatpak-info").exists()
}

/// Returns `true` when `mount_point` ends with `suffix` or contains `<suffix>/` as a path segment.
fn has_path_segment_suffix(mount_point: &str, suffix: &str) -> bool {
    if mount_point.ends_with(suffix) {
        return true;
    }
    let mut rest = mount_point;
    while let Some(pos) = rest.find(suffix) {
        let after = &rest[pos + suffix.len()..];
        if after.starts_with('/') {
            return true;
        }
        rest = &rest[pos + suffix.len()..];
    }
    false
}

/// Returns `true` when `mount_point` is an internal Flatpak sandbox bind-mount target
/// (`/app`, `/usr`, `/etc`, `/run/host`, `/run/flatpak`, per-app `/var/{cache,config,data,tmp}`,
/// or user-home config/theme bind mounts under `/.config`, `/.var/app`, `/.local/share/{flatpak,
/// fonts,icons,themes}`, `/.fonts`, `/.icons`, `/.themes`) that should be hidden so host block
/// devices do not leak as container directories inside Flatpak.
fn is_flatpak_internal_mount(mount_point: &str) -> bool {
    const INTERNAL_PREFIXES: &[&str] = &[
        "/app",
        "/usr",
        "/etc",
        "/run/host",
        "/run/flatpak",
        "/var/cache",
        "/var/config",
        "/var/data",
        "/var/tmp",
    ];
    // Flatpak `--filesystem=xdg-config/...`, per-app `$HOME/.var/app`, and runtime theme/font
    // integration bind-mount host directories under `$HOME` dot-subdirectories.
    const HOME_INTERNAL_SUFFIXES: &[&str] = &[
        "/.config",
        "/.var/app",
        "/.local/share/flatpak",
        "/.local/share/fonts",
        "/.local/share/icons",
        "/.local/share/themes",
        "/.fonts",
        "/.icons",
        "/.themes",
    ];

    if INTERNAL_PREFIXES.iter().any(|&prefix| {
        mount_point == prefix
            || mount_point
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    }) {
        return true;
    }

    HOME_INTERNAL_SUFFIXES
        .iter()
        .any(|&suffix| has_path_segment_suffix(mount_point, suffix))
}

/// Parses `/proc/self/mounts` or `/proc/mounts` bytes, decoding octal escapes and filtering out
/// kernel/desktop pseudo-filesystems (plus container-internal bind-mount targets when `in_flatpak`).
fn parse_proc_mounts(bytes: &[u8], in_flatpak: bool) -> Vec<RawMountEntry> {
    let mut entries = Vec::new();

    for line in split_lines(bytes) {
        let mut tokens = split_ascii_whitespace(line);
        let (Some(dev_raw), Some(mnt_raw), Some(fs_raw), Some(opts_raw)) =
            (tokens.next(), tokens.next(), tokens.next(), tokens.next())
        else {
            continue;
        };

        let Ok(fs_type) = std::str::from_utf8(fs_raw) else {
            continue;
        };
        if is_pseudo_filesystem(fs_type) {
            continue;
        }

        let device = unescape_mount_field(dev_raw);
        let mount_point = unescape_mount_field(mnt_raw);
        if mount_point.is_empty() || (in_flatpak && is_flatpak_internal_mount(&mount_point)) {
            continue;
        }

        // Exact token check prevents matching `errors=remount-ro` on read-write filesystems.
        let read_only = opts_raw.split(|&b| b == b',').any(|opt| opt == b"ro");

        entries.push(RawMountEntry {
            device,
            mount_point,
            fs_type: fs_type.to_owned(),
            read_only,
        });
    }

    entries
}

/// Decodes Linux `/proc/mounts` octal escape sequences (`\040` -> `' '`, `\011` -> `'\t'`,
/// `\012` -> `'\n'`, `\134` -> `'\\'`, etc.) safely into UTF-8.
fn unescape_mount_field(raw: &[u8]) -> String {
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0_usize;

    while i < raw.len() {
        if raw[i] == b'\\' && i + 3 < raw.len() {
            let (a, b, c) = (raw[i + 1], raw[i + 2], raw[i + 3]);
            if matches!(a, b'0'..=b'3') && matches!(b, b'0'..=b'7') && matches!(c, b'0'..=b'7') {
                let decoded = ((a - b'0') << 6) | ((b - b'0') << 3) | (c - b'0');
                out.push(decoded);
                i += 4;
                continue;
            }
        }
        out.push(raw[i]);
        i += 1;
    }

    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// Returns `true` for Linux kernel, container, and desktop pseudo-filesystems that do not
/// represent user-facing local or mounted storage volumes.
fn is_pseudo_filesystem(fs_type: &str) -> bool {
    if fs_type.starts_with("cgroup") {
        return true;
    }

    matches!(
        fs_type,
        "proc"
            | "sysfs"
            | "tmpfs"
            | "devtmpfs"
            | "devpts"
            | "pstore"
            | "securityfs"
            | "debugfs"
            | "tracefs"
            | "efivarfs"
            | "autofs"
            | "fusectl"
            | "mqueue"
            | "hugetlbfs"
            | "squashfs"
            | "overlay"
            | "nsfs"
            | "rpc_pipefs"
            | "bpf"
            | "configfs"
            | "binfmt_misc"
            | "ramfs"
            | "selinuxfs"
            | "sockfs"
            | "pipefs"
            | "anon_inodefs"
            | "devfs"
            | "rootfs"
            | "fuse.gvfsd-fuse"
            | "fuse.portal"
            | "fuse.lxcfs"
            | "fuse.snapfuse"
            | "fuse.revokefs-fuse"
            | "fuse.rofiles-fuse"
            | "fuse.AppImage"
            | "fuse.squashfuse"
            | "fuse.fuse-overlayfs"
            | "erofs"
            // Network/remote filesystems must be skipped so synchronous `statvfs()` on a stale
            // or disconnected NAS/VPN share never freezes the `pulse-poller` OS thread.
            | "nfs"
            | "nfs4"
            | "cifs"
            | "smb3"
            | "smbfs"
            | "fuse.sshfs"
            | "fuse.rclone"
            | "fuse.kio-fuse"
    )
}

/// Collapses over-mounts (keeping the newest mount per mount point) and deduplicates bind mounts
/// sharing the same backing device (keeping the shortest canonical mount point).
///
/// When `in_flatpak` is `true`, container-internal bind-mount targets (`/app`, `/usr`, `/etc`,
/// `/run/host` and their subtrees) are filtered prior to deduplication so real host volumes win.
fn deduplicate_mounts(entries: Vec<RawMountEntry>, in_flatpak: bool) -> Vec<RawMountEntry> {
    // Pass 1: Later mounts at the exact same mount point shadow earlier ones.
    let mut by_mount_point: HashMap<String, RawMountEntry> = HashMap::new();
    for entry in entries {
        if in_flatpak && is_flatpak_internal_mount(&entry.mount_point) {
            continue;
        }
        by_mount_point.insert(entry.mount_point.clone(), entry);
    }

    // Pass 2: Collapse bind mounts / duplicate backing devices to their shortest mount path.
    let mut by_device: HashMap<String, RawMountEntry> = HashMap::new();
    let mut anonymous: Vec<RawMountEntry> = Vec::new();

    for entry in by_mount_point.into_values() {
        if entry.device.is_empty() || entry.device == "none" {
            anonymous.push(entry);
            continue;
        }

        match by_device.get(&entry.device) {
            Some(existing)
                if !is_more_canonical_mount(&entry.mount_point, &existing.mount_point) => {}
            _ => {
                by_device.insert(entry.device.clone(), entry);
            }
        }
    }

    let mut result: Vec<RawMountEntry> = by_device.into_values().chain(anonymous).collect();
    result.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));
    result
}

fn is_more_canonical_mount(candidate: &str, existing: &str) -> bool {
    (candidate.len(), candidate) < (existing.len(), existing)
}

/// Converts a [`RawMountEntry`] and [`StatVfs`] syscall result into a [`MountSnapshot`].
fn mount_snapshot_from_statvfs(entry: RawMountEntry, stat: &StatVfs) -> Option<MountSnapshot> {
    let block_size = if stat.f_frsize > 0 {
        stat.f_frsize
    } else {
        stat.f_bsize
    };
    let total_bytes = stat.f_blocks.saturating_mul(block_size);
    if total_bytes == 0 {
        return None;
    }

    let free_bytes = stat.f_bfree.saturating_mul(block_size);
    let available_bytes = stat.f_bavail.saturating_mul(block_size);
    let used_bytes = total_bytes.saturating_sub(free_bytes);

    #[allow(clippy::cast_precision_loss)]
    let usage_pct_f64 = ((used_bytes as f64) / (total_bytes as f64) * 100.0).clamp(0.0, 100.0);
    #[allow(clippy::cast_possible_truncation)]
    let usage_percent = usage_pct_f64 as f32;

    let read_only = entry.read_only || stat.f_flag.contains(StatVfsMountFlags::RDONLY);

    Some(MountSnapshot {
        device: entry.device,
        mount_point: entry.mount_point,
        fs_type: entry.fs_type,
        total_bytes,
        used_bytes,
        available_bytes,
        usage_percent,
        read_only,
    })
}

// ============================================================================
// Kelvin -> Celsius Conversion Helpers
// ============================================================================

/// Converts an integer Kelvin reading (`u16`) to degrees Celsius, returning `None` for the
/// `UDisks2` `0 K` unavailable sentinel.
#[cfg(any(feature = "dbus", test))]
fn kelvin_u16_to_celsius(kelvin: u16) -> Option<f32> {
    if kelvin == 0 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)]
    Some((f64::from(kelvin) - KELVIN_OFFSET) as f32)
}

/// Converts a floating-point Kelvin reading (`f64`, used by `UDisks2` ATA SMART) to degrees
/// Celsius, returning `None` for non-positive or non-finite values.
#[cfg(any(feature = "dbus", test))]
fn kelvin_f64_to_celsius(kelvin: f64) -> Option<f32> {
    if !kelvin.is_finite() || kelvin <= 0.0 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)]
    Some((kelvin - KELVIN_OFFSET) as f32)
}

// ============================================================================
// Cold Tier: UDisks2 NVMe & ATA SMART D-Bus Collection & Pure Parsers
// ============================================================================

/// Extracted `org.freedesktop.UDisks2.Drive` properties.
#[cfg(feature = "dbus")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct UdisksDriveMeta {
    model: Option<String>,
    serial: Option<String>,
    id: Option<String>,
    size_bytes: Option<u64>,
    rotation_rate: Option<i32>,
}

/// Queries `org.freedesktop.UDisks2` unprivileged via `ObjectManager::GetManagedObjects` and
/// `NVMe.Controller::SmartGetAttributes`, returning sorted SMART snapshots for `NVMe` & ATA drives.
#[cfg(feature = "dbus")]
async fn query_udisks2_smart_dbus(
    conn: &zbus::Connection,
) -> Result<Vec<SmartHealthSnapshot>, crate::TelemetryError> {
    let reply = conn
        .call_method(
            Some(UDISKS2_SERVICE),
            UDISKS2_ROOT_PATH,
            Some(DBUS_OBJECT_MANAGER_IFACE),
            "GetManagedObjects",
            &(),
        )
        .await?;
    let managed: zbus::fdo::ManagedObjects = reply.body().deserialize()?;

    let drive_to_block = map_drives_to_block_devices(&managed);

    let mut nvme_attrs_by_drive: HashMap<String, HashMap<String, zbus::OwnedVariant>> =
        HashMap::new();
    let empty_opts: HashMap<&str, zbus::Variant<'_>> = HashMap::new();

    for (path, ifaces) in &managed {
        if !ifaces.contains_key(UDISKS2_NVME_CTRL_IFACE) {
            continue;
        }
        if let Ok(msg) = conn
            .call_method(
                Some(UDISKS2_SERVICE),
                path.as_str(),
                Some(UDISKS2_NVME_CTRL_IFACE),
                "SmartGetAttributes",
                &empty_opts,
            )
            .await
            && let Ok(attrs) = msg
                .body()
                .deserialize::<HashMap<String, zbus::OwnedVariant>>()
        {
            nvme_attrs_by_drive.insert(path.as_str().to_owned(), attrs);
        }
    }

    Ok(build_smart_snapshots_from_managed(
        &managed,
        &drive_to_block,
        &nvme_attrs_by_drive,
    ))
}

/// Maps `UDisks2` drive object paths to their correlated whole Linux block device names
/// (e.g. `"/org/freedesktop/UDisks2/drives/..."` -> `"nvme0n1"`), ignoring partition objects.
#[cfg(feature = "dbus")]
fn map_drives_to_block_devices(managed: &zbus::fdo::ManagedObjects) -> HashMap<String, String> {
    let mut map: HashMap<String, String> = HashMap::new();

    for (obj_path, ifaces) in managed {
        // Partitions reference the same Drive object; ignore them so the whole disk always wins.
        if ifaces.contains_key(UDISKS2_PARTITION_IFACE) {
            continue;
        }
        let Some(block_props) = ifaces.get(UDISKS2_BLOCK_IFACE) else {
            continue;
        };
        let Some(drive_path) = block_props
            .get("Drive")
            .and_then(|v| variant_as_object_path(v))
            .filter(|p| !p.is_empty() && *p != "/")
        else {
            continue;
        };

        let device_name = block_props
            .get("Device")
            .and_then(|v| variant_as_c_bytes_string(v))
            .or_else(|| {
                block_props
                    .get("PreferredDevice")
                    .and_then(|v| variant_as_c_bytes_string(v))
            })
            .and_then(|dev| normalize_block_dev_name(&dev))
            .or_else(|| {
                obj_path
                    .as_str()
                    .rsplit('/')
                    .next()
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            });

        let Some(device_name) = device_name else {
            continue;
        };

        match map.get(drive_path) {
            Some(existing) if existing <= &device_name => {}
            _ => {
                map.insert(drive_path.to_owned(), device_name);
            }
        }
    }

    map
}

#[cfg(feature = "dbus")]
fn normalize_block_dev_name(raw_dev_path: &str) -> Option<String> {
    let trimmed = raw_dev_path.trim();
    let stripped = trimmed.strip_prefix("/dev/").unwrap_or(trimmed);
    let name = stripped.rsplit('/').next().unwrap_or(stripped);
    (!name.is_empty()).then(|| name.to_owned())
}

/// Pure, decoupled builder turning deserialized `UDisks2` `ManagedObjects` and optional
/// `SmartGetAttributes` dictionaries into deterministic [`SmartHealthSnapshot`] entries.
#[cfg(feature = "dbus")]
fn build_smart_snapshots_from_managed(
    managed: &zbus::fdo::ManagedObjects,
    drive_to_block: &HashMap<String, String>,
    nvme_attrs_by_drive: &HashMap<String, HashMap<String, zbus::OwnedVariant>>,
) -> Vec<SmartHealthSnapshot> {
    let mut snapshots = Vec::new();

    for (path, ifaces) in managed {
        let Some(drive_props) = ifaces.get(UDISKS2_DRIVE_IFACE) else {
            continue;
        };
        let drive_path = path.as_str();
        let meta = parse_udisks_drive_meta(drive_props);
        let device_name = drive_to_block.get(drive_path).cloned().unwrap_or_default();

        if let Some(nvme_props) = ifaces.get(UDISKS2_NVME_CTRL_IFACE) {
            let attrs = nvme_attrs_by_drive.get(drive_path);
            snapshots.push(parse_nvme_smart_snapshot(
                drive_path,
                &device_name,
                &meta,
                nvme_props,
                attrs,
            ));
        } else if let Some(ata_props) = ifaces.get(UDISKS2_ATA_IFACE)
            && let Some(ata_snap) =
                parse_ata_smart_snapshot(drive_path, &device_name, &meta, ata_props)
        {
            snapshots.push(ata_snap);
        }
    }

    snapshots.sort_by(|a, b| {
        a.device_name
            .cmp(&b.device_name)
            .then_with(|| a.drive_path.cmp(&b.drive_path))
    });
    snapshots
}

/// Extracts `org.freedesktop.UDisks2.Drive` properties (`Model`, `Serial`, `Size`, `RotationRate`, `Id`).
#[cfg(feature = "dbus")]
fn parse_udisks_drive_meta(props: &HashMap<String, zbus::OwnedVariant>) -> UdisksDriveMeta {
    let rotation_rate = props
        .get("RotationRate")
        .and_then(|v| variant_as_i64(v))
        .and_then(|n| i32::try_from(n).ok());

    UdisksDriveMeta {
        model: props
            .get("Model")
            .and_then(|v| variant_as_trimmed_string(v)),
        serial: props
            .get("Serial")
            .and_then(|v| variant_as_trimmed_string(v)),
        id: props.get("Id").and_then(|v| variant_as_trimmed_string(v)),
        size_bytes: props.get("Size").and_then(|v| variant_as_u64(v)),
        rotation_rate,
    }
}

/// Pure parser combining `org.freedesktop.UDisks2.NVMe.Controller` properties and
/// `SmartGetAttributes` dictionary into a [`SmartHealthSnapshot`].
#[cfg(feature = "dbus")]
fn parse_nvme_smart_snapshot(
    drive_path: &str,
    device_name: &str,
    meta: &UdisksDriveMeta,
    ctrl_props: &HashMap<String, zbus::OwnedVariant>,
    attrs: Option<&HashMap<String, zbus::OwnedVariant>>,
) -> SmartHealthSnapshot {
    let critical_warnings = ctrl_props
        .get("SmartCriticalWarning")
        .map_or_else(Vec::new, |v| variant_as_string_vec(v));

    let power_on_hours = ctrl_props
        .get("SmartPowerOnHours")
        .and_then(|v| variant_as_u64(v));

    let updated_unix_secs = ctrl_props
        .get("SmartUpdated")
        .and_then(|v| variant_as_u64(v))
        .filter(|&ts| ts > 0);

    let ctrl_temp_c = ctrl_props
        .get("SmartTemperature")
        .and_then(|v| variant_as_u16(v))
        .and_then(kelvin_u16_to_celsius);

    let temp_sensors_c = attrs.map_or_else(Vec::new, parse_nvme_temp_sensors);
    let temperature_celsius = ctrl_temp_c.or_else(|| temp_sensors_c.first().copied());

    let percentage_used = attrs.and_then(|m| m.get("percent_used").and_then(|v| variant_as_u8(v)));
    let available_spare_percent =
        attrs.and_then(|m| m.get("avail_spare").and_then(|v| variant_as_u8(v)));
    let spare_threshold_percent =
        attrs.and_then(|m| m.get("spare_thresh").and_then(|v| variant_as_u8(v)));
    let total_data_read_bytes =
        attrs.and_then(|m| m.get("total_data_read").and_then(|v| variant_as_u64(v)));
    let total_data_written_bytes =
        attrs.and_then(|m| m.get("total_data_written").and_then(|v| variant_as_u64(v)));
    let power_cycles = attrs.and_then(|m| m.get("power_cycles").and_then(|v| variant_as_u64(v)));
    let unsafe_shutdowns =
        attrs.and_then(|m| m.get("unsafe_shutdowns").and_then(|v| variant_as_u64(v)));
    let media_errors = attrs.and_then(|m| m.get("media_errors").and_then(|v| variant_as_u64(v)));

    // Require genuine SMART telemetry (non-zero SmartUpdated, temperature, warnings, or non-empty
    // attribute payload) rather than treating UDisks2's always-present empty `SmartCriticalWarning`
    // array on QEMU/USB drives as a false-positive "SMART OK".
    let has_smart_data = updated_unix_secs.is_some()
        || temperature_celsius.is_some()
        || !critical_warnings.is_empty()
        || attrs.is_some_and(|m| !m.is_empty());

    let healthy = has_smart_data.then_some(critical_warnings.is_empty());

    SmartHealthSnapshot {
        device_name: device_name.to_owned(),
        drive_path: drive_path.to_owned(),
        model: meta.model.clone(),
        serial: meta.serial.clone(),
        protocol: crate::snapshot::SmartProtocol::Nvme,
        healthy,
        temperature_celsius,
        power_on_hours,
        percentage_used,
        available_spare_percent,
        spare_threshold_percent,
        total_data_read_bytes,
        total_data_written_bytes,
        media_errors,
        unsafe_shutdowns,
        power_cycles,
        bad_sectors: None,
        critical_warnings,
        updated_unix_secs,
    }
}

/// Extracts non-zero `temp_sensors` Kelvin readings from `NVMe.Controller.SmartGetAttributes`
/// and converts them into degrees Celsius.
#[cfg(feature = "dbus")]
fn parse_nvme_temp_sensors(attrs: &HashMap<String, zbus::OwnedVariant>) -> Vec<f32> {
    let Some(raw) = attrs.get("temp_sensors") else {
        return Vec::new();
    };
    let zbus::Variant::Array(arr) = unwrap_variant(raw) else {
        return Vec::new();
    };

    arr.inner()
        .iter()
        .filter_map(|elem| variant_as_u16(elem))
        .filter_map(kelvin_u16_to_celsius)
        .collect()
}

/// Pure parser turning `org.freedesktop.UDisks2.Drive.Ata` properties into a
/// [`SmartHealthSnapshot`]. Returns `None` when `SmartSupported` is explicitly `false`.
#[cfg(feature = "dbus")]
fn parse_ata_smart_snapshot(
    drive_path: &str,
    device_name: &str,
    meta: &UdisksDriveMeta,
    ata_props: &HashMap<String, zbus::OwnedVariant>,
) -> Option<SmartHealthSnapshot> {
    let supported = ata_props
        .get("SmartSupported")
        .and_then(|v| variant_as_bool(v));
    if supported == Some(false) {
        return None;
    }

    let enabled = ata_props
        .get("SmartEnabled")
        .and_then(|v| variant_as_bool(v));

    let updated_unix_secs = ata_props
        .get("SmartUpdated")
        .and_then(|v| variant_as_u64(v))
        .filter(|&ts| ts > 0);

    let temperature_celsius = ata_props
        .get("SmartTemperature")
        .and_then(|v| variant_as_f64(v))
        .and_then(kelvin_f64_to_celsius);

    let power_on_hours = ata_props
        .get("SmartPowerOnSeconds")
        .and_then(|v| variant_as_u64(v))
        .filter(|&secs| secs > 0)
        .map(|secs| secs / 3_600);

    // UDisks2 uses signed `-1` as the unknown sentinel for bad sectors and failing attribute counts.
    let bad_sectors = ata_props
        .get("SmartNumBadSectors")
        .and_then(|v| variant_as_i64(v))
        .and_then(|n| u64::try_from(n).ok());

    let attrs_failing = ata_props
        .get("SmartNumAttributesFailing")
        .and_then(|v| variant_as_i64(v))
        .filter(|&n| n > 0);

    let attrs_failed_in_past = ata_props
        .get("SmartNumAttributesFailedInThePast")
        .and_then(|v| variant_as_i64(v))
        .filter(|&n| n > 0);

    let smart_failing = ata_props
        .get("SmartFailing")
        .and_then(|v| variant_as_bool(v));

    let mut critical_warnings = Vec::new();
    if smart_failing == Some(true) {
        critical_warnings.push(String::from("ata_smart_failing"));
    }
    if let Some(count) = attrs_failing {
        critical_warnings.push(format!("{count} SMART attribute(s) failing"));
    }
    if let Some(count) = attrs_failed_in_past {
        critical_warnings.push(format!("{count} SMART attribute(s) failed in the past"));
    }

    let healthy = if enabled == Some(false) {
        None
    } else if smart_failing == Some(true) || attrs_failing.is_some() {
        Some(false)
    } else if updated_unix_secs.is_some() {
        Some(true)
    } else {
        None
    };

    Some(SmartHealthSnapshot {
        device_name: device_name.to_owned(),
        drive_path: drive_path.to_owned(),
        model: meta.model.clone(),
        serial: meta.serial.clone(),
        protocol: crate::snapshot::SmartProtocol::Ata,
        healthy,
        temperature_celsius,
        power_on_hours,
        percentage_used: None,
        available_spare_percent: None,
        spare_threshold_percent: None,
        total_data_read_bytes: None,
        total_data_written_bytes: None,
        media_errors: None,
        unsafe_shutdowns: None,
        power_cycles: None,
        bad_sectors,
        critical_warnings,
        updated_unix_secs,
    })
}

// ============================================================================
// Flexible zbus Variant Extractors (Handles Varying D-Bus Integer Widths)
// ============================================================================

#[cfg(feature = "dbus")]
fn unwrap_variant<'a>(mut v: &'a zbus::Variant<'a>) -> &'a zbus::Variant<'a> {
    while let zbus::Variant::Variant(inner) = v {
        v = inner;
    }
    v
}

#[cfg(feature = "dbus")]
fn variant_as_u64(v: &zbus::Variant<'_>) -> Option<u64> {
    match unwrap_variant(v) {
        zbus::Variant::U8(n) => Some(u64::from(*n)),
        zbus::Variant::U16(n) => Some(u64::from(*n)),
        zbus::Variant::U32(n) => Some(u64::from(*n)),
        zbus::Variant::U64(n) => Some(*n),
        zbus::Variant::I16(n) => u64::try_from(*n).ok(),
        zbus::Variant::I32(n) => u64::try_from(*n).ok(),
        zbus::Variant::I64(n) => u64::try_from(*n).ok(),
        _ => None,
    }
}

#[cfg(feature = "dbus")]
fn variant_as_i64(v: &zbus::Variant<'_>) -> Option<i64> {
    match unwrap_variant(v) {
        zbus::Variant::I16(n) => Some(i64::from(*n)),
        zbus::Variant::I32(n) => Some(i64::from(*n)),
        zbus::Variant::I64(n) => Some(*n),
        zbus::Variant::U8(n) => Some(i64::from(*n)),
        zbus::Variant::U16(n) => Some(i64::from(*n)),
        zbus::Variant::U32(n) => Some(i64::from(*n)),
        zbus::Variant::U64(n) => i64::try_from(*n).ok(),
        _ => None,
    }
}

#[cfg(feature = "dbus")]
fn variant_as_u16(v: &zbus::Variant<'_>) -> Option<u16> {
    variant_as_u64(v).and_then(|n| u16::try_from(n).ok())
}

#[cfg(feature = "dbus")]
fn variant_as_u8(v: &zbus::Variant<'_>) -> Option<u8> {
    variant_as_u64(v).map(|n| u8::try_from(n).unwrap_or(u8::MAX))
}

#[cfg(feature = "dbus")]
fn variant_as_f64(v: &zbus::Variant<'_>) -> Option<f64> {
    match unwrap_variant(v) {
        zbus::Variant::F64(n) if n.is_finite() => Some(*n),
        zbus::Variant::U8(n) => Some(f64::from(*n)),
        zbus::Variant::U16(n) => Some(f64::from(*n)),
        zbus::Variant::U32(n) => Some(f64::from(*n)),
        zbus::Variant::I16(n) => Some(f64::from(*n)),
        zbus::Variant::I32(n) => Some(f64::from(*n)),
        zbus::Variant::U64(n) =>
        {
            #[allow(clippy::cast_precision_loss)]
            Some(*n as f64)
        }
        zbus::Variant::I64(n) =>
        {
            #[allow(clippy::cast_precision_loss)]
            Some(*n as f64)
        }
        _ => None,
    }
}

#[cfg(feature = "dbus")]
fn variant_as_bool(v: &zbus::Variant<'_>) -> Option<bool> {
    match unwrap_variant(v) {
        zbus::Variant::Bool(b) => Some(*b),
        _ => None,
    }
}

#[cfg(feature = "dbus")]
fn variant_as_trimmed_string(v: &zbus::Variant<'_>) -> Option<String> {
    match unwrap_variant(v) {
        zbus::Variant::Str(s) => {
            let trimmed = s.as_str().trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        _ => None,
    }
}

#[cfg(feature = "dbus")]
fn variant_as_object_path<'a>(v: &'a zbus::Variant<'a>) -> Option<&'a str> {
    match unwrap_variant(v) {
        zbus::Variant::ObjectPath(p) => Some(p.as_str()),
        zbus::Variant::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

#[cfg(feature = "dbus")]
fn variant_as_string_vec(v: &zbus::Variant<'_>) -> Vec<String> {
    let zbus::Variant::Array(arr) = unwrap_variant(v) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(arr.len());
    for i in 0..arr.len() {
        if let Ok(Some(s)) = arr.get::<&str>(i) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_owned());
            }
        }
    }
    out
}

#[cfg(feature = "dbus")]
fn variant_as_c_bytes_string(v: &zbus::Variant<'_>) -> Option<String> {
    let zbus::Variant::Array(arr) = unwrap_variant(v) else {
        return None;
    };
    let mut bytes = Vec::with_capacity(arr.len());
    for i in 0..arr.len() {
        let Ok(Some(b)) = arr.get::<u8>(i) else {
            return None;
        };
        if b == 0 {
            break;
        }
        bytes.push(b);
    }
    if bytes.is_empty() {
        return None;
    }
    Some(
        String::from_utf8(bytes)
            .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
    )
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn write_fixture(path: &Path, content: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create fixture parent dir");
        }
        fs::write(path, content).expect("write fixture file");
    }

    #[test]
    fn filters_whole_block_devices_and_excludes_loops_zram_and_partitions() {
        // Whole physical & mapped devices to keep.
        for kept in [
            "nvme0n1", "nvme1n1", "nvme12n2", "sda", "sdb", "sdaa", "vda", "xvda", "hda",
            "mmcblk0", "mmcblk1", "dm-0", "dm-12", "md0", "md127", "sr0", "bcache0", "pmem0",
        ] {
            assert!(
                is_whole_block_device_name(kept),
                "expected `{kept}` to be kept as a whole block device"
            );
        }

        // Virtual noise & partitions to exclude.
        for excluded in [
            "",
            "loop0",
            "loop7",
            "ram0",
            "ram15",
            "zram0",
            "zram1",
            "nbd0",
            "fd0",
            "nvme0",
            "nvme0n1p1",
            "nvme1n1p3",
            "nvme0c0n1",
            "nvme0c0n1p1",
            "sda1",
            "sda12",
            "sdaa2",
            "vda1",
            "xvda1",
            "hda3",
            "mmcblk0p1",
            "mmcblk0boot0",
            "mmcblk0rpmb",
            "dm-0p1",
            "md0p1",
            "bcache0p1",
            "pmem0p1",
        ] {
            assert!(
                !is_whole_block_device_name(excluded),
                "expected `{excluded}` to be excluded"
            );
        }
    }

    #[test]
    fn parses_diskstats_and_computes_throughput_iops_and_busy_deltas() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        // Populate mock sysfs metadata for nvme0n1, sda (HDD), dm-0, empty sr0, and non-empty sr1.
        write_fixture(
            &sys_root.join("block/nvme0n1/device/model"),
            b"Samsung SSD 970 EVO Plus 2TB            \n",
        );
        write_fixture(&sys_root.join("block/nvme0n1/size"), b"3907029168\n");
        write_fixture(&sys_root.join("block/nvme0n1/queue/rotational"), b"0\n");

        write_fixture(&sys_root.join("block/sda/device/model"), b"WDC WD40EFAX\n");
        write_fixture(&sys_root.join("block/sda/size"), b"7814037168\n");
        write_fixture(&sys_root.join("block/sda/queue/rotational"), b"1\n");

        write_fixture(&sys_root.join("block/dm-0/size"), b"2097152\n");
        write_fixture(&sys_root.join("block/sr0/size"), b"0\n");
        write_fixture(&sys_root.join("block/sr1/size"), b"1048576\n");

        let tick1 = "\
   7       0 loop0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
 251       0 zram0 88 0 2872 0 1 0 8 0 0 0 0 0 0 0 0 0 0
 259       0 nvme0n1 1000 10 2000 50 500 5 1000 40 2 500 900 0 0 0 0 0 0
 259       1 nvme0n1p1 900 10 1800 45 450 5 900 35 0 400 800 0 0 0 0 0 0
   8       0 sda 200 0 400 10 100 0 200 10 0 100 200
   8       1 sda1 200 0 400 10 100 0 200 10 0 100 200
 253       0 dm-0 10 0 20 1 5 0 10 1 0 10 20
  11       0 sr0 0 0 0 0 0 0 0 0 0 0 0
  11       1 sr1 5 0 10 1 0 0 0 0 0 5 5
";
        write_fixture(&proc_root.join("diskstats"), tick1.as_bytes());

        let mut collector = StorageCollector::with_roots(&proc_root, &sys_root);
        let t0 = Instant::now();
        let snap1 = collector.poll_at(false, t0);

        // Expect sorted whole devices: dm-0, nvme0n1, sda, sr1 (loop0, zram0, partitions, empty sr0 skipped).
        let names: Vec<&str> = snap1.disks.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, vec!["dm-0", "nvme0n1", "sda", "sr1"]);
        assert_eq!(snap1.mounts, Vec::new());

        let nvme_t0 = &snap1.disks[1];
        assert_eq!(
            nvme_t0.model.as_deref(),
            Some("Samsung SSD 970 EVO Plus 2TB")
        );
        assert_eq!(nvme_t0.kind, DiskKind::Nvme);
        assert_eq!(nvme_t0.size_bytes, 3_907_029_168 * 512);
        assert_eq!(nvme_t0.total_bytes_read, 2000 * 512);
        assert_eq!(nvme_t0.total_bytes_written, 1000 * 512);
        assert_eq!(nvme_t0.io_in_progress, 2);
        assert!(nvme_t0.busy_percent.is_none());
        assert!((nvme_t0.read_bytes_per_sec - 0.0).abs() < f64::EPSILON);

        let sda_t0 = &snap1.disks[2];
        assert_eq!(sda_t0.kind, DiskKind::Hdd);
        assert_eq!(sda_t0.model.as_deref(), Some("WDC WD40EFAX"));
        assert_eq!(snap1.disks[0].kind, DiskKind::Virtual);

        // Advance 2.0 seconds with +200 reads (+4000 sectors = 2,048,000 B),
        // +100 writes (+2000 sectors = 1,024,000 B), and +1000 ms busy time (= 50.0% busy).
        let tick2 = "\
   7       0 loop0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
 251       0 zram0 90 0 3000 0 2 0 16 0 0 0 0 0 0 0 0 0 0
 259       0 nvme0n1 1200 10 6000 90 600 5 3000 80 1 1500 2000 0 0 0 0 0 0
 259       1 nvme0n1p1 1100 10 5800 85 550 5 2900 75 0 1400 1900 0 0 0 0 0 0
   8       0 sda 200 0 400 10 100 0 200 10 0 100 200
 253       0 dm-0 10 0 20 1 5 0 10 1 0 10 20
  11       0 sr0 0 0 0 0 0 0 0 0 0 0 0
  11       1 sr1 5 0 10 1 0 0 0 0 0 5 5
";
        write_fixture(&proc_root.join("diskstats"), tick2.as_bytes());

        let snap2 = collector.poll_at(false, t0 + Duration::from_secs(2));
        let nvme_t1 = &snap2.disks[1];
        assert_eq!(nvme_t1.name, "nvme0n1");
        assert!((nvme_t1.read_bytes_per_sec - 1_024_000.0).abs() < 1e-3);
        assert!((nvme_t1.write_bytes_per_sec - 512_000.0).abs() < 1e-3);
        assert!((nvme_t1.read_iops - 100.0).abs() < 1e-3);
        assert!((nvme_t1.write_iops - 50.0).abs() < 1e-3);
        assert_eq!(nvme_t1.io_in_progress, 1);
        let busy = nvme_t1.busy_percent.expect("busy_percent computed");
        assert!((busy - 50.0).abs() < 0.01, "expected ~50%, got {busy}");
        assert_eq!(nvme_t1.total_bytes_read, 6000 * 512);
        assert_eq!(nvme_t1.total_bytes_written, 3000 * 512);

        // Hot-unplug `sda` and verify stale counters + cached metadata are pruned.
        let tick3 = "\
 259       0 nvme0n1 1200 10 6000 90 600 5 3000 80 0 1500 2000 0 0 0 0 0 0
";
        write_fixture(&proc_root.join("diskstats"), tick3.as_bytes());
        let snap3 = collector.poll_at(false, t0 + Duration::from_secs(3));
        assert_eq!(snap3.disks.len(), 1);
        assert_eq!(snap3.disks[0].name, "nvme0n1");
        assert!(!collector.prev_diskstats.contains_key("sda"));
        assert!(!collector.disk_meta_cache.contains_key("sda"));
    }

    #[test]
    fn sysfs_partition_marker_excludes_exotic_partition_entries() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        write_fixture(&sys_root.join("block/pmem0/size"), b"1024\n");
        write_fixture(&sys_root.join("block/pmem0s1/size"), b"512\n");
        write_fixture(&sys_root.join("block/pmem0s1/partition"), b"1\n");

        let diskstats = "\
 259       0 pmem0 10 0 20 1 5 0 10 1 0 10 20
 259       1 pmem0s1 10 0 20 1 5 0 10 1 0 10 20
";
        write_fixture(&proc_root.join("diskstats"), diskstats.as_bytes());

        let mut collector = StorageCollector::with_roots(&proc_root, &sys_root);
        let snap = collector.poll_at(false, Instant::now());
        assert_eq!(snap.disks.len(), 1);
        assert_eq!(snap.disks[0].name, "pmem0");
    }

    #[test]
    fn reads_live_proc_diskstats_and_mounts_cleanly() {
        let mut collector = StorageCollector::new();
        let snap = collector.poll(true);
        // Live Linux hosts should never expose loop/zram/partition entries in disks.
        for disk in &snap.disks {
            assert!(!disk.name.starts_with("loop"));
            assert!(!disk.name.starts_with("zram"));
            assert!(is_whole_block_device_name(&disk.name));
        }
        // Pseudo-filesystems must never leak into mounts.
        for mount in &snap.mounts {
            assert!(!is_pseudo_filesystem(&mount.fs_type));
            assert!(mount.total_bytes > 0);
        }
    }

    #[test]
    fn unescapes_proc_mounts_octal_sequences_and_deduplicates_bind_mounts() {
        assert_eq!(
            unescape_mount_field(br"/mnt/My\040Data\011Drive\13401"),
            "/mnt/My Data\tDrive\\01"
        );
        // Invalid or truncated escape sequences are preserved safely without panicking.
        assert_eq!(unescape_mount_field(br"/mnt/foo\999\"), r"/mnt/foo\999\");

        let raw = "\
proc /proc proc rw,nosuid,nodev,noexec,relatime 0 0
sysfs /sys sysfs rw,nosuid,nodev,noexec,relatime 0 0
tmpfs /run tmpfs rw,nosuid,nodev 0 0
cgroup2 /sys/fs/cgroup cgroup2 rw,nosuid,nodev,noexec 0 0
overlay /var/lib/docker/overlay2 overlay rw 0 0
squashfs /snap/core/1 squashfs ro 0 0
efivarfs /sys/firmware/efi/efivars efivarfs rw 0 0
portal /run/user/1000/doc fuse.portal rw 0 0
gvfsd-fuse /run/user/1000/gvfs fuse.gvfsd-fuse rw 0 0
/dev/nvme1n1p3 /var/lib/containers/bind ext4 rw,noatime 0 0
/dev/nvme1n1p3 / ext4 rw,noatime,errors=remount-ro 0 0
/dev/nvme0n1p1 /mnt/My\\040Backup ext4 ro,noatime 0 0
/dev/nvme1n1p1 /boot/efi vfat rw,relatime 0 0
";

        let parsed = parse_proc_mounts(raw.as_bytes(), false);
        assert_eq!(parsed.len(), 4);

        let deduped = deduplicate_mounts(parsed, false);
        assert_eq!(deduped.len(), 3);

        // `/` beats longer bind mount `/var/lib/containers/bind` for `/dev/nvme1n1p3`.
        assert_eq!(deduped[0].mount_point, "/");
        assert_eq!(deduped[0].device, "/dev/nvme1n1p3");
        assert!(
            !deduped[0].read_only,
            "errors=remount-ro must not mark rw mount as read-only"
        );

        assert_eq!(deduped[1].mount_point, "/boot/efi");
        assert!(!deduped[1].read_only);

        assert_eq!(deduped[2].mount_point, "/mnt/My Backup");
        assert!(deduped[2].read_only);
    }

    #[test]
    fn filters_flatpak_internal_bind_mounts_while_preserving_native_mounts() {
        let flatpak_mounts = "\
tmpfs / tmpfs rw,nosuid,nodev 0 0
proc /proc proc rw,nosuid,nodev,noexec 0 0
/dev/nvme1n1p3 /usr ext4 ro,relatime 0 0
/dev/nvme1n1p3 /usr/lib/GL/default ext4 ro,relatime 0 0
/dev/nvme1n1p3 /app ext4 ro,relatime 0 0
/dev/nvme1n1p3 /app/share/icons ext4 ro,relatime 0 0
/dev/nvme1n1p3 /etc ext4 ro,relatime 0 0
/dev/nvme1n1p3 /etc/resolv.conf ext4 ro,relatime 0 0
/dev/nvme1n1p3 /run/host ext4 ro,relatime 0 0
/dev/nvme1n1p3 /run/host/fonts ext4 ro,relatime 0 0
/dev/nvme1n1p3 /var/cache ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /var/config ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /var/data ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /var/tmp ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.config/cosmic ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.config/gtk-3.0 ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.config/gtk-4.0 ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.var/app/io.github.fernandox7.CosmicExtAppletPulse ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando ext4 rw,noatime 0 0
/dev/nvme0n1p1 /apps/data ext4 rw,noatime 0 0
/dev/sda1 /run/media/fernando/USB\\040Drive exfat rw,nosuid,nodev 0 0
";

        // Inside Flatpak: internal bind-mounts (/app, /usr, /etc, /run/host, /var/{cache,config,
        // data,tmp}, and $HOME/.config|/.var/app subtrees) are excluded BEFORE deduplication so
        // `/dev/nvme1n1p3` resolves to `/home/fernando` rather than `/usr` or `/var/tmp`, while
        // non-internal siblings (`/apps/data`, `/run/media/...`) stay.
        let flatpak_parsed = parse_proc_mounts(flatpak_mounts.as_bytes(), true);
        let flatpak_deduped = deduplicate_mounts(flatpak_parsed, true);
        let flatpak_points: Vec<&str> = flatpak_deduped
            .iter()
            .map(|e| e.mount_point.as_str())
            .collect();
        assert_eq!(
            flatpak_points,
            vec![
                "/apps/data",
                "/home/fernando",
                "/run/media/fernando/USB Drive"
            ]
        );
        assert_eq!(flatpak_deduped[1].device, "/dev/nvme1n1p3");

        // Default least-privilege Flatpak sandbox (no `--filesystem=home`/`host`) yields zero
        // mounts rather than leaking `/var/tmp` or `$HOME/.config/gtk-3.0`.
        let least_priv_flatpak_mounts = "\
tmpfs / tmpfs rw,nosuid,nodev 0 0
/dev/nvme1n1p3 /usr ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /app ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /etc/machine-id ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /var/cache ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /var/config ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /var/data ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /var/tmp ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.config/cosmic ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.config/gtk-3.0 ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.config/gtk-4.0 ext4 ro,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /home/fernando/.var/app/io.github.fernandox7.CosmicExtAppletPulse ext4 rw,nosuid,nodev,noatime 0 0
/dev/nvme1n1p3 /run/host/fonts ext4 ro,nosuid,nodev,noatime 0 0
";
        let least_priv_parsed = parse_proc_mounts(least_priv_flatpak_mounts.as_bytes(), true);
        let least_priv_deduped = deduplicate_mounts(least_priv_parsed, true);
        assert!(
            least_priv_deduped.is_empty(),
            "least-privilege Flatpak sandbox must not leak internal /var/* or /.config/* bind mounts, got: {least_priv_deduped:?}"
        );

        // Native mounts under `/var/tmp` or `/var/cache` remain preserved when `in_flatpak == false`.
        let native_var_mounts = "\
/dev/nvme1n1p2 / ext4 rw,noatime 0 0
/dev/nvme0n1p1 /var/tmp xfs rw,noatime 0 0
";
        let native_var = deduplicate_mounts(
            parse_proc_mounts(native_var_mounts.as_bytes(), false),
            false,
        );
        assert_eq!(
            native_var
                .iter()
                .map(|e| e.mount_point.as_str())
                .collect::<Vec<_>>(),
            vec!["/", "/var/tmp"]
        );

        // Direct deduplicate_mounts(..., true) also strips internal targets defensively.
        let raw_unfiltered = parse_proc_mounts(flatpak_mounts.as_bytes(), false);
        assert!(
            raw_unfiltered.iter().any(|e| e.mount_point == "/usr"),
            "native parse must keep /usr"
        );
        let deduped_defensive = deduplicate_mounts(raw_unfiltered, true);
        assert_eq!(
            deduped_defensive
                .iter()
                .map(|e| e.mount_point.as_str())
                .collect::<Vec<_>>(),
            vec![
                "/apps/data",
                "/home/fernando",
                "/run/media/fernando/USB Drive"
            ]
        );

        // Native (non-Flatpak) host with dedicated `/`, `/usr`, and `/etc/opt` partitions works cleanly.
        let native_mounts = "\
/dev/nvme1n1p2 / ext4 rw,noatime 0 0
/dev/nvme1n1p3 /usr ext4 ro,noatime 0 0
/dev/nvme0n1p1 /etc/opt ext4 rw,noatime 0 0
/dev/nvme0n1p2 /app btrfs rw,noatime 0 0
";
        let native_parsed = parse_proc_mounts(native_mounts.as_bytes(), false);
        let native_deduped = deduplicate_mounts(native_parsed, false);
        let native_points: Vec<&str> = native_deduped
            .iter()
            .map(|e| e.mount_point.as_str())
            .collect();
        assert_eq!(native_points, vec!["/", "/app", "/etc/opt", "/usr"]);

        // Collector honors `in_flatpak` flag end-to-end when polling mock mounts.
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");
        let real_mnt = dir.path().join("host_vol");
        fs::create_dir_all(&real_mnt).expect("create host_vol");
        let fixture = format!(
            "/dev/nvme1n1p3 /usr ext4 ro 0 0\n/dev/nvme1n1p3 {} ext4 rw 0 0\n",
            real_mnt.to_string_lossy()
        );
        write_fixture(&proc_root.join("mounts"), fixture.as_bytes());

        let mut flatpak_collector =
            StorageCollector::with_roots(&proc_root, &sys_root).with_flatpak(true);
        let flatpak_snap = flatpak_collector.poll(true);
        assert_eq!(flatpak_snap.mounts.len(), 1);
        assert_eq!(
            flatpak_snap.mounts[0].mount_point,
            real_mnt.to_string_lossy()
        );
    }

    #[test]
    fn polls_mounts_with_real_statvfs_on_tempdir_and_fallback_proc_mounts() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        // Create a real directory with a space in its name to verify octal unescaping + statvfs.
        let mount_dir = dir.path().join("data volume");
        fs::create_dir_all(&mount_dir).expect("create mount_dir");
        let escaped_mount = mount_dir.to_string_lossy().replace(' ', r"\040");

        // Write only `proc_root/mounts` (not `self/mounts`) to verify mock-fixture fallback.
        let mounts_content = format!(
            "\
tmpfs /run tmpfs rw 0 0
/dev/nvme0n1p1 {escaped_mount} ext4 rw,noatime,errors=remount-ro 0 0
/dev/nvme0n1p1 {escaped_mount}/nested_bind ext4 rw,noatime 0 0
/dev/sda9 /nonexistent/pulse_test_mount_xyz ext4 rw 0 0
"
        );
        write_fixture(&proc_root.join("mounts"), mounts_content.as_bytes());

        let mut collector = StorageCollector::with_roots(&proc_root, &sys_root);

        // Hot-tier poll(false) must skip mounts completely.
        let hot = collector.poll(false);
        assert_eq!(hot.mounts, Vec::new());

        // Warm-tier poll(true) parses mounts, unescapes space, skips nonexistent & bind duplicate,
        // and calls real `rustix::fs::statvfs`.
        let warm = collector.poll(true);
        assert_eq!(warm.mounts.len(), 1);
        let m = &warm.mounts[0];
        assert_eq!(m.device, "/dev/nvme0n1p1");
        assert_eq!(m.mount_point, mount_dir.to_string_lossy());
        assert_eq!(m.fs_type, "ext4");
        assert!(m.total_bytes > 0);
        assert!(m.used_bytes <= m.total_bytes);
        assert!(m.available_bytes <= m.total_bytes);
        assert!((0.0..=100.0).contains(&m.usage_percent));
    }

    #[test]
    fn kelvin_to_celsius_handles_zero_guard_and_conversions() {
        assert_eq!(kelvin_u16_to_celsius(0), None);
        let nvme_c = kelvin_u16_to_celsius(305).expect("305 K");
        assert!((nvme_c - 31.85).abs() < 0.01);
        let nvme_hot = kelvin_u16_to_celsius(320).expect("320 K");
        assert!((nvme_hot - 46.85).abs() < 0.01);

        assert_eq!(kelvin_f64_to_celsius(0.0), None);
        assert_eq!(kelvin_f64_to_celsius(-5.0), None);
        assert_eq!(kelvin_f64_to_celsius(f64::NAN), None);
        assert_eq!(kelvin_f64_to_celsius(f64::INFINITY), None);
        let ata_c = kelvin_f64_to_celsius(310.15).expect("310.15 K");
        assert!((ata_c - 37.0).abs() < 0.01);
    }

    #[test]
    fn ttl_cache_respects_60s_default_and_custom_ttl_and_attaches_stale_to_poll() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut collector = StorageCollector::with_roots(dir.path(), dir.path());

        assert!(collector.is_smart_cache_expired());
        assert_eq!(collector.smart_cache.ttl(), Duration::from_secs(60));

        let sample = vec![SmartHealthSnapshot {
            device_name: String::from("nvme0n1"),
            drive_path: String::from("/org/freedesktop/UDisks2/drives/TestDrive"),
            model: Some(String::from("Samsung SSD 970 EVO Plus 2TB")),
            healthy: Some(true),
            temperature_celsius: Some(46.85),
            ..Default::default()
        }];

        let t0 = Instant::now();
        collector.smart_cache.set_at(sample.clone(), t0);

        // Fresh at 59s, expired at 60s.
        assert!(
            !collector
                .smart_cache
                .is_expired_at(t0 + Duration::from_secs(59))
        );
        assert!(
            collector
                .smart_cache
                .is_expired_at(t0 + Duration::from_secs(60))
        );
        assert_eq!(collector.smart_cache.get_stale(), Some(&sample));

        // Even when TTL expires, `poll()` still attaches the stale cached SMART snapshot.
        let mut zero_ttl =
            StorageCollector::with_roots(dir.path(), dir.path()).with_smart_ttl(Duration::ZERO);
        zero_ttl.set_cached_smart(sample.clone());
        assert!(zero_ttl.is_smart_cache_expired());
        let snap = zero_ttl.poll(false);
        assert_eq!(snap.smart, sample);
    }

    #[cfg(feature = "dbus")]
    mod dbus_tests {
        use std::collections::HashMap;

        use zbus::names::OwnedInterfaceName;
        use zbus::{OwnedObjectPath, OwnedVariant, Variant};

        use super::*;
        use crate::snapshot::SmartProtocol;

        fn ov<T>(value: T) -> OwnedVariant
        where
            T: Into<Variant<'static>>,
        {
            OwnedVariant::try_from(value.into()).expect("convert to OwnedVariant")
        }

        fn ov_str(s: &str) -> OwnedVariant {
            OwnedVariant::try_from(Variant::from(s)).expect("str OwnedVariant")
        }

        fn ov_str_array(items: &[&str]) -> OwnedVariant {
            let mut arr = zbus::Array::new(&zbus::Signature::Str);
            for &item in items {
                arr.append(Variant::from(item)).expect("append str");
            }
            OwnedVariant::try_from(Variant::Array(arr)).expect("as OwnedVariant")
        }

        fn ov_u16_array(items: &[u16]) -> OwnedVariant {
            let mut arr = zbus::Array::new(&zbus::Signature::U16);
            for &item in items {
                arr.append(Variant::U16(item)).expect("append u16");
            }
            OwnedVariant::try_from(Variant::Array(arr)).expect("aq OwnedVariant")
        }

        fn ov_c_bytes(s: &str) -> OwnedVariant {
            let mut arr = zbus::Array::new(&zbus::Signature::U8);
            for b in s.bytes().chain(std::iter::once(0_u8)) {
                arr.append(Variant::U8(b)).expect("append byte");
            }
            OwnedVariant::try_from(Variant::Array(arr)).expect("ay OwnedVariant")
        }

        #[test]
        fn parses_nvme_smart_get_attributes_with_varying_integer_widths() {
            let drive_path = "/org/freedesktop/UDisks2/drives/Samsung_SSD_9100_PRO_4TB";

            let mut drive_props = HashMap::new();
            drive_props.insert(String::from("Model"), ov_str("Samsung SSD 9100 PRO 4TB "));
            drive_props.insert(String::from("Serial"), ov_str("S7YANJ0Y514848P"));
            drive_props.insert(String::from("Id"), ov_str("Samsung-SSD-9100-PRO-4TB"));
            drive_props.insert(String::from("Size"), ov(4_000_787_030_016_u64));
            drive_props.insert(String::from("RotationRate"), ov(0_i32));

            let meta = parse_udisks_drive_meta(&drive_props);
            assert_eq!(meta.model.as_deref(), Some("Samsung SSD 9100 PRO 4TB"));
            assert_eq!(meta.serial.as_deref(), Some("S7YANJ0Y514848P"));
            assert_eq!(meta.id.as_deref(), Some("Samsung-SSD-9100-PRO-4TB"));
            assert_eq!(meta.size_bytes, Some(4_000_787_030_016));
            assert_eq!(meta.rotation_rate, Some(0));

            let mut ctrl_props = HashMap::new();
            ctrl_props.insert(String::from("SmartTemperature"), ov(305_u16));
            ctrl_props.insert(String::from("SmartPowerOnHours"), ov(980_u64));
            ctrl_props.insert(String::from("SmartUpdated"), ov(1_796_841_765_u64));
            ctrl_props.insert(String::from("SmartCriticalWarning"), ov_str_array(&[]));

            // Mix u8 / u16 / u32 / u64 widths to prove graceful integer coercion.
            let mut attrs = HashMap::new();
            attrs.insert(String::from("percent_used"), ov(13_u8));
            attrs.insert(String::from("avail_spare"), ov(100_u16));
            attrs.insert(String::from("spare_thresh"), ov(10_u32));
            attrs.insert(String::from("total_data_read"), ov(6_055_937_024_000_u64));
            attrs.insert(
                String::from("total_data_written"),
                ov(463_537_769_472_000_u64),
            );
            attrs.insert(String::from("power_cycles"), ov(145_u32));
            attrs.insert(String::from("unsafe_shutdowns"), ov(26_u16));
            attrs.insert(String::from("media_errors"), ov(0_u64));
            attrs.insert(
                String::from("temp_sensors"),
                ov_u16_array(&[305, 305, 0, 0]),
            );

            let snap =
                parse_nvme_smart_snapshot(drive_path, "nvme1n1", &meta, &ctrl_props, Some(&attrs));

            assert_eq!(snap.device_name, "nvme1n1");
            assert_eq!(snap.drive_path, drive_path);
            assert_eq!(snap.protocol, SmartProtocol::Nvme);
            assert_eq!(snap.healthy, Some(true));
            let temp = snap.temperature_celsius.expect("NVMe temperature");
            assert!((temp - 31.85).abs() < 0.01);
            assert_eq!(snap.power_on_hours, Some(980));
            assert_eq!(snap.percentage_used, Some(13));
            assert_eq!(snap.available_spare_percent, Some(100));
            assert_eq!(snap.spare_threshold_percent, Some(10));
            assert_eq!(snap.total_data_read_bytes, Some(6_055_937_024_000));
            assert_eq!(snap.total_data_written_bytes, Some(463_537_769_472_000));
            assert_eq!(snap.power_cycles, Some(145));
            assert_eq!(snap.unsafe_shutdowns, Some(26));
            assert_eq!(snap.media_errors, Some(0));
            assert_eq!(snap.critical_warnings, Vec::<String>::new());
            assert_eq!(snap.updated_unix_secs, Some(1_796_841_765));

            // Verify 0 K SmartTemperature falls back to temp_sensors and warnings mark unhealthy.
            ctrl_props.insert(String::from("SmartTemperature"), ov(0_u16));
            ctrl_props.insert(
                String::from("SmartCriticalWarning"),
                ov_str_array(&["spare", "temperature"]),
            );
            attrs.insert(
                String::from("temp_sensors"),
                ov_u16_array(&[0, 320, 305, 0]),
            );

            let degraded =
                parse_nvme_smart_snapshot(drive_path, "nvme1n1", &meta, &ctrl_props, Some(&attrs));
            assert_eq!(degraded.healthy, Some(false));
            assert_eq!(degraded.critical_warnings, vec!["spare", "temperature"]);
            let fallback_temp = degraded
                .temperature_celsius
                .expect("fallback temp from temp_sensors");
            assert!((fallback_temp - 46.85).abs() < 0.01);
        }

        #[test]
        fn parses_ata_smart_fallback_healthy_failing_and_unsupported() {
            let drive_path = "/org/freedesktop/UDisks2/drives/WDC_WD40EFAX_ABC123";
            let meta = UdisksDriveMeta {
                model: Some(String::from("WDC WD40EFAX")),
                serial: Some(String::from("ABC123")),
                id: Some(String::from("WDC-WD40EFAX-ABC123")),
                size_bytes: Some(4_000_787_030_016),
                rotation_rate: Some(5400),
            };

            // Case 1: Healthy SATA drive with valid Kelvin f64 temp and seconds -> hours conversion.
            let mut ata_ok = HashMap::new();
            ata_ok.insert(String::from("SmartSupported"), ov(true));
            ata_ok.insert(String::from("SmartEnabled"), ov(true));
            ata_ok.insert(String::from("SmartFailing"), ov(false));
            ata_ok.insert(String::from("SmartTemperature"), ov(308.15_f64));
            ata_ok.insert(String::from("SmartPowerOnSeconds"), ov(36_000_000_u64));
            ata_ok.insert(String::from("SmartNumBadSectors"), ov(0_i64));
            ata_ok.insert(String::from("SmartNumAttributesFailing"), ov(0_i32));
            ata_ok.insert(String::from("SmartNumAttributesFailedInThePast"), ov(0_i32));
            ata_ok.insert(String::from("SmartUpdated"), ov(1_796_840_000_u64));

            let snap_ok = parse_ata_smart_snapshot(drive_path, "sda", &meta, &ata_ok)
                .expect("supported ATA drive");
            assert_eq!(snap_ok.protocol, SmartProtocol::Ata);
            assert_eq!(snap_ok.healthy, Some(true));
            let temp = snap_ok.temperature_celsius.expect("ATA temp");
            assert!((temp - 35.0).abs() < 0.01);
            assert_eq!(snap_ok.power_on_hours, Some(10_000));
            assert_eq!(snap_ok.bad_sectors, Some(0));
            assert_eq!(snap_ok.critical_warnings, Vec::<String>::new());

            // Case 2: Failing SATA drive with 0.0 K temp, bad sectors, failing & past-failed attrs.
            let mut ata_bad = HashMap::new();
            ata_bad.insert(String::from("SmartSupported"), ov(true));
            ata_bad.insert(String::from("SmartEnabled"), ov(true));
            ata_bad.insert(String::from("SmartFailing"), ov(true));
            ata_bad.insert(String::from("SmartTemperature"), ov(0.0_f64));
            ata_bad.insert(String::from("SmartPowerOnSeconds"), ov(7_200_u64));
            ata_bad.insert(String::from("SmartNumBadSectors"), ov(14_i64));
            ata_bad.insert(String::from("SmartNumAttributesFailing"), ov(2_i32));
            ata_bad.insert(String::from("SmartNumAttributesFailedInThePast"), ov(1_i32));

            let snap_bad = parse_ata_smart_snapshot(drive_path, "sda", &meta, &ata_bad)
                .expect("failing ATA drive");
            assert_eq!(snap_bad.healthy, Some(false));
            assert_eq!(snap_bad.temperature_celsius, None);
            assert_eq!(snap_bad.power_on_hours, Some(2));
            assert_eq!(snap_bad.bad_sectors, Some(14));
            assert_eq!(snap_bad.critical_warnings.len(), 3);

            // Case 3: Unknown `-1` bad sectors sentinel and SMART disabled (`SmartEnabled = false`).
            let mut ata_disabled = HashMap::new();
            ata_disabled.insert(String::from("SmartSupported"), ov(true));
            ata_disabled.insert(String::from("SmartEnabled"), ov(false));
            ata_disabled.insert(String::from("SmartNumBadSectors"), ov(-1_i64));
            let snap_dis = parse_ata_smart_snapshot(drive_path, "sda", &meta, &ata_disabled)
                .expect("disabled ATA drive");
            assert_eq!(snap_dis.healthy, None);
            assert_eq!(snap_dis.bad_sectors, None);

            // Case 4: SMART unsupported -> returns None.
            let mut ata_unsup = HashMap::new();
            ata_unsup.insert(String::from("SmartSupported"), ov(false));
            assert!(parse_ata_smart_snapshot(drive_path, "sda", &meta, &ata_unsup).is_none());
        }

        #[test]
        fn correlates_udisks2_managed_objects_preferring_whole_block_over_partitions() {
            let drive_path_str = "/org/freedesktop/UDisks2/drives/Samsung_970";
            let drive_obj = OwnedObjectPath::try_from(drive_path_str).expect("drive path");

            let mut managed: zbus::fdo::ManagedObjects = HashMap::new();

            // Partition object pointing to the same drive (must be ignored).
            let mut part_ifaces = HashMap::new();
            let mut part_block = HashMap::new();
            part_block.insert(String::from("Device"), ov_c_bytes("/dev/nvme0n1p1"));
            part_block.insert(
                String::from("Drive"),
                OwnedVariant::try_from(Variant::ObjectPath(drive_obj.as_ref())).expect("drive ref"),
            );
            part_ifaces.insert(
                OwnedInterfaceName::try_from(UDISKS2_BLOCK_IFACE).expect("block iface"),
                part_block,
            );
            part_ifaces.insert(
                OwnedInterfaceName::try_from(UDISKS2_PARTITION_IFACE).expect("part iface"),
                HashMap::new(),
            );
            managed.insert(
                OwnedObjectPath::try_from("/org/freedesktop/UDisks2/block_devices/nvme0n1p1")
                    .expect("part path"),
                part_ifaces,
            );

            // Whole disk block object.
            let mut whole_ifaces = HashMap::new();
            let mut whole_block = HashMap::new();
            whole_block.insert(String::from("Device"), ov_c_bytes("/dev/nvme0n1"));
            whole_block.insert(
                String::from("Drive"),
                OwnedVariant::try_from(Variant::ObjectPath(drive_obj.as_ref())).expect("drive ref"),
            );
            whole_ifaces.insert(
                OwnedInterfaceName::try_from(UDISKS2_BLOCK_IFACE).expect("block iface"),
                whole_block,
            );
            managed.insert(
                OwnedObjectPath::try_from("/org/freedesktop/UDisks2/block_devices/nvme0n1")
                    .expect("whole path"),
                whole_ifaces,
            );

            // Drive object with NVMe.Controller.
            let mut drive_ifaces = HashMap::new();
            let mut drive_props = HashMap::new();
            drive_props.insert(
                String::from("Model"),
                ov_str("Samsung SSD 970 EVO Plus 2TB"),
            );
            drive_ifaces.insert(
                OwnedInterfaceName::try_from(UDISKS2_DRIVE_IFACE).expect("drive iface"),
                drive_props,
            );
            let mut nvme_props = HashMap::new();
            nvme_props.insert(String::from("SmartTemperature"), ov(320_u16));
            nvme_props.insert(String::from("SmartPowerOnHours"), ov(1034_u64));
            nvme_props.insert(String::from("SmartCriticalWarning"), ov_str_array(&[]));
            drive_ifaces.insert(
                OwnedInterfaceName::try_from(UDISKS2_NVME_CTRL_IFACE).expect("nvme iface"),
                nvme_props,
            );
            managed.insert(drive_obj, drive_ifaces);

            let map = map_drives_to_block_devices(&managed);
            assert_eq!(map.get(drive_path_str).map(String::as_str), Some("nvme0n1"));

            let snaps = build_smart_snapshots_from_managed(&managed, &map, &HashMap::new());
            assert_eq!(snaps.len(), 1);
            assert_eq!(snaps[0].device_name, "nvme0n1");
            assert_eq!(snaps[0].protocol, SmartProtocol::Nvme);
            assert_eq!(snaps[0].healthy, Some(true));
        }

        #[tokio::test]
        async fn live_udisks2_smart_query_and_ttl_cache_smoke_test() {
            let Ok(conn) = zbus::Connection::system().await else {
                return;
            };

            let mut collector = StorageCollector::new();
            assert!(collector.is_smart_cache_expired());

            let Ok(first) = collector.refresh_smart_dbus(&conn).await else {
                // Skip gracefully on environments without UDisks2 running.
                return;
            };
            let first_owned = first.to_vec();
            assert!(!collector.is_smart_cache_expired());

            for entry in &first_owned {
                assert_ne!(entry.drive_path, "");
                if let Some(temp) = entry.temperature_celsius {
                    assert!(
                        (-40.0..150.0).contains(&temp),
                        "implausible SMART temperature {temp} °C for {}",
                        entry.device_name
                    );
                }
                if entry.protocol == SmartProtocol::Nvme && entry.updated_unix_secs.is_some() {
                    assert!(
                        entry.available_spare_percent.is_some(),
                        "expected SmartGetAttributes avail_spare on NVMe drive {}",
                        entry.device_name
                    );
                    assert!(
                        entry.percentage_used.is_some(),
                        "expected SmartGetAttributes percent_used on NVMe drive {}",
                        entry.device_name
                    );
                }
            }

            // Second call inside the 60s TTL window returns cached data without error.
            let second = collector
                .refresh_smart_dbus(&conn)
                .await
                .expect("cached SMART read");
            assert_eq!(second, first_owned.as_slice());

            collector.invalidate_smart_cache();
            assert!(collector.is_smart_cache_expired());
        }
    }

    #[test]
    fn invalidate_smart_cache_marks_entry_expired() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut collector = StorageCollector::with_roots(dir.path(), dir.path());
        assert!(collector.is_smart_cache_expired());
        collector.set_cached_smart(vec![SmartHealthSnapshot {
            device_name: String::from("nvme0n1"),
            healthy: Some(true),
            ..Default::default()
        }]);
        assert!(!collector.is_smart_cache_expired());
        collector.invalidate_smart_cache();
        assert!(collector.is_smart_cache_expired());
    }
}

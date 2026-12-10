// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 5 collector: Linux DRM multi-GPU telemetry (Intel `i915`/`xe`, AMD `amdgpu`, etc.)
//! via `/sys/class/drm/card*` with PCI runtime-PM gating and optional Tier-2 `/proc/<pid>/fdinfo`.
//!
//! # Strictly Read-Only & Zero Subprocesses
//! All telemetry is read directly from Linux sysfs and procfs using stack-buffered `openat` +
//! `pread64` reads (`fd_reader`). Subprocesses (`intel_gpu_top`, `amdgpu_top`) are never spawned,
//! NVIDIA proprietary cards (`nvidia` / `nvidia-drm`) are skipped so [`crate::NvmlGpuCollector`]
//! owns them exclusively, and runtime-suspended (`D3`) GPUs are never woken by sysfs queries.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::fd_reader::{
    DEFAULT_STACK_BUF_SIZE, PersistentFile, parse_hex_u64_ascii, parse_u64_ascii, read_file_into,
    read_sysfs_i64, read_sysfs_trimmed, read_sysfs_u64, split_ascii_whitespace, split_lines,
    trim_ascii,
};
use crate::snapshot::{DrmEngineUsage, DrmGpuSnapshot, DrmGtFreq, GpuPowerState, GpuVendor};

/// Minimum valid `hwmon` temperature in millidegrees Celsius (`-50.0 °C`).
const MIN_VALID_TEMP_MILLIC: i64 = -50_000;
/// Maximum valid `hwmon` temperature in millidegrees Celsius (`200.0 °C`).
const MAX_VALID_TEMP_MILLIC: i64 = 200_000;

#[derive(Debug)]
struct CachedI915Gt {
    gt_index: u32,
    act_fd: Option<PersistentFile>,
    cur_fd: Option<PersistentFile>,
    min_freq_mhz: Option<u32>,
    max_freq_mhz: Option<u32>,
    boost_freq_mhz: Option<u32>,
}

#[derive(Debug)]
struct CachedI915 {
    top_act_fd: Option<PersistentFile>,
    top_cur_fd: Option<PersistentFile>,
    top_min_mhz: Option<u32>,
    top_max_mhz: Option<u32>,
    gts: Vec<CachedI915Gt>,
}

#[derive(Debug)]
struct CachedDrmCard {
    card_name: String,
    card_dir: PathBuf,
    device_dir: PathBuf,
    pci_bus_id: String,
    vendor: GpuVendor,
    vendor_id: u16,
    device_id: u16,
    driver: String,
    is_software_or_virtual: bool,
    has_hwmon: bool,
    runtime_status_fd: Option<PersistentFile>,
    /// Cached previous cumulative microjoule reading (`energy1_input`) for Intel `xe`/`i915` power delta.
    prev_energy_uj: Option<(u64, Instant)>,
    /// Lazily populated ONLY on the first awake read (never touches GPU sysfs while D3-suspended).
    i915_cache: Option<CachedI915>,
}

/// Stateful read-only DRM GPU collector for non-NVML GPUs (Intel, AMD, etc.).
///
/// Caches static DRM card topology and uses persistent FDs for `runtime_status` and Intel `i915`
/// frequency reads so Hot-Tier sweeps avoid repeated directory walks and `open`/`close` churn.
#[derive(Debug)]
pub struct DrmGpuCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    topology_discovered: bool,
    cards: Vec<CachedDrmCard>,
    current_uid: Option<u32>,
    prev_fdinfo: Option<FdinfoBaseline>,
    #[cfg(test)]
    fdinfo_scans: usize,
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
            topology_discovered: false,
            cards: Vec::new(),
            current_uid: detect_current_uid(),
            prev_fdinfo: None,
            #[cfg(test)]
            fdinfo_scans: 0,
        }
    }

    /// Forces rediscovery of `/sys/class/drm/card*` topology on the next poll (e.g. eGPU hotplug).
    pub fn rescan_topology(&mut self) {
        self.topology_discovered = false;
        self.cards.clear();
    }

    /// Polls DRM GPUs, optionally computing Tier-2 `/proc/<pid>/fdinfo` engine utilization.
    ///
    /// When `include_fdinfo` is `false`, `/proc/<pid>/fdinfo` is NEVER opened or scanned.
    pub fn poll(&mut self, include_fdinfo: bool) -> Vec<DrmGpuSnapshot> {
        self.poll_at(include_fdinfo, Instant::now())
    }

    /// Deterministic timestamped variant of [`Self::poll`] used for unit testing delta windows
    /// without sleeping.
    fn poll_at(&mut self, include_fdinfo: bool, now: Instant) -> Vec<DrmGpuSnapshot> {
        if !self.topology_discovered {
            self.cards = discover_drm_cards(&self.sys_root);
            self.topology_discovered = true;
        }

        // Detect hot-unplugged DRM cards (e.g. Thunderbolt eGPU detached) before polling so
        // removed cards never linger as phantom "Active" GPUs.
        if self.cards.iter().any(|card| !card.card_dir.exists()) {
            self.cards = discover_drm_cards(&self.sys_root);
        }

        let mut gpus = Vec::with_capacity(self.cards.len());
        for card in &mut self.cards {
            gpus.push(poll_cached_drm_card(card, now));
        }

        if !include_fdinfo {
            // Clear stale Tier-2 baseline so re-enabling later starts cleanly.
            self.prev_fdinfo = None;
            return gpus;
        }

        let has_awake_gpu = gpus.iter().any(|gpu| !is_suspended_state(gpu.power_state));
        if !has_awake_gpu {
            self.prev_fdinfo = None;
            return gpus;
        }

        #[cfg(test)]
        {
            self.fdinfo_scans += 1;
        }

        let curr_clients = scan_proc_fdinfo(&self.proc_root, self.current_uid);
        let current_baseline = FdinfoBaseline {
            captured_at: now,
            clients: curr_clients,
        };

        apply_fdinfo_to_gpus(&mut gpus, self.prev_fdinfo.as_ref(), &current_baseline);
        self.prev_fdinfo = Some(current_baseline);

        gpus
    }

    #[cfg(test)]
    fn set_current_uid_for_test(&mut self, uid: Option<u32>) {
        self.current_uid = uid;
    }
}

/// Returns `true` when a GPU is suspended or mid-transition and sysfs telemetry must be skipped.
const fn is_suspended_state(state: GpuPowerState) -> bool {
    matches!(
        state,
        GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning
    )
}

/// Detects the current process effective UID from `/proc/self` without extra crate dependencies.
fn detect_current_uid() -> Option<u32> {
    fs::metadata("/proc/self").ok().map(|meta| meta.uid())
}

// ============================================================================
// Tier 1: Multi-GPU DRM Sysfs Discovery & Driver Readers
// ============================================================================

/// Discovers all non-NVIDIA DRM cards under `<sys_root>/class/drm/card*` once and caches static
/// identity + `runtime_status` persistent handles.
fn discover_drm_cards(sys_root: &Path) -> Vec<CachedDrmCard> {
    let drm_dir = sys_root.join("class/drm");
    let Ok(entries) = fs::read_dir(&drm_dir) else {
        return Vec::new();
    };

    let mut cards: Vec<(u32, String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name_os = entry.file_name();
        let Some(name) = name_os.to_str() else {
            continue;
        };
        if let Some(card_num) = parse_card_index(name) {
            cards.push((card_num, name.to_owned(), entry.path()));
        }
    }

    cards.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let mut discovered = Vec::with_capacity(cards.len());
    for (_, card_name, card_dir) in cards {
        if let Some(card) = probe_drm_card(&card_name, &card_dir) {
            discovered.push(card);
        }
    }
    discovered
}

/// Parses a DRM card directory name (`"card0"`, `"card1"`, ...), rejecting connectors (`"card0-DP-1"`),
/// render nodes (`"renderD128"`), and other non-card entries.
fn parse_card_index(name: &str) -> Option<u32> {
    let suffix = name.strip_prefix("card")?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffix.parse::<u32>().ok()
}

/// Probes static identity for a single DRM card without waking D3-suspended GPUs.
fn probe_drm_card(card_name: &str, card_dir: &Path) -> Option<CachedDrmCard> {
    let device_dir = card_dir.join("device");
    if !device_dir.exists() {
        return None;
    }

    let mut driver = resolve_driver_name(&device_dir);
    let mut pci_bus_id = resolve_pci_bus_id(&device_dir);
    let mut vendor_id = read_sysfs_hex_u16(&device_dir.join("vendor"));
    let mut device_id = read_sysfs_hex_u16(&device_dir.join("device"));

    // Only touch `device/uevent` as fallback when symlink or PCI ID files are absent.
    if driver.is_none() || pci_bus_id.is_none() || vendor_id.is_none() || device_id.is_none() {
        let uevent = read_device_uevent(&device_dir);
        if driver.is_none() {
            driver = uevent.driver;
        }
        if pci_bus_id.is_none() {
            pci_bus_id = uevent.pci_slot_name;
        }
        if vendor_id.is_none() {
            vendor_id = uevent.vendor_id;
        }
        if device_id.is_none() {
            device_id = uevent.device_id;
        }
    }

    let driver = driver.unwrap_or_default();

    // Proprietary NVIDIA cards are owned exclusively by `NvmlGpuCollector` (Domain 4).
    if driver == "nvidia" || driver == "nvidia-drm" {
        return None;
    }

    let vendor_id = vendor_id.unwrap_or(0);
    let device_id = device_id.unwrap_or(0);
    let vendor = GpuVendor::from_pci_id(vendor_id);
    let pci_bus_id = pci_bus_id.map_or_else(String::new, |bdf| normalize_pci_bdf(&bdf));
    let is_software_or_virtual = is_virtual_drm_driver(&driver);
    let has_hwmon = device_dir.join("hwmon").is_dir();
    let runtime_status_fd = PersistentFile::open(device_dir.join("power/runtime_status")).ok();

    Some(CachedDrmCard {
        card_name: card_name.to_owned(),
        card_dir: card_dir.to_path_buf(),
        device_dir,
        pci_bus_id,
        vendor,
        vendor_id,
        device_id,
        driver,
        is_software_or_virtual,
        has_hwmon,
        runtime_status_fd,
        prev_energy_uj: None,
        i915_cache: None,
    })
}

/// Polls runtime PM state and (when awake) Tier-1 metrics for a cached DRM card.
fn poll_cached_drm_card(card: &mut CachedDrmCard, now: Instant) -> DrmGpuSnapshot {
    // Check PCI runtime PM state BEFORE touching any GPU frequency/VRAM/hwmon sysfs files.
    let mut pm_buf = [0_u8; 64];
    let power_state = card
        .runtime_status_fd
        .as_mut()
        .and_then(|fd| fd.read_single_into(&mut pm_buf).ok())
        .and_then(|bytes| std::str::from_utf8(trim_ascii(bytes)).ok())
        .map_or(GpuPowerState::Unknown, GpuPowerState::parse_runtime_status);

    let mut snap = DrmGpuSnapshot {
        card_name: card.card_name.clone(),
        pci_bus_id: card.pci_bus_id.clone(),
        vendor: card.vendor,
        vendor_id: card.vendor_id,
        device_id: card.device_id,
        driver: card.driver.clone(),
        is_software_or_virtual: card.is_software_or_virtual,
        power_state,
        ..Default::default()
    };

    if is_suspended_state(power_state) {
        card.prev_energy_uj = None;
        snap.is_integrated = classify_drm_integrated(
            &card.driver,
            &card.pci_bus_id,
            &card.device_dir,
            None,
            None,
            false,
        );
        return snap;
    }

    // Read embedded DRM hwmon (temp, hotspot/mem temp, power, power cap, fan, PWM, optional sclk)
    // only when hwmon directory exists.
    let hwmon = if card.has_hwmon {
        read_drm_hwmon(&card.device_dir)
    } else {
        DrmHwmonReadings::default()
    };
    snap.temperature_celsius = hwmon.temperature_celsius;
    snap.hotspot_temp_celsius = hwmon.hotspot_temp_celsius;
    snap.memory_temp_celsius = hwmon.memory_temp_celsius;
    snap.power_watts = hwmon
        .power_watts
        .or_else(|| compute_energy_delta_watts(&mut card.prev_energy_uj, hwmon.energy_uj, now));
    if hwmon.power_watts.is_some() {
        card.prev_energy_uj = None;
    }
    snap.power_limit_watts = hwmon.power_limit_watts;
    snap.fan_rpm = hwmon.fan_rpm;
    snap.fan_pwm_percent = hwmon.fan_pwm_percent;

    match card.driver.as_str() {
        "i915" => {
            let cache = card
                .i915_cache
                .get_or_insert_with(|| discover_i915_cache(&card.card_dir));
            poll_intel_i915_cached(cache, &mut snap);
        }
        "xe" => populate_intel_xe(&card.device_dir, &mut snap),
        "amdgpu" => populate_amdgpu(&card.device_dir, hwmon.sclk_mhz, &mut snap),
        _ => {}
    }

    snap.is_integrated = classify_drm_integrated(
        &card.driver,
        &card.pci_bus_id,
        &card.device_dir,
        snap.vram_total_bytes,
        snap.gtt_total_bytes,
        true,
    );

    snap
}

fn is_virtual_drm_driver(driver: &str) -> bool {
    matches!(
        driver,
        "simpledrm"
            | "vkms"
            | "virtio_gpu"
            | "virtio-gpu"
            | "vmwgfx"
            | "qxl"
            | "bochs"
            | "bochs-drm"
            | "cirrus"
            | "evdi"
            | "udl"
            | "ast"
            | "mgag200"
            | "hyperv_drm"
            | "vboxvideo"
    )
}

/// Distinguishes integrated GPUs/APUs from discrete GPUs using non-waking sysfs topology and
/// driver attributes (`device/apu`, `mem_info_vram_vendor`, PCI root bus, VRAM presence).
fn classify_drm_integrated(
    driver: &str,
    pci_bus_id: &str,
    device_dir: &Path,
    vram_total_bytes: Option<u64>,
    gtt_total_bytes: Option<u64>,
    allow_device_sysfs: bool,
) -> Option<bool> {
    if is_virtual_drm_driver(driver) {
        return None;
    }

    if matches!(
        driver,
        "vc4"
            | "v3d"
            | "panfrost"
            | "panthor"
            | "msm"
            | "asahi"
            | "etnaviv"
            | "lima"
            | "freedreno"
            | "rockchip"
            | "meson"
            | "sun4i-drm"
            | "tegra"
    ) {
        return Some(true);
    }

    if matches!(driver, "nouveau" | "nova" | "nova_core" | "radeon") {
        return Some(false);
    }

    if matches!(driver, "i915" | "xe") {
        if vram_total_bytes.is_some_and(|v| v > 0) {
            return Some(false);
        }
        if !pci_bus_id.is_empty() {
            return Some(pci_bus_id.starts_with("0000:00:"));
        }
        return Some(true);
    }

    if driver == "amdgpu" {
        const FOUR_GIB: u64 = 4 * 1024 * 1024 * 1024;
        if allow_device_sysfs {
            // Linux 7.x+ explicit `amdgpu` APU flag (`1` = APU, `0` = dGPU).
            if let Some(apu_flag) = read_sysfs_u64(device_dir.join("apu")) {
                return Some(apu_flag != 0);
            }
            // Dedicated GDDR/HBM Radeon cards report a physical VRAM vendor (`samsung`, `hynix`, `micron`).
            let mut vbuf = [0_u8; 64];
            if let Some(vendor_str) =
                read_sysfs_trimmed(device_dir.join("mem_info_vram_vendor"), &mut vbuf)
                && !vendor_str.is_empty()
                && !vendor_str.eq_ignore_ascii_case("unknown")
            {
                return Some(false);
            }
        }

        // Heuristic fallback when `apu` and `mem_info_vram_vendor` are absent:
        // AMD APUs carve out <= 4 GiB UMA alongside a larger GTT pool, whereas discrete
        // Radeon cards expose > 4 GiB VRAM (or dedicated VRAM without UMA GTT dominance).
        if let Some(vram) = vram_total_bytes {
            if vram > FOUR_GIB {
                return Some(false);
            }
            if let Some(gtt) = gtt_total_bytes
                && gtt > 0
                && gtt >= vram
            {
                return Some(true);
            }
            return Some(false);
        }
        if gtt_total_bytes.is_some_and(|g| g > 0) {
            return Some(true);
        }
    }

    None
}

fn compute_energy_delta_watts(
    prev: &mut Option<(u64, Instant)>,
    curr_uj: Option<u64>,
    now: Instant,
) -> Option<f32> {
    let curr = curr_uj?;
    let watts = if let Some((prev_uj, prev_at)) = *prev {
        let dt_secs = now.saturating_duration_since(prev_at).as_secs_f64();
        let delta_uj = curr.checked_sub(prev_uj);
        match delta_uj {
            Some(duj) if dt_secs > 0.01 => {
                #[allow(clippy::cast_precision_loss)]
                let w = (duj as f64 / 1_000_000.0) / dt_secs;
                #[allow(clippy::cast_possible_truncation)]
                (w.is_finite() && (0.0..=1_000.0).contains(&w)).then_some(w as f32)
            }
            _ => None,
        }
    } else {
        None
    };
    *prev = Some((curr, now));
    watts
}

/// Resolves the kernel driver name from `<device_dir>/driver` symlink basename.
fn resolve_driver_name(device_dir: &Path) -> Option<String> {
    let target = fs::read_link(device_dir.join("driver")).ok()?;
    let name = target.file_name()?.to_str()?;
    if name.is_empty() {
        None
    } else {
        Some(name.to_owned())
    }
}

/// Resolves the PCI BDF from the `<card_dir>/device` symlink basename (e.g. `../../../0000:00:02.0`),
/// rejecting non-PCI ARM64 OF/ACPI platform names such as `soc:gpu` or `fb0:simple-framebuffer.0`.
fn resolve_pci_bus_id(device_dir: &Path) -> Option<String> {
    let target = fs::read_link(device_dir).ok()?;
    let name = target.file_name()?.to_str()?;
    if looks_like_pci_bdf(name) {
        Some(name.to_owned())
    } else {
        None
    }
}

fn looks_like_pci_bdf(s: &str) -> bool {
    let mut parts = s.split(':');
    let (Some(domain), Some(bus), Some(dev_fn), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let Some((dev, func)) = dev_fn.split_once('.') else {
        return false;
    };
    let is_hex = |seg: &str, min: usize, max: usize| {
        (min..=max).contains(&seg.len()) && seg.bytes().all(|b| b.is_ascii_hexdigit())
    };
    is_hex(domain, 4, 8) && is_hex(bus, 2, 2) && is_hex(dev, 2, 2) && is_hex(func, 1, 1)
}

/// Fallback metadata parsed from `<device_dir>/uevent`.
#[derive(Debug, Default)]
struct UeventInfo {
    driver: Option<String>,
    pci_slot_name: Option<String>,
    vendor_id: Option<u16>,
    device_id: Option<u16>,
}

fn read_device_uevent(device_dir: &Path) -> UeventInfo {
    let mut info = UeventInfo::default();
    let mut buf = [0_u8; 2048];
    let Ok(bytes) = read_file_into(device_dir.join("uevent"), &mut buf) else {
        return info;
    };

    for line in split_lines(bytes) {
        if let Some(val) = line.strip_prefix(b"DRIVER=") {
            if let Ok(s) = std::str::from_utf8(trim_ascii(val))
                && !s.is_empty()
            {
                info.driver = Some(s.to_owned());
            }
        } else if let Some(val) = line.strip_prefix(b"PCI_SLOT_NAME=") {
            if let Ok(s) = std::str::from_utf8(trim_ascii(val))
                && !s.is_empty()
            {
                info.pci_slot_name = Some(s.to_owned());
            }
        } else if let Some(val) = line.strip_prefix(b"PCI_ID=")
            && let Some(colon) = val.iter().position(|&b| b == b':')
        {
            info.vendor_id = parse_hex_u64_ascii(&val[..colon]).and_then(|v| u16::try_from(v).ok());
            info.device_id =
                parse_hex_u64_ascii(&val[colon + 1..]).and_then(|v| u16::try_from(v).ok());
        }
    }
    info
}

/// Reads a hexadecimal 16-bit sysfs PCI ID (e.g. `"0x8086\n"`).
fn read_sysfs_hex_u16(path: &Path) -> Option<u16> {
    let mut buf = [0_u8; 32];
    let bytes = read_file_into(path, &mut buf).ok()?;
    let val = parse_hex_u64_ascii(bytes)?;
    u16::try_from(val).ok()
}

/// Reads an unsigned 32-bit integer from a sysfs node using a 64-byte stack buffer.
fn read_sysfs_u32(path: &Path) -> Option<u32> {
    let val = read_sysfs_u64(path)?;
    u32::try_from(val).ok()
}

/// Normalizes a PCI Bus-Device-Function string to canonical lowercase 4-digit domain form
/// (e.g. `"00000000:00:02.0"` or `"0000:0A:00.0"` -> `"0000:0a:00.0"`).
fn normalize_pci_bdf(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if let Some(rest) = trimmed.strip_prefix("0000")
        && rest.len() > 4
        && rest.as_bytes().get(4) == Some(&b':')
    {
        return rest.to_owned();
    }
    trimmed
}

// ============================================================================
// Intel `i915` Driver Reader (Multi-GT + Top-Level Fallback)
// ============================================================================

/// Discovers Intel `i915` top-level and multi-GT frequency paths once (only after confirming
/// the card is awake) and opens persistent handles for live frequency attributes.
fn discover_i915_cache(card_dir: &Path) -> CachedI915 {
    let top_act_fd = PersistentFile::open(card_dir.join("gt_act_freq_mhz")).ok();
    let top_cur_fd = PersistentFile::open(card_dir.join("gt_cur_freq_mhz")).ok();
    let top_min_mhz = read_sysfs_u32(&card_dir.join("gt_min_freq_mhz"))
        .or_else(|| read_sysfs_u32(&card_dir.join("gt_RPn_freq_mhz")))
        .or_else(|| read_sysfs_u32(&card_dir.join("gt_RP1_freq_mhz")));
    let top_max_mhz = read_sysfs_u32(&card_dir.join("gt_max_freq_mhz"))
        .or_else(|| read_sysfs_u32(&card_dir.join("gt_RP0_freq_mhz")))
        .or_else(|| read_sysfs_u32(&card_dir.join("gt_RP1_freq_mhz")));

    let mut gts = Vec::new();
    let gt_root = card_dir.join("gt");
    if let Ok(entries) = fs::read_dir(&gt_root) {
        let mut dirs: Vec<(u32, PathBuf)> = Vec::new();
        for entry in entries.flatten() {
            let name_os = entry.file_name();
            if let Some(name) = name_os.to_str()
                && let Some(idx) = parse_prefixed_u32(name, "gt")
            {
                dirs.push((idx, entry.path()));
            }
        }
        dirs.sort_by_key(|(idx, _)| *idx);

        for (gt_index, gt_dir) in dirs {
            let act_fd = PersistentFile::open(gt_dir.join("rps_act_freq_mhz")).ok();
            let cur_fd = PersistentFile::open(gt_dir.join("rps_cur_freq_mhz")).ok();
            let min_freq_mhz = read_sysfs_u32(&gt_dir.join("rps_min_freq_mhz"))
                .or_else(|| read_sysfs_u32(&gt_dir.join("rps_RPn_freq_mhz")))
                .or_else(|| read_sysfs_u32(&gt_dir.join("rps_RP1_freq_mhz")));
            let max_freq_mhz = read_sysfs_u32(&gt_dir.join("rps_max_freq_mhz"))
                .or_else(|| read_sysfs_u32(&gt_dir.join("rps_RP0_freq_mhz")))
                .or_else(|| read_sysfs_u32(&gt_dir.join("rps_RP1_freq_mhz")));
            let boost_freq_mhz = read_sysfs_u32(&gt_dir.join("rps_boost_freq_mhz"));

            if act_fd.is_some()
                || cur_fd.is_some()
                || min_freq_mhz.is_some()
                || max_freq_mhz.is_some()
                || boost_freq_mhz.is_some()
            {
                gts.push(CachedI915Gt {
                    gt_index,
                    act_fd,
                    cur_fd,
                    min_freq_mhz,
                    max_freq_mhz,
                    boost_freq_mhz,
                });
            }
        }
    }

    CachedI915 {
        top_act_fd,
        top_cur_fd,
        top_min_mhz,
        top_max_mhz,
        gts,
    }
}

fn read_persistent_u32(fd: Option<&mut PersistentFile>, buf: &mut [u8; 64]) -> Option<u32> {
    let bytes = fd?.read_single_into(buf).ok()?;
    let val = parse_u64_ascii(bytes)?;
    u32::try_from(val).ok()
}

/// Polls Intel `i915` multi-GT and top-level frequencies using cached persistent FDs, handling
/// the Arrow/Meteor Lake quirk where top-level `gt_act_freq_mhz` can report `0` while
/// `gt/gt0/rps_act_freq_mhz` reports active MHz.
fn poll_intel_i915_cached(cache: &mut CachedI915, snap: &mut DrmGpuSnapshot) {
    let mut buf = [0_u8; 64];
    let mut gt_freqs = Vec::with_capacity(cache.gts.len());

    for gt in &mut cache.gts {
        let act_freq_mhz = read_persistent_u32(gt.act_fd.as_mut(), &mut buf);
        let cur_freq_mhz = read_persistent_u32(gt.cur_fd.as_mut(), &mut buf);
        gt_freqs.push(DrmGtFreq {
            gt_index: gt.gt_index,
            act_freq_mhz,
            cur_freq_mhz,
            min_freq_mhz: gt.min_freq_mhz,
            max_freq_mhz: gt.max_freq_mhz,
            boost_freq_mhz: gt.boost_freq_mhz,
        });
    }

    let top_act = read_persistent_u32(cache.top_act_fd.as_mut(), &mut buf);
    let top_cur = read_persistent_u32(cache.top_cur_fd.as_mut(), &mut buf);
    let top_min = cache.top_min_mhz;
    let top_max = cache.top_max_mhz;

    let gt_act_peak = gt_freqs.iter().filter_map(|g| g.act_freq_mhz).max();
    let gt_cur_peak = gt_freqs.iter().filter_map(|g| g.cur_freq_mhz).max();
    let gt_min_floor = gt_freqs.iter().filter_map(|g| g.min_freq_mhz).min();
    let gt_max_peak = gt_freqs.iter().filter_map(|g| g.max_freq_mhz).max();

    snap.act_freq_mhz = max_option_u32(top_act, gt_act_peak);
    snap.cur_freq_mhz = top_cur.filter(|&v| v > 0).or(gt_cur_peak).or(top_cur);
    snap.min_freq_mhz = top_min.filter(|&v| v > 0).or(gt_min_floor).or(top_min);
    snap.max_freq_mhz = max_option_u32(top_max, gt_max_peak);
    snap.gt_freqs = gt_freqs;
}

// ============================================================================
// Intel `xe` Driver Reader (Tile / GT / Freq Hierarchy)
// ============================================================================

/// Populates Intel `xe` frequencies (`device/tile*/gt*/freq*`) and discrete Arc VRAM total
/// (`device/tile*/memory/physical_vram_size_bytes`).
fn populate_intel_xe(device_dir: &Path, snap: &mut DrmGpuSnapshot) {
    let mut gt_entries: Vec<(u32, u32, DrmGtFreq)> = Vec::new();
    let mut total_vram_bytes: u64 = 0;
    let mut saw_vram = false;
    let mut tile_count: u32 = 0;

    if let Ok(tile_entries) = fs::read_dir(device_dir) {
        for tile_entry in tile_entries.flatten() {
            let tile_name = tile_entry.file_name();
            let Some(tile_str) = tile_name.to_str() else {
                continue;
            };
            let Some(tile_idx) = parse_prefixed_u32(tile_str, "tile") else {
                continue;
            };
            tile_count = tile_count.saturating_add(1);
            let tile_path = tile_entry.path();
            if let Some(vram) = read_sysfs_u64(tile_path.join("memory/physical_vram_size_bytes"))
                && vram > 0
            {
                total_vram_bytes = total_vram_bytes.saturating_add(vram);
                saw_vram = true;
            }
            collect_xe_gts_under(&tile_path, tile_idx, &mut gt_entries);
        }
    }

    // Fallback if a kernel exposes `device/gt*/freq*` without an enclosing `tile*` directory.
    if gt_entries.is_empty() {
        collect_xe_gts_under(device_dir, 0, &mut gt_entries);
    }

    gt_entries.sort_by_key(|(tile_idx, gt_idx, _)| (*tile_idx, *gt_idx));

    // Avoid duplicate `gt_index: 0` labels on multi-tile discrete `xe` GPUs.
    let multi_tile = tile_count > 1;
    let gt_freqs: Vec<DrmGtFreq> = gt_entries
        .into_iter()
        .enumerate()
        .map(|(seq, (_, _, mut freq))| {
            if multi_tile {
                freq.gt_index = u32::try_from(seq).unwrap_or(freq.gt_index);
            }
            freq
        })
        .collect();

    if saw_vram {
        snap.vram_total_bytes = Some(total_vram_bytes);
    }
    snap.act_freq_mhz = gt_freqs.iter().filter_map(|g| g.act_freq_mhz).max();
    snap.cur_freq_mhz = gt_freqs.iter().filter_map(|g| g.cur_freq_mhz).max();
    snap.min_freq_mhz = gt_freqs.iter().filter_map(|g| g.min_freq_mhz).min();
    snap.max_freq_mhz = gt_freqs.iter().filter_map(|g| g.max_freq_mhz).max();
    snap.gt_freqs = gt_freqs;
}

fn collect_xe_gts_under(parent: &Path, tile_idx: u32, out: &mut Vec<(u32, u32, DrmGtFreq)>) {
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };

    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let Some(gt_index) = parse_prefixed_u32(name_str, "gt") else {
            continue;
        };
        let gt_dir = entry.path();
        if let Some(freq) = read_xe_gt_freq(&gt_dir, gt_index) {
            out.push((tile_idx, gt_index, freq));
        }
    }
}

fn read_xe_gt_freq(gt_dir: &Path, gt_index: u32) -> Option<DrmGtFreq> {
    let entries = fs::read_dir(gt_dir).ok()?;
    let mut freq_dirs: Vec<(u32, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if let Some(freq_idx) = parse_prefixed_u32(name_str, "freq") {
            freq_dirs.push((freq_idx, entry.path()));
        }
    }
    freq_dirs.sort_by_key(|(idx, _)| *idx);

    for (_, freq_dir) in freq_dirs {
        let act_freq_mhz = read_sysfs_u32(&freq_dir.join("act_freq"));
        let cur_freq_mhz = read_sysfs_u32(&freq_dir.join("cur_freq"));
        let min_freq_mhz = read_sysfs_u32(&freq_dir.join("min_freq"))
            .or_else(|| read_sysfs_u32(&freq_dir.join("rpn_freq")));
        let max_freq_mhz = read_sysfs_u32(&freq_dir.join("max_freq"))
            .or_else(|| read_sysfs_u32(&freq_dir.join("rp0_freq")));
        let boost_freq_mhz = read_sysfs_u32(&freq_dir.join("boost_freq"));

        if act_freq_mhz.is_some()
            || cur_freq_mhz.is_some()
            || min_freq_mhz.is_some()
            || max_freq_mhz.is_some()
            || boost_freq_mhz.is_some()
        {
            return Some(DrmGtFreq {
                gt_index,
                act_freq_mhz,
                cur_freq_mhz,
                min_freq_mhz,
                max_freq_mhz,
                boost_freq_mhz,
            });
        }
    }

    None
}

// ============================================================================
// AMD `amdgpu` Driver Reader
// ============================================================================

/// Parsed summary of an `amdgpu` `pp_dpm_sclk` or `pp_dpm_mclk` table (values in MHz).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct AmdDpmTable {
    active: Option<u32>,
    min: Option<u32>,
    max: Option<u32>,
}

/// Populates AMD `amdgpu` busy %, VRAM/GTT bytes, and active/min/max shader clock frequencies.
fn populate_amdgpu(device_dir: &Path, hwmon_sclk_mhz: Option<u32>, snap: &mut DrmGpuSnapshot) {
    if let Some(busy) = read_sysfs_u64(device_dir.join("gpu_busy_percent")) {
        #[allow(clippy::cast_precision_loss)]
        let pct = (busy as f32).clamp(0.0, 100.0);
        snap.gpu_busy_percent = Some(pct);
    }

    snap.vram_used_bytes = read_sysfs_u64(device_dir.join("mem_info_vram_used"));
    snap.vram_total_bytes = read_sysfs_u64(device_dir.join("mem_info_vram_total"));
    snap.gtt_used_bytes = read_sysfs_u64(device_dir.join("mem_info_gtt_used"));
    snap.gtt_total_bytes = read_sysfs_u64(device_dir.join("mem_info_gtt_total"));

    let mut buf = [0_u8; 1024];
    let sclk = read_file_into(device_dir.join("pp_dpm_sclk"), &mut buf)
        .ok()
        .map(parse_amdgpu_pp_dpm);

    if let Some(table) = sclk {
        snap.cur_freq_mhz = table.active.or(hwmon_sclk_mhz);
        snap.act_freq_mhz = hwmon_sclk_mhz.filter(|&v| v > 0).or(table.active);
        snap.min_freq_mhz = table.min;
        snap.max_freq_mhz = table.max;
    } else if let Some(freq_mhz) = hwmon_sclk_mhz {
        snap.cur_freq_mhz = Some(freq_mhz);
        snap.act_freq_mhz = Some(freq_mhz);
    }

    if let Ok(bytes) = read_file_into(device_dir.join("pp_dpm_mclk"), &mut buf) {
        snap.memory_clock_mhz = parse_amdgpu_pp_dpm(bytes).active;
    }
}

/// Parses `amdgpu` `pp_dpm_sclk` / `pp_dpm_mclk` lines (e.g. `"1: 1850Mhz *"`).
fn parse_amdgpu_pp_dpm(bytes: &[u8]) -> AmdDpmTable {
    let mut table = AmdDpmTable::default();

    for raw_line in split_lines(bytes) {
        let trimmed = trim_ascii(raw_line);
        if trimmed.is_empty() {
            continue;
        }

        let (is_active, without_star) = match trimmed.strip_suffix(b"*") {
            Some(rest) => (true, trim_ascii(rest)),
            None => (false, trimmed),
        };

        let after_colon = match without_star.iter().position(|&b| b == b':') {
            Some(idx) => trim_ascii(&without_star[idx + 1..]),
            None => without_star,
        };

        let Some(mhz) = parse_mhz_token(after_colon) else {
            continue;
        };

        if is_active {
            table.active = Some(mhz);
        }
        table.min = Some(table.min.map_or(mhz, |cur| cur.min(mhz)));
        table.max = Some(table.max.map_or(mhz, |cur| cur.max(mhz)));
    }

    table
}

/// Parses a frequency token such as `b"1850Mhz"`, `b"2450MHz"`, or `b"500 mhz"` into MHz.
fn parse_mhz_token(bytes: &[u8]) -> Option<u32> {
    let trimmed = trim_ascii(bytes);
    if trimmed.is_empty() {
        return None;
    }

    let digit_end = trimmed
        .iter()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(trimmed.len());
    if digit_end == 0 {
        return None;
    }

    let suffix = trim_ascii(&trimmed[digit_end..]);
    if !suffix.is_empty() && !suffix.eq_ignore_ascii_case(b"mhz") {
        return None;
    }

    let val = parse_u64_ascii(&trimmed[..digit_end])?;
    u32::try_from(val).ok()
}

// ============================================================================
// Embedded DRM `hwmon` Reader (AMD, Intel Arc, Nouveau)
// ============================================================================

#[derive(Debug, Default)]
struct DrmHwmonReadings {
    temperature_celsius: Option<f32>,
    hotspot_temp_celsius: Option<f32>,
    memory_temp_celsius: Option<f32>,
    power_watts: Option<f32>,
    power_limit_watts: Option<f32>,
    energy_uj: Option<u64>,
    fan_rpm: Option<u32>,
    fan_pwm_percent: Option<u8>,
    sclk_mhz: Option<u32>,
}

/// Reads temperature (edge/junction/mem), power draw/cap/energy, fan RPM/PWM, and optional SCLK
/// from `<device_dir>/hwmon/hwmon*`.
fn read_drm_hwmon(device_dir: &Path) -> DrmHwmonReadings {
    let mut out = DrmHwmonReadings::default();
    let hwmon_root = device_dir.join("hwmon");
    let Ok(entries) = fs::read_dir(&hwmon_root) else {
        return out;
    };

    let mut hwmon_dirs: Vec<(u32, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if let Some(idx) = parse_prefixed_u32(name_str, "hwmon") {
            hwmon_dirs.push((idx, entry.path()));
        }
    }
    hwmon_dirs.sort_by_key(|(idx, _)| *idx);

    for (_, hwmon_dir) in hwmon_dirs {
        if out.temperature_celsius.is_none()
            || out.hotspot_temp_celsius.is_none()
            || out.memory_temp_celsius.is_none()
        {
            let (edge, hotspot, mem) = read_hwmon_temps(&hwmon_dir);
            if out.temperature_celsius.is_none() {
                out.temperature_celsius = edge;
            }
            if out.hotspot_temp_celsius.is_none() {
                out.hotspot_temp_celsius = hotspot;
            }
            if out.memory_temp_celsius.is_none() {
                out.memory_temp_celsius = mem;
            }
        }
        if out.power_watts.is_none() {
            out.power_watts = read_hwmon_power_watts(&hwmon_dir);
        }
        if out.power_limit_watts.is_none() {
            out.power_limit_watts = read_hwmon_power_limit_watts(&hwmon_dir);
        }
        if out.energy_uj.is_none() {
            out.energy_uj = read_sysfs_u64(hwmon_dir.join("energy1_input"))
                .or_else(|| read_first_numbered_hwmon_u64(&hwmon_dir, "energy", "_input"));
        }
        if out.fan_rpm.is_none() {
            out.fan_rpm = read_hwmon_fan_rpm(&hwmon_dir);
        }
        if out.fan_pwm_percent.is_none() {
            out.fan_pwm_percent = read_hwmon_fan_pwm_percent(&hwmon_dir);
        }
        if out.sclk_mhz.is_none() {
            out.sclk_mhz = read_hwmon_sclk_mhz(&hwmon_dir);
        }
    }

    out
}

/// Reads primary GPU edge/die temperature plus optional `junction`/`hotspot` and `mem`/`vram`
/// temperatures from `<hwmon_dir>/temp*_input`.
fn read_hwmon_temps(hwmon_dir: &Path) -> (Option<f32>, Option<f32>, Option<f32>) {
    let Ok(entries) = fs::read_dir(hwmon_dir) else {
        return (None, None, None);
    };
    let mut channels: Vec<(u32, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if let Some(middle) = name_str
            .strip_prefix("temp")
            .and_then(|s| s.strip_suffix("_input"))
            && let Ok(idx) = middle.parse::<u32>()
        {
            channels.push((idx, entry.path()));
        }
    }
    channels.sort_by_key(|(idx, _)| *idx);

    let mut primary: Option<f32> = None;
    let mut fallback: Option<f32> = None;
    let mut hotspot: Option<f32> = None;
    let mut memory: Option<f32> = None;
    let mut label_buf = [0_u8; 64];

    for (idx, path) in channels {
        let Some(milli) = read_sysfs_i64(&path) else {
            continue;
        };
        if !(MIN_VALID_TEMP_MILLIC..=MAX_VALID_TEMP_MILLIC).contains(&milli) {
            continue;
        }
        #[allow(clippy::cast_precision_loss)]
        let celsius = milli as f32 / 1_000.0;

        let label_path = hwmon_dir.join(format!("temp{idx}_label"));
        if let Some(label) = read_sysfs_trimmed(&label_path, &mut label_buf) {
            if primary.is_none()
                && (label.eq_ignore_ascii_case("edge")
                    || label.eq_ignore_ascii_case("gpu")
                    || label.eq_ignore_ascii_case("pkg")
                    || label.eq_ignore_ascii_case("composite"))
            {
                primary = Some(celsius);
            } else if hotspot.is_none()
                && (label.eq_ignore_ascii_case("junction") || label.eq_ignore_ascii_case("hotspot"))
            {
                hotspot = Some(celsius);
            } else if memory.is_none()
                && (label.eq_ignore_ascii_case("mem") || label.eq_ignore_ascii_case("vram"))
            {
                memory = Some(celsius);
            }
        }

        if fallback.is_none() {
            fallback = Some(celsius);
        }
    }

    (primary.or(fallback), hotspot, memory)
}

/// Reads GPU power draw in Watts from `power1_input`, `power1_average`, or lowest `power<N>_*`.
///
/// When `power1_input` reads `0` alongside a non-zero `power1_average` (common on certain
/// `amdgpu` SMU firmwares), falls through to the non-zero average rather than reporting `0 W`.
fn read_hwmon_power_watts(hwmon_dir: &Path) -> Option<f32> {
    let p1_input = read_sysfs_u64(hwmon_dir.join("power1_input"));
    let p1_avg = read_sysfs_u64(hwmon_dir.join("power1_average"));
    let microwatts = p1_input
        .filter(|&v| v > 0)
        .or_else(|| p1_avg.filter(|&v| v > 0))
        .or(p1_input)
        .or(p1_avg)
        .or_else(|| read_first_numbered_hwmon_u64(hwmon_dir, "power", "_input"))
        .or_else(|| read_first_numbered_hwmon_u64(hwmon_dir, "power", "_average"))?;

    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    Some((microwatts as f64 / 1_000_000.0) as f32)
}

/// Reads GPU board power limit in Watts from `power1_cap` or `power1_max`.
fn read_hwmon_power_limit_watts(hwmon_dir: &Path) -> Option<f32> {
    let microwatts = read_sysfs_u64(hwmon_dir.join("power1_cap"))
        .filter(|&v| v > 0)
        .or_else(|| read_sysfs_u64(hwmon_dir.join("power1_max")).filter(|&v| v > 0))
        .or_else(|| read_first_numbered_hwmon_u64(hwmon_dir, "power", "_cap").filter(|&v| v > 0))
        .or_else(|| read_first_numbered_hwmon_u64(hwmon_dir, "power", "_max").filter(|&v| v > 0))?;

    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    Some((microwatts as f64 / 1_000_000.0) as f32)
}

/// Reads GPU fan tachometer in RPM from `fan1_input` or lowest `fan<N>_input`.
fn read_hwmon_fan_rpm(hwmon_dir: &Path) -> Option<u32> {
    let rpm = read_sysfs_u64(hwmon_dir.join("fan1_input"))
        .or_else(|| read_first_numbered_hwmon_u64(hwmon_dir, "fan", "_input"))?;
    u32::try_from(rpm).ok()
}

/// Reads GPU fan PWM duty cycle `[0, 100]` % from `pwm1`.
fn read_hwmon_fan_pwm_percent(hwmon_dir: &Path) -> Option<u8> {
    let raw = read_sysfs_u64(hwmon_dir.join("pwm1"))?;
    let clamped = raw.min(255);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    Some(((clamped as f64 / 255.0) * 100.0).round() as u8)
}

/// Reads `freq1_input` (Hz -> MHz) if it represents `sclk` (or is unlabeled).
fn read_hwmon_sclk_mhz(hwmon_dir: &Path) -> Option<u32> {
    let mut label_buf = [0_u8; 64];
    if let Some(label) = read_sysfs_trimmed(hwmon_dir.join("freq1_label"), &mut label_buf)
        && !label.eq_ignore_ascii_case("sclk")
    {
        return None;
    }
    let hz = read_sysfs_u64(hwmon_dir.join("freq1_input"))?;
    u32::try_from(hz / 1_000_000).ok()
}

fn read_first_numbered_hwmon_u64(hwmon_dir: &Path, prefix: &str, suffix: &str) -> Option<u64> {
    let entries = fs::read_dir(hwmon_dir).ok()?;
    let mut channels: Vec<(u32, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if let Some(middle) = name_str
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
            && let Ok(idx) = middle.parse::<u32>()
        {
            channels.push((idx, entry.path()));
        }
    }
    channels.sort_by_key(|(idx, _)| *idx);

    for (_, path) in channels {
        if let Some(val) = read_sysfs_u64(&path) {
            return Some(val);
        }
    }
    None
}

// ============================================================================
// Tier 2: `/proc/<pid>/fdinfo` DRM Client Scanner & Delta Calculator
// ============================================================================

/// Deduplication identity for a DRM client across duplicate/shared file descriptors.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum ClientIdKey {
    /// Kernel-assigned `drm-client-id` shared across duplicate FDs for one DRM client.
    DrmClientId(String),
    /// Fallback identity when `drm-client-id` is absent on legacy kernels.
    PidFd(u32, String),
}

/// Composite key binding a deduplicated DRM client to its driver and PCI BDF.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct GpuClientKey {
    driver: String,
    pdev: String,
    client: ClientIdKey,
}

/// Cumulative GPU cycle counters reported by `xe` (`drm-cycles-*` / `drm-total-cycles-*`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct EngineCycleSample {
    busy_cycles: u64,
    total_cycles: u64,
}

/// Parsed per-client DRM fdinfo counters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ClientStats {
    engine_ns: BTreeMap<String, u64>,
    engine_cycles: BTreeMap<String, EngineCycleSample>,
    engine_capacities: BTreeMap<String, u64>,
    memory_bytes: BTreeMap<String, u64>,
}

/// Snapshot of all deduplicated DRM clients captured at a monotonic instant.
#[derive(Debug, Clone)]
struct FdinfoBaseline {
    captured_at: Instant,
    clients: BTreeMap<GpuClientKey, ClientStats>,
}

/// Parsed single `/proc/<pid>/fdinfo/<fd>` record.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedFdinfo {
    driver: String,
    pdev: String,
    client_id: Option<String>,
    stats: ClientStats,
}

/// Scans same-UID `/proc/<pid>/fdinfo/*` entries and deduplicates by `(driver, pdev, client_id)`.
fn scan_proc_fdinfo(
    proc_root: &Path,
    expected_uid: Option<u32>,
) -> BTreeMap<GpuClientKey, ClientStats> {
    let mut clients: BTreeMap<GpuClientKey, ClientStats> = BTreeMap::new();
    let Ok(proc_entries) = fs::read_dir(proc_root) else {
        return clients;
    };

    let mut stack_buf = [0_u8; DEFAULT_STACK_BUF_SIZE];

    for entry in proc_entries.flatten() {
        let pid_name = entry.file_name();
        let Some(pid_str) = pid_name.to_str() else {
            continue;
        };
        if pid_str.is_empty() || !pid_str.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };

        // Filter to same-UID processes cleanly before touching `fdinfo/` to avoid permission noise.
        if let Some(uid) = expected_uid {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.uid() != uid {
                continue;
            }
        }

        let fdinfo_dir = entry.path().join("fdinfo");
        let Ok(fd_entries) = fs::read_dir(&fdinfo_dir) else {
            continue;
        };

        for fd_entry in fd_entries.flatten() {
            let Ok(bytes) = read_file_into(fd_entry.path(), &mut stack_buf) else {
                continue;
            };
            let Some(record) = parse_drm_fdinfo(bytes) else {
                continue;
            };

            let client_key = match record.client_id {
                Some(id) => ClientIdKey::DrmClientId(id),
                None => {
                    ClientIdKey::PidFd(pid, fd_entry.file_name().to_string_lossy().into_owned())
                }
            };
            let key = GpuClientKey {
                driver: record.driver,
                pdev: record.pdev,
                client: client_key,
            };

            merge_client_stats(clients.entry(key).or_default(), &record.stats);
        }
    }

    clients
}

/// Merges duplicate-FD stats for the same `(driver, pdev, drm-client-id)` without double-counting.
fn merge_client_stats(dest: &mut ClientStats, incoming: &ClientStats) {
    for (engine, &ns) in &incoming.engine_ns {
        dest.engine_ns
            .entry(engine.clone())
            .and_modify(|cur| *cur = (*cur).max(ns))
            .or_insert(ns);
    }

    for (engine, &sample) in &incoming.engine_cycles {
        dest.engine_cycles
            .entry(engine.clone())
            .and_modify(|cur| {
                // Keep (busy, total) pairwise consistent from the fresher sample.
                if sample.total_cycles > cur.total_cycles
                    || (sample.total_cycles == cur.total_cycles
                        && sample.busy_cycles > cur.busy_cycles)
                {
                    *cur = sample;
                }
            })
            .or_insert(sample);
    }

    for (engine, &cap) in &incoming.engine_capacities {
        dest.engine_capacities
            .entry(engine.clone())
            .and_modify(|cur| *cur = (*cur).max(cap))
            .or_insert(cap);
    }

    for (region, &bytes) in &incoming.memory_bytes {
        dest.memory_bytes
            .entry(region.clone())
            .and_modify(|cur| *cur = (*cur).max(bytes))
            .or_insert(bytes);
    }
}

/// Intermediate builder state while parsing lines of a single DRM `fdinfo` file.
#[derive(Debug, Default)]
struct FdinfoParseAcc {
    driver: Option<String>,
    pdev: String,
    client_id: Option<String>,
    stats: ClientStats,
    raw_busy_cycles: BTreeMap<String, u64>,
    raw_total_cycles: BTreeMap<String, u64>,
    resident_mem: BTreeMap<String, u64>,
}

/// Parses a Linux `/proc/<pid>/fdinfo/<fd>` payload into DRM client stats.
///
/// Performs a zero-allocation fast-path scan and returns `None` immediately for non-DRM FDs.
fn parse_drm_fdinfo(bytes: &[u8]) -> Option<ParsedFdinfo> {
    // Fast-path reject for the ~98% of user FDs that are not DRM file descriptors.
    if !split_lines(bytes).any(|line| line.starts_with(b"drm-driver:")) {
        return None;
    }

    let mut acc = FdinfoParseAcc::default();
    for line in split_lines(bytes) {
        if line.starts_with(b"drm-") {
            parse_drm_fdinfo_line(line, &mut acc);
        }
    }

    for (engine, busy_cycles) in acc.raw_busy_cycles {
        if let Some(&total_cycles) = acc.raw_total_cycles.get(&engine) {
            acc.stats.engine_cycles.insert(
                engine,
                EngineCycleSample {
                    busy_cycles,
                    total_cycles,
                },
            );
        }
    }

    for (region, mem_bytes) in acc.resident_mem {
        acc.stats.memory_bytes.entry(region).or_insert(mem_bytes);
    }

    Some(ParsedFdinfo {
        driver: acc.driver?,
        pdev: acc.pdev,
        client_id: acc.client_id,
        stats: acc.stats,
    })
}

fn parse_drm_fdinfo_line(line: &[u8], acc: &mut FdinfoParseAcc) {
    let Some(colon) = line.iter().position(|&b| b == b':') else {
        return;
    };
    let key = trim_ascii(&line[..colon]);
    let val = trim_ascii(&line[colon + 1..]);

    if key == b"drm-driver" {
        if let Ok(s) = std::str::from_utf8(val)
            && !s.is_empty()
        {
            acc.driver = Some(s.to_owned());
        }
    } else if key == b"drm-pdev" {
        if let Ok(s) = std::str::from_utf8(val)
            && !s.is_empty()
        {
            acc.pdev = normalize_pci_bdf(s);
        }
    } else if key == b"drm-client-id" {
        if let Ok(s) = std::str::from_utf8(val)
            && !s.is_empty()
        {
            acc.client_id = Some(s.to_owned());
        }
    } else if let Some(engine_bytes) = key.strip_prefix(b"drm-engine-capacity-") {
        // Must be checked BEFORE `drm-engine-` so `capacity-video` is never parsed as an engine.
        if let (Ok(engine), Some(cap)) = (std::str::from_utf8(engine_bytes), parse_u64_ascii(val))
            && !engine.is_empty()
        {
            acc.stats
                .engine_capacities
                .insert(engine.to_owned(), cap.max(1));
        }
    } else if let Some(engine_bytes) = key.strip_prefix(b"drm-engine-") {
        if let (Ok(engine), Some(ns)) = (
            std::str::from_utf8(engine_bytes),
            parse_fdinfo_duration_ns(val),
        ) && !engine.is_empty()
        {
            acc.stats.engine_ns.insert(engine.to_owned(), ns);
        }
    } else if let Some(engine_bytes) = key.strip_prefix(b"drm-cycles-") {
        if let (Ok(engine), Some(cycles)) =
            (std::str::from_utf8(engine_bytes), parse_u64_ascii(val))
            && !engine.is_empty()
        {
            acc.raw_busy_cycles.insert(engine.to_owned(), cycles);
        }
    } else if let Some(engine_bytes) = key.strip_prefix(b"drm-total-cycles-") {
        if let (Ok(engine), Some(total)) = (std::str::from_utf8(engine_bytes), parse_u64_ascii(val))
            && !engine.is_empty()
        {
            acc.raw_total_cycles.insert(engine.to_owned(), total);
        }
    } else if let Some(region_bytes) = key.strip_prefix(b"drm-memory-") {
        if let (Ok(region), Some(mem_bytes)) = (
            std::str::from_utf8(region_bytes),
            parse_fdinfo_memory_bytes(val),
        ) && !region.is_empty()
        {
            acc.stats.memory_bytes.insert(region.to_owned(), mem_bytes);
        }
    } else if let Some(region_bytes) = key.strip_prefix(b"drm-total-") {
        if let (Ok(region), Some(mem_bytes)) = (
            std::str::from_utf8(region_bytes),
            parse_fdinfo_memory_bytes(val),
        ) && !region.is_empty()
        {
            acc.stats
                .memory_bytes
                .entry(region.to_owned())
                .or_insert(mem_bytes);
        }
    } else if let Some(region_bytes) = key.strip_prefix(b"drm-resident-")
        && let (Ok(region), Some(mem_bytes)) = (
            std::str::from_utf8(region_bytes),
            parse_fdinfo_memory_bytes(val),
        )
        && !region.is_empty()
    {
        acc.resident_mem.insert(region.to_owned(), mem_bytes);
    }
}

/// Parses a DRM fdinfo duration value (`"1107872069096 ns"`, `"500 us"`, etc.) into nanoseconds.
fn parse_fdinfo_duration_ns(val: &[u8]) -> Option<u64> {
    let mut tokens = split_ascii_whitespace(val);
    let num = parse_u64_ascii(tokens.next()?)?;
    match tokens.next() {
        None | Some(b"ns") => Some(num),
        Some(b"us") => num.checked_mul(1_000),
        Some(b"ms") => num.checked_mul(1_000_000),
        Some(b"s") => num.checked_mul(1_000_000_000),
        _ => None,
    }
}

/// Parses a DRM fdinfo memory size (`"418364 KiB"`, `"40 MiB"`, `"2 GiB"`, `"0"`) into bytes.
fn parse_fdinfo_memory_bytes(val: &[u8]) -> Option<u64> {
    let mut tokens = split_ascii_whitespace(val);
    let num = parse_u64_ascii(tokens.next()?)?;
    match tokens.next() {
        None => Some(num),
        Some(unit) if unit.eq_ignore_ascii_case(b"b") => Some(num),
        Some(unit)
            if unit.eq_ignore_ascii_case(b"kib")
                || unit.eq_ignore_ascii_case(b"kb")
                || unit.eq_ignore_ascii_case(b"k") =>
        {
            Some(num.saturating_mul(1024))
        }
        Some(unit)
            if unit.eq_ignore_ascii_case(b"mib")
                || unit.eq_ignore_ascii_case(b"mb")
                || unit.eq_ignore_ascii_case(b"m") =>
        {
            Some(num.saturating_mul(1024 * 1024))
        }
        Some(unit)
            if unit.eq_ignore_ascii_case(b"gib")
                || unit.eq_ignore_ascii_case(b"gb")
                || unit.eq_ignore_ascii_case(b"g") =>
        {
            Some(num.saturating_mul(1024 * 1024 * 1024))
        }
        _ => None,
    }
}

/// Recognizes dedicated VRAM region names across `amdgpu` (`vram`), Intel `xe` (`vram0`, `vram1`),
/// and Intel `i915` (`local0`, `local1`).
fn is_fdinfo_vram_region(region: &str) -> bool {
    region == "vram"
        || region
            .strip_prefix("vram")
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        || region
            .strip_prefix("local")
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

/// Recognizes system/GTT memory region names across `amdgpu` (`gtt`), Intel `xe` (`system`),
/// and Intel `i915` (`system0`).
fn is_fdinfo_gtt_region(region: &str) -> bool {
    region == "gtt"
        || region == "system"
        || region
            .strip_prefix("system")
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

/// Attaches Tier-2 per-engine utilization deltas (and optional memory fallbacks) to awake GPUs.
fn apply_fdinfo_to_gpus(
    gpus: &mut [DrmGpuSnapshot],
    prev: Option<&FdinfoBaseline>,
    curr: &FdinfoBaseline,
) {
    let sole_driver_flags: Vec<bool> = gpus
        .iter()
        .map(|gpu| {
            gpus.iter()
                .filter(|other| other.driver == gpu.driver)
                .count()
                == 1
        })
        .collect();

    let dt_ns = prev.map_or(0_u128, |p| {
        curr.captured_at
            .saturating_duration_since(p.captured_at)
            .as_nanos()
    });

    for (gpu, sole_driver_gpu) in gpus.iter_mut().zip(sole_driver_flags) {
        if is_suspended_state(gpu.power_state) {
            continue;
        }

        let mut engine_busy_pct: BTreeMap<String, f64> = BTreeMap::new();
        let mut fdinfo_vram_bytes: u64 = 0;
        let mut saw_vram = false;
        let mut fdinfo_gtt_bytes: u64 = 0;
        let mut saw_gtt = false;

        for (key, curr_client) in &curr.clients {
            if !client_matches_gpu(key, gpu, sole_driver_gpu) {
                continue;
            }

            for (region, &bytes) in &curr_client.memory_bytes {
                if is_fdinfo_vram_region(region) {
                    fdinfo_vram_bytes = fdinfo_vram_bytes.saturating_add(bytes);
                    saw_vram = true;
                } else if is_fdinfo_gtt_region(region) {
                    fdinfo_gtt_bytes = fdinfo_gtt_bytes.saturating_add(bytes);
                    saw_gtt = true;
                }
            }

            let Some(prev_baseline) = prev else {
                continue;
            };
            let Some(prev_client) = prev_baseline.clients.get(key) else {
                continue;
            };

            accumulate_client_engine_deltas(prev_client, curr_client, dt_ns, &mut engine_busy_pct);
        }

        if gpu.vram_used_bytes.is_none() && saw_vram {
            gpu.vram_used_bytes = Some(fdinfo_vram_bytes);
        }
        if gpu.gtt_used_bytes.is_none() && saw_gtt {
            gpu.gtt_used_bytes = Some(fdinfo_gtt_bytes);
        }

        if !engine_busy_pct.is_empty() {
            let engines: Vec<DrmEngineUsage> = engine_busy_pct
                .into_iter()
                .map(|(name, pct)| {
                    #[allow(clippy::cast_possible_truncation)]
                    let busy_percent = (pct as f32).clamp(0.0, 100.0);
                    DrmEngineUsage { name, busy_percent }
                })
                .collect();

            if gpu.gpu_busy_percent.is_none() {
                gpu.gpu_busy_percent = engines.iter().map(|e| e.busy_percent).reduce(f32::max);
            }
            gpu.fdinfo_engines = engines;
        }
    }
}

/// Checks whether a parsed fdinfo client belongs to `gpu`.
fn client_matches_gpu(key: &GpuClientKey, gpu: &DrmGpuSnapshot, sole_driver_gpu: bool) -> bool {
    if key.driver != gpu.driver {
        return false;
    }
    if !key.pdev.is_empty() && !gpu.pci_bus_id.is_empty() {
        return key.pdev == gpu.pci_bus_id;
    }
    sole_driver_gpu
}

/// Adds a single client's nanosecond or cycle-based engine busy percentages into `engine_busy_pct`.
fn accumulate_client_engine_deltas(
    prev_client: &ClientStats,
    curr_client: &ClientStats,
    dt_ns: u128,
    engine_busy_pct: &mut BTreeMap<String, f64>,
) {
    if dt_ns > 0 {
        #[allow(clippy::cast_precision_loss)]
        let dt_f64 = dt_ns as f64;

        for (engine, &curr_ns) in &curr_client.engine_ns {
            let Some(&prev_ns) = prev_client.engine_ns.get(engine) else {
                continue;
            };
            let delta_ns = curr_ns.saturating_sub(prev_ns);
            let capacity = curr_client
                .engine_capacities
                .get(engine)
                .copied()
                .unwrap_or(1)
                .max(1);
            #[allow(clippy::cast_precision_loss)]
            let pct = (delta_ns as f64 / (dt_f64 * capacity as f64)) * 100.0;
            *engine_busy_pct.entry(engine.clone()).or_insert(0.0) += pct;
        }
    }

    for (engine, &curr_cyc) in &curr_client.engine_cycles {
        // Do not double-count if the same engine already reported nanosecond counters.
        if curr_client.engine_ns.contains_key(engine) {
            continue;
        }
        let Some(&prev_cyc) = prev_client.engine_cycles.get(engine) else {
            continue;
        };
        let delta_total = curr_cyc.total_cycles.saturating_sub(prev_cyc.total_cycles);
        if delta_total == 0 {
            continue;
        }
        let delta_busy = curr_cyc.busy_cycles.saturating_sub(prev_cyc.busy_cycles);
        let capacity = curr_client
            .engine_capacities
            .get(engine)
            .copied()
            .unwrap_or(1)
            .max(1);
        #[allow(clippy::cast_precision_loss)]
        let pct = (delta_busy as f64 / (delta_total as f64 * capacity as f64)) * 100.0;
        *engine_busy_pct.entry(engine.clone()).or_insert(0.0) += pct;
    }
}

// ============================================================================
// Small Numeric Helpers
// ============================================================================

fn parse_prefixed_u32(name: &str, prefix: &str) -> Option<u32> {
    let suffix = name.strip_prefix(prefix)?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffix.parse::<u32>().ok()
}

fn max_option_u32(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.max(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::time::Duration;

    use super::*;

    fn write_file(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(path, content).expect("write fixture file");
    }

    /// Creates a realistic sysfs PCI-backed DRM card fixture with `device` and `device/driver` symlinks.
    fn create_pci_drm_card(
        sys_root: &Path,
        card_name: &str,
        bdf: &str,
        driver: &str,
        vendor_hex: &str,
        device_hex: &str,
        runtime_status: Option<&str>,
    ) -> (PathBuf, PathBuf) {
        let pci_dev = sys_root.join("devices/pci0000:00").join(bdf);
        let driver_target = sys_root.join("bus/pci/drivers").join(driver);
        let card_dir = sys_root.join("class/drm").join(card_name);

        fs::create_dir_all(&pci_dev).expect("create pci device dir");
        fs::create_dir_all(&driver_target).expect("create driver dir");
        fs::create_dir_all(&card_dir).expect("create card dir");

        symlink(&pci_dev, card_dir.join("device")).expect("symlink card/device");
        symlink(&driver_target, pci_dev.join("driver")).expect("symlink device/driver");

        write_file(&pci_dev.join("vendor"), vendor_hex);
        write_file(&pci_dev.join("device"), device_hex);
        if let Some(status) = runtime_status {
            write_file(&pci_dev.join("power/runtime_status"), status);
        }

        (card_dir, pci_dev)
    }

    #[test]
    fn intel_i915_multi_gt_and_bonobo_ws_quirk_skips_nvidia_and_connectors() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let proc_root = tmp.path().join("proc");
        let sys_root = tmp.path().join("sys");

        // card0: proprietary NVIDIA (must be skipped by gpu_drm; owned by gpu_nvml).
        create_pci_drm_card(
            &sys_root,
            "card0",
            "0000:02:00.0",
            "nvidia",
            "0x10de\n",
            "0x2c58\n",
            Some("active\n"),
        );

        // Connector & render node entries that must be ignored cleanly.
        fs::create_dir_all(sys_root.join("class/drm/card0-DP-1")).expect("connector");
        fs::create_dir_all(sys_root.join("class/drm/card1-eDP-2")).expect("connector");
        fs::create_dir_all(sys_root.join("class/drm/renderD128")).expect("render node");
        write_file(&sys_root.join("class/drm/version"), "drm 1.1.0 20060810\n");

        // card1: Intel Arrow Lake i915 multi-GT with Bonobo WS quirk (`gt_act_freq_mhz=0` while `gt0=550`).
        let (card1, _) = create_pci_drm_card(
            &sys_root,
            "card1",
            "0000:00:02.0",
            "i915",
            "0x8086\n",
            "0x7d67\n",
            Some("active\n"),
        );

        write_file(&card1.join("gt_act_freq_mhz"), "0\n");
        write_file(&card1.join("gt_cur_freq_mhz"), "1300\n");
        write_file(&card1.join("gt_min_freq_mhz"), "100\n");
        write_file(&card1.join("gt_max_freq_mhz"), "1900\n");
        write_file(&card1.join("gt_RP0_freq_mhz"), "1900\n");
        write_file(&card1.join("gt_RP1_freq_mhz"), "550\n");
        write_file(&card1.join("gt_RPn_freq_mhz"), "550\n");

        // gt0 (render GT) active at 550 MHz.
        write_file(&card1.join("gt/gt0/rps_act_freq_mhz"), "550\n");
        write_file(&card1.join("gt/gt0/rps_cur_freq_mhz"), "550\n");
        write_file(&card1.join("gt/gt0/rps_min_freq_mhz"), "550\n");
        write_file(&card1.join("gt/gt0/rps_max_freq_mhz"), "1900\n");
        write_file(&card1.join("gt/gt0/rps_boost_freq_mhz"), "1900\n");

        // gt1 (media GT) in RC6 sleep (act=0).
        write_file(&card1.join("gt/gt1/rps_act_freq_mhz"), "0\n");
        write_file(&card1.join("gt/gt1/rps_cur_freq_mhz"), "1300\n");
        write_file(&card1.join("gt/gt1/rps_min_freq_mhz"), "100\n");
        write_file(&card1.join("gt/gt1/rps_max_freq_mhz"), "1300\n");
        write_file(&card1.join("gt/gt1/rps_boost_freq_mhz"), "1300\n");

        let mut collector = DrmGpuCollector::with_roots(&proc_root, &sys_root);
        let gpus = collector.poll(false);

        assert_eq!(gpus.len(), 1);
        let gpu = &gpus[0];
        assert_eq!(gpu.card_name, "card1");
        assert_eq!(gpu.pci_bus_id, "0000:00:02.0");
        assert_eq!(gpu.vendor, GpuVendor::Intel);
        assert_eq!(gpu.vendor_id, 0x8086);
        assert_eq!(gpu.device_id, 0x7d67);
        assert_eq!(gpu.driver, "i915");
        assert_eq!(gpu.power_state, GpuPowerState::Active);
        // Must surface gt0's live 550 MHz instead of stale top-level 0 MHz!
        assert_eq!(gpu.act_freq_mhz, Some(550));
        assert_eq!(gpu.cur_freq_mhz, Some(1300));
        assert_eq!(gpu.min_freq_mhz, Some(100));
        assert_eq!(gpu.max_freq_mhz, Some(1900));
        assert_eq!(
            gpu.gt_freqs,
            vec![
                DrmGtFreq {
                    gt_index: 0,
                    act_freq_mhz: Some(550),
                    cur_freq_mhz: Some(550),
                    min_freq_mhz: Some(550),
                    max_freq_mhz: Some(1900),
                    boost_freq_mhz: Some(1900),
                },
                DrmGtFreq {
                    gt_index: 1,
                    act_freq_mhz: Some(0),
                    cur_freq_mhz: Some(1300),
                    min_freq_mhz: Some(100),
                    max_freq_mhz: Some(1300),
                    boost_freq_mhz: Some(1300),
                },
            ]
        );
        assert_eq!(gpu.fdinfo_engines, Vec::new());
        assert_eq!(collector.fdinfo_scans, 0);
    }

    #[test]
    fn intel_i915_top_level_only_fallback_uses_rp0_and_rpn() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let sys_root = tmp.path().join("sys");

        let (card0, _) = create_pci_drm_card(
            &sys_root,
            "card0",
            "0000:00:02.0",
            "i915",
            "0x8086\n",
            "0x9a49\n",
            Some("active\n"),
        );

        // Legacy single-GT i915 layout: no `gt/` subdir, RPn/RP0 fallback for min/max.
        write_file(&card0.join("gt_act_freq_mhz"), "750\n");
        write_file(&card0.join("gt_cur_freq_mhz"), "800\n");
        write_file(&card0.join("gt_RPn_freq_mhz"), "300\n");
        write_file(&card0.join("gt_RP0_freq_mhz"), "1350\n");

        let mut collector = DrmGpuCollector::with_roots(tmp.path().join("proc"), &sys_root);
        let gpus = collector.poll(false);

        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].act_freq_mhz, Some(750));
        assert_eq!(gpus[0].cur_freq_mhz, Some(800));
        assert_eq!(gpus[0].min_freq_mhz, Some(300));
        assert_eq!(gpus[0].max_freq_mhz, Some(1350));
        assert_eq!(gpus[0].gt_freqs, Vec::new());
    }

    #[test]
    fn intel_xe_tile_gt_freq_layout_and_embedded_hwmon() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let sys_root = tmp.path().join("sys");

        let (_, pci_dev) = create_pci_drm_card(
            &sys_root,
            "card0",
            "0000:03:00.0",
            "xe",
            "0x8086\n",
            "0x56a0\n",
            Some("active\n"),
        );

        // Tile 0, GT 0 (render)
        write_file(&pci_dev.join("tile0/gt0/freq0/act_freq"), "2100\n");
        write_file(&pci_dev.join("tile0/gt0/freq0/cur_freq"), "2150\n");
        write_file(&pci_dev.join("tile0/gt0/freq0/min_freq"), "300\n");
        write_file(&pci_dev.join("tile0/gt0/freq0/max_freq"), "2400\n");

        // Tile 0, GT 1 (media) using rpn_freq/rp0_freq fallbacks
        write_file(&pci_dev.join("tile0/gt1/freq0/act_freq"), "1100\n");
        write_file(&pci_dev.join("tile0/gt1/freq0/cur_freq"), "1200\n");
        write_file(&pci_dev.join("tile0/gt1/freq0/rpn_freq"), "200\n");
        write_file(&pci_dev.join("tile0/gt1/freq0/rp0_freq"), "1600\n");

        // Embedded Arc hwmon
        write_file(&pci_dev.join("hwmon/hwmon0/temp1_input"), "51250\n");
        write_file(&pci_dev.join("hwmon/hwmon0/power1_input"), "62500000\n");
        write_file(&pci_dev.join("hwmon/hwmon0/fan1_input"), "1450\n");

        let mut collector = DrmGpuCollector::with_roots(tmp.path().join("proc"), &sys_root);
        let gpus = collector.poll(false);

        assert_eq!(gpus.len(), 1);
        let gpu = &gpus[0];
        assert_eq!(gpu.driver, "xe");
        assert_eq!(gpu.vendor, GpuVendor::Intel);
        assert_eq!(gpu.act_freq_mhz, Some(2100));
        assert_eq!(gpu.cur_freq_mhz, Some(2150));
        assert_eq!(gpu.min_freq_mhz, Some(200));
        assert_eq!(gpu.max_freq_mhz, Some(2400));
        assert_eq!(gpu.gt_freqs.len(), 2);
        assert_eq!(gpu.gt_freqs[0].gt_index, 0);
        assert_eq!(gpu.gt_freqs[0].act_freq_mhz, Some(2100));
        assert_eq!(gpu.gt_freqs[1].gt_index, 1);
        assert_eq!(gpu.gt_freqs[1].min_freq_mhz, Some(200));
        assert_eq!(gpu.gt_freqs[1].max_freq_mhz, Some(1600));
        assert_eq!(gpu.temperature_celsius, Some(51.25));
        assert_eq!(gpu.power_watts, Some(62.5));
        assert_eq!(gpu.fan_rpm, Some(1450));
    }

    #[test]
    fn amd_amdgpu_busy_vram_gtt_dpm_clocks_and_hwmon() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let sys_root = tmp.path().join("sys");

        // Desktop AMD GPUs often report `unsupported` runtime_status -> Unknown (still awake!).
        let (_, pci_dev) = create_pci_drm_card(
            &sys_root,
            "card0",
            "0000:03:00.0",
            "amdgpu",
            "0x1002\n",
            "0x744c\n",
            Some("unsupported\n"),
        );

        write_file(&pci_dev.join("gpu_busy_percent"), "73\n");
        write_file(&pci_dev.join("mem_info_vram_used"), "4294967296\n");
        write_file(&pci_dev.join("mem_info_vram_total"), "25769803776\n");
        write_file(&pci_dev.join("mem_info_gtt_used"), "536870912\n");
        write_file(&pci_dev.join("mem_info_gtt_total"), "17179869184\n");
        write_file(
            &pci_dev.join("pp_dpm_sclk"),
            "0: 500Mhz \n1: 1850Mhz *\n2: 2500Mhz \n",
        );
        write_file(&pci_dev.join("pp_dpm_mclk"), "0: 96Mhz \n1: 1249Mhz *\n");

        // Hwmon with junction + edge (prefer `edge` over `junction`) + power1_average + fan1_input.
        write_file(&pci_dev.join("hwmon/hwmon3/temp1_input"), "68000\n");
        write_file(&pci_dev.join("hwmon/hwmon3/temp1_label"), "junction\n");
        write_file(&pci_dev.join("hwmon/hwmon3/temp2_input"), "54500\n");
        write_file(&pci_dev.join("hwmon/hwmon3/temp2_label"), "edge\n");
        write_file(&pci_dev.join("hwmon/hwmon3/power1_average"), "185500000\n");
        write_file(&pci_dev.join("hwmon/hwmon3/fan1_input"), "1620\n");

        let mut collector = DrmGpuCollector::with_roots(tmp.path().join("proc"), &sys_root);
        let gpus = collector.poll(false);

        assert_eq!(gpus.len(), 1);
        let gpu = &gpus[0];
        assert_eq!(gpu.vendor, GpuVendor::Amd);
        assert_eq!(gpu.driver, "amdgpu");
        assert_eq!(gpu.power_state, GpuPowerState::Unknown);
        assert_eq!(gpu.gpu_busy_percent, Some(73.0));
        assert_eq!(gpu.vram_used_bytes, Some(4_294_967_296));
        assert_eq!(gpu.vram_total_bytes, Some(25_769_803_776));
        assert_eq!(gpu.gtt_used_bytes, Some(536_870_912));
        assert_eq!(gpu.gtt_total_bytes, Some(17_179_869_184));
        assert_eq!(gpu.cur_freq_mhz, Some(1850));
        assert_eq!(gpu.act_freq_mhz, Some(1850));
        assert_eq!(gpu.min_freq_mhz, Some(500));
        assert_eq!(gpu.max_freq_mhz, Some(2500));
        assert_eq!(gpu.temperature_celsius, Some(54.5));
        assert_eq!(gpu.power_watts, Some(185.5));
        assert_eq!(gpu.fan_rpm, Some(1620));

        // Verify pure pp_dpm parser on `pp_dpm_mclk` syntax as well.
        let mclk = parse_amdgpu_pp_dpm(b"0: 96Mhz \n1: 1249Mhz *\n");
        assert_eq!(
            mclk,
            AmdDpmTable {
                active: Some(1249),
                min: Some(96),
                max: Some(1249),
            }
        );
    }

    #[test]
    fn suspended_and_transitioning_gpus_skip_sysfs_and_fdinfo_cleanly() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let proc_root = tmp.path().join("proc");
        let sys_root = tmp.path().join("sys");

        let (_, d3_dev) = create_pci_drm_card(
            &sys_root,
            "card0",
            "0000:03:00.0",
            "amdgpu",
            "0x1002\n",
            "0x7480\n",
            Some("suspended\n"),
        );
        // Populate sysfs files that MUST NOT be read when suspended in D3.
        write_file(&d3_dev.join("gpu_busy_percent"), "99\n");
        write_file(&d3_dev.join("mem_info_vram_used"), "1048576\n");
        write_file(&d3_dev.join("pp_dpm_sclk"), "0: 2000Mhz *\n");
        write_file(&d3_dev.join("hwmon/hwmon0/temp1_input"), "55000\n");

        let (trans_card, _) = create_pci_drm_card(
            &sys_root,
            "card1",
            "0000:00:02.0",
            "i915",
            "0x8086\n",
            "0x7d67\n",
            Some("suspending\n"),
        );
        write_file(&trans_card.join("gt_act_freq_mhz"), "900\n");

        let mut collector = DrmGpuCollector::with_roots(&proc_root, &sys_root);
        let gpus = collector.poll(true);

        assert_eq!(gpus.len(), 2);
        assert_eq!(gpus[0].power_state, GpuPowerState::SuspendedD3);
        assert_eq!(gpus[0].pci_bus_id, "0000:03:00.0");
        assert!(gpus[0].gpu_busy_percent.is_none());
        assert!(gpus[0].vram_used_bytes.is_none());
        assert!(gpus[0].cur_freq_mhz.is_none());
        assert!(gpus[0].temperature_celsius.is_none());
        assert_eq!(gpus[0].fdinfo_engines, Vec::new());

        assert_eq!(gpus[1].power_state, GpuPowerState::Transitioning);
        assert!(gpus[1].act_freq_mhz.is_none());

        // No awake GPU -> Tier-2 `/proc` fdinfo scan skipped entirely.
        assert_eq!(collector.fdinfo_scans, 0);
    }

    fn write_i915_client_fdinfo(
        proc_root: &Path,
        pid: u32,
        fds: &[u32],
        client_id: u64,
        render_ns: u64,
        video_ns: Option<u64>,
        copy_ns: u64,
    ) {
        use std::fmt::Write;
        let mut payload = format!(
            "pos:\t0\nflags:\t02104002\ndrm-driver:\ti915\ndrm-client-id:\t{client_id}\n\
             drm-pdev:\t0000:00:02.0\ndrm-engine-render:\t{render_ns} ns\n\
             drm-engine-copy:\t{copy_ns} ns\n"
        );
        if let Some(vid) = video_ns {
            let _ = write!(
                payload,
                "drm-engine-video:\t{vid} ns\ndrm-engine-capacity-video:\t2\n"
            );
        }
        for &fd in fds {
            write_file(&proc_root.join(format!("{pid}/fdinfo/{fd}")), &payload);
        }
    }

    #[test]
    fn tier2_fdinfo_engine_delta_client_dedup_capacity_and_strict_gating() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let proc_root = tmp.path().join("proc");
        let sys_root = tmp.path().join("sys");

        create_pci_drm_card(
            &sys_root,
            "card1",
            "0000:00:02.0",
            "i915",
            "0x8086\n",
            "0x7d67\n",
            Some("active\n"),
        );

        // Non-DRM FD noise that must be rejected on the fast path.
        write_file(
            &proc_root.join("3000/fdinfo/3"),
            "pos:\t0\nflags:\t0100002\nmnt_id:\t24\n",
        );

        // Client 37 owns 3 duplicate FDs (matching live Bonobo WS PID 2671); client 99 owns 1 FD.
        write_i915_client_fdinfo(
            &proc_root,
            1000,
            &[55, 56, 57],
            37,
            1_000_000_000,
            Some(2_000_000_000),
            0,
        );
        write_i915_client_fdinfo(&proc_root, 2000, &[12], 99, 500_000_000, None, 100_000_000);

        let mut collector = DrmGpuCollector::with_roots(&proc_root, &sys_root);
        let t0 = Instant::now();

        // 1. Strict gating: `include_fdinfo == false` MUST NEVER scan `/proc`.
        let gpus_disabled = collector.poll_at(false, t0);
        assert_eq!(collector.fdinfo_scans, 0);
        assert_eq!(gpus_disabled[0].fdinfo_engines, Vec::new());
        assert!(gpus_disabled[0].gpu_busy_percent.is_none());

        // 2. First enabled poll establishes baseline (no delta yet).
        let t1 = t0 + Duration::from_secs(1);
        let gpus_base = collector.poll_at(true, t1);
        assert_eq!(collector.fdinfo_scans, 1);
        assert_eq!(gpus_base[0].fdinfo_engines, Vec::new());

        // 3. Advance counters over 1.0s:
        //    - Client 37 (3 dup FDs): render +400ms (40%), video +1000ms on capacity 2 (50%)
        //    - Client 99: render +250ms (25%), copy +100ms (10%)
        //    Expected totals: render = 65%, video = 50%, copy = 10%, aggregate gpu_busy = 65%.
        write_i915_client_fdinfo(
            &proc_root,
            1000,
            &[55, 56, 57],
            37,
            1_400_000_000,
            Some(3_000_000_000),
            0,
        );
        write_i915_client_fdinfo(&proc_root, 2000, &[12], 99, 750_000_000, None, 200_000_000);

        let t2 = t1 + Duration::from_secs(1);
        let gpus_delta = collector.poll_at(true, t2);
        assert_eq!(collector.fdinfo_scans, 2);
        assert_eq!(gpus_delta.len(), 1);

        let engines = &gpus_delta[0].fdinfo_engines;
        assert_eq!(engines.len(), 3);
        assert_eq!(engines[0].name, "copy");
        assert!((engines[0].busy_percent - 10.0).abs() < 0.05);
        assert_eq!(engines[1].name, "render");
        assert!((engines[1].busy_percent - 65.0).abs() < 0.05);
        assert_eq!(engines[2].name, "video");
        assert!((engines[2].busy_percent - 50.0).abs() < 0.05);

        let agg = gpus_delta[0]
            .gpu_busy_percent
            .expect("fdinfo-derived gpu_busy_percent");
        assert!((agg - 65.0).abs() < 0.05);

        // 4. Client 37 exits; surviving client 99 advances render +300ms over 1.0s -> 30.0%.
        fs::remove_dir_all(proc_root.join("1000")).expect("remove exited pid");
        write_i915_client_fdinfo(
            &proc_root,
            2000,
            &[12],
            99,
            1_050_000_000,
            None,
            200_000_000,
        );

        let t3 = t2 + Duration::from_secs(1);
        let gpus_after_exit = collector.poll_at(true, t3);
        let render = gpus_after_exit[0]
            .fdinfo_engines
            .iter()
            .find(|e| e.name == "render")
            .expect("render engine");
        assert!((render.busy_percent - 30.0).abs() < 0.05);

        // 5. Turning `include_fdinfo` back off skips `/proc` again immediately.
        let gpus_off_again = collector.poll_at(false, t3 + Duration::from_secs(1));
        assert_eq!(collector.fdinfo_scans, 3);
        assert_eq!(gpus_off_again[0].fdinfo_engines, Vec::new());
    }

    #[test]
    fn tier2_fdinfo_xe_cycles_and_memory_fallback() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let proc_root = tmp.path().join("proc");
        let sys_root = tmp.path().join("sys");

        create_pci_drm_card(
            &sys_root,
            "card0",
            "0000:03:00.0",
            "xe",
            "0x8086\n",
            "0x56a0\n",
            Some("active\n"),
        );

        let write_xe_fd = |busy: u64, total: u64| {
            let payload = format!(
                "\
drm-driver:\txe
drm-client-id:\t7
drm-pdev:\t0000:03:00.0
drm-cycles-rcs:\t{busy}
drm-total-cycles-rcs:\t{total}
drm-memory-vram:\t256 MiB
drm-memory-gtt:\t64 MiB
"
            );
            write_file(&proc_root.join("4200/fdinfo/9"), &payload);
        };

        write_xe_fd(1_000, 10_000);

        let mut collector = DrmGpuCollector::with_roots(&proc_root, &sys_root);
        let t0 = Instant::now();
        let first = collector.poll_at(true, t0);
        assert_eq!(first[0].vram_used_bytes, Some(256 * 1024 * 1024));
        assert_eq!(first[0].gtt_used_bytes, Some(64 * 1024 * 1024));
        assert_eq!(first[0].fdinfo_engines, Vec::new());

        // +3,500 busy cycles out of +10,000 total cycles -> 35.0%
        write_xe_fd(4_500, 20_000);
        let second = collector.poll_at(true, t0 + Duration::from_secs(1));
        assert_eq!(second[0].fdinfo_engines.len(), 1);
        assert_eq!(second[0].fdinfo_engines[0].name, "rcs");
        assert!((second[0].fdinfo_engines[0].busy_percent - 35.0).abs() < 0.05);
        assert!((second[0].gpu_busy_percent.expect("busy") - 35.0).abs() < 0.05);
    }

    #[test]
    fn tier2_fdinfo_skips_other_uids_cleanly() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let proc_root = tmp.path().join("proc");
        let sys_root = tmp.path().join("sys");

        create_pci_drm_card(
            &sys_root,
            "card0",
            "0000:00:02.0",
            "i915",
            "0x8086\n",
            "0x7d67\n",
            Some("active\n"),
        );

        let write_fd = |ns: u64| {
            write_file(
                &proc_root.join("5000/fdinfo/4"),
                &format!(
                    "drm-driver:\ti915\ndrm-client-id:\t1\ndrm-pdev:\t0000:00:02.0\ndrm-engine-render:\t{ns} ns\n"
                ),
            );
        };
        write_fd(100_000_000);

        let mut collector = DrmGpuCollector::with_roots(&proc_root, &sys_root);
        // Simulate running as a different UID than the owner of `/proc/5000`.
        let fake_other_uid = detect_current_uid().map_or(999_999, |uid| uid.wrapping_add(1));
        collector.set_current_uid_for_test(Some(fake_other_uid));

        let t0 = Instant::now();
        let _ = collector.poll_at(true, t0);
        write_fd(600_000_000);
        let gpus = collector.poll_at(true, t0 + Duration::from_secs(1));

        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].fdinfo_engines, Vec::new());
        assert!(gpus[0].gpu_busy_percent.is_none());
    }

    #[test]
    fn parsers_handle_units_bdf_normalization_and_bogus_hwmon_sentinels() {
        assert_eq!(normalize_pci_bdf("00000000:00:02.0"), "0000:00:02.0");
        assert_eq!(normalize_pci_bdf("0000:0A:00.0"), "0000:0a:00.0");
        assert_eq!(normalize_pci_bdf("00000001:02:00.0"), "0001:02:00.0");

        assert_eq!(
            parse_fdinfo_duration_ns(b"1107872069096 ns"),
            Some(1_107_872_069_096)
        );
        assert_eq!(parse_fdinfo_duration_ns(b"500 us"), Some(500_000));
        assert_eq!(parse_fdinfo_duration_ns(b"2 ms"), Some(2_000_000));
        assert_eq!(parse_fdinfo_duration_ns(b"1 s"), Some(1_000_000_000));
        assert_eq!(parse_fdinfo_duration_ns(b"10 bananas"), None);

        assert_eq!(parse_fdinfo_memory_bytes(b"0"), Some(0));
        assert_eq!(
            parse_fdinfo_memory_bytes(b"418364 KiB"),
            Some(418_364 * 1024)
        );
        assert_eq!(parse_fdinfo_memory_bytes(b"40 MiB"), Some(40 * 1024 * 1024));
        assert_eq!(
            parse_fdinfo_memory_bytes(b"2 GiB"),
            Some(2 * 1024 * 1024 * 1024)
        );
        assert_eq!(parse_fdinfo_memory_bytes(b"bad"), None);

        // Bogus hwmon sentinel temperature must be discarded while valid channel survives.
        let tmp = tempfile::tempdir().expect("tempdir");
        let hwmon_dir = tmp.path().join("hwmon0");
        write_file(&hwmon_dir.join("temp1_input"), "65261850\n");
        write_file(&hwmon_dir.join("temp2_input"), "-273150\n");
        write_file(&hwmon_dir.join("temp3_input"), "47500\n");
        assert_eq!(read_hwmon_temps(&hwmon_dir).0, Some(47.5));
    }

    #[test]
    fn uevent_fallback_resolves_card_without_symlinks() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let sys_root = tmp.path().join("sys");
        let device_dir = sys_root.join("class/drm/card0/device");

        write_file(
            &device_dir.join("uevent"),
            "DRIVER=amdgpu\nPCI_ID=1002:73DF\nPCI_SLOT_NAME=0000:04:00.0\n",
        );
        write_file(&device_dir.join("gpu_busy_percent"), "42\n");

        let mut collector = DrmGpuCollector::with_roots(tmp.path().join("proc"), &sys_root);
        let gpus = collector.poll(false);

        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].driver, "amdgpu");
        assert_eq!(gpus[0].vendor, GpuVendor::Amd);
        assert_eq!(gpus[0].vendor_id, 0x1002);
        assert_eq!(gpus[0].device_id, 0x73df);
        assert_eq!(gpus[0].pci_bus_id, "0000:04:00.0");
        assert_eq!(gpus[0].gpu_busy_percent, Some(42.0));
    }

    #[test]
    fn live_host_drm_discovery_smoke_test() {
        let mut collector = DrmGpuCollector::new();
        let gpus = collector.poll(false);

        for gpu in &gpus {
            assert_ne!(gpu.driver, "nvidia");
            assert_ne!(gpu.driver, "nvidia-drm");
            assert!(gpu.card_name.starts_with("card"));
        }

        // Also smoke-test Tier-2 fdinfo scan against live `/proc` without permission panics.
        let gpus_fdinfo_1 = collector.poll(true);
        let gpus_fdinfo_2 = collector.poll(true);
        assert_eq!(gpus_fdinfo_1.len(), gpus.len());
        assert_eq!(gpus_fdinfo_2.len(), gpus.len());
        for gpu in &gpus_fdinfo_2 {
            for engine in &gpu.fdinfo_engines {
                assert!((0.0..=100.0).contains(&engine.busy_percent));
                assert!(!engine.name.starts_with("capacity-"));
            }
        }
    }
}

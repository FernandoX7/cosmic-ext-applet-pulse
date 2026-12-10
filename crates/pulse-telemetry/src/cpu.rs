// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 1 collector: CPU utilization (aggregate & per-core), load average,
//! per-core `cpufreq`, `coretemp` / `k10temp` / `zenpower` temperatures, and
//! optional Tier-2 top-5 CPU processes.
//!
//! # Bus-Tier Design
//! - **Hot Tier**: `/proc/stat` (persistent FD + reusable buffer for multi-page
//!   files >4 KiB), `/proc/loadavg` (persistent FD + stack buffer), and CPU
//!   package temperature (`temp1_input` / `Package id 0` / `Tdie` / `Tctl`,
//!   persistent FD + stack buffer).
//! - **Warm / Detail Tier**: per-core `cpufreq` (gated by `include_freq`),
//!   sparse per-core `coretemp` channels (gated by [`CoretempMode::AllCores`],
//!   never opened in [`CoretempMode::PackageOnly`]), and Tier-2 `/proc/<pid>/stat`
//!   top-5 CPU consumer walk (strictly gated by `include_top_procs`).

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::bus_tier::CoretempMode;
use crate::fd_reader::{
    DEFAULT_STACK_BUF_SIZE, PersistentFile, parse_f32_ascii, parse_millidegrees_bytes,
    parse_u64_ascii, read_file_into, read_sysfs_trimmed, read_sysfs_u64, split_ascii_whitespace,
    split_lines,
};
use crate::snapshot::{
    CoreSnapshot, CoreTempReading, CoretempSnapshot, CpuBreakdown, CpuSnapshot, LoadAverage,
    ProcessCpuUsage,
};

/// Maximum number of top CPU-consuming processes returned in [`CpuSnapshot::top_processes`].
const TOP_PROCESS_LIMIT: usize = 5;

/// Upper bound (°C) for plausible silicon thermal thresholds (`*_max` / `*_crit`),
/// filtering out unconfigured kernel/driver sentinel values (e.g. `65261.85` °C).
const MAX_SANE_THRESHOLD_C: f32 = 250.0;

/// Reasonable safety bound on parsed CPU ID ranges from sysfs cpulists.
const MAX_CPU_ID: u32 = 8192;

/// Raw jiffy counters parsed from a `/proc/stat` `cpu` or `cpuN` line.
///
/// Linux accounts `guest` inside `user` and `guest_nice` inside `nice`, so only
/// the 8 primary fields (`user..=steal`) contribute to [`Self::total`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct CpuJiffies {
    user: u64,
    nice: u64,
    system: u64,
    idle: u64,
    iowait: u64,
    irq: u64,
    softirq: u64,
    steal: u64,
}

impl CpuJiffies {
    const fn total(self) -> u64 {
        self.user
            .saturating_add(self.nice)
            .saturating_add(self.system)
            .saturating_add(self.idle)
            .saturating_add(self.iowait)
            .saturating_add(self.irq)
            .saturating_add(self.softirq)
            .saturating_add(self.steal)
    }
}

/// Summary fields extracted from a single `/proc/stat` read.
#[derive(Debug, Clone, Copy, Default)]
struct ParsedProcStat {
    aggregate: Option<CpuJiffies>,
    ctxt: Option<u64>,
    intr: Option<u64>,
    procs_running: Option<u32>,
    procs_blocked: Option<u32>,
}

/// Previous sample baseline for a tracked Linux PID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PrevProcStat {
    total_jiffies: u64,
    starttime: u64,
}

/// Zero-allocation parsed view of a single `/proc/<pid>/stat` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParsedProcPidStat<'a> {
    pid: u32,
    comm: &'a [u8],
    state: char,
    total_jiffies: u64,
    threads: u32,
    starttime: u64,
}

/// Recognized CPU die/package thermal `hwmon` or `thermal_zone` drivers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CpuThermalDriver {
    Coretemp,
    Zenpower,
    K10temp,
    /// ARM64, older AMD (`k8temp`), or platform CPU thermal `hwmon` drivers.
    PlatformCpuHwmon,
    /// ACPI thermal zone bridged into `hwmon` (`acpitz`).
    AcpitzHwmon,
    /// Fallback `/sys/class/thermal/thermal_zone*` (e.g. `x86_pkg_temp` with `no_hwmon=true`,
    /// ARM64 `cpu-thermal` / `soc-thermal`).
    ThermalZone,
}

impl CpuThermalDriver {
    fn from_chip_name(name: &str) -> Option<Self> {
        match name {
            "coretemp" => Some(Self::Coretemp),
            "zenpower" | "zenpower3" | "zenpower5" => Some(Self::Zenpower),
            "k10temp" => Some(Self::K10temp),
            "k8temp" | "x86_pkg_temp" | "cpu_thermal" | "soc_thermal" | "ampere_smpro"
            | "smpro_hwmon" | "scmi_sensors" | "scpi_sensors" | "brcm_avs_thermal"
            | "raspberrypi_hwmon" | "macsmc_hwmon" => Some(Self::PlatformCpuHwmon),
            "acpitz" => Some(Self::AcpitzHwmon),
            _ => None,
        }
    }

    const fn priority(self) -> u8 {
        match self {
            Self::Coretemp => 0,
            Self::Zenpower => 1,
            Self::K10temp => 2,
            Self::PlatformCpuHwmon => 3,
            Self::AcpitzHwmon => 4,
            Self::ThermalZone => 5,
        }
    }

    const fn is_amd(self) -> bool {
        matches!(self, Self::Zenpower | Self::K10temp)
    }
}

/// Persistent handle and cached thresholds for the CPU package thermal channel.
#[derive(Debug)]
struct PackageTempChannel {
    index: u32,
    label: Option<String>,
    max_celsius: Option<f32>,
    crit_celsius: Option<f32>,
    input: PersistentFile,
}

/// Persistent handle and cached metadata for a single per-core/CCD thermal channel.
#[derive(Debug)]
struct CoreTempChannel {
    index: u32,
    label: String,
    max_celsius: Option<f32>,
    crit_celsius: Option<f32>,
    input: PersistentFile,
}

/// Dynamic discovery and persistent-FD state for `coretemp` / `k10temp` / `zenpower`.
#[derive(Debug, Default)]
struct CoretempState {
    discovered: bool,
    driver: Option<CpuThermalDriver>,
    hwmon_dir: Option<PathBuf>,
    package: Option<PackageTempChannel>,
    /// Populated lazily ONLY when [`CoretempMode::AllCores`] is requested.
    core_channels: Option<Vec<CoreTempChannel>>,
    core_fds_open: bool,
}

impl CoretempState {
    fn reset(&mut self) {
        if let Some(pkg) = self.package.as_mut() {
            pkg.input.close();
        }
        self.close_core_fds();
        self.discovered = false;
        self.driver = None;
        self.hwmon_dir = None;
        self.package = None;
        self.core_channels = None;
    }

    fn close_core_fds(&mut self) {
        if self.core_fds_open {
            if let Some(channels) = self.core_channels.as_mut() {
                for ch in channels {
                    ch.input.close();
                }
            }
            self.core_fds_open = false;
        }
    }
}

/// Stateful read-only CPU telemetry collector.
///
/// Uses persistent FDs (`pread64`) for `/proc/stat`, `/proc/loadavg`, and `coretemp`
/// package temperature (`temp1_input`), with gated Warm-Tier readers for per-core
/// `cpufreq`, sparse per-core `coretemp` channels, and top-5 CPU process scans.
#[derive(Debug)]
pub struct CpuCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    coretemp_mode: CoretempMode,
    topology_discovered: bool,
    known_core_ids: BTreeSet<u32>,
    /// Cached probe of whether `/sys/devices/system/cpu/cpu*/cpufreq` exists on this host,
    /// avoiding repeated per-core `openat` storms on VMs/containers without cpufreq.
    cpufreq_checked: bool,
    cpufreq_available: bool,
    stat_file: PersistentFile,
    stat_buf: Vec<u8>,
    parsed_cores_scratch: Vec<(u32, CpuJiffies)>,
    loadavg_file: PersistentFile,
    prev_poll_time: Option<Instant>,
    prev_aggregate: Option<CpuJiffies>,
    prev_cores: HashMap<u32, CpuJiffies>,
    prev_ctxt: Option<u64>,
    prev_intr: Option<u64>,
    coretemp: CoretempState,
    prev_proc_total_jiffies: Option<u64>,
    prev_procs: HashMap<u32, PrevProcStat>,
    next_procs: HashMap<u32, PrevProcStat>,
    proc_path_scratch: PathBuf,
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
        let proc_root = proc_root.into();
        let sys_root = sys_root.into();
        let stat_file = PersistentFile::new_lazy(proc_root.join("stat"));
        let loadavg_file = PersistentFile::new_lazy(proc_root.join("loadavg"));

        Self {
            proc_root,
            sys_root,
            coretemp_mode: CoretempMode::PackageOnly,
            topology_discovered: false,
            known_core_ids: BTreeSet::new(),
            cpufreq_checked: false,
            cpufreq_available: false,
            stat_file,
            stat_buf: Vec::with_capacity(DEFAULT_STACK_BUF_SIZE),
            parsed_cores_scratch: Vec::new(),
            loadavg_file,
            prev_poll_time: None,
            prev_aggregate: None,
            prev_cores: HashMap::new(),
            prev_ctxt: None,
            prev_intr: None,
            coretemp: CoretempState::default(),
            prev_proc_total_jiffies: None,
            prev_procs: HashMap::new(),
            next_procs: HashMap::new(),
            proc_path_scratch: PathBuf::new(),
        }
    }

    /// Sets the default [`CoretempMode`] for this collector.
    ///
    /// Transitioning to [`CoretempMode::PackageOnly`] immediately closes all open per-core
    /// thermal file descriptors without waiting for the next poll sweep, while preserving
    /// the Hot-Tier package temperature descriptor.
    pub fn set_coretemp_mode(&mut self, mode: CoretempMode) {
        self.coretemp_mode = mode;
        if mode == CoretempMode::PackageOnly {
            self.coretemp.close_core_fds();
        }
    }

    /// Returns the configured [`CoretempMode`].
    pub const fn coretemp_mode(&self) -> CoretempMode {
        self.coretemp_mode
    }

    /// Clears cached CPU topology and `hwmon` thermal discovery state so the next poll
    /// rediscovers CPU indices and thermal sensor nodes.
    pub fn rescan_topology(&mut self) {
        self.topology_discovered = false;
        self.known_core_ids.clear();
        self.cpufreq_checked = false;
        self.cpufreq_available = false;
        self.coretemp.reset();
    }

    /// Polls CPU metrics according to the requested Warm-Tier options.
    pub fn poll(
        &mut self,
        include_freq: bool,
        include_top_procs: bool,
        coretemp_mode: CoretempMode,
    ) -> CpuSnapshot {
        self.poll_at(
            Instant::now(),
            include_freq,
            include_top_procs,
            coretemp_mode,
        )
    }

    fn poll_at(
        &mut self,
        now: Instant,
        include_freq: bool,
        include_top_procs: bool,
        coretemp_mode: CoretempMode,
    ) -> CpuSnapshot {
        self.ensure_cpu_topology();

        let mut snapshot = CpuSnapshot::default();

        // 1. Hot Tier: `/proc/stat` via persistent FD + reused Vec<u8> buffer.
        self.parsed_cores_scratch.clear();
        let stat_read_ok = match self.stat_file.read_all_into(&mut self.stat_buf) {
            Ok(bytes) => {
                let parsed = parse_proc_stat(bytes, &mut self.parsed_cores_scratch);
                self.apply_proc_stat(now, parsed, &mut snapshot);
                true
            }
            Err(_) => false,
        };

        // 2. Build per-core snapshots (online + offline cores) & optional Warm-Tier cpufreq.
        self.populate_cores_and_cpufreq(stat_read_ok, include_freq, &mut snapshot);

        // 3. Hot Tier: `/proc/loadavg` via persistent FD + stack buffer (single pread64).
        let mut load_buf = [0_u8; 128];
        if let Ok(bytes) = self.loadavg_file.read_single_into(&mut load_buf) {
            snapshot.load_avg = parse_loadavg(bytes);
        }

        // 4. CPU thermal sensors (`coretemp` / `k10temp` / `zenpower`).
        snapshot.coretemp = self.poll_coretemp(coretemp_mode);

        // 5. Optional Tier-2 top-5 CPU processes (strictly skipped when false).
        if include_top_procs {
            let curr_agg_total = self.prev_aggregate.map(CpuJiffies::total);
            snapshot.top_processes = self.poll_top_processes(curr_agg_total);
        } else if !self.prev_procs.is_empty() || self.prev_proc_total_jiffies.is_some() {
            // Clear stale baselines when top-proc polling turns off so reopening the popup
            // minutes later does not emit a stale multi-minute average on the first tick.
            self.prev_procs.clear();
            self.prev_proc_total_jiffies = None;
        }

        snapshot
    }

    fn ensure_cpu_topology(&mut self) {
        if self.topology_discovered {
            return;
        }
        self.topology_discovered = true;

        let cpu_dir = self.sys_root.join("devices/system/cpu");
        let mut buf = [0_u8; 1024];

        if let Ok(bytes) = read_file_into(cpu_dir.join("present"), &mut buf) {
            parse_cpu_list(bytes, &mut self.known_core_ids);
        } else if let Ok(bytes) = read_file_into(cpu_dir.join("possible"), &mut buf) {
            parse_cpu_list(bytes, &mut self.known_core_ids);
        }

        if self.known_core_ids.is_empty()
            && let Ok(entries) = fs::read_dir(&cpu_dir)
        {
            for entry in entries.flatten() {
                let fname = entry.file_name();
                if let Some(s) = fname.to_str()
                    && let Some(rest) = s.strip_prefix("cpu")
                    && let Some(id) = parse_u64_ascii(rest.as_bytes())
                    && let Ok(id_u32) = u32::try_from(id)
                    && id_u32 <= MAX_CPU_ID
                {
                    self.known_core_ids.insert(id_u32);
                }
            }
        }
    }

    fn apply_proc_stat(
        &mut self,
        now: Instant,
        parsed: ParsedProcStat,
        snapshot: &mut CpuSnapshot,
    ) {
        snapshot.procs_running = parsed.procs_running;
        snapshot.procs_blocked = parsed.procs_blocked;

        if let Some(curr_agg) = parsed.aggregate {
            if let Some(prev_agg) = self.prev_aggregate
                && let Some((usage, breakdown)) = compute_usage_and_breakdown(prev_agg, curr_agg)
            {
                snapshot.usage_percent = Some(usage);
                snapshot.breakdown = Some(breakdown);
            }
            self.prev_aggregate = Some(curr_agg);
        }

        let elapsed_secs = self
            .prev_poll_time
            .map(|prev| now.saturating_duration_since(prev).as_secs_f64())
            .filter(|&secs| secs > 0.0);

        if let Some(curr_ctxt) = parsed.ctxt {
            if let (Some(prev_ctxt), Some(secs)) = (self.prev_ctxt, elapsed_secs)
                && let Some(delta) = curr_ctxt.checked_sub(prev_ctxt)
            {
                #[allow(clippy::cast_precision_loss)]
                let rate = delta as f64 / secs;
                if rate.is_finite() {
                    snapshot.context_switches_per_sec = Some(rate);
                }
            }
            self.prev_ctxt = Some(curr_ctxt);
        }

        if let Some(curr_intr) = parsed.intr {
            if let (Some(prev_intr), Some(secs)) = (self.prev_intr, elapsed_secs)
                && let Some(delta) = curr_intr.checked_sub(prev_intr)
            {
                #[allow(clippy::cast_precision_loss)]
                let rate = delta as f64 / secs;
                if rate.is_finite() {
                    snapshot.interrupts_per_sec = Some(rate);
                }
            }
            self.prev_intr = Some(curr_intr);
        }

        self.prev_poll_time = Some(now);
    }

    fn populate_cores_and_cpufreq(
        &mut self,
        stat_read_ok: bool,
        include_freq: bool,
        snapshot: &mut CpuSnapshot,
    ) {
        // Ensure parsed cores are sorted by core_id for binary lookup and register new hotplugged CPUs.
        self.parsed_cores_scratch
            .sort_unstable_by_key(|&(id, _)| id);
        for &(core_id, _) in &self.parsed_cores_scratch {
            self.known_core_ids.insert(core_id);
        }

        let mut cores = Vec::with_capacity(self.known_core_ids.len());
        let mut freq_sum_khz: u128 = 0;
        let mut freq_count: u32 = 0;
        let mut freq_max_khz: u64 = 0;

        let poll_freq = include_freq && self.has_cpufreq();

        for &core_id in &self.known_core_ids {
            let (online, usage_percent) = if stat_read_ok {
                if let Ok(idx) = self
                    .parsed_cores_scratch
                    .binary_search_by_key(&core_id, |&(id, _)| id)
                {
                    let curr = self.parsed_cores_scratch[idx].1;
                    let usage = self
                        .prev_cores
                        .get(&core_id)
                        .and_then(|&prev| compute_core_usage(prev, curr));
                    self.prev_cores.insert(core_id, curr);
                    (true, usage)
                } else {
                    // Core disappeared from `/proc/stat`: offline. Clear stale baseline so
                    // hotplugging it back online starts cleanly without a bogus delta.
                    self.prev_cores.remove(&core_id);
                    (false, None)
                }
            } else {
                // `/proc/stat` unavailable; check sysfs `online` flag if present (assume online if absent).
                let online_path = self
                    .sys_root
                    .join(format!("devices/system/cpu/cpu{core_id}/online"));
                let is_online = read_sysfs_u64(&online_path).is_none_or(|v| v != 0);
                (is_online, None)
            };

            let (freq_khz, min_freq_khz, max_freq_khz) = if poll_freq && online {
                let (cur, min, max) = self.read_cpufreq_for_core(core_id);
                (cur.filter(|&khz| khz > 0), min, max)
            } else {
                (None, None, None)
            };

            if let Some(khz) = freq_khz {
                freq_sum_khz = freq_sum_khz.saturating_add(u128::from(khz));
                freq_count = freq_count.saturating_add(1);
                if khz > freq_max_khz {
                    freq_max_khz = khz;
                }
            }

            cores.push(CoreSnapshot {
                core_id,
                usage_percent,
                freq_khz,
                min_freq_khz,
                max_freq_khz,
                online,
            });
        }

        if poll_freq {
            if freq_count > 0 {
                #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
                {
                    let avg_khz = freq_sum_khz as f64 / f64::from(freq_count);
                    snapshot.avg_freq_mhz = Some((avg_khz / 1_000.0) as f32);
                    snapshot.max_freq_mhz = Some((freq_max_khz as f64 / 1_000.0) as f32);
                }
            }
            let (governor, driver, epp) = self.read_cpufreq_metadata(&cores);
            snapshot.governor = governor;
            snapshot.scaling_driver = driver;
            snapshot.energy_performance_preference = epp;
        }

        snapshot.cores = cores;
    }

    fn has_cpufreq(&mut self) -> bool {
        if !self.cpufreq_checked {
            self.cpufreq_checked = true;
            let cpu_root = self.sys_root.join("devices/system/cpu");
            self.cpufreq_available = cpu_root.join("cpufreq").is_dir()
                || self
                    .known_core_ids
                    .iter()
                    .take(4)
                    .any(|&id| cpu_root.join(format!("cpu{id}/cpufreq")).is_dir());
        }
        self.cpufreq_available
    }

    fn read_cpufreq_for_core(&self, core_id: u32) -> (Option<u64>, Option<u64>, Option<u64>) {
        let base = self
            .sys_root
            .join(format!("devices/system/cpu/cpu{core_id}/cpufreq"));

        let cur = read_sysfs_u64(base.join("scaling_cur_freq"))
            .or_else(|| read_sysfs_u64(base.join("cpuinfo_cur_freq")));
        let min = read_sysfs_u64(base.join("scaling_min_freq"))
            .or_else(|| read_sysfs_u64(base.join("cpuinfo_min_freq")));
        let max = read_sysfs_u64(base.join("scaling_max_freq"))
            .or_else(|| read_sysfs_u64(base.join("cpuinfo_max_freq")));

        (cur, min, max)
    }

    fn read_cpufreq_metadata(
        &self,
        cores: &[CoreSnapshot],
    ) -> (Option<String>, Option<String>, Option<String>) {
        let mut buf = [0_u8; 128];

        for core in cores.iter().filter(|c| c.online) {
            let base = self
                .sys_root
                .join(format!("devices/system/cpu/cpu{}/cpufreq", core.core_id));

            let governor = read_sysfs_trimmed(base.join("scaling_governor"), &mut buf)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let driver = read_sysfs_trimmed(base.join("scaling_driver"), &mut buf)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let epp = read_sysfs_trimmed(base.join("energy_performance_preference"), &mut buf)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);

            if governor.is_some() || driver.is_some() || epp.is_some() {
                return (governor, driver, epp);
            }
        }

        (None, None, None)
    }

    fn poll_coretemp(&mut self, mode: CoretempMode) -> CoretempSnapshot {
        if !self.coretemp.discovered {
            self.discover_coretemp();
        }

        let mut temp_buf = [0_u8; 64];
        let mut snap = CoretempSnapshot::default();

        // Hot-Tier package read: single pread64 (~5 µs) when available.
        let mut package_read_failed = false;
        if let Some(pkg) = self.coretemp.package.as_mut() {
            snap.package_max_celsius = pkg.max_celsius;
            snap.package_crit_celsius = pkg.crit_celsius;
            match pkg.input.read_single_into(&mut temp_buf) {
                Ok(bytes) => {
                    snap.package_celsius = parse_millidegrees_bytes(bytes);
                }
                Err(_) => {
                    package_read_failed = true;
                }
            }
        }

        // Handle hwmon renumbering/hotplug transparently if the backing directory disappeared.
        if package_read_failed && !self.is_coretemp_dir_valid() {
            self.coretemp.reset();
            self.discover_coretemp();
            if let Some(pkg) = self.coretemp.package.as_mut() {
                snap.package_max_celsius = pkg.max_celsius;
                snap.package_crit_celsius = pkg.crit_celsius;
                if let Ok(bytes) = pkg.input.read_single_into(&mut temp_buf) {
                    snap.package_celsius = parse_millidegrees_bytes(bytes);
                }
            }
        }

        match mode {
            CoretempMode::PackageOnly => {
                // Fast path: never open or read per-core temp files in PackageOnly mode.
                // If we previously ran AllCores, release per-core FDs cleanly.
                self.coretemp.close_core_fds();
            }
            CoretempMode::AllCores => {
                if self.coretemp.core_channels.is_none() && self.coretemp.hwmon_dir.is_some() {
                    self.discover_coretemp_core_channels();
                }

                if let Some(channels) = self.coretemp.core_channels.as_mut() {
                    self.coretemp.core_fds_open = true;
                    snap.core_temps.reserve(channels.len());
                    for ch in channels {
                        if let Ok(bytes) = ch.input.read_single_into(&mut temp_buf)
                            && let Some(celsius) = parse_millidegrees_bytes(bytes)
                        {
                            snap.core_temps.push(CoreTempReading {
                                index: ch.index,
                                label: ch.label.clone(),
                                celsius,
                                max_celsius: ch.max_celsius,
                                crit_celsius: ch.crit_celsius,
                            });
                        }
                    }
                }
            }
        }

        snap
    }

    fn is_coretemp_dir_valid(&self) -> bool {
        let (Some(dir), Some(expected_driver)) = (&self.coretemp.hwmon_dir, self.coretemp.driver)
        else {
            return false;
        };
        if expected_driver == CpuThermalDriver::ThermalZone {
            return dir.join("temp").is_file();
        }
        let mut name_buf = [0_u8; 64];
        read_sysfs_trimmed(dir.join("name"), &mut name_buf)
            .and_then(CpuThermalDriver::from_chip_name)
            == Some(expected_driver)
    }

    fn discover_coretemp(&mut self) {
        self.coretemp.discovered = true;

        let hwmon_root = self.sys_root.join("class/hwmon");
        if let Ok(entries) = fs::read_dir(&hwmon_root) {
            let mut dirs: Vec<(Option<u32>, PathBuf)> = entries
                .flatten()
                .map(|e| {
                    let idx = e
                        .file_name()
                        .to_str()
                        .and_then(|s| s.strip_prefix("hwmon"))
                        .and_then(|n| n.parse::<u32>().ok());
                    (idx, e.path())
                })
                .collect();
            dirs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

            let mut name_buf = [0_u8; 64];
            let mut best: Option<(CpuThermalDriver, PathBuf)> = None;

            for (_, dir) in dirs {
                let Some(name) = read_sysfs_trimmed(dir.join("name"), &mut name_buf) else {
                    continue;
                };
                let Some(driver) = CpuThermalDriver::from_chip_name(name) else {
                    continue;
                };
                let replace = best
                    .as_ref()
                    .is_none_or(|(cur, _)| driver.priority() < cur.priority());
                if replace {
                    best = Some((driver, dir));
                    if driver.priority() == 0 {
                        break;
                    }
                }
            }

            if let Some((driver, hwmon_dir)) = best
                && let Some(package) = discover_package_channel(driver, &hwmon_dir)
            {
                self.coretemp.driver = Some(driver);
                self.coretemp.hwmon_dir = Some(hwmon_dir);
                self.coretemp.package = Some(package);
                return;
            }
        }

        // Fallback for kernels/platforms where CPU thermal zones set `no_hwmon = true`
        // (notably Intel `x86_pkg_temp`, ARM64 `cpu-thermal`/`soc-thermal`, and ACPI-only hosts).
        if let Some((zone_dir, package)) = discover_thermal_zone_cpu(&self.sys_root) {
            self.coretemp.driver = Some(CpuThermalDriver::ThermalZone);
            self.coretemp.hwmon_dir = Some(zone_dir);
            self.coretemp.package = Some(package);
        }
    }

    fn discover_coretemp_core_channels(&mut self) {
        let (Some(driver), Some(hwmon_dir)) =
            (self.coretemp.driver, self.coretemp.hwmon_dir.as_ref())
        else {
            return;
        };
        if matches!(
            driver,
            CpuThermalDriver::ThermalZone | CpuThermalDriver::AcpitzHwmon
        ) {
            self.coretemp.core_channels = Some(Vec::new());
            return;
        }

        // On older Intel CPUs lacking a `Package id` sensor, `package` falls back to `Core 0`;
        // keep that channel visible in `AllCores` so Core 0 is not hidden.
        let pkg_index = self.coretemp.package.as_ref().and_then(|p| {
            let is_fallback_core = driver == CpuThermalDriver::Coretemp
                && p.label.as_deref().is_some_and(|l| !is_package_label(l));
            (!is_fallback_core).then_some(p.index)
        });
        let skip_tctl = driver.is_amd()
            && self
                .coretemp
                .package
                .as_ref()
                .and_then(|p| p.label.as_deref())
                .is_some_and(|l| l.eq_ignore_ascii_case("tdie"));

        let mut indices = list_temp_input_indices(hwmon_dir);
        indices.sort_unstable();

        let mut label_buf = [0_u8; 64];
        let mut channels = Vec::new();

        for index in indices {
            if Some(index) == pkg_index {
                continue;
            }

            let label =
                read_sysfs_trimmed(hwmon_dir.join(format!("temp{index}_label")), &mut label_buf)
                    .filter(|s| !s.is_empty())
                    .map_or_else(|| format!("temp{index}"), str::to_owned);

            if skip_tctl && label.eq_ignore_ascii_case("tctl") {
                continue;
            }

            let max_celsius = read_valid_threshold_c(&hwmon_dir.join(format!("temp{index}_max")));
            let crit_celsius = read_valid_threshold_c(&hwmon_dir.join(format!("temp{index}_crit")));
            let input = PersistentFile::new_lazy(hwmon_dir.join(format!("temp{index}_input")));

            channels.push(CoreTempChannel {
                index,
                label,
                max_celsius,
                crit_celsius,
                input,
            });
        }

        self.coretemp.core_channels = Some(channels);
    }

    fn poll_top_processes(&mut self, curr_agg_total: Option<u64>) -> Vec<ProcessCpuUsage> {
        let Ok(entries) = fs::read_dir(&self.proc_root) else {
            return Vec::new();
        };

        let agg_delta = match (self.prev_proc_total_jiffies, curr_agg_total) {
            (Some(prev), Some(curr)) => curr.checked_sub(prev).filter(|&d| d > 0),
            _ => None,
        };

        self.next_procs.clear();
        let mut top: Vec<ProcessCpuUsage> = Vec::with_capacity(TOP_PROCESS_LIMIT + 1);
        let mut stat_buf = [0_u8; 1024];

        self.proc_path_scratch.clear();
        self.proc_path_scratch.push(&self.proc_root);

        for entry in entries.flatten() {
            let fname = entry.file_name();
            let Some(pid_u64) = parse_u64_ascii(fname.as_encoded_bytes()) else {
                continue;
            };
            let Ok(pid_dir) = u32::try_from(pid_u64) else {
                continue;
            };

            self.proc_path_scratch.push(&fname);
            self.proc_path_scratch.push("stat");
            let read_res = read_file_into(&self.proc_path_scratch, &mut stat_buf);
            self.proc_path_scratch.pop();
            self.proc_path_scratch.pop();

            let Ok(bytes) = read_res else {
                continue;
            };
            let Some(parsed) = parse_proc_pid_stat(bytes) else {
                continue;
            };

            let pid = if parsed.pid == pid_dir {
                parsed.pid
            } else {
                pid_dir
            };

            self.next_procs.insert(
                pid,
                PrevProcStat {
                    total_jiffies: parsed.total_jiffies,
                    starttime: parsed.starttime,
                },
            );

            if let Some(total_delta) = agg_delta
                && let Some(&prev) = self.prev_procs.get(&pid)
                && prev.starttime == parsed.starttime
            {
                let proc_delta = parsed.total_jiffies.saturating_sub(prev.total_jiffies);
                let cpu_percent = ratio_pct(proc_delta, total_delta);

                insert_top_process(
                    &mut top,
                    pid,
                    parsed.comm,
                    cpu_percent,
                    parsed.total_jiffies,
                    parsed.threads,
                    parsed.state,
                );
            }
        }

        std::mem::swap(&mut self.prev_procs, &mut self.next_procs);
        self.next_procs.clear();
        if let Some(total) = curr_agg_total {
            self.prev_proc_total_jiffies = Some(total);
        }

        top
    }
}

/// Inserts a candidate into a descending-sorted top-N buffer, allocating the `comm`
/// `String` only when the process qualifies for the top [`TOP_PROCESS_LIMIT`].
fn insert_top_process(
    top: &mut Vec<ProcessCpuUsage>,
    pid: u32,
    comm: &[u8],
    cpu_percent: f32,
    total_jiffies: u64,
    threads: u32,
    state: char,
) {
    if top.len() == TOP_PROCESS_LIMIT
        && let Some(last) = top.last()
        && compare_proc_rank(cpu_percent, total_jiffies, pid, last) != Ordering::Less
    {
        return;
    }

    let entry = ProcessCpuUsage {
        pid,
        name: String::from_utf8_lossy(comm).into_owned(),
        cpu_percent,
        total_jiffies,
        threads,
        state,
    };

    let pos = top
        .binary_search_by(|existing| compare_proc_entries(existing, &entry))
        .unwrap_or_else(|idx| idx);
    top.insert(pos, entry);
    if top.len() > TOP_PROCESS_LIMIT {
        top.pop();
    }
}

fn compare_proc_rank(
    cpu_percent: f32,
    total_jiffies: u64,
    pid: u32,
    other: &ProcessCpuUsage,
) -> Ordering {
    other
        .cpu_percent
        .total_cmp(&cpu_percent)
        .then_with(|| other.total_jiffies.cmp(&total_jiffies))
        .then_with(|| pid.cmp(&other.pid))
}

fn compare_proc_entries(a: &ProcessCpuUsage, b: &ProcessCpuUsage) -> Ordering {
    b.cpu_percent
        .total_cmp(&a.cpu_percent)
        .then_with(|| b.total_jiffies.cmp(&a.total_jiffies))
        .then_with(|| a.pid.cmp(&b.pid))
}

/// Discovers ONLY the package thermal channel (`Package id 0` / `Tdie` / `Tctl`)
/// without ever opening any per-core `temp*_input` files.
#[allow(clippy::too_many_lines)]
fn discover_package_channel(
    driver: CpuThermalDriver,
    hwmon_dir: &Path,
) -> Option<PackageTempChannel> {
    let mut label_buf = [0_u8; 64];

    // Fast path for Intel `coretemp`: `temp1` is almost universally `Package id 0`,
    // so check it directly without enumerating the rest of the directory.
    if driver == CpuThermalDriver::Coretemp {
        let t1_input = hwmon_dir.join("temp1_input");
        if t1_input.is_file() {
            let t1_label = read_sysfs_trimmed(hwmon_dir.join("temp1_label"), &mut label_buf)
                .filter(|s| !s.is_empty());
            if t1_label.is_none_or(is_package_label) {
                return Some(PackageTempChannel {
                    index: 1,
                    label: t1_label.map(str::to_owned),
                    max_celsius: read_valid_threshold_c(&hwmon_dir.join("temp1_max")),
                    crit_celsius: read_valid_threshold_c(&hwmon_dir.join("temp1_crit")),
                    input: PersistentFile::new_lazy(t1_input),
                });
            }
        }
    }

    // General path (AMD `k10temp`/`zenpower`, or non-standard `coretemp` layouts):
    // discover indices purely from directory filenames and check ONLY `temp*_label`.
    let mut indices = list_temp_input_indices(hwmon_dir);
    if indices.is_empty() {
        return None;
    }
    indices.sort_unstable();

    let mut chosen: Option<(u32, Option<String>)> = None;

    match driver {
        CpuThermalDriver::Coretemp => {
            for &idx in &indices {
                if let Some(lbl) =
                    read_sysfs_trimmed(hwmon_dir.join(format!("temp{idx}_label")), &mut label_buf)
                    && is_package_label(lbl)
                {
                    chosen = Some((idx, Some(lbl.to_owned())));
                    break;
                }
            }
            if chosen.is_none()
                && indices.contains(&1)
                && read_sysfs_trimmed(hwmon_dir.join("temp1_label"), &mut label_buf)
                    .is_none_or(str::is_empty)
            {
                chosen = Some((1, None));
            }
            // Older Intel Core 2 / Nehalem / Atom expose only `Core 0`..`Core N` with no package channel.
            if chosen.is_none() {
                let first_idx = indices[0];
                let lbl = read_sysfs_trimmed(
                    hwmon_dir.join(format!("temp{first_idx}_label")),
                    &mut label_buf,
                )
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
                chosen = Some((first_idx, lbl));
            }
        }
        CpuThermalDriver::Zenpower | CpuThermalDriver::K10temp => {
            let mut tctl_fallback: Option<(u32, String)> = None;
            for &idx in &indices {
                let Some(lbl) =
                    read_sysfs_trimmed(hwmon_dir.join(format!("temp{idx}_label")), &mut label_buf)
                else {
                    continue;
                };
                if lbl.eq_ignore_ascii_case("tdie") {
                    chosen = Some((idx, Some(lbl.to_owned())));
                    break;
                }
                if lbl.eq_ignore_ascii_case("tctl") && tctl_fallback.is_none() {
                    tctl_fallback = Some((idx, lbl.to_owned()));
                }
            }
            if chosen.is_none() {
                if let Some((idx, lbl)) = tctl_fallback {
                    chosen = Some((idx, Some(lbl)));
                } else {
                    chosen = Some((indices[0], None));
                }
            }
        }
        CpuThermalDriver::PlatformCpuHwmon | CpuThermalDriver::AcpitzHwmon => {
            // Prefer labels mentioning CPU / package / SoC / die; else take lowest channel index.
            for &idx in &indices {
                if let Some(lbl) =
                    read_sysfs_trimmed(hwmon_dir.join(format!("temp{idx}_label")), &mut label_buf)
                {
                    let lower = lbl.to_ascii_lowercase();
                    if lower.contains("cpu")
                        || lower.contains("package")
                        || lower.contains("soc")
                        || lower.contains("die")
                    {
                        chosen = Some((idx, Some(lbl.to_owned())));
                        break;
                    }
                }
            }
            if chosen.is_none() {
                let first_idx = indices[0];
                let lbl = read_sysfs_trimmed(
                    hwmon_dir.join(format!("temp{first_idx}_label")),
                    &mut label_buf,
                )
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
                chosen = Some((first_idx, lbl));
            }
        }
        CpuThermalDriver::ThermalZone => return None,
    }

    let (index, label) = chosen?;
    Some(PackageTempChannel {
        index,
        label,
        max_celsius: read_valid_threshold_c(&hwmon_dir.join(format!("temp{index}_max"))),
        crit_celsius: read_valid_threshold_c(&hwmon_dir.join(format!("temp{index}_crit"))),
        input: PersistentFile::new_lazy(hwmon_dir.join(format!("temp{index}_input"))),
    })
}

/// Fallback CPU package temperature discovery via `/sys/class/thermal/thermal_zone*` for
/// kernels/platforms where CPU zones set `no_hwmon = true` (`x86_pkg_temp`, ARM64 `cpu-thermal`).
fn discover_thermal_zone_cpu(sys_root: &Path) -> Option<(PathBuf, PackageTempChannel)> {
    let thermal_root = sys_root.join("class/thermal");
    let entries = fs::read_dir(&thermal_root).ok()?;

    let mut zones: Vec<(u32, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name();
            let idx = name
                .to_str()?
                .strip_prefix("thermal_zone")?
                .parse::<u32>()
                .ok()?;
            Some((idx, e.path()))
        })
        .collect();
    zones.sort_by_key(|(idx, _)| *idx);

    let mut type_buf = [0_u8; 64];
    let mut temp_buf = [0_u8; 64];
    let mut best: Option<(u8, u32, PathBuf, String)> = None;

    for (idx, zone_dir) in zones {
        let Some(zone_type) = read_sysfs_trimmed(zone_dir.join("type"), &mut type_buf) else {
            continue;
        };
        let lower = zone_type.to_ascii_lowercase();
        let rank = if lower == "x86_pkg_temp" {
            0_u8
        } else if matches!(
            lower.as_str(),
            "cpu-thermal" | "cpu_thermal" | "tcpu" | "soc-thermal" | "soc_thermal"
        ) {
            1_u8
        } else if lower.starts_with("cpu") || lower.starts_with("soc") {
            2_u8
        } else if lower == "acpitz" {
            3_u8
        } else {
            continue;
        };

        let temp_path = zone_dir.join("temp");
        let Ok(bytes) = read_file_into(&temp_path, &mut temp_buf) else {
            continue;
        };
        let Some(c) = parse_millidegrees_bytes(bytes) else {
            continue;
        };
        if !(-40.0..=150.0).contains(&c) {
            continue;
        }

        if best
            .as_ref()
            .is_none_or(|(best_rank, ..)| rank < *best_rank)
        {
            best = Some((rank, idx, zone_dir, zone_type.to_owned()));
            if rank == 0 {
                break;
            }
        }
    }

    let (_, idx, zone_dir, zone_type) = best?;
    let crit_celsius = read_thermal_zone_crit_c(&zone_dir);
    Some((
        zone_dir.clone(),
        PackageTempChannel {
            index: idx,
            label: Some(zone_type),
            max_celsius: None,
            crit_celsius,
            input: PersistentFile::new_lazy(zone_dir.join("temp")),
        },
    ))
}

fn read_thermal_zone_crit_c(zone_dir: &Path) -> Option<f32> {
    let mut buf = [0_u8; 64];
    for i in 0..8_u32 {
        let Some(trip_type) =
            read_sysfs_trimmed(zone_dir.join(format!("trip_point_{i}_type")), &mut buf)
        else {
            break;
        };
        if trip_type.eq_ignore_ascii_case("critical") {
            return read_valid_threshold_c(&zone_dir.join(format!("trip_point_{i}_temp")));
        }
    }
    None
}

fn is_package_label(label: &str) -> bool {
    let trimmed = label.trim();
    trimmed.len() >= 10 && trimmed[..10].eq_ignore_ascii_case("package id")
}

/// Lists all numeric `<N>` indices for `temp<N>_input` entries inside `hwmon_dir`
/// without opening any `temp*_input` files.
fn list_temp_input_indices(hwmon_dir: &Path) -> Vec<u32> {
    let Ok(entries) = fs::read_dir(hwmon_dir) else {
        return Vec::new();
    };
    let mut indices = Vec::new();
    for entry in entries.flatten() {
        let fname = entry.file_name();
        if let Some(s) = fname.to_str()
            && let Some(idx) = parse_temp_input_index(s)
        {
            indices.push(idx);
        }
    }
    indices
}

/// Extracts `<N>` from a `temp<N>_input` sysfs filename (handles sparse multi-digit indices).
fn parse_temp_input_index(filename: &str) -> Option<u32> {
    let middle = filename.strip_prefix("temp")?.strip_suffix("_input")?;
    let val = parse_u64_ascii(middle.as_bytes())?;
    u32::try_from(val).ok()
}

/// Reads a `temp*_max` or `temp*_crit` threshold file and filters out bogus/unconfigured sentinels.
fn read_valid_threshold_c(path: &Path) -> Option<f32> {
    let mut buf = [0_u8; 64];
    let bytes = read_file_into(path, &mut buf).ok()?;
    let celsius = parse_millidegrees_bytes(bytes)?;
    if celsius.is_finite() && celsius > 0.0 && celsius <= MAX_SANE_THRESHOLD_C {
        Some(celsius)
    } else {
        None
    }
}

/// Parses `/proc/stat` bytes into aggregate/per-core jiffies, `ctxt`, `intr`, and task counts
/// with zero heap allocations (populating caller-reused `out_cores`).
fn parse_proc_stat(bytes: &[u8], out_cores: &mut Vec<(u32, CpuJiffies)>) -> ParsedProcStat {
    let mut parsed = ParsedProcStat::default();

    for line in split_lines(bytes) {
        if let Some(rest) = line.strip_prefix(b"cpu ") {
            parsed.aggregate = parse_cpu_jiffies(rest);
        } else if let Some(rest) = line.strip_prefix(b"cpu") {
            let mut toks = split_ascii_whitespace(rest);
            if let Some(id_tok) = toks.next()
                && let Some(id_u64) = parse_u64_ascii(id_tok)
                && let Ok(core_id) = u32::try_from(id_u64)
                && let Some(jiffies) = parse_cpu_jiffies_iter(toks)
            {
                out_cores.push((core_id, jiffies));
            }
        } else if let Some(rest) = line.strip_prefix(b"intr ") {
            // Only parse the first total field — avoids scanning thousands of per-IRQ zeros.
            if let Some(first) = split_ascii_whitespace(rest).next() {
                parsed.intr = parse_u64_ascii(first);
            }
        } else if let Some(rest) = line.strip_prefix(b"ctxt ") {
            parsed.ctxt = parse_u64_ascii(rest);
        } else if let Some(rest) = line.strip_prefix(b"procs_running ") {
            parsed.procs_running = parse_u64_ascii(rest).and_then(|v| u32::try_from(v).ok());
        } else if let Some(rest) = line.strip_prefix(b"procs_blocked ") {
            parsed.procs_blocked = parse_u64_ascii(rest).and_then(|v| u32::try_from(v).ok());
        }
    }

    parsed
}

fn parse_cpu_jiffies(rest: &[u8]) -> Option<CpuJiffies> {
    parse_cpu_jiffies_iter(split_ascii_whitespace(rest))
}

fn parse_cpu_jiffies_iter<'a>(mut toks: impl Iterator<Item = &'a [u8]>) -> Option<CpuJiffies> {
    let user = parse_u64_ascii(toks.next()?)?;
    let nice = parse_u64_ascii(toks.next()?)?;
    let system = parse_u64_ascii(toks.next()?)?;
    let idle = parse_u64_ascii(toks.next()?)?;
    let iowait = toks.next().and_then(parse_u64_ascii).unwrap_or(0);
    let irq = toks.next().and_then(parse_u64_ascii).unwrap_or(0);
    let softirq = toks.next().and_then(parse_u64_ascii).unwrap_or(0);
    let steal = toks.next().and_then(parse_u64_ascii).unwrap_or(0);

    Some(CpuJiffies {
        user,
        nice,
        system,
        idle,
        iowait,
        irq,
        softirq,
        steal,
    })
}

fn compute_usage_and_breakdown(prev: CpuJiffies, curr: CpuJiffies) -> Option<(f32, CpuBreakdown)> {
    let d_user = curr.user.saturating_sub(prev.user);
    let d_nice = curr.nice.saturating_sub(prev.nice);
    let d_system = curr.system.saturating_sub(prev.system);
    let d_idle = curr.idle.saturating_sub(prev.idle);
    let d_iowait = curr.iowait.saturating_sub(prev.iowait);
    let d_irq = curr.irq.saturating_sub(prev.irq);
    let d_softirq = curr.softirq.saturating_sub(prev.softirq);
    let d_steal = curr.steal.saturating_sub(prev.steal);

    let total_delta = d_user
        .saturating_add(d_nice)
        .saturating_add(d_system)
        .saturating_add(d_idle)
        .saturating_add(d_iowait)
        .saturating_add(d_irq)
        .saturating_add(d_softirq)
        .saturating_add(d_steal);

    if total_delta == 0 {
        return None;
    }

    let user_nice = d_user.saturating_add(d_nice);
    let irq_all = d_irq.saturating_add(d_softirq);
    let active_delta = user_nice
        .saturating_add(d_system)
        .saturating_add(irq_all)
        .saturating_add(d_steal);

    let usage = ratio_pct(active_delta, total_delta);
    let breakdown = CpuBreakdown {
        user_percent: ratio_pct(user_nice, total_delta),
        system_percent: ratio_pct(d_system, total_delta),
        iowait_percent: ratio_pct(d_iowait, total_delta),
        irq_percent: ratio_pct(irq_all, total_delta),
        steal_percent: ratio_pct(d_steal, total_delta),
    };

    Some((usage, breakdown))
}

fn compute_core_usage(prev: CpuJiffies, curr: CpuJiffies) -> Option<f32> {
    compute_usage_and_breakdown(prev, curr).map(|(usage, _)| usage)
}

fn ratio_pct(part: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss)]
    let pct = (part as f64 / total as f64) * 100.0;
    #[allow(clippy::cast_possible_truncation)]
    (pct as f32).clamp(0.0, 100.0)
}

/// Parses `/proc/loadavg` bytes directly with zero heap allocations.
fn parse_loadavg(bytes: &[u8]) -> Option<LoadAverage> {
    let mut toks = split_ascii_whitespace(bytes);
    let one = parse_f32_ascii(toks.next()?)?;
    let five = parse_f32_ascii(toks.next()?)?;
    let fifteen = parse_f32_ascii(toks.next()?)?;

    let entities = toks.next()?;
    let slash = entities.iter().position(|&b| b == b'/')?;
    let runnable_entities = u32::try_from(parse_u64_ascii(&entities[..slash])?).ok()?;
    let total_entities = u32::try_from(parse_u64_ascii(&entities[slash + 1..])?).ok()?;

    Some(LoadAverage {
        one,
        five,
        fifteen,
        runnable_entities,
        total_entities,
    })
}

/// Parses a Linux sysfs CPU list (e.g. `b"0-23\n"` or `b"0-3,6,8-11\n"`) into `out`.
fn parse_cpu_list(bytes: &[u8], out: &mut BTreeSet<u32>) {
    for part in bytes.split(|&b| b == b',') {
        if let Some(dash) = part.iter().position(|&b| b == b'-') {
            let Some(start) = parse_u64_ascii(&part[..dash]).and_then(|v| u32::try_from(v).ok())
            else {
                continue;
            };
            let Some(end) = parse_u64_ascii(&part[dash + 1..]).and_then(|v| u32::try_from(v).ok())
            else {
                continue;
            };
            if start <= end && end <= MAX_CPU_ID {
                for id in start..=end {
                    out.insert(id);
                }
            }
        } else if let Some(id) = parse_u64_ascii(part).and_then(|v| u32::try_from(v).ok())
            && id <= MAX_CPU_ID
        {
            out.insert(id);
        }
    }
}

/// Parses `/proc/<pid>/stat` safely even when `comm` contains spaces or parentheses,
/// by locating the FIRST `(` and the LAST `)`.
fn parse_proc_pid_stat(bytes: &[u8]) -> Option<ParsedProcPidStat<'_>> {
    let open = bytes.iter().position(|&b| b == b'(')?;
    let close = bytes.iter().rposition(|&b| b == b')')?;
    if open >= close {
        return None;
    }

    let pid = u32::try_from(parse_u64_ascii(&bytes[..open])?).ok()?;
    let comm = &bytes[open + 1..close];
    let after = &bytes[close + 1..];

    let mut toks = split_ascii_whitespace(after);
    // Token 0 (field 3): state
    let state_tok = toks.next()?;
    let state = char::from(*state_tok.first()?);

    // Skip tokens 1..=10 (fields 4..=13); token 11 is field 14 (utime), token 12 is field 15 (stime).
    let utime = parse_u64_ascii(toks.nth(10)?)?;
    let stime = parse_u64_ascii(toks.next()?)?;

    // Skip tokens 13..=16 (fields 16..=19); token 17 is field 20 (num_threads).
    let threads = u32::try_from(parse_u64_ascii(toks.nth(4)?)?).ok()?;

    // Skip token 18 (field 21, itrealvalue); token 19 is field 22 (starttime).
    let starttime = parse_u64_ascii(toks.nth(1)?)?;

    Some(ParsedProcPidStat {
        pid,
        comm,
        state,
        total_jiffies: utime.saturating_add(stime),
        threads,
        starttime,
    })
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;
    use std::fs;
    use std::time::Duration;

    use super::*;

    fn write_file(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(path, content).expect("write fixture");
    }

    fn build_multipage_proc_stat(
        num_cores: u32,
        agg: (u64, u64, u64, u64, u64, u64, u64, u64),
        per_core_fn: impl Fn(u32) -> Option<(u64, u64, u64, u64, u64)>,
        intr_total: u64,
        ctxt: u64,
        procs_running: u32,
        procs_blocked: u32,
    ) -> String {
        let mut s = String::with_capacity(8192);
        let _ = writeln!(
            s,
            "cpu  {} {} {} {} {} {} {} {} 0 0",
            agg.0, agg.1, agg.2, agg.3, agg.4, agg.5, agg.6, agg.7
        );
        for id in 0..num_cores {
            if let Some((u, n, sys, idle, iow)) = per_core_fn(id) {
                let _ = writeln!(s, "cpu{id} {u} {n} {sys} {idle} {iow} 0 0 0 0 0");
            }
        }
        // Pad intr line with ~2400 zero columns so total file exceeds 4096 B (like 24-core Bonobo WS).
        let _ = write!(s, "intr {intr_total}");
        for _ in 0..2400 {
            s.push_str(" 0");
        }
        s.push('\n');
        let _ = writeln!(s, "ctxt {ctxt}");
        let _ = writeln!(s, "btime 1796832756");
        let _ = writeln!(s, "processes 49478");
        let _ = writeln!(s, "procs_running {procs_running}");
        let _ = writeln!(s, "procs_blocked {procs_blocked}");
        s.push_str("softirq 1000 10 20 30 40 50 0 60 70 80 90\n");
        s
    }

    fn create_bonobo_coretemp_fixture(sys_root: &Path) -> PathBuf {
        let hwmon = sys_root.join("class/hwmon/hwmon13");
        write_file(&hwmon.join("name"), "coretemp\n");
        write_file(&hwmon.join("temp1_label"), "Package id 0\n");
        write_file(&hwmon.join("temp1_input"), "45000\n");
        write_file(&hwmon.join("temp1_max"), "105000\n");
        write_file(&hwmon.join("temp1_crit"), "105000\n");

        // Real Bonobo WS Core Ultra 9 275HX sparse non-contiguous coretemp indices.
        let sparse_cores: &[(u32, &str, u32)] = &[
            (2, "Core 0", 44_000),
            (6, "Core 4", 42_000),
            (10, "Core 8", 41_000),
            (11, "Core 9", 41_500),
            (18, "Core 16", 43_000),
            (22, "Core 20", 44_000),
            (26, "Core 24", 42_000),
            (30, "Core 28", 43_500),
            (34, "Core 32", 44_000),
            (42, "Core 40", 44_500),
            (46, "Core 44", 46_000),
        ];

        for &(idx, label, millideg) in sparse_cores {
            write_file(
                &hwmon.join(format!("temp{idx}_label")),
                &format!("{label}\n"),
            );
            write_file(
                &hwmon.join(format!("temp{idx}_input")),
                &format!("{millideg}\n"),
            );
            write_file(&hwmon.join(format!("temp{idx}_max")), "105000\n");
            write_file(&hwmon.join(format!("temp{idx}_crit")), "105000\n");
        }

        hwmon
    }

    #[test]
    fn parses_multipage_proc_stat_aggregate_and_per_core_deltas() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        let stat1 = build_multipage_proc_stat(
            24,
            (1000, 100, 500, 8000, 200, 50, 50, 100),
            |id| Some((100 + u64::from(id), 0, 50, 850, 0)),
            50_000,
            100_000,
            2,
            1,
        );
        assert!(
            stat1.len() > 4096,
            "fixture must exceed 4096 B to exercise multi-page pread (was {})",
            stat1.len()
        );
        write_file(&proc_root.join("stat"), &stat1);

        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);
        let t0 = Instant::now();
        let snap1 = collector.poll_at(t0, false, false, CoretempMode::PackageOnly);

        // First sample establishes baseline: no deltas yet, but task counts & core list populated.
        assert!(snap1.usage_percent.is_none());
        assert!(snap1.breakdown.is_none());
        assert!(snap1.context_switches_per_sec.is_none());
        assert!(snap1.interrupts_per_sec.is_none());
        assert_eq!(snap1.procs_running, Some(2));
        assert_eq!(snap1.procs_blocked, Some(1));
        assert_eq!(snap1.cores.len(), 24);
        assert!(
            snap1
                .cores
                .iter()
                .all(|c| c.online && c.usage_percent.is_none())
        );

        let cap_after_warmup = collector.stat_buf.capacity();
        let ptr_after_warmup = collector.stat_buf.as_ptr();

        // Advance aggregate by +1000 jiffies total:
        // d_user=300, d_nice=100 (user+nice=400 -> 40%), d_sys=200 (20%),
        // d_idle=200 (20%), d_iowait=100 (10%), d_irq=25, d_softirq=25 (irq=50 -> 5%), d_steal=50 (5%).
        // Active = 400 + 200 + 50 + 50 = 700 -> 70.0%.
        let stat2 = build_multipage_proc_stat(
            24,
            (1300, 200, 700, 8200, 300, 75, 75, 150),
            |id| {
                // Core 0: +50 active / +100 total = 50%, others: +25 active / +100 total = 25%.
                let active_add = if id == 0 { 50 } else { 25 };
                let idle_add = 100 - active_add;
                Some((100 + u64::from(id) + active_add, 0, 50, 850 + idle_add, 0))
            },
            52_500,  // +2500 over 2.0s => 1250 intr/s
            110_000, // +10000 over 2.0s => 5000 ctxt/s
            4,
            0,
        );
        write_file(&proc_root.join("stat"), &stat2);

        let snap2 = collector.poll_at(
            t0 + Duration::from_secs(2),
            false,
            false,
            CoretempMode::PackageOnly,
        );

        // Zero heap reallocation of stat_buf after warm-up.
        assert_eq!(collector.stat_buf.capacity(), cap_after_warmup);
        assert_eq!(collector.stat_buf.as_ptr(), ptr_after_warmup);

        let usage = snap2.usage_percent.expect("aggregate usage on tick 2");
        assert!((usage - 70.0).abs() < 0.01, "expected 70%, got {usage}");

        let bd = snap2.breakdown.expect("breakdown on tick 2");
        assert!((bd.user_percent - 40.0).abs() < 0.01);
        assert!((bd.system_percent - 20.0).abs() < 0.01);
        assert!((bd.iowait_percent - 10.0).abs() < 0.01);
        assert!((bd.irq_percent - 5.0).abs() < 0.01);
        assert!((bd.steal_percent - 5.0).abs() < 0.01);

        let ctxt_s = snap2.context_switches_per_sec.expect("ctxt/s");
        assert!((ctxt_s - 5000.0).abs() < 0.01);
        let intr_s = snap2.interrupts_per_sec.expect("intr/s");
        assert!((intr_s - 1250.0).abs() < 0.01);
        assert_eq!(snap2.procs_running, Some(4));
        assert_eq!(snap2.procs_blocked, Some(0));

        assert_eq!(snap2.cores.len(), 24);
        assert!((snap2.cores[0].usage_percent.expect("core 0") - 50.0).abs() < 0.01);
        assert!((snap2.cores[23].usage_percent.expect("core 23") - 25.0).abs() < 0.01);
    }

    #[test]
    fn handles_offline_and_hotplugged_cores_gracefully() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        write_file(&sys_root.join("devices/system/cpu/present"), "0-3\n");

        // Tick 1: cpu0, cpu1, cpu3 online; cpu2 offline.
        write_file(
            &proc_root.join("stat"),
            "\
cpu  300 0 0 700 0 0 0 0 0 0
cpu0 100 0 0 900 0 0 0 0 0 0
cpu1 100 0 0 900 0 0 0 0 0 0
cpu3 100 0 0 900 0 0 0 0 0 0
",
        );

        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);
        let t0 = Instant::now();
        let snap1 = collector.poll_at(t0, false, false, CoretempMode::PackageOnly);
        assert_eq!(snap1.cores.len(), 4);
        assert!(snap1.cores[0].online);
        assert!(snap1.cores[1].online);
        assert!(!snap1.cores[2].online);
        assert!(snap1.cores[2].usage_percent.is_none());
        assert!(snap1.cores[3].online);

        // Tick 2: cpu1 goes offline, cpu2 hotplugs online!
        write_file(
            &proc_root.join("stat"),
            "\
cpu  400 0 0 800 0 0 0 0 0 0
cpu0 140 0 0 960 0 0 0 0 0 0
cpu2 50 0 0 450 0 0 0 0 0 0
cpu3 180 0 0 920 0 0 0 0 0 0
",
        );

        let snap2 = collector.poll_at(
            t0 + Duration::from_secs(1),
            false,
            false,
            CoretempMode::PackageOnly,
        );
        assert_eq!(snap2.cores.len(), 4);
        assert!(snap2.cores[0].online);
        assert!((snap2.cores[0].usage_percent.expect("cpu0") - 40.0).abs() < 0.01);
        assert!(!snap2.cores[1].online);
        assert!(snap2.cores[1].usage_percent.is_none());
        // cpu2 just came online: needs a second sample before emitting delta usage.
        assert!(snap2.cores[2].online);
        assert!(snap2.cores[2].usage_percent.is_none());
        assert!(snap2.cores[3].online);
        assert!((snap2.cores[3].usage_percent.expect("cpu3") - 80.0).abs() < 0.01);

        // Tick 3: cpu2 stays online -> now reports accurate delta (30 active / 100 total = 30%).
        write_file(
            &proc_root.join("stat"),
            "\
cpu  500 0 0 900 0 0 0 0 0 0
cpu0 160 0 0 1040 0 0 0 0 0 0
cpu2 80 0 0 520 0 0 0 0 0 0
cpu3 200 0 0 1000 0 0 0 0 0 0
",
        );
        let snap3 = collector.poll_at(
            t0 + Duration::from_secs(2),
            false,
            false,
            CoretempMode::PackageOnly,
        );
        assert!(snap3.cores[2].online);
        assert!((snap3.cores[2].usage_percent.expect("cpu2") - 30.0).abs() < 0.01);
    }

    #[test]
    fn parses_loadavg_with_persistent_fd_and_handles_malformed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        write_file(&proc_root.join("loadavg"), "1.50 1.48 1.12 3/1917 49456\n");

        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);
        let snap1 = collector.poll(false, false, CoretempMode::PackageOnly);
        let load1 = snap1.load_avg.expect("loadavg 1");
        assert!((load1.one - 1.50).abs() < 1e-4);
        assert!((load1.five - 1.48).abs() < 1e-4);
        assert!((load1.fifteen - 1.12).abs() < 1e-4);
        assert_eq!(load1.runnable_entities, 3);
        assert_eq!(load1.total_entities, 1917);

        // Overwrite in place and ensure persistent FD pread64 sees updated values.
        write_file(&proc_root.join("loadavg"), "0.25 0.75 0.90 1/512 50000\n");
        let snap2 = collector.poll(false, false, CoretempMode::PackageOnly);
        let load2 = snap2.load_avg.expect("loadavg 2");
        assert!((load2.one - 0.25).abs() < 1e-4);
        assert_eq!(load2.runnable_entities, 1);
        assert_eq!(load2.total_entities, 512);

        // Pure parser malformed checks.
        assert!(parse_loadavg(b"").is_none());
        assert!(parse_loadavg(b"1.0 2.0").is_none());
        assert!(parse_loadavg(b"1.0 2.0 3.0 no_slash 12").is_none());
        assert!(parse_loadavg(b"abc 2.0 3.0 1/2 12").is_none());
    }

    #[test]
    fn reads_cpufreq_when_enabled_and_handles_missing_cpufreq() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        write_file(
            &proc_root.join("stat"),
            "cpu  10 0 10 80 0 0 0 0\ncpu0 5 0 5 40 0 0 0 0\ncpu1 5 0 5 40 0 0 0 0\n",
        );

        let freq0 = sys_root.join("devices/system/cpu/cpu0/cpufreq");
        write_file(&freq0.join("scaling_cur_freq"), "2400000\n");
        write_file(&freq0.join("scaling_min_freq"), "800000\n");
        write_file(&freq0.join("scaling_max_freq"), "5400000\n");
        write_file(&freq0.join("scaling_governor"), "powersave\n");
        write_file(&freq0.join("scaling_driver"), "intel_pstate\n");
        write_file(
            &freq0.join("energy_performance_preference"),
            "balance_performance\n",
        );

        let freq1 = sys_root.join("devices/system/cpu/cpu1/cpufreq");
        write_file(&freq1.join("scaling_cur_freq"), "3600000\n");
        write_file(&freq1.join("scaling_min_freq"), "800000\n");
        write_file(&freq1.join("scaling_max_freq"), "5400000\n");

        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);

        // Disabled: must skip cpufreq entirely.
        let snap_off = collector.poll(false, false, CoretempMode::PackageOnly);
        assert!(snap_off.avg_freq_mhz.is_none());
        assert!(snap_off.max_freq_mhz.is_none());
        assert!(snap_off.governor.is_none());
        assert!(snap_off.cores.iter().all(|c| c.freq_khz.is_none()));

        // Enabled: reads frequencies, min/max, governor, driver, EPP.
        let snap_on = collector.poll(true, false, CoretempMode::PackageOnly);
        assert_eq!(snap_on.cores[0].freq_khz, Some(2_400_000));
        assert_eq!(snap_on.cores[0].min_freq_khz, Some(800_000));
        assert_eq!(snap_on.cores[0].max_freq_khz, Some(5_400_000));
        assert_eq!(snap_on.cores[1].freq_khz, Some(3_600_000));
        assert!((snap_on.avg_freq_mhz.expect("avg mhz") - 3000.0).abs() < 0.01);
        assert!((snap_on.max_freq_mhz.expect("max mhz") - 3600.0).abs() < 0.01);
        assert_eq!(snap_on.governor.as_deref(), Some("powersave"));
        assert_eq!(snap_on.scaling_driver.as_deref(), Some("intel_pstate"));
        assert_eq!(
            snap_on.energy_performance_preference.as_deref(),
            Some("balance_performance")
        );

        // Missing cpufreq (VM/container): clean None without panicking.
        let vm_dir = tempfile::tempdir().expect("vm tempdir");
        write_file(
            &vm_dir.path().join("proc/stat"),
            "cpu  10 0 10 80\ncpu0 10 0 10 80\n",
        );
        let mut vm_collector =
            CpuCollector::with_roots(vm_dir.path().join("proc"), vm_dir.path().join("sys"));
        let vm_snap = vm_collector.poll(true, false, CoretempMode::PackageOnly);
        assert_eq!(vm_snap.cores.len(), 1);
        assert!(vm_snap.cores[0].freq_khz.is_none());
        assert!(vm_snap.avg_freq_mhz.is_none());
        assert!(vm_snap.governor.is_none());
    }

    #[test]
    fn coretemp_sparse_indices_package_only_vs_all_cores() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        let hwmon = create_bonobo_coretemp_fixture(&sys_root);
        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);

        // PackageOnly: reads ONLY temp1_input; never discovers or opens per-core channels.
        let pkg_snap = collector.poll(false, false, CoretempMode::PackageOnly);
        assert!((pkg_snap.coretemp.package_celsius.expect("pkg") - 45.0).abs() < 0.01);
        assert!((pkg_snap.coretemp.package_max_celsius.expect("max") - 105.0).abs() < 0.01);
        assert!((pkg_snap.coretemp.package_crit_celsius.expect("crit") - 105.0).abs() < 0.01);
        assert_eq!(pkg_snap.coretemp.core_temps, Vec::new());
        assert!(
            collector.coretemp.core_channels.is_none(),
            "PackageOnly must never discover or open per-core temp files"
        );
        assert!(
            collector
                .coretemp
                .package
                .as_ref()
                .is_some_and(|p| p.input.is_open())
        );

        // AllCores: discovers sparse indices in ascending numeric order (2, 6, 10, ..., 46).
        let all_snap = collector.poll(false, false, CoretempMode::AllCores);
        assert!((all_snap.coretemp.package_celsius.expect("pkg") - 45.0).abs() < 0.01);
        let indices: Vec<u32> = all_snap
            .coretemp
            .core_temps
            .iter()
            .map(|c| c.index)
            .collect();
        assert_eq!(indices, vec![2, 6, 10, 11, 18, 22, 26, 30, 34, 42, 46]);
        assert_eq!(all_snap.coretemp.core_temps[0].label, "Core 0");
        assert!((all_snap.coretemp.core_temps[0].celsius - 44.0).abs() < 0.01);
        assert_eq!(all_snap.coretemp.core_temps[1].label, "Core 4");
        assert!((all_snap.coretemp.core_temps[1].celsius - 42.0).abs() < 0.01);
        assert_eq!(
            all_snap.coretemp.core_temps.last().expect("last").label,
            "Core 44"
        );
        assert!((all_snap.coretemp.core_temps.last().expect("last").celsius - 46.0).abs() < 0.01);

        // Update temp1_input and temp46_input in place: persistent FDs pick up new readings.
        write_file(&hwmon.join("temp1_input"), "58250\n");
        write_file(&hwmon.join("temp46_input"), "61500\n");
        let updated = collector.poll(false, false, CoretempMode::AllCores);
        assert!((updated.coretemp.package_celsius.expect("pkg") - 58.25).abs() < 0.01);
        assert!((updated.coretemp.core_temps.last().expect("last").celsius - 61.5).abs() < 0.01);

        // Transition back to PackageOnly: closes per-core FDs and omits core_temps.
        let back_to_pkg = collector.poll(false, false, CoretempMode::PackageOnly);
        assert!((back_to_pkg.coretemp.package_celsius.expect("pkg") - 58.25).abs() < 0.01);
        assert_eq!(back_to_pkg.coretemp.core_temps, Vec::new());
        assert!(!collector.coretemp.core_fds_open);
        assert!(
            collector
                .coretemp
                .core_channels
                .as_ref()
                .expect("channels")
                .iter()
                .all(|ch| !ch.input.is_open())
        );
    }

    #[test]
    fn set_coretemp_mode_package_only_closes_per_core_fds_immediately_without_polling() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        let hwmon = create_bonobo_coretemp_fixture(&sys_root);
        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);

        // Open all sparse per-core FDs via an AllCores poll.
        collector.set_coretemp_mode(CoretempMode::AllCores);
        let all_snap = collector.poll(false, false, CoretempMode::AllCores);
        assert_eq!(all_snap.coretemp.core_temps.len(), 11);
        assert!(collector.coretemp.core_fds_open);
        assert!(
            collector
                .coretemp
                .core_channels
                .as_ref()
                .expect("core channels")
                .iter()
                .all(|ch| ch.input.is_open())
        );
        assert!(
            collector
                .coretemp
                .package
                .as_ref()
                .is_some_and(|p| p.input.is_open())
        );

        // Switching to PackageOnly MUST immediately close every per-core FD without calling poll(),
        // while keeping the Hot-Tier package FD open.
        collector.set_coretemp_mode(CoretempMode::PackageOnly);
        assert_eq!(collector.coretemp_mode(), CoretempMode::PackageOnly);
        assert!(!collector.coretemp.core_fds_open);
        assert!(
            collector
                .coretemp
                .core_channels
                .as_ref()
                .expect("core channels")
                .iter()
                .all(|ch| !ch.input.is_open()),
            "every per-core FD must close immediately on set_coretemp_mode(PackageOnly)"
        );
        assert!(
            collector
                .coretemp
                .package
                .as_ref()
                .is_some_and(|p| p.input.is_open()),
            "Hot-Tier package FD must remain open in PackageOnly mode"
        );

        // Re-entering AllCores later seamlessly reopens per-core FDs and reads fresh values.
        write_file(&hwmon.join("temp46_input"), "64000\n");
        collector.set_coretemp_mode(CoretempMode::AllCores);
        let reopened = collector.poll(false, false, CoretempMode::AllCores);
        assert!(collector.coretemp.core_fds_open);
        assert!((reopened.coretemp.core_temps.last().expect("last").celsius - 64.0).abs() < 0.01);
    }

    #[test]
    fn k10temp_and_zenpower_fallback_and_sentinel_filtering() {
        // Case 1: AMD k10temp with Tctl + Tccd1 + bogus max sentinel.
        let dir1 = tempfile::tempdir().expect("tempdir 1");
        let hwmon1 = dir1.path().join("sys/class/hwmon/hwmon3");
        write_file(&hwmon1.join("name"), "k10temp\n");
        write_file(&hwmon1.join("temp1_label"), "Tctl\n");
        write_file(&hwmon1.join("temp1_input"), "52375\n");
        write_file(&hwmon1.join("temp1_max"), "65261850\n"); // bogus sentinel -> None
        write_file(&hwmon1.join("temp1_crit"), "95000\n");
        write_file(&hwmon1.join("temp3_label"), "Tccd1\n");
        write_file(&hwmon1.join("temp3_input"), "49500\n");

        let mut col1 = CpuCollector::with_roots(dir1.path().join("proc"), dir1.path().join("sys"));
        let s1_pkg = col1.poll(false, false, CoretempMode::PackageOnly);
        assert!((s1_pkg.coretemp.package_celsius.expect("Tctl") - 52.375).abs() < 0.01);
        assert!(s1_pkg.coretemp.package_max_celsius.is_none());
        assert!((s1_pkg.coretemp.package_crit_celsius.expect("crit") - 95.0).abs() < 0.01);
        assert_eq!(s1_pkg.coretemp.core_temps, Vec::new());

        let s1_all = col1.poll(false, false, CoretempMode::AllCores);
        assert_eq!(s1_all.coretemp.core_temps.len(), 1);
        assert_eq!(s1_all.coretemp.core_temps[0].index, 3);
        assert_eq!(s1_all.coretemp.core_temps[0].label, "Tccd1");
        assert!((s1_all.coretemp.core_temps[0].celsius - 49.5).abs() < 0.01);

        // Case 2: AMD zenpower with both Tctl and Tdie -> prefers Tdie as package, omits Tctl duplicate.
        let dir2 = tempfile::tempdir().expect("tempdir 2");
        let hwmon2 = dir2.path().join("sys/class/hwmon/hwmon2");
        write_file(&hwmon2.join("name"), "zenpower\n");
        write_file(&hwmon2.join("temp1_label"), "Tctl\n");
        write_file(&hwmon2.join("temp1_input"), "72000\n");
        write_file(&hwmon2.join("temp2_label"), "Tdie\n");
        write_file(&hwmon2.join("temp2_input"), "52000\n");
        write_file(&hwmon2.join("temp3_label"), "Tccd1\n");
        write_file(&hwmon2.join("temp3_input"), "50000\n");

        let mut col2 = CpuCollector::with_roots(dir2.path().join("proc"), dir2.path().join("sys"));
        let s2 = col2.poll(false, false, CoretempMode::AllCores);
        assert!((s2.coretemp.package_celsius.expect("Tdie") - 52.0).abs() < 0.01);
        assert_eq!(s2.coretemp.core_temps.len(), 1);
        assert_eq!(s2.coretemp.core_temps[0].label, "Tccd1");
    }

    #[test]
    fn handles_missing_thermal_hwmon_cleanly() {
        let dir = tempfile::tempdir().expect("tempdir");
        let hwmon_nvme = dir.path().join("sys/class/hwmon/hwmon0");
        write_file(&hwmon_nvme.join("name"), "nvme\n");
        write_file(&hwmon_nvme.join("temp1_input"), "38000\n");

        let mut collector =
            CpuCollector::with_roots(dir.path().join("proc"), dir.path().join("sys"));
        let snap = collector.poll(false, false, CoretempMode::AllCores);
        assert!(snap.coretemp.package_celsius.is_none());
        assert_eq!(snap.coretemp.core_temps, Vec::new());
    }

    fn mock_pid_stat(
        pid: u32,
        comm: &str,
        state: char,
        utime: u64,
        stime: u64,
        threads: u32,
        starttime: u64,
    ) -> String {
        format!(
            "{pid} ({comm}) {state} 1 {pid} {pid} 0 -1 4194304 0 0 0 0 {utime} {stime} 0 0 20 0 {threads} 0 {starttime} 10000 500\n"
        )
    }

    #[test]
    fn top_processes_gated_and_handles_spaces_parens_and_pid_reuse() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        write_file(&proc_root.join("stat"), "cpu  1000 0 500 8500 0 0 0 0\n");

        // 7 mock processes including spaces & nested parens in comm.
        let initial_procs: &[(u32, &str, char, u64, u64, u32, u64)] = &[
            (101, "Web Content (GPU)", 'R', 100, 20, 14, 1000),
            (102, "my (nested) proc )", 'S', 200, 10, 4, 1001),
            (103, "rustc", 'R', 500, 50, 8, 1002),
            (104, "systemd", 'S', 10, 5, 1, 1),
            (105, "kworker/u48:2", 'I', 30, 40, 1, 50),
            (106, "background idle", 'S', 5, 5, 2, 1006),
            (107, "reused pid", 'S', 1000, 0, 1, 500),
        ];
        for &(pid, comm, state, ut, st, thr, start) in initial_procs {
            write_file(
                &proc_root.join(format!("{pid}/stat")),
                &mock_pid_stat(pid, comm, state, ut, st, thr, start),
            );
        }

        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);

        // When include_top_procs == false: MUST NOT scan /proc/<pid> at all!
        let snap_disabled = collector.poll(false, false, CoretempMode::PackageOnly);
        assert_eq!(snap_disabled.top_processes, Vec::new());
        assert!(collector.prev_procs.is_empty());
        assert!(collector.prev_proc_total_jiffies.is_none());

        // Tick 1 with include_top_procs == true: captures baseline only.
        let snap1 = collector.poll(false, true, CoretempMode::PackageOnly);
        assert_eq!(snap1.top_processes, Vec::new());
        assert_eq!(collector.prev_procs.len(), 7);

        // Tick 2: aggregate advances by +1000 total jiffies.
        write_file(&proc_root.join("stat"), "cpu  1500 0 700 8800 0 0 0 0\n");
        let updated_procs: &[(u32, &str, char, u64, u64, u32, u64)] = &[
            // +250 jiffies => 25.0%
            (101, "Web Content (GPU)", 'R', 300, 70, 14, 1000),
            // +150 jiffies => 15.0%
            (102, "my (nested) proc )", 'R', 320, 40, 4, 1001),
            // +400 jiffies => 40.0% (#1)
            (103, "rustc", 'R', 850, 100, 8, 1002),
            // +20 jiffies => 2.0% (#5)
            (104, "systemd", 'S', 25, 10, 1, 1),
            // +80 jiffies => 8.0% (#4)
            (105, "kworker/u48:2", 'R', 50, 100, 1, 50),
            // +5 jiffies => 0.5% (#6 -> excluded from top 5)
            (106, "background idle", 'S', 8, 7, 2, 1006),
            // PID 107 recycled (new starttime 9999, high total_jiffies) -> must NOT appear as bogus spike!
            (107, "brand new proc", 'R', 5000, 0, 1, 9999),
        ];
        for &(pid, comm, state, ut, st, thr, start) in updated_procs {
            write_file(
                &proc_root.join(format!("{pid}/stat")),
                &mock_pid_stat(pid, comm, state, ut, st, thr, start),
            );
        }

        let snap2 = collector.poll(false, true, CoretempMode::PackageOnly);
        assert_eq!(snap2.top_processes.len(), 5);

        assert_eq!(snap2.top_processes[0].pid, 103);
        assert_eq!(snap2.top_processes[0].name, "rustc");
        assert!((snap2.top_processes[0].cpu_percent - 40.0).abs() < 0.01);
        assert_eq!(snap2.top_processes[0].threads, 8);
        assert_eq!(snap2.top_processes[0].state, 'R');

        assert_eq!(snap2.top_processes[1].pid, 101);
        assert_eq!(snap2.top_processes[1].name, "Web Content (GPU)");
        assert!((snap2.top_processes[1].cpu_percent - 25.0).abs() < 0.01);

        assert_eq!(snap2.top_processes[2].pid, 102);
        assert_eq!(snap2.top_processes[2].name, "my (nested) proc )");
        assert!((snap2.top_processes[2].cpu_percent - 15.0).abs() < 0.01);

        assert_eq!(snap2.top_processes[3].pid, 105);
        assert_eq!(snap2.top_processes[3].name, "kworker/u48:2");
        assert!((snap2.top_processes[3].cpu_percent - 8.0).abs() < 0.01);

        assert_eq!(snap2.top_processes[4].pid, 104);
        assert_eq!(snap2.top_processes[4].name, "systemd");
        assert!((snap2.top_processes[4].cpu_percent - 2.0).abs() < 0.01);
    }

    #[test]
    fn parses_cpu_list_and_temp_input_indices() {
        let mut set = BTreeSet::new();
        parse_cpu_list(b"0-3,6,8-10\n", &mut set);
        let vec: Vec<u32> = set.into_iter().collect();
        assert_eq!(vec, vec![0, 1, 2, 3, 6, 8, 9, 10]);

        assert_eq!(parse_temp_input_index("temp1_input"), Some(1));
        assert_eq!(parse_temp_input_index("temp46_input"), Some(46));
        assert_eq!(parse_temp_input_index("temp1_label"), None);
        assert_eq!(parse_temp_input_index("temp_input"), None);
        assert_eq!(parse_temp_input_index("fan1_input"), None);
    }

    #[test]
    fn coretemp_recovers_from_hwmon_renumbering_and_rescan() {
        let dir = tempfile::tempdir().expect("tempdir");
        let proc_root = dir.path().join("proc");
        let sys_root = dir.path().join("sys");

        let hwmon_old = sys_root.join("class/hwmon/hwmon13");
        write_file(&hwmon_old.join("name"), "coretemp\n");
        write_file(&hwmon_old.join("temp1_label"), "Package id 0\n");
        write_file(&hwmon_old.join("temp1_input"), "47000\n");

        let mut collector = CpuCollector::with_roots(&proc_root, &sys_root);
        assert_eq!(collector.coretemp_mode(), CoretempMode::PackageOnly);
        collector.set_coretemp_mode(CoretempMode::AllCores);
        assert_eq!(collector.coretemp_mode(), CoretempMode::AllCores);

        let snap1 = collector.poll(false, false, CoretempMode::PackageOnly);
        assert!((snap1.coretemp.package_celsius.expect("pkg 1") - 47.0).abs() < 0.01);

        // Simulate hwmon renumbering (`hwmon13` removed, `hwmon14` appears).
        fs::remove_dir_all(&hwmon_old).expect("remove old hwmon");
        let hwmon_new = sys_root.join("class/hwmon/hwmon14");
        write_file(&hwmon_new.join("name"), "coretemp\n");
        write_file(&hwmon_new.join("temp1_label"), "Package id 0\n");
        write_file(&hwmon_new.join("temp1_input"), "53500\n");

        collector.rescan_topology();
        let snap2 = collector.poll(false, false, CoretempMode::PackageOnly);
        assert!((snap2.coretemp.package_celsius.expect("pkg 2") - 53.5).abs() < 0.01);
    }

    #[test]
    fn live_host_cpu_collector_smoke_test() {
        let mut collector = CpuCollector::new();
        let snap1 = collector.poll(true, false, CoretempMode::PackageOnly);
        assert_ne!(snap1.cores, Vec::new());
        assert!(snap1.load_avg.is_some());
        assert_eq!(snap1.coretemp.core_temps, Vec::new());

        let snap2 = collector.poll(true, true, CoretempMode::AllCores);
        assert_ne!(snap2.cores, Vec::new());
        if let Some(usage) = snap2.usage_percent {
            assert!((0.0..=100.0).contains(&usage));
        }
    }
}

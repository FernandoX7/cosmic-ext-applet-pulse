// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Domain 2 collector: System RAM (`/proc/meminfo`), active swap devices (`/proc/swaps`),
//! ZRAM compression statistics (`/sys/block/zram*/mm_stat`), and optional Tier-2 top-5
//! RAM processes (`/proc/<pid>/{statm,comm}`).
//!
//! # Bus-Tier Contract
//! - **Hot Tier**: `/proc/meminfo`, `/proc/swaps`, and `/sys/block/zram*/{mm_stat,disksize,comp_algorithm}`
//!   use persistent file descriptors ([`PersistentFile`]) with `pread64` into stack buffers
//!   and zero-allocation ASCII byte parsing.
//! - **Warm Tier (Gated)**: `/proc/<pid>/{statm,comm}` process scanning executes ONLY when
//!   `include_top_procs` is `true`, and never reads `/proc/<pid>/smaps_rollup` to avoid
//!   `mmap_lock` contention on desktop applications.

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

use crate::fd_reader::{
    DEFAULT_STACK_BUF_SIZE, PersistentFile, parse_i64_ascii, parse_u64_ascii, read_file_into,
    split_ascii_whitespace, split_lines, trim_ascii,
};
use crate::snapshot::{
    MemorySnapshot, ProcessMemoryUsage, SwapDeviceKind, SwapDeviceSnapshot, ZramSnapshot,
};

/// Maximum number of top RAM processes returned in [`MemorySnapshot::top_processes`].
const TOP_PROCESS_LIMIT: usize = 5;

/// Candidate buffer size maintained during `/proc/<pid>/statm` scans so short-lived
/// processes exiting between `statm` and `comm` reads still yield up to 5 valid entries.
const TOP_CANDIDATE_BUFFER: usize = 8;

/// Stack buffer size for small sysfs/procfs attributes (`mm_stat`, `comp_algorithm`, `statm`, `comm`).
const SMALL_SYSFS_BUF_SIZE: usize = 256;

/// Stack buffer size for single-integer sysfs attributes (`disksize`).
const TINY_SYSFS_BUF_SIZE: usize = 64;

/// Parsed raw counters from `/sys/block/zram*/mm_stat`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ZramMmStat {
    /// Uncompressed size of data stored in this ZRAM device (`mm_stat` field 0), in bytes.
    pub orig_data_size_bytes: u64,
    /// Compressed size of data stored in this ZRAM device (`mm_stat` field 1), in bytes.
    pub compr_data_size_bytes: u64,
    /// Total RAM consumed by ZRAM allocator including metadata (`mm_stat` field 2), in bytes.
    pub mem_used_total_bytes: u64,
    /// Configured RAM limit (`mm_stat` field 3; `0` means unlimited), in bytes.
    pub mem_limit_bytes: u64,
    /// Peak RAM consumed by this ZRAM device (`mm_stat` field 4), in bytes.
    pub mem_used_max_bytes: u64,
    /// Count of same-element filled pages (`mm_stat` field 5).
    pub same_pages: u64,
    /// Count of pages freed via compaction (`mm_stat` field 6).
    pub pages_compacted: u64,
    /// Count of incompressible huge pages (`mm_stat` field 7, kernel >= 4.18).
    pub huge_pages: Option<u64>,
    /// Count of huge pages allocated since boot (`mm_stat` field 8, kernel >= 5.15).
    pub huge_pages_since: Option<u64>,
}

/// Parsed page counts from `/proc/<pid>/statm`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcStatm {
    /// Total virtual program size in pages (field 0).
    pub size_pages: u64,
    /// Resident Set Size (`RSS`) in pages (field 1).
    pub resident_pages: u64,
    /// Resident shared pages (field 2).
    pub shared_pages: u64,
}

#[derive(Debug)]
struct ZramDeviceHandle {
    index: u32,
    name: String,
    mm_stat: PersistentFile,
    disksize: PersistentFile,
    comp_algorithm: PersistentFile,
}

impl ZramDeviceHandle {
    fn new(index: u32, name: String, dir: &Path) -> Self {
        Self {
            index,
            name,
            mm_stat: PersistentFile::new_lazy(dir.join("mm_stat")),
            disksize: PersistentFile::new_lazy(dir.join("disksize")),
            comp_algorithm: PersistentFile::new_lazy(dir.join("comp_algorithm")),
        }
    }

    fn poll(&mut self) -> Result<Option<ZramSnapshot>, ()> {
        let mut mm_buf = [0_u8; SMALL_SYSFS_BUF_SIZE];
        let Ok(mm_bytes) = self.mm_stat.read_single_into(&mut mm_buf) else {
            return Err(());
        };
        let Some(stat) = parse_zram_mm_stat(mm_bytes) else {
            return Ok(None);
        };

        let mut size_buf = [0_u8; TINY_SYSFS_BUF_SIZE];
        let disksize_bytes = self
            .disksize
            .read_single_into(&mut size_buf)
            .ok()
            .and_then(parse_u64_ascii)
            .unwrap_or(0);

        let mut alg_buf = [0_u8; SMALL_SYSFS_BUF_SIZE];
        let algorithm = self
            .comp_algorithm
            .read_single_into(&mut alg_buf)
            .ok()
            .and_then(parse_zram_comp_algorithm)
            .map(str::to_owned);

        Ok(Some(ZramSnapshot {
            name: self.name.clone(),
            disksize_bytes,
            algorithm,
            orig_data_size_bytes: stat.orig_data_size_bytes,
            compr_data_size_bytes: stat.compr_data_size_bytes,
            mem_used_total_bytes: stat.mem_used_total_bytes,
            mem_limit_bytes: stat.mem_limit_bytes,
            mem_used_max_bytes: stat.mem_used_max_bytes,
            same_pages: stat.same_pages,
            pages_compacted: stat.pages_compacted,
            huge_pages: stat.huge_pages,
            huge_pages_since: stat.huge_pages_since,
        }))
    }
}

/// Stateful read-only memory, swap, and ZRAM telemetry collector.
///
/// Uses persistent FDs (`pread64`) for `/proc/meminfo`, `/proc/swaps`, and
/// `/sys/block/zram*/mm_stat`, plus optional Warm-Tier `/proc/<pid>/statm` scans.
#[derive(Debug)]
pub struct MemZramCollector {
    proc_root: PathBuf,
    sys_root: PathBuf,
    meminfo_file: PersistentFile,
    swaps_file: PersistentFile,
    zram_handles: Vec<ZramDeviceHandle>,
    zram_scanned: bool,
    seen_swap_zrams: Vec<String>,
}

impl Default for MemZramCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl MemZramCollector {
    /// Creates a memory/ZRAM collector targeting standard Linux `/proc` and `/sys`.
    pub fn new() -> Self {
        Self::with_roots("/proc", "/sys")
    }

    /// Creates a memory/ZRAM collector targeting custom `proc_root` and `sys_root` paths.
    pub fn with_roots(proc_root: impl Into<PathBuf>, sys_root: impl Into<PathBuf>) -> Self {
        let proc_root = proc_root.into();
        let sys_root = sys_root.into();
        let meminfo_file = PersistentFile::new_lazy(proc_root.join("meminfo"));
        let swaps_file = PersistentFile::new_lazy(proc_root.join("swaps"));

        Self {
            proc_root,
            sys_root,
            meminfo_file,
            swaps_file,
            zram_handles: Vec::new(),
            zram_scanned: false,
            seen_swap_zrams: Vec::new(),
        }
    }

    /// Rescans `<sys_root>/block` for `zram*` devices and refreshes persistent handles.
    pub fn rescan_zram(&mut self) {
        self.zram_handles = discover_zram_devices(&self.sys_root);
        self.zram_scanned = true;
    }

    /// Polls RAM, swap devices, ZRAM stats, and optionally top-5 RAM processes.
    pub fn poll(&mut self, include_top_procs: bool) -> MemorySnapshot {
        let mut buf = [0_u8; DEFAULT_STACK_BUF_SIZE];

        let mut snapshot = match self.meminfo_file.read_into(&mut buf) {
            Ok(bytes) => parse_meminfo_bytes(bytes),
            Err(_) => MemorySnapshot::default(),
        };

        if let Ok(bytes) = self.swaps_file.read_into(&mut buf) {
            snapshot.swap_devices = parse_swaps_bytes(bytes);
        }

        snapshot.zram_devices = self.poll_zram(&snapshot.swap_devices);

        if include_top_procs {
            let page_size = u64::try_from(rustix::param::page_size()).unwrap_or(4096);
            snapshot.top_processes =
                collect_top_memory_processes(&self.proc_root, snapshot.total_kib, page_size);
        }

        snapshot
    }

    fn poll_zram(&mut self, swap_devices: &[SwapDeviceSnapshot]) -> Vec<ZramSnapshot> {
        if self.zram_scanned {
            // Prune removed swap ZRAM names so remove-and-readd hotplug triggers a rescan cleanly.
            self.seen_swap_zrams.retain(|seen| {
                swap_devices.iter().any(|dev| {
                    dev.kind == SwapDeviceKind::Zram
                        && extract_zram_name_from_swap_path(&dev.path) == Some(seen.as_str())
                })
            });

            let mut newly_seen_swap_zram = false;
            for dev in swap_devices {
                if dev.kind != SwapDeviceKind::Zram {
                    continue;
                }
                let Some(zram_name) = extract_zram_name_from_swap_path(&dev.path) else {
                    continue;
                };
                let already_tracked = self.zram_handles.iter().any(|h| h.name == zram_name);
                if !already_tracked && !self.seen_swap_zrams.iter().any(|s| s == zram_name) {
                    self.seen_swap_zrams.push(zram_name.to_owned());
                    newly_seen_swap_zram = true;
                }
            }
            if newly_seen_swap_zram {
                self.rescan_zram();
            }
        } else {
            self.rescan_zram();
        }

        let (mut snapshots, had_io_error) = self.poll_zram_handles();
        if had_io_error {
            // A previously discovered ZRAM device disappeared or was recreated; rescan once
            // and drop any permanently unreadable handles so broken nodes cannot spin every tick.
            self.rescan_zram();
            let (refreshed, still_errored) = self.poll_zram_handles();
            if still_errored {
                self.zram_handles
                    .retain(|h| refreshed.iter().any(|s| s.name == h.name));
            }
            snapshots = refreshed;
        }
        snapshots
    }

    fn poll_zram_handles(&mut self) -> (Vec<ZramSnapshot>, bool) {
        let mut snapshots = Vec::with_capacity(self.zram_handles.len());
        let mut had_io_error = false;

        for handle in &mut self.zram_handles {
            match handle.poll() {
                Ok(Some(snap)) => snapshots.push(snap),
                Ok(None) => {}
                Err(()) => had_io_error = true,
            }
        }

        (snapshots, had_io_error)
    }
}

/// Parses `/proc/meminfo` raw ASCII bytes into a [`MemorySnapshot`] with zero heap allocations.
pub fn parse_meminfo_bytes(bytes: &[u8]) -> MemorySnapshot {
    let mut mem_total = 0_u64;
    let mut mem_free = 0_u64;
    let mut mem_available: Option<u64> = None;
    let mut buffers = 0_u64;
    let mut cached = 0_u64;
    let mut swap_cached = 0_u64;
    let mut active = 0_u64;
    let mut inactive = 0_u64;
    let mut swap_total = 0_u64;
    let mut swap_free = 0_u64;
    let mut dirty = 0_u64;
    let mut writeback = 0_u64;
    let mut shmem = 0_u64;
    let mut slab = 0_u64;
    let mut sreclaimable: Option<u64> = None;
    let mut kreclaimable: Option<u64> = None;
    let mut zswap = 0_u64;
    let mut zswapped = 0_u64;

    for line in split_lines(bytes) {
        let Some(colon_pos) = line.iter().position(|&b| b == b':') else {
            continue;
        };
        let key = trim_ascii(&line[..colon_pos]);
        let rest = &line[colon_pos + 1..];
        let Some(val_token) = split_ascii_whitespace(rest).next() else {
            continue;
        };
        let Some(val) = parse_u64_ascii(val_token) else {
            continue;
        };

        match key {
            b"MemTotal" => mem_total = val,
            b"MemFree" => mem_free = val,
            b"MemAvailable" => mem_available = Some(val),
            b"Buffers" => buffers = val,
            b"Cached" => cached = val,
            b"SwapCached" => swap_cached = val,
            b"Active" => active = val,
            b"Inactive" => inactive = val,
            b"SwapTotal" => swap_total = val,
            b"SwapFree" => swap_free = val,
            b"Dirty" => dirty = val,
            b"Writeback" => writeback = val,
            b"Shmem" => shmem = val,
            b"Slab" => slab = val,
            b"SReclaimable" => sreclaimable = Some(val),
            b"KReclaimable" => kreclaimable = Some(val),
            b"Zswap" => zswap = val,
            b"Zswapped" => zswapped = val,
            _ => {}
        }
    }

    let slab_reclaimable_kib = sreclaimable.or(kreclaimable).unwrap_or(0);
    let available_kib = mem_available.unwrap_or_else(|| {
        if mem_total == 0 {
            0
        } else {
            mem_free
                .saturating_add(buffers)
                .saturating_add(cached)
                .saturating_add(slab_reclaimable_kib)
                .min(mem_total)
        }
    });
    let used_kib = mem_total.saturating_sub(available_kib);
    let swap_used_kib = swap_total.saturating_sub(swap_free);

    MemorySnapshot {
        total_kib: mem_total,
        free_kib: mem_free,
        available_kib,
        used_kib,
        buffers_kib: buffers,
        cached_kib: cached,
        slab_reclaimable_kib,
        slab_kib: slab,
        shmem_kib: shmem,
        active_kib: active,
        inactive_kib: inactive,
        dirty_kib: dirty,
        writeback_kib: writeback,
        usage_percent: percent_u64(used_kib, mem_total),
        swap_total_kib: swap_total,
        swap_free_kib: swap_free,
        swap_used_kib,
        swap_cached_kib: swap_cached,
        zswap_kib: zswap,
        zswapped_kib: zswapped,
        swap_usage_percent: percent_u64(swap_used_kib, swap_total),
        swap_devices: Vec::new(),
        zram_devices: Vec::new(),
        top_processes: Vec::new(),
    }
}

/// Parses `/proc/swaps` raw ASCII bytes into active [`SwapDeviceSnapshot`] entries.
///
/// Cleanly classifies `/dev/zram*` devices as [`SwapDeviceKind::Zram`] even though Linux
/// reports `partition` in column 2 of `/proc/swaps`.
pub fn parse_swaps_bytes(bytes: &[u8]) -> Vec<SwapDeviceSnapshot> {
    let mut devices = Vec::new();

    for line in split_lines(bytes) {
        let trimmed = trim_ascii(line);
        if trimmed.is_empty() {
            continue;
        }
        if let Some(after_hdr) = trimmed.strip_prefix(b"Filename")
            && (after_hdr.is_empty() || after_hdr[0].is_ascii_whitespace())
        {
            continue;
        }

        // Parse the 4 fixed trailing columns from right to left so filenames containing
        // unescaped suffixes like " (deleted)" remain intact.
        let Some((rest, prio_tok)) = split_last_ascii_token(trimmed) else {
            continue;
        };
        let Some((rest, used_tok)) = split_last_ascii_token(rest) else {
            continue;
        };
        let Some((rest, size_tok)) = split_last_ascii_token(rest) else {
            continue;
        };
        let Some((path_raw, type_tok)) = split_last_ascii_token(rest) else {
            continue;
        };

        let path_bytes = trim_ascii(path_raw);
        if path_bytes.is_empty() {
            continue;
        }

        let Some(size_kib) = parse_u64_ascii(size_tok) else {
            continue;
        };
        let Some(used_kib) = parse_u64_ascii(used_tok) else {
            continue;
        };
        let Some(priority) = parse_i64_ascii(prio_tok).and_then(|v| i32::try_from(v).ok()) else {
            continue;
        };

        let kind = classify_swap_device(path_bytes, type_tok);
        let path = decode_proc_escaped_path(path_bytes);

        devices.push(SwapDeviceSnapshot {
            path,
            kind,
            size_kib,
            used_kib,
            priority,
        });
    }

    devices
}

/// Parses `/sys/block/zram*/mm_stat` ASCII bytes (7 to 9+ whitespace-separated fields).
pub fn parse_zram_mm_stat(bytes: &[u8]) -> Option<ZramMmStat> {
    let mut toks = split_ascii_whitespace(bytes);
    let orig_data_size_bytes = parse_u64_ascii(toks.next()?)?;
    let compr_data_size_bytes = parse_u64_ascii(toks.next()?)?;
    let mem_used_total_bytes = parse_u64_ascii(toks.next()?)?;
    let mem_limit_bytes = parse_u64_ascii(toks.next()?)?;
    let mem_used_max_bytes = parse_u64_ascii(toks.next()?)?;
    let same_pages = parse_u64_ascii(toks.next()?)?;
    let pages_compacted = parse_u64_ascii(toks.next()?)?;

    let huge_pages = match toks.next() {
        Some(tok) => Some(parse_u64_ascii(tok)?),
        None => None,
    };
    let huge_pages_since = match toks.next() {
        Some(tok) => Some(parse_u64_ascii(tok)?),
        None => None,
    };

    Some(ZramMmStat {
        orig_data_size_bytes,
        compr_data_size_bytes,
        mem_used_total_bytes,
        mem_limit_bytes,
        mem_used_max_bytes,
        same_pages,
        pages_compacted,
        huge_pages,
        huge_pages_since,
    })
}

/// Extracts the active bracketed compression algorithm from `/sys/block/zram*/comp_algorithm`
/// (e.g. `b"lzo-rle lzo [zstd] deflate \n"` -> `Some("zstd")`).
pub fn parse_zram_comp_algorithm(bytes: &[u8]) -> Option<&str> {
    let open_pos = bytes.iter().position(|&b| b == b'[')?;
    let rest = &bytes[open_pos + 1..];
    let close_pos = rest.iter().position(|&b| b == b']')?;
    let inner = trim_ascii(&rest[..close_pos]);
    if inner.is_empty() || inner.contains(&b'[') {
        return None;
    }
    std::str::from_utf8(inner).ok()
}

/// Parses `/proc/<pid>/statm` ASCII bytes into virtual size, resident, and shared page counts.
pub fn parse_proc_statm(bytes: &[u8]) -> Option<ProcStatm> {
    let mut toks = split_ascii_whitespace(bytes);
    let size_pages = parse_u64_ascii(toks.next()?)?;
    let resident_pages = parse_u64_ascii(toks.next()?)?;
    let shared_pages = match toks.next() {
        Some(tok) => parse_u64_ascii(tok)?,
        None => 0,
    };

    Some(ProcStatm {
        size_pages,
        resident_pages,
        shared_pages,
    })
}

fn discover_zram_devices(sys_root: &Path) -> Vec<ZramDeviceHandle> {
    let block_dir = sys_root.join("block");
    let Ok(entries) = fs::read_dir(&block_dir) else {
        return Vec::new();
    };

    let mut handles = Vec::new();
    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(index) = parse_zram_index(fname.as_encoded_bytes()) else {
            continue;
        };
        let dir = entry.path();
        if !dir.join("mm_stat").is_file() {
            continue;
        }
        let name = fname.to_string_lossy().into_owned();
        handles.push(ZramDeviceHandle::new(index, name, &dir));
    }

    handles.sort_by_key(|h| h.index);
    handles
}

#[derive(Debug, Clone, Copy)]
struct ProcMemCandidate {
    pid: u32,
    resident_pages: u64,
    shared_pages: u64,
}

fn cmp_candidates_desc(a: ProcMemCandidate, b: ProcMemCandidate) -> Ordering {
    b.resident_pages
        .cmp(&a.resident_pages)
        .then_with(|| a.pid.cmp(&b.pid))
}

fn collect_top_memory_processes(
    proc_root: &Path,
    total_ram_kib: u64,
    page_size_bytes: u64,
) -> Vec<ProcessMemoryUsage> {
    let Ok(entries) = fs::read_dir(proc_root) else {
        return Vec::new();
    };

    let mut candidates: Vec<ProcMemCandidate> = Vec::with_capacity(TOP_CANDIDATE_BUFFER + 1);
    let mut path_buf = proc_root.to_path_buf();
    let mut io_buf = [0_u8; SMALL_SYSFS_BUF_SIZE];

    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(pid) = parse_pid_bytes(fname.as_encoded_bytes()) else {
            continue;
        };

        path_buf.push(&fname);
        path_buf.push("statm");
        let statm = read_file_into(&path_buf, &mut io_buf)
            .ok()
            .and_then(parse_proc_statm);
        path_buf.pop();
        path_buf.pop();

        let Some(statm) = statm else {
            continue;
        };
        if statm.resident_pages == 0 {
            continue;
        }

        let candidate = ProcMemCandidate {
            pid,
            resident_pages: statm.resident_pages,
            shared_pages: statm.shared_pages,
        };

        if candidates.len() < TOP_CANDIDATE_BUFFER
            || cmp_candidates_desc(candidate, candidates[TOP_CANDIDATE_BUFFER - 1])
                == Ordering::Less
        {
            let pos = candidates
                .binary_search_by(|existing| cmp_candidates_desc(*existing, candidate))
                .unwrap_or_else(|idx| idx);
            candidates.insert(pos, candidate);
            if candidates.len() > TOP_CANDIDATE_BUFFER {
                candidates.pop();
            }
        }
    }

    let mut top = Vec::with_capacity(TOP_PROCESS_LIMIT.min(candidates.len()));
    for cand in candidates {
        if top.len() >= TOP_PROCESS_LIMIT {
            break;
        }

        path_buf.push(cand.pid.to_string());
        path_buf.push("comm");
        let name = read_file_into(&path_buf, &mut io_buf)
            .ok()
            .and_then(parse_proc_comm);
        path_buf.pop();
        path_buf.pop();

        let Some(name) = name else {
            continue;
        };

        let rss_kib = pages_to_kib(cand.resident_pages, page_size_bytes);
        let shared_kib = pages_to_kib(cand.shared_pages, page_size_bytes);

        top.push(ProcessMemoryUsage {
            pid: cand.pid,
            name,
            rss_kib,
            pss_kib: None,
            shared_kib,
            memory_percent: percent_u64(rss_kib, total_ram_kib),
        });
    }

    top
}

fn parse_proc_comm(bytes: &[u8]) -> Option<String> {
    let mut end = bytes.len();
    while end > 0 && matches!(bytes[end - 1], b'\n' | b'\r') {
        end -= 1;
    }
    let trimmed = &bytes[..end];
    if trimmed.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(trimmed).into_owned())
}

fn pages_to_kib(pages: u64, page_size_bytes: u64) -> u64 {
    if page_size_bytes >= 1024 && page_size_bytes.is_multiple_of(1024) {
        pages.saturating_mul(page_size_bytes / 1024)
    } else {
        pages.saturating_mul(page_size_bytes) / 1024
    }
}

fn percent_u64(part: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss)]
    let pct = (part as f64 / total as f64) * 100.0;
    #[allow(clippy::cast_possible_truncation)]
    (pct as f32).clamp(0.0, 100.0)
}

fn parse_zram_index(name: &[u8]) -> Option<u32> {
    let suffix = name.strip_prefix(b"zram")?;
    if suffix.is_empty() || !suffix.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let val = parse_u64_ascii(suffix)?;
    u32::try_from(val).ok()
}

fn parse_pid_bytes(name: &[u8]) -> Option<u32> {
    if name.is_empty() || !name.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let val = parse_u64_ascii(name)?;
    u32::try_from(val).ok()
}

fn classify_swap_device(path: &[u8], type_tok: &[u8]) -> SwapDeviceKind {
    let clean_path = path.strip_suffix(b" (deleted)").unwrap_or(path);
    let zram_suffix = clean_path
        .strip_prefix(b"/dev/zram")
        .or_else(|| clean_path.strip_prefix(b"/dev/block/zram"));

    if let Some(rest) = zram_suffix
        && !rest.is_empty()
        && rest.iter().all(u8::is_ascii_digit)
    {
        return SwapDeviceKind::Zram;
    }

    match type_tok {
        b"partition" => SwapDeviceKind::Partition,
        b"file" => SwapDeviceKind::File,
        _ => SwapDeviceKind::Other,
    }
}

fn extract_zram_name_from_swap_path(path: &str) -> Option<&str> {
    let clean = path.strip_suffix(" (deleted)").unwrap_or(path);
    let suffix = clean
        .strip_prefix("/dev/zram")
        .or_else(|| clean.strip_prefix("/dev/block/zram"))?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    clean.rsplit('/').next()
}

fn split_last_ascii_token(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let end = bytes
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map(|idx| idx + 1)?;
    let trimmed = &bytes[..end];
    match trimmed.iter().rposition(u8::is_ascii_whitespace) {
        Some(ws_idx) => Some((&trimmed[..ws_idx], &trimmed[ws_idx + 1..])),
        None => Some((&b""[..], trimmed)),
    }
}

fn decode_proc_escaped_path(bytes: &[u8]) -> String {
    if !bytes.contains(&b'\\') {
        return String::from_utf8_lossy(bytes).into_owned();
    }

    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && i + 3 < bytes.len()
            && matches!(bytes[i + 1], b'0'..=b'3')
            && matches!(bytes[i + 2], b'0'..=b'7')
            && matches!(bytes[i + 3], b'0'..=b'7')
        {
            let d1 = bytes[i + 1] - b'0';
            let d2 = bytes[i + 2] - b'0';
            let d3 = bytes[i + 3] - b'0';
            out.push((d1 << 6) | (d2 << 3) | d3);
            i += 4;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }

    String::from_utf8(out)
        .unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use super::*;

    const BONOBO_MEMINFO: &[u8] = b"\
MemTotal:       197268452 kB
MemFree:        175518632 kB
MemAvailable:   177590664 kB
Buffers:          530644 kB
Cached:         14546820 kB
SwapCached:         1024 kB
Active:          2123100 kB
Inactive:       13687988 kB
Active(anon):    2123100 kB
Inactive(anon):        0 kB
Active(file):          0 kB
Inactive(file): 13687988 kB
SwapTotal:      95683576 kB
SwapFree:       90000000 kB
Dirty:             41404 kB
Writeback:           128 kB
WritebackTmp:        999 kB
Shmem:           1382384 kB
KReclaimable:    1015816 kB
Slab:             941944 kB
SReclaimable:     615260 kB
SUnreclaim:       326684 kB
";

    const BONOBO_SWAPS: &[u8] = b"\
Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority
/swapfile                               file\t\t78906364\t2048\t\t10
/dev/zram0                              partition\t16777212\t512\t\t1000
/dev/nvme0n1p4                          partition\t8388604\t\t0\t\t-2
/mnt/my\\040swap/swapfile                file\t\t4194300\t\t128\t\t5
";

    #[test]
    fn parses_full_proc_meminfo_breakdown_and_derived_metrics() {
        let snap = parse_meminfo_bytes(BONOBO_MEMINFO);

        assert_eq!(snap.total_kib, 197_268_452);
        assert_eq!(snap.free_kib, 175_518_632);
        assert_eq!(snap.available_kib, 177_590_664);
        assert_eq!(snap.used_kib, 197_268_452 - 177_590_664);
        assert_eq!(snap.buffers_kib, 530_644);
        assert_eq!(snap.cached_kib, 14_546_820);
        // Must prefer SReclaimable over KReclaimable when both exist.
        assert_eq!(snap.slab_reclaimable_kib, 615_260);
        assert_eq!(snap.slab_kib, 941_944);
        assert_eq!(snap.shmem_kib, 1_382_384);
        assert_eq!(snap.active_kib, 2_123_100);
        assert_eq!(snap.inactive_kib, 13_687_988);
        assert_eq!(snap.dirty_kib, 41_404);
        // Must NOT be overwritten by WritebackTmp.
        assert_eq!(snap.writeback_kib, 128);
        assert_eq!(snap.swap_total_kib, 95_683_576);
        assert_eq!(snap.swap_free_kib, 90_000_000);
        assert_eq!(snap.swap_used_kib, 5_683_576);
        assert_eq!(snap.swap_cached_kib, 1_024);

        let expected_mem_pct = (19_677_788.0_f64 / 197_268_452.0_f64) * 100.0;
        assert!((f64::from(snap.usage_percent) - expected_mem_pct).abs() < 1e-3);

        let expected_swap_pct = (5_683_576.0_f64 / 95_683_576.0_f64) * 100.0;
        assert!((f64::from(snap.swap_usage_percent) - expected_swap_pct).abs() < 1e-3);
    }

    #[test]
    fn meminfo_handles_fallbacks_and_malformed_lines_safely() {
        let minimal = b"\
MemTotal:       16777216 kB
MemFree:         4000000 kB
Buffers:          500000 kB
Cached:          3500000 kB
KReclaimable:     388608 kB
BadLineWithoutColon
CorruptValue:    not_a_number kB
SwapTotal:             0 kB
SwapFree:              0 kB
";
        let snap = parse_meminfo_bytes(minimal);
        assert_eq!(snap.total_kib, 16_777_216);
        assert_eq!(snap.slab_reclaimable_kib, 388_608);
        // MemAvailable omitted -> fallback free + buffers + cached + slab_reclaimable = 8_388_608
        assert_eq!(snap.available_kib, 8_388_608);
        assert_eq!(snap.used_kib, 8_388_608);
        assert!((snap.usage_percent - 50.0).abs() < 1e-3);
        assert!(snap.swap_usage_percent.abs() < f32::EPSILON);

        let empty = parse_meminfo_bytes(b"");
        assert_eq!(empty.total_kib, 0);
        assert!(empty.usage_percent.abs() < f32::EPSILON);
    }

    #[test]
    fn parses_zram_mm_stat_exact_ratio_zero_guard_and_bracketed_algorithm() {
        // 9-field Linux 5.15+ / 7.x format
        let raw_9 = b"   536870912   134217728   150000000   1073741824   200000000   1024   64   12   34 \n";
        let stat = parse_zram_mm_stat(raw_9).expect("9-field mm_stat");
        assert_eq!(stat.orig_data_size_bytes, 536_870_912);
        assert_eq!(stat.compr_data_size_bytes, 134_217_728);
        assert_eq!(stat.mem_used_total_bytes, 150_000_000);
        assert_eq!(stat.mem_limit_bytes, 1_073_741_824);
        assert_eq!(stat.mem_used_max_bytes, 200_000_000);
        assert_eq!(stat.same_pages, 1_024);
        assert_eq!(stat.pages_compacted, 64);
        assert_eq!(stat.huge_pages, Some(12));
        assert_eq!(stat.huge_pages_since, Some(34));

        let snap = ZramSnapshot {
            name: "zram0".to_owned(),
            disksize_bytes: 17_179_869_184,
            algorithm: parse_zram_comp_algorithm(b"lzo-rle lzo lz4 lz4hc [zstd] deflate 842 \n")
                .map(str::to_owned),
            orig_data_size_bytes: stat.orig_data_size_bytes,
            compr_data_size_bytes: stat.compr_data_size_bytes,
            mem_used_total_bytes: stat.mem_used_total_bytes,
            mem_limit_bytes: stat.mem_limit_bytes,
            mem_used_max_bytes: stat.mem_used_max_bytes,
            same_pages: stat.same_pages,
            pages_compacted: stat.pages_compacted,
            huge_pages: stat.huge_pages,
            huge_pages_since: stat.huge_pages_since,
        };
        assert_eq!(snap.algorithm.as_deref(), Some("zstd"));
        let ratio = snap.compression_ratio().expect("non-zero ratio");
        assert!((ratio - 4.0).abs() < 1e-5);
        assert_eq!(snap.savings_bytes(), 536_870_912 - 150_000_000);

        // Zero compr_data_size guard -> must return None (no NaN / Inf / div-by-zero).
        let zero_stat = parse_zram_mm_stat(b"0 0 0 0 0 0 0 0 0\n").expect("zero mm_stat");
        let zero_snap = ZramSnapshot {
            orig_data_size_bytes: zero_stat.orig_data_size_bytes,
            compr_data_size_bytes: zero_stat.compr_data_size_bytes,
            ..Default::default()
        };
        assert_eq!(zero_snap.compression_ratio(), None);

        // 7-field older kernel format (huge_pages and huge_pages_since absent).
        let raw_7 = b"4096 59 20480 0 20480 1 2\n";
        let stat_7 = parse_zram_mm_stat(raw_7).expect("7-field mm_stat");
        assert_eq!(stat_7.orig_data_size_bytes, 4096);
        assert_eq!(stat_7.compr_data_size_bytes, 59);
        assert_eq!(stat_7.huge_pages, None);
        assert_eq!(stat_7.huge_pages_since, None);

        // Malformed / truncated mm_stat returns None.
        assert_eq!(parse_zram_mm_stat(b"4096 59 20480"), None);
        assert_eq!(parse_zram_mm_stat(b"4096 bad 0 0 0 0 0"), None);

        // Bracketed comp_algorithm edge cases.
        assert_eq!(parse_zram_comp_algorithm(b"[lz4]\n"), Some("lz4"));
        assert_eq!(
            parse_zram_comp_algorithm(b"[lzo-rle] lzo lz4"),
            Some("lzo-rle")
        );
        assert_eq!(parse_zram_comp_algorithm(b"lzo lz4 zstd\n"), None);
        assert_eq!(parse_zram_comp_algorithm(b"[]\n"), None);
        assert_eq!(parse_zram_comp_algorithm(b"[zstd\n"), None);
    }

    #[test]
    fn parses_proc_swaps_distinguishing_zram_file_and_partition() {
        let devices = parse_swaps_bytes(BONOBO_SWAPS);
        assert_eq!(devices.len(), 4);

        assert_eq!(
            devices[0],
            SwapDeviceSnapshot {
                path: "/swapfile".to_owned(),
                kind: SwapDeviceKind::File,
                size_kib: 78_906_364,
                used_kib: 2_048,
                priority: 10,
            }
        );
        // Critical Bonobo WS quirk: kernel reports `partition` for `/dev/zram0`,
        // but collector MUST classify it as `SwapDeviceKind::Zram`.
        assert_eq!(
            devices[1],
            SwapDeviceSnapshot {
                path: "/dev/zram0".to_owned(),
                kind: SwapDeviceKind::Zram,
                size_kib: 16_777_212,
                used_kib: 512,
                priority: 1000,
            }
        );
        assert_eq!(
            devices[2],
            SwapDeviceSnapshot {
                path: "/dev/nvme0n1p4".to_owned(),
                kind: SwapDeviceKind::Partition,
                size_kib: 8_388_604,
                used_kib: 0,
                priority: -2,
            }
        );
        assert_eq!(
            devices[3],
            SwapDeviceSnapshot {
                path: "/mnt/my swap/swapfile".to_owned(),
                kind: SwapDeviceKind::File,
                size_kib: 4_194_300,
                used_kib: 128,
                priority: 5,
            }
        );

        // Header-only or malformed lines produce empty list cleanly.
        let header_only = b"Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n";
        assert_eq!(parse_swaps_bytes(header_only), Vec::new());
        assert_eq!(
            parse_swaps_bytes(b"corrupt line\nfoo bar baz\n"),
            Vec::new()
        );
    }

    #[test]
    fn collector_polls_mock_procfs_sysfs_and_updates_via_persistent_fds() {
        let root = tempfile::tempdir().expect("tempdir");
        let proc_root = root.path().join("proc");
        let sys_root = root.path().join("sys");
        fs::create_dir_all(&proc_root).expect("create proc");
        fs::create_dir_all(sys_root.join("block/zram0")).expect("create zram0");
        fs::create_dir_all(sys_root.join("block/zram10")).expect("create zram10");
        fs::create_dir_all(sys_root.join("block/zram2")).expect("create zram2");
        fs::create_dir_all(sys_root.join("block/nvme0n1")).expect("create nvme0n1");
        fs::create_dir_all(sys_root.join("block/zram-control")).expect("create zram-control");

        fs::write(proc_root.join("meminfo"), BONOBO_MEMINFO).expect("write meminfo");
        fs::write(proc_root.join("swaps"), BONOBO_SWAPS).expect("write swaps");

        // zram0: Bonobo WS real sample
        fs::write(sys_root.join("block/zram0/disksize"), b"17179869184\n").expect("disksize");
        fs::write(
            sys_root.join("block/zram0/comp_algorithm"),
            b"lzo-rle lzo lz4 lz4hc [zstd] deflate 842 \n",
        )
        .expect("comp_algorithm");
        fs::write(
            sys_root.join("block/zram0/mm_stat"),
            b"    4096       59    20480        0    20480        0        0        0        0\n",
        )
        .expect("mm_stat");

        // zram2: zero compr_data_size
        fs::write(sys_root.join("block/zram2/disksize"), b"4294967296\n").expect("disksize2");
        fs::write(
            sys_root.join("block/zram2/comp_algorithm"),
            b"lzo [lz4] zstd\n",
        )
        .expect("alg2");
        fs::write(sys_root.join("block/zram2/mm_stat"), b"0 0 0 0 0 0 0 0 0\n").expect("mm_stat2");

        // zram10: verifies numeric sort order (0, 2, 10 — NOT lexicographical 0, 10, 2)
        fs::write(sys_root.join("block/zram10/disksize"), b"2147483648\n").expect("disksize10");
        fs::write(
            sys_root.join("block/zram10/comp_algorithm"),
            b"[lzo-rle] zstd\n",
        )
        .expect("alg10");
        fs::write(
            sys_root.join("block/zram10/mm_stat"),
            b"1048576 262144 300000 0 350000 10 5 1 2\n",
        )
        .expect("mm_stat10");

        let mut collector = MemZramCollector::with_roots(&proc_root, &sys_root);
        let snap1 = collector.poll(false);

        assert_eq!(snap1.total_kib, 197_268_452);
        assert_eq!(snap1.swap_devices.len(), 4);
        assert_eq!(snap1.top_processes, Vec::new());

        assert_eq!(snap1.zram_devices.len(), 3);
        assert_eq!(snap1.zram_devices[0].name, "zram0");
        assert_eq!(snap1.zram_devices[1].name, "zram2");
        assert_eq!(snap1.zram_devices[2].name, "zram10");

        let z0 = &snap1.zram_devices[0];
        assert_eq!(z0.disksize_bytes, 17_179_869_184);
        assert_eq!(z0.algorithm.as_deref(), Some("zstd"));
        assert_eq!(z0.orig_data_size_bytes, 4096);
        assert_eq!(z0.compr_data_size_bytes, 59);
        let first_ratio = z0.compression_ratio().expect("zram0 ratio");
        assert!((first_ratio - (4096.0_f32 / 59.0_f32)).abs() < 1e-3);
        assert_eq!(z0.savings_bytes(), 0);

        let z2 = &snap1.zram_devices[1];
        assert_eq!(z2.algorithm.as_deref(), Some("lz4"));
        assert_eq!(z2.compression_ratio(), None);

        let z10 = &snap1.zram_devices[2];
        assert_eq!(z10.algorithm.as_deref(), Some("lzo-rle"));
        let tenth_ratio = z10.compression_ratio().expect("zram10 ratio");
        assert!((tenth_ratio - 4.0).abs() < 1e-5);
        assert_eq!(z10.huge_pages, Some(1));
        assert_eq!(z10.huge_pages_since, Some(2));

        // Overwrite zram0/mm_stat and meminfo in place to verify PersistentFile offset-0 pread64.
        let mut f = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(sys_root.join("block/zram0/mm_stat"))
            .expect("open zram0 mm_stat");
        f.write_all(b"8192000 2048000 2500000 0 3000000 4 2 0 1\n")
            .expect("update zram0 mm_stat");
        f.flush().expect("flush");

        let snap2 = collector.poll(false);
        assert_eq!(snap2.zram_devices[0].orig_data_size_bytes, 8_192_000);
        assert_eq!(snap2.zram_devices[0].compr_data_size_bytes, 2_048_000);
        let updated_ratio = snap2.zram_devices[0]
            .compression_ratio()
            .expect("updated ratio");
        assert!((updated_ratio - 4.0).abs() < 1e-5);
        assert_eq!(snap2.zram_devices[0].savings_bytes(), 8_192_000 - 2_500_000);
    }

    #[test]
    fn tier2_top_5_ram_processes_strictly_gated_and_sorted() {
        let root = tempfile::tempdir().expect("tempdir");
        let proc_root = root.path().join("proc");
        let sys_root = root.path().join("sys");
        fs::create_dir_all(&proc_root).expect("create proc");
        fs::create_dir_all(&sys_root).expect("create sys");

        // Total RAM = 1,000,000 KiB
        fs::write(
            proc_root.join("meminfo"),
            b"MemTotal: 1000000 kB\nMemFree: 500000 kB\nMemAvailable: 600000 kB\n",
        )
        .expect("write meminfo");

        // Create 8 mock processes + non-PID dirs + kernel thread (resident == 0)
        let fixtures: &[(u32, &str, &str)] = &[
            (1, "systemd", "2000 500 200 10 0 100 0\n"),
            (2, "kthreadd", "0 0 0 0 0 0 0\n"),
            (100, "firefox", "50000 25000 5000 100 0 20000 0\n"),
            (200, "Isolated Web Co", "40000 15000 3000 50 0 12000 0\n"),
            (300, "rust-analyzer", "60000 30000 2000 100 0 28000 0\n"),
            (400, "tie-high-pid", "12000 10000 1000 10 0 9000 0\n"),
            (350, "tie-low-pid", "12000 10000 1500 10 0 8500 0\n"),
            (500, "small-proc", "1000 250 100 10 0 150 0\n"),
            (600, "cosmic-panel", "15000 8000 2000 20 0 6000 0\n"),
        ];

        for &(pid, comm, statm) in fixtures {
            let pdir = proc_root.join(pid.to_string());
            fs::create_dir_all(&pdir).expect("create pid dir");
            fs::write(pdir.join("comm"), format!("{comm}\n")).expect("write comm");
            fs::write(pdir.join("statm"), statm).expect("write statm");
        }
        // Non-numeric /proc entry must be ignored.
        fs::create_dir_all(proc_root.join("self")).expect("create self");

        // Vanishing process (has statm with huge RSS, but comm already gone) must be skipped
        // cleanly without displacing the 5th valid process.
        let vanished = proc_root.join("999");
        fs::create_dir_all(&vanished).expect("create vanished pid");
        fs::write(vanished.join("statm"), "90000 80000 1000 10 0 79000 0\n")
            .expect("write vanished statm");

        let mut collector = MemZramCollector::with_roots(&proc_root, &sys_root);

        // When include_top_procs == false, MUST NEVER scan /proc/<pid>.
        let closed = collector.poll(false);
        assert_eq!(closed.top_processes, Vec::new());

        // When include_top_procs == true, returns exact top 5 sorted descending by RSS.
        let open = collector.poll(true);
        assert_eq!(open.top_processes.len(), 5);

        let page_kib = u64::try_from(rustix::param::page_size()).unwrap_or(4096) / 1024;
        let pids: Vec<u32> = open.top_processes.iter().map(|p| p.pid).collect();
        assert_eq!(pids, vec![300, 100, 200, 350, 400]);

        assert_eq!(open.top_processes[0].name, "rust-analyzer");
        assert_eq!(open.top_processes[0].rss_kib, 30_000 * page_kib);
        assert_eq!(open.top_processes[0].shared_kib, 2_000 * page_kib);
        assert_eq!(open.top_processes[0].pss_kib, None);
        let expected_rss_f64 = f64::from(u32::try_from(30_000 * page_kib).expect("fits u32"));
        let expected_pct = (expected_rss_f64 / 1_000_000.0) * 100.0;
        assert!((f64::from(open.top_processes[0].memory_percent) - expected_pct).abs() < 1e-3);

        // Verify internal spaces in comm preserved cleanly.
        assert_eq!(open.top_processes[2].name, "Isolated Web Co");

        // Verify deterministic tie-breaking by ascending PID (350 before 400).
        assert_eq!(open.top_processes[3].pid, 350);
        assert_eq!(open.top_processes[3].name, "tie-low-pid");
        assert_eq!(open.top_processes[4].pid, 400);
        assert_eq!(open.top_processes[4].name, "tie-high-pid");

        // Verify custom 16 KiB page size scaling via helper.
        let top_16k = collect_top_memory_processes(&proc_root, 1_000_000, 16_384);
        assert_eq!(top_16k.len(), 5);
        assert_eq!(top_16k[0].rss_kib, 30_000 * 16);
        assert_eq!(top_16k[0].shared_kib, 2_000 * 16);
    }

    #[test]
    fn collector_handles_no_zram_no_swap_missing_roots_and_hotplug() {
        let root = tempfile::tempdir().expect("tempdir");
        let proc_root = root.path().join("proc");
        let sys_root = root.path().join("sys");

        // Completely missing directories must never panic.
        let mut missing = MemZramCollector::with_roots(&proc_root, &sys_root);
        let empty = missing.poll(true);
        assert_eq!(empty, MemorySnapshot::default());

        // No-swap, no-zram host.
        fs::create_dir_all(&proc_root).expect("create proc");
        fs::create_dir_all(sys_root.join("block")).expect("create sys/block");
        fs::write(
            proc_root.join("meminfo"),
            b"MemTotal: 8388608 kB\nMemFree: 4194304 kB\nMemAvailable: 6291456 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n",
        )
        .expect("write meminfo");
        fs::write(
            proc_root.join("swaps"),
            b"Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n",
        )
        .expect("write swaps");

        let mut collector = MemZramCollector::with_roots(&proc_root, &sys_root);
        let snap1 = collector.poll(false);
        assert_eq!(snap1.total_kib, 8_388_608);
        assert_eq!(snap1.used_kib, 2_097_152);
        assert!((snap1.usage_percent - 25.0).abs() < 1e-3);
        assert_eq!(snap1.swap_total_kib, 0);
        assert!(snap1.swap_usage_percent.abs() < f32::EPSILON);
        assert_eq!(snap1.swap_devices, Vec::new());
        assert_eq!(snap1.zram_devices, Vec::new());

        // Simulate hot-adding zram0 after initial scan.
        fs::create_dir_all(sys_root.join("block/zram0")).expect("create hotplug zram0");
        fs::write(sys_root.join("block/zram0/disksize"), b"8589934592\n").expect("disksize");
        fs::write(sys_root.join("block/zram0/comp_algorithm"), b"[zstd] lz4\n").expect("alg");
        fs::write(
            sys_root.join("block/zram0/mm_stat"),
            b"409600 102400 120000 0 120000 0 0 0 0\n",
        )
        .expect("mm_stat");
        let mut swaps_f = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(proc_root.join("swaps"))
            .expect("open swaps");
        swaps_f
            .write_all(
                b"Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n/dev/zram0 partition 8388604 400 1000\n",
            )
            .expect("write hotplug swaps");
        swaps_f.flush().expect("flush");

        let snap2 = collector.poll(false);
        assert_eq!(snap2.swap_devices.len(), 1);
        assert_eq!(snap2.swap_devices[0].kind, SwapDeviceKind::Zram);
        assert_eq!(snap2.zram_devices.len(), 1);
        assert_eq!(snap2.zram_devices[0].name, "zram0");
        assert_eq!(snap2.zram_devices[0].algorithm.as_deref(), Some("zstd"));
        let ratio = snap2.zram_devices[0]
            .compression_ratio()
            .expect("hotplug ratio");
        assert!((ratio - 4.0).abs() < 1e-5);

        // Simulate hot-removing zram0 and rescanning cleanly.
        fs::remove_dir_all(sys_root.join("block/zram0")).expect("remove zram0");
        collector.rescan_zram();
        let snap3 = collector.poll(false);
        assert_eq!(snap3.zram_devices, Vec::new());
    }

    #[test]
    fn collector_reads_live_host_procfs_and_sysfs_read_only() {
        let mut collector = MemZramCollector::new();
        let closed = collector.poll(false);
        assert!(closed.total_kib > 0);
        assert!((0.0..=100.0).contains(&closed.usage_percent));
        assert_eq!(closed.top_processes, Vec::new());

        for zram in &closed.zram_devices {
            assert!(zram.name.starts_with("zram"));
            if let Some(ratio) = zram.compression_ratio() {
                assert!(ratio.is_finite() && ratio >= 0.0);
            }
        }

        let open = collector.poll(true);
        assert!(open.top_processes.len() <= TOP_PROCESS_LIMIT);
        assert_ne!(open.top_processes, Vec::new());
        for pair in open.top_processes.windows(2) {
            assert!(pair[0].rss_kib >= pair[1].rss_kib);
        }
    }
}

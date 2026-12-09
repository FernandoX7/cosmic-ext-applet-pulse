// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Persistent-FD zero-allocation Hot-Tier reader (`pread64`) and Warm-Tier open-on-demand
//! sysfs/procfs helpers with allocation-free ASCII byte parsers.
//!
//! # Bus-Tier Contract
//! - **Hot Tier** (`/proc/stat`, `/proc/meminfo`, `/proc/diskstats`, `/proc/net/dev`,
//!   `coretemp/temp1_input`, `zram0/mm_stat`, `BAT0/*`): use [`PersistentFile`] which holds
//!   an [`OwnedFd`] and reads directly from offset `0` via `rustix::io::pread` into a
//!   caller-owned stack buffer (e.g. `[u8; 8192]`) with zero per-tick allocations and zero
//!   `open`/`close`/`lseek` syscall churn.
//! - **Warm Tier** (`spd5118`, `nvme`, `iwlwifi_1`, `acpi_fan`, `/proc/mounts`): NEVER hold
//!   persistent FDs on slow or removable bus nodes! Use [`read_file_into`], [`read_sysfs_u64`],
//!   [`read_sysfs_i64`], or [`read_sysfs_trimmed`] to open, read, and close cleanly on demand.

use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};

use rustix::fs::{CWD, Mode, OFlags, openat};
use rustix::io::{Errno, pread};

/// Recommended stack buffer size (8 KiB) for Hot-Tier `/proc` and `/sys` reads.
pub const DEFAULT_STACK_BUF_SIZE: usize = 8192;

/// Maximum growth cap (4 MiB) for [`PersistentFile::read_all_into`] and [`read_file_all_into`]
/// to prevent unbounded allocation if pointed at an unexpected file.
const MAX_DYNAMIC_READ_BYTES: usize = 4 * 1024 * 1024;

/// Persistent read-only Linux file descriptor for zero-allocation Hot-Tier polling.
///
/// Reads from offset `0` using direct `pread64` syscalls (`rustix::io::pread`). On Linux
/// `seq_file` (`/proc/*`) and `kernfs` (`/sys/*`), `pread` at offset `0` forces fresh kernel
/// generation on every tick without closing or seeking the descriptor.
///
/// Automatically drops and reopens the descriptor on hotplug / stale-FD errors
/// (`ENODEV`, `EIO`, `ESTALE`, `EBADF`, `ENOENT`, `ENXIO`).
#[derive(Debug)]
pub struct PersistentFile {
    path: PathBuf,
    fd: Option<OwnedFd>,
}

impl PersistentFile {
    /// Opens `path` eagerly in read-only `O_CLOEXEC` mode.
    pub fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let fd = open_readonly(&path)?;
        Ok(Self { path, fd: Some(fd) })
    }

    /// Creates a lazy handle that opens `path` on the first read attempt.
    ///
    /// Useful for files that may not exist at startup or may reappear after hotplug/suspend.
    pub fn new_lazy(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            fd: None,
        }
    }

    /// Returns the path associated with this persistent descriptor.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns `true` if an open file descriptor is currently held.
    pub const fn is_open(&self) -> bool {
        self.fd.is_some()
    }

    /// Explicitly closes the underlying file descriptor, if open.
    pub fn close(&mut self) {
        self.fd = None;
    }

    /// Reads the entire file from offset `0` into caller-supplied `buf` with zero heap allocations.
    ///
    /// Loops `pread64` across page boundaries (essential for multi-page `seq_file`s such as
    /// `/proc/stat` on 24+ core hosts) until EOF or `buf` is filled.
    ///
    /// If `pread` returns a recoverable hotplug/stale-FD error (`ENODEV`, `EIO`, `ESTALE`,
    /// `EBADF`, `ENOENT`, `ENXIO`), the descriptor is reopened once and the read is retried.
    pub fn read_into<'a>(&mut self, buf: &'a mut [u8]) -> io::Result<&'a [u8]> {
        self.read_slice_with_retry(buf, |fd, dst| pread_all_into_slice(fd, dst))
    }

    /// Reads a single-record sysfs or tiny procfs attribute from offset `0` in one `pread64`
    /// syscall (omitting the second EOF-probing `pread64`), with automatic reopen on
    /// hotplug/stale-FD errors (`ENODEV`, `EIO`, `ESTALE`, `EBADF`, `ENOENT`, `ENXIO`).
    ///
    /// Use this for small kernel attributes guaranteed to fit in `buf` (`temp*_input`,
    /// `runtime_status`, `operstate`, `carrier`, `BAT0/*`, `/proc/loadavg`). For multi-page
    /// files (`/proc/stat`, `/proc/diskstats`, `/proc/net/dev`), use [`Self::read_into`] or
    /// [`Self::read_all_into`].
    pub fn read_single_into<'a>(&mut self, buf: &'a mut [u8]) -> io::Result<&'a [u8]> {
        self.read_slice_with_retry(buf, |fd, dst| pread_once_into_slice(fd, dst))
    }

    fn read_slice_with_retry<'a, F>(
        &mut self,
        buf: &'a mut [u8],
        mut read_fn: F,
    ) -> io::Result<&'a [u8]>
    where
        F: FnMut(&OwnedFd, &mut [u8]) -> Result<usize, Errno>,
    {
        if self.fd.is_none() {
            self.fd = Some(open_readonly(&self.path)?);
        }

        let first_attempt = {
            let fd = self
                .fd
                .as_ref()
                .expect("descriptor initialized immediately above");
            read_fn(fd, buf)
        };

        match first_attempt {
            Ok(n) => Ok(&buf[..n]),
            Err(err) if is_reopenable_errno(err) => {
                // Drop stale descriptor and retry once after reopening.
                self.fd = None;
                let fresh = open_readonly(&self.path)?;
                let retry = read_fn(&fresh, buf);
                match retry {
                    Ok(n) => {
                        self.fd = Some(fresh);
                        Ok(&buf[..n])
                    }
                    Err(retry_err) => Err(io::Error::from(retry_err)),
                }
            }
            Err(err) => Err(io::Error::from(err)),
        }
    }

    /// Reads the entire file from offset `0` into a caller-reused `Vec<u8>`.
    ///
    /// Performs zero allocations in steady state once `buf`'s capacity covers the file size,
    /// while automatically growing (up to 4 MiB) if a large `/proc` file (such as `/proc/stat`
    /// on 128+ core servers) exceeds initial capacity.
    pub fn read_all_into<'a>(&mut self, buf: &'a mut Vec<u8>) -> io::Result<&'a [u8]> {
        if buf.capacity() < DEFAULT_STACK_BUF_SIZE {
            buf.reserve(DEFAULT_STACK_BUF_SIZE - buf.len());
        }
        if self.fd.is_none() {
            self.fd = Some(open_readonly(&self.path)?);
        }

        let first_attempt = {
            let fd = self
                .fd
                .as_ref()
                .expect("descriptor initialized immediately above");
            pread_all_into_vec(fd, buf)
        };

        match first_attempt {
            Ok(n) => Ok(&buf[..n]),
            Err(err) if is_reopenable_errno(err) => {
                self.fd = None;
                let fresh = open_readonly(&self.path)?;
                let retry = pread_all_into_vec(&fresh, buf);
                match retry {
                    Ok(n) => {
                        self.fd = Some(fresh);
                        Ok(&buf[..n])
                    }
                    Err(retry_err) => Err(io::Error::from(retry_err)),
                }
            }
            Err(err) => Err(io::Error::from(err)),
        }
    }
}

/// Opens `path`, reads from offset `0` into caller-supplied `buf` via `pread64`, and immediately
/// closes the file descriptor.
///
/// Use this for Warm-Tier sysfs nodes (`spd5118`, `nvme`, `iwlwifi_1`, `acpi_fan`) where
/// persistent FDs must NEVER be held.
pub fn read_file_into(path: impl AsRef<Path>, buf: &mut [u8]) -> io::Result<&[u8]> {
    let fd = open_readonly(path.as_ref())?;
    let n = pread_all_into_slice(&fd, buf).map_err(io::Error::from)?;
    Ok(&buf[..n])
}

/// Opens `path`, reads all bytes into a caller-reused `Vec<u8>` via `pread64`, and closes
/// immediately. Suitable for Warm-Tier variable-length files like `/proc/mounts`.
pub fn read_file_all_into(path: impl AsRef<Path>, buf: &mut Vec<u8>) -> io::Result<&[u8]> {
    if buf.capacity() < DEFAULT_STACK_BUF_SIZE {
        buf.reserve(DEFAULT_STACK_BUF_SIZE - buf.len());
    }
    let fd = open_readonly(path.as_ref())?;
    let n = pread_all_into_vec(&fd, buf).map_err(io::Error::from)?;
    Ok(&buf[..n])
}

/// Open-on-demand helper reading a single unsigned integer from a sysfs/procfs file using a
/// 64-byte stack buffer (zero heap allocations).
pub fn read_sysfs_u64(path: impl AsRef<Path>) -> Option<u64> {
    let mut buf = [0_u8; 64];
    let bytes = read_file_into(path, &mut buf).ok()?;
    parse_u64_ascii(bytes)
}

/// Open-on-demand helper reading a single signed integer from a sysfs/procfs file using a
/// 64-byte stack buffer (zero heap allocations).
pub fn read_sysfs_i64(path: impl AsRef<Path>) -> Option<i64> {
    let mut buf = [0_u8; 64];
    let bytes = read_file_into(path, &mut buf).ok()?;
    parse_i64_ascii(bytes)
}

/// Open-on-demand helper reading a trimmed UTF-8 string into a caller-supplied stack buffer.
pub fn read_sysfs_trimmed(path: impl AsRef<Path>, buf: &mut [u8]) -> Option<&str> {
    let bytes = read_file_into(path, buf).ok()?;
    let trimmed = trim_ascii(bytes);
    std::str::from_utf8(trimmed).ok()
}

fn open_readonly(path: &Path) -> io::Result<OwnedFd> {
    openat(CWD, path, OFlags::RDONLY | OFlags::CLOEXEC, Mode::empty()).map_err(io::Error::from)
}

const fn is_reopenable_errno(err: Errno) -> bool {
    matches!(
        err,
        Errno::NODEV | Errno::IO | Errno::STALE | Errno::BADF | Errno::NOENT | Errno::NXIO
    )
}

fn pread_once_into_slice(fd: impl AsFd, buf: &mut [u8]) -> Result<usize, Errno> {
    loop {
        match pread(&fd, &mut *buf, 0) {
            Ok(n) => return Ok(n),
            Err(Errno::INTR) => {}
            Err(err) => return Err(err),
        }
    }
}

fn pread_all_into_slice(fd: impl AsFd, buf: &mut [u8]) -> Result<usize, Errno> {
    let mut total = 0_usize;
    while total < buf.len() {
        let offset = u64::try_from(total).unwrap_or(u64::MAX);
        match pread(&fd, &mut buf[total..], offset) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(Errno::INTR) => {}
            Err(err) => return Err(err),
        }
    }
    Ok(total)
}

fn pread_all_into_vec(fd: impl AsFd, buf: &mut Vec<u8>) -> Result<usize, Errno> {
    buf.clear();
    let initial_cap = buf.capacity().max(DEFAULT_STACK_BUF_SIZE);
    buf.resize(initial_cap, 0);

    let mut total = 0_usize;
    loop {
        if total == buf.len() {
            if buf.len() >= MAX_DYNAMIC_READ_BYTES {
                break;
            }
            let next_len = (buf.len() * 2).min(MAX_DYNAMIC_READ_BYTES);
            buf.resize(next_len, 0);
        }
        let offset = u64::try_from(total).unwrap_or(u64::MAX);
        match pread(&fd, &mut buf[total..], offset) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(Errno::INTR) => {}
            Err(err) => {
                buf.clear();
                return Err(err);
            }
        }
    }
    buf.truncate(total);
    Ok(total)
}

// ============================================================================
// Zero-Allocation ASCII Byte Parsers & Slice Helpers
// ============================================================================

/// Trims leading and trailing ASCII whitespace (`' '`, `'\t'`, `'\n'`, `'\r'`, `'\x0c'`, `'\x0b'`).
pub fn trim_ascii(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let rest = &bytes[start..];
    let end = rest
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map_or(0, |idx| idx + 1);
    &rest[..end]
}

/// Strips `prefix` from `bytes` if present.
pub fn strip_prefix_bytes<'a>(bytes: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    bytes.strip_prefix(prefix)
}

/// Parses an unsigned base-10 `u64` directly from ASCII bytes (trimming surrounding whitespace).
///
/// Returns `None` on empty input, non-digit bytes, or arithmetic overflow.
pub fn parse_u64_ascii(bytes: &[u8]) -> Option<u64> {
    let trimmed = trim_ascii(bytes);
    if trimmed.is_empty() {
        return None;
    }
    let mut acc: u64 = 0;
    for &b in trimmed {
        if !b.is_ascii_digit() {
            return None;
        }
        acc = acc.checked_mul(10)?.checked_add(u64::from(b - b'0'))?;
    }
    Some(acc)
}

/// Parses a signed base-10 `i64` directly from ASCII bytes (trimming surrounding whitespace).
///
/// Correctly handles optional `'+'` / `'-'` signs and `i64::MIN` without overflow.
pub fn parse_i64_ascii(bytes: &[u8]) -> Option<i64> {
    let trimmed = trim_ascii(bytes);
    if trimmed.is_empty() {
        return None;
    }
    let (negative, digits) = match trimmed[0] {
        b'-' => (true, &trimmed[1..]),
        b'+' => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    if digits.is_empty() {
        return None;
    }

    let mut mag: u64 = 0;
    for &b in digits {
        if !b.is_ascii_digit() {
            return None;
        }
        mag = mag.checked_mul(10)?.checked_add(u64::from(b - b'0'))?;
    }

    if negative {
        let min_mag = i64::MIN.unsigned_abs();
        if mag > min_mag {
            return None;
        }
        if mag == min_mag {
            return Some(i64::MIN);
        }
        let signed = i64::try_from(mag).ok()?;
        Some(-signed)
    } else {
        i64::try_from(mag).ok()
    }
}

/// Parses a hexadecimal `u64` from ASCII bytes with optional `0x` / `0X` prefix
/// (ideal for sysfs PCI IDs such as `"0x10de\n"` or `"0x8086"`).
pub fn parse_hex_u64_ascii(bytes: &[u8]) -> Option<u64> {
    let trimmed = trim_ascii(bytes);
    let hex = trimmed
        .strip_prefix(b"0x")
        .or_else(|| trimmed.strip_prefix(b"0X"))
        .unwrap_or(trimmed);
    if hex.is_empty() {
        return None;
    }

    let mut acc: u64 = 0;
    for &b in hex {
        let digit = match b {
            b'0'..=b'9' => u64::from(b - b'0'),
            b'a'..=b'f' => u64::from(b - b'a' + 10),
            b'A'..=b'F' => u64::from(b - b'A' + 10),
            _ => return None,
        };
        acc = acc.checked_mul(16)?.checked_add(digit)?;
    }
    Some(acc)
}

/// Parses a decimal floating-point number (`[+-]?digits[.digits]?`) directly from ASCII bytes
/// with zero heap allocations.
pub fn parse_f32_ascii(bytes: &[u8]) -> Option<f32> {
    let trimmed = trim_ascii(bytes);
    if trimmed.is_empty() {
        return None;
    }

    let (negative, rest) = match trimmed[0] {
        b'-' => (true, &trimmed[1..]),
        b'+' => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    if rest.is_empty() {
        return None;
    }

    let mut int_part: f64 = 0.0;
    let mut frac_part: f64 = 0.0;
    let mut frac_scale: f64 = 1.0;
    let mut seen_dot = false;
    let mut seen_digit = false;

    for &b in rest {
        match b {
            b'0'..=b'9' => {
                seen_digit = true;
                let d = f64::from(b - b'0');
                if seen_dot {
                    frac_scale *= 10.0;
                    frac_part += d / frac_scale;
                } else {
                    int_part = int_part * 10.0 + d;
                }
            }
            b'.' if !seen_dot => {
                seen_dot = true;
            }
            _ => return None,
        }
    }

    if !seen_digit {
        return None;
    }

    let val = int_part + frac_part;
    let signed = if negative { -val } else { val };
    #[allow(clippy::cast_possible_truncation)]
    let narrowed = signed as f32;
    if !narrowed.is_finite() {
        return None;
    }
    Some(narrowed)
}

/// Parses Linux sysfs millidegrees Celsius ASCII bytes (e.g. `b"45250\n"`) into degrees Celsius.
pub fn parse_millidegrees_bytes(bytes: &[u8]) -> Option<f32> {
    let milli = parse_i64_ascii(bytes)?;
    #[allow(clippy::cast_precision_loss)]
    Some(milli as f32 / 1_000.0)
}

/// Splits `bytes` into lines on `'\n'`, stripping any trailing `'\r'` and omitting an empty
/// trailing slice after a final newline.
pub fn split_lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    let trimmed_end = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let is_empty = bytes.is_empty();
    trimmed_end
        .split(|&b| b == b'\n')
        .filter(move |_| !is_empty)
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
}

/// Yields non-empty ASCII whitespace-delimited tokens from `bytes` without allocating.
pub fn split_ascii_whitespace(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes
        .split(u8::is_ascii_whitespace)
        .filter(|tok| !tok.is_empty())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use super::*;

    #[test]
    fn persistent_file_reads_updated_content_from_offset_zero() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("metric");
        fs::write(&path, b"42000\n").expect("write initial");

        let mut pf = PersistentFile::open(&path).expect("open persistent");
        assert!(pf.is_open());

        let mut buf = [0_u8; 64];
        let first = pf.read_into(&mut buf).expect("first read");
        assert_eq!(parse_u64_ascii(first), Some(42_000));

        // Overwrite in place (truncate + write) and ensure offset-0 pread sees new value.
        let mut f = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&path)
            .expect("open write");
        f.write_all(b"51500\n").expect("write updated");
        f.flush().expect("flush");

        let second = pf.read_into(&mut buf).expect("second read");
        assert_eq!(parse_u64_ascii(second), Some(51_500));

        let single = pf.read_single_into(&mut buf).expect("single-shot read");
        assert_eq!(parse_u64_ascii(single), Some(51_500));
    }

    #[test]
    fn persistent_file_reads_multipage_file_completely() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("large_stat");
        let payload: Vec<u8> = (0_u8..=255).cycle().take(7_000).collect();
        fs::write(&path, &payload).expect("write multipage");

        let mut pf = PersistentFile::open(&path).expect("open");
        let mut stack_buf = [0_u8; DEFAULT_STACK_BUF_SIZE];
        let read = pf.read_into(&mut stack_buf).expect("pread multipage");
        assert_eq!(read.len(), 7_000);
        assert_eq!(read, payload.as_slice());

        // Also test dynamic growth beyond DEFAULT_STACK_BUF_SIZE.
        let huge: Vec<u8> = b"cpu0 1 2 3 4\n".repeat(1_000);
        fs::write(&path, &huge).expect("write huge");
        let mut vec_buf = Vec::with_capacity(DEFAULT_STACK_BUF_SIZE);
        let read_huge = pf.read_all_into(&mut vec_buf).expect("read_all_into");
        assert_eq!(read_huge.len(), huge.len());
        assert_eq!(read_huge, huge.as_slice());

        // Steady-state second read should not reallocate vec_buf.
        let cap_before = vec_buf.capacity();
        let ptr_before = vec_buf.as_ptr();
        let read_again = pf.read_all_into(&mut vec_buf).expect("second read_all");
        assert_eq!(read_again.len(), huge.len());
        assert_eq!(vec_buf.capacity(), cap_before);
        assert_eq!(vec_buf.as_ptr(), ptr_before);
    }

    #[test]
    fn persistent_file_lazy_open_and_close_recovery() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("hotplug_sensor");

        let mut pf = PersistentFile::new_lazy(&path);
        assert!(!pf.is_open());

        let mut buf = [0_u8; 64];
        assert!(pf.read_into(&mut buf).is_err());
        assert!(!pf.is_open());

        // Sensor appears after hotplug.
        fs::write(&path, b"44000\n").expect("create sensor");
        let bytes = pf.read_into(&mut buf).expect("lazy open succeeds");
        assert!(pf.is_open());
        assert_eq!(parse_millidegrees_bytes(bytes), Some(44.0));

        // Explicit close and transparent reopen on next tick.
        pf.close();
        assert!(!pf.is_open());
        let bytes2 = pf.read_into(&mut buf).expect("reopen succeeds");
        assert!(pf.is_open());
        assert_eq!(parse_millidegrees_bytes(bytes2), Some(44.0));
    }

    #[test]
    fn open_on_demand_warm_tier_helpers_work() {
        let dir = tempfile::tempdir().expect("tempdir");
        let u_path = dir.path().join("temp1_input");
        let neg_path = dir.path().join("speed");
        let str_path = dir.path().join("name");

        fs::write(&u_path, b"46250\n").expect("write");
        fs::write(&neg_path, b"-1\n").expect("write");
        fs::write(&str_path, b"  spd5118 \n").expect("write");

        assert_eq!(read_sysfs_u64(&u_path), Some(46_250));
        assert_eq!(read_sysfs_i64(&neg_path), Some(-1));

        let mut buf = [0_u8; 32];
        assert_eq!(read_sysfs_trimmed(&str_path, &mut buf), Some("spd5118"));
    }

    #[test]
    fn reads_live_proc_meminfo_and_stat_with_persistent_fd() {
        let mut mem_pf = PersistentFile::open("/proc/meminfo").expect("open /proc/meminfo");
        let mut buf = [0_u8; DEFAULT_STACK_BUF_SIZE];
        let mem_bytes = mem_pf.read_into(&mut buf).expect("pread /proc/meminfo");
        assert!(mem_bytes.starts_with(b"MemTotal:"));

        let mut stat_pf = PersistentFile::open("/proc/stat").expect("open /proc/stat");
        let mut stat_vec = Vec::with_capacity(DEFAULT_STACK_BUF_SIZE);
        let stat_bytes = stat_pf
            .read_all_into(&mut stat_vec)
            .expect("pread /proc/stat");
        assert!(stat_bytes.starts_with(b"cpu "));
    }

    #[test]
    fn zero_alloc_ascii_parsers_cover_edge_cases() {
        assert_eq!(parse_u64_ascii(b"  197268452 \n"), Some(197_268_452));
        assert_eq!(parse_u64_ascii(b"0"), Some(0));
        assert_eq!(parse_u64_ascii(b"18446744073709551615"), Some(u64::MAX));
        assert_eq!(parse_u64_ascii(b"18446744073709551616"), None);
        assert_eq!(parse_u64_ascii(b"-5"), None);
        assert_eq!(parse_u64_ascii(b""), None);
        assert_eq!(parse_u64_ascii(b"12a"), None);

        assert_eq!(parse_i64_ascii(b"-1\n"), Some(-1));
        assert_eq!(parse_i64_ascii(b"+42"), Some(42));
        assert_eq!(parse_i64_ascii(b"-9223372036854775808"), Some(i64::MIN));
        assert_eq!(parse_i64_ascii(b"-9223372036854775809"), None);
        assert_eq!(parse_i64_ascii(b"9223372036854775807"), Some(i64::MAX));
        assert_eq!(parse_i64_ascii(b"9223372036854775808"), None);
        assert_eq!(parse_i64_ascii(b"-"), None);

        assert_eq!(parse_hex_u64_ascii(b"0x10de\n"), Some(0x10de));
        assert_eq!(parse_hex_u64_ascii(b"0X8086"), Some(0x8086));
        assert_eq!(parse_hex_u64_ascii(b"2c58"), Some(0x2c58));
        assert_eq!(parse_hex_u64_ascii(b"0x"), None);
        assert_eq!(parse_hex_u64_ascii(b"0xzz"), None);

        let f = parse_f32_ascii(b" 1.24 \n").expect("valid float");
        assert!((f - 1.24).abs() < 1e-5);
        let neg_f = parse_f32_ascii(b"-58.5").expect("negative float");
        assert!((neg_f + 58.5).abs() < 1e-5);
        assert_eq!(parse_f32_ascii(b"42"), Some(42.0));
        assert_eq!(parse_f32_ascii(b"."), None);
        assert_eq!(parse_f32_ascii(b"1.2.3"), None);
        assert_eq!(parse_f32_ascii(b"abc"), None);
        // Values exceeding f32::MAX (~3.4e38) must return None rather than Some(inf).
        let huge_pos = "9".repeat(50);
        let huge_neg = format!("-{huge_pos}");
        assert_eq!(parse_f32_ascii(huge_pos.as_bytes()), None);
        assert_eq!(parse_f32_ascii(huge_neg.as_bytes()), None);

        let lines: Vec<&[u8]> = split_lines(b"a\r\nb\nc\n").collect();
        assert_eq!(lines, vec![&b"a"[..], &b"b"[..], &b"c"[..]]);
        assert_eq!(split_lines(b"").count(), 0);

        let toks: Vec<&[u8]> = split_ascii_whitespace(b"  cpu   10\t20\n").collect();
        assert_eq!(toks, vec![&b"cpu"[..], &b"10"[..], &b"20"[..]]);
    }

    #[test]
    fn reopenable_errno_classification_and_auto_reopen_on_replaced_inode() {
        for err in [
            Errno::NODEV,
            Errno::IO,
            Errno::STALE,
            Errno::BADF,
            Errno::NOENT,
            Errno::NXIO,
        ] {
            assert!(is_reopenable_errno(err), "{err:?} should trigger reopen");
        }
        for err in [Errno::ACCESS, Errno::PERM, Errno::INVAL, Errno::INTR] {
            assert!(!is_reopenable_errno(err), "{err:?} should not reopen");
        }

        // Open v1, replace inode at same path with v2, and simulate ENODEV on the stale FD:
        // auto-reopen must drop the old inode FD, open v2 via openat, and pread v2 contents.
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("temp1_input");
        fs::write(&path, b"41000\n").expect("write v1");

        let mut pf = PersistentFile::open(&path).expect("open v1");
        let mut buf = [0_u8; 64];
        assert_eq!(
            parse_u64_ascii(pf.read_into(&mut buf).expect("read v1")),
            Some(41_000)
        );

        let replacement = dir.path().join("temp1_input.new");
        fs::write(&replacement, b"52000\n").expect("write v2");
        fs::rename(&replacement, &path).expect("atomic replace inode");

        // Without reopen, the old FD still points at the unlinked v1 inode.
        assert_eq!(
            parse_u64_ascii(pf.read_into(&mut buf).expect("old inode still readable")),
            Some(41_000)
        );

        // Simulate hotplug ENODEV on the first attempt -> triggers real reopen + pread of v2.
        let mut attempts = 0_u8;
        let recovered = pf
            .read_slice_with_retry(&mut buf, |fd, dst| {
                attempts += 1;
                if attempts == 1 {
                    Err(Errno::NODEV)
                } else {
                    pread_all_into_slice(fd, dst)
                }
            })
            .expect("reopen should recover and read replaced inode");
        assert_eq!(attempts, 2);
        assert!(pf.is_open());
        assert_eq!(parse_u64_ascii(recovered), Some(52_000));

        // Non-reopenable errno must NOT retry or drop the open descriptor.
        let mut non_retry_attempts = 0_u8;
        let err = pf
            .read_slice_with_retry(&mut buf, |_fd, _dst| {
                non_retry_attempts += 1;
                Err(Errno::ACCESS)
            })
            .expect_err("EACCES must fail without retry");
        assert_eq!(non_retry_attempts, 1);
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        assert!(pf.is_open());
    }
}

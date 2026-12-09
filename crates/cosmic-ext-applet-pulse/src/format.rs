// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Zero-allocation stack string buffers and tabular panel formatters for Pulse.
//!
//! Every top-bar readout formats directly into a fixed-capacity UTF-8 stack
//! buffer ([`FixedStr`]) so steady-state polling and `PanelRenderKey` diffing
//! incur zero heap allocations and stay strictly within the worst-case widths
//! reserved by [`pulse_config::estimate_slot_width_px`].

use std::fmt::{self, Write as _};
use std::ops::Deref;

use pulse_config::{MAX_DECIMAL_PLACES, NetUnit, SizeStandard, TempUnit};
use pulse_telemetry::SensorKind;

/// Standard fixed-capacity UTF-8 stack string for compact top-bar segments.
pub(crate) type PanelStr = FixedStr<32>;

/// Fixed-capacity UTF-8 stack string for accessible pill screen-reader summaries.
pub(crate) type A11yStr = FixedStr<64>;

/// Copyable, zero-allocation fixed-capacity UTF-8 string stored entirely on the stack.
///
/// Writes that would exceed `N` bytes truncate cleanly at the last valid UTF-8
/// character boundary without panicking.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct FixedStr<const N: usize> {
    buf: [u8; N],
    len: u8,
}

impl<const N: usize> Default for FixedStr<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> FixedStr<N> {
    /// Creates an empty stack string.
    pub(crate) const fn new() -> Self {
        const { assert!(N <= u8::MAX as usize, "FixedStr capacity must fit in u8") };
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    /// Creates a stack string from `s`, truncating safely on a UTF-8 char boundary if needed.
    pub(crate) fn from_str_trunc(s: &str) -> Self {
        let mut out = Self::new();
        let _ = out.write_str(s);
        out
    }

    /// Returns the string slice contents.
    pub(crate) fn as_str(&self) -> &str {
        // SAFETY/INVARIANT: `push_str` only appends valid UTF-8 slices at char boundaries.
        std::str::from_utf8(&self.buf[..usize::from(self.len)]).unwrap_or("")
    }

    /// Returns `true` when the string has length zero.
    #[allow(dead_code)]
    pub(crate) const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the current byte length.
    #[allow(dead_code)]
    pub(crate) const fn len(&self) -> usize {
        self.len as usize
    }

    /// Appends as many complete UTF-8 characters from `s` as fit in the remaining capacity.
    pub(crate) fn push_str_trunc(&mut self, s: &str) {
        let used = usize::from(self.len);
        let avail = N.saturating_sub(used);
        if avail == 0 || s.is_empty() {
            return;
        }
        let copy_len = if s.len() <= avail {
            s.len()
        } else {
            let mut end = avail;
            while end > 0 && !s.is_char_boundary(end) {
                end -= 1;
            }
            end
        };
        if copy_len > 0 {
            self.buf[used..used + copy_len].copy_from_slice(&s.as_bytes()[..copy_len]);
            #[allow(clippy::cast_possible_truncation)]
            {
                self.len = (used + copy_len) as u8;
            }
        }
    }
}

impl<const N: usize> Deref for FixedStr<N> {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl<const N: usize> fmt::Write for FixedStr<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push_str_trunc(s);
        Ok(())
    }
}

impl<const N: usize> fmt::Display for FixedStr<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<const N: usize> fmt::Debug for FixedStr<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

/// Canonicalizes `-0.0` to `0.0` and clamps precision to `[0, MAX_DECIMAL_PLACES]`.
fn clean_f32(val: f32) -> f32 {
    if val == 0.0 { 0.0 } else { val }
}

fn clamp_prec(decimal_places: u8) -> usize {
    usize::from(decimal_places.min(MAX_DECIMAL_PLACES))
}

/// Formats a percentage value (e.g. `"42%"`, `"42.5%"`, `"--%"`).
pub(crate) fn fmt_percent(pct: Option<f32>, decimal_places: u8) -> PanelStr {
    let mut out = PanelStr::new();
    match pct.filter(|v| v.is_finite()) {
        Some(v) => {
            let clamped = clean_f32(v.clamp(0.0, 100.0));
            let prec = clamp_prec(decimal_places);
            let _ = write!(out, "{clamped:.prec$}%");
        }
        None => {
            out.push_str_trunc("--%");
        }
    }
    out
}

/// Formats a Celsius temperature into compact panel notation (e.g. `"52°C"`, `"126°F"`, `"--°C"`).
pub(crate) fn fmt_temp(celsius: Option<f32>, unit: TempUnit, decimal_places: u8) -> PanelStr {
    let mut out = PanelStr::new();
    let sym = unit.symbol();
    match celsius.filter(|v| v.is_finite()) {
        Some(c) => {
            let converted = unit.convert_celsius(c);
            if converted.is_finite() {
                let val = clean_f32(converted);
                let prec = clamp_prec(decimal_places);
                let _ = write!(out, "{val:.prec$}{sym}");
            } else {
                let _ = write!(out, "--{sym}");
            }
        }
        None => {
            let _ = write!(out, "--{sym}");
        }
    }
    out
}

/// Formats a CPU clock frequency in MHz into compact <= 6-char notation (`"4.2GHz"`, `"850MHz"`).
pub(crate) fn fmt_cpu_freq_mhz(mhz: Option<f32>) -> PanelStr {
    let mut out = PanelStr::new();
    match mhz.filter(|v| v.is_finite() && *v >= 0.0) {
        Some(m) if m >= 999.5 => {
            let ghz = m / 1_000.0;
            let _ = write!(out, "{ghz:.1}GHz");
        }
        Some(m) => {
            let _ = write!(out, "{m:.0}MHz");
        }
        None => {
            out.push_str_trunc("--MHz");
        }
    }
    out
}

/// Formats a GPU clock frequency in MHz into ultra-compact 5-char notation (`"2.4G"`, `"850M"`).
pub(crate) fn fmt_gpu_freq_mhz(mhz: Option<u32>) -> PanelStr {
    let mut out = PanelStr::new();
    match mhz {
        Some(m) if m >= 1_000 => {
            #[allow(clippy::cast_precision_loss)]
            let ghz = m as f32 / 1_000.0;
            let _ = write!(out, "{ghz:.1}G");
        }
        Some(m) => {
            let _ = write!(out, "{m}M");
        }
        None => {
            out.push_str_trunc("--M");
        }
    }
    out
}

/// Formats the 1-minute load average into <= 5 chars (`"0.42"`, `"12.3"`, `"123.4"`).
pub(crate) fn fmt_load_avg(one: Option<f32>) -> PanelStr {
    let mut out = PanelStr::new();
    match one.filter(|v| v.is_finite() && *v >= 0.0) {
        Some(v) if v >= 100.0 => {
            let _ = write!(out, "{v:.0}");
        }
        Some(v) if v >= 10.0 => {
            let _ = write!(out, "{v:.1}");
        }
        Some(v) => {
            let _ = write!(out, "{v:.2}");
        }
        None => {
            out.push_str_trunc("--.--");
        }
    }
    out
}

/// Formats a power reading in Watts (`"14W"`, `"14.2W"`, `"--W"`).
pub(crate) fn fmt_watts(watts: Option<f32>, decimal_places: u8) -> PanelStr {
    let mut out = PanelStr::new();
    match watts.filter(|v| v.is_finite() && *v >= 0.0) {
        Some(w) => {
            let prec = clamp_prec(decimal_places);
            let _ = write!(out, "{w:.prec$}W");
        }
        None => {
            out.push_str_trunc("--W");
        }
    }
    out
}

/// Scales `value` across units of `base`, promoting cleanly before rounding would
/// cross `1000.0` (4 integer digits) so compact panel readouts stay strictly within
/// `pulse_config::estimate_slot_width_px`'s 3-digit worst-case slot reservation.
fn scale_compact_units(
    mut value: f64,
    base: f64,
    unit_count: usize,
    decimal_places: u8,
) -> (f64, usize) {
    let mut idx = 0_usize;
    while value >= base && idx + 1 < unit_count {
        value /= base;
        idx += 1;
    }

    let prec = if idx == 0 {
        0
    } else {
        clamp_prec(decimal_places)
    };
    let rounding_factor = match prec {
        0 => 1.0_f64,
        1 => 10.0_f64,
        _ => 100.0_f64,
    };
    let rounded = (value * rounding_factor).round() / rounding_factor;
    if idx + 1 < unit_count && (rounded >= base || rounded >= 1_000.0) {
        value /= base;
        idx += 1;
    }

    (value, idx)
}

/// Formats a byte count cleanly without inner spaces for compact panel pills (`"17.3GiB"`).
pub(crate) fn fmt_bytes_compact(
    bytes: u64,
    size_standard: SizeStandard,
    decimal_places: u8,
) -> PanelStr {
    let mut out = PanelStr::new();
    #[allow(clippy::cast_precision_loss)]
    let raw = bytes as f64;
    let units = size_standard.byte_units();
    let (value, idx) = scale_compact_units(raw, size_standard.base(), units.len(), decimal_places);

    if idx == 0 {
        let _ = write!(out, "{bytes}B");
    } else {
        let prec = clamp_prec(decimal_places);
        let _ = write!(out, "{value:.prec$}{}", units[idx]);
    }
    out
}

/// Formats `used / total` byte quantities sharing the total's unit (`"17/32GiB"` / `"17.3/32GiB"`).
pub(crate) fn fmt_used_of_total(
    used_bytes: u64,
    total_bytes: u64,
    size_standard: SizeStandard,
    decimal_places: u8,
) -> PanelStr {
    let mut out = PanelStr::new();
    if total_bytes == 0 {
        out.push_str_trunc("--/--");
        return out;
    }

    let base = size_standard.base();
    let units = size_standard.byte_units();
    #[allow(clippy::cast_precision_loss)]
    let mut total = total_bytes as f64;
    #[allow(clippy::cast_precision_loss)]
    let mut used = used_bytes as f64;
    let mut idx = 0_usize;

    while total >= base && idx + 1 < units.len() {
        total /= base;
        used /= base;
        idx += 1;
    }

    if idx == 0 {
        let _ = write!(out, "{used_bytes}/{total_bytes}B");
    } else {
        let prec = clamp_prec(decimal_places);
        let _ = write!(out, "{used:.prec$}/{total:.0}{}", units[idx]);
    }
    out
}

/// Formats ultra-compact swap usage strictly within <= 6 chars (`"S:1.2G"`, `"S:512M"`, `"S:0B"`).
pub(crate) fn fmt_swap_compact(used_kib: u64, size_standard: SizeStandard) -> PanelStr {
    const UNITS: [&str; 5] = ["B", "K", "M", "G", "T"];
    let mut out = PanelStr::new();
    let bytes = used_kib.saturating_mul(1024);
    if bytes == 0 {
        out.push_str_trunc("S:0B");
        return out;
    }

    #[allow(clippy::cast_precision_loss)]
    let raw = bytes as f64;
    let base = size_standard.base();
    let mut value = raw;
    let mut idx = 0_usize;
    while value >= base && idx + 1 < UNITS.len() {
        value /= base;
        idx += 1;
    }

    if idx > 0 {
        let prec = usize::from(value < 9.95);
        let round_lim = if prec == 0 { 999.5 } else { base };
        if idx + 1 < UNITS.len() && value >= round_lim {
            value /= base;
            idx += 1;
        }
        let final_prec = usize::from(value < 9.95);
        let _ = write!(out, "S:{value:.final_prec$}{}", UNITS[idx]);
    } else {
        let _ = write!(out, "S:{bytes}B");
    }
    out
}

/// Formats ZRAM compression ratio strictly within <= 5 chars (`"z3.4x"`, `"z69x"`, `"z--x"`).
pub(crate) fn fmt_zram_ratio(ratio: Option<f32>) -> PanelStr {
    let mut out = PanelStr::new();
    match ratio.filter(|v| v.is_finite() && *v > 0.0) {
        Some(r) if r >= 99.5 => {
            out.push_str_trunc("z99+x");
        }
        Some(r) if r >= 9.95 => {
            let _ = write!(out, "z{r:.0}x");
        }
        Some(r) => {
            let _ = write!(out, "z{r:.1}x");
        }
        None => {
            out.push_str_trunc("z--x");
        }
    }
    out
}

/// Formats a single fan tachometer reading (`"2400RPM"`, `"--RPM"`).
pub(crate) fn fmt_fan_rpm(rpm: Option<u32>) -> PanelStr {
    let mut out = PanelStr::new();
    match rpm {
        Some(r) => {
            let _ = write!(out, "{r}RPM");
        }
        None => {
            out.push_str_trunc("--RPM");
        }
    }
    out
}

/// Formats multiple fan RPM values cleanly inside the 12-char `AllFans` slot.
pub(crate) fn fmt_all_fans(rpms: &[u32]) -> PanelStr {
    let mut out = PanelStr::new();
    match rpms {
        [] => out.push_str_trunc("--RPM"),
        [single] => {
            let _ = write!(out, "{single}RPM");
        }
        [a, b] => {
            let _ = write!(out, "{a}/{b}RPM");
            if out.chars().count() > 12 {
                out = PanelStr::new();
                #[allow(clippy::cast_precision_loss)]
                let ka = *a as f32 / 1_000.0;
                #[allow(clippy::cast_precision_loss)]
                let kb = *b as f32 / 1_000.0;
                let _ = write!(out, "{ka:.1}/{kb:.1}k");
            }
        }
        many => {
            for (idx, &r) in many.iter().take(3).enumerate() {
                if idx > 0 {
                    out.push_str_trunc("/");
                }
                if r >= 1_000 {
                    #[allow(clippy::cast_precision_loss)]
                    let k = r as f32 / 1_000.0;
                    let _ = write!(out, "{k:.1}k");
                } else {
                    let _ = write!(out, "{r}");
                }
            }
        }
    }
    out
}

/// Formats a specific `hwmon` sensor reading according to its [`SensorKind`].
pub(crate) fn fmt_hwmon_sensor(
    kind: SensorKind,
    value: f32,
    temp_unit: TempUnit,
    decimal_places: u8,
) -> PanelStr {
    if !value.is_finite() {
        return PanelStr::from_str_trunc("--");
    }
    let mut out = PanelStr::new();
    let prec = clamp_prec(decimal_places);
    match kind {
        SensorKind::Temperature => return fmt_temp(Some(value), temp_unit, decimal_places),
        SensorKind::Fan => {
            let rpm = if value >= 0.0 {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                {
                    value.round() as u32
                }
            } else {
                0
            };
            return fmt_fan_rpm(Some(rpm));
        }
        SensorKind::Voltage => {
            let p = prec.max(2);
            let _ = write!(out, "{value:.p$}V");
        }
        SensorKind::Current => {
            let p = prec.max(1);
            let _ = write!(out, "{value:.p$}A");
        }
        SensorKind::Power => {
            let _ = write!(out, "{value:.prec$}W");
        }
        SensorKind::Pwm => return fmt_percent(Some(value), decimal_places),
    }
    out
}

/// Formats a directional disk throughput rate (`"↓124.5 MiB/s"`, `"↑0 B/s"`).
pub(crate) fn fmt_storage_rate(
    arrow: char,
    bytes_per_sec: f64,
    size_standard: SizeStandard,
    decimal_places: u8,
) -> PanelStr {
    let mut out = PanelStr::new();
    let safe = if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
        bytes_per_sec
    } else {
        0.0
    };
    let units = size_standard.byte_units();
    let (value, idx) = scale_compact_units(safe, size_standard.base(), units.len(), decimal_places);

    let prec = if idx == 0 {
        0
    } else {
        clamp_prec(decimal_places)
    };
    let _ = write!(out, "{arrow}{value:.prec$} {}/s", units[idx]);
    out
}

/// Formats a directional network throughput rate honoring [`NetUnit`] and [`SizeStandard`].
pub(crate) fn fmt_net_rate(
    arrow: char,
    bytes_per_sec: f64,
    net_unit: NetUnit,
    size_standard: SizeStandard,
    decimal_places: u8,
) -> PanelStr {
    let safe_bps = if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
        bytes_per_sec
    } else {
        0.0
    };

    match net_unit {
        NetUnit::BytesPerSec => fmt_storage_rate(arrow, safe_bps, size_standard, decimal_places),
        NetUnit::BitsPerSec => {
            const UNITS: [&str; 4] = ["bps", "Kbps", "Mbps", "Gbps"];
            let (base_val, base_idx) = if (safe_bps * 8.0).is_finite() {
                (safe_bps * 8.0, 0_usize)
            } else {
                ((safe_bps / 1_000.0) * 8.0, 1_usize)
            };
            let (value, offset) =
                scale_compact_units(base_val, 1_000.0, UNITS.len() - base_idx, decimal_places);
            let idx = base_idx + offset;
            let prec = if idx == 0 {
                0
            } else {
                clamp_prec(decimal_places)
            };
            let mut out = PanelStr::new();
            let _ = write!(out, "{arrow}{value:.prec$} {}", UNITS[idx]);
            out
        }
        NetUnit::AutoCompact => {
            const UNITS: [&str; 4] = ["B", "K", "M", "G"];
            let (value, idx) =
                scale_compact_units(safe_bps, size_standard.base(), UNITS.len(), decimal_places);
            let prec = if idx == 0 {
                0
            } else {
                clamp_prec(decimal_places)
            };
            let mut out = PanelStr::new();
            let _ = write!(out, "{arrow}{value:.prec$}{}", UNITS[idx]);
            out
        }
    }
}

/// Formats battery time remaining into compact <= 6-char notation (`"3h45m"`, `"45m"`, `"99h+"`, `"--m"`).
pub(crate) fn fmt_duration_short(secs: Option<u64>) -> PanelStr {
    let mut out = PanelStr::new();
    match secs {
        Some(s) => {
            let total_mins = s / 60;
            let hours = total_mins / 60;
            let mins = total_mins % 60;
            if hours > 99 {
                out.push_str_trunc("99h+");
            } else if hours > 0 {
                let _ = write!(out, "{hours}h{mins:02}m");
            } else {
                let _ = write!(out, "{mins}m");
            }
        }
        None => out.push_str_trunc("--m"),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_str_truncates_utf8_cleanly() {
        let mut s: FixedStr<6> = FixedStr::new();
        // `°` is 2 bytes (`0xC2 0xB0`), so `"100°C"` is 6 bytes and fits exactly.
        let _ = write!(s, "100°C");
        assert_eq!(s.as_str(), "100°C");

        // Truncating mid-multibyte char must stop before the partial UTF-8 sequence.
        let mut tiny: FixedStr<4> = FixedStr::new();
        let _ = write!(tiny, "100°C");
        assert_eq!(tiny.as_str(), "100");
    }

    #[test]
    fn formatters_handle_nan_inf_negative_zero_and_bounds() {
        assert_eq!(fmt_percent(None, 0).as_str(), "--%");
        assert_eq!(fmt_percent(Some(f32::NAN), 1).as_str(), "--%");
        assert_eq!(fmt_percent(Some(-0.0), 1).as_str(), "0.0%");
        assert_eq!(fmt_percent(Some(142.0), 0).as_str(), "100%");

        assert_eq!(fmt_temp(None, TempUnit::Celsius, 0).as_str(), "--°C");
        assert_eq!(fmt_temp(Some(52.4), TempUnit::Celsius, 0).as_str(), "52°C");
        assert_eq!(
            fmt_temp(Some(100.0), TempUnit::Fahrenheit, 0).as_str(),
            "212°F"
        );
        assert_eq!(
            fmt_temp(Some(f32::INFINITY), TempUnit::Fahrenheit, 1).as_str(),
            "--°F"
        );

        assert_eq!(fmt_cpu_freq_mhz(Some(4_250.0)).as_str(), "4.2GHz");
        assert_eq!(fmt_cpu_freq_mhz(Some(800.0)).as_str(), "800MHz");
        assert_eq!(fmt_gpu_freq_mhz(Some(2_400)).as_str(), "2.4G");
        assert_eq!(fmt_gpu_freq_mhz(Some(900)).as_str(), "900M");

        assert_eq!(fmt_load_avg(Some(0.42)).as_str(), "0.42");
        assert_eq!(fmt_load_avg(Some(12.34)).as_str(), "12.3");
        assert_eq!(fmt_load_avg(Some(120.9)).as_str(), "121");

        assert_eq!(
            fmt_used_of_total(
                17 * 1024_u64.pow(3),
                32 * 1024_u64.pow(3),
                SizeStandard::Iec,
                0
            )
            .as_str(),
            "17/32GiB"
        );
        assert_eq!(
            fmt_net_rate(
                '↓',
                1024.0 * 1024.0,
                NetUnit::BytesPerSec,
                SizeStandard::Iec,
                1
            )
            .as_str(),
            "↓1.0 MiB/s"
        );
        assert_eq!(
            fmt_net_rate('↑', 1_000_000.0, NetUnit::BitsPerSec, SizeStandard::Si, 1).as_str(),
            "↑8.0 Mbps"
        );
        assert_eq!(
            fmt_net_rate(
                '↓',
                1024.0 * 1024.0,
                NetUnit::AutoCompact,
                SizeStandard::Iec,
                1
            )
            .as_str(),
            "↓1.0M"
        );
        assert_eq!(
            fmt_duration_short(Some(3 * 3600 + 45 * 60)).as_str(),
            "3h45m"
        );
        assert_eq!(fmt_duration_short(Some(45 * 60)).as_str(), "45m");
        assert_eq!(fmt_all_fans(&[2400, 2200]).as_str(), "2400/2200RPM");
    }

    #[test]
    fn compact_formatters_stay_strictly_within_slot_width_char_ceilings() {
        // CPU frequency rollover (999.7 MHz must not produce 7-char "1000MHz").
        assert_eq!(fmt_cpu_freq_mhz(Some(999.7)).as_str(), "1.0GHz");
        assert!(fmt_cpu_freq_mhz(Some(999.7)).chars().count() <= 6);

        // Swap compact must stay <= 6 chars across B/K/M/G/T and IEC/SI.
        for &kib in &[
            0,
            512,
            999,
            1024,
            512 * 1024,
            12 * 1024 * 1024,
            999 * 1024 * 1024,
        ] {
            for std in [SizeStandard::Iec, SizeStandard::Si] {
                let s = fmt_swap_compact(kib, std);
                assert!(
                    s.chars().count() <= 6,
                    "fmt_swap_compact({kib}, {std:?}) = {s:?} exceeded 6 chars"
                );
            }
        }

        // ZRAM ratio must stay <= 5 chars even at extreme compression ratios (e.g. 69.42x).
        assert_eq!(fmt_zram_ratio(Some(3.42)).as_str(), "z3.4x");
        assert_eq!(fmt_zram_ratio(Some(69.42)).as_str(), "z69x");
        assert_eq!(fmt_zram_ratio(Some(140.0)).as_str(), "z99+x");
        for &r in &[0.5_f32, 3.4, 9.96, 69.42, 250.0] {
            assert!(fmt_zram_ratio(Some(r)).chars().count() <= 5);
        }

        // Storage / network rate rounding rollover must never emit 4-digit "1000.0" / "1020.0".
        assert_eq!(
            fmt_storage_rate('↓', 999.96 * 1_000.0, SizeStandard::Si, 1).as_str(),
            "↓1.0 MB/s"
        );
        assert_eq!(
            fmt_storage_rate('↓', 1020.0 * 1024.0, SizeStandard::Iec, 1).as_str(),
            "↓1.0 MiB/s"
        );
        assert!(
            fmt_net_rate(
                '↓',
                1023.9 * 1024.0,
                NetUnit::BytesPerSec,
                SizeStandard::Iec,
                2
            )
            .chars()
            .count()
                <= 13
        );

        // Battery duration caps cleanly at <= 6 chars even on idle >100h ETA.
        assert_eq!(fmt_duration_short(Some(150 * 3600)).as_str(), "99h+");
        assert!(fmt_duration_short(Some(150 * 3600)).chars().count() <= 6);
    }
}

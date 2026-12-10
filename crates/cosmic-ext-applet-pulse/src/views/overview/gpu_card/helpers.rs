// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Shared GPU selection, name cleaning, VRAM/clock formatting, and DRM companion helpers
//! used by the Overview GPU card, GPU detail tab, and Power tab.

use pulse_config::{PulseConfig, ResolvedModuleColors, Rgba8, SizeStandard};
use pulse_telemetry::{
    DrmGpuSnapshot, GpuPowerState, GpuVendor, HistoryPoint, NvidiaGpuSnapshot, SystemSnapshot,
};

use crate::fl;
use crate::format::{
    fmt_bytes_compact, fmt_gpu_freq_mhz, fmt_percent, fmt_temp, fmt_used_of_total, fmt_watts,
};
use crate::widgets::charts::SparklineSeries;
use crate::widgets::primitives::truncate_ellipsis;

use super::model::{EvaluatedGpuColors, FooterRowModel, MemoryBarModel};

/// Maximum characters preserved in the single-line GPU model subtitle (`184 px` inner width).
pub(super) const MAX_GPU_NAME_CHARS: usize = 26;

/// VRAM usage ratio at which the progress bar switches to warning tint.
const VRAM_WARN_RATIO: f32 = 0.80;

/// VRAM usage ratio at which the progress bar switches to critical tint.
const VRAM_CRIT_RATIO: f32 = 0.92;

/// Selects the primary NVIDIA GPU (preferring an active one on multi-dGPU hosts).
pub(crate) fn select_primary_nvidia(snap: &SystemSnapshot) -> Option<&NvidiaGpuSnapshot> {
    snap.nvidia_gpus
        .iter()
        .find(|g| is_awake_gpu(g.power_state))
        .or_else(|| {
            snap.nvidia_gpus
                .iter()
                .find(|g| g.power_state == GpuPowerState::Transitioning)
        })
        .or_else(|| snap.nvidia_gpus.first())
}

/// Selects the best companion Intel/AMD/ARM iGPU when an NVIDIA dGPU is present,
/// ignoring software/virtual display adapters (`simpledrm`, `virtio_gpu`, `qxl`).
pub(super) fn select_companion_drm(snap: &SystemSnapshot) -> Option<&DrmGpuSnapshot> {
    snap.drm_gpus
        .iter()
        .find(|g| !g.is_virtual_display() && is_awake_gpu(g.power_state) && is_integrated_drm(g))
        .or_else(|| {
            snap.drm_gpus
                .iter()
                .find(|g| !g.is_virtual_display() && is_awake_gpu(g.power_state))
        })
        .or_else(|| snap.drm_gpus.iter().find(|g| !g.is_virtual_display()))
}

/// Selects the primary hardware DRM GPU on hosts without NVIDIA GPUs, ignoring software/virtual
/// display adapters (`simpledrm`, `virtio_gpu`, `bochs`, `qxl`).
pub(super) fn select_primary_drm(snap: &SystemSnapshot) -> Option<(usize, &DrmGpuSnapshot)> {
    let hw_count = snap
        .drm_gpus
        .iter()
        .filter(|g| !g.is_virtual_display())
        .count();
    if hw_count > 1
        && let Some(found) = snap.drm_gpus.iter().enumerate().find(|(_, g)| {
            !g.is_virtual_display()
                && is_awake_gpu(g.power_state)
                && !is_integrated_drm(g)
                && has_vram(g)
        })
    {
        return Some(found);
    }
    snap.drm_gpus
        .iter()
        .enumerate()
        .find(|(_, g)| !g.is_virtual_display() && is_awake_gpu(g.power_state))
        .or_else(|| {
            snap.drm_gpus
                .iter()
                .enumerate()
                .find(|(_, g)| !g.is_virtual_display())
        })
}

/// Returns the first software/virtual DRM display adapter if one exists (for informative
/// VM/headless captions when no hardware GPU is present).
pub(super) fn find_virtual_drm_driver(snap: &SystemSnapshot) -> Option<&str> {
    snap.drm_gpus
        .iter()
        .find(|g| g.is_virtual_display() && !g.driver.is_empty())
        .map(|g| g.driver.as_str())
}

/// Returns `true` when a GPU power state represents an awake (`Active` or `Unknown`) device.
pub(crate) const fn is_awake_gpu(state: GpuPowerState) -> bool {
    matches!(state, GpuPowerState::Active | GpuPowerState::Unknown)
}

/// Returns `true` when a DRM GPU is integrated (Intel iGPU, AMD APU, or ARM `SoC` GPU) rather
/// than a discrete `PCIe` add-in card (Intel Arc dGPU, AMD Radeon dGPU).
pub(crate) fn is_integrated_drm(gpu: &DrmGpuSnapshot) -> bool {
    gpu.is_integrated_gpu()
}

/// Returns `true` when a DRM GPU exposes dedicated non-zero VRAM capacity.
pub(crate) fn has_vram(gpu: &DrmGpuSnapshot) -> bool {
    gpu.vram_total_bytes.is_some_and(|total| total > 0)
}

/// Cleans noisy NVIDIA / vendor marketing strings so they fit cleanly on one `184 px` line.
pub(super) fn clean_gpu_name(raw: &str) -> String {
    let stripped = raw
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("(C)", "")
        .replace(['®', '™'], "");

    let mut collapsed = String::with_capacity(stripped.len());
    for word in stripped.split_whitespace() {
        if !collapsed.is_empty() {
            collapsed.push(' ');
        }
        collapsed.push_str(word);
    }

    if collapsed.is_empty() || collapsed.eq_ignore_ascii_case("NVIDIA GPU") {
        return fl!("overview-gpu-drm-title", vendor = "NVIDIA");
    }

    let mut s = collapsed.as_str();

    if let Some(rest) = strip_prefix_ascii_ci(s, "NVIDIA ")
        && !rest.is_empty()
    {
        s = rest;
    }

    if let Some(rest) = strip_prefix_ascii_ci(s, "GeForce ")
        && (starts_with_ascii_ci(rest, "RTX ") || starts_with_ascii_ci(rest, "GTX "))
    {
        s = rest;
    }

    let cleaned = if let Some(prefix) = strip_suffix_ascii_ci(s, " Laptop GPU") {
        if prefix.is_empty() {
            s.to_owned()
        } else {
            format!("{prefix} Laptop")
        }
    } else if let Some(prefix) = strip_suffix_ascii_ci(s, " GPU")
        && !prefix.is_empty()
        && !prefix.eq_ignore_ascii_case("NVIDIA")
    {
        prefix.to_owned()
    } else {
        s.to_owned()
    };

    truncate_ellipsis(&cleaned, MAX_GPU_NAME_CHARS)
}

/// Case-insensitive ASCII prefix predicate safe on UTF-8 boundaries.
pub(crate) fn starts_with_ascii_ci(haystack: &str, needle: &str) -> bool {
    haystack
        .get(..needle.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(needle))
}

/// Case-insensitive ASCII `strip_prefix`.
pub(crate) fn strip_prefix_ascii_ci<'a>(haystack: &'a str, prefix: &str) -> Option<&'a str> {
    if starts_with_ascii_ci(haystack, prefix) {
        haystack.get(prefix.len()..)
    } else {
        None
    }
}

/// Case-insensitive ASCII `strip_suffix`.
pub(crate) fn strip_suffix_ascii_ci<'a>(haystack: &'a str, suffix: &str) -> Option<&'a str> {
    let start = haystack.len().checked_sub(suffix.len())?;
    let tail = haystack.get(start..)?;
    if tail.eq_ignore_ascii_case(suffix) {
        haystack.get(..start)
    } else {
        None
    }
}

/// Builds the GPU utilization sparkline series without emitting fake zero lines.
pub(super) fn build_gpu_sparkline_series(
    history_60s: &[HistoryPoint],
    live_util_pct: Option<f32>,
    allow_history_without_live: bool,
) -> SparklineSeries {
    if live_util_pct.is_none() && !allow_history_without_live {
        return SparklineSeries::empty();
    }
    let has_history_samples = history_60s
        .iter()
        .any(|pt| pt.gpu_percent.is_some_and(f32::is_finite));
    if has_history_samples {
        SparklineSeries::from_iter_normalized(
            history_60s
                .iter()
                .map(|pt| pt.gpu_percent.filter(|v| v.is_finite()).unwrap_or(0.0)),
            100.0,
        )
    } else if let Some(live) = live_util_pct.filter(|v| v.is_finite()) {
        SparklineSeries::from_iter_normalized([live], 100.0)
    } else {
        SparklineSeries::empty()
    }
}

/// Computes a clamped `[0.0, 1.0]` VRAM/GTT usage ratio safely handling zero totals.
pub(crate) fn compute_memory_ratio(used: Option<u64>, total: Option<u64>) -> f32 {
    match (used, total) {
        (Some(u), Some(t)) if t > 0 => {
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            {
                (u as f64 / t as f64).clamp(0.0, 1.0) as f32
            }
        }
        _ => 0.0,
    }
}

/// Formats VRAM/GTT `used / total` honoring [`SizeStandard`], avoiding fake zeros when `used` is `None`.
pub(crate) fn format_memory_usage(
    used: Option<u64>,
    total: Option<u64>,
    standard: SizeStandard,
) -> String {
    match (used, total) {
        (Some(u), Some(t)) if t > 0 => fmt_used_of_total(u, t, standard, 1).to_string(),
        (None, Some(t)) if t > 0 => format!("--/{}", fmt_bytes_compact(t, standard, 0)),
        _ => String::from("--/--"),
    }
}

/// Resolves semantic VRAM progress bar fill color (`>= 92%` critical, `>= 80%` warn).
pub(crate) fn vram_bar_color(
    ratio: f32,
    default_stroke: Rgba8,
    resolved: &ResolvedModuleColors,
) -> Rgba8 {
    if ratio >= VRAM_CRIT_RATIO {
        resolved.critical
    } else if ratio >= VRAM_WARN_RATIO {
        resolved.warn
    } else {
        default_stroke
    }
}

/// Formats a GPU clock in MHz cleanly (`"1.2 GHz"` / `"850 MHz"` or compact `"1.2G"` / `"850M"`).
pub(crate) fn format_clock_mhz(mhz: u32, compact: bool) -> String {
    if compact {
        return fmt_gpu_freq_mhz(Some(mhz)).to_string();
    }
    if mhz >= 1_000 {
        let ghz = f64::from(mhz) / 1_000.0;
        format!("{ghz:.1} GHz")
    } else {
        format!("{mhz} MHz")
    }
}

/// Returns the active DRM GPU clock in MHz (`act_freq_mhz` preferred over `cur_freq_mhz`).
pub(crate) fn drm_active_clock_mhz(drm: &DrmGpuSnapshot) -> Option<u32> {
    drm.act_freq_mhz.or(drm.cur_freq_mhz)
}

/// Human-readable short vendor name for a [`GpuVendor`].
pub(crate) fn drm_vendor_name(vendor: GpuVendor) -> &'static str {
    match vendor {
        GpuVendor::Intel => "Intel",
        GpuVendor::Amd => "AMD",
        GpuVendor::Nvidia => "NVIDIA",
        GpuVendor::Other(_) => "DRM",
    }
}

pub(super) fn format_drm_primary_title(drm: &DrmGpuSnapshot) -> String {
    let vendor = drm_vendor_name(drm.vendor);
    let title = if drm.driver.is_empty() {
        fl!("overview-gpu-drm-title", vendor = vendor)
    } else {
        fl!(
            "overview-gpu-drm-title-driver",
            vendor = vendor,
            driver = drm.driver.as_str()
        )
    };
    truncate_ellipsis(&title, MAX_GPU_NAME_CHARS)
}

pub(super) fn format_drm_promoted_label(drm: &DrmGpuSnapshot) -> String {
    let vendor = drm_vendor_name(drm.vendor);
    let label = if !drm.driver.is_empty() {
        format!("{vendor} {}", drm.driver)
    } else if !drm.card_name.is_empty() {
        fl!("overview-gpu-igpu-card", card = drm.card_name.as_str())
    } else {
        fl!("overview-gpu-vendor-igpu", vendor = vendor)
    };
    truncate_ellipsis(&label, 14)
}

pub(super) fn build_companion_drm_row(
    drm: &DrmGpuSnapshot,
    config: &PulseConfig,
) -> FooterRowModel {
    let left = if !drm.driver.is_empty() {
        fl!("overview-gpu-companion-igpu", name = drm.driver.as_str())
    } else if !drm.card_name.is_empty() {
        fl!("overview-gpu-companion-igpu", name = drm.card_name.as_str())
    } else {
        fl!(
            "overview-gpu-companion-igpu",
            name = drm_vendor_name(drm.vendor)
        )
    };

    let right = match drm.power_state {
        GpuPowerState::SuspendedD3 => fl!("overview-gpu-status-sleeping-d3"),
        GpuPowerState::Transitioning => fl!("overview-gpu-status-waking"),
        GpuPowerState::Active | GpuPowerState::Unknown => {
            let busy = drm.gpu_busy_percent.filter(|v| v.is_finite());
            let clock = drm_active_clock_mhz(drm);
            let temp = drm.temperature_celsius.filter(|v| v.is_finite());

            let part_count = usize::from(busy.is_some())
                + usize::from(clock.is_some())
                + usize::from(temp.is_some());
            let compact_clock = part_count > 1;

            let mut parts: Vec<String> = Vec::with_capacity(3);
            if let Some(pct) = busy {
                parts.push(fmt_percent(Some(pct), 0).to_string());
            }
            if let Some(mhz) = clock {
                parts.push(format_clock_mhz(mhz, compact_clock));
            }
            if let Some(c) = temp {
                parts.push(fmt_temp(Some(c), config.units.temp, 0).to_string());
            }

            if parts.is_empty() {
                fl!("common-active")
            } else if parts.len() >= 3 {
                parts.join(" ")
            } else {
                parts.join(" · ")
            }
        }
    };

    FooterRowModel {
        left: truncate_ellipsis(&left, 14),
        right,
    }
}

pub(super) fn format_promoted_drm_hero(
    drm: &DrmGpuSnapshot,
    config: &PulseConfig,
    eval: &EvaluatedGpuColors,
) -> (String, Rgba8, Option<String>, Rgba8) {
    let busy = drm.gpu_busy_percent.filter(|v| v.is_finite());
    let clock = drm_active_clock_mhz(drm);
    let temp = drm.temperature_celsius.filter(|v| v.is_finite());

    if let Some(pct) = busy {
        let hero = fmt_percent(Some(pct), 0).to_string();
        let secondary = match (clock, temp) {
            (Some(mhz), Some(c)) => Some(format!(
                "{} · {}",
                format_clock_mhz(mhz, true),
                fmt_temp(Some(c), config.units.temp, 0)
            )),
            (Some(mhz), None) => Some(format_clock_mhz(mhz, false)),
            (None, Some(c)) => Some(fmt_temp(Some(c), config.units.temp, 0).to_string()),
            (None, None) => drm
                .power_watts
                .filter(|v| v.is_finite() && *v >= 0.0)
                .map(|w| fmt_watts(Some(w), 0).to_string()),
        };
        let sec_color = if temp.is_some() {
            eval.temp_badge
        } else {
            eval.resolved.secondary_text
        };
        (hero, eval.util_text, secondary, sec_color)
    } else if let Some(mhz) = clock {
        let hero = format_clock_mhz(mhz, false);
        let (secondary, sec_color) = if let Some(c) = temp {
            (
                Some(fmt_temp(Some(c), config.units.temp, 0).to_string()),
                eval.temp_badge,
            )
        } else if let Some(w) = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0) {
            (
                Some(fmt_watts(Some(w), 0).to_string()),
                eval.resolved.secondary_text,
            )
        } else {
            (
                drm.max_freq_mhz.map(|max| {
                    fl!(
                        "overview-gpu-max-clock-inline",
                        clock = format_clock_mhz(max, true)
                    )
                }),
                eval.resolved.secondary_text,
            )
        };
        (hero, eval.resolved.primary_text, secondary, sec_color)
    } else {
        let secondary = temp.map(|c| fmt_temp(Some(c), config.units.temp, 0).to_string());
        let sec_color = if temp.is_some() {
            eval.temp_badge
        } else {
            eval.resolved.secondary_text
        };
        (
            fl!("common-active"),
            eval.resolved.primary_text,
            secondary,
            sec_color,
        )
    }
}

pub(super) fn format_drm_promoted_extra(
    drm: &DrmGpuSnapshot,
    config: &PulseConfig,
    hero_had_busy: bool,
) -> String {
    if let (Some(used), Some(total)) = (drm.vram_used_bytes, drm.vram_total_bytes)
        && total > 0
    {
        return fl!(
            "overview-gpu-vram-inline",
            usage = fmt_used_of_total(used, total, config.units.size_standard, 1).to_string()
        );
    }
    if let (Some(used), Some(total)) = (drm.gtt_used_bytes, drm.gtt_total_bytes)
        && total > 0
    {
        return fl!(
            "overview-gpu-gtt-inline",
            usage = fmt_used_of_total(used, total, config.units.size_standard, 1).to_string()
        );
    }
    if hero_had_busy && let Some(w) = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0) {
        return fmt_watts(Some(w), 0).to_string();
    }
    if !drm.card_name.is_empty() {
        return drm.card_name.clone();
    }
    fl!("common-active")
}

pub(super) fn format_sole_drm_hero(
    drm: &DrmGpuSnapshot,
    eval: &EvaluatedGpuColors,
) -> (String, Rgba8, Option<String>) {
    let busy = drm.gpu_busy_percent.filter(|v| v.is_finite());
    let clock = drm_active_clock_mhz(drm);
    let power = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0);
    let temp_in_header = drm.temperature_celsius.is_some_and(f32::is_finite);

    if let Some(pct) = busy {
        let hero = fmt_percent(Some(pct), 0).to_string();
        let show_power = power.filter(|_| temp_in_header);
        let secondary = match (show_power, clock) {
            (Some(w), Some(mhz)) => Some(format!(
                "{} · {}",
                fmt_watts(Some(w), 0),
                format_clock_mhz(mhz, true)
            )),
            (Some(w), None) => Some(fmt_watts(Some(w), 0).to_string()),
            (None, Some(mhz)) => Some(format_clock_mhz(mhz, false)),
            (None, None) => None,
        };
        (hero, eval.util_text, secondary)
    } else if let Some(mhz) = clock {
        let hero = format_clock_mhz(mhz, false);
        let secondary = if temp_in_header && let Some(w) = power {
            Some(fmt_watts(Some(w), 0).to_string())
        } else {
            drm.max_freq_mhz.map(|max| {
                fl!(
                    "overview-gpu-max-clock-inline",
                    clock = format_clock_mhz(max, true)
                )
            })
        };
        (hero, eval.resolved.primary_text, secondary)
    } else {
        (fl!("common-active"), eval.resolved.primary_text, None)
    }
}

pub(super) fn build_drm_memory_bar(
    drm: &DrmGpuSnapshot,
    standard: SizeStandard,
    eval: &EvaluatedGpuColors,
) -> Option<MemoryBarModel> {
    if drm.vram_total_bytes.is_some_and(|total| total > 0) {
        let ratio = compute_memory_ratio(drm.vram_used_bytes, drm.vram_total_bytes);
        return Some(MemoryBarModel {
            label: fl!("overview-gpu-vram"),
            usage_text: format_memory_usage(drm.vram_used_bytes, drm.vram_total_bytes, standard),
            ratio,
            fill_color: vram_bar_color(ratio, eval.stroke, &eval.resolved),
        });
    }
    if drm.gtt_total_bytes.is_some_and(|total| total > 0) {
        let ratio = compute_memory_ratio(drm.gtt_used_bytes, drm.gtt_total_bytes);
        return Some(MemoryBarModel {
            label: fl!("overview-gpu-gtt"),
            usage_text: format_memory_usage(drm.gtt_used_bytes, drm.gtt_total_bytes, standard),
            ratio,
            fill_color: vram_bar_color(ratio, eval.stroke, &eval.resolved),
        });
    }
    None
}

/// Builds a normalized GT frequency range progress bar for DRM GPUs (especially Intel
/// `i915`/`xe` iGPUs) that expose live GT frequency without a hardware `gpu_busy_percent`
/// counter, replacing an empty sparkline box with a live visual gauge.
pub(super) fn build_drm_clock_bar(
    drm: &DrmGpuSnapshot,
    eval: &EvaluatedGpuColors,
) -> Option<MemoryBarModel> {
    let cur = drm_active_clock_mhz(drm)?;
    let max = drm.max_freq_mhz.filter(|&m| m > 0)?;
    let min = drm.min_freq_mhz.unwrap_or(0).min(max);
    let span = max.saturating_sub(min).max(1);
    #[allow(clippy::cast_precision_loss)]
    let ratio = (cur.saturating_sub(min) as f32 / span as f32).clamp(0.0, 1.0);
    let usage_text = if min > 0 {
        format!(
            "{}–{}",
            format_clock_mhz(min, true),
            format_clock_mhz(max, true)
        )
    } else {
        fl!(
            "overview-gpu-max-clock-inline",
            clock = format_clock_mhz(max, true)
        )
    };
    Some(MemoryBarModel {
        label: fl!("overview-gpu-clock-bar-label"),
        usage_text,
        ratio,
        fill_color: eval.stroke,
    })
}

pub(super) fn build_drm_clock_footer(drm: &DrmGpuSnapshot) -> FooterRowModel {
    if drm.gt_freqs.len() >= 2 {
        let mut parts = Vec::with_capacity(2);
        for gt in drm.gt_freqs.iter().take(2) {
            if let Some(mhz) = gt.act_freq_mhz.or(gt.cur_freq_mhz) {
                parts.push(format!("GT{} {}", gt.gt_index, format_clock_mhz(mhz, true)));
            }
        }
        if !parts.is_empty() {
            return FooterRowModel {
                left: fl!("overview-gpu-footer-clocks"),
                right: parts.join(" · "),
            };
        }
    }
    if let (Some(min), Some(max)) = (drm.min_freq_mhz, drm.max_freq_mhz) {
        return FooterRowModel {
            left: fl!("overview-gpu-footer-clock-range"),
            right: format!(
                "{}–{}",
                format_clock_mhz(min, true),
                format_clock_mhz(max, true)
            ),
        };
    }
    if let Some(max) = drm.max_freq_mhz {
        return FooterRowModel {
            left: fl!("overview-gpu-footer-max-clock"),
            right: format_clock_mhz(max, false),
        };
    }
    FooterRowModel {
        left: fl!("overview-gpu-footer-driver"),
        right: if drm.driver.is_empty() {
            String::from("DRM")
        } else {
            drm.driver.clone()
        },
    }
}

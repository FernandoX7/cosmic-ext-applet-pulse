// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! NVIDIA active and RTD3 sleeping/transitioning model builders, NVML throttle bitmask
//! decoding, and PCIe/clock/name formatting helpers for `TabId::Gpu`.

use pulse_config::{
    AlertSeverity, ModuleId, PulseConfig, ResolvedModuleColors, Rgba8, SizeStandard,
};
use pulse_telemetry::{GpuPowerState, NvidiaGpuSnapshot};

use crate::fl;
use crate::format::{fmt_percent, fmt_temp, fmt_used_of_total, fmt_watts};
use crate::views::overview::gpu_card::{
    compute_memory_ratio, starts_with_ascii_ci, strip_prefix_ascii_ci, strip_suffix_ascii_ci,
    vram_bar_color,
};
use crate::views::tabs::{TabContext, truncate_ellipsis};

use super::selector::{build_gpu_sparkline, evaluate_gpu_colors};
use super::{
    ActiveNvidiaModel, BarSectionModel, EvaluatedGpuColors, MAX_GPU_TITLE_CHARS, PowerSectionModel,
    SleepingGpuModel, ThrottleIndicator, VramBreakdownModel,
};

/// Power draw ratio (vs. power limit) at which the power bar switches to warning tint.
const POWER_WARN_RATIO: f32 = 0.85;

/// Power draw ratio (vs. power limit) at which the power bar switches to critical tint.
const POWER_CRIT_RATIO: f32 = 0.98;

/// NVML `nvmlClocksThrottleReasonGpuIdle` bitmask (idle state, not active throttling).
pub(super) const NVML_THROTTLE_GPU_IDLE: u64 = 0x0000_0000_0000_0001;
/// NVML `nvmlClocksThrottleReasonApplicationsClocksSetting` bitmask.
const NVML_THROTTLE_APP_CLOCKS: u64 = 0x0000_0000_0000_0002;
/// NVML `nvmlClocksThrottleReasonSwPowerCap` bitmask.
pub(super) const NVML_THROTTLE_SW_POWER_CAP: u64 = 0x0000_0000_0000_0004;
/// NVML `nvmlClocksThrottleReasonHwSlowdown` bitmask.
const NVML_THROTTLE_HW_SLOWDOWN: u64 = 0x0000_0000_0000_0008;
/// NVML `nvmlClocksThrottleReasonSyncBoost` bitmask.
const NVML_THROTTLE_SYNC_BOOST: u64 = 0x0000_0000_0000_0010;
/// NVML `nvmlClocksThrottleReasonSwThermalSlowdown` bitmask.
const NVML_THROTTLE_SW_THERMAL: u64 = 0x0000_0000_0000_0020;
/// NVML `nvmlClocksThrottleReasonHwThermalSlowdown` bitmask.
pub(super) const NVML_THROTTLE_HW_THERMAL: u64 = 0x0000_0000_0000_0040;
/// NVML `nvmlClocksThrottleReasonHwPowerBrakeSlowdown` bitmask.
pub(super) const NVML_THROTTLE_HW_POWER_BRAKE: u64 = 0x0000_0000_0000_0080;
/// NVML `nvmlClocksThrottleReasonDisplayClockSetting` bitmask.
const NVML_THROTTLE_DISPLAY_CLOCK: u64 = 0x0000_0000_0000_0100;

/// Hardware slowdown / thermal / power-brake bitmask warranting critical severity.
const NVML_THROTTLE_CRITICAL_MASK: u64 =
    NVML_THROTTLE_HW_SLOWDOWN | NVML_THROTTLE_HW_THERMAL | NVML_THROTTLE_HW_POWER_BRAKE;

pub(super) fn build_active_nvidia_model(
    ctx: &TabContext<'_>,
    nv: &NvidiaGpuSnapshot,
    is_history_source: bool,
) -> ActiveNvidiaModel {
    let title = truncate_ellipsis(&clean_nvidia_title(&nv.name), MAX_GPU_TITLE_CHARS);
    #[allow(clippy::cast_precision_loss)]
    let util_pct = nv.gpu_util_percent.map(|v| (v as f32).clamp(0.0, 100.0));
    let temp_c = nv.temperature_celsius.filter(|v| v.is_finite());

    let eval = evaluate_gpu_colors(ctx, util_pct, temp_c);
    let throttle = decode_throttle_indicator(nv.throttle_reasons, &eval.resolved);

    let accent_border = eval.accent_border.or_else(|| {
        throttle.as_ref().map(|t| match t.severity {
            AlertSeverity::Critical => eval.resolved.critical,
            AlertSeverity::Warn | AlertSeverity::Normal => eval.resolved.warn,
        })
    });

    let pstate_badge = nv.pstate.map(|p| {
        let color = if p == 0 {
            eval.resolved.icon
        } else {
            eval.resolved.secondary_text
        };
        (format!("P{p}"), color)
    });

    let temp_badge = temp_c.map(|c| {
        (
            fmt_temp(Some(c), ctx.config.units.temp, 0).to_string(),
            eval.temp_badge,
        )
    });

    let metadata_subtitle = build_nvidia_subtitle(nv);
    let util_text = fmt_percent(util_pct, 0).to_string();
    #[allow(clippy::cast_precision_loss)]
    let memory_util_inline = nv.memory_util_percent.map(|m| {
        fl!(
            "tab-gpu-mem-util-inline",
            percent = fmt_percent(Some(m as f32), 0).to_string(),
        )
    });

    let sparkline = build_gpu_sparkline(
        ctx.history_60s,
        util_pct,
        is_history_source,
        eval.resolved,
        eval.stroke,
    );

    let vram = build_nvidia_vram_model(nv, ctx.config.units.size_standard, &eval);
    let power = build_nvidia_power_model(nv, ctx.config, &eval);

    let size_std = ctx.config.units.size_standard;
    #[allow(clippy::cast_precision_loss)]
    let encoder_util_text = nv
        .encoder_util_percent
        .map(|v| fmt_percent(Some(v as f32), 0).to_string());
    #[allow(clippy::cast_precision_loss)]
    let decoder_util_text = nv
        .decoder_util_percent
        .map(|v| fmt_percent(Some(v as f32), 0).to_string());

    ActiveNvidiaModel {
        title,
        metadata_subtitle,
        icon_color: eval.icon,
        accent_border,
        pstate_badge,
        temp_badge,
        util_text,
        util_color: eval.util_text,
        memory_util_inline,
        throttle,
        sparkline,
        vram,
        power,
        graphics_clock_text: nv.graphics_clock_mhz.map(|mhz| format!("{mhz} MHz")),
        memory_clock_text: nv.memory_clock_mhz.map(|mhz| format!("{mhz} MHz")),
        sm_clock_text: nv.sm_clock_mhz.map(|mhz| format!("{mhz} MHz")),
        pcie_tx_text: nv
            .pcie_tx_kib_per_sec
            .map(|kib| format_pcie_kib_per_sec_with_standard(kib, size_std)),
        pcie_rx_text: nv
            .pcie_rx_kib_per_sec
            .map(|kib| format_pcie_kib_per_sec_with_standard(kib, size_std)),
        encoder_util_text,
        decoder_util_text,
        primary_text: eval.resolved.primary_text,
        secondary_text: eval.resolved.secondary_text,
    }
}

fn build_nvidia_subtitle(nv: &NvidiaGpuSnapshot) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(2);
    if let Some(ref drv) = nv.driver_version {
        let trimmed = drv.trim();
        if !trimmed.is_empty() {
            parts.push(fl!("tab-gpu-subtitle-driver", version = trimmed));
        }
    }
    let bdf = nv.pci_bus_id.trim();
    if !bdf.is_empty() {
        parts.push(fl!("tab-gpu-subtitle-pci", bdf = bdf));
    }
    parts.join(" · ")
}

fn build_nvidia_vram_model(
    nv: &NvidiaGpuSnapshot,
    standard: SizeStandard,
    eval: &EvaluatedGpuColors,
) -> Option<VramBreakdownModel> {
    let total = nv.vram_total_bytes.filter(|&t| t > 0)?;
    let used = nv.vram_used_bytes;
    let free = nv
        .vram_free_bytes
        .or_else(|| used.map(|u| total.saturating_sub(u)));

    let ratio = compute_memory_ratio(used, Some(total));
    let fill_color = vram_bar_color(ratio, eval.stroke, &eval.resolved);

    let summary_right = match used {
        Some(u) => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let pct = (ratio * 100.0).round() as u32;
            format!("{} ({pct}%)", fmt_used_of_total(u, total, standard, 1))
        }
        None => format!("-- / {}", standard.format_bytes(total, 1)),
    };

    #[allow(clippy::cast_precision_loss)]
    let memory_util_text = nv
        .memory_util_percent
        .map(|m| fmt_percent(Some(m as f32), 0).to_string());

    Some(VramBreakdownModel {
        title: fl!("tab-gpu-section-vram"),
        bar: BarSectionModel {
            summary_right,
            ratio,
            fill_color,
            track_color: eval.resolved.secondary_text,
        },
        used_text: used.map_or_else(|| String::from("--"), |u| standard.format_bytes(u, 1)),
        free_text: free.map_or_else(|| String::from("--"), |f| standard.format_bytes(f, 1)),
        total_text: standard.format_bytes(total, 1),
        gtt_summary: None,
        memory_util_text,
    })
}

fn build_nvidia_power_model(
    nv: &NvidiaGpuSnapshot,
    config: &PulseConfig,
    eval: &EvaluatedGpuColors,
) -> PowerSectionModel {
    let draw = nv.power_draw_watts.filter(|v| v.is_finite() && *v >= 0.0);
    let limit = nv.power_limit_watts.filter(|v| v.is_finite() && *v > 0.0);

    let draw_text = fmt_watts(draw, 1).to_string();
    let limit_text = limit.map(|l| fmt_watts(Some(l), 0).to_string());

    let (summary_right, bar, unavailable_note) = match (draw, limit) {
        (Some(d), Some(l)) => {
            let ratio = (d / l).clamp(0.0, 1.0);
            let fill_color = power_bar_color(ratio, eval.stroke, &eval.resolved);
            let summary = format!("{} / {}", fmt_watts(Some(d), 1), fmt_watts(Some(l), 0));
            (
                summary.clone(),
                Some(BarSectionModel {
                    summary_right: summary,
                    ratio,
                    fill_color,
                    track_color: eval.resolved.secondary_text,
                }),
                None,
            )
        }
        (None, Some(l)) => {
            let summary = format!("--W / {}", fmt_watts(Some(l), 0));
            (
                summary.clone(),
                Some(BarSectionModel {
                    summary_right: summary,
                    ratio: 0.0,
                    fill_color: eval.resolved.secondary_text,
                    track_color: eval.resolved.secondary_text,
                }),
                Some(fl!("tab-gpu-power-pending-after-wake")),
            )
        }
        (Some(d), None) => (fmt_watts(Some(d), 1).to_string(), None, None),
        (None, None) => (String::from("--W"), None, None),
    };

    let die_temp_text = fmt_temp(
        nv.temperature_celsius.filter(|v| v.is_finite()),
        config.units.temp,
        1,
    )
    .to_string();
    let hotspot_temp_text = nv
        .hotspot_temp_celsius
        .filter(|v| v.is_finite())
        .map(|t| fmt_temp(Some(t), config.units.temp, 1).to_string());
    #[allow(clippy::cast_precision_loss)]
    let fan_speed_text = nv
        .fan_speed_percent
        .map(|pct| fmt_percent(Some(pct as f32), 0).to_string());

    PowerSectionModel {
        summary_right,
        draw_text,
        limit_text,
        bar,
        unavailable_note,
        die_temp_text,
        hotspot_temp_text,
        fan_speed_text,
    }
}

/// Builds the strictly safe cached-identity view for a suspended (`D3cold`) or waking NVIDIA GPU.
///
/// Intentionally ignores all dynamic fields (clocks, power, temp, utilization, `PCIe`, throttle)
/// so stale or garbage readings are never displayed as active.
pub(super) fn build_sleeping_nvidia_model(
    ctx: &TabContext<'_>,
    nv: &NvidiaGpuSnapshot,
) -> SleepingGpuModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let is_transitioning = nv.power_state == GpuPowerState::Transitioning;

    let mut identity_rows = Vec::with_capacity(6);
    let display_name = clean_nvidia_title(&nv.name);
    identity_rows.push((fl!("tab-gpu-label-gpu"), display_name.clone()));

    if !nv.pci_bus_id.trim().is_empty() {
        identity_rows.push((
            fl!("tab-gpu-label-pci-address"),
            nv.pci_bus_id.trim().to_owned(),
        ));
    }
    if let Some(ref drv) = nv.driver_version {
        let trimmed = drv.trim();
        if !trimmed.is_empty() {
            identity_rows.push((fl!("tab-gpu-label-driver"), format!("NVIDIA {trimmed}")));
        }
    }
    if let Some(total) = nv.vram_total_bytes.filter(|&t| t > 0) {
        identity_rows.push((
            fl!("tab-gpu-label-vram-capacity"),
            ctx.config.units.size_standard.format_bytes(total, 0),
        ));
    }
    identity_rows.push((
        fl!("tab-gpu-label-rtd3-guard"),
        if ctx.config.rtd3_sleep_guard {
            fl!("common-active")
        } else {
            fl!("common-disabled")
        },
    ));
    identity_rows.push((
        fl!("tab-gpu-label-runtime-pm"),
        if is_transitioning {
            fl!("tab-gpu-pm-transitioning")
        } else {
            fl!("tab-gpu-pm-suspended-d3")
        },
    ));

    let (
        badge_label,
        badge_color,
        status_headline,
        status_code,
        accent_border,
        icon_color,
        explanation,
    ) = if is_transitioning {
        (
            fl!("tab-gpu-status-waking"),
            resolved.warn,
            fl!("tab-gpu-status-waking"),
            fl!("tab-gpu-status-code-transitioning"),
            Some(resolved.warn),
            resolved.warn,
            fl!("tab-gpu-nvidia-waking-note"),
        )
    } else {
        (
            fl!("tab-gpu-status-sleeping-d3"),
            resolved.secondary_text,
            fl!("tab-gpu-status-standby"),
            fl!("tab-gpu-status-code-d3cold"),
            None,
            resolved.secondary_text,
            fl!("tab-gpu-nvidia-d3-note"),
        )
    };

    SleepingGpuModel {
        title: truncate_ellipsis(&display_name, MAX_GPU_TITLE_CHARS),
        badge_label,
        badge_color,
        status_headline,
        status_code,
        accent_border,
        icon_color,
        explanation,
        identity_rows,
        primary_text: resolved.primary_text,
        secondary_text: resolved.secondary_text,
    }
}

fn power_bar_color(ratio: f32, default_stroke: Rgba8, resolved: &ResolvedModuleColors) -> Rgba8 {
    if ratio >= POWER_CRIT_RATIO {
        resolved.critical
    } else if ratio >= POWER_WARN_RATIO {
        resolved.warn
    } else {
        default_stroke
    }
}

/// Decodes active non-idle NVML clock throttle reason bitmask flags.
///
/// Ignores `NVML_THROTTLE_GPU_IDLE` (`0x1`) so idle GPUs never trigger a false throttle warning.
pub(super) fn decode_throttle_indicator(
    bits: Option<u64>,
    resolved: &ResolvedModuleColors,
) -> Option<ThrottleIndicator> {
    let active = bits? & !NVML_THROTTLE_GPU_IDLE;
    if active == 0 {
        return None;
    }

    let mut reasons: Vec<String> = Vec::with_capacity(4);
    if (active & NVML_THROTTLE_HW_THERMAL) != 0 {
        reasons.push(fl!("tab-gpu-throttle-hw-thermal"));
    }
    if (active & NVML_THROTTLE_HW_POWER_BRAKE) != 0 {
        reasons.push(fl!("tab-gpu-throttle-power-brake"));
    }
    if (active & NVML_THROTTLE_HW_SLOWDOWN) != 0 {
        reasons.push(fl!("tab-gpu-throttle-hw-slowdown"));
    }
    if (active & NVML_THROTTLE_SW_THERMAL) != 0 {
        reasons.push(fl!("tab-gpu-throttle-sw-thermal"));
    }
    if (active & NVML_THROTTLE_SW_POWER_CAP) != 0 {
        reasons.push(fl!("tab-gpu-throttle-power-cap"));
    }
    if (active & NVML_THROTTLE_SYNC_BOOST) != 0 {
        reasons.push(fl!("tab-gpu-throttle-sync-boost"));
    }
    if (active & NVML_THROTTLE_APP_CLOCKS) != 0 {
        reasons.push(fl!("tab-gpu-throttle-app-clocks"));
    }
    if (active & NVML_THROTTLE_DISPLAY_CLOCK) != 0 {
        reasons.push(fl!("tab-gpu-throttle-display-clock"));
    }
    if reasons.is_empty() {
        reasons.push(fl!("tab-gpu-throttle-flags", hex = format!("{active:x}")));
    }

    let severity = if (active & NVML_THROTTLE_CRITICAL_MASK) != 0 {
        AlertSeverity::Critical
    } else {
        AlertSeverity::Warn
    };
    let color = match severity {
        AlertSeverity::Critical => resolved.critical,
        AlertSeverity::Warn | AlertSeverity::Normal => resolved.warn,
    };

    Some(ThrottleIndicator {
        severity,
        color,
        summary: reasons.join(" · "),
    })
}

/// Formats a `PCIe` throughput value in `KiB/s` cleanly honoring `SizeStandard` (`IEC` vs `SI`).
pub(super) fn format_pcie_kib_per_sec_with_standard(kib: u32, standard: SizeStandard) -> String {
    match standard {
        SizeStandard::Iec => {
            if kib < 1_024 {
                return format!("{kib} KiB/s");
            }
            let mib = f64::from(kib) / 1_024.0;
            if mib < 1_023.95 {
                return format!("{mib:.1} MiB/s");
            }
            let gib = mib / 1_024.0;
            format!("{gib:.2} GiB/s")
        }
        SizeStandard::Si => {
            let bytes = f64::from(kib) * 1_024.0;
            let kb = bytes / 1_000.0;
            if kb < 999.95 {
                return format!("{kb:.0} kB/s");
            }
            let mb = kb / 1_000.0;
            if mb < 999.95 {
                return format!("{mb:.1} MB/s");
            }
            let gb = mb / 1_000.0;
            format!("{gb:.2} GB/s")
        }
    }
}

/// Formats a `PCIe` throughput value in `KiB/s` cleanly as `KiB/s`, `MiB/s`, or `GiB/s`.
#[cfg(test)]
pub(super) fn format_pcie_kib_per_sec(kib_per_sec: Option<u32>) -> String {
    match kib_per_sec {
        Some(kib) => format_pcie_kib_per_sec_with_standard(kib, SizeStandard::Iec),
        None => String::from("-- KiB/s"),
    }
}

fn clean_nvidia_raw(raw: &str) -> String {
    let stripped = raw
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("(C)", "")
        .replace(['®', '™'], "");
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Cleans NVIDIA marketing names for the detail card header while preserving model identity.
pub(super) fn clean_nvidia_title(raw: &str) -> String {
    let collapsed = clean_nvidia_raw(raw);
    if collapsed.is_empty() {
        fl!("tab-gpu-nvidia-default-title")
    } else {
        collapsed
    }
}

/// Short pill label for an NVIDIA GPU (e.g. `"RTX 5090"`, `"RTX 5070 Ti Laptop"`).
pub(super) fn format_nvidia_pill_base_label(nv: &NvidiaGpuSnapshot) -> String {
    let full = clean_nvidia_raw(&nv.name);
    if full.is_empty() || full.eq_ignore_ascii_case("NVIDIA GPU") {
        return fl!("tab-gpu-pill-nvidia-dgpu");
    }

    let mut s = full.as_str();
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
    if let Some(prefix) = strip_suffix_ascii_ci(s, " Laptop GPU")
        && !prefix.is_empty()
    {
        return prefix.to_owned();
    }
    if let Some(prefix) = strip_suffix_ascii_ci(s, " GPU")
        && !prefix.is_empty()
        && !prefix.eq_ignore_ascii_case("NVIDIA")
    {
        return prefix.to_owned();
    }
    s.to_owned()
}

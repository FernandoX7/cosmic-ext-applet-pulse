// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Intel/AMD `DRM` active & sleeping model builders and `fdinfo` engine modeling
//! for `TabId::Gpu`.

use pulse_config::{ModuleId, PulseConfig, SizeStandard};
use pulse_telemetry::{DrmEngineUsage, DrmGpuSnapshot, DrmGtFreq, GpuPowerState, GpuVendor};

use crate::fl;
use crate::format::{fmt_fan_rpm, fmt_percent, fmt_temp, fmt_used_of_total, fmt_watts};
use crate::views::overview::gpu_card::{
    compute_memory_ratio, drm_vendor_name, has_vram, is_integrated_drm, vram_bar_color,
};
use crate::views::tabs::{TabContext, truncate_ellipsis};

use super::selector::{build_gpu_sparkline, evaluate_gpu_colors};
use super::{
    ActiveDrmModel, BarSectionModel, EvaluatedGpuColors, FdinfoEngineRow, FdinfoState,
    MAX_GPU_TITLE_CHARS, SleepingGpuModel, VramBreakdownModel,
};

pub(super) fn build_active_drm_model(
    ctx: &TabContext<'_>,
    drm: &DrmGpuSnapshot,
    is_history_source: bool,
) -> ActiveDrmModel {
    let title = truncate_ellipsis(&format_drm_title(drm), MAX_GPU_TITLE_CHARS);
    let busy_pct = drm.gpu_busy_percent.filter(|v| v.is_finite());
    let temp_c = drm.temperature_celsius.filter(|v| v.is_finite());
    let eval = evaluate_gpu_colors(ctx, busy_pct, temp_c);

    let driver_badge = (!drm.driver.trim().is_empty())
        .then(|| (drm.driver.trim().to_owned(), eval.resolved.secondary_text));
    let temp_badge = temp_c.map(|c| {
        (
            fmt_temp(Some(c), ctx.config.units.temp, 0).to_string(),
            eval.temp_badge,
        )
    });

    let active_clock = drm.act_freq_mhz.or(drm.cur_freq_mhz);
    let power_w = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0);

    let (hero_value, hero_label, hero_color, hero_secondary) = if let Some(pct) = busy_pct {
        let secondary = active_clock
            .map(|mhz| format!("{mhz} MHz"))
            .or_else(|| power_w.map(|w| fmt_watts(Some(w), 1).to_string()));
        (
            fmt_percent(Some(pct), 0).to_string(),
            fl!("tab-gpu-hero-busy"),
            eval.util_text,
            secondary,
        )
    } else if let Some(mhz) = active_clock {
        let secondary = power_w.map(|w| fmt_watts(Some(w), 1).to_string());
        (
            format!("{mhz} MHz"),
            fl!("tab-gpu-hero-clock"),
            eval.resolved.primary_text,
            secondary,
        )
    } else {
        (
            fl!("common-active"),
            fl!("tab-gpu-hero-state"),
            eval.resolved.primary_text,
            power_w.map(|w| fmt_watts(Some(w), 1).to_string()),
        )
    };

    let sparkline = if busy_pct.is_some() {
        build_gpu_sparkline(
            ctx.history_60s,
            busy_pct,
            is_history_source,
            eval.resolved,
            eval.stroke,
        )
    } else {
        None
    };

    let clock_rows = build_drm_clock_rows(drm);
    let sensor_rows = build_drm_sensor_rows(drm, ctx.config);
    let metadata_rows = build_drm_metadata_rows(drm);
    let vram = build_drm_vram_model(drm, ctx.config.units.size_standard, &eval);
    let fdinfo_state = build_fdinfo_state(
        ctx.in_flatpak,
        ctx.config.enable_gpu_fdinfo,
        &drm.fdinfo_engines,
        &eval,
    );

    ActiveDrmModel {
        title,
        metadata_subtitle: build_drm_subtitle(drm),
        icon_color: eval.icon,
        accent_border: eval.accent_border,
        driver_badge,
        temp_badge,
        hero_value,
        hero_label,
        hero_color,
        hero_secondary,
        sparkline,
        clock_rows,
        sensor_rows,
        metadata_rows,
        vram,
        fdinfo_enabled: ctx.config.enable_gpu_fdinfo,
        fdinfo_state,
        primary_text: eval.resolved.primary_text,
        secondary_text: eval.resolved.secondary_text,
    }
}

fn build_drm_subtitle(drm: &DrmGpuSnapshot) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(3);
    parts.push(drm_vendor_name(drm.vendor).to_owned());
    let card = drm.card_name.trim();
    if !card.is_empty() {
        parts.push(card.to_owned());
    }
    let bdf = drm.pci_bus_id.trim();
    if !bdf.is_empty() {
        parts.push(fl!("tab-gpu-subtitle-pci", bdf = bdf));
    }
    parts.join(" · ")
}

fn build_drm_clock_rows(drm: &DrmGpuSnapshot) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(5 + drm.gt_freqs.len());

    if let Some(act) = drm.act_freq_mhz {
        rows.push((fl!("tab-gpu-label-actual-clock"), format!("{act} MHz")));
    }
    if let Some(cur) = drm.cur_freq_mhz
        && drm.act_freq_mhz != Some(cur)
    {
        rows.push((fl!("tab-gpu-label-current-clock"), format!("{cur} MHz")));
    }
    if let Some(mclk) = drm.memory_clock_mhz {
        rows.push((fl!("tab-gpu-label-memory-clock"), format!("{mclk} MHz")));
    }
    match (drm.min_freq_mhz, drm.max_freq_mhz) {
        (Some(min), Some(max)) => {
            rows.push((
                fl!("tab-gpu-label-min-max-clock"),
                format!("{min} – {max} MHz"),
            ));
        }
        (Some(min), None) => {
            rows.push((fl!("tab-gpu-label-min-clock"), format!("{min} MHz")));
        }
        (None, Some(max)) => {
            rows.push((fl!("tab-gpu-label-max-clock"), format!("{max} MHz")));
        }
        (None, None) => {}
    }

    if drm.gt_freqs.len() > 1 {
        for gt in &drm.gt_freqs {
            rows.push(format_gt_freq_row(*gt));
        }
    }

    rows
}

fn format_gt_freq_row(gt: DrmGtFreq) -> (String, String) {
    let label = match gt.gt_index {
        0 => fl!("tab-gpu-gt0-render"),
        1 => fl!("tab-gpu-gt1-media"),
        n => fl!("tab-gpu-gt-generic", index = n.to_string()),
    };
    let live = gt.act_freq_mhz.or(gt.cur_freq_mhz);
    let value = match (live, gt.max_freq_mhz) {
        (Some(cur), Some(max)) => format!("{cur} / {max} MHz"),
        (Some(cur), None) => format!("{cur} MHz"),
        (None, Some(max)) => format!("-- / {max} MHz"),
        (None, None) => String::from("-- MHz"),
    };
    (label, value)
}

fn build_drm_sensor_rows(drm: &DrmGpuSnapshot, config: &PulseConfig) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(6);
    if let Some(temp) = drm.temperature_celsius.filter(|v| v.is_finite()) {
        rows.push((
            fl!("tab-gpu-label-temperature"),
            fmt_temp(Some(temp), config.units.temp, 1).to_string(),
        ));
    }
    if let Some(hotspot) = drm.hotspot_temp_celsius.filter(|v| v.is_finite()) {
        rows.push((
            fl!("tab-gpu-label-hotspot-temp"),
            fmt_temp(Some(hotspot), config.units.temp, 1).to_string(),
        ));
    }
    if let Some(mem_temp) = drm.memory_temp_celsius.filter(|v| v.is_finite()) {
        rows.push((
            fl!("tab-gpu-label-memory-temp"),
            fmt_temp(Some(mem_temp), config.units.temp, 1).to_string(),
        ));
    }
    if let Some(watts) = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0) {
        let power_text = match drm.power_limit_watts.filter(|v| v.is_finite() && *v > 0.0) {
            Some(limit) => format!(
                "{} / {}",
                fmt_watts(Some(watts), 1),
                fmt_watts(Some(limit), 0)
            ),
            None => fmt_watts(Some(watts), 1).to_string(),
        };
        rows.push((fl!("tab-gpu-label-power-draw"), power_text));
    } else if let Some(limit) = drm.power_limit_watts.filter(|v| v.is_finite() && *v > 0.0) {
        rows.push((
            fl!("tab-gpu-label-power-limit"),
            fmt_watts(Some(limit), 0).to_string(),
        ));
    }
    match (drm.fan_rpm, drm.fan_pwm_percent.map(|v| v.min(100))) {
        (Some(rpm), Some(pwm)) => {
            rows.push((
                fl!("tab-gpu-label-fan-speed"),
                format!("{} ({pwm}%)", fmt_fan_rpm(Some(rpm))),
            ));
        }
        (Some(rpm), None) => {
            rows.push((
                fl!("tab-gpu-label-fan-speed"),
                fmt_fan_rpm(Some(rpm)).to_string(),
            ));
        }
        (None, Some(pwm)) => {
            rows.push((
                fl!("tab-gpu-label-fan-speed"),
                fmt_percent(Some(f32::from(pwm)), 0).to_string(),
            ));
        }
        (None, None) => {}
    }
    rows
}

fn build_drm_metadata_rows(drm: &DrmGpuSnapshot) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(4);
    let vendor_val = if drm.vendor_id != 0 || drm.device_id != 0 {
        format!(
            "{} ({:04x}:{:04x})",
            drm_vendor_name(drm.vendor),
            drm.vendor_id,
            drm.device_id
        )
    } else {
        drm_vendor_name(drm.vendor).to_owned()
    };
    rows.push((fl!("tab-gpu-label-vendor"), vendor_val));

    if !drm.driver.trim().is_empty() {
        rows.push((fl!("tab-gpu-label-driver"), drm.driver.trim().to_owned()));
    }
    if !drm.card_name.trim().is_empty() {
        rows.push((
            fl!("tab-gpu-label-drm-card"),
            drm.card_name.trim().to_owned(),
        ));
    }
    if !drm.pci_bus_id.trim().is_empty() {
        rows.push((
            fl!("tab-gpu-label-pci-address"),
            drm.pci_bus_id.trim().to_owned(),
        ));
    }
    rows
}

fn build_drm_vram_model(
    drm: &DrmGpuSnapshot,
    standard: SizeStandard,
    eval: &EvaluatedGpuColors,
) -> Option<VramBreakdownModel> {
    let gtt_summary = match (drm.gtt_used_bytes, drm.gtt_total_bytes) {
        (Some(u), Some(t)) if t > 0 => Some(fmt_used_of_total(u, t, standard, 1).to_string()),
        (None, Some(t)) if t > 0 => Some(format!("-- / {}", standard.format_bytes(t, 1))),
        _ => None,
    };

    if let Some(total) = drm.vram_total_bytes.filter(|&t| t > 0) {
        let used = drm.vram_used_bytes;
        let free = used.map(|u| total.saturating_sub(u));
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

        return Some(VramBreakdownModel {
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
            gtt_summary,
            memory_util_text: None,
        });
    }

    if let Some(total) = drm.gtt_total_bytes.filter(|&t| t > 0) {
        let used = drm.gtt_used_bytes;
        let free = used.map(|u| total.saturating_sub(u));
        let ratio = compute_memory_ratio(used, Some(total));
        let fill_color = vram_bar_color(ratio, eval.stroke, &eval.resolved);
        let summary_right = match used {
            Some(u) => fmt_used_of_total(u, total, standard, 1).to_string(),
            None => format!("-- / {}", standard.format_bytes(total, 1)),
        };

        return Some(VramBreakdownModel {
            title: fl!("tab-gpu-label-gtt-memory"),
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
            memory_util_text: None,
        });
    }

    None
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn compare_drm_engines(a: &&DrmEngineUsage, b: &&DrmEngineUsage) -> std::cmp::Ordering {
    drm_engine_sort_rank(&a.name)
        .cmp(&drm_engine_sort_rank(&b.name))
        .then_with(|| a.name.cmp(&b.name))
}

fn build_fdinfo_state(
    in_flatpak: bool,
    enable_gpu_fdinfo: bool,
    engines: &[DrmEngineUsage],
    eval: &EvaluatedGpuColors,
) -> FdinfoState {
    if in_flatpak {
        return FdinfoState::FlatpakIsolated;
    }
    if !enable_gpu_fdinfo {
        return FdinfoState::DisabledOptIn;
    }
    if engines.is_empty() {
        return FdinfoState::EnabledIdle;
    }

    let mut ordered: Vec<&DrmEngineUsage> = engines.iter().collect();
    ordered.sort_unstable_by(compare_drm_engines);

    let rows = ordered
        .into_iter()
        .map(|eng| {
            let busy = if eng.busy_percent.is_finite() {
                eng.busy_percent.clamp(0.0, 100.0)
            } else {
                0.0
            };
            let fill_color = if busy >= 90.0 {
                eval.resolved.critical
            } else if busy >= 75.0 {
                eval.resolved.warn
            } else {
                eval.stroke
            };
            FdinfoEngineRow {
                label: format_drm_engine_name(&eng.name),
                busy_percent: busy,
                busy_text: fmt_percent(Some(busy), 1).to_string(),
                fill_color,
            }
        })
        .collect();

    FdinfoState::EnabledEngines(rows)
}

pub(super) fn build_sleeping_drm_model(
    ctx: &TabContext<'_>,
    drm: &DrmGpuSnapshot,
) -> SleepingGpuModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let is_transitioning = drm.power_state == GpuPowerState::Transitioning;
    let display_name = format_drm_title(drm);

    let mut identity_rows = Vec::with_capacity(6);
    identity_rows.push((fl!("tab-gpu-label-gpu"), display_name.clone()));

    if !drm.card_name.trim().is_empty() {
        identity_rows.push((
            fl!("tab-gpu-label-drm-card"),
            drm.card_name.trim().to_owned(),
        ));
    }
    if !drm.pci_bus_id.trim().is_empty() {
        identity_rows.push((
            fl!("tab-gpu-label-pci-address"),
            drm.pci_bus_id.trim().to_owned(),
        ));
    }
    if !drm.driver.trim().is_empty() {
        identity_rows.push((fl!("tab-gpu-label-driver"), drm.driver.trim().to_owned()));
    }
    if let Some(total) = drm.vram_total_bytes.filter(|&t| t > 0) {
        identity_rows.push((
            fl!("tab-gpu-label-vram-capacity"),
            ctx.config.units.size_standard.format_bytes(total, 0),
        ));
    }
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
            fl!("tab-gpu-drm-waking-note"),
        )
    } else {
        (
            fl!("tab-gpu-status-sleeping-d3"),
            resolved.secondary_text,
            fl!("tab-gpu-status-standby"),
            fl!("tab-gpu-status-code-d3cold"),
            None,
            resolved.secondary_text,
            fl!("tab-gpu-drm-d3-note"),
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

pub(super) fn format_drm_title(drm: &DrmGpuSnapshot) -> String {
    let integrated = is_integrated_drm(drm);
    match drm.vendor {
        GpuVendor::Intel if integrated => fl!("tab-gpu-drm-title-intel-igpu"),
        GpuVendor::Intel => fl!("tab-gpu-drm-title-intel"),
        GpuVendor::Amd if integrated => fl!("tab-gpu-drm-title-amd-apu"),
        GpuVendor::Amd if has_vram(drm) => fl!("tab-gpu-drm-title-amd-dgpu"),
        GpuVendor::Amd => fl!("tab-gpu-drm-title-amd"),
        GpuVendor::Nvidia => fl!("tab-gpu-drm-title-nvidia"),
        GpuVendor::Other(_) => {
            if drm.driver.trim().is_empty() {
                fl!("tab-gpu-drm-title-generic")
            } else {
                fl!("tab-gpu-drm-title-driver", driver = drm.driver.trim())
            }
        }
    }
}

fn drm_engine_sort_rank(raw: &str) -> u8 {
    match raw.trim().to_ascii_lowercase().as_str() {
        "render" | "rcs" => 0,
        "gfx" => 1,
        "compute" | "ccs" => 2,
        "video" | "vcs" | "vcn" | "uvd" => 3,
        "video-enhance" | "vecs" => 4,
        "enc" | "vcn_enc" | "vce" => 5,
        "dec" | "vcn_dec" => 6,
        "jpeg" | "vcn_jpeg" => 7,
        "copy" | "bcs" | "dma" | "sdma" => 8,
        _ => 9,
    }
}

pub(super) fn format_drm_engine_name(raw: &str) -> String {
    let trimmed = raw.trim();
    match trimmed.to_ascii_lowercase().as_str() {
        "render" | "rcs" => fl!("tab-gpu-engine-render"),
        "gfx" => fl!("tab-gpu-engine-graphics"),
        "compute" | "ccs" => fl!("tab-gpu-engine-compute"),
        "video" | "vcs" => fl!("tab-gpu-engine-video"),
        "video-enhance" | "vecs" => fl!("tab-gpu-engine-video-enhance"),
        "copy" | "bcs" => fl!("tab-gpu-engine-copy"),
        "dma" | "sdma" => fl!("tab-gpu-engine-dma-copy"),
        "enc" | "vcn_enc" => fl!("tab-gpu-engine-encode"),
        "dec" | "vcn_dec" => fl!("tab-gpu-engine-decode"),
        "jpeg" | "vcn_jpeg" => fl!("tab-gpu-engine-jpeg"),
        "vcn" => fl!("tab-gpu-engine-video-vcn"),
        "uvd" => fl!("tab-gpu-engine-video-uvd"),
        "vce" => fl!("tab-gpu-engine-encode-vce"),
        _ => {
            let mut out = String::with_capacity(trimmed.len());
            for word in trimmed.split(['-', '_']).filter(|w| !w.is_empty()) {
                if !out.is_empty() {
                    out.push(' ');
                }
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    for up in first.to_uppercase() {
                        out.push(up);
                    }
                    out.push_str(chars.as_str());
                }
            }
            if out.is_empty() {
                fl!("tab-gpu-engine-generic")
            } else {
                out
            }
        }
    }
}

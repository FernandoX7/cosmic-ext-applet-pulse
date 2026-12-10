// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Pure multi-GPU view-model construction for the Overview GPU Bento card.

use pulse_config::{AlertSeverity, MetricThresholdInput, ModuleId, ResolvedModuleColors, Rgba8};
use pulse_telemetry::{DrmGpuSnapshot, GpuPowerState, NvidiaGpuSnapshot};

use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent, fmt_temp, fmt_watts};
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{AreaSparklineConfig, SparklineSeries};
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
};

use super::helpers::{
    build_companion_drm_row, build_drm_clock_bar, build_drm_clock_footer, build_drm_memory_bar,
    build_gpu_sparkline_series, clean_gpu_name, compute_memory_ratio, find_virtual_drm_driver,
    format_drm_primary_title, format_drm_promoted_extra, format_drm_promoted_label,
    format_memory_usage, format_promoted_drm_hero, format_sole_drm_hero, is_awake_gpu,
    select_companion_drm, select_primary_drm, select_primary_nvidia, vram_bar_color,
};

/// High-level multi-GPU display mode chosen purely from the current `SystemSnapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GpuCardMode {
    ActiveNvidia,
    SleepingNvidiaWithIgpu,
    SleepingNvidiaOnly,
    TransitioningNvidiaWithIgpu,
    TransitioningNvidiaOnly,
    ActiveDrm,
    SleepingDrm,
    TransitioningDrm,
    NoGpu,
}

/// Right-aligned pill badge rendered inside `bento_card_header`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HeaderBadge {
    pub(super) label: String,
    pub(super) color: Rgba8,
}

/// VRAM or GTT capacity bar rendered via `thin_progress_bar`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MemoryBarModel {
    pub(super) label: String,
    pub(super) usage_text: String,
    pub(super) ratio: f32,
    pub(super) fill_color: Rgba8,
}

/// Single-line compact companion GPU or metadata footer row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FooterRowModel {
    pub(super) left: String,
    pub(super) right: String,
}

/// Pure, testable view model for the Overview GPU Bento card.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct GpuCardModel {
    #[allow(dead_code)]
    pub(super) mode: GpuCardMode,
    pub(super) icon_color: Rgba8,
    pub(super) accent_border: Option<Rgba8>,
    pub(super) header_badge: Option<HeaderBadge>,
    pub(super) subtitle_left: String,
    pub(super) subtitle_right: Option<String>,
    pub(super) hero_value: String,
    pub(super) hero_color: Rgba8,
    pub(super) hero_secondary: Option<String>,
    pub(super) hero_secondary_color: Rgba8,
    pub(super) sparkline: SparklineSeries,
    pub(super) sparkline_config: AreaSparklineConfig,
    /// Optional GT frequency scale bar rendered when a live DRM iGPU has no busy% sparkline.
    pub(super) clock_bar: Option<MemoryBarModel>,
    pub(super) memory_bar: Option<MemoryBarModel>,
    pub(super) footer_row: Option<FooterRowModel>,
    pub(super) primary_text_color: Rgba8,
    pub(super) secondary_text_color: Rgba8,
    pub(super) a11y_name: String,
    pub(super) a11y_description: String,
}

/// Threshold-aware resolved colors computed from `ctx.module_colors(ModuleId::Gpu, ...)`.
#[derive(Debug, Clone, Copy)]
pub(super) struct EvaluatedGpuColors {
    pub(super) resolved: ResolvedModuleColors,
    pub(super) icon: Rgba8,
    pub(super) stroke: Rgba8,
    pub(super) util_text: Rgba8,
    pub(super) temp_badge: Rgba8,
    pub(super) accent_border: Option<Rgba8>,
}

/// Builds the complete, pure [`GpuCardModel`] from the read-only [`OverviewContext`].
pub(super) fn build_gpu_card_model(ctx: &OverviewContext<'_>) -> GpuCardModel {
    if let Some(nv) = select_primary_nvidia(ctx.snapshot) {
        let companion_drm = select_companion_drm(ctx.snapshot);
        match nv.power_state {
            GpuPowerState::Active | GpuPowerState::Unknown => {
                build_active_nvidia_model(ctx, nv, companion_drm)
            }
            GpuPowerState::SuspendedD3 => {
                build_dormant_nvidia_model(ctx, nv, companion_drm, GpuPowerState::SuspendedD3)
            }
            GpuPowerState::Transitioning => {
                build_dormant_nvidia_model(ctx, nv, companion_drm, GpuPowerState::Transitioning)
            }
        }
    } else if let Some((primary_idx, drm)) = select_primary_drm(ctx.snapshot) {
        let companion_drm = ctx
            .snapshot
            .drm_gpus
            .iter()
            .enumerate()
            .find(|&(i, g)| i != primary_idx && !g.is_virtual_display())
            .map(|(_, g)| g);
        build_sole_drm_model(ctx, drm, companion_drm)
    } else {
        build_no_gpu_model(ctx)
    }
}

/// Evaluates GPU utilization and temperature thresholds (always in °C) via `ctx.module_colors`.
pub(super) fn evaluate_gpu_colors(
    ctx: &OverviewContext<'_>,
    util_pct: Option<f32>,
    temp_c: Option<f32>,
) -> EvaluatedGpuColors {
    let safe_util = util_pct.filter(|v| v.is_finite());
    let safe_temp = temp_c.filter(|v| v.is_finite());

    let util_sev = safe_util.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.gpu_usage.evaluate_high(v)
    });
    let temp_sev = safe_temp.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.gpu_temp_c.evaluate_high(v)
    });
    let overall_sev = util_sev.max(temp_sev);

    let util_metric = safe_util.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.gpu_usage.warn,
            ctx.config.alerts.gpu_usage.critical,
        )
    });
    let temp_metric = safe_temp.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.gpu_temp_c.warn,
            ctx.config.alerts.gpu_temp_c.critical,
        )
    });

    let primary_metric = if temp_sev > util_sev || util_metric.is_none() {
        temp_metric
    } else {
        util_metric
    };

    let merged_ov = merged_module_override(&ctx.config.theme, ModuleId::Gpu);
    let icon_custom_thresh = is_threshold_override(merged_ov.icon.as_ref());
    let stroke_custom_thresh = is_threshold_override(merged_ov.graph_stroke.as_ref());
    let text_custom_thresh = is_threshold_override(merged_ov.primary_text.as_ref());

    let resolved = ctx.module_colors(ModuleId::Gpu, primary_metric);

    let icon = resolve_severity_color(
        resolved.icon,
        resolved.warn,
        resolved.critical,
        overall_sev,
        icon_custom_thresh,
    );
    let stroke = resolve_severity_color(
        resolved.graph_stroke,
        resolved.warn,
        resolved.critical,
        overall_sev,
        stroke_custom_thresh,
    );
    let util_text = if text_custom_thresh {
        if primary_metric == util_metric {
            resolved.primary_text
        } else {
            ctx.module_colors(ModuleId::Gpu, util_metric).primary_text
        }
    } else {
        resolve_severity_color(
            resolved.primary_text,
            resolved.warn,
            resolved.critical,
            util_sev,
            false,
        )
    };
    let temp_badge = if text_custom_thresh {
        if primary_metric == temp_metric {
            resolved.primary_text
        } else {
            ctx.module_colors(ModuleId::Gpu, temp_metric).primary_text
        }
    } else if icon_custom_thresh {
        if primary_metric == temp_metric {
            resolved.icon
        } else {
            ctx.module_colors(ModuleId::Gpu, temp_metric).icon
        }
    } else {
        resolve_severity_color(
            resolved.icon,
            resolved.warn,
            resolved.critical,
            temp_sev,
            false,
        )
    };
    let accent_border = severity_border(overall_sev, resolved);

    EvaluatedGpuColors {
        resolved,
        icon,
        stroke,
        util_text,
        temp_badge,
        accent_border,
    }
}

fn build_active_nvidia_model(
    ctx: &OverviewContext<'_>,
    nv: &NvidiaGpuSnapshot,
    companion_drm: Option<&DrmGpuSnapshot>,
) -> GpuCardModel {
    let gpu_name = clean_gpu_name(&nv.name);
    #[allow(clippy::cast_precision_loss)]
    let util_pct = nv.gpu_util_percent.map(|v| (v as f32).clamp(0.0, 100.0));
    let temp_c = nv.temperature_celsius.filter(|v| v.is_finite());

    let eval = evaluate_gpu_colors(ctx, util_pct, temp_c);
    let temp_str = fmt_temp(temp_c, ctx.config.units.temp, 0).to_string();
    let header_badge = temp_c.map(|_| HeaderBadge {
        label: temp_str.clone(),
        color: eval.temp_badge,
    });

    let hero_value = fmt_percent(util_pct, 0).to_string();
    let watts_opt = nv
        .power_draw_watts
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|w| fmt_watts(Some(w), 0).to_string());
    let watts_str = watts_opt.clone().unwrap_or_else(|| String::from("--W"));

    let has_vram_cap = nv.vram_total_bytes.is_some_and(|t| t > 0);
    let vram_ratio = compute_memory_ratio(nv.vram_used_bytes, nv.vram_total_bytes);
    let vram_text = format_memory_usage(
        nv.vram_used_bytes,
        nv.vram_total_bytes,
        ctx.config.units.size_standard,
    );
    let vram_fill = vram_bar_color(vram_ratio, eval.stroke, &eval.resolved);

    let sparkline = build_gpu_sparkline_series(ctx.history_60s, util_pct, true);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(eval.resolved);
    sparkline_config.stroke = eval.stroke;

    let footer_row = companion_drm.map(|drm| build_companion_drm_row(drm, ctx.config));

    let a11y_name = fl!("overview-gpu-a11y-name-named", name = gpu_name.as_str());
    let a11y_description = if let Some(ref igpu) = footer_row {
        fl!(
            "overview-gpu-a11y-active-nvidia-hybrid",
            name = gpu_name.as_str(),
            usage = hero_value.as_str(),
            temp = temp_str.as_str(),
            power = watts_str.as_str(),
            vram = vram_text.as_str(),
            companion = igpu.left.as_str(),
            companion_status = igpu.right.as_str()
        )
    } else {
        fl!(
            "overview-gpu-a11y-active-nvidia",
            name = gpu_name.as_str(),
            usage = hero_value.as_str(),
            temp = temp_str.as_str(),
            power = watts_str.as_str(),
            vram = vram_text.as_str()
        )
    };

    GpuCardModel {
        mode: GpuCardMode::ActiveNvidia,
        icon_color: eval.icon,
        accent_border: eval.accent_border,
        header_badge,
        subtitle_left: gpu_name,
        subtitle_right: None,
        hero_value,
        hero_color: eval.util_text,
        hero_secondary: watts_opt,
        hero_secondary_color: eval.resolved.secondary_text,
        sparkline,
        sparkline_config,
        clock_bar: None,
        memory_bar: has_vram_cap.then(|| MemoryBarModel {
            label: fl!("overview-gpu-vram"),
            usage_text: vram_text,
            ratio: vram_ratio,
            fill_color: vram_fill,
        }),
        footer_row,
        primary_text_color: eval.resolved.primary_text,
        secondary_text_color: eval.resolved.secondary_text,
        a11y_name,
        a11y_description,
    }
}

fn build_dormant_nvidia_model(
    ctx: &OverviewContext<'_>,
    nv: &NvidiaGpuSnapshot,
    companion_drm: Option<&DrmGpuSnapshot>,
    state: GpuPowerState,
) -> GpuCardModel {
    let gpu_name = clean_gpu_name(&nv.name);
    let is_transitioning = state == GpuPowerState::Transitioning;
    if let Some(igpu) = companion_drm.filter(|drm| is_awake_gpu(drm.power_state)) {
        build_dormant_nvidia_with_igpu(ctx, gpu_name, igpu, is_transitioning)
    } else {
        build_dormant_nvidia_only(ctx, gpu_name, nv, is_transitioning)
    }
}

fn build_dormant_nvidia_with_igpu(
    ctx: &OverviewContext<'_>,
    gpu_name: String,
    igpu: &DrmGpuSnapshot,
    is_transitioning: bool,
) -> GpuCardModel {
    let igpu_util = igpu.gpu_busy_percent.filter(|v| v.is_finite());
    let igpu_temp = igpu.temperature_celsius.filter(|v| v.is_finite());
    let eval = evaluate_gpu_colors(ctx, igpu_util, igpu_temp);

    let badge = if is_transitioning {
        HeaderBadge {
            label: fl!("overview-gpu-status-waking"),
            color: eval.resolved.warn,
        }
    } else {
        HeaderBadge {
            label: fl!("overview-gpu-status-sleeping-d3"),
            color: eval.resolved.secondary_text,
        }
    };

    let (hero_value, hero_color, hero_secondary, hero_secondary_color) =
        format_promoted_drm_hero(igpu, ctx.config, &eval);

    let sparkline = build_gpu_sparkline_series(ctx.history_60s, igpu_util, false);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(eval.resolved);
    sparkline_config.stroke = eval.stroke;
    let clock_bar = sparkline
        .is_empty()
        .then(|| build_drm_clock_bar(igpu, &eval))
        .flatten();

    let igpu_label = format_drm_promoted_label(igpu);
    let igpu_extra = format_drm_promoted_extra(igpu, ctx.config, igpu_util.is_some());

    let state_phrase = if is_transitioning {
        fl!("overview-gpu-a11y-state-waking-d3")
    } else {
        fl!("overview-gpu-a11y-state-sleeping-d3")
    };
    let a11y_name = fl!("overview-gpu-a11y-name-named", name = gpu_name.as_str());
    let a11y_description = if let Some(ref sec) = hero_secondary {
        fl!(
            "overview-gpu-a11y-dormant-hybrid-detail",
            name = gpu_name.as_str(),
            state = state_phrase,
            igpu = igpu_label.as_str(),
            value = hero_value.as_str(),
            detail = sec.as_str()
        )
    } else {
        fl!(
            "overview-gpu-a11y-dormant-hybrid",
            name = gpu_name.as_str(),
            state = state_phrase,
            igpu = igpu_label.as_str(),
            value = hero_value.as_str()
        )
    };

    GpuCardModel {
        mode: if is_transitioning {
            GpuCardMode::TransitioningNvidiaWithIgpu
        } else {
            GpuCardMode::SleepingNvidiaWithIgpu
        },
        icon_color: if is_transitioning {
            eval.resolved.warn
        } else {
            eval.icon
        },
        accent_border: eval.accent_border,
        header_badge: Some(badge),
        subtitle_left: gpu_name,
        subtitle_right: Some(fl!("overview-gpu-tag-dgpu")),
        hero_value,
        hero_color,
        hero_secondary,
        hero_secondary_color,
        sparkline,
        sparkline_config,
        clock_bar,
        memory_bar: None,
        footer_row: Some(FooterRowModel {
            left: igpu_label,
            right: igpu_extra,
        }),
        primary_text_color: eval.resolved.primary_text,
        secondary_text_color: eval.resolved.secondary_text,
        a11y_name,
        a11y_description,
    }
}

fn build_dormant_nvidia_only(
    ctx: &OverviewContext<'_>,
    gpu_name: String,
    nv: &NvidiaGpuSnapshot,
    is_transitioning: bool,
) -> GpuCardModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let (mode, badge, icon_color, hero_value, footer_right, state_phrase) = if is_transitioning {
        (
            GpuCardMode::TransitioningNvidiaOnly,
            HeaderBadge {
                label: fl!("overview-gpu-status-waking"),
                color: resolved.warn,
            },
            resolved.warn,
            fl!("overview-gpu-status-waking"),
            fl!("overview-gpu-status-resuming"),
            fl!("overview-gpu-a11y-state-waking-d3"),
        )
    } else {
        (
            GpuCardMode::SleepingNvidiaOnly,
            HeaderBadge {
                label: fl!("overview-gpu-status-sleeping-d3"),
                color: resolved.secondary_text,
            },
            resolved.secondary_text,
            fl!("overview-gpu-status-standby"),
            String::from("D3cold"),
            fl!("overview-gpu-a11y-state-sleeping-d3"),
        )
    };

    let hero_secondary = nv
        .vram_total_bytes
        .filter(|&total| total > 0)
        .map(|total| fmt_bytes_compact(total, ctx.config.units.size_standard, 0).to_string());

    let mut sparkline_config = AreaSparklineConfig::from_module_colors(resolved);
    sparkline_config.stroke = resolved.secondary_text;

    let a11y_name = fl!("overview-gpu-a11y-name-named", name = gpu_name.as_str());
    let a11y_description = fl!(
        "overview-gpu-a11y-dormant",
        name = gpu_name.as_str(),
        state = state_phrase
    );

    GpuCardModel {
        mode,
        icon_color,
        accent_border: None,
        header_badge: Some(badge),
        subtitle_left: gpu_name,
        subtitle_right: Some(fl!("overview-gpu-tag-dgpu")),
        hero_value,
        hero_color: if is_transitioning {
            resolved.warn
        } else {
            resolved.secondary_text
        },
        hero_secondary,
        hero_secondary_color: resolved.secondary_text,
        sparkline: SparklineSeries::empty(),
        sparkline_config,
        clock_bar: None,
        memory_bar: None,
        footer_row: Some(FooterRowModel {
            left: fl!("overview-gpu-runtime-pm"),
            right: footer_right,
        }),
        primary_text_color: resolved.primary_text,
        secondary_text_color: resolved.secondary_text,
        a11y_name,
        a11y_description,
    }
}

fn build_sole_drm_model(
    ctx: &OverviewContext<'_>,
    drm: &DrmGpuSnapshot,
    companion_drm: Option<&DrmGpuSnapshot>,
) -> GpuCardModel {
    let drm_title = format_drm_primary_title(drm);
    let card_tag = (!drm.card_name.is_empty()).then(|| drm.card_name.clone());

    if !is_awake_gpu(drm.power_state) {
        return build_dormant_drm_model(ctx, drm, &drm_title, card_tag);
    }

    let util_pct = drm.gpu_busy_percent.filter(|v| v.is_finite());
    let temp_c = drm.temperature_celsius.filter(|v| v.is_finite());
    let eval = evaluate_gpu_colors(ctx, util_pct, temp_c);

    let header_badge = if let Some(t) = temp_c {
        Some(HeaderBadge {
            label: fmt_temp(Some(t), ctx.config.units.temp, 0).to_string(),
            color: eval.temp_badge,
        })
    } else if let Some(w) = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0) {
        Some(HeaderBadge {
            label: fmt_watts(Some(w), 0).to_string(),
            color: eval.resolved.secondary_text,
        })
    } else if !drm.driver.is_empty() {
        Some(HeaderBadge {
            label: drm.driver.clone(),
            color: eval.resolved.secondary_text,
        })
    } else {
        None
    };

    let (hero_value, hero_color, hero_secondary) = format_sole_drm_hero(drm, &eval);
    let sparkline = build_gpu_sparkline_series(ctx.history_60s, util_pct, util_pct.is_some());
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(eval.resolved);
    sparkline_config.stroke = eval.stroke;
    let clock_bar = sparkline
        .is_empty()
        .then(|| build_drm_clock_bar(drm, &eval))
        .flatten();

    let memory_bar = build_drm_memory_bar(drm, ctx.config.units.size_standard, &eval);
    let footer_row = if let Some(other) = companion_drm {
        Some(build_companion_drm_row(other, ctx.config))
    } else if memory_bar.is_none() {
        Some(build_drm_clock_footer(drm))
    } else {
        None
    };

    let mut a11y_parts = Vec::with_capacity(4);
    a11y_parts.push(fl!(
        "overview-gpu-a11y-active-drm",
        name = drm_title.as_str(),
        value = hero_value.as_str()
    ));
    if let Some(ref badge) = header_badge
        && temp_c.is_some()
    {
        a11y_parts.push(badge.label.clone());
    }
    if let Some(ref sec) = hero_secondary {
        a11y_parts.push(sec.clone());
    }
    if let Some(ref mem) = memory_bar {
        a11y_parts.push(fl!(
            "overview-gpu-a11y-memory",
            label = mem.label.as_str(),
            usage = mem.usage_text.as_str()
        ));
    }
    let a11y_description = fl!(
        "overview-gpu-a11y-open-tab",
        summary = a11y_parts.join(", ")
    );

    GpuCardModel {
        mode: GpuCardMode::ActiveDrm,
        icon_color: eval.icon,
        accent_border: eval.accent_border,
        header_badge,
        subtitle_left: drm_title.clone(),
        subtitle_right: card_tag,
        hero_value,
        hero_color,
        hero_secondary,
        hero_secondary_color: eval.resolved.secondary_text,
        sparkline,
        sparkline_config,
        clock_bar,
        memory_bar,
        footer_row,
        primary_text_color: eval.resolved.primary_text,
        secondary_text_color: eval.resolved.secondary_text,
        a11y_name: fl!("overview-gpu-a11y-name-named", name = drm_title.as_str()),
        a11y_description,
    }
}

fn build_dormant_drm_model(
    ctx: &OverviewContext<'_>,
    drm: &DrmGpuSnapshot,
    drm_title: &str,
    card_tag: Option<String>,
) -> GpuCardModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let is_transitioning = drm.power_state == GpuPowerState::Transitioning;
    let badge = if is_transitioning {
        HeaderBadge {
            label: fl!("overview-gpu-status-waking"),
            color: resolved.warn,
        }
    } else {
        HeaderBadge {
            label: fl!("overview-gpu-status-sleeping-d3"),
            color: resolved.secondary_text,
        }
    };
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(resolved);
    sparkline_config.stroke = resolved.secondary_text;

    let state_phrase = if is_transitioning {
        fl!("overview-gpu-a11y-state-waking-d3")
    } else {
        fl!("overview-gpu-a11y-state-sleeping-d3")
    };

    GpuCardModel {
        mode: if is_transitioning {
            GpuCardMode::TransitioningDrm
        } else {
            GpuCardMode::SleepingDrm
        },
        icon_color: if is_transitioning {
            resolved.warn
        } else {
            resolved.secondary_text
        },
        accent_border: None,
        header_badge: Some(badge),
        subtitle_left: drm_title.to_owned(),
        subtitle_right: card_tag,
        hero_value: if is_transitioning {
            fl!("overview-gpu-status-waking")
        } else {
            fl!("overview-gpu-status-standby")
        },
        hero_color: if is_transitioning {
            resolved.warn
        } else {
            resolved.secondary_text
        },
        hero_secondary: None,
        hero_secondary_color: resolved.secondary_text,
        sparkline: SparklineSeries::empty(),
        sparkline_config,
        clock_bar: None,
        memory_bar: None,
        footer_row: Some(FooterRowModel {
            left: fl!("overview-gpu-runtime-pm"),
            right: if is_transitioning {
                fl!("overview-gpu-status-resuming")
            } else {
                String::from("D3cold")
            },
        }),
        primary_text_color: resolved.primary_text,
        secondary_text_color: resolved.secondary_text,
        a11y_name: fl!("overview-gpu-a11y-name-named", name = drm_title),
        a11y_description: fl!(
            "overview-gpu-a11y-dormant",
            name = drm_title,
            state = state_phrase
        ),
    }
}

fn build_no_gpu_model(ctx: &OverviewContext<'_>) -> GpuCardModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(resolved);
    sparkline_config.stroke = resolved.secondary_text;
    let virtual_driver = find_virtual_drm_driver(ctx.snapshot);
    let (subtitle_left, hero_value, footer_right) = if let Some(drv) = virtual_driver {
        (
            fl!("overview-gpu-software-display"),
            fl!("overview-gpu-software-display"),
            drv.to_owned(),
        )
    } else {
        (
            fl!("overview-gpu-no-supported"),
            fl!("overview-gpu-none-detected"),
            fl!("overview-gpu-unavailable"),
        )
    };

    GpuCardModel {
        mode: GpuCardMode::NoGpu,
        icon_color: resolved.secondary_text,
        accent_border: None,
        header_badge: Some(HeaderBadge {
            label: fl!("common-none"),
            color: resolved.secondary_text,
        }),
        subtitle_left,
        subtitle_right: None,
        hero_value,
        hero_color: resolved.secondary_text,
        hero_secondary: None,
        hero_secondary_color: resolved.secondary_text,
        sparkline: SparklineSeries::empty(),
        sparkline_config,
        clock_bar: None,
        memory_bar: None,
        footer_row: Some(FooterRowModel {
            left: String::from("NVML / DRM"),
            right: footer_right,
        }),
        primary_text_color: resolved.primary_text,
        secondary_text_color: resolved.secondary_text,
        a11y_name: fl!("overview-gpu-a11y-name"),
        a11y_description: fl!("overview-gpu-a11y-none"),
    }
}

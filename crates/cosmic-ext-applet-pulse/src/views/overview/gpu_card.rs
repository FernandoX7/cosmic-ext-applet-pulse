// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card: Multi-GPU telemetry (NVIDIA NVML + Intel/AMD DRM),
//! PCI D3cold sleep awareness, 60s sparkline, and VRAM/GTT usage bar.

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, MetricThresholdInput, ModuleId, PulseConfig, ResolvedModuleColors,
    Rgba8, SizeStandard, TabId,
};
use pulse_telemetry::{
    DrmGpuSnapshot, GpuPowerState, GpuVendor, HistoryPoint, NvidiaGpuSnapshot, SystemSnapshot,
};

use crate::applet::Message;
use crate::fl;
use crate::format::{
    fmt_bytes_compact, fmt_gpu_freq_mhz, fmt_percent, fmt_temp, fmt_used_of_total, fmt_watts,
};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    AreaSparklineConfig, SparklineSeries, ThinProgressBarConfig, area_sparkline, thin_progress_bar,
};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, rgba8_to_color, status_badge,
};

/// Maximum characters preserved in the single-line GPU model subtitle (`184 px` inner width).
const MAX_GPU_NAME_CHARS: usize = 26;

/// VRAM usage ratio at which the progress bar switches to warning tint.
const VRAM_WARN_RATIO: f32 = 0.80;

/// VRAM usage ratio at which the progress bar switches to critical tint.
const VRAM_CRIT_RATIO: f32 = 0.92;

/// High-level multi-GPU display mode chosen purely from the current [`SystemSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GpuCardMode {
    /// Active (or unknown runtime-PM desktop) NVIDIA dGPU as primary.
    ActiveNvidia,
    /// Sleeping NVIDIA dGPU (`SuspendedD3`) with a live Intel/AMD iGPU promoted prominently.
    SleepingNvidiaWithIgpu,
    /// Sleeping NVIDIA dGPU (`SuspendedD3`) with no awake companion GPU.
    SleepingNvidiaOnly,
    /// Resuming/transitioning NVIDIA dGPU (`Waking…`) with a live companion iGPU.
    TransitioningNvidiaWithIgpu,
    /// Resuming/transitioning NVIDIA dGPU (`Waking…`) with no awake companion GPU.
    TransitioningNvidiaOnly,
    /// Active (or unknown runtime-PM) Intel/AMD/other DRM GPU as sole/primary GPU.
    ActiveDrm,
    /// Sole/primary DRM GPU currently suspended in D3.
    SleepingDrm,
    /// Sole/primary DRM GPU currently transitioning power states.
    TransitioningDrm,
    /// Neither NVML nor DRM GPUs were detected in the snapshot.
    NoGpu,
}

/// Right-aligned pill badge rendered inside [`bento_card_header`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct HeaderBadge {
    label: String,
    color: Rgba8,
}

/// VRAM or GTT capacity bar rendered via [`thin_progress_bar`] (`&ctx.caches.gpu_vram_bar`).
#[derive(Debug, Clone, PartialEq)]
struct MemoryBarModel {
    label: String,
    usage_text: String,
    ratio: f32,
    fill_color: Rgba8,
}

/// Single-line compact companion GPU or metadata footer row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FooterRowModel {
    left: String,
    right: String,
}

/// Pure, testable view model for the Overview GPU Bento card.
#[derive(Debug, Clone, PartialEq)]
struct GpuCardModel {
    mode: GpuCardMode,
    icon_color: Rgba8,
    accent_border: Option<Rgba8>,
    header_badge: Option<HeaderBadge>,
    subtitle_left: String,
    subtitle_right: Option<String>,
    hero_value: String,
    hero_color: Rgba8,
    hero_secondary: Option<String>,
    hero_secondary_color: Rgba8,
    sparkline: SparklineSeries,
    sparkline_config: AreaSparklineConfig,
    memory_bar: Option<MemoryBarModel>,
    footer_row: Option<FooterRowModel>,
    primary_text_color: Rgba8,
    secondary_text_color: Rgba8,
    a11y_name: String,
    a11y_description: String,
}

/// Threshold-aware resolved colors computed from `ctx.module_colors(ModuleId::Gpu, ...)`.
#[derive(Debug, Clone, Copy)]
struct EvaluatedGpuColors {
    resolved: ResolvedModuleColors,
    icon: Rgba8,
    stroke: Rgba8,
    util_text: Rgba8,
    temp_badge: Rgba8,
    accent_border: Option<Rgba8>,
}

/// Renders the Overview GPU Bento card (clicking selects [`TabId::Gpu`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let model = build_gpu_card_model(ctx);
    let right_badge = model
        .header_badge
        .as_ref()
        .map(|badge| status_badge(badge.label.clone(), badge.color));

    // Balance total card height flush with Row 1's `cpu_card` across hybrid, single-GPU,
    // and D3cold layouts (`sparkline + optional VRAM bar + optional companion row == 75 px`).
    let sparkline_height = match (model.memory_bar.is_some(), model.footer_row.is_some()) {
        (true, true) => 29.0,
        (true, false) => 48.0,
        (false, true) => 56.0,
        (false, false) => 75.0,
    };

    let mut content = widget::column::with_capacity(6)
        .spacing(5)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Gpu,
            model.icon_color,
            fl!("overview-gpu-title"),
            right_badge,
        ))
        .push(render_subtitle_row(&model))
        .push(render_hero_row(&model))
        .push(area_sparkline(
            &model.sparkline,
            &model.sparkline_config,
            &ctx.caches.gpu_sparkline,
            Length::Fill,
            sparkline_height,
        ));

    if let Some(ref mem_bar) = model.memory_bar {
        content = content.push(render_memory_bar(mem_bar, &model, &ctx.caches.gpu_vram_bar));
    }

    if let Some(ref footer) = model.footer_row {
        content = content.push(render_footer_row(footer, &model));
    }

    bento_card_button_with_accent(
        content,
        model.a11y_name,
        model.a11y_description,
        model.accent_border,
        Message::SelectTab(TabId::Gpu),
    )
    .into()
}

fn render_subtitle_row<'a>(model: &GpuCardModel) -> Element<'a, Message> {
    if let Some(ref right) = model.subtitle_right {
        widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(single_line_text(
                model.subtitle_left.clone(),
                10.5,
                model.secondary_text_color,
                false,
            ))
            .push(widget::space::horizontal().width(Length::Fill))
            .push(single_line_text(
                right.clone(),
                10.5,
                model.secondary_text_color,
                false,
            ))
            .into()
    } else {
        single_line_text(
            model.subtitle_left.clone(),
            10.5,
            model.secondary_text_color,
            false,
        )
    }
}

fn render_hero_row<'a>(model: &GpuCardModel) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(3)
        .align_y(Alignment::End)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::title4(model.hero_value.clone())
                .size(22.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(model.hero_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref secondary) = model.hero_secondary {
        row = row.push(single_line_text(
            secondary.clone(),
            11.5,
            model.hero_secondary_color,
            true,
        ));
    }
    row.into()
}

fn render_memory_bar<'a>(
    mem_bar: &MemoryBarModel,
    model: &GpuCardModel,
    cache: &'a cosmic::iced::widget::canvas::Cache,
) -> Element<'a, Message> {
    let mem_header = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(
            mem_bar.label.clone(),
            10.5,
            model.secondary_text_color,
            false,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(single_line_text(
            mem_bar.usage_text.clone(),
            10.5,
            model.primary_text_color,
            true,
        ));

    widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(mem_header)
        .push(thin_progress_bar(
            ThinProgressBarConfig::simple(
                mem_bar.ratio,
                mem_bar.fill_color,
                model.secondary_text_color,
            ),
            cache,
            Length::Fill,
            5.0,
        ))
        .into()
}

fn render_footer_row<'a>(footer: &FooterRowModel, model: &GpuCardModel) -> Element<'a, Message> {
    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text(
            footer.left.clone(),
            10.5,
            model.secondary_text_color,
            false,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(single_line_text(
            footer.right.clone(),
            10.5,
            model.primary_text_color,
            true,
        ))
        .into()
}

/// Renders a single-line, non-wrapping colored caption/readout without extra container wrappers.
fn single_line_text<'a>(
    text: impl Into<String>,
    size_px: f32,
    color: Rgba8,
    mono: bool,
) -> Element<'a, Message> {
    let mut t = widget::text::caption(text.into())
        .size(size_px)
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)));
    if mono {
        t = t.font(font::mono());
    }
    t.into()
}

// ============================================================================
// Pure Multi-GPU View Model Construction
// ============================================================================

/// Builds the complete, pure [`GpuCardModel`] from the read-only [`OverviewContext`].
///
/// Strictly read-only: reads exclusively from `ctx.snapshot` and `ctx.history_60s` and
/// never triggers any hardware or NVML calls.
fn build_gpu_card_model(ctx: &OverviewContext<'_>) -> GpuCardModel {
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
            .find(|&(i, _)| i != primary_idx)
            .map(|(_, g)| g);
        build_sole_drm_model(ctx, drm, companion_drm)
    } else {
        build_no_gpu_model(ctx)
    }
}

/// Selects the primary NVIDIA GPU (preferring an active one on multi-dGPU hosts).
fn select_primary_nvidia(snap: &SystemSnapshot) -> Option<&NvidiaGpuSnapshot> {
    snap.nvidia_gpus
        .iter()
        .find(|g| {
            matches!(
                g.power_state,
                GpuPowerState::Active | GpuPowerState::Unknown
            )
        })
        .or_else(|| {
            snap.nvidia_gpus
                .iter()
                .find(|g| g.power_state == GpuPowerState::Transitioning)
        })
        .or_else(|| snap.nvidia_gpus.first())
}

/// Selects the best companion Intel/AMD iGPU when an NVIDIA dGPU is present.
fn select_companion_drm(snap: &SystemSnapshot) -> Option<&DrmGpuSnapshot> {
    snap.drm_gpus
        .iter()
        .find(|g| is_awake(g.power_state) && is_integrated_drm(g))
        .or_else(|| snap.drm_gpus.iter().find(|g| is_awake(g.power_state)))
        .or_else(|| snap.drm_gpus.first())
}

/// Selects the primary DRM GPU on hosts without NVIDIA GPUs.
fn select_primary_drm(snap: &SystemSnapshot) -> Option<(usize, &DrmGpuSnapshot)> {
    // Prefer an awake discrete DRM card with dedicated VRAM when multiple DRM cards exist;
    // otherwise pick the first awake card, falling back to `drm_gpus[0]`.
    if snap.drm_gpus.len() > 1
        && let Some(found) = snap
            .drm_gpus
            .iter()
            .enumerate()
            .find(|(_, g)| is_awake(g.power_state) && !is_integrated_drm(g) && has_vram(g))
    {
        return Some(found);
    }
    snap.drm_gpus
        .iter()
        .enumerate()
        .find(|(_, g)| is_awake(g.power_state))
        .or_else(|| snap.drm_gpus.first().map(|g| (0, g)))
}

const fn is_awake(state: GpuPowerState) -> bool {
    matches!(state, GpuPowerState::Active | GpuPowerState::Unknown)
}

fn is_integrated_drm(gpu: &DrmGpuSnapshot) -> bool {
    matches!(gpu.driver.as_str(), "i915" | "xe")
}

fn has_vram(gpu: &DrmGpuSnapshot) -> bool {
    gpu.vram_total_bytes.is_some_and(|total| total > 0)
}

/// Evaluates GPU utilization and temperature thresholds (always in °C) via `ctx.module_colors`.
fn evaluate_gpu_colors(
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

    let merged_ov = ctx
        .config
        .theme
        .module_overrides
        .get(&ModuleId::Gpu)
        .map_or_else(
            || ctx.config.theme.global_override.clone(),
            |ov| ov.merge_over(&ctx.config.theme.global_override),
        );
    let icon_custom_thresh = matches!(merged_ov.icon, Some(ColorSpec::Threshold { .. }));
    let stroke_custom_thresh = matches!(merged_ov.graph_stroke, Some(ColorSpec::Threshold { .. }));
    let text_custom_thresh = matches!(merged_ov.primary_text, Some(ColorSpec::Threshold { .. }));

    let resolved = ctx.module_colors(ModuleId::Gpu, primary_metric);

    let icon = if icon_custom_thresh {
        resolved.icon
    } else {
        severity_color(resolved.icon, &resolved, overall_sev)
    };
    let stroke = if stroke_custom_thresh {
        resolved.graph_stroke
    } else {
        severity_color(resolved.graph_stroke, &resolved, overall_sev)
    };
    let util_text = if text_custom_thresh {
        if primary_metric == util_metric {
            resolved.primary_text
        } else {
            ctx.module_colors(ModuleId::Gpu, util_metric).primary_text
        }
    } else {
        severity_color(resolved.primary_text, &resolved, util_sev)
    };
    // Match `cpu_card` by tinting normal temperature badges with module accent (`resolved.icon`)
    // while elevating to `warn`/`critical` and honoring custom `ColorSpec::Threshold` overrides.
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
        severity_color(resolved.icon, &resolved, temp_sev)
    };
    let accent_border = match overall_sev {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(resolved.warn),
        AlertSeverity::Critical => Some(resolved.critical),
    };

    EvaluatedGpuColors {
        resolved,
        icon,
        stroke,
        util_text,
        temp_badge,
        accent_border,
    }
}

const fn severity_color(
    base: Rgba8,
    resolved: &ResolvedModuleColors,
    severity: AlertSeverity,
) -> Rgba8 {
    match severity {
        AlertSeverity::Normal => base,
        AlertSeverity::Warn => resolved.warn,
        AlertSeverity::Critical => resolved.critical,
    }
}

/// Builds the active NVIDIA dGPU view model (with optional companion Intel/AMD iGPU row).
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
    let header_badge = Some(HeaderBadge {
        label: temp_str.clone(),
        color: if temp_c.is_some() {
            eval.temp_badge
        } else {
            eval.resolved.secondary_text
        },
    });

    let hero_value = fmt_percent(util_pct, 0).to_string();
    let watts_str = fmt_watts(nv.power_draw_watts, 0).to_string();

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
        hero_secondary: Some(watts_str),
        hero_secondary_color: eval.resolved.secondary_text,
        sparkline,
        sparkline_config,
        memory_bar: Some(MemoryBarModel {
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

/// Builds the sleeping (`SuspendedD3`) or resuming (`Transitioning`) NVIDIA dGPU model.
///
/// Never displays fake zero utilization/temp/wattage/VRAM usage for the dormant dGPU, and
/// promotes live Intel/AMD iGPU metrics prominently whenever an awake iGPU is present.
fn build_dormant_nvidia_model(
    ctx: &OverviewContext<'_>,
    nv: &NvidiaGpuSnapshot,
    companion_drm: Option<&DrmGpuSnapshot>,
    state: GpuPowerState,
) -> GpuCardModel {
    let gpu_name = clean_gpu_name(&nv.name);
    let is_transitioning = state == GpuPowerState::Transitioning;
    if let Some(igpu) = companion_drm.filter(|drm| is_awake(drm.power_state)) {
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

    // Only populate sparkline from history when the promoted iGPU actually reports busy %,
    // avoiding stale dGPU spikes or fake zero curves when Intel fdinfo is off.
    let sparkline = build_gpu_sparkline_series(ctx.history_60s, igpu_util, false);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(eval.resolved);
    sparkline_config.stroke = eval.stroke;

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
        // Do not bind promoted iGPU memory to `gpu_vram_bar` while NVIDIA is present,
        // because `OverviewChartCaches` fingerprints `gpu_vram_bar` against `nvidia_gpus[0]`.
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

    // Surface static cached VRAM capacity if known (never fake 0/total usage).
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

/// Builds the sole/primary Intel or AMD DRM GPU model (when no NVIDIA GPU is present).
fn build_sole_drm_model(
    ctx: &OverviewContext<'_>,
    drm: &DrmGpuSnapshot,
    companion_drm: Option<&DrmGpuSnapshot>,
) -> GpuCardModel {
    let drm_title = format_drm_primary_title(drm);
    let card_tag = (!drm.card_name.is_empty()).then(|| drm.card_name.clone());

    if !is_awake(drm.power_state) {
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

/// Builds the graceful fallback model when zero GPUs are detected.
fn build_no_gpu_model(ctx: &OverviewContext<'_>) -> GpuCardModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(resolved);
    sparkline_config.stroke = resolved.secondary_text;

    GpuCardModel {
        mode: GpuCardMode::NoGpu,
        icon_color: resolved.secondary_text,
        accent_border: None,
        header_badge: Some(HeaderBadge {
            label: fl!("common-none"),
            color: resolved.secondary_text,
        }),
        subtitle_left: fl!("overview-gpu-no-supported"),
        subtitle_right: None,
        hero_value: fl!("overview-gpu-none-detected"),
        hero_color: resolved.secondary_text,
        hero_secondary: None,
        hero_secondary_color: resolved.secondary_text,
        sparkline: SparklineSeries::empty(),
        sparkline_config,
        memory_bar: None,
        footer_row: Some(FooterRowModel {
            left: String::from("NVML / DRM"),
            right: fl!("overview-gpu-unavailable"),
        }),
        primary_text_color: resolved.primary_text,
        secondary_text_color: resolved.secondary_text,
        a11y_name: fl!("overview-gpu-a11y-name"),
        a11y_description: fl!("overview-gpu-a11y-none"),
    }
}

// ============================================================================
// Formatting & Telemetry Extraction Helpers
// ============================================================================

/// Cleans noisy NVIDIA / vendor marketing strings so they fit cleanly on one `184 px` line.
///
/// Examples:
/// - `"NVIDIA GeForce RTX 5070 Ti Laptop GPU"` -> `"RTX 5070 Ti Laptop"`
/// - `"NVIDIA GeForce RTX 4090"` -> `"RTX 4090"`
/// - `"NVIDIA GPU"` -> `"NVIDIA GPU"`
fn clean_gpu_name(raw: &str) -> String {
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

    truncate_chars(&cleaned, MAX_GPU_NAME_CHARS)
}

fn starts_with_ascii_ci(haystack: &str, needle: &str) -> bool {
    haystack
        .get(..needle.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(needle))
}

fn strip_prefix_ascii_ci<'a>(haystack: &'a str, prefix: &str) -> Option<&'a str> {
    if starts_with_ascii_ci(haystack, prefix) {
        haystack.get(prefix.len()..)
    } else {
        None
    }
}

fn strip_suffix_ascii_ci<'a>(haystack: &'a str, suffix: &str) -> Option<&'a str> {
    let start = haystack.len().checked_sub(suffix.len())?;
    let tail = haystack.get(start..)?;
    if tail.eq_ignore_ascii_case(suffix) {
        haystack.get(..start)
    } else {
        None
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = text.chars().take(keep).collect();
    while out.ends_with(' ') {
        out.pop();
    }
    out.push('…');
    out
}

/// Builds the GPU utilization sparkline series without emitting fake zero lines.
fn build_gpu_sparkline_series(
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
fn compute_memory_ratio(used: Option<u64>, total: Option<u64>) -> f32 {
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
fn format_memory_usage(used: Option<u64>, total: Option<u64>, standard: SizeStandard) -> String {
    match (used, total) {
        (Some(u), Some(t)) if t > 0 => fmt_used_of_total(u, t, standard, 1).to_string(),
        (None, Some(t)) if t > 0 => format!("--/{}", fmt_bytes_compact(t, standard, 0)),
        _ => String::from("--/--"),
    }
}

fn vram_bar_color(ratio: f32, default_stroke: Rgba8, resolved: &ResolvedModuleColors) -> Rgba8 {
    if ratio >= VRAM_CRIT_RATIO {
        resolved.critical
    } else if ratio >= VRAM_WARN_RATIO {
        resolved.warn
    } else {
        default_stroke
    }
}

/// Formats a GPU clock in MHz cleanly (`"1.2 GHz"` / `"850 MHz"` or compact `"1.2G"` / `"850M"`).
fn format_clock_mhz(mhz: u32, compact: bool) -> String {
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

fn drm_active_clock_mhz(drm: &DrmGpuSnapshot) -> Option<u32> {
    drm.act_freq_mhz.or(drm.cur_freq_mhz)
}

fn drm_vendor_name(vendor: GpuVendor) -> &'static str {
    match vendor {
        GpuVendor::Intel => "Intel",
        GpuVendor::Amd => "AMD",
        GpuVendor::Nvidia => "NVIDIA",
        GpuVendor::Other(_) => "DRM",
    }
}

/// Concise primary title for a sole/primary DRM GPU (e.g. `"AMD GPU · amdgpu"`, `"Intel GPU · i915"`).
fn format_drm_primary_title(drm: &DrmGpuSnapshot) -> String {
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
    truncate_chars(&title, MAX_GPU_NAME_CHARS)
}

/// Concise label for a promoted iGPU footer row when NVIDIA dGPU is sleeping/waking.
fn format_drm_promoted_label(drm: &DrmGpuSnapshot) -> String {
    let vendor = drm_vendor_name(drm.vendor);
    let label = if !drm.driver.is_empty() {
        format!("{vendor} {}", drm.driver)
    } else if !drm.card_name.is_empty() {
        fl!("overview-gpu-igpu-card", card = drm.card_name.as_str())
    } else {
        fl!("overview-gpu-vendor-igpu", vendor = vendor)
    };
    truncate_chars(&label, 14)
}

/// Builds the compact companion iGPU summary line shown below an active NVIDIA dGPU.
fn build_companion_drm_row(drm: &DrmGpuSnapshot, config: &PulseConfig) -> FooterRowModel {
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
                // Keep 3-metric hybrid summaries strictly within the 184 px Bento inner width.
                parts.join(" ")
            } else {
                parts.join(" · ")
            }
        }
    };

    FooterRowModel {
        left: truncate_chars(&left, 14),
        right,
    }
}

/// Formats the prominent hero row for an awake iGPU promoted while the NVIDIA dGPU sleeps.
fn format_promoted_drm_hero(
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

/// Formats the secondary detail shown on the right of the promoted iGPU footer row.
fn format_drm_promoted_extra(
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

/// Formats the hero row for a sole/primary DRM GPU.
fn format_sole_drm_hero(
    drm: &DrmGpuSnapshot,
    eval: &EvaluatedGpuColors,
) -> (String, Rgba8, Option<String>) {
    let busy = drm.gpu_busy_percent.filter(|v| v.is_finite());
    let clock = drm_active_clock_mhz(drm);
    let power = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0);
    let temp_in_header = drm.temperature_celsius.is_some_and(f32::is_finite);

    if let Some(pct) = busy {
        let hero = fmt_percent(Some(pct), 0).to_string();
        // Avoid duplicating power draw if it already appeared in the header badge.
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

/// Builds a VRAM (preferred) or GTT memory progress bar for a sole/primary DRM GPU if reported.
fn build_drm_memory_bar(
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

/// Builds a crisp clock / multi-GT footer row for DRM GPUs that do not report VRAM or GTT.
fn build_drm_clock_footer(drm: &DrmGpuSnapshot) -> FooterRowModel {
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

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use pulse_config::{ColorSpec, TempUnit, ThemeContext, ThresholdMode};
    use pulse_telemetry::DrmGtFreq;

    use super::*;
    use crate::widgets::charts::OverviewChartCaches;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn make_active_nvidia() -> NvidiaGpuSnapshot {
        NvidiaGpuSnapshot {
            index: 0,
            pci_bus_id: String::from("0000:02:00.0"),
            name: String::from("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
            power_state: GpuPowerState::Active,
            gpu_util_percent: Some(42),
            vram_used_bytes: Some(4_509_715_661), // ~4.2 GiB
            vram_total_bytes: Some(12 * GIB),
            temperature_celsius: Some(58.0),
            power_draw_watts: Some(38.4),
            graphics_clock_mhz: Some(2_100),
            ..Default::default()
        }
    }

    fn make_sleeping_nvidia() -> NvidiaGpuSnapshot {
        NvidiaGpuSnapshot {
            index: 0,
            pci_bus_id: String::from("0000:02:00.0"),
            name: String::from("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
            power_state: GpuPowerState::SuspendedD3,
            vram_total_bytes: Some(12 * GIB),
            ..Default::default()
        }
    }

    fn make_intel_igpu(busy_percent: Option<f32>) -> DrmGpuSnapshot {
        DrmGpuSnapshot {
            card_name: String::from("card1"),
            pci_bus_id: String::from("0000:00:02.0"),
            vendor: GpuVendor::Intel,
            vendor_id: 0x8086,
            driver: String::from("i915"),
            power_state: GpuPowerState::Active,
            gpu_busy_percent: busy_percent,
            act_freq_mhz: Some(850),
            cur_freq_mhz: Some(900),
            min_freq_mhz: Some(300),
            max_freq_mhz: Some(2_250),
            gt_freqs: vec![
                DrmGtFreq {
                    gt_index: 0,
                    act_freq_mhz: Some(850),
                    max_freq_mhz: Some(2_250),
                    ..Default::default()
                },
                DrmGtFreq {
                    gt_index: 1,
                    act_freq_mhz: Some(600),
                    max_freq_mhz: Some(1_800),
                    ..Default::default()
                },
            ],
            temperature_celsius: Some(44.0),
            ..Default::default()
        }
    }

    fn make_amd_gpu(with_vram: bool) -> DrmGpuSnapshot {
        DrmGpuSnapshot {
            card_name: String::from("card0"),
            pci_bus_id: String::from("0000:03:00.0"),
            vendor: GpuVendor::Amd,
            vendor_id: 0x1002,
            driver: String::from("amdgpu"),
            power_state: GpuPowerState::Active,
            gpu_busy_percent: Some(64.0),
            act_freq_mhz: Some(2_150),
            cur_freq_mhz: Some(2_150),
            min_freq_mhz: Some(500),
            max_freq_mhz: Some(2_500),
            vram_used_bytes: with_vram.then_some(5 * GIB),
            vram_total_bytes: with_vram.then_some(8 * GIB),
            gtt_used_bytes: Some(2 * GIB),
            gtt_total_bytes: Some(16 * GIB),
            temperature_celsius: Some(68.0),
            power_watts: Some(145.0),
            ..Default::default()
        }
    }

    fn make_history(gpu_samples: &[Option<f32>]) -> Vec<HistoryPoint> {
        gpu_samples
            .iter()
            .enumerate()
            .map(|(i, &gpu_percent)| HistoryPoint {
                timestamp_us: (i as u64 + 1) * 1_000_000,
                gpu_percent,
                ..Default::default()
            })
            .collect()
    }

    #[test]
    fn cleans_gpu_marketing_names_for_narrow_card() {
        assert_eq!(
            clean_gpu_name("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
            "RTX 5070 Ti Laptop"
        );
        assert_eq!(clean_gpu_name("NVIDIA GeForce RTX 4090"), "RTX 4090");
        assert_eq!(
            clean_gpu_name("NVIDIA® GeForce™ GTX 1660 SUPER"),
            "GTX 1660 SUPER"
        );
        assert_eq!(clean_gpu_name("NVIDIA GeForce MX550"), "GeForce MX550");
        assert_eq!(clean_gpu_name("NVIDIA Quadro RTX 5000"), "Quadro RTX 5000");
        assert_eq!(clean_gpu_name("NVIDIA GPU"), "NVIDIA GPU");
        assert_eq!(clean_gpu_name("   "), "NVIDIA GPU");

        let long_cleaned = clean_gpu_name("NVIDIA RTX 5000 Ada Generation Workstation Laptop GPU");
        assert!(long_cleaned.chars().count() <= MAX_GPU_NAME_CHARS);
        assert!(long_cleaned.ends_with('…'));
    }

    #[test]
    fn nvidia_active_with_intel_igpu_hybrid_populates_all_metrics_and_units() {
        let mut config = PulseConfig::default();
        let snap = SystemSnapshot {
            nvidia_gpus: vec![make_active_nvidia()],
            drm_gpus: vec![make_intel_igpu(Some(12.0))],
            ..Default::default()
        };
        let history = make_history(&[Some(20.0), Some(35.0), Some(42.0)]);
        let caches = OverviewChartCaches::new();

        let ctx = OverviewContext::new(
            &config,
            &snap,
            &history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_gpu_card_model(&ctx);

        assert_eq!(model.mode, GpuCardMode::ActiveNvidia);
        assert_eq!(model.subtitle_left, "RTX 5070 Ti Laptop");
        assert_eq!(model.hero_value, "42%");
        assert_eq!(model.hero_secondary.as_deref(), Some("38W"));
        assert_eq!(
            model.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("58°C")
        );
        assert!(model.accent_border.is_none());
        assert_eq!(model.sparkline.len(), 3);

        let vram = model.memory_bar.as_ref().expect("VRAM bar should exist");
        assert_eq!(vram.label, "VRAM");
        assert_eq!(vram.usage_text, "4.2/12GiB");
        assert!((vram.ratio - 0.35).abs() < 0.01);

        let footer = model
            .footer_row
            .as_ref()
            .expect("companion Intel iGPU row should exist");
        assert_eq!(footer.left, "iGPU · i915");
        assert_eq!(footer.right, "12% 850M 44°C");
        assert!(footer.left.chars().count() + footer.right.chars().count() <= 28);

        assert!(model.a11y_description.contains("RTX 5070 Ti Laptop"));
        assert!(model.a11y_description.contains("42%"));
        assert!(model.a11y_description.contains("iGPU · i915"));

        // Verify Fahrenheit & SI unit preferences are honored cleanly.
        config.units.temp = TempUnit::Fahrenheit;
        config.units.size_standard = SizeStandard::Si;
        let ctx_f = OverviewContext::new(
            &config,
            &snap,
            &history,
            ThemeContext::cosmic_light(),
            &caches,
            false,
        );
        let model_f = build_gpu_card_model(&ctx_f);
        assert_eq!(
            model_f.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("136°F")
        );
        assert_eq!(
            model_f.memory_bar.as_ref().map(|m| m.usage_text.as_str()),
            Some("4.5/13GB")
        );
        assert!(
            model_f
                .footer_row
                .as_ref()
                .is_some_and(|f| f.right.contains("111°F"))
        );

        // Smoke-check widget tree construction does not panic.
        let _element = view(&ctx_f);
    }

    #[test]
    fn nvidia_suspended_d3_with_intel_igpu_shows_sleeping_badge_and_promotes_igpu() {
        let config = PulseConfig::default();
        let snap = SystemSnapshot {
            nvidia_gpus: vec![make_sleeping_nvidia()],
            drm_gpus: vec![make_intel_igpu(Some(18.0))],
            ..Default::default()
        };
        let history = make_history(&[Some(10.0), Some(15.0), Some(18.0)]);
        let caches = OverviewChartCaches::new();

        let ctx = OverviewContext::new(
            &config,
            &snap,
            &history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_gpu_card_model(&ctx);

        assert_eq!(model.mode, GpuCardMode::SleepingNvidiaWithIgpu);
        assert_eq!(
            model.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("Sleeping (D3)")
        );
        assert_eq!(model.subtitle_left, "RTX 5070 Ti Laptop");
        assert_eq!(model.subtitle_right.as_deref(), Some("dGPU"));
        // Promoted iGPU hero metrics (never fake dGPU zeros).
        assert_eq!(model.hero_value, "18%");
        assert_eq!(model.hero_secondary.as_deref(), Some("850M · 44°C"));
        assert_eq!(model.sparkline.len(), 3);
        assert!(model.memory_bar.is_none());

        let footer = model
            .footer_row
            .as_ref()
            .expect("promoted iGPU footer should exist");
        assert_eq!(footer.left, "Intel i915");
        assert_eq!(footer.right, "card1");
        assert!(model.a11y_description.contains("sleeping in D3"));

        // When Intel fdinfo is off (`gpu_busy_percent: None`), promote live clock without
        // leaking stale NVIDIA history samples as fake iGPU load.
        let snap_no_fdinfo = SystemSnapshot {
            nvidia_gpus: vec![make_sleeping_nvidia()],
            drm_gpus: vec![make_intel_igpu(None)],
            ..Default::default()
        };
        let stale_nv_history = make_history(&[Some(85.0), Some(90.0)]);
        let ctx_no_fdinfo = OverviewContext::new(
            &config,
            &snap_no_fdinfo,
            &stale_nv_history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_no_fdinfo = build_gpu_card_model(&ctx_no_fdinfo);
        assert_eq!(model_no_fdinfo.mode, GpuCardMode::SleepingNvidiaWithIgpu);
        assert_eq!(
            model_no_fdinfo
                .header_badge
                .as_ref()
                .map(|b| b.label.as_str()),
            Some("Sleeping (D3)")
        );
        assert_eq!(model_no_fdinfo.hero_value, "850 MHz");
        assert_eq!(model_no_fdinfo.hero_secondary.as_deref(), Some("44°C"));
        assert!(model_no_fdinfo.sparkline.is_empty());

        let _element = view(&ctx);
        let _element_no_fdinfo = view(&ctx_no_fdinfo);
    }

    #[test]
    fn nvidia_suspended_d3_only_and_transitioning_avoid_fake_zeros() {
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();

        // Dormant NVIDIA with no iGPU at all.
        let mut sleeping_with_stale = make_sleeping_nvidia();
        // Even if a synthetic snapshot contained stale fields, SuspendedD3 must ignore them.
        sleeping_with_stale.gpu_util_percent = Some(0);
        sleeping_with_stale.temperature_celsius = Some(0.0);
        let snap_sleep = SystemSnapshot {
            nvidia_gpus: vec![sleeping_with_stale],
            ..Default::default()
        };
        let stale_history = make_history(&[Some(70.0)]);
        let ctx_sleep = OverviewContext::new(
            &config,
            &snap_sleep,
            &stale_history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_sleep = build_gpu_card_model(&ctx_sleep);

        assert_eq!(model_sleep.mode, GpuCardMode::SleepingNvidiaOnly);
        assert_eq!(
            model_sleep.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("Sleeping (D3)")
        );
        assert_eq!(model_sleep.hero_value, "Standby");
        assert_eq!(model_sleep.hero_secondary.as_deref(), Some("12GiB"));
        assert!(!model_sleep.hero_value.contains('0'));
        assert!(model_sleep.memory_bar.is_none());
        assert!(model_sleep.sparkline.is_empty());
        assert_eq!(
            model_sleep.footer_row.as_ref().map(|f| f.right.as_str()),
            Some("D3cold")
        );

        // Transitioning NVIDIA ("Waking…") with and without iGPU.
        let mut waking_nv = make_sleeping_nvidia();
        waking_nv.power_state = GpuPowerState::Transitioning;
        let snap_waking = SystemSnapshot {
            nvidia_gpus: vec![waking_nv.clone()],
            ..Default::default()
        };
        let ctx_waking = OverviewContext::new(
            &config,
            &snap_waking,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_waking = build_gpu_card_model(&ctx_waking);
        assert_eq!(model_waking.mode, GpuCardMode::TransitioningNvidiaOnly);
        assert_eq!(
            model_waking.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("Waking…")
        );
        assert_eq!(model_waking.hero_value, "Waking…");

        let snap_waking_hybrid = SystemSnapshot {
            nvidia_gpus: vec![waking_nv],
            drm_gpus: vec![make_intel_igpu(Some(9.0))],
            ..Default::default()
        };
        let ctx_waking_hybrid = OverviewContext::new(
            &config,
            &snap_waking_hybrid,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_waking_hybrid = build_gpu_card_model(&ctx_waking_hybrid);
        assert_eq!(
            model_waking_hybrid.mode,
            GpuCardMode::TransitioningNvidiaWithIgpu
        );
        assert_eq!(
            model_waking_hybrid
                .header_badge
                .as_ref()
                .map(|b| b.label.as_str()),
            Some("Waking…")
        );
        assert_eq!(model_waking_hybrid.hero_value, "9%");

        let _el1 = view(&ctx_sleep);
        let _el2 = view(&ctx_waking);
        let _el3 = view(&ctx_waking_hybrid);
    }

    #[test]
    fn amd_and_intel_single_gpu_modes_handle_vram_gtt_and_clock_fallback() {
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();
        let history = make_history(&[Some(40.0), Some(64.0)]);

        // 1. Sole AMD GPU with dedicated VRAM.
        let snap_amd = SystemSnapshot {
            drm_gpus: vec![make_amd_gpu(true)],
            ..Default::default()
        };
        let ctx_amd = OverviewContext::new(
            &config,
            &snap_amd,
            &history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_amd = build_gpu_card_model(&ctx_amd);
        assert_eq!(model_amd.mode, GpuCardMode::ActiveDrm);
        assert_eq!(model_amd.subtitle_left, "AMD GPU · amdgpu");
        assert_eq!(model_amd.subtitle_right.as_deref(), Some("card0"));
        assert_eq!(
            model_amd.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("68°C")
        );
        assert_eq!(model_amd.hero_value, "64%");
        assert_eq!(model_amd.hero_secondary.as_deref(), Some("145W · 2.2G"));
        assert_eq!(model_amd.sparkline.len(), 2);

        let amd_vram = model_amd
            .memory_bar
            .as_ref()
            .expect("AMD dedicated VRAM bar should render");
        assert_eq!(amd_vram.label, "VRAM");
        assert_eq!(amd_vram.usage_text, "5.0/8GiB");
        assert!((amd_vram.ratio - 0.625).abs() < 0.001);

        // 2. Sole AMD APU reporting only GTT (no dedicated VRAM).
        let snap_apu = SystemSnapshot {
            drm_gpus: vec![make_amd_gpu(false)],
            ..Default::default()
        };
        let ctx_apu = OverviewContext::new(
            &config,
            &snap_apu,
            &history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_apu = build_gpu_card_model(&ctx_apu);
        let apu_gtt = model_apu
            .memory_bar
            .as_ref()
            .expect("AMD APU GTT bar should render when VRAM is absent");
        assert_eq!(apu_gtt.label, "GTT");
        assert_eq!(apu_gtt.usage_text, "2.0/16GiB");
        assert!((apu_gtt.ratio - 0.125).abs() < 0.001);

        // 3. Sole Intel i915 iGPU without VRAM/GTT (shows multi-GT clock footer, no fake bar).
        let snap_intel = SystemSnapshot {
            drm_gpus: vec![make_intel_igpu(Some(22.0))],
            ..Default::default()
        };
        let ctx_intel = OverviewContext::new(
            &config,
            &snap_intel,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_intel = build_gpu_card_model(&ctx_intel);
        assert_eq!(model_intel.mode, GpuCardMode::ActiveDrm);
        assert_eq!(model_intel.subtitle_left, "Intel GPU · i915");
        assert_eq!(model_intel.hero_value, "22%");
        assert_eq!(model_intel.hero_secondary.as_deref(), Some("850 MHz"));
        assert!(model_intel.memory_bar.is_none());
        // Single-point live fallback sparkline when history_60s is still empty.
        assert_eq!(model_intel.sparkline.len(), 1);
        assert_eq!(
            model_intel.footer_row.as_ref().map(|f| f.right.as_str()),
            Some("GT0 850M · GT1 600M")
        );

        let _el1 = view(&ctx_amd);
        let _el2 = view(&ctx_apu);
        let _el3 = view(&ctx_intel);
    }

    #[test]
    fn sole_drm_suspended_d3_and_transitioning_render_status_badges() {
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();

        let mut sleeping_amd = make_amd_gpu(true);
        sleeping_amd.power_state = GpuPowerState::SuspendedD3;
        let snap_drm_d3 = SystemSnapshot {
            drm_gpus: vec![sleeping_amd],
            ..Default::default()
        };
        let ctx_drm_d3 = OverviewContext::new(
            &config,
            &snap_drm_d3,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_drm_d3 = build_gpu_card_model(&ctx_drm_d3);
        assert_eq!(model_drm_d3.mode, GpuCardMode::SleepingDrm);
        assert_eq!(
            model_drm_d3.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("Sleeping (D3)")
        );
        assert!(model_drm_d3.memory_bar.is_none());
        let _el1 = view(&ctx_drm_d3);

        let mut waking_amd = make_amd_gpu(true);
        waking_amd.power_state = GpuPowerState::Transitioning;
        let snap_drm_wake = SystemSnapshot {
            drm_gpus: vec![waking_amd],
            ..Default::default()
        };
        let ctx_drm_wake = OverviewContext::new(
            &config,
            &snap_drm_wake,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_drm_wake = build_gpu_card_model(&ctx_drm_wake);
        assert_eq!(model_drm_wake.mode, GpuCardMode::TransitioningDrm);
        assert_eq!(
            model_drm_wake
                .header_badge
                .as_ref()
                .map(|b| b.label.as_str()),
            Some("Waking…")
        );
        let _el2 = view(&ctx_drm_wake);
    }

    #[test]
    fn zero_gpu_fallback_renders_clean_empty_state() {
        let config = PulseConfig::default();
        let snap = SystemSnapshot::default();
        let caches = OverviewChartCaches::new();

        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_gpu_card_model(&ctx);

        assert_eq!(model.mode, GpuCardMode::NoGpu);
        assert_eq!(
            model.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("None")
        );
        assert_eq!(model.hero_value, "None detected");
        assert!(model.memory_bar.is_none());
        assert!(model.sparkline.is_empty());
        assert!(model.accent_border.is_none());
        assert!(model.a11y_description.contains("No supported GPUs"));

        let _element = view(&ctx);
    }

    #[test]
    fn threshold_coloring_reacts_to_warn_and_critical_temp_and_util_and_sanitizes_nan() {
        let mut config = PulseConfig::default();
        config.units.temp = TempUnit::Fahrenheit; // Thresholds must still evaluate in Celsius!
        let caches = OverviewChartCaches::new();

        // Warning temperature (78°C >= 75°C warn, < 88°C crit), normal util (40%).
        let mut nv_warn = make_active_nvidia();
        nv_warn.gpu_util_percent = Some(40);
        nv_warn.temperature_celsius = Some(78.0);
        let snap_warn = SystemSnapshot {
            nvidia_gpus: vec![nv_warn],
            ..Default::default()
        };
        let ctx_warn = OverviewContext::new(
            &config,
            &snap_warn,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let base_colors = ctx_warn.module_colors(ModuleId::Gpu, None);
        let model_warn = build_gpu_card_model(&ctx_warn);

        assert_eq!(model_warn.accent_border, Some(base_colors.warn));
        assert_eq!(model_warn.icon_color, base_colors.warn);
        assert_eq!(model_warn.sparkline_config.stroke, base_colors.warn);
        assert_eq!(
            model_warn.header_badge.as_ref().map(|b| b.color),
            Some(base_colors.warn)
        );
        // Util itself is normal, so hero text remains primary_text.
        assert_eq!(model_warn.hero_color, base_colors.primary_text);

        // Critical util (97% >= 95% crit) + >92% VRAM pressure.
        let mut nv_crit = make_active_nvidia();
        nv_crit.gpu_util_percent = Some(97);
        nv_crit.temperature_celsius = Some(62.0);
        nv_crit.vram_used_bytes = Some(15 * GIB); // intentionally > 12 GiB total to test clamp
        let snap_crit = SystemSnapshot {
            nvidia_gpus: vec![nv_crit],
            ..Default::default()
        };
        let ctx_crit = OverviewContext::new(
            &config,
            &snap_crit,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_crit = build_gpu_card_model(&ctx_crit);

        assert_eq!(model_crit.accent_border, Some(base_colors.critical));
        assert_eq!(model_crit.hero_color, base_colors.critical);
        // Temp itself is normal (62°C < 75°C warn), so temp badge matches module icon tint like `cpu_card`.
        assert_eq!(
            model_crit.header_badge.as_ref().map(|b| b.color),
            Some(base_colors.icon)
        );
        let vram_crit = model_crit.memory_bar.as_ref().expect("VRAM bar present");
        assert!((vram_crit.ratio - 1.0).abs() < f32::EPSILON);
        assert_eq!(vram_crit.fill_color, base_colors.critical);

        // Non-finite telemetry values and custom ColorSpec::Threshold must never panic.
        let mut nv_nan = make_active_nvidia();
        nv_nan.temperature_celsius = Some(f32::NAN);
        nv_nan.power_draw_watts = Some(f32::INFINITY);
        nv_nan.vram_total_bytes = Some(0);
        let snap_nan = SystemSnapshot {
            nvidia_gpus: vec![nv_nan],
            ..Default::default()
        };
        config.theme.global_override.graph_stroke = Some(ColorSpec::Threshold {
            normal: Rgba8::rgb(0x22, 0xCC, 0x88),
            warn: Rgba8::rgb(0xFF, 0xAA, 0x00),
            critical: Rgba8::rgb(0xFF, 0x33, 0x44),
            mode: ThresholdMode::Step,
        });
        let nan_history = make_history(&[Some(f32::NAN), Some(50.0)]);
        let ctx_nan = OverviewContext::new(
            &config,
            &snap_nan,
            &nan_history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model_nan = build_gpu_card_model(&ctx_nan);
        assert_eq!(
            model_nan.header_badge.as_ref().map(|b| b.label.as_str()),
            Some("--°F")
        );
        assert_eq!(model_nan.hero_secondary.as_deref(), Some("--W"));
        assert_eq!(
            model_nan.memory_bar.as_ref().map(|m| m.usage_text.as_str()),
            Some("--/--")
        );
        assert_eq!(model_nan.memory_bar.as_ref().map(|m| m.ratio), Some(0.0));
        let _el = view(&ctx_nan);
    }
}

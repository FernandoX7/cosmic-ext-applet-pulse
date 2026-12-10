// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Multi-GPU discovery, selector pill construction, threshold-aware GPU palette evaluation,
//! and sparkline series construction for `TabId::Gpu`.

use std::collections::HashMap;

use pulse_config::{AlertSeverity, MetricThresholdInput, ModuleId, ResolvedModuleColors, Rgba8};
use pulse_telemetry::{
    DrmGpuSnapshot, GpuPowerState, GpuVendor, HistoryPoint, NvidiaGpuSnapshot, SystemSnapshot,
};

use crate::fl;
use crate::views::overview::gpu_card::{has_vram, is_awake_gpu, is_integrated_drm};
use crate::views::tabs::{TabContext, truncate_ellipsis};
use crate::widgets::charts::{AreaSparklineConfig, SparklineSeries};
use crate::widgets::primitives::{
    is_threshold_override, merged_module_override, resolve_severity_color, severity_border,
};

use super::drm::{build_active_drm_model, build_sleeping_drm_model, format_drm_title};
use super::nvidia::{
    build_active_nvidia_model, build_sleeping_nvidia_model, clean_nvidia_title,
    format_nvidia_pill_base_label,
};
use super::{EvaluatedGpuColors, GpuDetailBody, GpuRef, GpuSelectorItem, GpuTabModel};

/// Maximum characters preserved in a per-GPU selector pill label.
pub(super) const MAX_GPU_PILL_CHARS: usize = 22;

/// Builds the complete, pure [`GpuTabModel`] from the read-only [`TabContext`].
pub(super) fn build_gpu_tab_model(ctx: &TabContext<'_>) -> GpuTabModel {
    let entries = collect_gpu_entries(ctx.snapshot);
    if entries.is_empty() {
        let resolved = ctx.module_colors(ModuleId::Gpu, None);
        return GpuTabModel {
            selectors: Vec::new(),
            selected_key: None,
            body: GpuDetailBody::Empty {
                icon_color: resolved.icon,
                secondary_text: resolved.secondary_text,
            },
        };
    }

    let selected_idx =
        resolve_selected_gpu_index(&entries, ctx.ui_state.selected_gpu_key.as_deref());
    let history_source_idx = primary_history_gpu_index(&entries);
    let selectors = build_selector_items(&entries, selected_idx);
    let (selected_key, selected_gpu) = &entries[selected_idx];
    let is_history_source = history_source_idx == Some(selected_idx);

    let body = match *selected_gpu {
        GpuRef::Nvidia(nv) => match nv.power_state {
            GpuPowerState::Active | GpuPowerState::Unknown => GpuDetailBody::ActiveNvidia(
                Box::new(build_active_nvidia_model(ctx, nv, is_history_source)),
            ),
            GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning => {
                GpuDetailBody::Sleeping(build_sleeping_nvidia_model(ctx, nv))
            }
        },
        GpuRef::Drm(drm) => match drm.power_state {
            GpuPowerState::Active | GpuPowerState::Unknown => GpuDetailBody::ActiveDrm(Box::new(
                build_active_drm_model(ctx, drm, is_history_source),
            )),
            GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning => {
                GpuDetailBody::Sleeping(build_sleeping_drm_model(ctx, drm))
            }
        },
    };

    GpuTabModel {
        selectors,
        selected_key: Some(selected_key.clone()),
        body,
    }
}

fn collect_gpu_entries(snap: &SystemSnapshot) -> Vec<(String, GpuRef<'_>)> {
    let mut entries = Vec::with_capacity(snap.nvidia_gpus.len() + snap.drm_gpus.len());
    for nv in &snap.nvidia_gpus {
        entries.push((nvidia_gpu_key(nv), GpuRef::Nvidia(nv)));
    }
    for (idx, drm) in snap.drm_gpus.iter().enumerate() {
        // Filter out software/virtual DRM display adapters (`simpledrm`, `virtio_gpu`, `qxl`)
        // so VMs show a clean empty state and hybrid hosts aren't cluttered by firmware framebuffers.
        if drm.is_virtual_display() {
            continue;
        }
        entries.push((drm_gpu_key(drm, idx), GpuRef::Drm(drm)));
    }
    entries
}

fn nvidia_gpu_key(nv: &NvidiaGpuSnapshot) -> String {
    let bdf = nv.pci_bus_id.trim();
    if bdf.is_empty() {
        format!("nvml:idx-{}", nv.index)
    } else {
        format!("nvml:{bdf}")
    }
}

fn drm_gpu_key(drm: &DrmGpuSnapshot, fallback_idx: usize) -> String {
    let card = drm.card_name.trim();
    if !card.is_empty() {
        format!("drm:{card}")
    } else if !drm.pci_bus_id.trim().is_empty() {
        format!("drm:{}", drm.pci_bus_id.trim())
    } else {
        format!("drm:idx-{fallback_idx}")
    }
}

fn resolve_selected_gpu_index(
    entries: &[(String, GpuRef<'_>)],
    selected_key: Option<&str>,
) -> usize {
    if let Some(wanted) = selected_key
        && let Some(idx) = entries.iter().position(|(key, _)| key == wanted)
    {
        return idx;
    }

    if let Some(idx) = entries
        .iter()
        .position(|(_, gpu)| matches!(gpu, GpuRef::Nvidia(nv) if is_awake_gpu(nv.power_state)))
    {
        return idx;
    }

    if let Some(idx) = entries.iter().position(|(_, gpu)| {
        matches!(
            gpu,
            GpuRef::Drm(drm) if is_awake_gpu(drm.power_state) && !is_integrated_drm(drm) && has_vram(drm)
        )
    }) {
        return idx;
    }

    if let Some(idx) = entries
        .iter()
        .position(|(_, gpu)| matches!(gpu, GpuRef::Drm(drm) if is_awake_gpu(drm.power_state)))
    {
        return idx;
    }

    if let Some(idx) = entries.iter().position(|(_, gpu)| {
        matches!(gpu, GpuRef::Nvidia(nv) if nv.power_state == GpuPowerState::Transitioning)
    }) {
        return idx;
    }

    if let Some(idx) = entries.iter().position(|(_, gpu)| {
        matches!(gpu, GpuRef::Drm(drm) if drm.power_state == GpuPowerState::Transitioning)
    }) {
        return idx;
    }

    entries
        .iter()
        .position(|(_, gpu)| matches!(gpu, GpuRef::Nvidia(_)))
        .unwrap_or(0)
}

fn primary_history_gpu_index(entries: &[(String, GpuRef<'_>)]) -> Option<usize> {
    entries
        .iter()
        .position(|(_, gpu)| {
            matches!(gpu, GpuRef::Nvidia(nv) if nv.power_state != GpuPowerState::SuspendedD3)
        })
        .or_else(|| {
            entries.iter().position(|(_, gpu)| {
                matches!(gpu, GpuRef::Drm(drm) if drm.power_state != GpuPowerState::SuspendedD3)
            })
        })
}

fn build_selector_items(
    entries: &[(String, GpuRef<'_>)],
    selected_idx: usize,
) -> Vec<GpuSelectorItem> {
    let base_labels: Vec<String> = entries
        .iter()
        .map(|(_, gpu)| match *gpu {
            GpuRef::Nvidia(nv) => format_nvidia_pill_base_label(nv),
            GpuRef::Drm(drm) => format_drm_pill_base_label(drm),
        })
        .collect();

    let mut counts: HashMap<&str, usize> = HashMap::with_capacity(base_labels.len());
    for label in &base_labels {
        *counts.entry(label.as_str()).or_insert(0) += 1;
    }

    entries
        .iter()
        .enumerate()
        .map(|(idx, (key, gpu))| {
            let base = &base_labels[idx];
            let duplicate = counts.get(base.as_str()).copied().unwrap_or(0) > 1;
            let (power_state, disambig, full_desc_name) = match *gpu {
                GpuRef::Nvidia(nv) => {
                    let suffix = short_pci_bus(&nv.pci_bus_id)
                        .map_or_else(|| format!("#{}", nv.index), str::to_owned);
                    (nv.power_state, suffix, clean_nvidia_title(&nv.name))
                }
                GpuRef::Drm(drm) => {
                    let suffix = if drm.card_name.trim().is_empty() {
                        format!("#{idx}")
                    } else {
                        drm.card_name.trim().to_owned()
                    };
                    (drm.power_state, suffix, format_drm_title(drm))
                }
            };

            let state_tag = match power_state {
                GpuPowerState::SuspendedD3 => Some(fl!("tab-gpu-pill-state-d3")),
                GpuPowerState::Transitioning => Some(fl!("tab-gpu-pill-state-waking")),
                GpuPowerState::Active | GpuPowerState::Unknown => None,
            };
            let raw_name = if duplicate {
                format!("{base} ({disambig})")
            } else {
                base.clone()
            };
            let label = if let Some(state_tag) = state_tag {
                let suffix_overhead = fl!(
                    "tab-gpu-pill-with-state",
                    name = "",
                    state = state_tag.as_str()
                )
                .chars()
                .count();
                let max_name = MAX_GPU_PILL_CHARS.saturating_sub(suffix_overhead);
                fl!(
                    "tab-gpu-pill-with-state",
                    name = truncate_ellipsis(&raw_name, max_name),
                    state = state_tag,
                )
            } else {
                truncate_ellipsis(&raw_name, MAX_GPU_PILL_CHARS)
            };

            let selected = idx == selected_idx;
            let state_desc = match power_state {
                GpuPowerState::Active | GpuPowerState::Unknown => fl!("tab-gpu-state-active"),
                GpuPowerState::SuspendedD3 => fl!("tab-gpu-state-sleeping-d3"),
                GpuPowerState::Transitioning => fl!("tab-gpu-state-waking-d3"),
            };
            let a11y_description = if selected {
                fl!(
                    "tab-gpu-selector-selected-desc",
                    name = full_desc_name,
                    state = state_desc,
                )
            } else {
                fl!(
                    "tab-gpu-selector-select-desc",
                    name = full_desc_name,
                    state = state_desc,
                )
            };

            GpuSelectorItem {
                key: key.clone(),
                label,
                a11y_description,
                selected,
                power_state,
            }
        })
        .collect()
}

pub(super) fn evaluate_gpu_colors(
    ctx: &TabContext<'_>,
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

pub(super) fn build_gpu_sparkline(
    history_60s: &[HistoryPoint],
    live_util_pct: Option<f32>,
    is_history_source: bool,
    resolved: ResolvedModuleColors,
    stroke: Rgba8,
) -> Option<(SparklineSeries, AreaSparklineConfig)> {
    let series = if is_history_source
        && history_60s
            .iter()
            .any(|pt| pt.gpu_percent.is_some_and(f32::is_finite))
    {
        SparklineSeries::from_iter_normalized(
            history_60s
                .iter()
                .map(|pt| pt.gpu_percent.filter(|v| v.is_finite()).unwrap_or(0.0)),
            100.0,
        )
    } else {
        let live = live_util_pct.filter(|v| v.is_finite())?;
        SparklineSeries::from_iter_normalized([live], 100.0)
    };

    let mut cfg = AreaSparklineConfig::from_module_colors(resolved);
    cfg.stroke = stroke;
    Some((series, cfg))
}

fn format_drm_pill_base_label(drm: &DrmGpuSnapshot) -> String {
    let integrated = is_integrated_drm(drm);
    match drm.vendor {
        GpuVendor::Intel if integrated => fl!("tab-gpu-pill-intel-igpu"),
        GpuVendor::Intel => fl!("tab-gpu-pill-intel-dgpu"),
        GpuVendor::Amd if integrated => fl!("tab-gpu-pill-amd-igpu"),
        GpuVendor::Amd if has_vram(drm) => fl!("tab-gpu-pill-amd-dgpu"),
        GpuVendor::Amd => fl!("tab-gpu-pill-amd"),
        GpuVendor::Nvidia => fl!("tab-gpu-pill-nvidia-drm"),
        GpuVendor::Other(_) => {
            if !drm.driver.trim().is_empty() {
                drm.driver.trim().to_owned()
            } else if !drm.card_name.trim().is_empty() {
                drm.card_name.trim().to_owned()
            } else {
                fl!("tab-gpu-pill-drm-generic")
            }
        }
    }
}

fn short_pci_bus(bdf: &str) -> Option<&str> {
    let trimmed = bdf.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.strip_prefix("0000:").or(Some(trimmed))
}

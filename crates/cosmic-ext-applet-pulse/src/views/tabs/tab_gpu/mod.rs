// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed GPU telemetry tab (NVIDIA `NVML` with `RTD3` `D3cold` guard + Intel/AMD `DRM` &
//! opt-in same-UID `/proc/<pid>/fdinfo` engine utilization).

mod drm;
mod nvidia;
mod render;
mod selector;
#[cfg(test)]
mod tests;

use cosmic::Element;
use pulse_config::{AlertSeverity, ResolvedModuleColors, Rgba8};
use pulse_telemetry::{DrmGpuSnapshot, GpuPowerState, NvidiaGpuSnapshot};

use crate::applet::Message;
use crate::views::tabs::TabContext;
use crate::widgets::charts::{AreaSparklineConfig, SparklineSeries};

#[cfg(test)]
use drm::*;
#[cfg(test)]
use nvidia::*;
#[cfg(test)]
use selector::*;

/// Maximum characters preserved in the GPU detail card title (`392 px` inner card width).
const MAX_GPU_TITLE_CHARS: usize = 36;

/// Selectable GPU pill item rendered in the top per-GPU selector strip.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GpuSelectorItem {
    key: String,
    label: String,
    a11y_description: String,
    selected: bool,
    #[allow(dead_code)]
    power_state: GpuPowerState,
}

/// Borrowed reference to a discovered NVIDIA or DRM GPU entry.
#[derive(Debug, Clone, Copy)]
enum GpuRef<'a> {
    Nvidia(&'a NvidiaGpuSnapshot),
    Drm(&'a DrmGpuSnapshot),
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

/// Decoded non-idle NVML clock throttling state.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ThrottleIndicator {
    severity: AlertSeverity,
    color: Rgba8,
    summary: String,
}

/// Visual parameters for a single-segment `thin_progress_bar`.
#[derive(Debug, Clone, PartialEq)]
struct BarSectionModel {
    summary_right: String,
    ratio: f32,
    fill_color: Rgba8,
    track_color: Rgba8,
}

/// Dedicated VRAM (or GTT fallback) breakdown section model.
#[derive(Debug, Clone, PartialEq)]
struct VramBreakdownModel {
    title: String,
    bar: BarSectionModel,
    used_text: String,
    free_text: String,
    total_text: String,
    gtt_summary: Option<String>,
    memory_util_text: Option<String>,
}

/// NVIDIA power draw, power limit bar, thermal, and optional fan section model.
#[derive(Debug, Clone, PartialEq)]
struct PowerSectionModel {
    summary_right: String,
    draw_text: String,
    limit_text: Option<String>,
    bar: Option<BarSectionModel>,
    unavailable_note: Option<String>,
    die_temp_text: String,
    hotspot_temp_text: Option<String>,
    fan_speed_text: Option<String>,
}

/// Pure view model for an active (`D0` / `Unknown`) NVIDIA GPU.
#[derive(Debug, Clone, PartialEq)]
struct ActiveNvidiaModel {
    title: String,
    metadata_subtitle: String,
    icon_color: Rgba8,
    accent_border: Option<Rgba8>,
    pstate_badge: Option<(String, Rgba8)>,
    temp_badge: Option<(String, Rgba8)>,
    util_text: String,
    util_color: Rgba8,
    memory_util_inline: Option<String>,
    throttle: Option<ThrottleIndicator>,
    sparkline: Option<(SparklineSeries, AreaSparklineConfig)>,
    vram: Option<VramBreakdownModel>,
    power: PowerSectionModel,
    graphics_clock_text: Option<String>,
    memory_clock_text: Option<String>,
    sm_clock_text: Option<String>,
    pcie_tx_text: Option<String>,
    pcie_rx_text: Option<String>,
    encoder_util_text: Option<String>,
    decoder_util_text: Option<String>,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Single Tier-2 `/proc/<pid>/fdinfo` DRM engine utilization row.
#[derive(Debug, Clone, PartialEq)]
struct FdinfoEngineRow {
    label: String,
    busy_percent: f32,
    busy_text: String,
    fill_color: Rgba8,
}

/// State of the Tier-2 same-UID `fdinfo` engine utilization section on active DRM GPUs.
#[derive(Debug, Clone, PartialEq)]
enum FdinfoState {
    FlatpakIsolated,
    DisabledOptIn,
    EnabledIdle,
    EnabledEngines(Vec<FdinfoEngineRow>),
}

/// Pure view model for an active (`D0` / `Unknown`) Intel/AMD/other DRM GPU.
#[derive(Debug, Clone, PartialEq)]
struct ActiveDrmModel {
    title: String,
    metadata_subtitle: String,
    icon_color: Rgba8,
    accent_border: Option<Rgba8>,
    driver_badge: Option<(String, Rgba8)>,
    temp_badge: Option<(String, Rgba8)>,
    hero_value: String,
    hero_label: String,
    hero_color: Rgba8,
    hero_secondary: Option<String>,
    sparkline: Option<(SparklineSeries, AreaSparklineConfig)>,
    clock_rows: Vec<(String, String)>,
    sensor_rows: Vec<(String, String)>,
    metadata_rows: Vec<(String, String)>,
    vram: Option<VramBreakdownModel>,
    fdinfo_enabled: bool,
    fdinfo_state: FdinfoState,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Safe cached-identity-only view model for a `SuspendedD3` or `Transitioning` GPU.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SleepingGpuModel {
    title: String,
    badge_label: String,
    badge_color: Rgba8,
    status_headline: String,
    status_code: String,
    accent_border: Option<Rgba8>,
    icon_color: Rgba8,
    explanation: String,
    identity_rows: Vec<(String, String)>,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Active display body for the GPU detail tab.
#[derive(Debug, Clone, PartialEq)]
enum GpuDetailBody {
    Empty {
        icon_color: Rgba8,
        secondary_text: Rgba8,
    },
    Sleeping(SleepingGpuModel),
    ActiveNvidia(Box<ActiveNvidiaModel>),
    ActiveDrm(Box<ActiveDrmModel>),
}

/// Complete, pure, unit-testable view model for `TabId::Gpu`.
#[derive(Debug, Clone, PartialEq)]
struct GpuTabModel {
    selectors: Vec<GpuSelectorItem>,
    #[allow(dead_code)]
    selected_key: Option<String>,
    body: GpuDetailBody,
}

/// Renders the detailed GPU telemetry tab (`TabId::Gpu`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let tab_model = selector::build_gpu_tab_model(ctx);
    render::render_gpu_tab(ctx, tab_model)
}

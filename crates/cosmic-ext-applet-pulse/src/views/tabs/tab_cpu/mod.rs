// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed CPU telemetry tab (`TabId::Cpu`): aggregate utilization, package thermal badge,
//! `60s / 5m` toggleable area sparkline, CPU time breakdown, cpufreq & scheduler metadata,
//! full per-core matrix with sparse/hybrid `coretemp` correlation, and Tier-2 Top-5 CPU
//! processes (with Flatpak sandbox fallback banner).

mod helpers;
mod model;
mod render;
#[cfg(test)]
mod tests;

use cosmic::Element;
use pulse_config::{AlertSeverity, Rgba8};

use crate::applet::Message;
use crate::views::overview::cpu_card::host_cpu_model;
use crate::views::tabs::{HistoryRange, TabContext};
use crate::widgets::charts::{
    AreaSparklineConfig, PerCoreBarGridConfig, PerCoreValues, SparklineSeries,
};

#[cfg(test)]
use helpers::*;
#[cfg(test)]
use model::*;

/// Resolved semantic and threshold-aware colors for the CPU detail tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CpuTabColors {
    icon: Rgba8,
    temp_badge: Rgba8,
    usage_text: Rgba8,
    primary_text: Rgba8,
    secondary_text: Rgba8,
    accent_text: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    sparkline_stroke: Rgba8,
    card_accent_border: Option<Rgba8>,
}

/// Single CPU time-breakdown column (`User`, `Sys`, `I/O Wait`, `IRQ`, optional `Steal`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct BreakdownItemModel {
    label: String,
    value_text: String,
    value_color: Rgba8,
}

/// Pure view model for Card 1 (Summary Header + `60s / 5m` Sparkline + Breakdown).
#[derive(Debug, Clone, PartialEq)]
struct CpuSummaryModel {
    model_display: String,
    core_badge: Option<String>,
    usage_text: String,
    temp_text: Option<String>,
    avg_freq_text: String,
    max_freq_text: String,
    has_avg_freq: bool,
    has_max_freq: bool,
    #[allow(dead_code)]
    usage_severity: AlertSeverity,
    #[allow(dead_code)]
    temp_severity: AlertSeverity,
    #[allow(dead_code)]
    overall_severity: AlertSeverity,
    history_range: HistoryRange,
    sparkline_caption: String,
    sparkline_series: SparklineSeries,
    sparkline_config: AreaSparklineConfig,
    breakdown: Vec<BreakdownItemModel>,
}

/// Single key-value metadata row for Card 2 (System & Scheduler).
#[derive(Debug, Clone, PartialEq, Eq)]
struct MetadataRowModel {
    label: String,
    value: String,
    value_color: Rgba8,
}

/// Pure view model for Card 2 (System & Scheduler).
#[derive(Debug, Clone, PartialEq, Eq)]
struct SchedulerCardModel {
    rows: Vec<MetadataRowModel>,
}

/// Presentation strategy for per-core thermal readings relative to logical CPUs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CoreThermalMode {
    InlinePerCore,
    DedicatedSubGrid,
    PackageFallback,
}

/// Pure view model for one logical core cell in the 2-column Per-Core Matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CoreCellModel {
    core_id: u32,
    core_label: String,
    online: bool,
    #[allow(dead_code)]
    usage_text: String,
    usage_color: Rgba8,
    freq_text: String,
    freq_color: Rgba8,
    inline_temp_text: Option<String>,
    inline_temp_color: Rgba8,
}

/// Pure view model for one thermal sensor tile in the dedicated Per-Core Thermal Sub-Grid.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CoreThermalTileModel {
    #[allow(dead_code)]
    hwmon_index: u32,
    #[allow(dead_code)]
    parsed_core_id: Option<u32>,
    label: String,
    temp_text: String,
    #[allow(dead_code)]
    severity: AlertSeverity,
    temp_color: Rgba8,
}

/// Pure view model for Card 3 (Per-Core Bar Grid + Structured Matrix + Thermal Sub-Grid).
#[derive(Debug, Clone, PartialEq)]
struct PerCoreCardModel {
    header_summary: Option<String>,
    core_values: PerCoreValues,
    core_grid_config: PerCoreBarGridConfig,
    thermal_mode: CoreThermalMode,
    cores: Vec<CoreCellModel>,
    thermal_tiles: Vec<CoreThermalTileModel>,
    thermal_grid_columns: usize,
    thermal_caption: Option<String>,
}

/// Pure view model for one row in the Tier-2 Top-5 CPU Processes card.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TopProcessRowModel {
    #[allow(dead_code)]
    pid: u32,
    name_display: String,
    meta_text: String,
    cpu_text: String,
    cpu_color: Rgba8,
}

/// Presentation state for Card 4 (Tier-2 Top-5 CPU Processes).
#[derive(Debug, Clone, PartialEq, Eq)]
enum TopProcessesSection {
    FlatpakRestricted,
    Sampling,
    Processes(Vec<TopProcessRowModel>),
}

/// Complete, pure, unit-testable view model for `TabId::Cpu`.
#[derive(Debug, Clone, PartialEq)]
struct CpuTabModel {
    colors: CpuTabColors,
    summary: CpuSummaryModel,
    scheduler: SchedulerCardModel,
    per_core: PerCoreCardModel,
    processes: TopProcessesSection,
}

/// Renders the detailed CPU telemetry tab (`TabId::Cpu`) inside a bounded scrollable viewport.
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let tab_model = model::build_cpu_tab_model(ctx, host_cpu_model());
    render::render_cpu_tab(ctx, &tab_model)
}

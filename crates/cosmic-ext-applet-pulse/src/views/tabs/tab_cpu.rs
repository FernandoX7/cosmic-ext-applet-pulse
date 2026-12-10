// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed CPU telemetry tab (`TabId::Cpu`): aggregate utilization, package thermal badge,
//! `60s / 5m` toggleable area sparkline, CPU time breakdown, cpufreq & scheduler metadata,
//! full per-core matrix with sparse/hybrid `coretemp` correlation, and Tier-2 Top-5 CPU
//! processes (with Flatpak sandbox fallback banner).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, AlertThreshold, ColorSpec, MetricThresholdInput, ModuleColorOverride, ModuleId,
    PresetSwatch, ResolvedModuleColors, Rgba8, TempUnit, ThemeConfig,
};
use pulse_telemetry::{
    CoreSnapshot, CoreTempReading, CpuBreakdown, CpuSnapshot, HistoryPoint, ProcessCpuUsage,
};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_cpu_freq_mhz, fmt_load_avg, fmt_percent, fmt_temp};
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::overview::cpu_card::clean_cpu_model_name;
use crate::views::tabs::{
    HistoryRange, TabContext, history_range_toggle, kv_row, mono_text, section_card,
    section_card_with_accent, section_header, tab_scroll, truncate_ellipsis,
};
use crate::widgets::charts::{
    AreaSparklineConfig, PerCoreBarGridConfig, PerCoreValues, SparklineSeries, area_sparkline,
    per_core_bar_grid,
};
use crate::widgets::{BENTO_GRID_GAP, muted_caption, rgba8_to_color, status_badge};

/// Height of the CPU detail tab area sparkline in logical pixels.
const CPU_TAB_SPARKLINE_HEIGHT_PX: f32 = 54.0;

/// Height of the compact per-core utilization bar overview grid in logical pixels.
const CPU_TAB_CORE_BARS_HEIGHT_PX: f32 = 42.0;

/// Maximum displayed characters for the single-line CPU model subtitle.
const MAX_MODEL_NAME_CHARS: usize = 34;

/// Maximum displayed characters for a Top-5 process `comm` name.
const MAX_PROC_NAME_CHARS: usize = 20;

/// Maximum displayed characters for cpufreq / scheduler metadata strings.
const MAX_METADATA_VALUE_CHARS: usize = 28;

/// Maximum displayed characters for a thermal sensor label in the dedicated thermal sub-grid.
const MAX_THERMAL_LABEL_CHARS: usize = 14;

/// Maximum label character count for using the compact 3-column thermal sub-grid layout.
const SHORT_THERMAL_LABEL_MAX_CHARS: usize = 8;

/// Maximum number of top CPU processes displayed in the Tier-2 processes card.
const TOP_PROCESS_DISPLAY_LIMIT: usize = 5;

/// Defensive cap on lines scanned from `/proc/cpuinfo` during one-time discovery.
const MAX_CPUINFO_LINES: usize = 4_096;

/// `I/O Wait` percentage at or above which the readout elevates to warning tint.
const IOWAIT_WARN_PERCENT: f32 = 10.0;

/// Minimum hypervisor `Steal` percentage before displaying an extra `Steal` breakdown column.
const STEAL_DISPLAY_MIN_PERCENT: f32 = 0.1;

/// Hypervisor `Steal` percentage at or above which the readout elevates to warning tint.
const STEAL_WARN_PERCENT: f32 = 5.0;

/// Process-lifetime cached raw host CPU model string read once from `/proc/cpuinfo`.
static HOST_CPU_MODEL: LazyLock<Option<String>> =
    LazyLock::new(|| read_proc_cpuinfo_model(Path::new("/proc/cpuinfo")));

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
    temp_text: String,
    avg_freq_text: String,
    max_freq_text: String,
    has_avg_freq: bool,
    has_max_freq: bool,
    usage_severity: AlertSeverity,
    temp_severity: AlertSeverity,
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
    /// Every logical core mapped 1:1 to a unique `Core <id>` sensor (displayed inline).
    InlinePerCore,
    /// Non-contiguous Intel hybrid, Hyper-Threading, or AMD CCD sensors shown in a sub-grid.
    DedicatedSubGrid,
    /// No per-core `core_temps` readings available (shows `"--"` inline + package fallback note).
    PackageFallback,
}

/// Pure view model for one logical core cell in the 2-column Per-Core Matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CoreCellModel {
    core_id: u32,
    core_label: String,
    online: bool,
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
    hwmon_index: u32,
    parsed_core_id: Option<u32>,
    label: String,
    temp_text: String,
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
    pid: u32,
    name_display: String,
    meta_text: String,
    cpu_text: String,
    cpu_color: Rgba8,
}

/// Presentation state for Card 4 (Tier-2 Top-5 CPU Processes).
#[derive(Debug, Clone, PartialEq, Eq)]
enum TopProcessesSection {
    /// Running inside Flatpak — displays [`flatpak_banner`].
    FlatpakRestricted,
    /// Native host with no process delta samples yet.
    Sampling,
    /// Native host with up to 5 top CPU processes.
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
    let model = build_cpu_tab_model(ctx, HOST_CPU_MODEL.as_deref());
    render_cpu_tab(ctx, &model)
}

fn render_cpu_tab<'a>(ctx: &TabContext<'a>, model: &CpuTabModel) -> Element<'a, Message> {
    let body = widget::column::with_capacity(4)
        .spacing(BENTO_GRID_GAP)
        .width(Length::Fill)
        .push(render_summary_card(ctx, model))
        .push(render_scheduler_card(model))
        .push(render_per_core_card(ctx, model))
        .push(render_processes_section(ctx, model));

    tab_scroll(body)
}

// ============================================================================
// Card Renderers
// ============================================================================

fn render_summary_card<'a>(ctx: &TabContext<'a>, model: &CpuTabModel) -> Element<'a, Message> {
    let s = &model.summary;
    let colors = model.colors;

    let right_controls = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(6)
        .push(status_badge(s.temp_text.clone(), colors.temp_badge))
        .push(history_range_toggle(
            s.history_range,
            Message::SetCpuHistoryRange,
        ));

    let header = section_header(
        PulseIcon::Cpu,
        colors.icon,
        fl!("tab-cpu-title"),
        Some(right_controls.into()),
    );

    let mut subtitle = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(s.model_display.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref badge) = s.core_badge {
        subtitle = subtitle.push(mono_text(badge.clone(), 10.0, colors.secondary_text));
    }

    let freq_col = widget::column::with_capacity(2)
        .align_x(Horizontal::Right)
        .spacing(2)
        .push(render_labeled_freq(
            fl!("tab-cpu-freq-max"),
            &s.max_freq_text,
            s.has_max_freq,
            colors,
        ))
        .push(render_labeled_freq(
            fl!("tab-cpu-freq-avg"),
            &s.avg_freq_text,
            s.has_avg_freq,
            colors,
        ));

    let hero_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::title4(s.usage_text.clone())
                .size(24.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.usage_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(freq_col);

    let sparkline = area_sparkline(
        &s.sparkline_series,
        &s.sparkline_config,
        &ctx.ui_state.caches.cpu_sparkline,
        Length::Fill,
        CPU_TAB_SPARKLINE_HEIGHT_PX,
    );

    let sparkline_footer = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(
            widget::text::caption(s.sparkline_caption.clone())
                .size(10.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    let breakdown_strip = render_breakdown_strip(&s.breakdown, colors.secondary_text);

    let content = widget::column::with_capacity(6)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(subtitle)
        .push(hero_row)
        .push(sparkline)
        .push(sparkline_footer)
        .push(breakdown_strip);

    section_card_with_accent(content, colors.card_accent_border)
}

fn render_labeled_freq<'a>(
    label: impl Into<String>,
    freq_text: &str,
    has_live: bool,
    colors: CpuTabColors,
) -> Element<'a, Message> {
    let value_color = if has_live {
        colors.primary_text
    } else {
        colors.secondary_text
    };
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(5)
        .push(
            widget::text::caption(label.into())
                .size(10.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        )
        .push(mono_text(freq_text.to_owned(), 11.0, value_color))
        .into()
}

fn render_breakdown_strip<'a>(
    items: &[BreakdownItemModel],
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(items.len())
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill);

    for item in items {
        let cell = widget::column::with_capacity(2)
            .align_x(Horizontal::Center)
            .spacing(1)
            .width(Length::Fill)
            .push(
                widget::text::caption(item.label.clone())
                    .size(9.5)
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(secondary_color))),
            )
            .push(mono_text(item.value_text.clone(), 11.0, item.value_color));

        row = row.push(widget::container(cell).width(Length::FillPortion(1)));
    }

    widget::container(row)
        .padding(Padding::from([5, 6]))
        .width(Length::Fill)
        .class(theme::Container::custom(subtle_cell_style))
        .into()
}

fn render_scheduler_card<'a>(model: &CpuTabModel) -> Element<'a, Message> {
    let colors = model.colors;
    let mut col = widget::column::with_capacity(model.scheduler.rows.len() + 1)
        .spacing(5)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Cpu,
            colors.icon,
            fl!("tab-cpu-section-scheduler"),
            None,
        ));

    for row in &model.scheduler.rows {
        col = col.push(kv_row(
            row.label.clone(),
            row.value.clone(),
            colors.secondary_text,
            row.value_color,
        ));
    }

    section_card(col)
}

fn render_per_core_card<'a>(ctx: &TabContext<'a>, model: &CpuTabModel) -> Element<'a, Message> {
    let pc = &model.per_core;
    let colors = model.colors;

    let right_summary = pc
        .header_summary
        .as_ref()
        .map(|text| mono_text(text.clone(), 10.0, colors.secondary_text));

    let mut col = widget::column::with_capacity(6)
        .spacing(6)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Cpu,
            colors.icon,
            fl!("tab-cpu-section-per-core"),
            right_summary,
        ));

    if pc.cores.is_empty() {
        col = col.push(muted_caption(
            fl!("tab-cpu-sampling-per-core"),
            colors.secondary_text,
        ));
    } else {
        col = col.push(per_core_bar_grid(
            &pc.core_values,
            pc.core_grid_config,
            &ctx.ui_state.caches.cpu_core_bars,
            Length::Fill,
            CPU_TAB_CORE_BARS_HEIGHT_PX,
        ));

        let wide_id_slot = pc.cores.iter().any(|c| c.core_id >= 100);
        col = col.push(render_core_matrix(
            &pc.cores,
            wide_id_slot,
            colors.secondary_text,
        ));
    }

    match pc.thermal_mode {
        CoreThermalMode::InlinePerCore => {}
        CoreThermalMode::DedicatedSubGrid => {
            col = col.push(widget::divider::horizontal::default());
            if let Some(ref caption) = pc.thermal_caption {
                col = col.push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(5)
                        .width(Length::Fill)
                        .push(crate::widgets::tinted_icon(
                            PulseIcon::Thermal,
                            colors.icon,
                            12.0,
                        ))
                        .push(
                            widget::text::caption(caption.clone())
                                .size(10.5)
                                .font(font::semibold())
                                .wrapping(Wrapping::None)
                                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
                        ),
                );
            }
            col = col.push(render_thermal_sub_grid(
                &pc.thermal_tiles,
                pc.thermal_grid_columns,
                colors.secondary_text,
            ));
        }
        CoreThermalMode::PackageFallback => {
            if let Some(ref caption) = pc.thermal_caption {
                col = col.push(muted_caption(caption.clone(), colors.secondary_text));
            }
        }
    }

    section_card(col)
}

fn render_core_matrix<'a>(
    cores: &[CoreCellModel],
    wide_id_slot: bool,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let row_count = cores.len().div_ceil(2);
    let mut matrix = widget::column::with_capacity(row_count)
        .spacing(4)
        .width(Length::Fill);

    for pair in cores.chunks(2) {
        let mut row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill);

        row = row.push(
            widget::container(render_core_cell(&pair[0], wide_id_slot, secondary_color))
                .width(Length::FillPortion(1)),
        );

        if let Some(second) = pair.get(1) {
            row = row.push(
                widget::container(render_core_cell(second, wide_id_slot, secondary_color))
                    .width(Length::FillPortion(1)),
            );
        } else {
            row = row.push(widget::space::horizontal().width(Length::FillPortion(1)));
        }

        matrix = matrix.push(row);
    }

    matrix.into()
}

fn render_core_cell<'a>(
    cell: &CoreCellModel,
    wide_id_slot: bool,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let id_width = if wide_id_slot { 34.0 } else { 26.0 };
    let id_el = widget::container(mono_text(cell.core_label.clone(), 10.5, secondary_color))
        .width(Length::Fixed(id_width));

    let row: Element<'a, Message> = if cell.online {
        let usage_el =
            widget::container(mono_text(cell.usage_text.clone(), 10.5, cell.usage_color))
                .width(Length::Fixed(31.0))
                .align_x(Horizontal::Right);

        let mut r = widget::row::with_capacity(5)
            .align_y(Alignment::Center)
            .spacing(4)
            .width(Length::Fill)
            .push(id_el)
            .push(usage_el)
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(cell.freq_text.clone(), 10.5, cell.freq_color));

        if let Some(ref temp_text) = cell.inline_temp_text {
            let temp_el =
                widget::container(mono_text(temp_text.clone(), 10.5, cell.inline_temp_color))
                    .width(Length::Fixed(35.0))
                    .align_x(Horizontal::Right);
            r = r.push(temp_el);
        }

        r.into()
    } else {
        widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(4)
            .width(Length::Fill)
            .push(id_el)
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(
                fl!("tab-cpu-core-offline"),
                10.0,
                secondary_color,
            ))
            .into()
    };

    widget::container(row)
        .padding(Padding::from([3, 6]))
        .width(Length::Fill)
        .class(theme::Container::custom(subtle_cell_style))
        .into()
}

fn render_thermal_sub_grid<'a>(
    tiles: &[CoreThermalTileModel],
    columns: usize,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let cols = columns.clamp(1, 3);
    let row_count = tiles.len().div_ceil(cols);
    let mut grid = widget::column::with_capacity(row_count)
        .spacing(4)
        .width(Length::Fill);

    for chunk in tiles.chunks(cols) {
        let mut row = widget::row::with_capacity(cols)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill);

        for tile in chunk {
            let tile_row = widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .spacing(4)
                .width(Length::Fill)
                .push(
                    widget::text::caption(tile.label.clone())
                        .size(10.0)
                        .wrapping(Wrapping::None)
                        .class(theme::Text::Color(rgba8_to_color(secondary_color))),
                )
                .push(widget::space::horizontal().width(Length::Fill))
                .push(mono_text(tile.temp_text.clone(), 10.5, tile.temp_color));

            let tile_box = widget::container(tile_row)
                .padding(Padding::from([3, 6]))
                .width(Length::FillPortion(1))
                .class(theme::Container::custom(subtle_cell_style));

            row = row.push(tile_box);
        }

        for _ in chunk.len()..cols {
            row = row.push(widget::space::horizontal().width(Length::FillPortion(1)));
        }

        grid = grid.push(row);
    }

    grid.into()
}

fn render_processes_section<'a>(ctx: &TabContext<'a>, model: &CpuTabModel) -> Element<'a, Message> {
    let colors = model.colors;

    match &model.processes {
        TopProcessesSection::FlatpakRestricted => {
            let detail = fl!("tab-cpu-flatpak-process-detail");
            flatpak_banner(Some(detail.as_str()), &ctx.resolver, ctx.config)
        }
        TopProcessesSection::Sampling => {
            let col = widget::column::with_capacity(2)
                .spacing(6)
                .width(Length::Fill)
                .push(section_header(
                    PulseIcon::Cpu,
                    colors.icon,
                    fl!("tab-cpu-section-top-processes"),
                    None,
                ))
                .push(muted_caption(
                    fl!("tab-cpu-sampling-processes"),
                    colors.secondary_text,
                ));
            section_card(col)
        }
        TopProcessesSection::Processes(rows) => render_processes_list_card(rows, colors),
    }
}

fn render_processes_list_card<'a>(
    rows: &[TopProcessRowModel],
    colors: CpuTabColors,
) -> Element<'a, Message> {
    let count_tag = mono_text(
        fl!("tab-cpu-top-count", count = rows.len().to_string()),
        10.0,
        colors.secondary_text,
    );

    let col_header = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("tab-cpu-col-process"))
                .size(9.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::caption(fl!("tab-cpu-col-pid-threads-state"))
                .size(9.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        )
        .push(
            widget::container(
                widget::text::caption(fl!("tab-cpu-col-cpu"))
                    .size(9.5)
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
            )
            .width(Length::Fixed(48.0))
            .align_x(Horizontal::Right),
        );

    let mut col = widget::column::with_capacity(rows.len() + 3)
        .spacing(4)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Cpu,
            colors.icon,
            fl!("tab-cpu-section-top-processes"),
            Some(count_tag),
        ))
        .push(col_header)
        .push(widget::divider::horizontal::default());

    for proc_row in rows {
        let r = widget::row::with_capacity(4)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(
                widget::text::caption(proc_row.name_display.clone())
                    .size(11.0)
                    .font(font::semibold())
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
            )
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(
                proc_row.meta_text.clone(),
                10.0,
                colors.secondary_text,
            ))
            .push(
                widget::container(mono_text(
                    proc_row.cpu_text.clone(),
                    11.0,
                    proc_row.cpu_color,
                ))
                .width(Length::Fixed(48.0))
                .align_x(Horizontal::Right)
                .align_y(Vertical::Center),
            );
        col = col.push(r);
    }

    section_card(col)
}

fn subtle_cell_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if theme.transparent {
        Color {
            a: base.a.min(0.32),
            ..base
        }
    } else {
        base.scale_alpha(0.55)
    };
    let border = if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.32)
    };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        text_color: Some(bg_layer.on.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: cosmic.corner_radii.radius_xs.into(),
        },
        snap: true,
        ..Default::default()
    }
}

// ============================================================================
// Pure View-Model Construction
// ============================================================================

fn build_cpu_tab_model(ctx: &TabContext<'_>, raw_model_name: Option<&str>) -> CpuTabModel {
    let cpu = &ctx.snapshot.cpu;
    let usage = cpu.usage_percent.filter(|v| v.is_finite());
    let temp_c = extract_package_temp_celsius(cpu);
    let (avg_freq_mhz, max_freq_mhz) = extract_avg_max_frequencies(cpu);

    let usage_severity = usage.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.cpu_usage.evaluate_high(v)
    });
    let temp_severity = temp_c.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.cpu_temp_c.evaluate_high(v)
    });
    let overall_severity = usage_severity.max(temp_severity);

    let (usage_colors, colors) = resolve_cpu_tab_colors(
        ctx,
        usage,
        temp_c,
        usage_severity,
        temp_severity,
        overall_severity,
    );

    let summary = build_summary_model(
        ctx,
        raw_model_name,
        usage,
        temp_c,
        avg_freq_mhz,
        max_freq_mhz,
        usage_severity,
        temp_severity,
        overall_severity,
        usage_colors,
        colors,
    );

    let scheduler = build_scheduler_model(cpu, colors);
    let per_core = build_per_core_model(ctx, cpu, temp_c, usage_colors, colors);
    let processes = build_processes_section(ctx, &cpu.top_processes, colors);

    CpuTabModel {
        colors,
        summary,
        scheduler,
        per_core,
        processes,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_summary_model(
    ctx: &TabContext<'_>,
    raw_model_name: Option<&str>,
    usage: Option<f32>,
    temp_c: Option<f32>,
    avg_freq_mhz: Option<f32>,
    max_freq_mhz: Option<f32>,
    usage_severity: AlertSeverity,
    temp_severity: AlertSeverity,
    overall_severity: AlertSeverity,
    usage_colors: ResolvedModuleColors,
    colors: CpuTabColors,
) -> CpuSummaryModel {
    let cpu = &ctx.snapshot.cpu;
    let total_cores = cpu.cores.len();
    let online_cores = cpu.cores.iter().filter(|c| c.online).count();
    let core_badge = format_core_count_badge(online_cores, total_cores);

    let model_full = raw_model_name
        .and_then(clean_cpu_model_name)
        .unwrap_or_else(|| fl!("tab-cpu-default-model"));
    let model_display = truncate_ellipsis(&model_full, MAX_MODEL_NAME_CHARS);

    let usage_text = fmt_percent(usage, 1).to_string();
    let temp_text = fmt_temp(temp_c, ctx.config.units.temp, 0).to_string();
    let avg_freq_text = fmt_detail_freq_mhz(avg_freq_mhz);
    let max_freq_text = fmt_detail_freq_mhz(max_freq_mhz);

    let history_range = ctx.ui_state.cpu_history_range;
    let history_slice = ctx.history_for_range(history_range);
    let sparkline_series = build_cpu_sparkline_series(history_slice, usage);
    let mut sparkline_config = AreaSparklineConfig::from_module_colors(usage_colors);
    sparkline_config.stroke = colors.sparkline_stroke;

    let sparkline_caption = build_sparkline_caption(
        history_range,
        !ctx.history_300s.is_empty(),
        sparkline_series.is_empty(),
    );

    let breakdown = build_breakdown_items(cpu.breakdown, colors);

    CpuSummaryModel {
        model_display,
        core_badge,
        usage_text,
        temp_text,
        avg_freq_text,
        max_freq_text,
        has_avg_freq: avg_freq_mhz.is_some(),
        has_max_freq: max_freq_mhz.is_some(),
        usage_severity,
        temp_severity,
        overall_severity,
        history_range,
        sparkline_caption,
        sparkline_series,
        sparkline_config,
        breakdown,
    }
}

fn build_breakdown_items(
    breakdown: Option<CpuBreakdown>,
    colors: CpuTabColors,
) -> Vec<BreakdownItemModel> {
    let Some(b) = breakdown else {
        return vec![
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-user"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-sys"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-iowait"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
            BreakdownItemModel {
                label: fl!("tab-cpu-breakdown-irq"),
                value_text: String::from("--%"),
                value_color: colors.secondary_text,
            },
        ];
    };

    let user = finite_non_neg(b.user_percent);
    let sys = finite_non_neg(b.system_percent);
    let iowait = finite_non_neg(b.iowait_percent);
    let irq = finite_non_neg(b.irq_percent);
    let steal = finite_non_neg(b.steal_percent);

    let mut items = Vec::with_capacity(5);
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-user"),
        value_text: fmt_percent(user, 1).to_string(),
        value_color: if user.is_some() {
            colors.icon
        } else {
            colors.secondary_text
        },
    });
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-sys"),
        value_text: fmt_percent(sys, 1).to_string(),
        value_color: if sys.is_some() {
            colors.accent_text
        } else {
            colors.secondary_text
        },
    });
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-iowait"),
        value_text: fmt_percent(iowait, 1).to_string(),
        value_color: match iowait {
            Some(v) if v >= IOWAIT_WARN_PERCENT => colors.warn,
            Some(_) => colors.primary_text,
            None => colors.secondary_text,
        },
    });
    items.push(BreakdownItemModel {
        label: fl!("tab-cpu-breakdown-irq"),
        value_text: fmt_percent(irq, 1).to_string(),
        value_color: if irq.is_some() {
            colors.primary_text
        } else {
            colors.secondary_text
        },
    });

    if let Some(s) = steal
        && s >= STEAL_DISPLAY_MIN_PERCENT
    {
        items.push(BreakdownItemModel {
            label: fl!("tab-cpu-breakdown-steal"),
            value_text: fmt_percent(Some(s), 1).to_string(),
            value_color: if s >= STEAL_WARN_PERCENT {
                colors.warn
            } else {
                colors.primary_text
            },
        });
    }

    items
}

fn build_scheduler_model(cpu: &CpuSnapshot, colors: CpuTabColors) -> SchedulerCardModel {
    let mut rows = Vec::with_capacity(8);

    let governor = clean_meta_token(cpu.governor.as_deref());
    rows.push(MetadataRowModel {
        label: fl!("tab-cpu-label-governor"),
        value: governor.clone().unwrap_or_else(|| String::from("--")),
        value_color: if governor.is_some() {
            colors.primary_text
        } else {
            colors.secondary_text
        },
    });

    let driver = clean_meta_token(cpu.scaling_driver.as_deref());
    rows.push(MetadataRowModel {
        label: fl!("tab-cpu-label-scaling-driver"),
        value: driver.clone().unwrap_or_else(|| String::from("--")),
        value_color: if driver.is_some() {
            colors.primary_text
        } else {
            colors.secondary_text
        },
    });

    if let Some(epp) = clean_meta_token(cpu.energy_performance_preference.as_deref()) {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-epp"),
            value: epp,
            value_color: colors.primary_text,
        });
    }

    push_load_and_activity_rows(cpu, colors, &mut rows);
    SchedulerCardModel { rows }
}

fn push_load_and_activity_rows(
    cpu: &CpuSnapshot,
    colors: CpuTabColors,
    rows: &mut Vec<MetadataRowModel>,
) {
    if let Some(load) = cpu.load_avg {
        let one = finite_non_neg(load.one);
        let five = finite_non_neg(load.five);
        let fifteen = finite_non_neg(load.fifteen);
        let has_any_load = one.is_some() || five.is_some() || fifteen.is_some();
        let load_text = format!(
            "{} / {} / {}",
            fmt_load_avg(one),
            fmt_load_avg(five),
            fmt_load_avg(fifteen),
        );
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-load-avg"),
            value: load_text,
            value_color: if has_any_load {
                colors.primary_text
            } else {
                colors.secondary_text
            },
        });
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-scheduler-entities"),
            value: fl!(
                "tab-cpu-scheduler-entities-value",
                runnable = load.runnable_entities.to_string(),
                total = load.total_entities.to_string(),
            ),
            value_color: colors.primary_text,
        });
    } else {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-load-avg"),
            value: String::from("-- / -- / --"),
            value_color: colors.secondary_text,
        });
    }

    if cpu.procs_running.is_some() || cpu.procs_blocked.is_some() {
        let run_str = cpu
            .procs_running
            .as_ref()
            .map_or_else(|| String::from("--"), ToString::to_string);
        let blk_str = cpu
            .procs_blocked
            .as_ref()
            .map_or_else(|| String::from("--"), ToString::to_string);
        let value_color = if cpu.procs_blocked.is_some_and(|b| b > 0) {
            colors.warn
        } else {
            colors.primary_text
        };
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-tasks"),
            value: fl!("tab-cpu-tasks-value", running = run_str, blocked = blk_str,),
            value_color,
        });
    }

    if let Some(ctxt) = cpu
        .context_switches_per_sec
        .filter(|v| v.is_finite() && *v >= 0.0)
    {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-context-switches"),
            value: fmt_rate_per_sec(ctxt),
            value_color: colors.primary_text,
        });
    }

    if let Some(intr) = cpu
        .interrupts_per_sec
        .filter(|v| v.is_finite() && *v >= 0.0)
    {
        rows.push(MetadataRowModel {
            label: fl!("tab-cpu-label-interrupts"),
            value: fmt_rate_per_sec(intr),
            value_color: colors.primary_text,
        });
    }
}

fn build_per_core_model(
    ctx: &TabContext<'_>,
    cpu: &CpuSnapshot,
    package_temp_c: Option<f32>,
    usage_colors: ResolvedModuleColors,
    colors: CpuTabColors,
) -> PerCoreCardModel {
    let temp_unit = ctx.config.units.temp;
    let usage_alert = &ctx.config.alerts.cpu_usage;
    let temp_alert = &ctx.config.alerts.cpu_temp_c;

    let core_values = PerCoreValues::from_percentages(cpu.cores.iter().map(|c| {
        if c.online {
            c.usage_percent.unwrap_or(0.0)
        } else {
            0.0
        }
    }));
    let core_grid_config = per_core_grid_config(usage_colors, usage_alert);

    let (thermal_mode, inline_temps, subgrid_readings) =
        correlate_core_temps(&cpu.cores, &cpu.coretemp.core_temps);

    let cores: Vec<CoreCellModel> = cpu
        .cores
        .iter()
        .map(|core| {
            build_core_cell_model(
                core,
                thermal_mode,
                inline_temps.get(&core.core_id).copied(),
                temp_unit,
                usage_alert,
                temp_alert,
                colors,
            )
        })
        .collect();

    let thermal_tiles = build_thermal_tiles(&subgrid_readings, temp_unit, temp_alert, colors);
    let thermal_grid_columns = if thermal_tiles
        .iter()
        .all(|t| t.label.chars().count() <= SHORT_THERMAL_LABEL_MAX_CHARS)
    {
        3
    } else {
        2
    };

    let (header_summary, thermal_caption) = build_per_core_summary_and_caption(
        &cpu.cores,
        thermal_mode,
        &subgrid_readings,
        thermal_tiles.len(),
        package_temp_c,
        temp_unit,
    );

    PerCoreCardModel {
        header_summary,
        core_values,
        core_grid_config,
        thermal_mode,
        cores,
        thermal_tiles,
        thermal_grid_columns,
        thermal_caption,
    }
}

fn build_thermal_tiles(
    readings: &[CoreTempReading],
    temp_unit: TempUnit,
    temp_alert: &AlertThreshold,
    colors: CpuTabColors,
) -> Vec<CoreThermalTileModel> {
    readings
        .iter()
        .map(|r| {
            let severity = temp_alert.evaluate_high(r.celsius);
            let temp_color = color_for_severity(severity, colors);
            let clean_label = sanitize_inline_text(r.label.trim());
            let display_label = if clean_label.is_empty() {
                format!("temp{}", r.index)
            } else {
                truncate_ellipsis(&clean_label, MAX_THERMAL_LABEL_CHARS)
            };
            CoreThermalTileModel {
                hwmon_index: r.index,
                parsed_core_id: parse_core_temp_label_id(&r.label),
                label: display_label,
                temp_text: fmt_temp(Some(r.celsius), temp_unit, 0).to_string(),
                severity,
                temp_color,
            }
        })
        .collect()
}

fn build_per_core_summary_and_caption(
    cores: &[CoreSnapshot],
    thermal_mode: CoreThermalMode,
    subgrid_readings: &[CoreTempReading],
    tile_count: usize,
    package_temp_c: Option<f32>,
    temp_unit: TempUnit,
) -> (Option<String>, Option<String>) {
    let thermal_caption = match thermal_mode {
        CoreThermalMode::InlinePerCore => None,
        CoreThermalMode::DedicatedSubGrid => {
            let peak_c = subgrid_readings
                .iter()
                .map(|r| r.celsius)
                .filter(|v| v.is_finite())
                .reduce(f32::max);
            Some(match peak_c {
                Some(peak) => fl!(
                    "tab-cpu-core-temps-peak",
                    peak = fmt_temp(Some(peak), temp_unit, 0).to_string(),
                ),
                None => fl!("tab-cpu-core-temps-title"),
            })
        }
        CoreThermalMode::PackageFallback => Some(match package_temp_c {
            Some(pkg) => fl!(
                "tab-cpu-core-temps-unavailable-pkg",
                temp = fmt_temp(Some(pkg), temp_unit, 0).to_string(),
            ),
            None => fl!("tab-cpu-core-temps-unavailable"),
        }),
    };

    let total_cores = cores.len();
    let online_cores = cores.iter().filter(|c| c.online).count();
    let header_summary =
        format_core_count_badge(online_cores, total_cores).map(|core_part| match thermal_mode {
            CoreThermalMode::InlinePerCore => core_part,
            CoreThermalMode::DedicatedSubGrid => fl!(
                "tab-cpu-per-core-summary-sensors",
                cores = core_part,
                count = tile_count,
            ),
            CoreThermalMode::PackageFallback => match package_temp_c {
                Some(pkg) => fl!(
                    "tab-cpu-per-core-summary-pkg",
                    cores = core_part,
                    temp = fmt_temp(Some(pkg), temp_unit, 0).to_string(),
                ),
                None => core_part,
            },
        });

    (header_summary, thermal_caption)
}

fn build_core_cell_model(
    core: &CoreSnapshot,
    thermal_mode: CoreThermalMode,
    inline_temp_c: Option<f32>,
    temp_unit: TempUnit,
    usage_alert: &AlertThreshold,
    temp_alert: &AlertThreshold,
    colors: CpuTabColors,
) -> CoreCellModel {
    let core_label = format!("C{:02}", core.core_id);
    if !core.online {
        return CoreCellModel {
            core_id: core.core_id,
            core_label,
            online: false,
            usage_text: String::from("--%"),
            usage_color: colors.secondary_text,
            freq_text: String::from("--MHz"),
            freq_color: colors.secondary_text,
            inline_temp_text: match thermal_mode {
                CoreThermalMode::InlinePerCore | CoreThermalMode::PackageFallback => {
                    Some(String::from("--"))
                }
                CoreThermalMode::DedicatedSubGrid => None,
            },
            inline_temp_color: colors.secondary_text,
        };
    }

    let usage = core.usage_percent.filter(|v| v.is_finite());
    let usage_text = fmt_percent(usage, 0).to_string();
    let usage_color = match usage {
        Some(v) => color_for_severity(usage_alert.evaluate_high(v), colors),
        None => colors.secondary_text,
    };

    let freq_mhz = core.freq_mhz().filter(|v| v.is_finite() && *v > 0.0);
    let freq_text = fmt_cpu_freq_mhz(freq_mhz).to_string();
    let freq_color = if freq_mhz.is_some() {
        colors.primary_text
    } else {
        colors.secondary_text
    };

    let (inline_temp_text, inline_temp_color) = match thermal_mode {
        CoreThermalMode::InlinePerCore => match inline_temp_c.filter(|v| v.is_finite()) {
            Some(c) => (
                Some(fmt_temp(Some(c), temp_unit, 0).to_string()),
                color_for_severity(temp_alert.evaluate_high(c), colors),
            ),
            None => (Some(String::from("--")), colors.secondary_text),
        },
        CoreThermalMode::DedicatedSubGrid => (None, colors.secondary_text),
        CoreThermalMode::PackageFallback => (Some(String::from("--")), colors.secondary_text),
    };

    CoreCellModel {
        core_id: core.core_id,
        core_label,
        online: true,
        usage_text,
        usage_color,
        freq_text,
        freq_color,
        inline_temp_text,
        inline_temp_color,
    }
}

fn build_processes_section(
    ctx: &TabContext<'_>,
    top_processes: &[ProcessCpuUsage],
    colors: CpuTabColors,
) -> TopProcessesSection {
    if ctx.in_flatpak {
        return TopProcessesSection::FlatpakRestricted;
    }
    if top_processes.is_empty() {
        return TopProcessesSection::Sampling;
    }

    let usage_alert = &ctx.config.alerts.cpu_usage;
    let rows = top_processes
        .iter()
        .take(TOP_PROCESS_DISPLAY_LIMIT)
        .map(|proc_entry| {
            let cleaned_name = sanitize_inline_text(proc_entry.name.trim());
            let name_display = if cleaned_name.is_empty() {
                fl!("tab-cpu-process-unknown")
            } else {
                truncate_ellipsis(&cleaned_name, MAX_PROC_NAME_CHARS)
            };

            let state_char = if proc_entry.state.is_ascii_graphic() {
                proc_entry.state
            } else {
                '?'
            };
            let meta_text = fl!(
                "tab-cpu-process-meta",
                pid = proc_entry.pid.to_string(),
                threads = proc_entry.threads.to_string(),
                state = state_char.to_string(),
            );

            let pct = finite_non_neg(proc_entry.cpu_percent);
            let cpu_text = fmt_percent(pct, 1).to_string();
            let cpu_color = match pct {
                Some(v) if v >= usage_alert.critical => colors.critical,
                Some(v) if v >= usage_alert.warn => colors.warn,
                Some(v) if v > 0.0 => colors.primary_text,
                _ => colors.secondary_text,
            };

            TopProcessRowModel {
                pid: proc_entry.pid,
                name_display,
                meta_text,
                cpu_text,
                cpu_color,
            }
        })
        .collect();

    TopProcessesSection::Processes(rows)
}

// ============================================================================
// Pure Telemetry Correlation, Color & Formatting Helpers
// ============================================================================

/// Parses the numeric core ID `<N>` from a `coretemp` label such as `"Core 0"`, `"Core 4"`,
/// or `"Core 44"` (case-insensitive `"core <u32>"`). Returns `None` for non-core labels
/// such as `"Package id 0"`, `"Tccd1"`, or `"temp2"`.
fn parse_core_temp_label_id(label: &str) -> Option<u32> {
    let mut parts = label.split_whitespace();
    let prefix = parts.next()?;
    if !prefix.eq_ignore_ascii_case("core") {
        return None;
    }
    let digits = parts.next()?;
    if parts.next().is_some() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok()
}

/// Correlates sparse / non-contiguous `coretemp` / `k10temp` readings safely against logical
/// CPUs without ever indexing `cores` by hwmon channel or APIC core ID.
///
/// Selects [`CoreThermalMode::InlinePerCore`] ONLY when every finite reading parses to a unique
/// `Core <id>` matching a distinct logical `core_id` 1:1 across all logical CPUs. Otherwise,
/// sparse hybrid (`Core 0, Core 4, ..., Core 44`), Hyper-Threading (`Core 0..7` on 16 threads),
/// and AMD CCD (`Tccd1`, `Tccd2`) sensors render in [`CoreThermalMode::DedicatedSubGrid`].
fn correlate_core_temps(
    cores: &[CoreSnapshot],
    core_temps: &[CoreTempReading],
) -> (CoreThermalMode, HashMap<u32, f32>, Vec<CoreTempReading>) {
    let mut finite: Vec<CoreTempReading> = core_temps
        .iter()
        .filter(|r| r.celsius.is_finite())
        .cloned()
        .collect();

    if finite.is_empty() {
        return (CoreThermalMode::PackageFallback, HashMap::new(), Vec::new());
    }

    if !cores.is_empty() && finite.len() == cores.len() {
        let logical_ids: HashSet<u32> = cores.iter().map(|c| c.core_id).collect();
        let mut matched = HashMap::with_capacity(cores.len());
        let mut exact_one_to_one = true;

        for reading in &finite {
            let Some(parsed_id) = parse_core_temp_label_id(&reading.label) else {
                exact_one_to_one = false;
                break;
            };
            if !logical_ids.contains(&parsed_id)
                || matched.insert(parsed_id, reading.celsius).is_some()
            {
                exact_one_to_one = false;
                break;
            }
        }

        if exact_one_to_one && matched.len() == cores.len() {
            return (CoreThermalMode::InlinePerCore, matched, Vec::new());
        }
    }

    finite.sort_by(|a, b| {
        let pa = parse_core_temp_label_id(&a.label);
        let pb = parse_core_temp_label_id(&b.label);
        pa.is_none()
            .cmp(&pb.is_none())
            .then_with(|| pa.unwrap_or(u32::MAX).cmp(&pb.unwrap_or(u32::MAX)))
            .then_with(|| a.index.cmp(&b.index))
            .then_with(|| a.label.cmp(&b.label))
    });

    (CoreThermalMode::DedicatedSubGrid, HashMap::new(), finite)
}

fn resolve_cpu_tab_colors(
    ctx: &TabContext<'_>,
    usage: Option<f32>,
    temp_c: Option<f32>,
    usage_severity: AlertSeverity,
    temp_severity: AlertSeverity,
    overall_severity: AlertSeverity,
) -> (ResolvedModuleColors, CpuTabColors) {
    let usage_metric = usage.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.cpu_usage.warn,
            ctx.config.alerts.cpu_usage.critical,
        )
    });
    let temp_metric = temp_c.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.cpu_temp_c.warn,
            ctx.config.alerts.cpu_temp_c.critical,
        )
    });

    let usage_colors = ctx.module_colors(ModuleId::Cpu, usage_metric);
    let temp_colors = ctx.module_colors(ModuleId::Cpu, temp_metric);
    let accent_text = ctx.guarded_swatch(PresetSwatch::Accent);
    let ov = merged_cpu_override(&ctx.config.theme);

    let custom_icon_threshold = matches!(ov.icon, Some(ColorSpec::Threshold { .. }));
    let custom_text_threshold = matches!(ov.primary_text, Some(ColorSpec::Threshold { .. }));
    let custom_stroke_threshold = matches!(ov.graph_stroke, Some(ColorSpec::Threshold { .. }));

    let icon = resolve_severity_color(
        usage_colors.icon,
        usage_colors.warn,
        usage_colors.critical,
        overall_severity,
        custom_icon_threshold,
    );
    let usage_text = resolve_severity_color(
        usage_colors.primary_text,
        usage_colors.warn,
        usage_colors.critical,
        usage_severity,
        custom_text_threshold,
    );
    let sparkline_stroke = resolve_severity_color(
        usage_colors.graph_stroke,
        usage_colors.warn,
        usage_colors.critical,
        usage_severity,
        custom_stroke_threshold,
    );
    let temp_badge = if temp_c.is_none() {
        temp_colors.secondary_text
    } else if custom_text_threshold {
        temp_colors.primary_text
    } else if custom_icon_threshold {
        temp_colors.icon
    } else {
        resolve_severity_color(
            temp_colors.icon,
            temp_colors.warn,
            temp_colors.critical,
            temp_severity,
            false,
        )
    };
    let card_accent_border = match overall_severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(usage_colors.warn),
        AlertSeverity::Critical => Some(usage_colors.critical),
    };

    (
        usage_colors,
        CpuTabColors {
            icon,
            temp_badge,
            usage_text,
            primary_text: usage_colors.primary_text,
            secondary_text: usage_colors.secondary_text,
            accent_text,
            warn: usage_colors.warn,
            critical: usage_colors.critical,
            sparkline_stroke,
            card_accent_border,
        },
    )
}

fn merged_cpu_override(theme: &ThemeConfig) -> ModuleColorOverride {
    theme.module_overrides.get(&ModuleId::Cpu).map_or_else(
        || theme.global_override.clone(),
        |module_ov| module_ov.merge_over(&theme.global_override),
    )
}

const fn resolve_severity_color(
    normal: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return normal;
    }
    match severity {
        AlertSeverity::Normal => normal,
        AlertSeverity::Warn => warn,
        AlertSeverity::Critical => critical,
    }
}

const fn color_for_severity(severity: AlertSeverity, colors: CpuTabColors) -> Rgba8 {
    match severity {
        AlertSeverity::Normal => colors.primary_text,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

fn extract_package_temp_celsius(cpu: &CpuSnapshot) -> Option<f32> {
    cpu.coretemp
        .package_celsius
        .filter(|v| v.is_finite())
        .or_else(|| {
            cpu.coretemp
                .core_temps
                .iter()
                .map(|r| r.celsius)
                .filter(|v| v.is_finite())
                .reduce(f32::max)
        })
}

fn extract_avg_max_frequencies(cpu: &CpuSnapshot) -> (Option<f32>, Option<f32>) {
    let mut core_max_mhz: Option<f32> = None;
    let mut core_sum_mhz = 0.0_f64;
    let mut core_freq_count = 0_u32;

    for core in cpu.cores.iter().filter(|c| c.online) {
        if let Some(mhz) = core.freq_mhz().filter(|v| v.is_finite() && *v > 0.0) {
            core_max_mhz = Some(core_max_mhz.map_or(mhz, |cur| cur.max(mhz)));
            core_sum_mhz += f64::from(mhz);
            core_freq_count = core_freq_count.saturating_add(1);
        }
    }

    let derived_avg_mhz = if core_freq_count > 0 {
        #[allow(clippy::cast_possible_truncation)]
        Some((core_sum_mhz / f64::from(core_freq_count)) as f32)
    } else {
        None
    };

    let avg_mhz = cpu
        .avg_freq_mhz
        .filter(|v| v.is_finite() && *v > 0.0)
        .or(derived_avg_mhz);

    let explicit_max_mhz = cpu.max_freq_mhz.filter(|v| v.is_finite() && *v > 0.0);
    let max_mhz = match (explicit_max_mhz, core_max_mhz) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => avg_mhz,
    };

    (avg_mhz, max_mhz)
}

fn build_cpu_sparkline_series(
    history: &[HistoryPoint],
    current_usage: Option<f32>,
) -> SparklineSeries {
    if let Some(first_valid) = history
        .iter()
        .position(|pt| pt.cpu_percent.is_some_and(f32::is_finite))
    {
        return SparklineSeries::from_slice_mapped_downsampled(
            &history[first_valid..],
            100.0,
            |pt| pt.cpu_percent.filter(|v| v.is_finite()).unwrap_or(0.0),
        );
    }

    if let Some(usage) = current_usage.filter(|v| v.is_finite()) {
        return SparklineSeries::from_slice_mapped_downsampled(&[usage], 100.0, |&v| v);
    }

    SparklineSeries::empty()
}

fn build_sparkline_caption(
    range: HistoryRange,
    has_300s_history: bool,
    series_is_empty: bool,
) -> String {
    if series_is_empty {
        return fl!("tab-cpu-history-sampling");
    }
    match range {
        HistoryRange::Sec60 => fl!("tab-cpu-history-60s"),
        HistoryRange::Min5 if has_300s_history => fl!("tab-cpu-history-5m-downsampled"),
        HistoryRange::Min5 => fl!("tab-cpu-history-5m-warming-up"),
    }
}

fn per_core_grid_config(
    colors: ResolvedModuleColors,
    alerts: &AlertThreshold,
) -> PerCoreBarGridConfig {
    let mut cfg = PerCoreBarGridConfig::from_module_colors(colors);
    let warn = if alerts.warn.is_finite() {
        (alerts.warn / 100.0).clamp(0.0, 1.0)
    } else {
        cfg.warn_ratio
    };
    let crit = if alerts.critical.is_finite() {
        (alerts.critical / 100.0).clamp(warn, 1.0)
    } else {
        cfg.critical_ratio.max(warn)
    };
    cfg.warn_ratio = warn;
    cfg.critical_ratio = crit;
    cfg
}

fn fmt_detail_freq_mhz(mhz: Option<f32>) -> String {
    match mhz.filter(|v| v.is_finite() && *v > 0.0) {
        Some(m) if m >= 999.5 => format!("{:.2} GHz", m / 1_000.0),
        Some(m) => format!("{m:.0} MHz"),
        None => String::from("-- GHz"),
    }
}

fn fmt_rate_per_sec(rate: f64) -> String {
    let safe = if rate.is_finite() && rate > 0.0 {
        rate
    } else {
        0.0
    };
    let mut out = String::with_capacity(16);
    if safe >= 999_950.0 {
        let _ = write!(out, "{:.2} M/s", safe / 1_000_000.0);
    } else if safe >= 999.5 {
        let _ = write!(out, "{:.1} k/s", safe / 1_000.0);
    } else {
        let _ = write!(out, "{safe:.0} /s");
    }
    out
}

fn format_core_count_badge(online_cores: usize, total_cores: usize) -> Option<String> {
    if total_cores == 0 {
        None
    } else if online_cores == total_cores {
        Some(fl!("tab-cpu-core-count", count = total_cores))
    } else {
        Some(fl!(
            "tab-cpu-cores-online",
            online = online_cores.to_string(),
            total = total_cores.to_string(),
        ))
    }
}

fn finite_non_neg(val: f32) -> Option<f32> {
    if val.is_finite() {
        Some(val.max(0.0))
    } else {
        None
    }
}

fn clean_meta_token(raw: Option<&str>) -> Option<String> {
    let cleaned = sanitize_inline_text(raw?.trim());
    if cleaned.is_empty() {
        None
    } else {
        Some(truncate_ellipsis(&cleaned, MAX_METADATA_VALUE_CHARS))
    }
}

fn sanitize_inline_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if !ch.is_control() {
            out.push(ch);
        }
    }
    out
}

fn read_proc_cpuinfo_model(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    parse_proc_cpuinfo_reader(BufReader::new(file))
}

fn parse_proc_cpuinfo_reader<R: BufRead>(reader: R) -> Option<String> {
    let mut model_fallback: Option<String> = None;
    let mut hardware_fallback: Option<String> = None;
    let mut processor_fallback: Option<String> = None;

    for line_res in reader.lines().take(MAX_CPUINFO_LINES) {
        let Ok(line) = line_res else {
            break;
        };
        let Some((raw_key, raw_val)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key.trim();
        let val = raw_val.trim();
        if val.is_empty() {
            continue;
        }
        if key.eq_ignore_ascii_case("model name") {
            return Some(val.to_owned());
        }
        if model_fallback.is_none() && key.eq_ignore_ascii_case("model") {
            model_fallback = Some(val.to_owned());
        } else if hardware_fallback.is_none() && key.eq_ignore_ascii_case("hardware") {
            hardware_fallback = Some(val.to_owned());
        } else if processor_fallback.is_none()
            && key.eq_ignore_ascii_case("processor")
            && val.chars().any(|c| c.is_ascii_alphabetic())
        {
            processor_fallback = Some(val.to_owned());
        }
    }

    model_fallback.or(hardware_fallback).or(processor_fallback)
}

#[cfg(test)]
mod tests {
    use pulse_config::{PulseConfig, TempUnit, ThemeContext, ThresholdMode};
    use pulse_telemetry::{
        CoreSnapshot, CoreTempReading, CoretempSnapshot, CpuBreakdown, HistoryPoint, LoadAverage,
        ProcessCpuUsage, SystemSnapshot,
    };

    use super::*;
    use crate::views::tabs::TabUiState;

    /// Builds a realistic 24-core Intel Core Ultra 9 275HX snapshot (8 P-cores + 16 E-cores)
    /// with sparse non-contiguous `coretemp` indices (`temp2`, `temp6`, ..., `temp46`)
    /// intentionally passed out of order to verify deterministic natural sorting.
    fn make_hybrid_24core_snapshot() -> SystemSnapshot {
        // Real Bonobo WS sparse non-contiguous `coretemp` sensors (out of order).
        const SPARSE_SENSORS: &[(u32, &str, f32)] = &[
            (46, "Core 44", 59.0),
            (18, "Core 16", 48.0),
            (2, "Core 0", 52.0),
            (6, "Core 4", 50.0),
            (11, "Core 9", 46.5),
            (10, "Core 8", 45.0),
            (22, "Core 20", 49.0),
            (26, "Core 24", 47.0),
            (30, "Core 28", 48.5),
            (34, "Core 32", 49.0),
            (42, "Core 40", 51.0),
        ];

        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(38.4);
        snap.cpu.breakdown = Some(CpuBreakdown {
            user_percent: 28.1,
            system_percent: 7.4,
            iowait_percent: 2.2,
            irq_percent: 0.7,
            steal_percent: 0.0,
        });

        let mut cores = Vec::with_capacity(24);
        for id in 0..24_u32 {
            let is_p_core = id < 8;
            let freq_khz = if id == 2 {
                5_400_000
            } else if is_p_core {
                4_600_000
            } else {
                2_800_000
            };
            #[allow(clippy::cast_precision_loss)]
            let usage = if is_p_core {
                45.0 + (id as f32) * 5.0
            } else {
                12.0 + ((id - 8) as f32) * 2.0
            };
            cores.push(CoreSnapshot {
                core_id: id,
                usage_percent: Some(usage),
                freq_khz: Some(freq_khz),
                min_freq_khz: Some(800_000),
                max_freq_khz: Some(if is_p_core { 5_400_000 } else { 4_600_000 }),
                online: true,
            });
        }
        snap.cpu.cores = cores;
        snap.cpu.avg_freq_mhz = Some(3_433.3);
        snap.cpu.max_freq_mhz = Some(5_400.0);
        snap.cpu.governor = Some(String::from("powersave"));
        snap.cpu.scaling_driver = Some(String::from("intel_pstate"));
        snap.cpu.energy_performance_preference = Some(String::from("balance_performance"));
        snap.cpu.load_avg = Some(LoadAverage {
            one: 2.15,
            five: 1.84,
            fifteen: 1.42,
            runnable_entities: 3,
            total_entities: 1_240,
        });
        snap.cpu.procs_running = Some(2);
        snap.cpu.procs_blocked = Some(0);
        snap.cpu.context_switches_per_sec = Some(142_500.0);
        snap.cpu.interrupts_per_sec = Some(38_200.0);

        snap.cpu.coretemp = CoretempSnapshot {
            package_celsius: Some(54.2),
            package_max_celsius: Some(105.0),
            package_crit_celsius: Some(105.0),
            core_temps: SPARSE_SENSORS
                .iter()
                .map(|&(index, label, celsius)| CoreTempReading {
                    index,
                    label: String::from(label),
                    celsius,
                    max_celsius: Some(105.0),
                    crit_celsius: Some(105.0),
                })
                .collect(),
        };

        snap.cpu.top_processes = vec![
            make_proc(4821, "rustc", 24.5, 16, 'R'),
            make_proc(1902, "Web Content (isolated sandbox worker)", 6.2, 22, 'S'),
            make_proc(812, "cosmic-comp", 2.1, 8, 'S'),
        ];

        snap
    }

    fn make_proc(
        pid: u32,
        name: &str,
        cpu_percent: f32,
        threads: u32,
        state: char,
    ) -> ProcessCpuUsage {
        ProcessCpuUsage {
            pid,
            name: String::from(name),
            cpu_percent,
            total_jiffies: 100,
            threads,
            state,
        }
    }

    #[test]
    fn hybrid_24core_sparse_coretemp_renders_dedicated_thermal_subgrid_safely() {
        let snap = make_hybrid_24core_snapshot();
        let config = PulseConfig::default();
        let ui_state = TabUiState::new();
        let history_60s = vec![
            HistoryPoint {
                cpu_percent: Some(25.0),
                ..Default::default()
            },
            HistoryPoint {
                cpu_percent: Some(38.4),
                ..Default::default()
            },
        ];

        let ctx = TabContext::new(
            &config,
            &snap,
            &history_60s,
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );

        let model = build_cpu_tab_model(&ctx, Some("Intel(R) Core(TM) Ultra 9 275HX"));

        // Card 1: Summary
        assert_eq!(model.summary.model_display, "Intel Core Ultra 9 275HX");
        assert_eq!(model.summary.core_badge.as_deref(), Some("24 cores"));
        assert_eq!(model.summary.usage_text, "38.4%");
        assert_eq!(model.summary.temp_text, "54°C");
        assert_eq!(model.summary.max_freq_text, "5.40 GHz");
        assert_eq!(model.summary.avg_freq_text, "3.43 GHz");
        assert_eq!(model.summary.breakdown.len(), 4);
        assert_eq!(model.summary.breakdown[0].value_text, "28.1%");
        assert_eq!(model.summary.breakdown[1].value_text, "7.4%");
        assert_eq!(model.summary.breakdown[2].value_text, "2.2%");
        assert_eq!(model.summary.breakdown[3].value_text, "0.7%");

        // Card 2: System & Scheduler
        let row_val = |label: &str| -> Option<&str> {
            model
                .scheduler
                .rows
                .iter()
                .find(|r| r.label == label)
                .map(|r| r.value.as_str())
        };
        assert_eq!(row_val("Governor"), Some("powersave"));
        assert_eq!(row_val("Scaling Driver"), Some("intel_pstate"));
        assert_eq!(row_val("Energy Perf. Pref."), Some("balance_performance"));
        assert_eq!(
            row_val("Load Avg (1m / 5m / 15m)"),
            Some("2.15 / 1.84 / 1.42")
        );
        assert_eq!(
            row_val("Scheduler Entities"),
            Some("3 runnable / 1240 total")
        );
        assert_eq!(
            row_val("Tasks (Run / Blocked)"),
            Some("2 running / 0 blocked")
        );
        assert_eq!(row_val("Context Switches"), Some("142.5 k/s"));
        assert_eq!(row_val("Interrupts"), Some("38.2 k/s"));

        // Card 3: Per-Core Matrix + Sparse Non-Contiguous Thermal Sub-Grid
        assert_eq!(model.per_core.core_values.len(), 24);
        assert_eq!(model.per_core.cores.len(), 24);
        assert_eq!(
            model.per_core.thermal_mode,
            CoreThermalMode::DedicatedSubGrid
        );
        assert_eq!(model.per_core.thermal_grid_columns, 3);
        assert!(
            model
                .per_core
                .cores
                .iter()
                .all(|c| c.inline_temp_text.is_none())
        );
        assert_eq!(
            model.per_core.header_summary.as_deref(),
            Some("24 cores · 11 sensors")
        );
        assert_eq!(
            model.per_core.thermal_caption.as_deref(),
            Some("Core / Die Temperatures · peak 59°C")
        );

        let ordered_labels: Vec<&str> = model
            .per_core
            .thermal_tiles
            .iter()
            .map(|t| t.label.as_str())
            .collect();
        assert_eq!(
            ordered_labels,
            vec![
                "Core 0", "Core 4", "Core 8", "Core 9", "Core 16", "Core 20", "Core 24", "Core 28",
                "Core 32", "Core 40", "Core 44",
            ]
        );
        assert_eq!(model.per_core.thermal_tiles[10].hwmon_index, 46);
        assert_eq!(model.per_core.thermal_tiles[10].temp_text, "59°C");

        // Verify the full libcosmic Element tree constructs cleanly without panicking.
        let _element = view(&ctx);
    }

    fn make_core_temp(index: u32, label: &str, celsius: f32) -> CoreTempReading {
        CoreTempReading {
            index,
            label: String::from(label),
            celsius,
            max_celsius: None,
            crit_celsius: None,
        }
    }

    #[test]
    fn exact_one_to_one_coretemp_maps_inline_even_with_non_contiguous_core_ids() {
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(52.0);
        snap.cpu.cores = vec![
            CoreSnapshot {
                core_id: 0,
                usage_percent: Some(40.0),
                freq_khz: Some(3_800_000),
                online: true,
                ..Default::default()
            },
            CoreSnapshot {
                core_id: 2,
                usage_percent: Some(85.0),
                freq_khz: Some(4_900_000),
                online: true,
                ..Default::default()
            },
            CoreSnapshot {
                core_id: 4,
                usage_percent: Some(15.0),
                freq_khz: Some(850_000),
                online: true,
                ..Default::default()
            },
            CoreSnapshot {
                core_id: 6,
                usage_percent: Some(0.0),
                freq_khz: None,
                online: false,
                ..Default::default()
            },
        ];
        snap.cpu.coretemp = CoretempSnapshot {
            package_celsius: Some(68.0),
            core_temps: vec![
                make_core_temp(2, "Core 0", 60.0),
                make_core_temp(7, "Core 2", 92.0),
                make_core_temp(11, "Core 4", 55.0),
                make_core_temp(15, "Core 6", 50.0),
            ],
            ..Default::default()
        };

        let mut config = PulseConfig::default();
        config.units.temp = TempUnit::Fahrenheit;
        let ui_state = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );

        let model = build_cpu_tab_model(&ctx, Some("Test Quad Core"));
        assert_eq!(model.per_core.thermal_mode, CoreThermalMode::InlinePerCore);
        assert_eq!(model.per_core.thermal_tiles.len(), 0);
        assert!(model.per_core.thermal_caption.is_none());
        assert_eq!(model.summary.core_badge.as_deref(), Some("3/4 online"));
        assert_eq!(model.per_core.header_summary.as_deref(), Some("3/4 online"));

        // Core 0 (60°C = 140°F)
        assert_eq!(model.per_core.cores[0].core_label, "C00");
        assert_eq!(model.per_core.cores[0].freq_text, "3.8GHz");
        assert_eq!(
            model.per_core.cores[0].inline_temp_text.as_deref(),
            Some("140°F")
        );

        // Core 2 (92°C = 198°F -> critical temp color, 85% -> warn usage color)
        assert_eq!(model.per_core.cores[1].core_label, "C02");
        assert_eq!(model.per_core.cores[1].usage_color, model.colors.warn);
        assert_eq!(
            model.per_core.cores[1].inline_temp_text.as_deref(),
            Some("198°F")
        );
        assert_eq!(
            model.per_core.cores[1].inline_temp_color,
            model.colors.critical
        );

        // Core 4 sub-GHz MHz formatting
        assert_eq!(model.per_core.cores[2].freq_text, "850MHz");

        // Core 6 offline
        assert!(!model.per_core.cores[3].online);
        assert_eq!(
            model.per_core.cores[3].inline_temp_text.as_deref(),
            Some("--")
        );

        let _element = view(&ctx);
    }

    #[test]
    fn hyperthreading_and_amd_ccd_sensors_use_dedicated_subgrid() {
        // Case A: 8c/16t Hyper-Threading CPU with 8 physical Core 0..7 sensors.
        let mut ht_snap = SystemSnapshot::default();
        ht_snap.cpu.cores = (0..16_u32)
            .map(|id| CoreSnapshot {
                core_id: id,
                usage_percent: Some(20.0),
                freq_khz: Some(4_000_000),
                online: true,
                ..Default::default()
            })
            .collect();
        ht_snap.cpu.coretemp.core_temps = (0..8_u32)
            .map(|i| CoreTempReading {
                index: i + 2,
                label: format!("Core {i}"),
                celsius: 50.0 + f32::from(u8::try_from(i).unwrap_or(0)),
                max_celsius: None,
                crit_celsius: None,
            })
            .collect();

        let config = PulseConfig::default();
        let ui_state = TabUiState::new();
        let ht_ctx = TabContext::new(
            &config,
            &ht_snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );
        let ht_model = build_cpu_tab_model(&ht_ctx, None);
        assert_eq!(
            ht_model.per_core.thermal_mode,
            CoreThermalMode::DedicatedSubGrid
        );
        assert_eq!(ht_model.per_core.thermal_tiles.len(), 8);
        assert_eq!(ht_model.per_core.thermal_grid_columns, 3);

        // Case B: AMD Ryzen CCD sensors with longer label -> 2-column sub-grid.
        let mut amd_snap = SystemSnapshot::default();
        amd_snap.cpu.cores = (0..2_u32)
            .map(|id| CoreSnapshot {
                core_id: id,
                usage_percent: Some(15.0),
                freq_khz: Some(4_500_000),
                online: true,
                ..Default::default()
            })
            .collect();
        amd_snap.cpu.coretemp.core_temps = vec![
            CoreTempReading {
                index: 3,
                label: String::from("Tccd1 Die 0"),
                celsius: 62.0,
                max_celsius: None,
                crit_celsius: None,
            },
            CoreTempReading {
                index: 4,
                label: String::from("Tccd2 Die 1"),
                celsius: 64.0,
                max_celsius: None,
                crit_celsius: None,
            },
        ];

        let amd_ctx = TabContext::new(
            &config,
            &amd_snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );
        let amd_model = build_cpu_tab_model(&amd_ctx, Some("AMD Ryzen 9 9950X 16-Core Processor"));
        assert_eq!(
            amd_model.per_core.thermal_mode,
            CoreThermalMode::DedicatedSubGrid
        );
        assert_eq!(amd_model.per_core.thermal_grid_columns, 2);
        assert_eq!(amd_model.per_core.thermal_tiles.len(), 2);
        assert_eq!(amd_model.per_core.thermal_tiles[0].label, "Tccd1 Die 0");
        assert_eq!(amd_model.per_core.thermal_tiles[1].label, "Tccd2 Die 1");

        let _element = view(&amd_ctx);
    }

    #[test]
    fn history_range_60s_vs_5m_downsamples_300s_and_falls_back_cleanly() {
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(50.0);

        // 60s history with a leading warm-up `None` sample followed by 10 live samples.
        let mut history_60s = vec![HistoryPoint {
            cpu_percent: None,
            ..Default::default()
        }];
        for i in 1..=10_u16 {
            history_60s.push(HistoryPoint {
                cpu_percent: Some(f32::from(i) * 5.0),
                ..Default::default()
            });
        }

        // Full 300s (5-minute) history: first half 20%, second half 80%.
        let mut history_300s = Vec::with_capacity(300);
        for i in 0..300 {
            history_300s.push(HistoryPoint {
                cpu_percent: Some(if i < 150 { 20.0 } else { 80.0 }),
                ..Default::default()
            });
        }

        let config = PulseConfig::default();

        // 1. 60s mode: skips leading `None`, preserves 10 points.
        let mut ui = TabUiState::new();
        ui.cpu_history_range = HistoryRange::Sec60;
        {
            let ctx_60s = TabContext::new(
                &config,
                &snap,
                &history_60s,
                &history_300s,
                ThemeContext::cosmic_dark(),
                &ui,
                false,
                false,
            );
            let model_60s = build_cpu_tab_model(&ctx_60s, None);
            assert_eq!(model_60s.summary.history_range, HistoryRange::Sec60);
            assert_eq!(model_60s.summary.sparkline_series.len(), 10);
            assert_eq!(model_60s.summary.sparkline_caption, "60s history · 0–100%");
            assert!((model_60s.summary.sparkline_series.as_slice()[0] - 0.05).abs() < 0.001);
            let _el_60s = view(&ctx_60s);
        }

        // 2. 5m mode with populated 300s ring: downsamples 300 -> 60 points cleanly.
        ui.cpu_history_range = HistoryRange::Min5;
        let ctx_5m = TabContext::new(
            &config,
            &snap,
            &history_60s,
            &history_300s,
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let model_5m = build_cpu_tab_model(&ctx_5m, None);
        assert_eq!(model_5m.summary.history_range, HistoryRange::Min5);
        assert_eq!(model_5m.summary.sparkline_series.len(), 60);
        assert_eq!(
            model_5m.summary.sparkline_caption,
            "5m history (downsampled) · 0–100%"
        );
        assert!((model_5m.summary.sparkline_series.as_slice()[0] - 0.20).abs() < 0.001);
        assert!((model_5m.summary.sparkline_series.as_slice()[59] - 0.80).abs() < 0.001);

        // 3. 5m mode with empty 300s ring: falls back cleanly to 60s history.
        let ctx_5m_fallback = TabContext::new(
            &config,
            &snap,
            &history_60s,
            &[],
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let model_5m_fallback = build_cpu_tab_model(&ctx_5m_fallback, None);
        assert_eq!(model_5m_fallback.summary.sparkline_series.len(), 10);
        assert_eq!(
            model_5m_fallback.summary.sparkline_caption,
            "5m history (warming up) · 0–100%"
        );

        let _el_5m = view(&ctx_5m);
        let _el_5m_fallback = view(&ctx_5m_fallback);
    }

    #[test]
    fn top_processes_native_vs_flatpak_banner_and_sanitization() {
        let mut snap = make_hybrid_24core_snapshot();
        // Add extra entries (6 total) including control chars, blank comm, and multibyte UTF-8.
        snap.cpu.top_processes = vec![
            make_proc(1001, "Web Content (isolated worker process)", 91.5, 24, 'R'),
            make_proc(2002, "   \n\t  ", 12.0, 4, '\x00'),
            make_proc(3003, "café-build\r\nworker", 4.5, 2, 'S'),
            make_proc(4004, "p4", 1.0, 1, 'S'),
            make_proc(5005, "p5", 0.0, 1, 'I'),
            make_proc(6006, "should-be-capped", 0.0, 1, 'S'),
        ];

        let config = PulseConfig::default();
        let ui_state = TabUiState::new();

        // Native host: renders top 5 rows with clean truncation and sanitization.
        let native_ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );
        let native_model = build_cpu_tab_model(&native_ctx, None);
        let TopProcessesSection::Processes(ref rows) = native_model.processes else {
            panic!("expected TopProcessesSection::Processes on native host");
        };
        assert_eq!(rows.len(), 5);
        assert!(rows[0].name_display.chars().count() <= MAX_PROC_NAME_CHARS);
        assert!(rows[0].name_display.ends_with('…'));
        assert_eq!(rows[0].meta_text, "PID 1001 · 24t · R");
        assert_eq!(rows[0].cpu_text, "91.5%");
        assert_eq!(rows[0].cpu_color, native_model.colors.critical);

        assert_eq!(rows[1].name_display, "<unknown>");
        assert_eq!(rows[1].meta_text, "PID 2002 · 4t · ?");
        assert_eq!(rows[2].name_display, "café-buildworker");
        assert_eq!(rows[4].cpu_color, native_model.colors.secondary_text);

        let _native_view = view(&native_ctx);

        // Flatpak sandbox: replaces process list with Flatpak restriction banner.
        let flatpak_ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            true,
        );
        let flatpak_model = build_cpu_tab_model(&flatpak_ctx, None);
        assert_eq!(
            flatpak_model.processes,
            TopProcessesSection::FlatpakRestricted
        );
        let _flatpak_view = view(&flatpak_ctx);
    }

    #[test]
    fn empty_initial_snapshot_and_empty_core_temps_fallback_gracefully() {
        let snap = SystemSnapshot::default();
        let config = PulseConfig::default();
        let ui_state = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_light(),
            &ui_state,
            false,
            false,
        );

        let model = build_cpu_tab_model(&ctx, None);

        assert_eq!(model.summary.model_display, "Processor");
        assert!(model.summary.core_badge.is_none());
        assert_eq!(model.summary.usage_text, "--%");
        assert_eq!(model.summary.temp_text, "--°C");
        assert_eq!(model.summary.avg_freq_text, "-- GHz");
        assert_eq!(model.summary.max_freq_text, "-- GHz");
        assert!(model.summary.sparkline_series.is_empty());
        assert_eq!(model.summary.sparkline_caption, "Sampling history…");
        assert!(
            model
                .summary
                .breakdown
                .iter()
                .all(|b| b.value_text == "--%")
        );
        assert!(model.colors.card_accent_border.is_none());

        // EPP and optional kernel counters omitted cleanly when absent.
        assert!(
            model
                .scheduler
                .rows
                .iter()
                .all(|r| r.label != "Energy Perf. Pref.")
        );
        assert_eq!(model.scheduler.rows.len(), 3);

        assert_eq!(
            model.per_core.thermal_mode,
            CoreThermalMode::PackageFallback
        );
        assert_eq!(model.per_core.cores.len(), 0);
        assert_eq!(
            model.per_core.thermal_caption.as_deref(),
            Some("Per-core thermal sensors unavailable (--)")
        );
        assert_eq!(model.processes, TopProcessesSection::Sampling);

        let _empty_view = view(&ctx);

        // Now populate cores + package temp only (empty `core_temps`): shows `--` per core + Pkg note.
        let mut pkg_only = SystemSnapshot::default();
        pkg_only.cpu.usage_percent = Some(14.0);
        pkg_only.cpu.coretemp.package_celsius = Some(58.0);
        pkg_only.cpu.cores = vec![CoreSnapshot {
            core_id: 0,
            usage_percent: Some(14.0),
            freq_khz: Some(2_400_000),
            online: true,
            ..Default::default()
        }];
        let pkg_ctx = TabContext::new(
            &config,
            &pkg_only,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );
        let pkg_model = build_cpu_tab_model(&pkg_ctx, None);
        assert_eq!(
            pkg_model.per_core.thermal_mode,
            CoreThermalMode::PackageFallback
        );
        assert_eq!(
            pkg_model.per_core.cores[0].inline_temp_text.as_deref(),
            Some("--")
        );
        assert_eq!(
            pkg_model.per_core.header_summary.as_deref(),
            Some("1 core · Pkg 58°C")
        );
        assert_eq!(
            pkg_model.per_core.thermal_caption.as_deref(),
            Some("Per-core thermal sensors unavailable · Package 58°C")
        );
        let _pkg_view = view(&pkg_ctx);
    }

    #[test]
    fn non_finite_cpu_telemetry_sanitizes_cleanly() {
        let config = PulseConfig::default();
        let ui_state = TabUiState::new();
        let mut nan_snap = SystemSnapshot::default();
        nan_snap.cpu.usage_percent = Some(f32::NAN);
        nan_snap.cpu.avg_freq_mhz = Some(f32::INFINITY);
        nan_snap.cpu.max_freq_mhz = Some(-100.0);
        nan_snap.cpu.coretemp.package_celsius = Some(f32::NAN);
        nan_snap.cpu.coretemp.core_temps = vec![CoreTempReading {
            index: 2,
            label: String::from("Core 0"),
            celsius: f32::INFINITY,
            max_celsius: None,
            crit_celsius: None,
        }];
        nan_snap.cpu.load_avg = Some(LoadAverage {
            one: f32::NAN,
            five: f32::INFINITY,
            fifteen: -0.0,
            runnable_entities: 0,
            total_entities: 1,
        });
        nan_snap.cpu.context_switches_per_sec = Some(f64::NAN);
        nan_snap.cpu.interrupts_per_sec = Some(-5.0);
        let nan_ctx = TabContext::new(
            &config,
            &nan_snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );
        let nan_model = build_cpu_tab_model(&nan_ctx, None);
        assert_eq!(nan_model.summary.usage_text, "--%");
        assert_eq!(nan_model.summary.temp_text, "--°C");
        assert_eq!(nan_model.summary.avg_freq_text, "-- GHz");
        assert_eq!(nan_model.summary.max_freq_text, "-- GHz");
        assert_eq!(
            nan_model.per_core.thermal_mode,
            CoreThermalMode::PackageFallback
        );
        assert!(
            nan_model
                .scheduler
                .rows
                .iter()
                .all(|r| r.label != "Context Switches" && r.label != "Interrupts")
        );
        let _nan_view = view(&nan_ctx);
    }

    #[test]
    fn custom_threshold_override_steal_breakdown_and_rate_formatting() {
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(94.0);
        snap.cpu.coretemp.package_celsius = Some(82.0);
        snap.cpu.breakdown = Some(CpuBreakdown {
            user_percent: 60.0,
            system_percent: 15.0,
            iowait_percent: 12.5,
            irq_percent: 1.0,
            steal_percent: 5.5,
        });
        snap.cpu.procs_running = Some(6);
        snap.cpu.procs_blocked = Some(3);

        let custom_normal = Rgba8::rgb(0x22, 0xCC, 0x88);
        let custom_warn = Rgba8::rgb(0xFF, 0xAA, 0x00);
        let custom_crit = Rgba8::rgb(0xFF, 0x33, 0x55);

        let mut config = PulseConfig::default();
        config.theme.contrast_guard_enabled = false;
        config.theme.module_overrides.insert(
            ModuleId::Cpu,
            ModuleColorOverride {
                primary_text: Some(ColorSpec::Threshold {
                    normal: custom_normal,
                    warn: custom_warn,
                    critical: custom_crit,
                    mode: ThresholdMode::Step,
                }),
                ..Default::default()
            },
        );

        let ui_state = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui_state,
            false,
            false,
        );
        let model = build_cpu_tab_model(&ctx, None);

        assert_eq!(model.summary.usage_severity, AlertSeverity::Critical);
        assert_eq!(model.summary.temp_severity, AlertSeverity::Warn);
        assert_eq!(model.colors.usage_text, custom_crit);
        assert_eq!(model.colors.temp_badge, custom_warn);
        assert_eq!(model.colors.card_accent_border, Some(model.colors.critical));

        // 5th breakdown item (`Steal`) appears when steal >= 0.1% and both I/O Wait & Steal warn.
        assert_eq!(model.summary.breakdown.len(), 5);
        assert_eq!(model.summary.breakdown[2].value_color, model.colors.warn);
        assert_eq!(model.summary.breakdown[4].label, "Steal");
        assert_eq!(model.summary.breakdown[4].value_text, "5.5%");
        assert_eq!(model.summary.breakdown[4].value_color, model.colors.warn);

        // Blocked tasks > 0 elevate row value to warning tint.
        let tasks_row = model
            .scheduler
            .rows
            .iter()
            .find(|r| r.label == "Tasks (Run / Blocked)")
            .expect("tasks row");
        assert_eq!(tasks_row.value_color, model.colors.warn);

        // Rate formatting + rollover boundary checks.
        assert_eq!(fmt_rate_per_sec(0.0), "0 /s");
        assert_eq!(fmt_rate_per_sec(f64::NAN), "0 /s");
        assert_eq!(fmt_rate_per_sec(842.0), "842 /s");
        assert_eq!(fmt_rate_per_sec(999.6), "1.0 k/s");
        assert_eq!(fmt_rate_per_sec(142_500.0), "142.5 k/s");
        assert_eq!(fmt_rate_per_sec(999_960.0), "1.00 M/s");
        assert_eq!(fmt_rate_per_sec(1_240_000.0), "1.24 M/s");

        let _view = view(&ctx);
    }

    #[test]
    fn parses_core_temp_label_ids_safely() {
        assert_eq!(parse_core_temp_label_id("Core 0"), Some(0));
        assert_eq!(parse_core_temp_label_id("Core 4"), Some(4));
        assert_eq!(parse_core_temp_label_id("Core 44"), Some(44));
        assert_eq!(parse_core_temp_label_id("  core   12 "), Some(12));
        assert_eq!(parse_core_temp_label_id("Package id 0"), None);
        assert_eq!(parse_core_temp_label_id("Tccd1"), None);
        assert_eq!(parse_core_temp_label_id("temp2"), None);
        assert_eq!(parse_core_temp_label_id("Core -1"), None);
        assert_eq!(parse_core_temp_label_id("Core 0 max"), None);
        assert_eq!(parse_core_temp_label_id(""), None);
    }
}

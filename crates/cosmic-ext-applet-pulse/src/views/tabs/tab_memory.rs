// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Memory telemetry tab: Hero RAM segmented donut & breakdown, `60s / 5m`
//! history sparkline, ZRAM compression & swap priority correlation, disk swap devices,
//! and Tier-2 top-5 RAM processes (with Flatpak sandbox banner isolation).

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, MetricThresholdInput, ModuleColorOverride, ModuleId, PresetSwatch,
    PulseConfig, ResolvedModuleColors, Rgba8, SizeStandard, ThemeConfig, WCAG_AA,
    auto_adjust_contrast,
};
use pulse_telemetry::{
    HistoryPoint, MemorySnapshot, ProcessMemoryUsage, SwapDeviceKind, SwapDeviceSnapshot,
    ZramSnapshot,
};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent};
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::tabs::{
    HistoryRange, TabContext, history_range_toggle, kv_row, mono_text, section_card,
    section_card_with_accent, section_header, tab_scroll, truncate_ellipsis,
};
use crate::widgets::charts::{
    AreaSparklineConfig, DonutRingConfig, SparklineSeries, ThinProgressBarConfig, area_sparkline,
    segmented_donut, thin_progress_bar,
};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

/// Square diameter (in logical pixels) of the Hero RAM segmented donut ring.
const HERO_DONUT_DIAMETER_PX: f32 = 86.0;

/// Height (in logical pixels) of the toggleable `60s / 5m` RAM utilization sparkline.
const HISTORY_SPARKLINE_HEIGHT_PX: f32 = 52.0;

/// Height (in logical pixels) of the aggregate swap utilization thin progress bar.
const AGGREGATE_SWAP_BAR_HEIGHT_PX: f32 = 5.0;

/// Maximum displayed top RAM processes in the Tier-2 process table.
const MAX_TOP_PROCESSES: usize = 5;

/// Maximum characters for a truncated swap device path before appending `'…'`.
const MAX_SWAP_PATH_CHARS: usize = 26;

/// Maximum characters for a truncated process `comm` name before appending `'…'`.
const MAX_PROCESS_NAME_CHARS: usize = 26;

/// Minimum RGB L1 channel distance ensuring the `Cache` arc stays visually distinct from `Used`.
const MIN_CACHE_ACTIVE_RGB_DISTANCE: u16 = 72;

/// Tolerance in KiB when separating `/proc/meminfo` `SwapTotal` from ZRAM virtual capacity
/// when `/proc/swaps` is empty (Linux reserves a 4 KiB swap header page per device).
const ZRAM_SWAP_HEADER_SLACK_KIB: u64 = 64;

// ============================================================================
// Pure View Model Types
// ============================================================================

/// Non-overlapping partition of physical RAM into `Used`, `Cache`, and `Free` slices
/// satisfying `used_kib + cache_kib + free_kib == total_kib`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct MemoryBreakdown {
    total_kib: u64,
    used_kib: u64,
    cache_kib: u64,
    free_kib: u64,
    used_frac: f32,
    cache_frac: f32,
    free_frac: f32,
    usage_percent: Option<f32>,
}

/// Resolved WCAG 2.1 threshold-reactive palette for the Memory detail tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MemoryTabPalette {
    icon: Rgba8,
    used_arc: Rgba8,
    cache_arc: Rgba8,
    free_track: Rgba8,
    primary_text: Rgba8,
    secondary_text: Rgba8,
    hero_value_text: Rgba8,
    sparkline_stroke: Rgba8,
    ok_badge: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    card_accent_border: Option<Rgba8>,
}

/// Single legend item rendered beside the Hero RAM segmented donut.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DonutLegendItem {
    label: String,
    value: String,
    dot_color: Rgba8,
    is_track: bool,
    value_color: Rgba8,
}

/// Structured `/proc/meminfo` breakdown metrics formatted in the user's `SizeStandard`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RamBreakdownRows {
    active: String,
    inactive: String,
    cached: String,
    buffers: String,
    available: String,
    usable_total: String,
    slab: String,
    shared: Option<String>,
    dirty: Option<String>,
}

/// Pure view model for Card 1: Hero RAM overview, detailed breakdown, and history sparkline.
#[derive(Debug, Clone, PartialEq)]
struct RamHeroModel {
    has_mem: bool,
    breakdown: MemoryBreakdown,
    severity: AlertSeverity,
    status_badge_label: Option<String>,
    status_badge_color: Rgba8,
    used_of_total_text: String,
    usage_pct_text: String,
    donut_center_primary: String,
    donut_center_secondary: Option<String>,
    donut_legend: [DonutLegendItem; 3],
    rows: RamBreakdownRows,
    history_range: HistoryRange,
    history_series: SparklineSeries,
    history_sparkline_config: AreaSparklineConfig,
    history_input_len: usize,
    history_peak_text: Option<String>,
}

/// Pure view model for a single configured ZRAM compressed RAM block device.
#[derive(Debug, Clone, PartialEq)]
struct ZramDeviceModel {
    name: String,
    algorithm: Option<String>,
    disksize_bytes: u64,
    disksize_text: String,
    uncompressed_bytes: u64,
    uncompressed_text: String,
    compressed_bytes: u64,
    compressed_text: String,
    allocator_ram_bytes: u64,
    allocator_ram_text: String,
    savings_bytes: u64,
    savings_text: String,
    compression_ratio: Option<f32>,
    ratio_text: String,
    is_idle: bool,
    priority: Option<i32>,
    priority_text: Option<String>,
}

/// Pure view model for a single non-ZRAM disk swap device (e.g. `/swapfile` or swap partition).
#[derive(Debug, Clone, PartialEq)]
struct DiskSwapDeviceModel {
    path: String,
    path_display: String,
    kind_label: String,
    used_kib: u64,
    total_kib: u64,
    used_of_total_text: String,
    usage_percent: f32,
    usage_pct_text: String,
    priority: Option<i32>,
    priority_text: Option<String>,
    severity: AlertSeverity,
    accent_color: Rgba8,
}

/// High-level swap layout across ZRAM and disk swap devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SwapLayout {
    NoSwap,
    ZramOnly,
    DiskOnly,
    Hybrid,
}

/// Pure view model for Card 3: Aggregate swap bar and non-ZRAM disk swap devices.
#[derive(Debug, Clone, PartialEq)]
struct SwapSectionModel {
    card_title: String,
    layout: SwapLayout,
    combined_used_kib: u64,
    combined_total_kib: u64,
    combined_usage_percent: f32,
    header_badge_label: String,
    header_badge_color: Rgba8,
    aggregate_readout: Option<String>,
    aggregate_bar: Option<ThinProgressBarConfig>,
    aggregate_bar_stacked: bool,
    disk_devices: Vec<DiskSwapDeviceModel>,
    empty_note: Option<String>,
}

/// Pure view model for a single Tier-2 top RAM process row.
#[derive(Debug, Clone, PartialEq)]
struct ProcessRowModel {
    pid: u32,
    name_full: String,
    name_display: String,
    rss_text: String,
    pss_text: Option<String>,
    meta_line: String,
    memory_percent: f32,
    memory_pct_text: String,
}

/// Pure view model for Card 4: Tier-2 top-5 RAM processes or Flatpak sandbox isolation banner.
#[derive(Debug, Clone, PartialEq)]
enum ProcessSectionModel {
    FlatpakSandbox,
    Native(Vec<ProcessRowModel>),
}

/// Complete, pure unit-testable view model for [`TabId::Memory`].
#[derive(Debug, Clone, PartialEq)]
struct MemoryTabModel {
    palette: MemoryTabPalette,
    hero: RamHeroModel,
    zram_devices: Vec<ZramDeviceModel>,
    swap: SwapSectionModel,
    processes: ProcessSectionModel,
}

// ============================================================================
// Public Entry Point
// ============================================================================

/// Renders the detailed Memory telemetry tab inside a bounded Frosted-Glass scroll container.
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = build_memory_tab_model(ctx);

    let mut sections = widget::column::with_capacity(4)
        .spacing(8)
        .width(Length::Fill)
        .push(render_hero_ram_card(ctx, &model.hero, &model.palette));

    if !model.zram_devices.is_empty() {
        sections = sections.push(render_zram_card(&model.zram_devices, &model.palette));
    }

    sections = sections.push(render_swap_card(ctx, &model.swap, &model.palette));
    sections = sections.push(render_processes_section(
        ctx,
        &model.processes,
        &model.palette,
    ));

    tab_scroll(sections)
}

// ============================================================================
// Iced / COSMIC View Rendering
// ============================================================================

fn render_hero_ram_card<'a>(
    ctx: &TabContext<'a>,
    hero: &RamHeroModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let header_right = hero
        .status_badge_label
        .as_ref()
        .map(|label| status_badge(label.clone(), hero.status_badge_color))
        .or_else(|| {
            ctx.paused
                .then(|| status_badge(fl!("common-paused"), palette.secondary_text))
        });

    let header = section_header(
        PulseIcon::Memory,
        palette.icon,
        fl!("tab-memory-title"),
        header_right,
    );

    let donut = segmented_donut(
        DonutRingConfig::memory_active_cache_free(
            hero.breakdown.used_frac,
            hero.breakdown.cache_frac,
            palette.used_arc,
            palette.cache_arc,
            palette.free_track,
            palette.hero_value_text,
            palette.secondary_text,
            Some(hero.donut_center_primary.clone()),
            hero.donut_center_secondary.clone(),
        ),
        &ctx.ui_state.caches.memory_donut,
        HERO_DONUT_DIAMETER_PX,
    );

    let headline_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::body(hero.used_of_total_text.clone())
                .size(13.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.primary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::caption(hero.usage_pct_text.clone())
                .size(12.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.hero_value_text))),
        );

    let mut legend_col = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill);
    for item in &hero.donut_legend {
        legend_col = legend_col.push(render_donut_legend_row(item, palette.secondary_text));
    }

    let hero_summary = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(headline_row)
        .push(legend_col);

    let hero_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(12)
        .width(Length::Fill)
        .push(donut)
        .push(hero_summary);

    let breakdown_grid = render_breakdown_grid(&hero.rows, palette);
    let history_block = render_history_section(ctx, hero, palette);

    let content = widget::column::with_capacity(6)
        .spacing(8)
        .width(Length::Fill)
        .push(header)
        .push(hero_row)
        .push(widget::divider::horizontal::light())
        .push(breakdown_grid)
        .push(widget::divider::horizontal::light())
        .push(history_block);

    section_card_with_accent(content, palette.card_accent_border)
}

fn render_donut_legend_row<'a>(item: &DonutLegendItem, label_color: Rgba8) -> Element<'a, Message> {
    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(5)
        .width(Length::Fill)
        .push(swatch_dot(item.dot_color, item.is_track))
        .push(
            widget::text::caption(item.label.clone())
                .size(11.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(label_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(item.value.clone(), 11.0, item.value_color))
        .into()
}

fn render_breakdown_grid<'a>(
    rows: &RamBreakdownRows,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(5)
        .spacing(4)
        .width(Length::Fill)
        .push(two_col_kv_row(
            (fl!("tab-memory-label-active"), &rows.active),
            (fl!("tab-memory-label-inactive"), &rows.inactive),
            palette.secondary_text,
            palette.primary_text,
        ))
        .push(two_col_kv_row(
            (fl!("tab-memory-label-cached"), &rows.cached),
            (fl!("tab-memory-label-buffers"), &rows.buffers),
            palette.secondary_text,
            palette.primary_text,
        ))
        .push(two_col_kv_row(
            (fl!("tab-memory-label-available"), &rows.available),
            (fl!("tab-memory-label-usable-total"), &rows.usable_total),
            palette.secondary_text,
            palette.primary_text,
        ))
        .push(kv_row(
            fl!("tab-memory-label-slab"),
            rows.slab.clone(),
            palette.secondary_text,
            palette.primary_text,
        ));

    match (&rows.shared, &rows.dirty) {
        (Some(shared), Some(dirty)) => {
            col = col.push(two_col_kv_row(
                (fl!("tab-memory-label-shared"), shared),
                (fl!("tab-memory-label-dirty"), dirty),
                palette.secondary_text,
                palette.primary_text,
            ));
        }
        (Some(shared), None) => {
            col = col.push(kv_row(
                fl!("tab-memory-label-shared"),
                shared.clone(),
                palette.secondary_text,
                palette.primary_text,
            ));
        }
        (None, Some(dirty)) => {
            col = col.push(kv_row(
                fl!("tab-memory-label-dirty"),
                dirty.clone(),
                palette.secondary_text,
                palette.primary_text,
            ));
        }
        (None, None) => {}
    }

    col.into()
}

fn render_history_section<'a>(
    ctx: &TabContext<'a>,
    hero: &RamHeroModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let mut header_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("tab-memory-section-history"))
                .size(11.0)
                .font(font::semibold())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.secondary_text))),
        );

    if let Some(ref peak) = hero.history_peak_text {
        header_row = header_row.push(mono_text(peak.clone(), 10.5, palette.secondary_text));
    }

    header_row = header_row
        .push(widget::space::horizontal().width(Length::Fill))
        .push(history_range_toggle(
            hero.history_range,
            Message::SetMemoryHistoryRange,
        ));

    let chart: Element<'a, Message> = if hero.history_series.is_empty() {
        muted_caption(fl!("tab-memory-sampling-history"), palette.secondary_text)
    } else {
        area_sparkline(
            &hero.history_series,
            &hero.history_sparkline_config,
            &ctx.ui_state.caches.memory_sparkline,
            Length::Fill,
            HISTORY_SPARKLINE_HEIGHT_PX,
        )
    };

    widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(header_row)
        .push(chart)
        .into()
}

fn render_zram_card<'a>(
    devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let count_badge = (devices.len() > 1).then(|| {
        mono_text(
            fl!("tab-memory-zram-device-count", count = devices.len()),
            10.5,
            palette.secondary_text,
        )
    });

    let mut content = widget::column::with_capacity(1 + devices.len() * 2)
        .spacing(8)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Memory,
            palette.cache_arc,
            fl!("tab-memory-section-zram"),
            count_badge,
        ));

    for (idx, dev) in devices.iter().enumerate() {
        if idx > 0 {
            content = content.push(widget::divider::horizontal::light());
        }
        content = content.push(render_zram_device(dev, palette));
    }

    section_card(content)
}

fn render_zram_device<'a>(
    dev: &ZramDeviceModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let mut title_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(dev.name.clone())
                .size(11.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.primary_text))),
        );

    if let Some(ref alg) = dev.algorithm {
        title_row = title_row.push(status_badge(alg.clone(), palette.cache_arc));
    }

    title_row = title_row.push(widget::space::horizontal().width(Length::Fill));

    let ratio_color = if dev.is_idle {
        palette.ok_badge
    } else if dev.compression_ratio.is_some() {
        palette.cache_arc
    } else {
        palette.secondary_text
    };
    title_row = title_row.push(status_badge(dev.ratio_text.clone(), ratio_color));

    let savings_color = if dev.savings_bytes > 0 {
        palette.ok_badge
    } else {
        palette.secondary_text
    };

    let row1 = two_col_kv_row(
        (fl!("tab-memory-zram-disksize"), &dev.disksize_text),
        (
            fl!("tab-memory-zram-priority"),
            dev.priority_text.as_deref().unwrap_or("--"),
        ),
        palette.secondary_text,
        palette.primary_text,
    );
    let row2 = two_col_kv_row(
        (fl!("tab-memory-zram-uncompressed"), &dev.uncompressed_text),
        (fl!("tab-memory-zram-compressed"), &dev.compressed_text),
        palette.secondary_text,
        palette.primary_text,
    );
    let row3 = two_col_kv_row_colored(
        (
            fl!("tab-memory-zram-allocator"),
            &dev.allocator_ram_text,
            palette.primary_text,
        ),
        (
            fl!("tab-memory-zram-ram-saved"),
            &dev.savings_text,
            savings_color,
        ),
        palette.secondary_text,
    );

    widget::column::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(title_row)
        .push(row1)
        .push(row2)
        .push(row3)
        .into()
}

fn render_swap_card<'a>(
    ctx: &TabContext<'a>,
    swap: &SwapSectionModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let header = section_header(
        PulseIcon::Storage,
        palette.icon,
        swap.card_title.clone(),
        Some(status_badge(
            swap.header_badge_label.clone(),
            swap.header_badge_color,
        )),
    );

    let mut col = widget::column::with_capacity(4 + swap.disk_devices.len())
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    if let (Some(bar_cfg), Some(readout)) = (swap.aggregate_bar, swap.aggregate_readout.as_ref()) {
        let bar_header = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(
                widget::text::caption(fl!("tab-memory-swap-total"))
                    .size(11.0)
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(palette.secondary_text))),
            )
            .push(widget::space::horizontal().width(Length::Fill))
            .push(mono_text(readout.clone(), 11.0, palette.primary_text));

        col = col.push(bar_header).push(thin_progress_bar(
            bar_cfg,
            &ctx.ui_state.caches.memory_swap_bar,
            Length::Fill,
            AGGREGATE_SWAP_BAR_HEIGHT_PX,
        ));

        if swap.aggregate_bar_stacked {
            let legend = widget::row::with_capacity(2)
                .align_y(Alignment::Center)
                .spacing(12)
                .push(swatch_label_inline(
                    palette.cache_arc,
                    fl!("tab-memory-swap-legend-zram"),
                    palette.secondary_text,
                ))
                .push(swatch_label_inline(
                    bar_cfg.secondary_fill.unwrap_or(palette.used_arc),
                    fl!("tab-memory-swap-legend-disk"),
                    palette.secondary_text,
                ));
            col = col.push(legend);
        }
    }

    if !swap.disk_devices.is_empty() {
        col = col.push(widget::divider::horizontal::light());
        for (idx, dev) in swap.disk_devices.iter().enumerate() {
            if idx > 0 {
                col = col.push(widget::divider::horizontal::light());
            }
            col = col.push(render_disk_swap_device(dev, palette));
        }
    } else if let Some(ref note) = swap.empty_note {
        col = col.push(muted_caption(note.clone(), palette.secondary_text));
    }

    if swap.layout == SwapLayout::DiskOnly {
        col = col.push(muted_caption(
            fl!("tab-memory-zram-not-configured"),
            palette.secondary_text,
        ));
    }

    section_card(col)
}

fn render_disk_swap_device<'a>(
    dev: &DiskSwapDeviceModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let mut top = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(dev.path_display.clone())
                .size(11.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.primary_text))),
        )
        .push(status_badge(dev.kind_label.clone(), palette.secondary_text))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref prio) = dev.priority_text {
        top = top.push(mono_text(prio.clone(), 10.5, palette.secondary_text));
    }

    let bottom = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(mono_text(
            dev.used_of_total_text.clone(),
            11.0,
            palette.secondary_text,
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            dev.usage_pct_text.clone(),
            11.0,
            dev.accent_color,
        ));

    widget::column::with_capacity(2)
        .spacing(2)
        .width(Length::Fill)
        .push(top)
        .push(bottom)
        .into()
}

fn render_processes_section<'a>(
    ctx: &TabContext<'a>,
    section: &ProcessSectionModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    match section {
        ProcessSectionModel::FlatpakSandbox => {
            let detail = fl!("tab-memory-flatpak-process-detail");
            flatpak_banner(Some(detail.as_str()), &ctx.resolver, ctx.config)
        }
        ProcessSectionModel::Native(rows) => {
            let right_note = (!rows.is_empty()).then(|| {
                widget::text::caption(fl!("tab-memory-processes-col-rss-ram"))
                    .size(10.5)
                    .wrapping(Wrapping::None)
                    .class(theme::Text::Color(rgba8_to_color(palette.secondary_text)))
                    .into()
            });

            let mut col = widget::column::with_capacity(2 + rows.len())
                .spacing(6)
                .width(Length::Fill)
                .push(section_header(
                    PulseIcon::Memory,
                    palette.icon,
                    fl!("tab-memory-section-top-processes"),
                    right_note,
                ));

            if rows.is_empty() {
                col = col.push(muted_caption(
                    fl!("tab-memory-sampling-processes"),
                    palette.secondary_text,
                ));
            } else {
                for (idx, proc_row) in rows.iter().enumerate() {
                    if idx > 0 {
                        col = col.push(widget::divider::horizontal::light());
                    }
                    col = col.push(render_process_row(proc_row, palette));
                }
            }

            section_card(col)
        }
    }
}

fn render_process_row<'a>(
    proc_row: &ProcessRowModel,
    palette: &MemoryTabPalette,
) -> Element<'a, Message> {
    let left = widget::column::with_capacity(2)
        .spacing(1)
        .width(Length::Fill)
        .push(
            widget::text::caption(proc_row.name_display.clone())
                .size(11.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(palette.primary_text))),
        )
        .push(mono_text(
            proc_row.meta_line.clone(),
            10.0,
            palette.secondary_text,
        ));

    let pct_box = widget::container(mono_text(
        proc_row.memory_pct_text.clone(),
        11.0,
        palette.used_arc,
    ))
    .width(Length::Fixed(46.0))
    .align_x(Horizontal::Right);

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(left)
        .push(mono_text(
            proc_row.rss_text.clone(),
            11.5,
            palette.primary_text,
        ))
        .push(pct_box)
        .into()
}

fn two_col_kv_row<'a>(
    left: (impl Into<String>, &str),
    right: (impl Into<String>, &str),
    label_color: Rgba8,
    value_color: Rgba8,
) -> Element<'a, Message> {
    two_col_kv_row_colored(
        (left.0, left.1, value_color),
        (right.0, right.1, value_color),
        label_color,
    )
}

fn two_col_kv_row_colored<'a>(
    left: (impl Into<String>, &str, Rgba8),
    right: (impl Into<String>, &str, Rgba8),
    label_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(14)
        .width(Length::Fill)
        .push(
            widget::container(kv_row(left.0, left.1, label_color, left.2))
                .width(Length::FillPortion(1)),
        )
        .push(
            widget::container(kv_row(right.0, right.1, label_color, right.2))
                .width(Length::FillPortion(1)),
        )
        .into()
}

fn swatch_label_inline<'a>(
    color: Rgba8,
    label: impl Into<String>,
    text_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(3)
        .push(swatch_dot(color, false))
        .push(
            widget::text::caption(label.into())
                .size(10.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(text_color))),
        )
        .into()
}

fn swatch_dot<'a>(color: Rgba8, is_track: bool) -> Element<'a, Message> {
    let base = rgba8_to_color(color);
    widget::container(widget::space())
        .width(Length::Fixed(7.0))
        .height(Length::Fixed(7.0))
        .padding(Padding::ZERO)
        .class(theme::Container::custom(move |_theme| {
            let (bg, border) = if is_track {
                (
                    Color {
                        a: (base.a * 0.25).clamp(0.14, 0.38),
                        ..base
                    },
                    Border {
                        color: base.scale_alpha(0.55),
                        width: 1.0,
                        radius: 3.5.into(),
                    },
                )
            } else {
                (
                    base,
                    Border {
                        radius: 3.5.into(),
                        ..Default::default()
                    },
                )
            };
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(bg)),
                border,
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

// ============================================================================
// Pure View Model Construction
// ============================================================================

fn build_memory_tab_model(ctx: &TabContext<'_>) -> MemoryTabModel {
    let mem = &ctx.snapshot.memory;
    let size_std = ctx.config.units.size_standard;

    let breakdown = compute_memory_breakdown(mem);
    let (resolved_colors, severity, palette) = resolve_memory_palette(ctx, &breakdown);
    let hero = build_ram_hero_model(ctx, mem, breakdown, severity, resolved_colors, &palette);
    let zram_devices = build_zram_models(mem, size_std);
    let swap = build_swap_section_model(mem, &zram_devices, &palette, ctx.config);
    let processes = build_process_section_model(ctx.in_flatpak, &mem.top_processes, size_std);

    MemoryTabModel {
        palette,
        hero,
        zram_devices,
        swap,
        processes,
    }
}

fn build_ram_hero_model(
    ctx: &TabContext<'_>,
    mem: &MemorySnapshot,
    breakdown: MemoryBreakdown,
    severity: AlertSeverity,
    resolved_colors: ResolvedModuleColors,
    palette: &MemoryTabPalette,
) -> RamHeroModel {
    let size_std = ctx.config.units.size_standard;
    let has_mem = breakdown.total_kib > 0;

    let (status_badge_label, status_badge_color) = match severity {
        AlertSeverity::Normal => (None, palette.ok_badge),
        AlertSeverity::Warn => (Some(fl!("tab-memory-status-high")), palette.warn),
        AlertSeverity::Critical => (Some(fl!("tab-memory-status-critical")), palette.critical),
    };

    let used_of_total_text = if has_mem {
        fmt_used_of_total_spaced(
            breakdown.used_kib.saturating_mul(1024),
            breakdown.total_kib.saturating_mul(1024),
            size_std,
            1,
        )
    } else {
        String::from("-- / --")
    };

    let usage_pct_text = fmt_percent(breakdown.usage_percent, 1).to_string();
    let donut_center_primary = fmt_percent(breakdown.usage_percent, 0).to_string();
    let donut_center_secondary = has_mem.then(|| {
        fmt_bytes_compact(breakdown.used_kib.saturating_mul(1024), size_std, 1).to_string()
    });

    let fmt_opt_kib = |kib: u64| -> String {
        if has_mem {
            fmt_bytes_spaced(kib.saturating_mul(1024), size_std, 1)
        } else {
            String::from("--")
        }
    };

    let donut_legend = [
        DonutLegendItem {
            label: fl!("tab-memory-legend-used"),
            value: fmt_opt_kib(breakdown.used_kib),
            dot_color: palette.used_arc,
            is_track: false,
            value_color: palette.primary_text,
        },
        DonutLegendItem {
            label: fl!("tab-memory-legend-cache"),
            value: fmt_opt_kib(breakdown.cache_kib),
            dot_color: palette.cache_arc,
            is_track: false,
            value_color: palette.secondary_text,
        },
        DonutLegendItem {
            label: fl!("tab-memory-legend-free"),
            value: fmt_opt_kib(breakdown.free_kib),
            dot_color: palette.free_track,
            is_track: true,
            value_color: palette.secondary_text,
        },
    ];

    let rows = build_ram_breakdown_rows(mem, has_mem, size_std);

    let history_range = ctx.ui_state.memory_history_range;
    let history_slice = ctx.history_for_range(history_range);
    let (history_series, history_peak_text) =
        build_memory_history_series(history_slice, breakdown.usage_percent);

    let mut history_sparkline_config = AreaSparklineConfig::from_module_colors(resolved_colors);
    history_sparkline_config.stroke = palette.sparkline_stroke;

    RamHeroModel {
        has_mem,
        breakdown,
        severity,
        status_badge_label,
        status_badge_color,
        used_of_total_text,
        usage_pct_text,
        donut_center_primary,
        donut_center_secondary,
        donut_legend,
        rows,
        history_range,
        history_series,
        history_sparkline_config,
        history_input_len: history_slice.len(),
        history_peak_text,
    }
}

fn build_ram_breakdown_rows(
    mem: &MemorySnapshot,
    has_mem: bool,
    size_std: SizeStandard,
) -> RamBreakdownRows {
    if !has_mem {
        return RamBreakdownRows {
            active: String::from("--"),
            inactive: String::from("--"),
            cached: String::from("--"),
            buffers: String::from("--"),
            available: String::from("--"),
            usable_total: String::from("--"),
            slab: String::from("--"),
            shared: None,
            dirty: None,
        };
    }

    let fmt_kib = |kib: u64| fmt_bytes_spaced(kib.saturating_mul(1024), size_std, 1);

    let slab = match (mem.slab_kib, mem.slab_reclaimable_kib) {
        (slab_kib, recl_kib) if slab_kib > 0 && recl_kib > 0 => fl!(
            "tab-memory-slab-with-recl",
            total = fmt_kib(slab_kib),
            recl = fmt_kib(recl_kib),
        ),
        (slab_kib, 0) => fmt_kib(slab_kib),
        (0, recl_kib) => fl!("tab-memory-slab-recl-only", recl = fmt_kib(recl_kib)),
        _ => fmt_kib(0),
    };

    let shared = (mem.shmem_kib > 0).then(|| fmt_kib(mem.shmem_kib));
    let dirty = (mem.dirty_kib > 0).then(|| {
        if mem.writeback_kib > 0 {
            fl!(
                "tab-memory-dirty-with-wb",
                dirty = fmt_kib(mem.dirty_kib),
                wb = fmt_kib(mem.writeback_kib),
            )
        } else {
            fmt_kib(mem.dirty_kib)
        }
    });

    RamBreakdownRows {
        active: fmt_kib(mem.active_kib),
        inactive: fmt_kib(mem.inactive_kib),
        cached: fmt_kib(mem.cached_kib),
        buffers: fmt_kib(mem.buffers_kib),
        available: fmt_kib(mem.available_kib),
        usable_total: fmt_kib(mem.total_kib),
        slab,
        shared,
        dirty,
    }
}

fn build_memory_history_series(
    history: &[HistoryPoint],
    current_usage: Option<f32>,
) -> (SparklineSeries, Option<String>) {
    let mut peak: Option<f32> = None;
    let mut has_valid_point = false;

    for pt in history {
        if let Some(pct) = pt.memory_percent.filter(|v| v.is_finite()) {
            let clamped = pct.clamp(0.0, 100.0);
            has_valid_point = true;
            peak = Some(peak.map_or(clamped, |cur| cur.max(clamped)));
        }
    }

    if has_valid_point {
        let series = SparklineSeries::from_slice_mapped_downsampled(history, 100.0, |pt| {
            pt.memory_percent
                .filter(|v| v.is_finite())
                .map_or(0.0, |v| v.clamp(0.0, 100.0))
        });
        let peak_text = peak.map(|p| {
            fl!(
                "tab-memory-history-peak",
                percent = fmt_percent(Some(p), 1).to_string(),
            )
        });
        (series, peak_text)
    } else if let Some(cur) = current_usage.filter(|v| v.is_finite()) {
        let clamped = cur.clamp(0.0, 100.0);
        let single = [clamped];
        let series = SparklineSeries::from_iter_downsampled(&single, 100.0);
        let peak_text = Some(fl!(
            "tab-memory-history-peak",
            percent = fmt_percent(Some(clamped), 1).to_string(),
        ));
        (series, peak_text)
    } else {
        (SparklineSeries::empty(), None)
    }
}

/// Computes non-overlapping `Used` / `Cache` / `Free` RAM breakdown matching `memory_card.rs`.
fn compute_memory_breakdown(mem: &MemorySnapshot) -> MemoryBreakdown {
    if mem.total_kib == 0 {
        return MemoryBreakdown::default();
    }

    let total_kib = mem.total_kib;
    let used_kib = mem.used_kib.min(total_kib);
    let remaining_kib = total_kib.saturating_sub(used_kib);

    let raw_cache_kib = mem
        .cached_kib
        .saturating_sub(mem.shmem_kib)
        .saturating_add(mem.buffers_kib)
        .saturating_add(mem.slab_reclaimable_kib);
    let reserved_free_kib = mem.free_kib.min(remaining_kib);
    let cache_ceiling_kib = remaining_kib.saturating_sub(reserved_free_kib);
    let cache_kib = raw_cache_kib.min(cache_ceiling_kib);
    let free_kib = remaining_kib.saturating_sub(cache_kib);

    #[allow(clippy::cast_precision_loss)]
    let total_f64 = total_kib as f64;
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let used_frac = (used_kib as f64 / total_f64).clamp(0.0, 1.0) as f32;
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let raw_cache_frac = (cache_kib as f64 / total_f64).clamp(0.0, 1.0) as f32;
    let mut cache_frac = raw_cache_frac.min((1.0_f32 - used_frac).max(0.0));
    if used_frac + cache_frac > 1.0 {
        cache_frac = (1.0_f32 - used_frac).max(0.0);
    }
    let free_frac = (1.0_f32 - used_frac - cache_frac).clamp(0.0, 1.0);

    let usage_percent = if mem.usage_percent.is_finite() {
        Some(mem.usage_percent.clamp(0.0, 100.0))
    } else {
        Some((used_frac * 100.0).clamp(0.0, 100.0))
    };

    MemoryBreakdown {
        total_kib,
        used_kib,
        cache_kib,
        free_kib,
        used_frac,
        cache_frac,
        free_frac,
        usage_percent,
    }
}

/// Builds per-device ZRAM models with `/proc/swaps` swap priority correlation.
fn build_zram_models(mem: &MemorySnapshot, size_std: SizeStandard) -> Vec<ZramDeviceModel> {
    let active_zrams: Vec<&ZramSnapshot> = mem
        .zram_devices
        .iter()
        .filter(|z| {
            z.disksize_bytes > 0
                || z.orig_data_size_bytes > 0
                || z.compr_data_size_bytes > 0
                || z.mem_used_total_bytes > 0
                || correlate_zram_swap(&z.name, mem.zram_devices.len(), &mem.swap_devices).is_some()
        })
        .collect();

    if !active_zrams.is_empty() {
        let count = active_zrams.len();
        return active_zrams
            .into_iter()
            .map(|z| build_single_zram_model(z, count, &mem.swap_devices, size_std))
            .collect();
    }

    // Fallback: `/proc/swaps` lists a `SwapDeviceKind::Zram` entry even if sysfs `mm_stat` was unreadable.
    mem.swap_devices
        .iter()
        .filter(|s| s.kind == SwapDeviceKind::Zram && (s.size_kib > 0 || s.used_kib > 0))
        .map(|s| build_zram_fallback_model(s, size_std))
        .collect()
}

fn build_single_zram_model(
    z: &ZramSnapshot,
    zram_count: usize,
    swap_devices: &[SwapDeviceSnapshot],
    size_std: SizeStandard,
) -> ZramDeviceModel {
    let matched_swap = correlate_zram_swap(&z.name, zram_count, swap_devices);
    let disksize_bytes = if z.disksize_bytes > 0 {
        z.disksize_bytes
    } else {
        matched_swap.map_or(0, |s| s.size_kib.saturating_mul(1024))
    };
    let orig_bytes = if z.orig_data_size_bytes > 0 {
        z.orig_data_size_bytes
    } else {
        matched_swap.map_or(0, |s| s.used_kib.saturating_mul(1024))
    };
    let compression_ratio = z.compression_ratio().filter(|r| r.is_finite() && *r > 0.0);
    let is_idle = orig_bytes == 0 && z.compr_data_size_bytes == 0;
    let ratio_text = match compression_ratio {
        Some(r) => format_zram_ratio_exact(r),
        None if is_idle => fl!("tab-memory-status-idle"),
        None => String::from("--"),
    };
    let savings_bytes = z.savings_bytes();
    let priority = matched_swap.map(|s| s.priority);
    let priority_text =
        priority.map(|p| fl!("tab-memory-swap-priority-value", priority = p.to_string()));
    let algorithm = z
        .algorithm
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    ZramDeviceModel {
        name: z.name.clone(),
        algorithm,
        disksize_bytes,
        disksize_text: fmt_bytes_spaced(disksize_bytes, size_std, 1),
        uncompressed_bytes: orig_bytes,
        uncompressed_text: fmt_bytes_spaced(orig_bytes, size_std, 1),
        compressed_bytes: z.compr_data_size_bytes,
        compressed_text: fmt_bytes_spaced(z.compr_data_size_bytes, size_std, 1),
        allocator_ram_bytes: z.mem_used_total_bytes,
        allocator_ram_text: fmt_bytes_spaced(z.mem_used_total_bytes, size_std, 1),
        savings_bytes,
        savings_text: fmt_bytes_spaced(savings_bytes, size_std, 1),
        compression_ratio,
        ratio_text,
        is_idle,
        priority,
        priority_text,
    }
}

fn build_zram_fallback_model(s: &SwapDeviceSnapshot, size_std: SizeStandard) -> ZramDeviceModel {
    let name = s
        .path
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or("zram")
        .to_owned();
    let disksize_bytes = s.size_kib.saturating_mul(1024);
    let orig_bytes = s.used_kib.saturating_mul(1024);
    let is_idle = orig_bytes == 0;
    ZramDeviceModel {
        name,
        algorithm: None,
        disksize_bytes,
        disksize_text: fmt_bytes_spaced(disksize_bytes, size_std, 1),
        uncompressed_bytes: orig_bytes,
        uncompressed_text: fmt_bytes_spaced(orig_bytes, size_std, 1),
        compressed_bytes: 0,
        compressed_text: String::from("--"),
        allocator_ram_bytes: 0,
        allocator_ram_text: String::from("--"),
        savings_bytes: 0,
        savings_text: String::from("--"),
        compression_ratio: None,
        ratio_text: if is_idle {
            fl!("tab-memory-status-idle")
        } else {
            String::from("--")
        },
        is_idle,
        priority: Some(s.priority),
        priority_text: Some(fl!(
            "tab-memory-swap-priority-value",
            priority = s.priority.to_string(),
        )),
    }
}

/// Correlates a ZRAM device name (e.g. `"zram0"`) with its `/proc/swaps` entry by matching
/// `/dev/<name>`, basename `<name>`, or unique [`SwapDeviceKind::Zram`] fallback.
fn correlate_zram_swap<'a>(
    zram_name: &str,
    zram_count: usize,
    swap_devices: &'a [SwapDeviceSnapshot],
) -> Option<&'a SwapDeviceSnapshot> {
    if !zram_name.is_empty() {
        if let Some(exact) = swap_devices
            .iter()
            .find(|dev| dev.path.strip_prefix("/dev/") == Some(zram_name))
        {
            return Some(exact);
        }
        if let Some(by_base) = swap_devices
            .iter()
            .find(|dev| dev.path.rsplit('/').next() == Some(zram_name))
        {
            return Some(by_base);
        }
    }

    if zram_count == 1 {
        let mut zram_swaps = swap_devices
            .iter()
            .filter(|dev| dev.kind == SwapDeviceKind::Zram);
        if let Some(first) = zram_swaps.next()
            && zram_swaps.next().is_none()
        {
            return Some(first);
        }
    }

    None
}

fn format_zram_ratio_exact(ratio: f32) -> String {
    if ratio >= 100.0 {
        format!("{ratio:.1}×")
    } else {
        format!("{ratio:.2}×")
    }
}

#[derive(Debug, Default)]
struct CollectedSwapTotals {
    swap_zram_total_kib: u64,
    swap_zram_used_kib: u64,
    disk_total_kib: u64,
    disk_used_kib: u64,
    disk_devices: Vec<DiskSwapDeviceModel>,
}

fn collect_disk_swap_devices(
    mem: &MemorySnapshot,
    zram_devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
    config: &PulseConfig,
) -> CollectedSwapTotals {
    let size_std = config.units.size_standard;
    let mut totals = CollectedSwapTotals::default();

    for dev in &mem.swap_devices {
        if dev.kind == SwapDeviceKind::Zram {
            totals.swap_zram_total_kib = totals.swap_zram_total_kib.saturating_add(dev.size_kib);
            totals.swap_zram_used_kib = totals.swap_zram_used_kib.saturating_add(dev.used_kib);
        } else if dev.size_kib > 0 || dev.used_kib > 0 {
            let model = build_disk_swap_device_model(
                dev.path.clone(),
                swap_kind_label(dev.kind),
                dev.used_kib,
                dev.size_kib,
                Some(dev.priority),
                size_std,
                palette,
                config,
            );
            totals.disk_total_kib = totals.disk_total_kib.saturating_add(model.total_kib);
            totals.disk_used_kib = totals.disk_used_kib.saturating_add(model.used_kib);
            totals.disk_devices.push(model);
        }
    }

    if mem.swap_devices.is_empty() && mem.swap_total_kib > 0 {
        collect_meminfo_fallback_swap(mem, zram_devices, palette, config, &mut totals);
    }

    totals
}

#[allow(clippy::too_many_arguments)]
fn build_disk_swap_device_model(
    path: String,
    kind_label: String,
    used_kib: u64,
    total_kib: u64,
    priority: Option<i32>,
    size_std: SizeStandard,
    palette: &MemoryTabPalette,
    config: &PulseConfig,
) -> DiskSwapDeviceModel {
    let clamped_used = used_kib.min(total_kib);
    let usage_percent = percent_ratio_u64(clamped_used, total_kib);
    let severity = config.alerts.swap_usage.evaluate_high(usage_percent);
    let accent_color = swap_severity_color(severity, clamped_used == 0, palette);
    let path_display = truncate_ellipsis(&path, MAX_SWAP_PATH_CHARS);
    DiskSwapDeviceModel {
        path,
        path_display,
        kind_label,
        used_kib: clamped_used,
        total_kib,
        used_of_total_text: fmt_used_of_total_spaced(
            clamped_used.saturating_mul(1024),
            total_kib.saturating_mul(1024),
            size_std,
            1,
        ),
        usage_percent,
        usage_pct_text: fmt_percent(Some(usage_percent), 1).to_string(),
        priority,
        priority_text: priority
            .map(|p| fl!("tab-memory-swap-priority-value", priority = p.to_string())),
        severity,
        accent_color,
    }
}

fn sum_zram_kib(zram_devices: &[ZramDeviceModel]) -> (u64, u64) {
    zram_devices.iter().fold((0_u64, 0_u64), |(disk, orig), z| {
        (
            disk.saturating_add(z.disksize_bytes / 1024),
            orig.saturating_add(z.uncompressed_bytes / 1024),
        )
    })
}

fn collect_meminfo_fallback_swap(
    mem: &MemorySnapshot,
    zram_devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
    config: &PulseConfig,
    totals: &mut CollectedSwapTotals,
) {
    let has_zram = !zram_devices.is_empty();
    let (zram_disksize_kib, zram_orig_kib) = sum_zram_kib(zram_devices);

    let non_zram_total = if has_zram
        && zram_disksize_kib > 0
        && mem.swap_total_kib <= zram_disksize_kib.saturating_add(ZRAM_SWAP_HEADER_SLACK_KIB)
    {
        0
    } else if has_zram {
        mem.swap_total_kib.saturating_sub(zram_disksize_kib)
    } else {
        mem.swap_total_kib
    };

    if non_zram_total == 0 {
        return;
    }

    let non_zram_used = if has_zram {
        mem.swap_used_kib
            .saturating_sub(zram_orig_kib)
            .min(non_zram_total)
    } else {
        mem.swap_used_kib.min(non_zram_total)
    };

    let model = build_disk_swap_device_model(
        fl!("tab-memory-system-swap"),
        fl!("tab-memory-swap-kind-other"),
        non_zram_used,
        non_zram_total,
        None,
        config.units.size_standard,
        palette,
        config,
    );
    totals.disk_total_kib = model.total_kib;
    totals.disk_used_kib = model.used_kib;
    totals.disk_devices.push(model);
}

fn build_aggregate_swap_bar(
    has_zram: bool,
    has_disk_swap: bool,
    zram_used_kib: u64,
    disk_used_kib: u64,
    combined_total_kib: u64,
    disk_bar_fill: Rgba8,
    palette: &MemoryTabPalette,
) -> (Option<ThinProgressBarConfig>, bool) {
    if combined_total_kib == 0 {
        return (None, false);
    }
    if has_zram && has_disk_swap {
        let primary = unit_ratio_u64(zram_used_kib, combined_total_kib);
        let secondary =
            unit_ratio_u64(disk_used_kib, combined_total_kib).min((1.0_f32 - primary).max(0.0));
        (
            Some(ThinProgressBarConfig {
                ratio: primary,
                fill: palette.cache_arc,
                track: palette.free_track,
                secondary_ratio: Some(secondary),
                secondary_fill: Some(disk_bar_fill),
            }),
            true,
        )
    } else if has_zram {
        (
            Some(ThinProgressBarConfig::simple(
                unit_ratio_u64(zram_used_kib, combined_total_kib),
                palette.cache_arc,
                palette.free_track,
            )),
            false,
        )
    } else {
        (
            Some(ThinProgressBarConfig::simple(
                unit_ratio_u64(disk_used_kib, combined_total_kib),
                disk_bar_fill,
                palette.free_track,
            )),
            false,
        )
    }
}

fn classify_swap_card_header(
    has_disk_swap: bool,
    has_zram: bool,
    disk_used_kib: u64,
    overall_severity: AlertSeverity,
    palette: &MemoryTabPalette,
) -> (String, String, Rgba8, Option<String>) {
    match (has_disk_swap, has_zram) {
        (false, false) => (
            fl!("tab-memory-section-swap-and-zram"),
            fl!("tab-memory-swap-not-configured"),
            palette.secondary_text,
            Some(fl!("tab-memory-swap-empty-none")),
        ),
        (false, true) => (
            fl!("tab-memory-section-disk-swap"),
            fl!("tab-memory-swap-zram-only"),
            palette.cache_arc,
            Some(fl!("tab-memory-swap-empty-disk")),
        ),
        (true, _) => {
            let (badge_label, badge_color) = if disk_used_kib == 0 {
                (fl!("tab-memory-status-idle"), palette.ok_badge)
            } else {
                match overall_severity {
                    AlertSeverity::Normal => (fl!("common-active"), palette.used_arc),
                    AlertSeverity::Warn => (fl!("tab-memory-status-high"), palette.warn),
                    AlertSeverity::Critical => {
                        (fl!("tab-memory-status-critical"), palette.critical)
                    }
                }
            };
            (
                fl!("tab-memory-section-disk-swap"),
                badge_label,
                badge_color,
                None,
            )
        }
    }
}

fn build_swap_section_model(
    mem: &MemorySnapshot,
    zram_devices: &[ZramDeviceModel],
    palette: &MemoryTabPalette,
    config: &PulseConfig,
) -> SwapSectionModel {
    let size_std = config.units.size_standard;
    let has_zram = !zram_devices.is_empty();
    let totals = collect_disk_swap_devices(mem, zram_devices, palette, config);
    let (zram_disksize_kib, zram_orig_kib) = sum_zram_kib(zram_devices);

    let effective_zram_total_kib = if totals.swap_zram_total_kib > 0 {
        totals.swap_zram_total_kib
    } else {
        zram_disksize_kib
    };
    let effective_zram_used_kib = if zram_orig_kib > 0 {
        zram_orig_kib
    } else {
        totals.swap_zram_used_kib
    };

    let has_disk_swap = !totals.disk_devices.is_empty();
    let combined_total_kib = effective_zram_total_kib
        .saturating_add(totals.disk_total_kib)
        .max(if has_zram || has_disk_swap {
            mem.swap_total_kib
        } else {
            0
        });
    let combined_used_kib = effective_zram_used_kib
        .saturating_add(totals.disk_used_kib)
        .min(combined_total_kib);
    let combined_usage_percent = percent_ratio_u64(combined_used_kib, combined_total_kib);

    let overall_severity = if combined_total_kib > 0 {
        config
            .alerts
            .swap_usage
            .evaluate_high(combined_usage_percent)
    } else {
        AlertSeverity::Normal
    };
    let disk_severity = if totals.disk_total_kib > 0 {
        config.alerts.swap_usage.evaluate_high(percent_ratio_u64(
            totals.disk_used_kib,
            totals.disk_total_kib,
        ))
    } else {
        AlertSeverity::Normal
    };
    let effective_disk_severity = overall_severity.max(disk_severity);
    let disk_bar_fill = match effective_disk_severity {
        AlertSeverity::Normal => palette.used_arc,
        AlertSeverity::Warn => palette.warn,
        AlertSeverity::Critical => palette.critical,
    };

    let (aggregate_bar, aggregate_bar_stacked) = build_aggregate_swap_bar(
        has_zram,
        has_disk_swap,
        effective_zram_used_kib,
        totals.disk_used_kib,
        combined_total_kib,
        disk_bar_fill,
        palette,
    );
    let aggregate_readout = (combined_total_kib > 0).then(|| {
        format!(
            "{} ({})",
            fmt_used_of_total_spaced(
                combined_used_kib.saturating_mul(1024),
                combined_total_kib.saturating_mul(1024),
                size_std,
                1,
            ),
            fmt_percent(Some(combined_usage_percent), 1),
        )
    });
    let (card_title, header_badge_label, header_badge_color, empty_note) =
        classify_swap_card_header(
            has_disk_swap,
            has_zram,
            totals.disk_used_kib,
            effective_disk_severity,
            palette,
        );
    let layout = match (has_disk_swap, has_zram) {
        (false, false) => SwapLayout::NoSwap,
        (false, true) => SwapLayout::ZramOnly,
        (true, false) => SwapLayout::DiskOnly,
        (true, true) => SwapLayout::Hybrid,
    };

    SwapSectionModel {
        card_title,
        layout,
        combined_used_kib,
        combined_total_kib,
        combined_usage_percent,
        header_badge_label,
        header_badge_color,
        aggregate_readout,
        aggregate_bar,
        aggregate_bar_stacked,
        disk_devices: totals.disk_devices,
        empty_note,
    }
}

fn build_process_section_model(
    in_flatpak: bool,
    procs: &[ProcessMemoryUsage],
    size_std: SizeStandard,
) -> ProcessSectionModel {
    if in_flatpak {
        return ProcessSectionModel::FlatpakSandbox;
    }

    let rows = procs
        .iter()
        .take(MAX_TOP_PROCESSES)
        .map(|p| {
            let trimmed = p.name.trim();
            let name_full = if trimmed.is_empty() {
                fl!("tab-memory-process-unknown")
            } else {
                trimmed.to_owned()
            };
            let name_display = truncate_ellipsis(&name_full, MAX_PROCESS_NAME_CHARS);
            let rss_text = fmt_bytes_spaced(p.rss_kib.saturating_mul(1024), size_std, 1);
            let pss_text = p
                .pss_kib
                .map(|pss| fmt_bytes_spaced(pss.saturating_mul(1024), size_std, 1));
            let meta_line = match pss_text.as_deref() {
                Some(pss) => fl!(
                    "tab-memory-process-meta-pss",
                    pid = p.pid.to_string(),
                    pss = pss,
                ),
                None => fl!("tab-memory-process-meta-pid", pid = p.pid.to_string()),
            };
            let pct = if p.memory_percent.is_finite() {
                p.memory_percent.clamp(0.0, 100.0)
            } else {
                0.0
            };
            ProcessRowModel {
                pid: p.pid,
                name_full,
                name_display,
                rss_text,
                pss_text,
                meta_line,
                memory_percent: pct,
                memory_pct_text: fmt_percent(Some(pct), 1).to_string(),
            }
        })
        .collect();

    ProcessSectionModel::Native(rows)
}

// ============================================================================
// Palette & Formatting Helpers
// ============================================================================

fn resolve_memory_palette(
    ctx: &TabContext<'_>,
    breakdown: &MemoryBreakdown,
) -> (ResolvedModuleColors, AlertSeverity, MemoryTabPalette) {
    let severity = breakdown
        .usage_percent
        .map_or(AlertSeverity::Normal, |pct| {
            ctx.config.alerts.memory_usage.evaluate_high(pct)
        });
    let metric_input = breakdown.usage_percent.map(|pct| {
        MetricThresholdInput::new(
            pct,
            ctx.config.alerts.memory_usage.warn,
            ctx.config.alerts.memory_usage.critical,
        )
    });

    let colors = ctx.module_colors(ModuleId::Memory, metric_input);
    let ov = merged_memory_override(&ctx.config.theme);
    let icon_threshold = matches!(ov.icon, Some(ColorSpec::Threshold { .. }));
    let stroke_threshold = matches!(ov.graph_stroke, Some(ColorSpec::Threshold { .. }));
    let text_threshold = matches!(ov.primary_text, Some(ColorSpec::Threshold { .. }));

    let icon = severity_accent(&colors, colors.icon, severity, icon_threshold);
    let used_arc = severity_accent(&colors, colors.graph_stroke, severity, stroke_threshold);
    let sparkline_stroke = used_arc;
    let hero_value_text = severity_text(&colors, severity, text_threshold);
    let card_accent_border = match severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(colors.warn),
        AlertSeverity::Critical => Some(colors.critical),
    };

    let effective_bg = colors.pill_bg.alpha_blend_over(ctx.theme_ctx.bg_base);
    let min_text_ratio = f64::from(ctx.config.theme.effective_min_contrast_ratio());
    let guard_enabled = ctx.config.theme.contrast_guard_enabled;

    let guard_color = |raw: Rgba8, target_ratio: f64| -> Rgba8 {
        if guard_enabled {
            auto_adjust_contrast(raw, effective_bg, target_ratio)
        } else {
            raw
        }
    };

    let cache_target = min_text_ratio.min(WCAG_AA);
    let cache_arc = pick_distinct_cache_color(ctx.resolver.palette(), used_arc, |swatch| {
        guard_color(swatch, cache_target)
    });
    let ok_badge = ctx.guarded_swatch(PresetSwatch::Ok);

    let palette = MemoryTabPalette {
        icon,
        used_arc,
        cache_arc,
        free_track: colors.secondary_text,
        primary_text: colors.primary_text,
        secondary_text: colors.secondary_text,
        hero_value_text,
        sparkline_stroke,
        ok_badge,
        warn: colors.warn,
        critical: colors.critical,
        card_accent_border,
    };

    (colors, severity, palette)
}

fn merged_memory_override(theme_cfg: &ThemeConfig) -> ModuleColorOverride {
    theme_cfg
        .module_overrides
        .get(&ModuleId::Memory)
        .map_or_else(
            || theme_cfg.global_override.clone(),
            |ov| ov.merge_over(&theme_cfg.global_override),
        )
}

const fn severity_accent(
    colors: &ResolvedModuleColors,
    base: Rgba8,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return base;
    }
    match severity {
        AlertSeverity::Normal => base,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

const fn severity_text(
    colors: &ResolvedModuleColors,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return colors.primary_text;
    }
    match severity {
        AlertSeverity::Normal => colors.primary_text,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

const fn swap_severity_color(
    severity: AlertSeverity,
    is_idle: bool,
    palette: &MemoryTabPalette,
) -> Rgba8 {
    if is_idle {
        return palette.secondary_text;
    }
    match severity {
        AlertSeverity::Normal => palette.primary_text,
        AlertSeverity::Warn => palette.warn,
        AlertSeverity::Critical => palette.critical,
    }
}

fn swap_kind_label(kind: SwapDeviceKind) -> String {
    match kind {
        SwapDeviceKind::File => fl!("tab-memory-swap-kind-file"),
        SwapDeviceKind::Partition => fl!("tab-memory-swap-kind-partition"),
        SwapDeviceKind::Zram => fl!("tab-memory-swap-kind-zram"),
        SwapDeviceKind::Other => fl!("tab-memory-swap-kind-other"),
    }
}

fn pick_distinct_cache_color(
    palette: &pulse_config::PaletteDefinition,
    used_arc: Rgba8,
    guard: impl Fn(Rgba8) -> Rgba8,
) -> Rgba8 {
    const CANDIDATES: [PresetSwatch; 5] = [
        PresetSwatch::Accent,
        PresetSwatch::Ok,
        PresetSwatch::Gpu,
        PresetSwatch::Storage,
        PresetSwatch::SecondaryText,
    ];

    let mut best_color = guard(palette.swatch(PresetSwatch::Accent));
    let mut best_dist = rgb_l1_distance(best_color, used_arc);

    for swatch in CANDIDATES {
        let candidate = guard(palette.swatch(swatch));
        let dist = rgb_l1_distance(candidate, used_arc);
        if dist >= MIN_CACHE_ACTIVE_RGB_DISTANCE {
            return candidate;
        }
        if dist > best_dist {
            best_dist = dist;
            best_color = candidate;
        }
    }

    best_color
}

const fn rgb_l1_distance(a: Rgba8, b: Rgba8) -> u16 {
    (a.r.abs_diff(b.r) as u16) + (a.g.abs_diff(b.g) as u16) + (a.b.abs_diff(b.b) as u16)
}

/// Scales `bytes` into `(scaled_value, unit_index)`, promoting before rounding would
/// reach the unit base (so `1023.96 MiB` formats cleanly as `1.0 GiB`, never `1024.0 MiB`).
fn scale_bytes(bytes: u64, size_standard: SizeStandard, decimal_places: u8) -> (f64, usize) {
    let base = size_standard.base();
    let unit_count = size_standard.byte_units().len();
    #[allow(clippy::cast_precision_loss)]
    let mut value = bytes as f64;
    let mut idx = 0_usize;

    while value >= base && idx + 1 < unit_count {
        value /= base;
        idx += 1;
    }

    if idx > 0 && idx + 1 < unit_count {
        let factor = match decimal_places {
            0 => 1.0_f64,
            1 => 10.0_f64,
            _ => 100.0_f64,
        };
        let rounded = (value * factor).round() / factor;
        if rounded >= base {
            value /= base;
            idx += 1;
        }
    }

    (value, idx)
}

/// Formats a byte count cleanly with a space before the unit (e.g. `"17.3 GiB"`, `"512.0 MiB"`, `"0 B"`).
fn fmt_bytes_spaced(bytes: u64, size_standard: SizeStandard, decimal_places: u8) -> String {
    let units = size_standard.byte_units();
    let (value, idx) = scale_bytes(bytes, size_standard, decimal_places);
    if idx == 0 {
        format!("{bytes} B")
    } else {
        let prec = usize::from(decimal_places.min(2));
        format!("{value:.prec$} {}", units[idx])
    }
}

/// Formats `used / total` cleanly: shares the trailing unit when both scale to the same unit
/// (e.g. `"17.3 / 32.0 GiB"`), or shows explicit units when magnitudes differ (`"512.0 MiB / 4.0 GiB"`).
fn fmt_used_of_total_spaced(
    used_bytes: u64,
    total_bytes: u64,
    size_standard: SizeStandard,
    decimal_places: u8,
) -> String {
    if total_bytes == 0 {
        return String::from("-- / --");
    }

    let units = size_standard.byte_units();
    let (used_val, used_idx) = scale_bytes(used_bytes, size_standard, decimal_places);
    let (total_val, total_idx) = scale_bytes(total_bytes, size_standard, decimal_places);
    let prec = usize::from(decimal_places.min(2));

    if used_idx == total_idx {
        if total_idx == 0 {
            format!("{used_bytes} / {total_bytes} B")
        } else {
            format!(
                "{used_val:.prec$} / {total_val:.prec$} {}",
                units[total_idx]
            )
        }
    } else {
        format!(
            "{} / {}",
            fmt_bytes_spaced(used_bytes, size_standard, decimal_places),
            fmt_bytes_spaced(total_bytes, size_standard, decimal_places),
        )
    }
}

fn unit_ratio_u64(num: u64, denom: u64) -> f32 {
    if denom == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    {
        (num as f64 / denom as f64).clamp(0.0, 1.0) as f32
    }
}

fn percent_ratio_u64(num: u64, denom: u64) -> f32 {
    if denom == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    {
        ((num as f64 / denom as f64) * 100.0).clamp(0.0, 100.0) as f32
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use pulse_config::{PaletteId, ThemeContext};
    use pulse_telemetry::SystemSnapshot;

    use super::*;
    use crate::views::tabs::TabUiState;

    const GIB_KIB: u64 = 1024 * 1024;
    const MIB_KIB: u64 = 1024;
    const GIB_BYTES: u64 = 1024 * 1024 * 1024;
    const MIB_BYTES: u64 = 1024 * 1024;

    fn make_full_snapshot() -> SystemSnapshot {
        let mut snap = SystemSnapshot::default();
        let total_kib = 32 * GIB_KIB;
        let available_kib = 14 * GIB_KIB;
        let used_kib = total_kib - available_kib; // 18 GiB

        snap.memory = MemorySnapshot {
            total_kib,
            free_kib: 4 * GIB_KIB,
            available_kib,
            used_kib,
            buffers_kib: 512 * MIB_KIB,
            cached_kib: 9 * GIB_KIB,
            slab_reclaimable_kib: 1_280 * MIB_KIB,
            slab_kib: 2 * GIB_KIB,
            shmem_kib: 768 * MIB_KIB,
            active_kib: 15 * GIB_KIB,
            inactive_kib: 8 * GIB_KIB,
            dirty_kib: 24 * MIB_KIB,
            writeback_kib: 4 * MIB_KIB,
            usage_percent: 56.25,
            swap_total_kib: 20 * GIB_KIB,
            swap_free_kib: 17 * GIB_KIB,
            swap_used_kib: 3 * GIB_KIB,
            swap_cached_kib: 128 * MIB_KIB,
            swap_usage_percent: 15.0,
            swap_devices: vec![
                SwapDeviceSnapshot {
                    path: String::from("/dev/zram0"),
                    kind: SwapDeviceKind::Zram,
                    size_kib: 16 * GIB_KIB,
                    used_kib: 2_560 * MIB_KIB, // 2.5 GiB
                    priority: 100,
                },
                SwapDeviceSnapshot {
                    path: String::from("/swapfile"),
                    kind: SwapDeviceKind::File,
                    size_kib: 4 * GIB_KIB,
                    used_kib: 512 * MIB_KIB, // 0.5 GiB
                    priority: -2,
                },
            ],
            zram_devices: vec![ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 16 * GIB_BYTES,
                algorithm: Some(String::from("zstd")),
                orig_data_size_bytes: 3_420 * MIB_BYTES,
                compr_data_size_bytes: 1_000 * MIB_BYTES,
                mem_used_total_bytes: 1_050 * MIB_BYTES,
                mem_limit_bytes: 0,
                mem_used_max_bytes: 1_200 * MIB_BYTES,
                ..Default::default()
            }],
            top_processes: vec![
                ProcessMemoryUsage {
                    pid: 4120,
                    name: String::from("firefox-bin"),
                    rss_kib: 4 * GIB_KIB,
                    pss_kib: Some(3_584 * MIB_KIB),
                    shared_kib: 512 * MIB_KIB,
                    memory_percent: 12.5,
                },
                ProcessMemoryUsage {
                    pid: 5201,
                    name: String::from("rust-analyzer-very-long-process-name-for-truncation"),
                    rss_kib: 2_048 * MIB_KIB,
                    pss_kib: None,
                    shared_kib: 128 * MIB_KIB,
                    memory_percent: 6.25,
                },
            ],
        };
        snap
    }

    fn make_history(count: usize, start_pct: f32, step: f32) -> Vec<HistoryPoint> {
        (0..count)
            .map(|i| {
                #[allow(clippy::cast_precision_loss)]
                let pct = (start_pct + i as f32 * step).clamp(0.0, 100.0);
                HistoryPoint {
                    timestamp_us: (i as u64) * 1_000_000,
                    memory_percent: Some(pct),
                    ..Default::default()
                }
            })
            .collect()
    }

    #[test]
    fn full_snapshot_builds_breakdown_zram_priority_swapfile_and_renders() {
        let config = PulseConfig::default();
        let snap = make_full_snapshot();
        let h60 = make_history(60, 40.0, 0.25);
        let h300 = make_history(300, 20.0, 0.1);
        let ui = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &snap,
            &h60,
            &h300,
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );

        let model = build_memory_tab_model(&ctx);

        // Hero RAM breakdown & non-overlapping donut partition invariant.
        assert!(model.hero.has_mem);
        assert_eq!(model.hero.used_of_total_text, "18.0 / 32.0 GiB");
        assert_eq!(model.hero.usage_pct_text, "56.2%");
        assert_eq!(model.hero.donut_center_primary, "56%");
        assert_eq!(
            model.hero.donut_center_secondary.as_deref(),
            Some("18.0GiB")
        );
        assert_eq!(
            model.hero.breakdown.used_kib
                + model.hero.breakdown.cache_kib
                + model.hero.breakdown.free_kib,
            snap.memory.total_kib
        );
        assert!(model.hero.breakdown.used_frac + model.hero.breakdown.cache_frac <= 1.0 + 1e-6);
        assert_eq!(model.hero.rows.active, "15.0 GiB");
        assert_eq!(model.hero.rows.inactive, "8.0 GiB");
        assert_eq!(model.hero.rows.cached, "9.0 GiB");
        assert_eq!(model.hero.rows.buffers, "512.0 MiB");
        assert_eq!(model.hero.rows.available, "14.0 GiB");
        assert_eq!(model.hero.rows.usable_total, "32.0 GiB");
        assert_eq!(model.hero.rows.slab, "2.0 GiB (1.2 GiB recl.)");
        assert_eq!(model.hero.rows.shared.as_deref(), Some("768.0 MiB"));
        assert_eq!(
            model.hero.rows.dirty.as_deref(),
            Some("24.0 MiB (4.0 MiB wb)")
        );

        // ZRAM compression ratio, savings, algorithm, and correlated `/dev/zram0` swap priority.
        assert_eq!(model.zram_devices.len(), 1);
        let z0 = &model.zram_devices[0];
        assert_eq!(z0.name, "zram0");
        assert_eq!(z0.algorithm.as_deref(), Some("zstd"));
        assert_eq!(z0.disksize_text, "16.0 GiB");
        assert_eq!(z0.uncompressed_text, "3.3 GiB");
        assert_eq!(z0.compressed_text, "1000.0 MiB");
        assert_eq!(z0.allocator_ram_text, "1.0 GiB");
        assert_eq!(z0.ratio_text, "3.42×");
        assert_eq!(z0.savings_bytes, (3_420 - 1_050) * MIB_BYTES);
        assert_eq!(z0.priority, Some(100));
        assert_eq!(z0.priority_text.as_deref(), Some("pri 100"));
        assert!(!z0.is_idle);

        // Disk swap device (`/swapfile`) + stacked aggregate swap bar.
        assert_eq!(model.swap.layout, SwapLayout::Hybrid);
        assert!(model.swap.aggregate_bar.is_some());
        assert!(model.swap.aggregate_bar_stacked);
        assert_eq!(model.swap.disk_devices.len(), 1);
        let sf = &model.swap.disk_devices[0];
        assert_eq!(sf.path, "/swapfile");
        assert_eq!(sf.kind_label, "File");
        assert_eq!(sf.used_of_total_text, "512.0 MiB / 4.0 GiB");
        assert_eq!(sf.usage_pct_text, "12.5%");
        assert_eq!(sf.priority, Some(-2));
        assert_eq!(sf.priority_text.as_deref(), Some("pri -2"));

        // Native top-5 RAM processes with PSS and truncated comm name.
        match &model.processes {
            ProcessSectionModel::Native(rows) => {
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0].name_display, "firefox-bin");
                assert_eq!(rows[0].rss_text, "4.0 GiB");
                assert_eq!(rows[0].pss_text.as_deref(), Some("3.5 GiB"));
                assert_eq!(rows[0].meta_line, "PID 4120 · PSS 3.5 GiB");
                assert_eq!(rows[0].memory_pct_text, "12.5%");

                assert!(rows[1].name_display.ends_with('…'));
                assert!(rows[1].name_display.chars().count() <= MAX_PROCESS_NAME_CHARS);
                assert_eq!(rows[1].meta_line, "PID 5201");
                assert_eq!(rows[1].rss_text, "2.0 GiB");
            }
            ProcessSectionModel::FlatpakSandbox => panic!("expected native process rows"),
        }

        // Full widget tree builds without panicking.
        let _element = view(&ctx);
    }

    #[test]
    fn history_range_toggle_switches_between_60s_and_downsampled_5m_series() {
        let config = PulseConfig::default();
        let snap = make_full_snapshot();
        let h60 = make_history(60, 50.0, 0.2); // 50.0% .. 61.8%
        let h300 = make_history(300, 10.0, 0.25); // 10.0% .. 84.75%

        let mut ui = TabUiState::new();
        ui.memory_history_range = HistoryRange::Sec60;
        let ctx_60 = TabContext::new(
            &config,
            &snap,
            &h60,
            &h300,
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let model_60 = build_memory_tab_model(&ctx_60);
        assert_eq!(model_60.hero.history_range, HistoryRange::Sec60);
        assert_eq!(model_60.hero.history_input_len, 60);
        assert_eq!(model_60.hero.history_series.len(), 60);
        assert!(
            (model_60.hero.history_series.as_slice()[0] - 0.50).abs() < 0.01,
            "60s first sample should reflect history_60s"
        );
        assert_eq!(
            model_60.hero.history_peak_text.as_deref(),
            Some("Peak 61.8%")
        );
        drop(view(&ctx_60));

        ui.memory_history_range = HistoryRange::Min5;
        let ctx_300 = TabContext::new(
            &config,
            &snap,
            &h60,
            &h300,
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let model_300 = build_memory_tab_model(&ctx_300);
        assert_eq!(model_300.hero.history_range, HistoryRange::Min5);
        assert_eq!(model_300.hero.history_input_len, 300);
        assert_eq!(model_300.hero.history_series.len(), 60);
        // First 5 samples of h300 are 10.0, 10.25, 10.5, 10.75, 11.0 -> mean 10.5% (0.105).
        assert!(
            (model_300.hero.history_series.as_slice()[0] - 0.105).abs() < 0.005,
            "5m first bin should average first 5 points of history_300s, got {}",
            model_300.hero.history_series.as_slice()[0]
        );
        assert_eq!(
            model_300.hero.history_peak_text.as_deref(),
            Some("Peak 84.8%")
        );
        let _el300 = view(&ctx_300);
    }

    #[test]
    fn zero_swap_and_zero_zram_system_renders_cleanly_without_panic() {
        let mut config = PulseConfig::default();
        config.units.size_standard = SizeStandard::Si;
        let snap = SystemSnapshot {
            memory: MemorySnapshot {
                total_kib: 16 * GIB_KIB,
                free_kib: 6 * GIB_KIB,
                available_kib: 10 * GIB_KIB,
                used_kib: 6 * GIB_KIB,
                cached_kib: 4 * GIB_KIB,
                buffers_kib: 256 * MIB_KIB,
                slab_kib: 512 * MIB_KIB,
                slab_reclaimable_kib: 0,
                shmem_kib: 0,
                dirty_kib: 0,
                active_kib: 5 * GIB_KIB,
                inactive_kib: 3 * GIB_KIB,
                usage_percent: 37.5,
                ..Default::default()
            },
            ..Default::default()
        };

        let ui = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_light(),
            &ui,
            false,
            false,
        );

        let model = build_memory_tab_model(&ctx);
        assert_eq!(model.zram_devices.len(), 0);
        assert_eq!(model.swap.layout, SwapLayout::NoSwap);
        assert!(model.swap.aggregate_bar.is_none());
        assert_eq!(model.swap.disk_devices.len(), 0);
        assert_eq!(model.swap.card_title, "Swap & ZRAM");
        assert_eq!(model.swap.header_badge_label, "Not configured");
        assert!(model.swap.empty_note.is_some());
        assert!(model.hero.rows.shared.is_none());
        assert!(model.hero.rows.dirty.is_none());
        assert!(!model.hero.rows.slab.contains("recl."));
        // SI formatting check (GB rather than GiB).
        assert!(model.hero.used_of_total_text.contains("GB"));
        // Single-point sparkline fallback when history is empty.
        assert_eq!(model.hero.history_series.len(), 1);
        assert!(matches!(model.processes, ProcessSectionModel::Native(ref r) if r.is_empty()));

        let _el = view(&ctx);
    }

    #[test]
    fn flatpak_mode_replaces_process_list_with_sandbox_banner() {
        let config = PulseConfig::default();
        let snap = make_full_snapshot();
        let ui = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            true,
        );

        let model = build_memory_tab_model(&ctx);
        assert_eq!(model.processes, ProcessSectionModel::FlatpakSandbox);

        let _el = view(&ctx);
    }

    #[test]
    fn zram_only_and_disk_only_and_warning_thresholds_behave_cleanly() {
        let mut config = PulseConfig::default();
        config.theme.palette = PaletteId::RosePine;

        // 1. ZRAM-only host at Critical RAM pressure (>= 92%).
        let zram_only_snap = SystemSnapshot {
            memory: MemorySnapshot {
                total_kib: 16 * GIB_KIB,
                free_kib: 256 * MIB_KIB,
                available_kib: GIB_KIB,
                used_kib: 15 * GIB_KIB,
                usage_percent: 93.75,
                swap_total_kib: 8 * GIB_KIB,
                swap_free_kib: 8 * GIB_KIB,
                swap_used_kib: 0,
                swap_devices: vec![SwapDeviceSnapshot {
                    path: String::from("/dev/zram0"),
                    kind: SwapDeviceKind::Zram,
                    size_kib: 8 * GIB_KIB,
                    used_kib: 0,
                    priority: 100,
                }],
                zram_devices: vec![ZramSnapshot {
                    name: String::from("zram0"),
                    disksize_bytes: 8 * GIB_BYTES,
                    algorithm: Some(String::from("lz4")),
                    ..Default::default()
                }],
                ..Default::default()
            },
            ..Default::default()
        };

        let ui = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &zram_only_snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let model = build_memory_tab_model(&ctx);
        assert_eq!(model.hero.severity, AlertSeverity::Critical);
        assert_eq!(model.hero.status_badge_label.as_deref(), Some("Critical"));
        assert!(model.palette.card_accent_border.is_some());
        assert_ne!(model.palette.used_arc, model.palette.cache_arc);
        assert_eq!(model.zram_devices.len(), 1);
        assert!(model.zram_devices[0].is_idle);
        assert_eq!(model.zram_devices[0].ratio_text, "Idle");
        assert_eq!(model.zram_devices[0].priority, Some(100));
        assert_eq!(model.swap.layout, SwapLayout::ZramOnly);
        assert_eq!(model.swap.header_badge_label, "ZRAM only");
        assert!(model.swap.aggregate_bar.is_some());
        assert!(!model.swap.aggregate_bar_stacked);
        let _el = view(&ctx);

        // 2. Disk-partition swap only (no ZRAM) with high swap usage.
        let disk_only_snap = SystemSnapshot {
            memory: MemorySnapshot {
                total_kib: 16 * GIB_KIB,
                available_kib: 6 * GIB_KIB,
                used_kib: 10 * GIB_KIB,
                usage_percent: 62.5,
                swap_total_kib: 8 * GIB_KIB,
                swap_free_kib: GIB_KIB,
                swap_used_kib: 7 * GIB_KIB,
                swap_usage_percent: 87.5,
                swap_devices: vec![SwapDeviceSnapshot {
                    path: String::from("/dev/nvme0n1p4"),
                    kind: SwapDeviceKind::Partition,
                    size_kib: 8 * GIB_KIB,
                    used_kib: 7 * GIB_KIB,
                    priority: -2,
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        let ctx_disk = TabContext::new(
            &config,
            &disk_only_snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui,
            true,
            false,
        );
        let model_disk = build_memory_tab_model(&ctx_disk);
        assert_eq!(model_disk.zram_devices.len(), 0);
        assert_eq!(model_disk.swap.layout, SwapLayout::DiskOnly);
        assert_eq!(model_disk.swap.header_badge_label, "High");
        assert_eq!(model_disk.swap.disk_devices.len(), 1);
        assert_eq!(model_disk.swap.disk_devices[0].kind_label, "Partition");
        assert_eq!(
            model_disk.swap.disk_devices[0].severity,
            AlertSeverity::Warn
        );
        assert_eq!(
            model_disk.swap.disk_devices[0].priority_text.as_deref(),
            Some("pri -2")
        );
        let _el2 = view(&ctx_disk);
    }

    #[test]
    fn uninitialized_zero_memory_snapshot_renders_sampling_placeholders() {
        let config = PulseConfig::default();
        let snap = SystemSnapshot::default();
        let ui = TabUiState::new();
        let ctx = TabContext::new(
            &config,
            &snap,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );

        let model = build_memory_tab_model(&ctx);
        assert!(!model.hero.has_mem);
        assert_eq!(model.hero.used_of_total_text, "-- / --");
        assert_eq!(model.hero.usage_pct_text, "--%");
        assert_eq!(model.hero.donut_center_primary, "--%");
        assert!(model.hero.donut_center_secondary.is_none());
        assert_eq!(model.hero.rows.active, "--");
        assert_eq!(model.hero.rows.slab, "--");
        assert!(model.hero.history_series.is_empty());
        let _el = view(&ctx);
    }

    #[test]
    fn zram_swap_priority_correlates_multi_device_and_single_fallback() {
        let swaps = vec![
            SwapDeviceSnapshot {
                path: String::from("/dev/zram0"),
                kind: SwapDeviceKind::Zram,
                size_kib: 8 * GIB_KIB,
                used_kib: 0,
                priority: 100,
            },
            SwapDeviceSnapshot {
                path: String::from("/dev/zram1"),
                kind: SwapDeviceKind::Zram,
                size_kib: 8 * GIB_KIB,
                used_kib: 0,
                priority: 90,
            },
        ];
        assert_eq!(
            correlate_zram_swap("zram0", 2, &swaps).map(|s| s.priority),
            Some(100)
        );
        assert_eq!(
            correlate_zram_swap("zram1", 2, &swaps).map(|s| s.priority),
            Some(90)
        );
        assert_eq!(correlate_zram_swap("zram2", 2, &swaps), None);

        // Single-device alias fallback matching by `SwapDeviceKind::Zram`.
        let alias_swap = vec![SwapDeviceSnapshot {
            path: String::from("/dev/mapper/zram-swap"),
            kind: SwapDeviceKind::Zram,
            size_kib: 4 * GIB_KIB,
            used_kib: 0,
            priority: 50,
        }];
        assert_eq!(
            correlate_zram_swap("zram0", 1, &alias_swap).map(|s| s.priority),
            Some(50)
        );
    }

    #[test]
    fn top_processes_cap_at_five_and_sanitize_empty_names_and_non_finite_percent() {
        let procs: Vec<ProcessMemoryUsage> = (0..7)
            .map(|i| ProcessMemoryUsage {
                pid: 1000 + i,
                name: if i == 0 {
                    String::from("   ")
                } else {
                    format!("proc-{i}")
                },
                rss_kib: (7 - u64::from(i)) * 512 * MIB_KIB,
                pss_kib: None,
                shared_kib: 0,
                memory_percent: if i == 0 { f32::NAN } else { 5.0 },
            })
            .collect();

        let section = build_process_section_model(false, &procs, SizeStandard::Iec);
        match section {
            ProcessSectionModel::Native(rows) => {
                assert_eq!(rows.len(), MAX_TOP_PROCESSES);
                assert_eq!(rows[0].name_display, "[unknown]");
                assert_eq!(rows[0].memory_pct_text, "0.0%");
                assert_eq!(rows[4].name_display, "proc-4");
            }
            ProcessSectionModel::FlatpakSandbox => panic!("expected native rows"),
        }
    }

    #[test]
    fn meminfo_fallback_swap_and_swaps_only_zram_fallback_render_cleanly() {
        let config = PulseConfig::default();
        let ui = TabUiState::new();

        // 1. `/proc/swaps` empty but `/proc/meminfo` reports swap capacity.
        let meminfo_only = SystemSnapshot {
            memory: MemorySnapshot {
                total_kib: 16 * GIB_KIB,
                available_kib: 8 * GIB_KIB,
                used_kib: 8 * GIB_KIB,
                usage_percent: 50.0,
                swap_total_kib: 4 * GIB_KIB,
                swap_free_kib: 3 * GIB_KIB,
                swap_used_kib: GIB_KIB,
                swap_usage_percent: 25.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let ctx1 = TabContext::new(
            &config,
            &meminfo_only,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let m1 = build_memory_tab_model(&ctx1);
        assert_eq!(m1.zram_devices.len(), 0);
        assert_eq!(m1.swap.disk_devices.len(), 1);
        assert_eq!(m1.swap.disk_devices[0].path, "System Swap");
        assert_eq!(m1.swap.disk_devices[0].used_of_total_text, "1.0 / 4.0 GiB");
        assert!(m1.swap.aggregate_bar.is_some());
        drop(view(&ctx1));

        // 2. Sysfs `zram_devices` empty but `/proc/swaps` reports `/dev/zram0`.
        let swaps_only_zram = SystemSnapshot {
            memory: MemorySnapshot {
                total_kib: 16 * GIB_KIB,
                available_kib: 8 * GIB_KIB,
                used_kib: 8 * GIB_KIB,
                usage_percent: 50.0,
                swap_total_kib: 8 * GIB_KIB,
                swap_free_kib: 7 * GIB_KIB,
                swap_used_kib: GIB_KIB,
                swap_usage_percent: 12.5,
                swap_devices: vec![SwapDeviceSnapshot {
                    path: String::from("/dev/zram0"),
                    kind: SwapDeviceKind::Zram,
                    size_kib: 8 * GIB_KIB,
                    used_kib: GIB_KIB,
                    priority: 100,
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        let ctx2 = TabContext::new(
            &config,
            &swaps_only_zram,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            &ui,
            false,
            false,
        );
        let m2 = build_memory_tab_model(&ctx2);
        assert_eq!(m2.zram_devices.len(), 1);
        assert_eq!(m2.zram_devices[0].name, "zram0");
        assert_eq!(m2.zram_devices[0].priority, Some(100));
        assert_eq!(m2.zram_devices[0].compressed_text, "--");
        assert_eq!(m2.swap.header_badge_label, "ZRAM only");
        drop(view(&ctx2));
    }
}

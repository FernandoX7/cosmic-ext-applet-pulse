// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Storage telemetry tab (`UDisks2` `NVMe`/ATA SMART diagnostics, live per-device
//! dual-series Read/Write throughput sparklines, mounted filesystem capacity bars, and
//! graceful Flatpak sandbox fallback).

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, MetricThresholdInput, ModuleId, PresetSwatch, PulseConfig,
    ResolvedModuleColors, Rgba8, SizeStandard,
};
use pulse_telemetry::{
    DiskIoSnapshot, DiskKind, HwmonChip, HwmonSnapshot, MountSnapshot, SensorKind,
    SmartHealthSnapshot, SmartProtocol,
};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent, fmt_storage_rate, fmt_temp};
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::tabs::{
    TabContext, action_button, empty_state_card, mono_text, section_card, section_card_with_accent,
    section_header, tab_scroll, truncate_ellipsis,
};
use crate::widgets::charts::{
    AreaSparklineConfig, MAX_TAB_STORAGE_MOUNT_BARS, MAX_TAB_STORAGE_SPARKLINES, SparklineSeries,
    ThinProgressBarConfig, area_sparkline, thin_progress_bar,
};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

/// Drive temperature warning threshold in degrees Celsius.
const DRIVE_TEMP_WARN_C: f32 = 60.0;

/// Drive temperature critical threshold in degrees Celsius.
const DRIVE_TEMP_CRIT_C: f32 = 75.0;

/// `NVMe` percentage-used wear level where wear text shifts to warning styling.
const NVME_WEAR_TEXT_WARN_PCT: u8 = 80;

/// `NVMe` percentage-used wear level that escalates SMART status to `SMART WARN`.
const NVME_WEAR_SMART_WARN_PCT: u8 = 90;

/// `NVMe` percentage-used wear level where wear text shifts to critical styling.
const NVME_WEAR_CRIT_PCT: u8 = 95;

/// `NVMe` available spare percentage at or below which SMART escalates to `SMART WARN`.
const NVME_AVAIL_SPARE_WARN_PCT: u8 = 10;

/// `NVMe` available spare percentage at or below which metric text highlights amber.
const NVME_AVAIL_SPARE_TEXT_WARN_PCT: u8 = 20;

/// Disk busy percentage warning threshold.
const DISK_BUSY_WARN_PCT: f32 = 85.0;

/// Disk busy percentage critical threshold.
const DISK_BUSY_CRIT_PCT: f32 = 95.0;

/// Minimum auto-scale ceiling (`512 KiB/s`) for per-device R/W sparklines so tiny
/// idle metadata flushes never pin the sparkline curve to full height.
const IO_SPARKLINE_MIN_CEILING_BPS: f64 = 512.0 * 1024.0;

/// Logical pixel height for each per-device dual-series R/W sparkline canvas.
const DEVICE_SPARKLINE_HEIGHT_PX: f32 = 28.0;

/// Logical pixel height for each mounted filesystem capacity bar.
const MOUNT_BAR_HEIGHT_PX: f32 = 5.0;

/// Maximum title characters when falling back to drive model/path on SMART drive header rows.
const MAX_SMART_TITLE_CHARS: usize = 26;

/// Maximum drive model characters on SMART drive subtitle lines before UTF-8 ellipsis truncation.
const MAX_SMART_MODEL_CHARS: usize = 36;

/// Maximum drive model characters on compact Block I/O header rows before UTF-8 ellipsis truncation.
const MAX_IO_MODEL_CHARS: usize = 20;

/// Maximum mount point characters before clean `…/leaf` truncation.
const MAX_MOUNT_LABEL_CHARS: usize = 22;

/// Maximum backing device characters on mount metadata sub-lines.
const MAX_MOUNT_DEVICE_CHARS: usize = 26;

/// Maximum characters for rendered `critical_warnings` diagnostic text.
const MAX_WARNING_TEXT_CHARS: usize = 56;

/// Semantic health badge state for a `UDisks2` SMART drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SmartBadgeState {
    /// Drive passed SMART checks with no warnings, errors, or critical wear.
    Ok,
    /// Drive reported media errors, ATA bad sectors, or high `NVMe` endurance wear (`>= 90%`).
    Warn,
    /// Drive reported failing health, critical warning flags, or depleted spare capacity (`<= 10%`).
    Critical,
    /// SMART health boolean not reported (e.g., ATA SMART disabled) with no active fault counters.
    Unknown,
}

impl SmartBadgeState {
    fn label(self) -> String {
        match self {
            Self::Ok => fl!("tab-storage-smart-badge-ok"),
            Self::Warn | Self::Critical => fl!("tab-storage-smart-badge-warn"),
            Self::Unknown => fl!("tab-storage-smart-badge-na"),
        }
    }

    const fn severity(self) -> AlertSeverity {
        match self {
            Self::Ok | Self::Unknown => AlertSeverity::Normal,
            Self::Warn => AlertSeverity::Warn,
            Self::Critical => AlertSeverity::Critical,
        }
    }
}

/// Semantic highlight tone for individual SMART diagnostic metric cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MetricTone {
    Normal,
    Warn,
    Critical,
}

/// Single key-value diagnostic metric rendered inside a drive's 2-column SMART grid.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SmartMetricCell {
    label: String,
    value: String,
    tone: MetricTone,
}

/// Pure presentation model for one drive in the `UDisks2` SMART Diagnostics section.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SmartDriveModel {
    title: String,
    subtitle: Option<String>,
    protocol_tag: Option<String>,
    badge: SmartBadgeState,
    metrics: Vec<SmartMetricCell>,
    warnings_text: Option<String>,
    overall_severity: AlertSeverity,
}

/// Pure presentation model for the `UDisks2` SMART Diagnostics section card.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SmartSectionModel {
    cache_status_text: String,
    refresh_label: String,
    refresh_disabled: bool,
    overall_severity: AlertSeverity,
    drives: Vec<SmartDriveModel>,
    empty_message: String,
}

/// Pure presentation model for one block device in the Live Block I/O section.
#[derive(Debug, Clone, PartialEq)]
struct DiskThroughputModel {
    name: String,
    model: Option<String>,
    kind_tag: Option<String>,
    capacity_text: Option<String>,
    read_bps: f64,
    write_bps: f64,
    read_text: String,
    write_text: String,
    iops_busy_text: Option<String>,
    busy_severity: AlertSeverity,
    sparkline_cache_index: Option<usize>,
    read_series: SparklineSeries,
    write_series: SparklineSeries,
    has_write_activity: bool,
}

/// Pure presentation model for the Live Per-Device Block I/O Throughput section.
#[derive(Debug, Clone, PartialEq)]
struct ThroughputSectionModel {
    aggregate_read_bps: f64,
    aggregate_write_bps: f64,
    header_read_text: String,
    header_write_text: String,
    disks: Vec<DiskThroughputModel>,
}

/// Pure presentation model for one mounted filesystem capacity row.
#[derive(Debug, Clone, PartialEq)]
struct MountRowModel {
    bar_cache_index: Option<usize>,
    mount_point: String,
    device_fs_text: Option<String>,
    free_text: Option<String>,
    read_only: bool,
    usage_percent: f32,
    ratio: f32,
    capacity_text: String,
    percent_text: String,
    severity: AlertSeverity,
}

/// Pure presentation model for the Mounted Filesystems section card.
#[derive(Debug, Clone, PartialEq)]
struct MountsSectionModel {
    show_section: bool,
    overall_severity: AlertSeverity,
    rows: Vec<MountRowModel>,
}

/// Flags noting whether user theme overrides configure per-mount dynamic `ColorSpec::Threshold`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ThresholdOverrideFlags {
    stroke: bool,
    text: bool,
}

/// Complete, pure, unit-testable view model for the Storage detail tab.
#[derive(Debug, Clone, PartialEq)]
struct StorageTabModel {
    colors: ResolvedModuleColors,
    ok_color: Rgba8,
    write_spark_color: Rgba8,
    threshold_overrides: ThresholdOverrideFlags,
    show_flatpak_banner: bool,
    smart: SmartSectionModel,
    throughput: ThroughputSectionModel,
    mounts: MountsSectionModel,
    show_empty_devices_card: bool,
}

/// Renders the detailed Storage telemetry tab (`TabId::Storage`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let age_secs = ctx
        .ui_state
        .smart_last_refreshed_at
        .map(|ts| ts.elapsed().as_secs());
    let model = build_storage_tab_model(ctx, age_secs);
    render_storage_tab(ctx, &model)
}

// ============================================================================
// Widget Rendering
// ============================================================================

fn render_storage_tab<'a>(ctx: &TabContext<'a>, model: &StorageTabModel) -> Element<'a, Message> {
    let mut body = widget::column::with_capacity(5)
        .spacing(8)
        .width(Length::Fill);

    if model.show_flatpak_banner {
        let detail = fl!("tab-storage-flatpak-mounts-detail");
        body = body.push(flatpak_banner(Some(&detail), &ctx.resolver, ctx.config));
    }

    body = body.push(render_smart_section(model));

    if !model.throughput.disks.is_empty() {
        body = body.push(render_throughput_section(ctx, model));
    }

    if model.mounts.show_section {
        body = body.push(render_mounts_section(ctx, model));
    } else if model.show_empty_devices_card {
        body = body.push(empty_state_card(
            PulseIcon::Storage,
            model.colors.icon,
            fl!("tab-storage-empty-title"),
            fl!("tab-storage-empty-subtitle"),
            model.colors.secondary_text,
        ));
    }

    tab_scroll(body)
}

fn render_smart_section<'a>(model: &StorageTabModel) -> Element<'a, Message> {
    let colors = model.colors;
    let smart = &model.smart;

    let refresh_btn = action_button(
        smart.refresh_label.clone(),
        fl!("tab-storage-refresh-a11y"),
        smart.refresh_disabled,
        Message::RefreshSmart,
    );

    let header_controls = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(6)
        .push(mono_text(
            smart.cache_status_text.clone(),
            10.0,
            colors.secondary_text,
        ))
        .push(refresh_btn);

    let icon_color = severity_color(smart.overall_severity, colors, colors.icon);

    let mut col = widget::column::with_capacity(1 + smart.drives.len().saturating_mul(2))
        .spacing(8)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Storage,
            icon_color,
            fl!("tab-storage-section-smart"),
            Some(header_controls.into()),
        ));

    if smart.drives.is_empty() {
        col = col.push(muted_caption(
            smart.empty_message.clone(),
            colors.secondary_text,
        ));
    } else {
        for (idx, drive) in smart.drives.iter().enumerate() {
            if idx > 0 {
                col = col.push(widget::divider::horizontal::default());
            }
            col = col.push(render_smart_drive(drive, colors, model.ok_color));
        }
    }

    let accent_border = severity_border(smart.overall_severity, colors);
    section_card_with_accent(col, accent_border)
}

fn render_smart_drive<'a>(
    drive: &SmartDriveModel,
    colors: ResolvedModuleColors,
    ok_color: Rgba8,
) -> Element<'a, Message> {
    let mut header = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(drive.title.clone())
                .font(font::semibold())
                .size(11.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        );

    if let Some(ref proto) = drive.protocol_tag {
        header = header.push(tag_pill(proto.clone(), colors.icon));
    }

    let badge_color = match drive.badge {
        SmartBadgeState::Ok => ok_color,
        SmartBadgeState::Warn => colors.warn,
        SmartBadgeState::Critical => colors.critical,
        SmartBadgeState::Unknown => colors.secondary_text,
    };

    header = header
        .push(widget::space::horizontal().width(Length::Fill))
        .push(status_badge(drive.badge.label(), badge_color));

    let mut col = widget::column::with_capacity(5)
        .spacing(4)
        .width(Length::Fill)
        .push(header);

    if let Some(ref subtitle) = drive.subtitle {
        col = col.push(
            widget::text::caption(subtitle.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        );
    }

    if let Some(ref warnings) = drive.warnings_text {
        col = col.push(
            widget::text::caption(fl!(
                "tab-storage-smart-warning",
                details = warnings.as_str()
            ))
            .size(10.5)
            .font(font::semibold())
            .class(theme::Text::Color(rgba8_to_color(colors.critical))),
        );
    }

    if drive.metrics.is_empty() {
        if drive.warnings_text.is_none() {
            col = col.push(muted_caption(
                fl!("tab-storage-smart-no-counters"),
                colors.secondary_text,
            ));
        }
    } else {
        col = col.push(render_smart_metrics_grid(&drive.metrics, colors));
    }

    col.into()
}

fn render_smart_metrics_grid<'a>(
    metrics: &[SmartMetricCell],
    colors: ResolvedModuleColors,
) -> Element<'a, Message> {
    let row_count = metrics.len().div_ceil(2);
    let mut grid = widget::column::with_capacity(row_count)
        .spacing(3)
        .width(Length::Fill);

    for pair in metrics.chunks(2) {
        let mut row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(12)
            .width(Length::Fill)
            .push(render_smart_metric_cell(&pair[0], colors));

        if let Some(right) = pair.get(1) {
            row = row.push(render_smart_metric_cell(right, colors));
        } else {
            row = row.push(widget::space::horizontal().width(Length::Fill));
        }

        grid = grid.push(row);
    }

    grid.into()
}

fn render_smart_metric_cell<'a>(
    cell: &SmartMetricCell,
    colors: ResolvedModuleColors,
) -> Element<'a, Message> {
    let value_color = match cell.tone {
        MetricTone::Normal => colors.primary_text,
        MetricTone::Warn => colors.warn,
        MetricTone::Critical => colors.critical,
    };

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption(cell.label.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(cell.value.clone(), 11.0, value_color))
        .into()
}

fn render_throughput_section<'a>(
    ctx: &TabContext<'a>,
    model: &StorageTabModel,
) -> Element<'a, Message> {
    let colors = model.colors;
    let throughput = &model.throughput;

    let agg_io = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(mono_text(
            throughput.header_read_text.clone(),
            10.5,
            if throughput.aggregate_read_bps > 0.0 {
                colors.graph_stroke
            } else {
                colors.secondary_text
            },
        ))
        .push(mono_text(
            throughput.header_write_text.clone(),
            10.5,
            if throughput.aggregate_write_bps > 0.0 {
                model.write_spark_color
            } else {
                colors.secondary_text
            },
        ));

    let mut col = widget::column::with_capacity(1 + throughput.disks.len().saturating_mul(2))
        .spacing(8)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Storage,
            colors.icon,
            fl!("tab-storage-section-block-io"),
            Some(agg_io.into()),
        ));

    for (idx, disk) in throughput.disks.iter().enumerate() {
        if idx > 0 {
            col = col.push(widget::divider::horizontal::default());
        }
        col = col.push(render_disk_throughput_row(ctx, model, disk));
    }

    section_card(col)
}

fn render_disk_throughput_row<'a>(
    ctx: &TabContext<'a>,
    model: &StorageTabModel,
    disk: &DiskThroughputModel,
) -> Element<'a, Message> {
    let colors = model.colors;

    let mut top = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(disk.name.clone())
                .font(font::semibold())
                .size(11.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        );

    if let Some(ref kind) = disk.kind_tag {
        top = top.push(tag_pill(kind.clone(), colors.secondary_text));
    }

    if let Some(ref model_name) = disk.model {
        top = top.push(
            widget::text::caption(model_name.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        );
    }

    top = top.push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref cap) = disk.capacity_text {
        top = top.push(mono_text(cap.clone(), 10.5, colors.secondary_text));
    }

    let mut rates_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(mono_text(
            disk.read_text.clone(),
            10.5,
            if disk.read_bps > 0.0 {
                colors.graph_stroke
            } else {
                colors.secondary_text
            },
        ))
        .push(mono_text(
            disk.write_text.clone(),
            10.5,
            if disk.write_bps > 0.0 {
                model.write_spark_color
            } else {
                colors.secondary_text
            },
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref iops_busy) = disk.iops_busy_text {
        let busy_color = severity_color(disk.busy_severity, colors, colors.secondary_text);
        rates_row = rates_row.push(mono_text(iops_busy.clone(), 10.0, busy_color));
    }

    let mut col = widget::column::with_capacity(if disk.sparkline_cache_index.is_some() {
        3
    } else {
        2
    })
    .spacing(4)
    .width(Length::Fill)
    .push(top)
    .push(rates_row);

    if let Some(cache_idx) = disk.sparkline_cache_index {
        let mut spark_cfg = AreaSparklineConfig::from_module_colors(colors);
        spark_cfg.stroke_width = 1.5;
        spark_cfg.show_midline = true;
        spark_cfg.highlight_latest_dot = true;
        spark_cfg.secondary = disk
            .has_write_activity
            .then_some((disk.write_series, model.write_spark_color));
        col = col.push(area_sparkline(
            &disk.read_series,
            &spark_cfg,
            &ctx.ui_state.caches.storage_device_sparklines[cache_idx],
            Length::Fill,
            DEVICE_SPARKLINE_HEIGHT_PX,
        ));
    }

    col.into()
}

fn render_mounts_section<'a>(
    ctx: &TabContext<'a>,
    model: &StorageTabModel,
) -> Element<'a, Message> {
    let colors = model.colors;
    let mounts = &model.mounts;
    let icon_color = severity_color(mounts.overall_severity, colors, colors.icon);

    let count_badge = (!mounts.rows.is_empty()).then(|| {
        let label = fl!("tab-storage-mounts-count", count = mounts.rows.len());
        mono_text(label, 10.0, colors.secondary_text)
    });

    let mut col = widget::column::with_capacity(1 + mounts.rows.len())
        .spacing(8)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Storage,
            icon_color,
            fl!("tab-storage-section-mounts"),
            count_badge,
        ));

    if mounts.rows.is_empty() {
        col = col.push(muted_caption(
            fl!("tab-storage-mounts-empty"),
            colors.secondary_text,
        ));
    } else {
        for row in &mounts.rows {
            col = col.push(render_mount_row(ctx, model, row));
        }
    }

    let accent_border = severity_border(mounts.overall_severity, colors);
    section_card_with_accent(col, accent_border)
}

fn render_mount_row<'a>(
    ctx: &TabContext<'a>,
    model: &StorageTabModel,
    row: &MountRowModel,
) -> Element<'a, Message> {
    let colors = model.colors;
    let disk_thresh = ctx.config.alerts.disk_usage;

    let pct_color = if model.threshold_overrides.text {
        let metric =
            MetricThresholdInput::new(row.usage_percent, disk_thresh.warn, disk_thresh.critical);
        ctx.module_colors(ModuleId::Storage, Some(metric))
            .primary_text
    } else {
        severity_color(row.severity, colors, colors.primary_text)
    };

    let bar_fill = if model.threshold_overrides.stroke {
        let metric =
            MetricThresholdInput::new(row.usage_percent, disk_thresh.warn, disk_thresh.critical);
        ctx.module_colors(ModuleId::Storage, Some(metric))
            .graph_stroke
    } else {
        severity_color(row.severity, colors, colors.graph_stroke)
    };

    let mut top = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(row.mount_point.clone())
                .font(font::semibold())
                .size(11.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        );

    if row.read_only {
        top = top.push(tag_pill(fl!("tab-storage-badge-ro"), colors.secondary_text));
    }

    top = top
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            row.capacity_text.clone(),
            10.5,
            colors.secondary_text,
        ))
        .push(mono_text(row.percent_text.clone(), 11.0, pct_color));

    let mut col = widget::column::with_capacity(3)
        .spacing(3)
        .width(Length::Fill)
        .push(top);

    if let Some(cache_idx) = row.bar_cache_index {
        col = col.push(thin_progress_bar(
            ThinProgressBarConfig::simple(row.ratio, bar_fill, colors.secondary_text),
            &ctx.ui_state.caches.storage_mount_bars[cache_idx],
            Length::Fill,
            MOUNT_BAR_HEIGHT_PX,
        ));
    }

    if row.device_fs_text.is_some() || row.free_text.is_some() {
        let mut meta = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill);

        if let Some(ref dev_fs) = row.device_fs_text {
            meta = meta.push(mono_text(dev_fs.clone(), 10.0, colors.secondary_text));
        }

        meta = meta.push(widget::space::horizontal().width(Length::Fill));

        if let Some(ref free) = row.free_text {
            meta = meta.push(mono_text(free.clone(), 10.0, colors.secondary_text));
        }

        col = col.push(meta);
    }

    col.into()
}

fn tag_pill<'a>(label: impl Into<String>, tint: Rgba8) -> Element<'a, Message> {
    let color = rgba8_to_color(tint);
    widget::container(
        widget::text::caption(label.into())
            .size(9.5)
            .font(font::mono())
            .wrapping(Wrapping::None)
            .class(theme::Text::Color(color)),
    )
    .padding(Padding::from([1, 5]))
    .class(theme::Container::custom(move |theme| {
        let cosmic = theme.cosmic();
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(color.scale_alpha(0.12))),
            text_color: Some(color),
            border: Border {
                color: color.scale_alpha(if cosmic.is_high_contrast { 0.80 } else { 0.30 }),
                width: 1.0,
                radius: cosmic.corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    }))
    .into()
}

const fn severity_color(
    severity: AlertSeverity,
    colors: ResolvedModuleColors,
    normal: Rgba8,
) -> Rgba8 {
    match severity {
        AlertSeverity::Normal => normal,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

const fn severity_border(severity: AlertSeverity, colors: ResolvedModuleColors) -> Option<Rgba8> {
    match severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(colors.warn),
        AlertSeverity::Critical => Some(colors.critical),
    }
}

// ============================================================================
// Pure View-Model Construction
// ============================================================================

fn build_storage_tab_model(ctx: &TabContext<'_>, smart_age_secs: Option<u64>) -> StorageTabModel {
    let storage = &ctx.snapshot.storage;
    let hwmon = &ctx.snapshot.hwmon;
    let config = ctx.config;

    let smart = build_smart_section_model(
        &storage.smart,
        &storage.disks,
        hwmon,
        config,
        smart_age_secs,
        ctx.ui_state.smart_refreshing,
    );
    let throughput = build_throughput_section_model(&storage.disks, ctx);
    let mounts = build_mounts_section_model(
        &storage.mounts,
        config,
        ctx.in_flatpak,
        !storage.disks.is_empty() || !storage.smart.is_empty(),
    );

    let threshold_input = compute_storage_threshold_input(
        &storage.mounts,
        smart.overall_severity,
        mounts.overall_severity,
        config,
    );
    let colors = ctx.module_colors(ModuleId::Storage, threshold_input);
    let threshold_overrides = storage_threshold_override_flags(config);
    let ok_color = ctx.guarded_swatch(PresetSwatch::Ok);
    let write_spark_color = ctx.guarded_swatch(PresetSwatch::Accent);

    let show_empty_devices_card = !ctx.in_flatpak
        && storage.smart.is_empty()
        && throughput.disks.is_empty()
        && mounts.rows.is_empty();

    StorageTabModel {
        colors,
        ok_color,
        write_spark_color,
        threshold_overrides,
        show_flatpak_banner: ctx.in_flatpak,
        smart,
        throughput,
        mounts,
        show_empty_devices_card,
    }
}

fn build_smart_section_model(
    smart_list: &[SmartHealthSnapshot],
    disks: &[DiskIoSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
    smart_age_secs: Option<u64>,
    smart_refreshing: bool,
) -> SmartSectionModel {
    let ttl_secs = config.effective_smart_cache_secs();
    let cache_status_text = format_smart_cache_status(ttl_secs, smart_age_secs);
    let drives: Vec<SmartDriveModel> = smart_list
        .iter()
        .map(|s| build_smart_drive_model(s, disks, hwmon, config))
        .collect();
    let overall_severity = drives
        .iter()
        .map(|d| d.overall_severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);

    SmartSectionModel {
        cache_status_text,
        refresh_label: if smart_refreshing {
            fl!("tab-storage-refreshing")
        } else {
            fl!("common-refresh")
        },
        refresh_disabled: smart_refreshing,
        overall_severity,
        drives,
        empty_message: if smart_refreshing {
            fl!("tab-storage-smart-refreshing-msg")
        } else {
            fl!("tab-storage-smart-empty")
        },
    }
}

fn build_smart_drive_model(
    smart: &SmartHealthSnapshot,
    disks: &[DiskIoSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> SmartDriveModel {
    let disk = (!smart.device_name.is_empty())
        .then(|| disks.iter().find(|d| d.name == smart.device_name))
        .flatten();

    let title = if !smart.device_name.is_empty() {
        smart.device_name.clone()
    } else if let Some(ref model) = smart.model
        && !model.trim().is_empty()
    {
        truncate_ellipsis(model.trim(), MAX_SMART_TITLE_CHARS)
    } else {
        smart
            .drive_path
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .map_or_else(
                || fl!("tab-storage-drive-fallback"),
                |s| truncate_ellipsis(s, 22),
            )
    };

    let model_text = if smart.device_name.is_empty() {
        None
    } else {
        smart
            .model
            .as_deref()
            .or_else(|| disk.and_then(|d| d.model.as_deref()))
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .map(|m| truncate_ellipsis(m, MAX_SMART_MODEL_CHARS))
    };

    let size_text = disk
        .filter(|d| d.size_bytes > 0)
        .map(|d| format_storage_size_adaptive(d.size_bytes, config.units.size_standard));

    let subtitle = match (model_text, size_text) {
        (Some(m), Some(sz)) => Some(format!("{m} · {sz}")),
        (Some(m), None) => Some(m),
        (None, Some(sz)) => Some(sz),
        (None, None) => None,
    };

    let protocol_tag = match smart.protocol {
        SmartProtocol::Nvme => Some(fl!("tab-storage-tag-nvme")),
        SmartProtocol::Ata => Some(fl!("tab-storage-tag-ata")),
        SmartProtocol::Unknown => None,
    };

    let badge = evaluate_smart_badge(smart);

    let temp_c = smart
        .temperature_celsius
        .filter(|t| t.is_finite())
        .or_else(|| {
            (!smart.device_name.is_empty())
                .then(|| find_hwmon_drive_temp_c(hwmon, &smart.device_name, config))
                .flatten()
        });
    let temp_severity = temp_c.map_or(AlertSeverity::Normal, evaluate_drive_temp);

    let metrics = build_smart_metrics(smart, temp_c, temp_severity, config);

    let warnings_text = {
        let joined: Vec<&str> = smart
            .critical_warnings
            .iter()
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        (!joined.is_empty()).then(|| truncate_ellipsis(&joined.join(", "), MAX_WARNING_TEXT_CHARS))
    };

    let overall_severity = badge.severity().max(temp_severity);

    SmartDriveModel {
        title,
        subtitle,
        protocol_tag,
        badge,
        metrics,
        warnings_text,
        overall_severity,
    }
}

fn build_smart_metrics(
    smart: &SmartHealthSnapshot,
    temp_c: Option<f32>,
    temp_severity: AlertSeverity,
    config: &PulseConfig,
) -> Vec<SmartMetricCell> {
    let mut metrics = Vec::with_capacity(8);
    let size_std = config.units.size_standard;

    if let Some(c) = temp_c {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-temp"),
            value: fmt_temp(Some(c), config.units.temp, 0).to_string(),
            tone: severity_to_tone(temp_severity),
        });
    }

    match smart.protocol {
        SmartProtocol::Nvme => push_nvme_smart_metrics(smart, size_std, &mut metrics),
        SmartProtocol::Ata => push_ata_smart_metrics(smart, &mut metrics),
        SmartProtocol::Unknown => push_unknown_smart_metrics(smart, &mut metrics),
    }

    metrics
}

fn push_nvme_smart_metrics(
    smart: &SmartHealthSnapshot,
    size_std: SizeStandard,
    metrics: &mut Vec<SmartMetricCell>,
) {
    if let Some(wear) = smart.percentage_used {
        let tone = if wear >= NVME_WEAR_CRIT_PCT {
            MetricTone::Critical
        } else if wear >= NVME_WEAR_TEXT_WARN_PCT {
            MetricTone::Warn
        } else {
            MetricTone::Normal
        };
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-wear"),
            value: format!("{wear}%"),
            tone,
        });
    }

    if let Some(avail) = smart.available_spare_percent {
        let below_thresh = smart
            .spare_threshold_percent
            .is_some_and(|t| t > 0 && avail <= t);
        let tone = if avail <= NVME_AVAIL_SPARE_WARN_PCT || below_thresh {
            MetricTone::Critical
        } else if avail <= NVME_AVAIL_SPARE_TEXT_WARN_PCT {
            MetricTone::Warn
        } else {
            MetricTone::Normal
        };
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-avail-spare"),
            value: format!("{avail}%"),
            tone,
        });
    }

    if let Some(written) = smart.total_data_written_bytes {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-data-written"),
            value: format_data_written(written, size_std),
            tone: MetricTone::Normal,
        });
    }

    if let Some(hours) = smart.power_on_hours {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-on"),
            value: format_power_on_hours(hours),
            tone: MetricTone::Normal,
        });
    }

    if let Some(errors) = smart.media_errors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-media-errors"),
            value: format_u64_grouped(errors),
            tone: if errors > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(read_bytes) = smart.total_data_read_bytes {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-data-read"),
            value: format_data_volume(read_bytes, size_std),
            tone: MetricTone::Normal,
        });
    }

    if let Some(unsafe_off) = smart.unsafe_shutdowns {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-unsafe-off"),
            value: format_u64_grouped(unsafe_off),
            tone: MetricTone::Normal,
        });
    }

    if let Some(cycles) = smart.power_cycles {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-cycles"),
            value: format_u64_grouped(cycles),
            tone: MetricTone::Normal,
        });
    }
}

fn push_ata_smart_metrics(smart: &SmartHealthSnapshot, metrics: &mut Vec<SmartMetricCell>) {
    if let Some(hours) = smart.power_on_hours {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-on"),
            value: format_power_on_hours(hours),
            tone: MetricTone::Normal,
        });
    }

    if let Some(bad) = smart.bad_sectors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-bad-sectors"),
            value: format_u64_grouped(bad),
            tone: if bad > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(cycles) = smart.power_cycles {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-cycles"),
            value: format_u64_grouped(cycles),
            tone: MetricTone::Normal,
        });
    }
}

fn push_unknown_smart_metrics(smart: &SmartHealthSnapshot, metrics: &mut Vec<SmartMetricCell>) {
    if let Some(hours) = smart.power_on_hours {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-on"),
            value: format_power_on_hours(hours),
            tone: MetricTone::Normal,
        });
    }

    if let Some(bad) = smart.bad_sectors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-bad-sectors"),
            value: format_u64_grouped(bad),
            tone: if bad > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(errors) = smart.media_errors {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-media-errors"),
            value: format_u64_grouped(errors),
            tone: if errors > 0 {
                MetricTone::Warn
            } else {
                MetricTone::Normal
            },
        });
    }

    if let Some(cycles) = smart.power_cycles {
        metrics.push(SmartMetricCell {
            label: fl!("tab-storage-metric-power-cycles"),
            value: format_u64_grouped(cycles),
            tone: MetricTone::Normal,
        });
    }
}

fn build_throughput_section_model(
    disks: &[DiskIoSnapshot],
    ctx: &TabContext<'_>,
) -> ThroughputSectionModel {
    let size_std = ctx.config.units.size_standard;

    let physical: Vec<&DiskIoSnapshot> = disks
        .iter()
        .filter(|d| d.kind != DiskKind::Virtual)
        .collect();
    let selected: Vec<&DiskIoSnapshot> = if physical.is_empty() {
        disks.iter().collect()
    } else {
        physical
    };

    let mut aggregate_read_bps = 0.0_f64;
    let mut aggregate_write_bps = 0.0_f64;
    let mut rows = Vec::with_capacity(selected.len());

    for (idx, disk) in selected.into_iter().enumerate() {
        let read_bps = sanitize_rate(disk.read_bytes_per_sec);
        let write_bps = sanitize_rate(disk.write_bytes_per_sec);
        aggregate_read_bps += read_bps;
        aggregate_write_bps += write_bps;

        let sparkline_cache_index = (idx < MAX_TAB_STORAGE_SPARKLINES).then_some(idx);

        let (read_series, write_series, _peak_bps) =
            match ctx.ui_state.disk_histories.get(&disk.name) {
                Some(hist) if !hist.is_empty() => SparklineSeries::from_iter_pair_auto_scale(
                    hist.iter().copied(),
                    IO_SPARKLINE_MIN_CEILING_BPS,
                ),
                _ => SparklineSeries::from_iter_pair_auto_scale(
                    std::iter::once((read_bps, write_bps)),
                    IO_SPARKLINE_MIN_CEILING_BPS,
                ),
            };

        let (iops_busy_text, busy_severity) =
            format_iops_and_busy(disk.read_iops, disk.write_iops, disk.busy_percent);
        let has_write_activity = write_series.as_slice().iter().any(|&v| v > 0.0);

        rows.push(DiskThroughputModel {
            name: disk.name.clone(),
            model: disk
                .model
                .as_deref()
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map(|m| truncate_ellipsis(m, MAX_IO_MODEL_CHARS)),
            kind_tag: disk_kind_tag(disk.kind, &disk.name),
            capacity_text: (disk.size_bytes > 0)
                .then(|| format_storage_size_adaptive(disk.size_bytes, size_std)),
            read_bps,
            write_bps,
            read_text: format_disk_rate_labeled(true, read_bps, size_std),
            write_text: format_disk_rate_labeled(false, write_bps, size_std),
            iops_busy_text,
            busy_severity,
            sparkline_cache_index,
            read_series,
            write_series,
            has_write_activity,
        });
    }

    ThroughputSectionModel {
        aggregate_read_bps,
        aggregate_write_bps,
        header_read_text: format_disk_rate_labeled(true, aggregate_read_bps, size_std),
        header_write_text: format_disk_rate_labeled(false, aggregate_write_bps, size_std),
        disks: rows,
    }
}

fn build_mounts_section_model(
    mounts: &[MountSnapshot],
    config: &PulseConfig,
    in_flatpak: bool,
    has_other_storage: bool,
) -> MountsSectionModel {
    let size_std = config.units.size_standard;
    let disk_thresh = config.alerts.disk_usage;

    let mut overall_severity = AlertSeverity::Normal;
    let mut rows = Vec::with_capacity(mounts.len());

    for (idx, mount) in mounts.iter().enumerate() {
        let usage_percent = sanitize_percent(mount.usage_percent);
        let ratio = (usage_percent / 100.0).clamp(0.0, 1.0);
        let severity = disk_thresh.evaluate_high(usage_percent);
        overall_severity = overall_severity.max(severity);

        let device_trimmed = mount.device.trim();
        let fs_trimmed = mount.fs_type.trim();
        let device_fs_text = match (device_trimmed.is_empty(), fs_trimmed.is_empty()) {
            (false, false) => Some(format!(
                "{} · {fs_trimmed}",
                truncate_ellipsis(device_trimmed, MAX_MOUNT_DEVICE_CHARS)
            )),
            (false, true) => Some(truncate_ellipsis(device_trimmed, MAX_MOUNT_DEVICE_CHARS)),
            (true, false) => Some(fs_trimmed.to_owned()),
            (true, true) => None,
        };

        let free_text = (mount.total_bytes > 0).then(|| {
            fl!(
                "tab-storage-mount-free",
                size = format_storage_size_adaptive(mount.available_bytes, size_std)
            )
        });

        rows.push(MountRowModel {
            bar_cache_index: (idx < MAX_TAB_STORAGE_MOUNT_BARS).then_some(idx),
            mount_point: truncate_mount_label(&mount.mount_point, MAX_MOUNT_LABEL_CHARS),
            device_fs_text,
            free_text,
            read_only: mount.read_only,
            usage_percent,
            ratio,
            capacity_text: format_storage_capacity_pair(
                mount.used_bytes,
                mount.total_bytes,
                size_std,
            ),
            percent_text: fmt_percent(Some(usage_percent), 0).to_string(),
            severity,
        });
    }

    // In Flatpak when mounts are hidden/empty, cleanly omit the Mounted Filesystems section
    // so the Flatpak banner + UDisks2 drive diagnostics serve as the clean fallback.
    let show_section = if rows.is_empty() {
        !in_flatpak && has_other_storage
    } else {
        true
    };

    MountsSectionModel {
        show_section,
        overall_severity,
        rows,
    }
}

// ============================================================================
// Health Classification, Thresholds & Hwmon Fallback
// ============================================================================

fn evaluate_smart_badge(smart: &SmartHealthSnapshot) -> SmartBadgeState {
    let has_critical_warning = smart.critical_warnings.iter().any(|w| !w.trim().is_empty());
    let spare_low = smart
        .available_spare_percent
        .is_some_and(|avail| avail <= NVME_AVAIL_SPARE_WARN_PCT);
    let spare_below_thresh = match (smart.available_spare_percent, smart.spare_threshold_percent) {
        (Some(avail), Some(thresh)) if thresh > 0 => avail <= thresh,
        _ => false,
    };

    if smart.healthy == Some(false) || has_critical_warning || spare_low || spare_below_thresh {
        return SmartBadgeState::Critical;
    }

    let has_media_errors = smart.media_errors.is_some_and(|n| n > 0);
    let has_bad_sectors = smart.bad_sectors.is_some_and(|n| n > 0);
    let high_wear = smart
        .percentage_used
        .is_some_and(|pct| pct >= NVME_WEAR_SMART_WARN_PCT);

    if has_media_errors || has_bad_sectors || high_wear {
        return SmartBadgeState::Warn;
    }

    if smart.healthy == Some(true) {
        SmartBadgeState::Ok
    } else {
        SmartBadgeState::Unknown
    }
}

fn evaluate_drive_temp(celsius: f32) -> AlertSeverity {
    if !celsius.is_finite() {
        return AlertSeverity::Normal;
    }
    if celsius >= DRIVE_TEMP_CRIT_C {
        AlertSeverity::Critical
    } else if celsius >= DRIVE_TEMP_WARN_C {
        AlertSeverity::Warn
    } else {
        AlertSeverity::Normal
    }
}

const fn severity_to_tone(severity: AlertSeverity) -> MetricTone {
    match severity {
        AlertSeverity::Normal => MetricTone::Normal,
        AlertSeverity::Warn => MetricTone::Warn,
        AlertSeverity::Critical => MetricTone::Critical,
    }
}

fn compute_storage_threshold_input(
    mounts: &[MountSnapshot],
    smart_sev: AlertSeverity,
    mounts_sev: AlertSeverity,
    config: &PulseConfig,
) -> Option<MetricThresholdInput> {
    if smart_sev != AlertSeverity::Normal && smart_sev >= mounts_sev {
        let synthetic = if smart_sev == AlertSeverity::Critical {
            100.0
        } else {
            90.0
        };
        return Some(MetricThresholdInput::new(synthetic, 85.0, 95.0));
    }

    let max_mount_pct = mounts
        .iter()
        .map(|m| sanitize_percent(m.usage_percent))
        .reduce(f32::max);
    let disk_thresh = config.alerts.disk_usage;
    max_mount_pct.map(|pct| MetricThresholdInput::new(pct, disk_thresh.warn, disk_thresh.critical))
}

fn storage_threshold_override_flags(config: &PulseConfig) -> ThresholdOverrideFlags {
    let merged = config
        .theme
        .module_overrides
        .get(&ModuleId::Storage)
        .map_or_else(
            || config.theme.global_override.clone(),
            |ov| ov.merge_over(&config.theme.global_override),
        );
    ThresholdOverrideFlags {
        stroke: matches!(merged.graph_stroke, Some(ColorSpec::Threshold { .. })),
        text: matches!(merged.primary_text, Some(ColorSpec::Threshold { .. })),
    }
}

fn nvme_controller_name(block_dev: &str) -> Option<&str> {
    let rest = block_dev.strip_prefix("nvme")?;
    let idx = rest
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(rest.len());
    let (ctrl, after_ctrl) = rest.split_at(idx);
    if ctrl.is_empty() {
        return None;
    }
    if after_ctrl.is_empty() || after_ctrl.starts_with('n') {
        Some(&block_dev[..4 + ctrl.len()])
    } else {
        None
    }
}

fn find_hwmon_drive_temp_c(
    hwmon: &HwmonSnapshot,
    block_dev: &str,
    config: &PulseConfig,
) -> Option<f32> {
    let nvme_ctrl = nvme_controller_name(block_dev);

    for chip in &hwmon.chips {
        let chip_matches = if let Some(ctrl) = nvme_ctrl {
            chip.chip_name == "nvme"
                && (chip.device_id == ctrl
                    || chip
                        .device_path
                        .as_deref()
                        .is_some_and(|p| p.split('/').any(|seg| seg == ctrl)))
        } else {
            chip.chip_name == "drivetemp"
                && (chip.device_id == block_dev
                    || chip
                        .device_path
                        .as_deref()
                        .is_some_and(|p| p.split('/').any(|seg| seg == block_dev)))
        };

        if chip_matches && let Some(temp) = pick_chip_drive_temp_c(chip, config) {
            return Some(temp);
        }
    }

    None
}

fn pick_chip_drive_temp_c(chip: &HwmonChip, config: &PulseConfig) -> Option<f32> {
    let mut composite: Option<f32> = None;
    let mut channel_one: Option<f32> = None;
    let mut first_valid: Option<f32> = None;

    for sensor in &chip.sensors {
        if sensor.id.kind != SensorKind::Temperature
            || sensor.fault
            || !sensor.value.is_finite()
            || config.is_sensor_id_hidden(&sensor.id)
        {
            continue;
        }
        if sensor.label.eq_ignore_ascii_case("composite") {
            composite = Some(sensor.value);
            break;
        }
        if sensor.id.channel == 1 && channel_one.is_none() {
            channel_one = Some(sensor.value);
        }
        if first_valid.is_none() {
            first_valid = Some(sensor.value);
        }
    }

    composite.or(channel_one).or(first_valid)
}

// ============================================================================
// Pure Formatting Helpers
// ============================================================================

fn disk_kind_tag(kind: DiskKind, name: &str) -> Option<String> {
    match kind {
        DiskKind::Nvme => Some(fl!("tab-storage-tag-nvme")),
        DiskKind::Ssd => Some(fl!("tab-storage-tag-ssd")),
        DiskKind::Hdd => Some(fl!("tab-storage-tag-hdd")),
        DiskKind::Virtual if name.starts_with("dm-") => Some(fl!("tab-storage-tag-dm")),
        DiskKind::Virtual => Some(fl!("tab-storage-tag-virt")),
        DiskKind::Other => None,
    }
}

fn format_smart_cache_status(ttl_secs: u64, age_secs: Option<u64>) -> String {
    match age_secs {
        None => fl!("tab-storage-smart-cache-ttl", ttl = ttl_secs),
        Some(secs) if secs < 60 => {
            fl!(
                "tab-storage-smart-cache-secs-ago",
                ttl = ttl_secs,
                age = secs
            )
        }
        Some(secs) if secs < 3_600 => {
            let age = secs / 60;
            fl!(
                "tab-storage-smart-cache-mins-ago",
                ttl = ttl_secs,
                age = age
            )
        }
        Some(secs) => {
            let age = secs / 3_600;
            fl!(
                "tab-storage-smart-cache-hours-ago",
                ttl = ttl_secs,
                age = age
            )
        }
    }
}

fn format_u64_grouped(value: u64) -> String {
    let digits = value.to_string();
    let len = digits.len();
    if len <= 3 {
        return digits;
    }

    let mut out = String::with_capacity(len + (len - 1) / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn format_power_on_hours(hours: u64) -> String {
    fl!(
        "tab-storage-power-on-hours",
        hours = format_u64_grouped(hours)
    )
}

/// Formats `NVMe` cumulative host data written cleanly as `TBW` (`>= 1 TB`) or
/// `GiB`/`MiB`/`GB` via `size_standard` below 1 TB.
fn format_data_written(bytes: u64, size_standard: SizeStandard) -> String {
    const ONE_TB_DECIMAL: u64 = 1_000_000_000_000;
    if bytes >= ONE_TB_DECIMAL {
        #[allow(clippy::cast_precision_loss)]
        let tbw = bytes as f64 / 1_000_000_000_000.0;
        if tbw >= 100.0 {
            format!("{tbw:.0} TBW")
        } else {
            format!("{tbw:.1} TBW")
        }
    } else {
        size_standard.format_bytes(bytes, 1)
    }
}

fn format_data_volume(bytes: u64, size_standard: SizeStandard) -> String {
    size_standard.format_bytes(bytes, 1)
}

fn format_storage_size_adaptive(bytes: u64, size_standard: SizeStandard) -> String {
    let base = size_standard.base();
    #[allow(clippy::cast_precision_loss)]
    let mut scaled = bytes as f64;
    let mut idx = 0_usize;
    let max_idx = size_standard.byte_units().len() - 1;
    while scaled >= base && idx < max_idx {
        scaled /= base;
        idx += 1;
    }
    let dec = u8::from(idx > 0 && scaled < 99.95);
    fmt_bytes_compact(bytes, size_standard, dec).to_string()
}

fn format_storage_capacity_pair(
    used_bytes: u64,
    total_bytes: u64,
    size_standard: SizeStandard,
) -> String {
    if total_bytes == 0 {
        return String::from("-- / --");
    }
    format!(
        "{} / {}",
        format_storage_size_adaptive(used_bytes, size_standard),
        format_storage_size_adaptive(total_bytes, size_standard),
    )
}

fn format_disk_rate_labeled(
    is_read: bool,
    bytes_per_sec: f64,
    size_standard: SizeStandard,
) -> String {
    let rate = fmt_storage_rate(' ', bytes_per_sec, size_standard, 1);
    let rate_str = rate.as_str().trim_start();
    if is_read {
        fl!("tab-storage-io-read-rate", rate = rate_str)
    } else {
        fl!("tab-storage-io-write-rate", rate = rate_str)
    }
}

fn format_iops(total_iops: f64) -> Option<String> {
    if !total_iops.is_finite() || total_iops < 1.0 {
        return None;
    }
    if total_iops >= 1_000_000.0 {
        Some(format!("{:.1}M IOPS", total_iops / 1_000_000.0))
    } else if total_iops >= 1_000.0 {
        Some(format!("{:.1}k IOPS", total_iops / 1_000.0))
    } else {
        Some(format!("{total_iops:.0} IOPS"))
    }
}

fn format_iops_and_busy(
    read_iops: f64,
    write_iops: f64,
    busy_percent: Option<f32>,
) -> (Option<String>, AlertSeverity) {
    let total_iops = sanitize_rate(read_iops) + sanitize_rate(write_iops);
    let iops_str = format_iops(total_iops);

    let safe_busy = busy_percent
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 100.0));
    let busy_severity = match safe_busy {
        Some(b) if b >= DISK_BUSY_CRIT_PCT => AlertSeverity::Critical,
        Some(b) if b >= DISK_BUSY_WARN_PCT => AlertSeverity::Warn,
        _ => AlertSeverity::Normal,
    };
    let busy_str = safe_busy.map(|b| {
        let pct = fmt_percent(Some(b), 0);
        fl!("tab-storage-io-busy", percent = pct.as_str())
    });

    let text = match (iops_str, busy_str) {
        (Some(iops), Some(busy)) => Some(format!("{iops} · {busy}")),
        (Some(iops), None) => Some(iops),
        (None, Some(busy)) => Some(busy),
        (None, None) => None,
    };

    (text, busy_severity)
}

fn truncate_mount_label(mount_point: &str, max_chars: usize) -> String {
    if mount_point.chars().count() <= max_chars {
        return mount_point.to_owned();
    }
    if let Some(leaf) = mount_point.rsplit('/').next()
        && !leaf.is_empty()
        && leaf.chars().count() + 2 <= max_chars
    {
        return format!("…/{leaf}");
    }
    truncate_ellipsis(mount_point, max_chars)
}

fn sanitize_rate(bps: f64) -> f64 {
    if bps.is_finite() && bps > 0.0 {
        bps
    } else {
        0.0
    }
}

fn sanitize_percent(pct: f32) -> f32 {
    if pct.is_finite() {
        pct.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use pulse_config::{TempUnit, ThemeContext};
    use pulse_telemetry::{HwmonBusClass, HwmonSensor, SensorId, SystemSnapshot};

    use super::*;
    use crate::views::tabs::TabUiState;

    fn make_nvme_smart(dev: &str) -> SmartHealthSnapshot {
        SmartHealthSnapshot {
            device_name: dev.to_owned(),
            drive_path: format!("/org/freedesktop/UDisks2/drives/{dev}"),
            model: Some(String::from("Samsung SSD 990 PRO 2TB")),
            serial: Some(String::from("S73WNJ0X123456")),
            protocol: SmartProtocol::Nvme,
            healthy: Some(true),
            temperature_celsius: Some(39.0),
            power_on_hours: Some(1_420),
            percentage_used: Some(4),
            available_spare_percent: Some(100),
            spare_threshold_percent: Some(10),
            total_data_read_bytes: Some(18_500_000_000_000),
            total_data_written_bytes: Some(24_500_000_000_000),
            media_errors: Some(0),
            unsafe_shutdowns: Some(3),
            power_cycles: Some(215),
            bad_sectors: None,
            critical_warnings: Vec::new(),
            updated_unix_secs: Some(1_775_000_000),
        }
    }

    fn make_ata_smart(dev: &str) -> SmartHealthSnapshot {
        SmartHealthSnapshot {
            device_name: dev.to_owned(),
            drive_path: format!("/org/freedesktop/UDisks2/drives/{dev}"),
            model: Some(String::from("Crucial MX500 1TB")),
            serial: Some(String::from("2244E6801234")),
            protocol: SmartProtocol::Ata,
            healthy: Some(true),
            temperature_celsius: Some(33.0),
            power_on_hours: Some(12_840),
            percentage_used: None,
            available_spare_percent: None,
            spare_threshold_percent: None,
            total_data_read_bytes: None,
            total_data_written_bytes: None,
            media_errors: None,
            unsafe_shutdowns: None,
            power_cycles: Some(510),
            bad_sectors: Some(0),
            critical_warnings: Vec::new(),
            updated_unix_secs: Some(1_775_000_000),
        }
    }

    fn make_disk(name: &str, kind: DiskKind, read_bps: f64, write_bps: f64) -> DiskIoSnapshot {
        DiskIoSnapshot {
            name: name.to_owned(),
            model: Some(format!("Model {name}")),
            kind,
            size_bytes: 2 * 1024_u64.pow(4),
            read_bytes_per_sec: read_bps,
            write_bytes_per_sec: write_bps,
            read_iops: 820.0,
            write_iops: 640.0,
            io_in_progress: 2,
            busy_percent: Some(28.0),
            total_bytes_read: 500_000_000_000,
            total_bytes_written: 250_000_000_000,
        }
    }

    fn make_mount(
        device: &str,
        mount_point: &str,
        fs_type: &str,
        usage_percent: f32,
        read_only: bool,
    ) -> MountSnapshot {
        let total = 1024_u64.pow(4); // 1 TiB
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let used = (total as f64 * (f64::from(usage_percent) / 100.0)).round() as u64;
        MountSnapshot {
            device: device.to_owned(),
            mount_point: mount_point.to_owned(),
            fs_type: fs_type.to_owned(),
            total_bytes: total,
            used_bytes: used,
            available_bytes: total.saturating_sub(used),
            usage_percent,
            read_only,
        }
    }

    fn make_ctx<'a>(
        config: &'a PulseConfig,
        snapshot: &'a SystemSnapshot,
        ui_state: &'a TabUiState,
        in_flatpak: bool,
    ) -> TabContext<'a> {
        TabContext::new(
            config,
            snapshot,
            &[],
            &[],
            ThemeContext::cosmic_dark(),
            ui_state,
            false,
            in_flatpak,
        )
    }

    #[test]
    fn nvme_smart_card_formats_all_metrics_ttl_age_and_refresh_state() {
        let mut config = PulseConfig {
            smart_cache_secs: 60,
            ..PulseConfig::default()
        };
        config.units.temp = TempUnit::Celsius;
        config.units.size_standard = SizeStandard::Iec;

        let mut snap = SystemSnapshot::default();
        snap.storage.smart.push(make_nvme_smart("nvme0n1"));
        snap.storage.disks.push(make_disk(
            "nvme0n1",
            DiskKind::Nvme,
            128.0 * 1024.0 * 1024.0,
            0.0,
        ));

        let mut ui = TabUiState::new();
        {
            let ctx = make_ctx(&config, &snap, &ui, false);
            let model = build_storage_tab_model(&ctx, Some(12));

            assert_eq!(model.smart.cache_status_text, "60s cached · 12s ago");
            assert_eq!(model.smart.refresh_label, "Refresh");
            assert!(!model.smart.refresh_disabled);
            assert_eq!(model.smart.drives.len(), 1);

            let drive = &model.smart.drives[0];
            assert_eq!(drive.title, "nvme0n1");
            assert_eq!(drive.protocol_tag.as_deref(), Some("NVMe"));
            assert_eq!(drive.badge, SmartBadgeState::Ok);
            assert_eq!(drive.badge.label(), "SMART OK");
            assert!(
                drive
                    .subtitle
                    .as_deref()
                    .is_some_and(|s| s.contains("Samsung SSD 990 PRO 2TB") && s.contains("2.0TiB"))
            );

            let find_val = |label: &str| {
                drive
                    .metrics
                    .iter()
                    .find(|m| m.label == label)
                    .map(|m| m.value.as_str())
            };
            assert_eq!(find_val("Temp"), Some("39°C"));
            assert_eq!(find_val("Wear"), Some("4%"));
            assert_eq!(find_val("Avail. Spare"), Some("100%"));
            assert_eq!(find_val("Data Written"), Some("24.5 TBW"));
            assert_eq!(find_val("Power-On"), Some("1,420 h"));
            assert_eq!(find_val("Media Errors"), Some("0"));
            assert!(find_val("Bad Sectors").is_none());

            // Construct actual widget tree to ensure zero rendering panics.
            drop(view(&ctx));
        }

        // Verify Fahrenheit conversion and Refreshing… disabled button state.
        config.units.temp = TempUnit::Fahrenheit;
        ui.smart_refreshing = true;
        let ctx_f = make_ctx(&config, &snap, &ui, false);
        let model_f = build_storage_tab_model(&ctx_f, None);
        assert_eq!(model_f.smart.cache_status_text, "60s cached");
        assert_eq!(model_f.smart.refresh_label, "Refreshing…");
        assert!(model_f.smart.refresh_disabled);
        let temp_f = model_f.smart.drives[0]
            .metrics
            .iter()
            .find(|m| m.label == "Temp")
            .map(|m| m.value.as_str());
        assert_eq!(temp_f, Some("102°F"));
        drop(view(&ctx_f));
    }

    #[test]
    fn sata_ata_only_drive_omits_nvme_fields_cleanly() {
        let config = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        snap.storage.smart.push(make_ata_smart("sda"));

        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &ui, false);
        let model = build_storage_tab_model(&ctx, Some(5));

        assert_eq!(model.smart.drives.len(), 1);
        let drive = &model.smart.drives[0];
        assert_eq!(drive.title, "sda");
        assert_eq!(drive.protocol_tag.as_deref(), Some("ATA"));
        assert_eq!(drive.badge, SmartBadgeState::Ok);

        let labels: Vec<&str> = drive.metrics.iter().map(|m| m.label.as_str()).collect();
        assert!(labels.contains(&"Temp"));
        assert!(labels.contains(&"Power-On"));
        assert!(labels.contains(&"Bad Sectors"));
        assert!(labels.contains(&"Power Cycles"));
        // NVMe-only fields must never appear on SATA/ATA drives.
        assert!(!labels.contains(&"Wear"));
        assert!(!labels.contains(&"Avail. Spare"));
        assert!(!labels.contains(&"Data Written"));
        assert!(!labels.contains(&"Data Read"));
        assert!(!labels.contains(&"Media Errors"));
        assert!(!labels.contains(&"Unsafe Off"));

        let poh = drive
            .metrics
            .iter()
            .find(|m| m.label == "Power-On")
            .map(|m| m.value.as_str());
        assert_eq!(poh, Some("12,840 h"));

        let _el = view(&ctx);
    }

    #[test]
    fn smart_warn_flags_every_health_degradation_condition() {
        // 1. healthy == Some(false)
        let mut s_fail = make_nvme_smart("nvme0n1");
        s_fail.healthy = Some(false);
        assert_eq!(evaluate_smart_badge(&s_fail), SmartBadgeState::Critical);
        assert_eq!(evaluate_smart_badge(&s_fail).label(), "SMART WARN");

        // 2. non-empty critical_warnings
        let mut s_crit = make_nvme_smart("nvme0n1");
        s_crit.critical_warnings = vec![String::from("spare_below_threshold")];
        assert_eq!(evaluate_smart_badge(&s_crit), SmartBadgeState::Critical);
        assert_eq!(evaluate_smart_badge(&s_crit).label(), "SMART WARN");

        // 3. non-zero media_errors
        let mut s_media = make_nvme_smart("nvme0n1");
        s_media.media_errors = Some(2);
        assert_eq!(evaluate_smart_badge(&s_media), SmartBadgeState::Warn);
        assert_eq!(evaluate_smart_badge(&s_media).label(), "SMART WARN");

        // 4. percentage_used >= 90 (89 stays OK)
        let mut s_wear = make_nvme_smart("nvme0n1");
        s_wear.percentage_used = Some(89);
        assert_eq!(evaluate_smart_badge(&s_wear), SmartBadgeState::Ok);
        s_wear.percentage_used = Some(90);
        assert_eq!(evaluate_smart_badge(&s_wear), SmartBadgeState::Warn);
        assert_eq!(evaluate_smart_badge(&s_wear).label(), "SMART WARN");

        // 5. avail_spare <= 10 (even when spare_threshold_percent is None)
        let mut s_spare = make_nvme_smart("nvme0n1");
        s_spare.spare_threshold_percent = None;
        s_spare.available_spare_percent = Some(11);
        assert_eq!(evaluate_smart_badge(&s_spare), SmartBadgeState::Ok);
        s_spare.available_spare_percent = Some(10);
        assert_eq!(evaluate_smart_badge(&s_spare), SmartBadgeState::Critical);
        assert_eq!(evaluate_smart_badge(&s_spare).label(), "SMART WARN");

        // 6. ATA bad sectors > 0
        let mut s_ata = make_ata_smart("sda");
        s_ata.bad_sectors = Some(4);
        assert_eq!(evaluate_smart_badge(&s_ata), SmartBadgeState::Warn);
        assert_eq!(evaluate_smart_badge(&s_ata).label(), "SMART WARN");

        // Verify full render in WARN/Critical state with critical warning line & metric tones.
        let config = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        snap.storage.smart.push(s_crit);
        snap.storage.smart.push(s_ata);
        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &ui, false);
        let model = build_storage_tab_model(&ctx, Some(30));

        assert_eq!(model.smart.overall_severity, AlertSeverity::Critical);
        assert_eq!(
            model.smart.drives[0].warnings_text.as_deref(),
            Some("spare_below_threshold")
        );
        let bad_cell = model.smart.drives[1]
            .metrics
            .iter()
            .find(|m| m.label == "Bad Sectors")
            .expect("ATA bad sectors cell");
        assert_eq!(bad_cell.value, "4");
        assert_eq!(bad_cell.tone, MetricTone::Warn);

        let _el = view(&ctx);
    }

    #[test]
    fn smart_drive_falls_back_to_hwmon_temperature_when_udisks_temp_missing() {
        let config = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        let mut nvme = make_nvme_smart("nvme0n1");
        nvme.temperature_celsius = None;
        snap.storage.smart.push(nvme);
        snap.hwmon.chips.push(HwmonChip {
            hwmon_dir: String::from("hwmon3"),
            chip_name: String::from("nvme"),
            device_id: String::from("nvme0"),
            device_path: Some(String::from("/sys/class/nvme/nvme0")),
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![HwmonSensor {
                id: SensorId {
                    chip_name: String::from("nvme"),
                    device_id: String::from("nvme0"),
                    kind: SensorKind::Temperature,
                    channel: 1,
                },
                label: String::from("Composite"),
                value: 63.0,
                min: None,
                max: Some(82.0),
                crit: Some(85.0),
                fault: false,
            }],
        });

        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &ui, false);
        let model = build_storage_tab_model(&ctx, None);

        let temp_cell = model.smart.drives[0]
            .metrics
            .iter()
            .find(|m| m.label == "Temp")
            .expect("hwmon fallback temp");
        assert_eq!(temp_cell.value, "63°C");
        assert_eq!(temp_cell.tone, MetricTone::Warn);
        assert_eq!(model.smart.overall_severity, AlertSeverity::Warn);
    }

    #[test]
    fn per_device_throughput_sparklines_and_overflow_beyond_eight_disks() {
        let config = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        let mut ui = TabUiState::new();

        // Add 10 physical block devices + 1 virtual dm-0 (dm-0 filtered when physical exist).
        for i in 0..10_u32 {
            let name = format!("nvme{i}n1");
            let read_bps = f64::from(i + 1) * 10.0 * 1024.0 * 1024.0;
            let write_bps = f64::from(i + 1) * 5.0 * 1024.0 * 1024.0;
            let kind = match i % 3 {
                0 => DiskKind::Nvme,
                1 => DiskKind::Ssd,
                _ => DiskKind::Hdd,
            };
            snap.storage
                .disks
                .push(make_disk(&name, kind, read_bps, write_bps));

            let mut hist = VecDeque::new();
            hist.push_back((read_bps * 0.5, write_bps * 0.25));
            hist.push_back((read_bps, write_bps));
            ui.disk_histories.insert(name, hist);
        }
        snap.storage
            .disks
            .push(make_disk("dm-0", DiskKind::Virtual, 1024.0, 1024.0));

        let ctx = make_ctx(&config, &snap, &ui, false);
        let model = build_storage_tab_model(&ctx, None);

        // Virtual dm-0 is excluded because physical disks are present.
        assert_eq!(model.throughput.disks.len(), 10);
        assert_eq!(model.throughput.disks[0].kind_tag.as_deref(), Some("NVMe"));
        assert_eq!(model.throughput.disks[1].kind_tag.as_deref(), Some("SSD"));
        assert_eq!(model.throughput.disks[2].kind_tag.as_deref(), Some("HDD"));
        assert_eq!(model.throughput.disks[0].read_text, "R: 10.0 MiB/s");
        assert_eq!(model.throughput.disks[0].write_text, "W: 5.0 MiB/s");
        assert_eq!(
            model.throughput.disks[0].iops_busy_text.as_deref(),
            Some("1.5k IOPS · 28% busy")
        );
        assert_eq!(model.throughput.disks[0].read_series.len(), 2);
        assert_eq!(model.throughput.disks[0].write_series.len(), 2);
        assert!((model.throughput.disks[0].read_series.as_slice()[1] - 1.0).abs() < 1e-4);
        assert!((model.throughput.disks[0].write_series.as_slice()[1] - 0.5).abs() < 1e-4);

        // First 8 devices claim dedicated sparkline caches; devices 9 & 10 gracefully omit canvas.
        for (idx, disk) in model
            .throughput
            .disks
            .iter()
            .enumerate()
            .take(MAX_TAB_STORAGE_SPARKLINES)
        {
            assert_eq!(disk.sparkline_cache_index, Some(idx));
        }
        assert_eq!(model.throughput.disks[8].sparkline_cache_index, None);
        assert_eq!(model.throughput.disks[9].sparkline_cache_index, None);

        // Rendering > 8 disks must never index out of bounds on storage_device_sparklines.
        assert!(model.throughput.disks[0].has_write_activity);
        drop(view(&ctx));
    }

    #[test]
    fn virtual_only_vm_disks_display_when_no_physical_disks_exist() {
        let config = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        snap.storage.disks.push(make_disk(
            "vda",
            DiskKind::Virtual,
            2.0 * 1024.0 * 1024.0,
            0.0,
        ));
        snap.storage
            .disks
            .push(make_disk("dm-0", DiskKind::Virtual, 0.0, 0.0));

        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &ui, false);
        let model = build_storage_tab_model(&ctx, None);

        assert_eq!(model.throughput.disks.len(), 2);
        assert_eq!(model.throughput.disks[0].kind_tag.as_deref(), Some("Virt"));
        assert!(!model.throughput.disks[0].has_write_activity);
        assert_eq!(model.throughput.disks[1].kind_tag.as_deref(), Some("DM"));
        drop(view(&ctx));
    }

    #[test]
    fn mounted_filesystems_highlight_disk_usage_severity_ro_and_overflow() {
        let mut config = PulseConfig::default();
        config.alerts.disk_usage.warn = 80.0;
        config.alerts.disk_usage.critical = 95.0;
        config.units.size_standard = SizeStandard::Iec;

        let mut snap = SystemSnapshot::default();
        snap.storage
            .mounts
            .push(make_mount("/dev/nvme0n1p3", "/", "ext4", 54.0, false));
        snap.storage.mounts.push(make_mount(
            "/dev/nvme1n1p1",
            "/mnt/games",
            "btrfs",
            86.0,
            false,
        ));
        snap.storage.mounts.push(make_mount(
            "/dev/sda1",
            "/run/media/fernando/ArchiveBackup",
            "ext4",
            97.0,
            true,
        ));
        // Push 11 additional mounts (total 14 > MAX_TAB_STORAGE_MOUNT_BARS = 12).
        for idx in 0..11_usize {
            snap.storage.mounts.push(make_mount(
                &format!("/dev/sdb{}", idx + 1),
                &format!("/mnt/vol{idx}"),
                "xfs",
                30.0,
                false,
            ));
        }

        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &ui, false);
        let model = build_storage_tab_model(&ctx, None);

        assert!(model.mounts.show_section);
        assert_eq!(model.mounts.overall_severity, AlertSeverity::Critical);
        assert_eq!(model.mounts.rows.len(), 14);

        assert_eq!(model.mounts.rows[0].severity, AlertSeverity::Normal);
        assert_eq!(model.mounts.rows[0].percent_text, "54%");
        assert!(!model.mounts.rows[0].read_only);
        assert_eq!(
            model.mounts.rows[0].device_fs_text.as_deref(),
            Some("/dev/nvme0n1p3 · ext4")
        );

        assert_eq!(model.mounts.rows[1].severity, AlertSeverity::Warn);
        assert_eq!(model.mounts.rows[2].severity, AlertSeverity::Critical);
        assert!(model.mounts.rows[2].read_only);
        assert_eq!(model.mounts.rows[2].mount_point, "…/ArchiveBackup");

        for (idx, row) in model
            .mounts
            .rows
            .iter()
            .enumerate()
            .take(MAX_TAB_STORAGE_MOUNT_BARS)
        {
            assert_eq!(row.bar_cache_index, Some(idx));
        }
        assert_eq!(model.mounts.rows[12].bar_cache_index, None);
        assert_eq!(model.mounts.rows[13].bar_cache_index, None);

        // Rendering 14 mounts (> 12 bar caches) must construct cleanly with zero panics.
        let _el = view(&ctx);
    }

    #[test]
    fn flatpak_sandbox_shows_banner_and_cleanly_falls_back_to_udisks_drives() {
        let config = PulseConfig::default();
        let mut snap = SystemSnapshot::default();
        snap.storage.smart.push(make_nvme_smart("nvme0n1"));
        snap.storage
            .disks
            .push(make_disk("nvme0n1", DiskKind::Nvme, 0.0, 0.0));
        // Typical Flatpak sandbox: mounts list is empty after filtering container-internal binds.
        assert_eq!(snap.storage.mounts.len(), 0);

        let ui = TabUiState::new();
        {
            let ctx = make_ctx(&config, &snap, &ui, true);
            let model = build_storage_tab_model(&ctx, Some(8));

            assert!(model.show_flatpak_banner);
            assert!(!model.mounts.show_section);
            assert!(!model.show_empty_devices_card);
            assert_eq!(model.smart.drives.len(), 1);
            assert_eq!(model.throughput.disks.len(), 1);

            drop(view(&ctx));
        }

        // If the Flatpak user explicitly exposed a host mount, show BOTH banner and mounts.
        snap.storage.mounts.push(make_mount(
            "/dev/nvme0n1p3",
            "/mnt/data",
            "ext4",
            40.0,
            false,
        ));
        let ctx_exposed = make_ctx(&config, &snap, &ui, true);
        let model_exposed = build_storage_tab_model(&ctx_exposed, Some(8));
        assert!(model_exposed.show_flatpak_banner);
        assert!(model_exposed.mounts.show_section);
        assert_eq!(model_exposed.mounts.rows.len(), 1);

        drop(view(&ctx_exposed));
    }

    #[test]
    fn empty_storage_state_renders_cleanly_native_and_flatpak() {
        let config = PulseConfig::default();
        let snap = SystemSnapshot::default();
        let ui = TabUiState::new();

        // Native empty state: SMART card (with Refresh + fallback) + No Storage Devices card.
        let ctx_native = make_ctx(&config, &snap, &ui, false);
        let model_native = build_storage_tab_model(&ctx_native, None);
        assert!(!model_native.show_flatpak_banner);
        assert_eq!(model_native.smart.drives.len(), 0);
        assert_eq!(
            model_native.smart.empty_message,
            "UDisks2 SMART telemetry unavailable or awaiting first scan"
        );
        assert!(!model_native.smart.refresh_disabled);
        assert_eq!(model_native.throughput.disks.len(), 0);
        assert!(!model_native.mounts.show_section);
        assert!(model_native.show_empty_devices_card);
        let _el_native = view(&ctx_native);

        // Flatpak empty state: Flatpak banner + SMART card with Refresh button, no broken mount error.
        let ctx_fp = make_ctx(&config, &snap, &ui, true);
        let model_fp = build_storage_tab_model(&ctx_fp, None);
        assert!(model_fp.show_flatpak_banner);
        assert!(!model_fp.mounts.show_section);
        assert!(!model_fp.show_empty_devices_card);
        let _el_fp = view(&ctx_fp);
    }

    #[test]
    fn formatting_helpers_handle_tbw_gib_grouping_ttl_and_non_finite_values() {
        assert_eq!(format_smart_cache_status(60, None), "60s cached");
        assert_eq!(
            format_smart_cache_status(60, Some(0)),
            "60s cached · 0s ago"
        );
        assert_eq!(
            format_smart_cache_status(60, Some(12)),
            "60s cached · 12s ago"
        );
        assert_eq!(
            format_smart_cache_status(120, Some(185)),
            "120s cached · 3m ago"
        );
        assert_eq!(
            format_smart_cache_status(3600, Some(7200)),
            "3600s cached · 2h ago"
        );

        assert_eq!(format_u64_grouped(0), "0");
        assert_eq!(format_u64_grouped(999), "999");
        assert_eq!(format_u64_grouped(1_420), "1,420");
        assert_eq!(format_u64_grouped(1_234_567), "1,234,567");
        assert_eq!(format_power_on_hours(1_420), "1,420 h");

        assert_eq!(format_data_written(0, SizeStandard::Iec), "0 B");
        assert_eq!(
            format_data_written(420 * 1024_u64.pow(3), SizeStandard::Iec),
            "420.0 GiB"
        );
        assert_eq!(
            format_data_written(420 * 1_000_u64.pow(3), SizeStandard::Si),
            "420.0 GB"
        );
        assert_eq!(
            format_data_written(1_500_000_000_000, SizeStandard::Iec),
            "1.5 TBW"
        );
        assert_eq!(
            format_data_written(142_300_000_000_000, SizeStandard::Iec),
            "142 TBW"
        );

        assert_eq!(format_iops(0.2), None);
        assert_eq!(format_iops(f64::NAN), None);
        assert_eq!(format_iops(420.0).as_deref(), Some("420 IOPS"));
        assert_eq!(format_iops(1_460.0).as_deref(), Some("1.5k IOPS"));
        assert_eq!(format_iops(1_260_000.0).as_deref(), Some("1.3M IOPS"));

        assert!((sanitize_rate(f64::NAN) - 0.0).abs() < f64::EPSILON);
        assert!((sanitize_rate(-10.0) - 0.0).abs() < f64::EPSILON);
        assert!((sanitize_percent(f32::INFINITY) - 0.0).abs() < f32::EPSILON);
        assert!((sanitize_percent(150.0) - 100.0).abs() < f32::EPSILON);
    }
}

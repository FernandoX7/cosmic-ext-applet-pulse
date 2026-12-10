// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card (Full Width): Disk I/O rates, compact 60s R/W sparkline,
//! per-mount capacity bars correlated with block devices & `UDisks2` SMART health,
//! and a graceful Flatpak sandbox fallback displaying `UDisks2` drives.

use std::collections::HashSet;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, MetricThresholdInput, ModuleId, PresetSwatch, PulseConfig,
    ResolvedModuleColors, Rgba8, SizeStandard, TabId, WCAG_AA, auto_adjust_contrast,
};
use pulse_telemetry::{
    DiskIoSnapshot, DiskKind, HistoryPoint, HwmonSnapshot, MountSnapshot, SensorKind,
    SmartHealthSnapshot, SmartProtocol,
};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_bytes_compact, fmt_percent, fmt_storage_rate, fmt_temp};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    AreaSparklineConfig, MAX_OVERVIEW_MOUNT_BARS, SparklineSeries, ThinProgressBarConfig,
    area_sparkline, thin_progress_bar,
};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, muted_caption, rgba8_to_color, status_badge,
};

/// Drive temperature warning threshold in degrees Celsius (typical SSD/NVMe warm limit).
const DRIVE_TEMP_WARN_C: f32 = 60.0;

/// Drive temperature critical threshold in degrees Celsius (near thermal throttle).
const DRIVE_TEMP_CRIT_C: f32 = 75.0;

/// `NVMe` percentage-used wear level where wear text shifts to warning styling.
const NVME_WEAR_TEXT_WARN_PCT: u8 = 80;

/// `NVMe` percentage-used wear level that escalates SMART status to `SMART WARN`.
const NVME_WEAR_SMART_WARN_PCT: u8 = 90;

/// `NVMe` percentage-used wear level where wear text shifts to critical styling.
const NVME_WEAR_CRIT_PCT: u8 = 95;

/// Minimum auto-scale ceiling for the 60s storage I/O sparkline (`512 KiB/s`) so tiny
/// idle metadata flushes do not pin the graph to full height.
const IO_SPARKLINE_MIN_CEILING_BPS: f64 = 512.0 * 1024.0;

/// Compact height (logical px) for the optional 60s dual-series R/W sparkline.
const IO_SPARKLINE_HEIGHT_PX: f32 = 22.0;

/// Height (logical px) for per-mount capacity progress bars.
const MOUNT_BAR_HEIGHT_PX: f32 = 4.5;

/// Maximum unmatched `UDisks2` SMART drive rows shown below mount bars (e.g. behind `/dev/mapper/*`).
const MAX_UNMATCHED_SMART_ROWS: usize = 2;

/// Maximum mount label length in characters before clean UTF-8 ellipsis truncation.
const MAX_MOUNT_LABEL_CHARS: usize = 20;

/// Maximum drive model length in characters before clean UTF-8 ellipsis truncation.
const MAX_DRIVE_MODEL_CHARS: usize = 24;

/// Concise 1-line note shown in Flatpak when container-internal bind mounts are filtered out.
fn flatpak_sandbox_note() -> String {
    fl!("overview-storage-flatpak-sandbox-note")
}

/// Concise 1-line note shown on non-Flatpak hosts when mounts are empty while drives exist.
fn mounts_unavailable_note() -> String {
    fl!("overview-storage-mounts-unavailable-note")
}

/// Unprivileged SMART health badge classification for a storage drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SmartBadgeState {
    /// Drive passed SMART health checks with zero warnings, errors, or high wear.
    Ok,
    /// Drive reported media errors, bad sectors, or high `NVMe` endurance wear (`>= 90%`).
    Warn,
    /// Drive reported failing health, critical warning flags, or depleted spare capacity.
    Critical,
}

impl SmartBadgeState {
    fn label(self) -> String {
        match self {
            Self::Ok => fl!("overview-storage-smart-ok"),
            Self::Warn | Self::Critical => fl!("overview-storage-smart-warn"),
        }
    }

    const fn severity(self) -> AlertSeverity {
        match self {
            Self::Ok => AlertSeverity::Normal,
            Self::Warn => AlertSeverity::Warn,
            Self::Critical => AlertSeverity::Critical,
        }
    }
}

/// Resolved presentation model for one mounted filesystem row (`storage_mount_bars[cache_index]`).
#[derive(Debug, Clone, PartialEq)]
struct MountRowModel {
    cache_index: usize,
    mount_point: String,
    raw_mount_point: String,
    device_tag: Option<String>,
    correlated_block_device: Option<String>,
    read_only: bool,
    usage_percent: f32,
    ratio: f32,
    capacity_text: String,
    percent_text: String,
    capacity_severity: AlertSeverity,
    smart_badge: Option<SmartBadgeState>,
    temp_c: Option<f32>,
    temp_text: Option<String>,
    temp_severity: AlertSeverity,
    wear_percent: Option<u8>,
    wear_text: Option<String>,
    read_bps: Option<f64>,
    write_bps: Option<f64>,
    io_text: Option<String>,
    show_drive_details: bool,
}

/// Resolved presentation model for a `UDisks2` SMART / block drive row (used in Flatpak
/// fallback mode and for unmatched SMART drives such as multi-drive `/dev/mapper/*` hosts).
#[derive(Debug, Clone, PartialEq)]
struct DriveRowModel {
    device_name: String,
    model: Option<String>,
    kind_tag: Option<&'static str>,
    size_text: Option<String>,
    smart_badge: Option<SmartBadgeState>,
    temp_c: Option<f32>,
    temp_text: Option<String>,
    temp_severity: AlertSeverity,
    wear_percent: Option<u8>,
    wear_text: Option<String>,
    read_bps: Option<f64>,
    write_bps: Option<f64>,
    io_text: Option<String>,
}

/// Primary content section of the Overview Storage Bento card.
#[derive(Debug, Clone, PartialEq)]
enum StorageCardBody {
    /// Standard mounted filesystem view with up to `MAX_OVERVIEW_MOUNT_BARS` capacity bars.
    Mounts {
        rows: Vec<MountRowModel>,
        unmatched_smart_drives: Vec<DriveRowModel>,
        hidden_mount_count: usize,
    },
    /// Graceful `UDisks2` block/SMART drive view when `mounts` is empty (e.g. Flatpak sandbox).
    UdisksFallback {
        drives: Vec<DriveRowModel>,
        sandbox_note: String,
    },
    /// No mounted filesystems, block devices, or `UDisks2` drives reported.
    Empty {
        message: String,
        sandbox_note: Option<String>,
    },
}

/// Complete, pure, unit-testable view model for the Overview Storage Bento card.
#[derive(Debug, Clone, PartialEq)]
struct StorageCardModel {
    aggregate_read_bps: f64,
    aggregate_write_bps: f64,
    header_read_text: String,
    header_write_text: String,
    overall_severity: AlertSeverity,
    threshold_input: Option<MetricThresholdInput>,
    colors: ResolvedModuleColors,
    icon_uses_threshold_spec: bool,
    stroke_uses_threshold_spec: bool,
    text_uses_threshold_spec: bool,
    ok_color: Rgba8,
    write_spark_color: Rgba8,
    sparkline_read: Option<SparklineSeries>,
    sparkline_write: Option<SparklineSeries>,
    body: StorageCardBody,
    a11y_name: String,
    a11y_description: String,
}

/// Renders the full-width Row 3 Overview Storage Bento card (`416 px` card / `396 px` inner).
///
/// Clicking the card emits [`Message::SelectTab`] for [`TabId::Storage`].
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let model = build_storage_card_model(ctx, crate::sandbox::is_flatpak());
    render_storage_card(ctx, &model)
}

fn render_storage_card<'a>(
    ctx: &OverviewContext<'a>,
    model: &StorageCardModel,
) -> Element<'a, Message> {
    let card_accent_border = match model.overall_severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(model.colors.warn),
        AlertSeverity::Critical => Some(model.colors.critical),
    };
    let content = build_storage_card_column(ctx, model);

    bento_card_button_with_accent(
        content,
        model.a11y_name.clone(),
        model.a11y_description.clone(),
        card_accent_border,
        Message::SelectTab(TabId::Storage),
    )
    .into()
}

fn render_header_io<'a>(model: &StorageCardModel) -> Element<'a, Message> {
    let colors = model.colors;
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(mono_text(
            model.header_read_text.clone(),
            11.0,
            if model.aggregate_read_bps > 0.0 {
                colors.primary_text
            } else {
                colors.secondary_text
            },
        ))
        .push(mono_text(
            model.header_write_text.clone(),
            11.0,
            if model.aggregate_write_bps > 0.0 {
                colors.primary_text
            } else {
                colors.secondary_text
            },
        ))
        .into()
}

fn build_storage_card_column<'a>(
    ctx: &OverviewContext<'a>,
    model: &StorageCardModel,
) -> Element<'a, Message> {
    let colors = model.colors;
    let header_icon_color = if model.icon_uses_threshold_spec {
        colors.icon
    } else {
        severity_color(model.overall_severity, colors, colors.icon)
    };

    let mut content = widget::column::with_capacity(8)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Storage,
            header_icon_color,
            fl!("overview-storage-title"),
            Some(render_header_io(model)),
        ));

    if let Some(read_series) = model.sparkline_read {
        let mut spark_cfg = AreaSparklineConfig::from_module_colors(colors);
        spark_cfg.stroke_width = 1.4;
        spark_cfg.show_midline = false;
        spark_cfg.highlight_latest_dot = false;
        spark_cfg.secondary = model
            .sparkline_write
            .map(|write_series| (write_series, model.write_spark_color));
        content = content.push(area_sparkline(
            &read_series,
            &spark_cfg,
            &ctx.caches.storage_io_sparkline,
            Length::Fill,
            IO_SPARKLINE_HEIGHT_PX,
        ));
    }

    match &model.body {
        StorageCardBody::Mounts {
            rows,
            unmatched_smart_drives,
            hidden_mount_count,
        } => {
            for row in rows {
                content = content.push(render_mount_row(ctx, model, row));
            }
            for drive in unmatched_smart_drives {
                content = content.push(render_drive_row(drive, colors, model.ok_color));
            }
            if *hidden_mount_count > 0 {
                let count = *hidden_mount_count;
                content = content.push(muted_caption(
                    fl!("overview-storage-more-mounts", count = count),
                    colors.secondary_text,
                ));
            }
        }
        StorageCardBody::UdisksFallback {
            drives,
            sandbox_note,
        } => {
            for drive in drives {
                content = content.push(render_drive_row(drive, colors, model.ok_color));
            }
            content = content.push(muted_caption(sandbox_note.clone(), colors.secondary_text));
        }
        StorageCardBody::Empty {
            message,
            sandbox_note,
        } => {
            content = content.push(muted_caption(message.clone(), colors.secondary_text));
            if let Some(note) = sandbox_note {
                content = content.push(muted_caption(note.clone(), colors.secondary_text));
            }
        }
    }

    content.into()
}

fn render_mount_row<'a>(
    ctx: &OverviewContext<'a>,
    model: &StorageCardModel,
    row: &MountRowModel,
) -> Element<'a, Message> {
    let colors = model.colors;
    let pct_color = if model.text_uses_threshold_spec {
        let row_metric = MetricThresholdInput::new(
            row.usage_percent,
            ctx.config.alerts.disk_usage.warn,
            ctx.config.alerts.disk_usage.critical,
        );
        ctx.module_colors(ModuleId::Storage, Some(row_metric))
            .primary_text
    } else {
        severity_color(row.capacity_severity, colors, colors.primary_text)
    };
    let bar_fill = if model.stroke_uses_threshold_spec {
        let row_metric = MetricThresholdInput::new(
            row.usage_percent,
            ctx.config.alerts.disk_usage.warn,
            ctx.config.alerts.disk_usage.critical,
        );
        ctx.module_colors(ModuleId::Storage, Some(row_metric))
            .graph_stroke
    } else {
        severity_color(row.capacity_severity, colors, colors.graph_stroke)
    };

    let mut top_row = widget::row::with_capacity(6)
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

    if let Some(ref tag) = row.device_tag {
        top_row = top_row.push(mono_text(tag.clone(), 10.0, colors.secondary_text));
    }
    if row.read_only {
        top_row = top_row.push(mono_text(
            fl!("overview-storage-read-only-badge"),
            9.5,
            colors.secondary_text,
        ));
    }

    top_row = top_row
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            row.capacity_text.clone(),
            10.5,
            colors.secondary_text,
        ))
        .push(mono_text(row.percent_text.clone(), 11.0, pct_color));

    let bar = thin_progress_bar(
        ThinProgressBarConfig::simple(row.ratio, bar_fill, colors.secondary_text),
        &ctx.caches.storage_mount_bars[row.cache_index],
        Length::Fill,
        MOUNT_BAR_HEIGHT_PX,
    );

    let has_meta = row.show_drive_details
        && (row.smart_badge.is_some()
            || row.temp_text.is_some()
            || row.wear_text.is_some()
            || row.io_text.is_some());

    let mut col = widget::column::with_capacity(if has_meta { 3 } else { 2 })
        .spacing(3)
        .width(Length::Fill)
        .push(top_row)
        .push(bar);

    if has_meta {
        col = col.push(render_drive_meta_strip(
            row.smart_badge,
            row.temp_text.as_deref(),
            row.temp_severity,
            row.wear_percent,
            row.wear_text.as_deref(),
            row.io_text.as_deref(),
            colors,
            model.ok_color,
        ));
    }

    col.into()
}

fn render_drive_row<'a>(
    drive: &DriveRowModel,
    colors: ResolvedModuleColors,
    ok_color: Rgba8,
) -> Element<'a, Message> {
    let mut header_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(drive.device_name.clone())
                .font(font::semibold())
                .size(11.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        );

    if let Some(ref model) = drive.model {
        header_row = header_row.push(
            widget::text::caption(model.clone())
                .size(10.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary_text))),
        );
    }

    header_row = header_row.push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref size_text) = drive.size_text {
        header_row = header_row.push(mono_text(size_text.clone(), 10.5, colors.secondary_text));
    }
    if let Some(kind) = drive.kind_tag {
        header_row = header_row.push(mono_text(kind, 10.0, colors.secondary_text));
    }

    let has_meta = drive.smart_badge.is_some()
        || drive.temp_text.is_some()
        || drive.wear_text.is_some()
        || drive.io_text.is_some();

    let mut col = widget::column::with_capacity(if has_meta { 2 } else { 1 })
        .spacing(3)
        .width(Length::Fill)
        .push(header_row);

    if has_meta {
        col = col.push(render_drive_meta_strip(
            drive.smart_badge,
            drive.temp_text.as_deref(),
            drive.temp_severity,
            drive.wear_percent,
            drive.wear_text.as_deref(),
            drive.io_text.as_deref(),
            colors,
            ok_color,
        ));
    }

    col.into()
}

#[allow(clippy::too_many_arguments)]
fn render_drive_meta_strip<'a>(
    smart_badge: Option<SmartBadgeState>,
    temp_text: Option<&str>,
    temp_severity: AlertSeverity,
    wear_percent: Option<u8>,
    wear_text: Option<&str>,
    io_text: Option<&str>,
    colors: ResolvedModuleColors,
    ok_color: Rgba8,
) -> Element<'a, Message> {
    let mut strip = widget::row::with_capacity(6)
        .align_y(Alignment::Center)
        .spacing(5)
        .width(Length::Fill);

    if let Some(badge) = smart_badge {
        let badge_color = match badge {
            SmartBadgeState::Ok => ok_color,
            SmartBadgeState::Warn => colors.warn,
            SmartBadgeState::Critical => colors.critical,
        };
        strip = strip.push(status_badge(badge.label(), badge_color));
    }

    if let Some(temp) = temp_text {
        let temp_color = severity_color(temp_severity, colors, colors.secondary_text);
        strip = strip.push(mono_text(temp, 10.5, temp_color));
    }

    if let Some(wear) = wear_text {
        let wear_color = match wear_percent {
            Some(pct) if pct >= NVME_WEAR_CRIT_PCT => colors.critical,
            Some(pct) if pct >= NVME_WEAR_TEXT_WARN_PCT => colors.warn,
            _ => colors.secondary_text,
        };
        strip = strip.push(mono_text(wear, 10.5, wear_color));
    }

    strip = strip.push(widget::space::horizontal().width(Length::Fill));

    if let Some(io) = io_text {
        strip = strip.push(mono_text(io, 10.5, colors.secondary_text));
    }

    strip.into()
}

fn mono_text<'a>(text: impl Into<String>, size: f32, color: Rgba8) -> Element<'a, Message> {
    widget::text::caption(text.into())
        .size(size)
        .font(font::mono())
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)))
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

// ============================================================================
// Pure View-Model Construction & Hardware/SMART Correlation
// ============================================================================

fn build_storage_card_model(ctx: &OverviewContext<'_>, in_flatpak: bool) -> StorageCardModel {
    let storage = &ctx.snapshot.storage;
    let hwmon = &ctx.snapshot.hwmon;
    let config = ctx.config;
    let size_std = config.units.size_standard;

    let (aggregate_read_bps, aggregate_write_bps) =
        storage
            .disks
            .iter()
            .fold((0.0_f64, 0.0_f64), |(read_acc, write_acc), disk| {
                (
                    read_acc + sanitize_rate(disk.read_bytes_per_sec),
                    write_acc + sanitize_rate(disk.write_bytes_per_sec),
                )
            });

    let header_read_text = fmt_storage_rate('↓', aggregate_read_bps, size_std, 1).to_string();
    let header_write_text = fmt_storage_rate('↑', aggregate_write_bps, size_std, 1).to_string();

    let (overall_severity, threshold_input) = evaluate_storage_thresholds(ctx);
    let colors = ctx.module_colors(ModuleId::Storage, threshold_input);
    let (icon_uses_threshold_spec, stroke_uses_threshold_spec, text_uses_threshold_spec) =
        storage_threshold_override_flags(config);
    let ok_color = resolve_guarded_swatch(ctx, PresetSwatch::Ok, colors);
    let write_spark_color = resolve_guarded_swatch(ctx, PresetSwatch::Accent, colors);

    let (sparkline_read, sparkline_write) = build_io_sparkline_series(ctx.history_60s);

    let body = if storage.mounts.is_empty() {
        let fallback_drives = build_fallback_drives(&storage.disks, &storage.smart, hwmon, config);
        if fallback_drives.is_empty() {
            StorageCardBody::Empty {
                message: if in_flatpak {
                    fl!("overview-storage-empty-flatpak")
                } else {
                    fl!("overview-storage-empty")
                },
                sandbox_note: in_flatpak.then(flatpak_sandbox_note),
            }
        } else {
            StorageCardBody::UdisksFallback {
                drives: fallback_drives,
                sandbox_note: if in_flatpak {
                    flatpak_sandbox_note()
                } else {
                    mounts_unavailable_note()
                },
            }
        }
    } else {
        build_mounts_body(
            &storage.mounts,
            &storage.disks,
            &storage.smart,
            hwmon,
            config,
        )
    };

    let a11y_description = build_a11y_description(
        &header_read_text,
        &header_write_text,
        overall_severity,
        &body,
    );

    StorageCardModel {
        aggregate_read_bps,
        aggregate_write_bps,
        header_read_text,
        header_write_text,
        overall_severity,
        threshold_input,
        colors,
        icon_uses_threshold_spec,
        stroke_uses_threshold_spec,
        text_uses_threshold_spec,
        ok_color,
        write_spark_color,
        sparkline_read,
        sparkline_write,
        body,
        a11y_name: fl!("overview-storage-a11y-name"),
        a11y_description,
    }
}

fn storage_threshold_override_flags(config: &PulseConfig) -> (bool, bool, bool) {
    let merged = config
        .theme
        .module_overrides
        .get(&ModuleId::Storage)
        .map_or_else(
            || config.theme.global_override.clone(),
            |ov| ov.merge_over(&config.theme.global_override),
        );
    (
        matches!(merged.icon, Some(ColorSpec::Threshold { .. })),
        matches!(merged.graph_stroke, Some(ColorSpec::Threshold { .. })),
        matches!(merged.primary_text, Some(ColorSpec::Threshold { .. })),
    )
}

fn resolve_guarded_swatch(
    ctx: &OverviewContext<'_>,
    swatch: PresetSwatch,
    colors: ResolvedModuleColors,
) -> Rgba8 {
    let raw = ctx.resolver.palette().swatch(swatch);
    if !ctx.config.theme.contrast_guard_enabled {
        return raw;
    }
    let effective_bg = colors
        .pill_bg
        .alpha_blend_over(ctx.resolver.theme().bg_base);
    let min_ratio = f64::from(ctx.config.theme.effective_min_contrast_ratio()).min(WCAG_AA);
    auto_adjust_contrast(raw, effective_bg, min_ratio)
}

fn build_mounts_body(
    mounts: &[MountSnapshot],
    disks: &[DiskIoSnapshot],
    smart_list: &[SmartHealthSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> StorageCardBody {
    let mut seen_detail_keys: HashSet<String> = HashSet::new();
    let mut claimed_smart_indices: HashSet<usize> = HashSet::new();
    let mut rows = Vec::with_capacity(mounts.len().min(MAX_OVERVIEW_MOUNT_BARS));

    for (idx, mount) in mounts.iter().take(MAX_OVERVIEW_MOUNT_BARS).enumerate() {
        let corr = correlate_mount(mount, disks, smart_list, hwmon, config);

        if let Some(smart_idx) = corr.smart_index {
            claimed_smart_indices.insert(smart_idx);
        }

        let detail_key = corr
            .smart_index
            .map(|i| format!("smart:{i}"))
            .or_else(|| corr.block_device.as_ref().map(|b| format!("dev:{b}")));

        let show_drive_details = match detail_key {
            Some(key) => seen_detail_keys.insert(key),
            None => false,
        };

        let usage_percent = sanitize_percent(mount.usage_percent);
        let ratio = (usage_percent / 100.0).clamp(0.0, 1.0);
        let capacity_severity = config.alerts.disk_usage.evaluate_high(usage_percent);

        let smart_snap = corr.smart_index.and_then(|i| smart_list.get(i));
        let smart_badge = smart_snap.and_then(evaluate_smart_badge);
        let temp_severity = corr
            .temp_c
            .map_or(AlertSeverity::Normal, evaluate_drive_temp);
        let temp_text = corr
            .temp_c
            .map(|c| fmt_temp(Some(c), config.units.temp, 0).to_string());
        let wear_percent = smart_snap.and_then(|s| s.percentage_used);
        let wear_text = wear_percent.map(|pct| fl!("overview-storage-wear", percent = pct));

        let (read_bps, write_bps, io_text) = match corr.disk {
            Some(disk) => {
                let r = sanitize_rate(disk.read_bytes_per_sec);
                let w = sanitize_rate(disk.write_bytes_per_sec);
                (
                    Some(r),
                    Some(w),
                    Some(format_inline_io(r, w, config.units.size_standard)),
                )
            }
            None => (None, None, None),
        };

        rows.push(MountRowModel {
            cache_index: idx,
            mount_point: truncate_mount_label(&mount.mount_point, MAX_MOUNT_LABEL_CHARS),
            raw_mount_point: mount.mount_point.clone(),
            device_tag: corr.display_device_tag,
            correlated_block_device: corr.block_device,
            read_only: mount.read_only,
            usage_percent,
            ratio,
            capacity_text: fmt_storage_capacity_pair(
                mount.used_bytes,
                mount.total_bytes,
                config.units.size_standard,
            ),
            percent_text: fmt_percent(Some(usage_percent), 0).to_string(),
            capacity_severity,
            smart_badge,
            temp_c: corr.temp_c,
            temp_text,
            temp_severity,
            wear_percent,
            wear_text,
            read_bps,
            write_bps,
            io_text,
            show_drive_details,
        });
    }

    // Surface SMART drives not represented by any displayed mount (e.g. multi-drive
    // `/dev/mapper/*` encryption or unmounted secondary SSDs), prioritizing warnings first.
    let mut unmatched_candidates: Vec<(AlertSeverity, usize)> = smart_list
        .iter()
        .enumerate()
        .filter(|(idx, _)| !claimed_smart_indices.contains(idx))
        .map(|(idx, s)| {
            let sev =
                evaluate_smart_badge(s).map_or(AlertSeverity::Normal, SmartBadgeState::severity);
            (sev, idx)
        })
        .collect();
    unmatched_candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    let unmatched_smart_drives: Vec<DriveRowModel> = unmatched_candidates
        .into_iter()
        .take(MAX_UNMATCHED_SMART_ROWS)
        .filter_map(|(_, idx)| smart_list.get(idx))
        .map(|smart| build_drive_row_from_smart(smart, disks, hwmon, config))
        .collect();

    let hidden_mount_count = mounts.len().saturating_sub(MAX_OVERVIEW_MOUNT_BARS);

    StorageCardBody::Mounts {
        rows,
        unmatched_smart_drives,
        hidden_mount_count,
    }
}

fn build_fallback_drives(
    disks: &[DiskIoSnapshot],
    smart_list: &[SmartHealthSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> Vec<DriveRowModel> {
    let mut drives = Vec::with_capacity(MAX_OVERVIEW_MOUNT_BARS);
    let mut seen_disk_names: HashSet<String> = HashSet::new();

    for smart in smart_list {
        if drives.len() >= MAX_OVERVIEW_MOUNT_BARS {
            break;
        }
        if !smart.device_name.is_empty() {
            seen_disk_names.insert(smart.device_name.clone());
        }
        drives.push(build_drive_row_from_smart(smart, disks, hwmon, config));
    }

    // Include remaining physical block devices without SMART entries.
    for disk in disks {
        if drives.len() >= MAX_OVERVIEW_MOUNT_BARS {
            break;
        }
        if disk.kind == DiskKind::Virtual || seen_disk_names.contains(&disk.name) {
            continue;
        }
        seen_disk_names.insert(disk.name.clone());
        drives.push(build_drive_row_from_disk(disk, hwmon, config));
    }

    // If only virtual block devices exist (e.g. VM/container without SMART), show them too.
    if drives.is_empty() {
        for disk in disks.iter().take(MAX_OVERVIEW_MOUNT_BARS) {
            drives.push(build_drive_row_from_disk(disk, hwmon, config));
        }
    }

    drives
}

fn build_drive_row_from_smart(
    smart: &SmartHealthSnapshot,
    disks: &[DiskIoSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> DriveRowModel {
    let disk = (!smart.device_name.is_empty())
        .then(|| disks.iter().find(|d| d.name == smart.device_name))
        .flatten();

    let temp_c = smart
        .temperature_celsius
        .filter(|t| t.is_finite())
        .or_else(|| {
            (!smart.device_name.is_empty())
                .then(|| find_hwmon_drive_temp_c(hwmon, &smart.device_name, config))
                .flatten()
        });

    let display_name = if !smart.device_name.is_empty() {
        smart.device_name.clone()
    } else if let Some(ref model) = smart.model {
        truncate_chars(model, MAX_DRIVE_MODEL_CHARS)
    } else {
        smart
            .drive_path
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .map_or_else(
                || fl!("overview-storage-fallback-drive"),
                |s| truncate_chars(s, 18),
            )
    };

    let model = if smart.device_name.is_empty() {
        None
    } else {
        smart
            .model
            .as_deref()
            .or_else(|| disk.and_then(|d| d.model.as_deref()))
            .map(|m| truncate_chars(m.trim(), MAX_DRIVE_MODEL_CHARS))
            .filter(|m| !m.is_empty())
    };

    let kind_tag = match smart.protocol {
        SmartProtocol::Nvme => Some("NVMe"),
        SmartProtocol::Ata => disk.map_or(Some("ATA"), |d| disk_kind_tag(d.kind)),
        SmartProtocol::Unknown => disk.and_then(|d| disk_kind_tag(d.kind)),
    };

    let size_text = disk
        .filter(|d| d.size_bytes > 0)
        .map(|d| fmt_storage_size_adaptive(d.size_bytes, config.units.size_standard));

    let (read_bps, write_bps, io_text) = match disk {
        Some(d) => {
            let r = sanitize_rate(d.read_bytes_per_sec);
            let w = sanitize_rate(d.write_bytes_per_sec);
            (
                Some(r),
                Some(w),
                Some(format_inline_io(r, w, config.units.size_standard)),
            )
        }
        None => (None, None, None),
    };

    let temp_severity = temp_c.map_or(AlertSeverity::Normal, evaluate_drive_temp);

    DriveRowModel {
        device_name: display_name,
        model,
        kind_tag,
        size_text,
        smart_badge: evaluate_smart_badge(smart),
        temp_c,
        temp_text: temp_c.map(|c| fmt_temp(Some(c), config.units.temp, 0).to_string()),
        temp_severity,
        wear_percent: smart.percentage_used,
        wear_text: smart
            .percentage_used
            .map(|pct| fl!("overview-storage-wear", percent = pct)),
        read_bps,
        write_bps,
        io_text,
    }
}

fn build_drive_row_from_disk(
    disk: &DiskIoSnapshot,
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> DriveRowModel {
    let temp_c = find_hwmon_drive_temp_c(hwmon, &disk.name, config);
    let temp_severity = temp_c.map_or(AlertSeverity::Normal, evaluate_drive_temp);
    let r = sanitize_rate(disk.read_bytes_per_sec);
    let w = sanitize_rate(disk.write_bytes_per_sec);

    DriveRowModel {
        device_name: disk.name.clone(),
        model: disk
            .model
            .as_deref()
            .map(|m| truncate_chars(m.trim(), MAX_DRIVE_MODEL_CHARS))
            .filter(|m| !m.is_empty()),
        kind_tag: disk_kind_tag(disk.kind),
        size_text: (disk.size_bytes > 0)
            .then(|| fmt_storage_size_adaptive(disk.size_bytes, config.units.size_standard)),
        smart_badge: None,
        temp_c,
        temp_text: temp_c.map(|c| fmt_temp(Some(c), config.units.temp, 0).to_string()),
        temp_severity,
        wear_percent: None,
        wear_text: None,
        read_bps: Some(r),
        write_bps: Some(w),
        io_text: Some(format_inline_io(r, w, config.units.size_standard)),
    }
}

const fn disk_kind_tag(kind: DiskKind) -> Option<&'static str> {
    match kind {
        DiskKind::Nvme => Some("NVMe"),
        DiskKind::Ssd => Some("SSD"),
        DiskKind::Hdd => Some("HDD"),
        DiskKind::Virtual => Some("DM"),
        DiskKind::Other => None,
    }
}

/// Correlated block device, `UDisks2` SMART entry, and drive temperature for a mount.
#[derive(Debug)]
struct MountCorrelation<'a> {
    block_device: Option<String>,
    display_device_tag: Option<String>,
    disk: Option<&'a DiskIoSnapshot>,
    smart_index: Option<usize>,
    temp_c: Option<f32>,
}

fn correlate_mount<'a>(
    mount: &MountSnapshot,
    disks: &'a [DiskIoSnapshot],
    smart_list: &[SmartHealthSnapshot],
    hwmon: &HwmonSnapshot,
    config: &PulseConfig,
) -> MountCorrelation<'a> {
    let direct_block = extract_whole_block_device(&mount.device);
    let mapper_vol = extract_mapper_volume_name(&mount.device);

    let physical_disk_count = disks.iter().filter(|d| d.kind != DiskKind::Virtual).count();
    let dm_disks: Vec<&DiskIoSnapshot> =
        disks.iter().filter(|d| d.name.starts_with("dm-")).collect();

    let (block_device, disk, smart_index) = if let Some(block_name) = direct_block {
        let matched_disk = disks.iter().find(|d| d.name == block_name);
        let direct_smart = smart_list
            .iter()
            .position(|s| !s.device_name.is_empty() && s.device_name == block_name);

        // `/dev/dm-0` never owns SMART directly; attach the sole physical SMART drive only
        // when unambiguous (single SMART drive and at most one physical disk on the host).
        let matched_smart = direct_smart.or_else(|| {
            if block_name.starts_with("dm-") && smart_list.len() == 1 && physical_disk_count <= 1 {
                Some(0)
            } else {
                None
            }
        });

        (Some(block_name), matched_disk, matched_smart)
    } else if mapper_vol.is_some() {
        // Logical LVM/LUKS `/dev/mapper/*` without embedded physical partition name:
        // only associate an unambiguous single `dm-*` I/O device and unambiguous sole physical SMART drive.
        let matched_dm = (dm_disks.len() == 1).then(|| dm_disks[0]);
        let matched_smart = (smart_list.len() == 1 && physical_disk_count <= 1).then_some(0);
        let inferred_block = matched_dm.map(|d| d.name.clone()).or_else(|| {
            matched_smart.and_then(|i| {
                let name = &smart_list[i].device_name;
                (!name.is_empty()).then(|| name.clone())
            })
        });
        (inferred_block, matched_dm, matched_smart)
    } else {
        (None, None, None)
    };

    let smart_temp = smart_index
        .and_then(|i| smart_list.get(i))
        .and_then(|s| s.temperature_celsius)
        .filter(|t| t.is_finite());

    let hwmon_lookup_dev = smart_index
        .and_then(|i| smart_list.get(i))
        .map(|s| s.device_name.as_str())
        .filter(|s| !s.is_empty())
        .or(block_device.as_deref());

    let temp_c = smart_temp
        .or_else(|| hwmon_lookup_dev.and_then(|dev| find_hwmon_drive_temp_c(hwmon, dev, config)));

    let display_device_tag = match (mapper_vol, block_device.as_deref()) {
        (Some(_), Some(blk)) if !blk.starts_with("dm-") => Some(blk.to_owned()),
        (Some(vol), _) => Some(truncate_chars(vol, 14)),
        (None, Some(blk)) => Some(blk.to_owned()),
        (None, None) => None,
    };

    MountCorrelation {
        block_device,
        display_device_tag,
        disk,
        smart_index,
        temp_c,
    }
}

/// Normalizes a Linux mount backing device path (e.g. `"/dev/nvme0n1p3"`, `"/dev/sda1"`,
/// `"/dev/mmcblk0p2"`, `"/dev/mapper/nvme0n1p3_crypt"`) into its whole block device name
/// (`"nvme0n1"`, `"sda"`, `"mmcblk0"`).
///
/// Returns `None` for non-block network/virtual sources and logical `/dev/mapper/*` names
/// that do not unmistakably embed a physical partition device (such as `/dev/mapper/data-root`).
fn extract_whole_block_device(device: &str) -> Option<String> {
    let trimmed = device.trim();
    if trimmed.is_empty() || trimmed == "none" || trimmed.contains(':') || trimmed.starts_with("//")
    {
        return None;
    }

    if let Some(mapper_name) = trimmed.strip_prefix("/dev/mapper/") {
        return extract_block_from_mapper_name(mapper_name);
    }

    // Do not guess through `/dev/disk/by-*` symlinks during pure view rendering.
    if trimmed.starts_with("/dev/disk/") {
        return None;
    }

    let raw_name = trimmed.strip_prefix("/dev/").unwrap_or(trimmed);
    if raw_name.is_empty() || raw_name.contains('/') {
        return None;
    }

    normalize_direct_block_name(raw_name)
}

/// Returns the logical volume name for `/dev/mapper/<name>`, if applicable.
fn extract_mapper_volume_name(device: &str) -> Option<&str> {
    let rest = device.trim().strip_prefix("/dev/mapper/")?;
    (!rest.is_empty() && !rest.contains('/')).then_some(rest)
}

/// Extracts an unambiguous physical block device from common `crypttab` mapper conventions
/// such as `nvme0n1p3_crypt`, `luks-nvme1n1p2`, `sda2_crypt`, or `mmcblk0p2_crypt`.
///
/// Strictly avoids false matches on arbitrary LVM/LUKS names like `data-root` or `sdk-data`.
fn extract_block_from_mapper_name(mapper_name: &str) -> Option<String> {
    let candidate = mapper_name
        .strip_suffix("_crypt")
        .or_else(|| mapper_name.strip_suffix("-crypt"))
        .or_else(|| mapper_name.strip_prefix("luks-"))
        .or_else(|| mapper_name.strip_prefix("luks_"))?;

    if candidate.is_empty() {
        return None;
    }

    // Require NVMe / MMC format OR a `sd`/`vd`/`xvd`/`hd` name with an explicit partition digit
    // so logical names like `sdk_crypt` or `vdata_crypt` never masquerade as physical disks.
    if candidate.starts_with("nvme") || candidate.starts_with("mmcblk") {
        return normalize_direct_block_name(candidate);
    }

    for prefix in ["xvd", "dasd", "sd", "vd", "hd"] {
        if let Some(rest) = candidate.strip_prefix(prefix) {
            let letter_end = rest
                .bytes()
                .position(|b| !b.is_ascii_lowercase())
                .unwrap_or(rest.len());
            let (letters, digits) = rest.split_at(letter_end);
            if !letters.is_empty() && letters.len() <= 2 && is_non_empty_digits(digits) {
                return Some(format!("{prefix}{letters}"));
            }
        }
    }

    None
}

fn normalize_direct_block_name(name: &str) -> Option<String> {
    if name.starts_with("loop")
        || name.starts_with("ram")
        || name.starts_with("zram")
        || name.starts_with("nbd")
    {
        return None;
    }

    // NVMe namespaces: `nvme<ctrl>n<ns>[p<part>]` -> `nvme<ctrl>n<ns>`.
    if let Some(rest) = name.strip_prefix("nvme") {
        let (ctrl, after_ctrl) = split_leading_digits(rest);
        if ctrl.is_empty() {
            return None;
        }
        let after_n = after_ctrl.strip_prefix('n')?;
        let (ns, tail) = split_leading_digits(after_n);
        if ns.is_empty() {
            return None;
        }
        if tail.is_empty() || tail.strip_prefix('p').is_some_and(is_non_empty_digits) {
            return Some(format!("nvme{ctrl}n{ns}"));
        }
        return None;
    }

    // MMC / SD cards: `mmcblk<N>[p<part>]` -> `mmcblk<N>`.
    if let Some(rest) = name.strip_prefix("mmcblk") {
        let (idx, tail) = split_leading_digits(rest);
        if idx.is_empty() {
            return None;
        }
        if tail.is_empty() || tail.strip_prefix('p').is_some_and(is_non_empty_digits) {
            return Some(format!("mmcblk{idx}"));
        }
        return None;
    }

    // Numeric-base block devices with optional `p<part>` suffix (`dm-0`, `md0`, `bcache0`, `pmem0`, `rbd0`, `sr0`).
    for prefix in ["dm-", "md", "bcache", "pmem", "rbd", "sr"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            let (num, tail) = split_leading_digits(rest);
            if num.is_empty() {
                return None;
            }
            if tail.is_empty() || tail.strip_prefix('p').is_some_and(is_non_empty_digits) {
                return Some(format!("{prefix}{num}"));
            }
            return None;
        }
    }

    // Letter-addressed block devices (`sda1`, `sdaa2`, `vda2`, `xvda1`, `hda3`, `dasda1`).
    for prefix in ["xvd", "dasd", "sd", "vd", "hd"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            let letter_end = rest
                .bytes()
                .position(|b| !b.is_ascii_lowercase())
                .unwrap_or(rest.len());
            let (letters, digits) = rest.split_at(letter_end);
            if !letters.is_empty() && (digits.is_empty() || is_non_empty_digits(digits)) {
                return Some(format!("{prefix}{letters}"));
            }
            return None;
        }
    }

    None
}

/// Extracts the `NVMe` controller identifier (e.g. `"nvme0"` from `"nvme0n1"`) for matching
/// Linux `hwmon` `nvme` chips.
fn nvme_controller_name(block_dev: &str) -> Option<&str> {
    let rest = block_dev.strip_prefix("nvme")?;
    let (ctrl, after_ctrl) = split_leading_digits(rest);
    if ctrl.is_empty() {
        return None;
    }
    if after_ctrl.is_empty() || after_ctrl.starts_with('n') {
        Some(&block_dev[..4 + ctrl.len()])
    } else {
        None
    }
}

/// Looks up a drive's live temperature from Linux `hwmon` (`nvme` or `drivetemp` chips)
/// as a fallback when `UDisks2` SMART has not yet populated a temperature reading.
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
                        .is_some_and(|p| path_contains_segment(p, ctrl)))
        } else {
            chip.chip_name == "drivetemp"
                && (chip.device_id == block_dev
                    || chip
                        .device_path
                        .as_deref()
                        .is_some_and(|p| path_contains_segment(p, block_dev)))
        };

        if !chip_matches {
            continue;
        }

        if let Some(temp) = pick_chip_drive_temp_c(chip, config) {
            return Some(temp);
        }
    }

    None
}

/// Selects the representative drive temperature from a single `nvme` or `drivetemp`
/// `hwmon` chip (preferring `"Composite"`, then channel 1, then first valid non-fault sensor).
fn pick_chip_drive_temp_c(chip: &pulse_telemetry::HwmonChip, config: &PulseConfig) -> Option<f32> {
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

fn path_contains_segment(path: &str, segment: &str) -> bool {
    path.split('/').any(|part| part == segment)
}

fn evaluate_smart_badge(smart: &SmartHealthSnapshot) -> Option<SmartBadgeState> {
    let spare_depleted = match (smart.available_spare_percent, smart.spare_threshold_percent) {
        (Some(avail), Some(thresh)) if thresh > 0 => avail <= thresh,
        _ => false,
    };

    if smart.healthy == Some(false) || !smart.critical_warnings.is_empty() || spare_depleted {
        return Some(SmartBadgeState::Critical);
    }

    let has_media_errors = smart.media_errors.is_some_and(|n| n > 0);
    let has_bad_sectors = smart.bad_sectors.is_some_and(|n| n > 0);
    let high_wear = smart
        .percentage_used
        .is_some_and(|pct| pct >= NVME_WEAR_SMART_WARN_PCT);

    if has_media_errors || has_bad_sectors || high_wear {
        return Some(SmartBadgeState::Warn);
    }

    (smart.healthy == Some(true)).then_some(SmartBadgeState::Ok)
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

/// Evaluates combined storage severity across mount capacity %, SMART health warnings,
/// and drive temperatures (SMART + matching `NVMe`/`drivetemp` hwmon), returning both
/// the highest [`AlertSeverity`] and the driving [`MetricThresholdInput`] for `module_colors`.
fn evaluate_storage_thresholds(
    ctx: &OverviewContext<'_>,
) -> (AlertSeverity, Option<MetricThresholdInput>) {
    let storage = &ctx.snapshot.storage;
    let hwmon = &ctx.snapshot.hwmon;
    let disk_thresh = ctx.config.alerts.disk_usage;

    let max_mount_pct = storage
        .mounts
        .iter()
        .map(|m| sanitize_percent(m.usage_percent))
        .reduce(f32::max);
    let capacity_sev =
        max_mount_pct.map_or(AlertSeverity::Normal, |pct| disk_thresh.evaluate_high(pct));

    let smart_sev = storage
        .smart
        .iter()
        .filter_map(evaluate_smart_badge)
        .map(SmartBadgeState::severity)
        .max()
        .unwrap_or(AlertSeverity::Normal);

    let max_smart_temp = storage
        .smart
        .iter()
        .filter_map(|s| s.temperature_celsius)
        .filter(|t| t.is_finite())
        .reduce(f32::max);

    let max_hwmon_drive_temp = hwmon
        .chips
        .iter()
        .filter(|c| c.chip_name == "nvme" || c.chip_name == "drivetemp")
        .filter_map(|c| pick_chip_drive_temp_c(c, ctx.config))
        .reduce(f32::max);

    let max_drive_temp = match (max_smart_temp, max_hwmon_drive_temp) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let temp_sev = max_drive_temp.map_or(AlertSeverity::Normal, evaluate_drive_temp);

    let overall = capacity_sev.max(smart_sev).max(temp_sev);

    let metric_input = if smart_sev != AlertSeverity::Normal
        && smart_sev >= capacity_sev
        && smart_sev >= temp_sev
    {
        let synthetic = if smart_sev == AlertSeverity::Critical {
            100.0
        } else {
            90.0
        };
        Some(MetricThresholdInput::new(synthetic, 85.0, 95.0))
    } else if temp_sev != AlertSeverity::Normal && temp_sev >= capacity_sev {
        max_drive_temp.map(|t| MetricThresholdInput::new(t, DRIVE_TEMP_WARN_C, DRIVE_TEMP_CRIT_C))
    } else {
        max_mount_pct
            .map(|pct| MetricThresholdInput::new(pct, disk_thresh.warn, disk_thresh.critical))
    };

    (overall, metric_input)
}

/// Builds shared-scale 60s disk read (primary) and write (secondary) sparkline series.
fn build_io_sparkline_series(
    history_60s: &[HistoryPoint],
) -> (Option<SparklineSeries>, Option<SparklineSeries>) {
    if history_60s.is_empty() {
        return (None, None);
    }

    let mut ceiling = IO_SPARKLINE_MIN_CEILING_BPS;
    let mut has_write = false;
    for pt in history_60s {
        let r = sanitize_rate(pt.disk_read_bytes_per_sec);
        let w = sanitize_rate(pt.disk_write_bytes_per_sec);
        if r > ceiling {
            ceiling = r;
        }
        if w > ceiling {
            ceiling = w;
        }
        if w > 0.0 {
            has_write = true;
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    let ceiling_f32 = ceiling as f32;
    let read_series = SparklineSeries::from_iter_normalized(
        history_60s.iter().map(|pt| {
            #[allow(clippy::cast_possible_truncation)]
            {
                sanitize_rate(pt.disk_read_bytes_per_sec) as f32
            }
        }),
        ceiling_f32,
    );

    let write_series = has_write.then(|| {
        SparklineSeries::from_iter_normalized(
            history_60s.iter().map(|pt| {
                #[allow(clippy::cast_possible_truncation)]
                {
                    sanitize_rate(pt.disk_write_bytes_per_sec) as f32
                }
            }),
            ceiling_f32,
        )
    });

    (Some(read_series), write_series)
}

fn build_a11y_description(
    read_text: &str,
    write_text: &str,
    severity: AlertSeverity,
    body: &StorageCardBody,
) -> String {
    let status_note = match severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(fl!("overview-storage-a11y-warn")),
        AlertSeverity::Critical => Some(fl!("overview-storage-a11y-critical")),
    };

    let mut parts = Vec::with_capacity(5);
    match body {
        StorageCardBody::Mounts {
            rows,
            hidden_mount_count,
            ..
        } => {
            parts.push(fl!(
                "overview-storage-a11y-io",
                read = read_text,
                write = write_text
            ));
            let total_mounts = rows.len() + *hidden_mount_count;
            if let Some(top) = rows
                .iter()
                .max_by(|a, b| a.usage_percent.total_cmp(&b.usage_percent))
            {
                parts.push(fl!(
                    "overview-storage-a11y-mounts-peak",
                    count = total_mounts,
                    percent = top.percent_text.as_str(),
                    mount = top.raw_mount_point.as_str()
                ));
            }
            if let Some(note) = status_note {
                parts.push(note);
            }
        }
        StorageCardBody::UdisksFallback {
            drives,
            sandbox_note,
        } => {
            parts.push(fl!(
                "overview-storage-a11y-io",
                read = read_text,
                write = write_text
            ));
            parts.push(fl!(
                "overview-storage-a11y-udisks-drives",
                count = drives.len()
            ));
            parts.push(fl!(
                "overview-storage-a11y-note",
                note = sandbox_note.as_str()
            ));
            if let Some(note) = status_note {
                parts.push(note);
            }
        }
        StorageCardBody::Empty {
            message,
            sandbox_note,
        } => {
            parts.push(fl!("overview-storage-a11y-note", note = message.as_str()));
            if let Some(note) = sandbox_note {
                parts.push(fl!("overview-storage-a11y-note", note = note.as_str()));
            }
        }
    }
    parts.push(fl!("overview-storage-a11y-open-tab"));
    parts.join(" ")
}

// ============================================================================
// Formatting & String Helpers
// ============================================================================

fn format_inline_io(read_bps: f64, write_bps: f64, size_standard: SizeStandard) -> String {
    format!(
        "{} {}",
        fmt_storage_rate('↓', read_bps, size_standard, 1),
        fmt_storage_rate('↑', write_bps, size_standard, 1),
    )
}

fn fmt_storage_size_adaptive(bytes: u64, size_standard: SizeStandard) -> String {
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

fn fmt_storage_capacity_pair(
    used_bytes: u64,
    total_bytes: u64,
    size_standard: SizeStandard,
) -> String {
    if total_bytes == 0 {
        return String::from("-- / --");
    }
    format!(
        "{} / {}",
        fmt_storage_size_adaptive(used_bytes, size_standard),
        fmt_storage_size_adaptive(total_bytes, size_standard),
    )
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
    truncate_chars(mount_point, max_chars)
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let count = input.chars().count();
    if count <= max_chars {
        return input.to_owned();
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = input.chars().take(keep).collect();
    out.push('…');
    out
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

fn is_non_empty_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn split_leading_digits(s: &str) -> (&str, &str) {
    let idx = s
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(s.len());
    s.split_at(idx)
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use pulse_config::{TempUnit, ThemeContext};
    use pulse_telemetry::{HwmonBusClass, HwmonChip, HwmonSensor, SensorId, SystemSnapshot};

    use super::*;
    use crate::widgets::charts::OverviewChartCaches;

    fn make_disk(name: &str, kind: DiskKind, read_bps: f64, write_bps: f64) -> DiskIoSnapshot {
        DiskIoSnapshot {
            name: name.to_owned(),
            model: Some(format!("Test {name} Drive")),
            kind,
            size_bytes: 2_000_000_000_000,
            read_bytes_per_sec: read_bps,
            write_bytes_per_sec: write_bps,
            ..Default::default()
        }
    }

    fn make_mount(device: &str, mount_point: &str, used_gib: u64, total_gib: u64) -> MountSnapshot {
        let gib = 1024_u64.pow(3);
        let used = used_gib * gib;
        let total = total_gib * gib;
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let usage_percent = if total > 0 {
            ((used as f64 / total as f64) * 100.0) as f32
        } else {
            0.0
        };
        MountSnapshot {
            device: device.to_owned(),
            mount_point: mount_point.to_owned(),
            fs_type: String::from("ext4"),
            total_bytes: total,
            used_bytes: used,
            available_bytes: total.saturating_sub(used),
            usage_percent,
            read_only: false,
        }
    }

    fn make_nvme_smart(
        device_name: &str,
        healthy: Option<bool>,
        temp_c: Option<f32>,
        wear: Option<u8>,
    ) -> SmartHealthSnapshot {
        SmartHealthSnapshot {
            device_name: device_name.to_owned(),
            drive_path: format!("/org/freedesktop/UDisks2/drives/{device_name}"),
            model: Some(String::from("Samsung SSD 990 PRO 2TB")),
            protocol: SmartProtocol::Nvme,
            healthy,
            temperature_celsius: temp_c,
            percentage_used: wear,
            available_spare_percent: Some(100),
            spare_threshold_percent: Some(10),
            ..Default::default()
        }
    }

    fn make_nvme_hwmon_chip(device_id: &str, composite_c: f32) -> HwmonChip {
        HwmonChip {
            hwmon_dir: String::from("hwmon4"),
            chip_name: String::from("nvme"),
            device_id: device_id.to_owned(),
            device_path: Some(format!("/sys/devices/pci0000:00/nvme/{device_id}")),
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![
                HwmonSensor {
                    id: SensorId {
                        chip_name: String::from("nvme"),
                        device_id: device_id.to_owned(),
                        kind: SensorKind::Temperature,
                        channel: 2,
                    },
                    label: String::from("Sensor 1"),
                    value: composite_c + 6.0,
                    min: None,
                    max: None,
                    crit: None,
                    fault: false,
                },
                HwmonSensor {
                    id: SensorId {
                        chip_name: String::from("nvme"),
                        device_id: device_id.to_owned(),
                        kind: SensorKind::Temperature,
                        channel: 1,
                    },
                    label: String::from("Composite"),
                    value: composite_c,
                    min: None,
                    max: Some(80.0),
                    crit: Some(84.0),
                    fault: false,
                },
            ],
        }
    }

    #[test]
    fn normalizes_linux_block_devices_partitions_and_mapper_edge_cases() {
        // NVMe, SATA/SCSI, VirtIO, MMC, MD RAID, DM, bcache, pmem partitions -> whole device.
        assert_eq!(
            extract_whole_block_device("/dev/nvme0n1p3").as_deref(),
            Some("nvme0n1")
        );
        assert_eq!(
            extract_whole_block_device("/dev/nvme1n1p12").as_deref(),
            Some("nvme1n1")
        );
        assert_eq!(
            extract_whole_block_device("/dev/nvme0n1").as_deref(),
            Some("nvme0n1")
        );
        assert_eq!(
            extract_whole_block_device("/dev/sda1").as_deref(),
            Some("sda")
        );
        assert_eq!(
            extract_whole_block_device("/dev/sdaa12").as_deref(),
            Some("sdaa")
        );
        assert_eq!(
            extract_whole_block_device("/dev/vda2").as_deref(),
            Some("vda")
        );
        assert_eq!(
            extract_whole_block_device("/dev/xvda1").as_deref(),
            Some("xvda")
        );
        assert_eq!(
            extract_whole_block_device("/dev/mmcblk0p2").as_deref(),
            Some("mmcblk0")
        );
        assert_eq!(
            extract_whole_block_device("/dev/md0p1").as_deref(),
            Some("md0")
        );
        assert_eq!(
            extract_whole_block_device("/dev/dm-0").as_deref(),
            Some("dm-0")
        );
        assert_eq!(
            extract_whole_block_device("/dev/dm-0p1").as_deref(),
            Some("dm-0")
        );
        assert_eq!(
            extract_whole_block_device("/dev/bcache0p1").as_deref(),
            Some("bcache0")
        );
        assert_eq!(
            extract_whole_block_device("/dev/pmem0p1").as_deref(),
            Some("pmem0")
        );

        // `/dev/mapper/*` edge cases: embedded physical crypt names match; logical LVM/LUKS do not false-match.
        assert_eq!(
            extract_whole_block_device("/dev/mapper/nvme0n1p3_crypt").as_deref(),
            Some("nvme0n1")
        );
        assert_eq!(
            extract_whole_block_device("/dev/mapper/luks-nvme1n1p2").as_deref(),
            Some("nvme1n1")
        );
        assert_eq!(
            extract_whole_block_device("/dev/mapper/sda2_crypt").as_deref(),
            Some("sda")
        );
        assert_eq!(
            extract_whole_block_device("/dev/mapper/mmcblk0p2_crypt").as_deref(),
            Some("mmcblk0")
        );
        assert_eq!(extract_whole_block_device("/dev/mapper/data-root"), None);
        assert_eq!(extract_whole_block_device("/dev/mapper/cryptdata"), None);
        assert_eq!(extract_whole_block_device("/dev/mapper/vg0-home"), None);
        assert_eq!(extract_whole_block_device("/dev/mapper/sdk-data"), None);
        assert_eq!(extract_whole_block_device("/dev/mapper/vdata_crypt"), None);

        // Network mounts, symlinks, virtual loops, and blanks return None.
        assert_eq!(extract_whole_block_device("nas.local:/export/share"), None);
        assert_eq!(extract_whole_block_device("//fileserver/media"), None);
        assert_eq!(
            extract_whole_block_device("/dev/disk/by-uuid/abc-123"),
            None
        );
        assert_eq!(extract_whole_block_device("/dev/loop0"), None);
        assert_eq!(extract_whole_block_device("none"), None);
        assert_eq!(extract_whole_block_device(""), None);
    }

    #[test]
    fn correlates_nvme_mount_with_disk_io_smart_wear_and_hwmon_temp_fallback() {
        let mut config = PulseConfig::default();
        config.units.temp = TempUnit::Fahrenheit;
        config.units.size_standard = SizeStandard::Iec;

        let mut snap = SystemSnapshot::default();
        snap.storage.disks = vec![
            make_disk(
                "nvme0n1",
                DiskKind::Nvme,
                128.0 * 1024.0 * 1024.0,
                32.0 * 1024.0 * 1024.0,
            ),
            make_disk(
                "nvme1n1",
                DiskKind::Nvme,
                4.0 * 1024.0 * 1024.0,
                1.0 * 1024.0 * 1024.0,
            ),
        ];
        // Two partitions on nvme0n1 (`/` and `/boot/efi`), plus one mount on nvme1n1 (`/mnt/data`).
        snap.storage.mounts = vec![
            make_mount("/dev/nvme0n1p3", "/", 512, 1024),
            make_mount("/dev/nvme0n1p1", "/boot/efi", 1, 2),
            make_mount("/dev/nvme1n1p1", "/mnt/data", 900, 1000),
        ];
        // nvme0n1 has full SMART temp + wear; nvme1n1 has SMART OK without temp -> must fall back to hwmon nvme1 (not nvme10!).
        snap.storage.smart = vec![
            make_nvme_smart("nvme0n1", Some(true), Some(40.0), Some(13)),
            make_nvme_smart("nvme1n1", Some(true), None, Some(4)),
        ];
        snap.hwmon.chips = vec![
            make_nvme_hwmon_chip("nvme10", 58.0),
            make_nvme_hwmon_chip("nvme1", 45.0),
        ];

        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_storage_card_model(&ctx, false);

        assert_eq!(model.overall_severity, AlertSeverity::Warn); // `/mnt/data` is 90% >= 85% warn!
        assert_eq!(model.header_read_text, "↓132.0 MiB/s");
        assert_eq!(model.header_write_text, "↑33.0 MiB/s");

        let StorageCardBody::Mounts {
            rows,
            unmatched_smart_drives,
            hidden_mount_count,
        } = &model.body
        else {
            panic!("expected Mounts body");
        };

        assert_eq!(rows.len(), 3);
        assert_eq!(unmatched_smart_drives.as_slice(), []);
        assert_eq!(*hidden_mount_count, 0);

        // Row 0: `/` correlated to `nvme0n1` with SMART OK, 40°C = 104°F, Wear 13%, and per-drive I/O.
        let root = &rows[0];
        assert_eq!(root.cache_index, 0);
        assert_eq!(root.correlated_block_device.as_deref(), Some("nvme0n1"));
        assert_eq!(root.smart_badge, Some(SmartBadgeState::Ok));
        assert_eq!(root.temp_text.as_deref(), Some("104°F"));
        assert_eq!(root.wear_percent, Some(13));
        assert_eq!(root.wear_text.as_deref(), Some("Wear 13%"));
        assert_eq!(root.io_text.as_deref(), Some("↓128.0 MiB/s ↑32.0 MiB/s"));
        assert!(root.show_drive_details);

        // Row 1: `/boot/efi` also correlates to `nvme0n1` but suppresses duplicate drive details.
        let efi = &rows[1];
        assert_eq!(efi.correlated_block_device.as_deref(), Some("nvme0n1"));
        assert_eq!(efi.smart_badge, Some(SmartBadgeState::Ok));
        assert!(!efi.show_drive_details);

        // Row 2: `/mnt/data` correlates to `nvme1n1` and picks up hwmon `nvme1` Composite (45°C = 113°F), NOT `nvme10` (99°C).
        let data = &rows[2];
        assert_eq!(data.correlated_block_device.as_deref(), Some("nvme1n1"));
        assert_eq!(data.smart_badge, Some(SmartBadgeState::Ok));
        assert_eq!(data.temp_c, Some(45.0));
        assert_eq!(data.temp_text.as_deref(), Some("113°F"));
        assert_eq!(data.wear_text.as_deref(), Some("Wear 4%"));
        assert_eq!(data.capacity_severity, AlertSeverity::Warn);
        assert!(data.show_drive_details);
    }

    #[test]
    fn handles_dev_mapper_single_drive_and_multi_drive_ambiguity_safely() {
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();

        // Case 1: Single-drive encrypted Pop!_OS (`/dev/mapper/data-root` with sole dm-0 + sole nvme0n1).
        let mut single_snap = SystemSnapshot::default();
        single_snap.storage.disks = vec![
            make_disk(
                "dm-0",
                DiskKind::Virtual,
                20.0 * 1024.0 * 1024.0,
                5.0 * 1024.0 * 1024.0,
            ),
            make_disk(
                "nvme0n1",
                DiskKind::Nvme,
                20.0 * 1024.0 * 1024.0,
                5.0 * 1024.0 * 1024.0,
            ),
        ];
        single_snap.storage.mounts = vec![make_mount("/dev/mapper/data-root", "/", 250, 1000)];
        single_snap.storage.smart =
            vec![make_nvme_smart("nvme0n1", Some(true), Some(38.0), Some(7))];

        let single_ctx = OverviewContext::new(
            &config,
            &single_snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let single_model = build_storage_card_model(&single_ctx, false);
        let StorageCardBody::Mounts {
            rows: single_rows,
            unmatched_smart_drives: single_unmatched,
            ..
        } = &single_model.body
        else {
            panic!("expected Mounts body");
        };
        assert_eq!(single_rows[0].device_tag.as_deref(), Some("data-root"));
        assert_eq!(single_rows[0].smart_badge, Some(SmartBadgeState::Ok));
        assert_eq!(single_rows[0].temp_c, Some(38.0));
        assert_eq!(single_rows[0].wear_percent, Some(7));
        assert_eq!(
            single_rows[0].io_text.as_deref(),
            Some("↓20.0 MiB/s ↑5.0 MiB/s")
        );
        assert_eq!(single_unmatched.as_slice(), []);

        // Case 2: Multi-drive workstation (`/dev/mapper/data-root` with 2 physical NVMes) must NOT
        // misattribute SMART to `/`, and must surface the unmatched SMART drives (warning first).
        let mut multi_snap = SystemSnapshot::default();
        multi_snap.storage.disks = vec![
            make_disk(
                "dm-0",
                DiskKind::Virtual,
                10.0 * 1024.0 * 1024.0,
                2.0 * 1024.0 * 1024.0,
            ),
            make_disk("dm-1", DiskKind::Virtual, 0.0, 0.0),
            make_disk(
                "nvme0n1",
                DiskKind::Nvme,
                10.0 * 1024.0 * 1024.0,
                2.0 * 1024.0 * 1024.0,
            ),
            make_disk("nvme1n1", DiskKind::Nvme, 0.0, 0.0),
        ];
        multi_snap.storage.mounts = vec![make_mount("/dev/mapper/data-root", "/", 250, 1000)];
        let mut failing = make_nvme_smart("nvme1n1", Some(false), Some(66.0), Some(94));
        failing.critical_warnings.push(String::from("spare"));
        multi_snap.storage.smart = vec![
            make_nvme_smart("nvme0n1", Some(true), Some(36.0), Some(5)),
            failing,
        ];

        let multi_ctx = OverviewContext::new(
            &config,
            &multi_snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let multi_model = build_storage_card_model(&multi_ctx, false);
        assert_eq!(multi_model.overall_severity, AlertSeverity::Critical);
        let StorageCardBody::Mounts {
            rows: multi_rows,
            unmatched_smart_drives: multi_unmatched,
            ..
        } = &multi_model.body
        else {
            panic!("expected Mounts body");
        };
        assert_eq!(multi_rows[0].smart_badge, None);
        assert_eq!(multi_rows[0].io_text, None);
        assert_eq!(multi_unmatched.len(), 2);
        // Critical `nvme1n1` must be sorted first in unmatched drives!
        assert_eq!(multi_unmatched[0].device_name, "nvme1n1");
        assert_eq!(
            multi_unmatched[0].smart_badge,
            Some(SmartBadgeState::Critical)
        );
        assert_eq!(multi_unmatched[1].device_name, "nvme0n1");
        assert_eq!(multi_unmatched[1].smart_badge, Some(SmartBadgeState::Ok));
    }

    #[test]
    fn evaluates_smart_ok_vs_smart_warn_wear_and_drive_temp_thresholds() {
        // Healthy drive -> SMART OK.
        let healthy = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(12));
        assert_eq!(evaluate_smart_badge(&healthy), Some(SmartBadgeState::Ok));
        assert_eq!(SmartBadgeState::Ok.label(), "SMART OK");

        // High wear (>= 90%) -> SMART WARN (Warn severity).
        let worn = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(92));
        assert_eq!(evaluate_smart_badge(&worn), Some(SmartBadgeState::Warn));
        assert_eq!(SmartBadgeState::Warn.label(), "SMART WARN");

        // Non-zero media errors -> SMART WARN.
        let mut media_err = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(5));
        media_err.media_errors = Some(3);
        assert_eq!(
            evaluate_smart_badge(&media_err),
            Some(SmartBadgeState::Warn)
        );

        // Failing drive or critical warnings or depleted spare -> SMART WARN (Critical severity).
        let mut critical = make_nvme_smart("nvme0n1", Some(false), Some(42.0), Some(5));
        critical.critical_warnings.push(String::from("reliability"));
        assert_eq!(
            evaluate_smart_badge(&critical),
            Some(SmartBadgeState::Critical)
        );
        assert_eq!(SmartBadgeState::Critical.label(), "SMART WARN");

        let mut spare_low = make_nvme_smart("nvme0n1", Some(true), Some(42.0), Some(5));
        spare_low.available_spare_percent = Some(8);
        spare_low.spare_threshold_percent = Some(10);
        assert_eq!(
            evaluate_smart_badge(&spare_low),
            Some(SmartBadgeState::Critical)
        );

        // Hot NVMe drive temp triggers Warning (>= 60°C) and Critical (>= 75°C) card thresholds.
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();
        let mut hot_snap = SystemSnapshot::default();
        hot_snap.storage.mounts = vec![make_mount("/dev/nvme0n1p1", "/", 100, 1000)];
        hot_snap.storage.smart = vec![make_nvme_smart("nvme0n1", Some(true), Some(78.0), Some(10))];
        let hot_ctx = OverviewContext::new(
            &config,
            &hot_snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let hot_model = build_storage_card_model(&hot_ctx, false);
        assert_eq!(hot_model.overall_severity, AlertSeverity::Critical);
        assert!(
            hot_model
                .a11y_description
                .contains("Critical storage alert")
        );
    }

    #[test]
    fn flatpak_empty_mounts_renders_udisks2_smart_fallback_and_sandbox_note() {
        let mut config = PulseConfig::default();
        config.units.size_standard = SizeStandard::Si;
        config.units.temp = TempUnit::Celsius;

        let mut snap = SystemSnapshot::default();
        // Flatpak filtered out container-internal /usr, /app, /etc, /run/host -> mounts is empty.
        snap.storage.mounts = Vec::new();
        snap.storage.disks = vec![
            make_disk("dm-0", DiskKind::Virtual, 50_000_000.0, 10_000_000.0),
            make_disk("nvme0n1", DiskKind::Nvme, 50_000_000.0, 10_000_000.0),
            make_disk("sda", DiskKind::Ssd, 0.0, 2_000_000.0),
        ];
        let mut warn_ata = SmartHealthSnapshot {
            device_name: String::from("sda"),
            drive_path: String::from("/org/freedesktop/UDisks2/drives/WDC_SSD"),
            model: Some(String::from("WD Blue SA510 1TB")),
            protocol: SmartProtocol::Ata,
            healthy: Some(true),
            temperature_celsius: Some(41.0),
            bad_sectors: Some(4),
            ..Default::default()
        };
        warn_ata.critical_warnings.clear();

        snap.storage.smart = vec![
            make_nvme_smart("nvme0n1", Some(true), Some(36.0), Some(13)),
            warn_ata,
        ];

        let history = vec![
            HistoryPoint {
                disk_read_bytes_per_sec: 10_000_000.0,
                disk_write_bytes_per_sec: 2_000_000.0,
                ..Default::default()
            },
            HistoryPoint {
                disk_read_bytes_per_sec: 50_000_000.0,
                disk_write_bytes_per_sec: 12_000_000.0,
                ..Default::default()
            },
        ];

        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_storage_card_model(&ctx, true);

        assert_eq!(model.overall_severity, AlertSeverity::Warn);
        assert!(model.sparkline_read.is_some());
        assert!(model.sparkline_write.is_some());
        let expected_flatpak_note = flatpak_sandbox_note();
        assert_eq!(
            expected_flatpak_note,
            "Host mount capacity hidden in Flatpak sandbox"
        );
        assert!(model.a11y_description.contains("UDisks2"));
        assert!(model.a11y_description.contains(&expected_flatpak_note));

        let StorageCardBody::UdisksFallback {
            drives,
            sandbox_note,
        } = &model.body
        else {
            panic!("expected UdisksFallback body");
        };

        assert_eq!(*sandbox_note, expected_flatpak_note);
        // Should list the 2 physical SMART drives without polluting with `dm-0`.
        assert_eq!(drives.len(), 2);

        assert_eq!(drives[0].device_name, "nvme0n1");
        assert_eq!(drives[0].smart_badge, Some(SmartBadgeState::Ok));
        assert_eq!(drives[0].temp_text.as_deref(), Some("36°C"));
        assert_eq!(drives[0].wear_text.as_deref(), Some("Wear 13%"));
        assert_eq!(drives[0].kind_tag, Some("NVMe"));
        assert_eq!(drives[0].size_text.as_deref(), Some("2.0TB"));
        assert_eq!(drives[0].io_text.as_deref(), Some("↓50.0 MB/s ↑10.0 MB/s"));

        assert_eq!(drives[1].device_name, "sda");
        assert_eq!(drives[1].smart_badge, Some(SmartBadgeState::Warn));
        assert_eq!(drives[1].temp_text.as_deref(), Some("41°C"));
        assert_eq!(drives[1].wear_text, None);

        // Empty Flatpak snapshot with no drives still reports sandbox note gracefully.
        let empty_snap = SystemSnapshot::default();
        let empty_ctx = OverviewContext::new(
            &config,
            &empty_snap,
            &[],
            ThemeContext::cosmic_light(),
            &caches,
            false,
        );
        let empty_model = build_storage_card_model(&empty_ctx, true);
        assert!(matches!(
            &empty_model.body,
            StorageCardBody::Empty {
                sandbox_note: Some(note),
                ..
            } if note == &expected_flatpak_note
        ));

        // Smoke-test building the live Element trees for both Flatpak fallback and mount modes.
        let _fallback_el = render_storage_card(&ctx, &model);
        let _empty_el = view(&empty_ctx);
    }

    #[test]
    fn mount_bars_respect_six_slot_cap_and_sparkline_shares_read_write_scale() {
        let config = PulseConfig::default();
        let caches = OverviewChartCaches::new();

        let mut snap = SystemSnapshot::default();
        for idx in 0_u64..8 {
            snap.storage.mounts.push(make_mount(
                &format!("/dev/nvme0n1p{}", idx + 1),
                &format!("/mnt/vol{idx}"),
                (idx + 1) * 50,
                1000,
            ));
        }

        let history = vec![
            HistoryPoint {
                disk_read_bytes_per_sec: 100.0 * 1024.0 * 1024.0,
                disk_write_bytes_per_sec: 25.0 * 1024.0 * 1024.0,
                ..Default::default()
            },
            HistoryPoint {
                disk_read_bytes_per_sec: f64::NAN,
                disk_write_bytes_per_sec: -50.0,
                ..Default::default()
            },
        ];

        let ctx = OverviewContext::new(
            &config,
            &snap,
            &history,
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_storage_card_model(&ctx, false);

        let StorageCardBody::Mounts {
            rows,
            hidden_mount_count,
            ..
        } = &model.body
        else {
            panic!("expected Mounts body");
        };
        assert_eq!(rows.len(), MAX_OVERVIEW_MOUNT_BARS);
        assert_eq!(*hidden_mount_count, 2);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.cache_index, i);
        }

        // Write peak (25 MiB/s) shares Read peak ceiling (100 MiB/s) -> 0.25 normalized!
        let read_s = model.sparkline_read.expect("read sparkline");
        let write_s = model.sparkline_write.expect("write sparkline");
        assert!((read_s.as_slice()[0] - 1.0).abs() < 1e-4);
        assert!((write_s.as_slice()[0] - 0.25).abs() < 1e-4);
        assert!((read_s.as_slice()[1] - 0.0).abs() < 1e-4);
        assert!((write_s.as_slice()[1] - 0.0).abs() < 1e-4);

        // Smoke-test rendering all 6 mount bars without cache index panic.
        let _el = render_storage_card(&ctx, &model);
    }

    #[test]
    fn custom_threshold_color_spec_and_drivetemp_and_truncation_work_cleanly() {
        use pulse_config::{ModuleColorOverride, ThresholdMode};

        let custom_crit = Rgba8::rgb(0xFF, 0x22, 0xCC);
        let mut config = PulseConfig::default();
        config.theme.contrast_guard_enabled = false;
        config.theme.module_overrides.insert(
            ModuleId::Storage,
            ModuleColorOverride {
                icon: Some(ColorSpec::Threshold {
                    normal: Rgba8::rgb(0x44, 0xCC, 0x88),
                    warn: Rgba8::rgb(0xFF, 0xAA, 0x00),
                    critical: custom_crit,
                    mode: ThresholdMode::Step,
                }),
                graph_stroke: Some(ColorSpec::Threshold {
                    normal: Rgba8::rgb(0x44, 0xCC, 0x88),
                    warn: Rgba8::rgb(0xFF, 0xAA, 0x00),
                    critical: custom_crit,
                    mode: ThresholdMode::Step,
                }),
                ..Default::default()
            },
        );

        let mut snap = SystemSnapshot::default();
        snap.storage.mounts = vec![make_mount(
            "/dev/sda1",
            "/mnt/long/external/archive",
            970,
            1000,
        )];
        snap.storage.disks = vec![make_disk("sda", DiskKind::Hdd, 0.0, 0.0)];
        snap.hwmon.chips = vec![HwmonChip {
            hwmon_dir: String::from("hwmon9"),
            chip_name: String::from("drivetemp"),
            device_id: String::from("0:0:0:0"),
            device_path: Some(String::from("/sys/devices/pci0/ata1/host0/block/sda")),
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![HwmonSensor {
                id: SensorId {
                    chip_name: String::from("drivetemp"),
                    device_id: String::from("0:0:0:0"),
                    kind: SensorKind::Temperature,
                    channel: 1,
                },
                label: String::from("temp1"),
                value: 39.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
        }];

        let caches = OverviewChartCaches::new();
        let ctx = OverviewContext::new(
            &config,
            &snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let model = build_storage_card_model(&ctx, false);

        assert_eq!(model.overall_severity, AlertSeverity::Critical);
        assert!(model.icon_uses_threshold_spec);
        assert!(model.stroke_uses_threshold_spec);
        assert_eq!(model.colors.icon, custom_crit);
        assert_eq!(model.colors.graph_stroke, custom_crit);

        let StorageCardBody::Mounts { rows, .. } = &model.body else {
            panic!("expected Mounts body");
        };
        assert_eq!(rows[0].temp_c, Some(39.0));
        assert_eq!(rows[0].mount_point, "…/archive");

        // Flatpak SMART entry with empty `device_name` falls back to drive model / path cleanly.
        let mut anonymous_snap = SystemSnapshot::default();
        anonymous_snap.storage.smart = vec![SmartHealthSnapshot {
            device_name: String::new(),
            drive_path: String::from("/org/freedesktop/UDisks2/drives/Crucial_P5_Plus"),
            model: Some(String::from("Crucial P5 Plus 2TB")),
            protocol: SmartProtocol::Nvme,
            healthy: Some(true),
            temperature_celsius: Some(43.0),
            percentage_used: Some(2),
            ..Default::default()
        }];
        let anon_ctx = OverviewContext::new(
            &config,
            &anonymous_snap,
            &[],
            ThemeContext::cosmic_dark(),
            &caches,
            false,
        );
        let anon_model = build_storage_card_model(&anon_ctx, true);
        let StorageCardBody::UdisksFallback { drives, .. } = &anon_model.body else {
            panic!("expected UdisksFallback body");
        };
        assert_eq!(drives[0].device_name, "Crucial P5 Plus 2TB");
        assert_eq!(drives[0].model, None);
        assert_eq!(drives[0].smart_badge, Some(SmartBadgeState::Ok));
        assert_eq!(drives[0].wear_text.as_deref(), Some("Wear 2%"));
        let _el = render_storage_card(&anon_ctx, &anon_model);
    }
}

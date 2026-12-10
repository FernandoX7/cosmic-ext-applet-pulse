// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Frosted-Glass COSMIC widget rendering for the Storage detail tab.

use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};
use pulse_config::{MetricThresholdInput, ModuleId, ResolvedModuleColors, Rgba8};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::tabs::{
    TabContext, action_button, empty_state_card, mono_text, section_card, section_card_with_accent,
    section_header, tab_scroll,
};
use crate::widgets::charts::{
    AreaSparklineConfig, ThinProgressBarConfig, area_sparkline, thin_progress_bar,
};
use crate::widgets::primitives::{
    compact_stat_row, mono_tag_pill, semibold_text, severity_border, severity_color,
    single_line_text,
};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

use super::model::{
    DiskThroughputModel, MetricTone, MountRowModel, SmartBadgeState, SmartDriveModel,
    SmartMetricCell, StorageTabModel,
};

/// Logical pixel height for each per-device dual-series R/W sparkline canvas.
const DEVICE_SPARKLINE_HEIGHT_PX: f32 = 28.0;

/// Logical pixel height for each mounted filesystem capacity bar.
const MOUNT_BAR_HEIGHT_PX: f32 = 5.0;

pub(super) fn render_storage_tab<'a>(
    ctx: &TabContext<'a>,
    model: &StorageTabModel,
) -> Element<'a, Message> {
    let mut body = widget::column::with_capacity(5)
        .spacing(8)
        .width(Length::Fill);

    if model.show_flatpak_banner {
        let detail = fl!("tab-storage-flatpak-mounts-detail");
        body = body.push(flatpak_banner(Some(&detail), &ctx.resolver, ctx.config));
    }

    // Never stack an empty SMART Diagnostics card above an empty "No Storage Devices" card.
    if model.show_empty_devices_card {
        body = body.push(empty_state_card(
            PulseIcon::Storage,
            model.colors.icon,
            fl!("tab-storage-empty-title"),
            fl!("tab-storage-empty-subtitle"),
            model.colors.secondary_text,
        ));
        return tab_scroll(body);
    }

    if !model.smart.virtual_only_disks {
        body = body.push(render_smart_section(model));
    }

    if !model.throughput.disks.is_empty() {
        body = body.push(render_throughput_section(ctx, model));
    }

    if model.mounts.show_section {
        body = body.push(render_mounts_section(ctx, model));
    }

    if model.smart.virtual_only_disks {
        body = body.push(muted_caption(
            model.smart.empty_message.clone(),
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
        .push(semibold_text(
            drive.title.clone(),
            11.5,
            colors.primary_text,
        ));

    if let Some(ref proto) = drive.protocol_tag {
        header = header.push(mono_tag_pill(proto.clone(), colors.icon));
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
        col = col.push(single_line_text(
            subtitle.clone(),
            10.5,
            colors.secondary_text,
        ));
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

    compact_stat_row(
        cell.label.clone(),
        cell.value.clone(),
        colors.secondary_text,
        value_color,
        11.0,
    )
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
        .push(semibold_text(disk.name.clone(), 11.5, colors.primary_text));

    if let Some(ref kind) = disk.kind_tag {
        top = top.push(mono_tag_pill(kind.clone(), colors.secondary_text));
    }

    if let Some(ref model_name) = disk.model {
        top = top.push(single_line_text(
            model_name.clone(),
            10.5,
            colors.secondary_text,
        ));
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
        .push(semibold_text(
            row.mount_point.clone(),
            11.5,
            colors.primary_text,
        ));

    if row.read_only {
        top = top.push(mono_tag_pill(
            fl!("tab-storage-badge-ro"),
            colors.secondary_text,
        ));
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

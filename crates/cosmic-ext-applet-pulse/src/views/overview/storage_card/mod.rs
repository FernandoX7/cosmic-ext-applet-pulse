// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card (Full Width): Disk I/O rates, compact 60s R/W sparkline,
//! per-mount capacity bars correlated with block devices & `UDisks2` SMART health,
//! and a graceful Flatpak sandbox fallback displaying `UDisks2` drives.

mod correlate;
mod model;
#[cfg(test)]
mod tests;

use cosmic::iced::{Alignment, Length};
use cosmic::{Element, widget};
use pulse_config::{
    AlertSeverity, MetricThresholdInput, ModuleId, ResolvedModuleColors, Rgba8, TabId,
};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{
    AreaSparklineConfig, ThinProgressBarConfig, area_sparkline, thin_progress_bar,
};
use crate::widgets::primitives::{
    semibold_text, severity_border, severity_color, single_line_text, tabular_value,
};
use crate::widgets::{
    bento_card_button_with_accent, bento_card_header, muted_caption, status_badge,
};

#[cfg(test)]
use correlate::*;
#[cfg(test)]
use model::*;
use model::{DriveRowModel, MountRowModel, SmartBadgeState, StorageCardBody, StorageCardModel};

pub(crate) use correlate::{
    NVME_WEAR_CRIT_PCT, NVME_WEAR_SMART_WARN_PCT, NVME_WEAR_TEXT_WARN_PCT, evaluate_drive_temp,
    find_hwmon_drive_temp_c, fmt_storage_capacity_pair, fmt_storage_size_adaptive,
    sanitize_percent, sanitize_rate, truncate_mount_label,
};

/// Compact height (logical px) for the optional 60s dual-series R/W sparkline.
const IO_SPARKLINE_HEIGHT_PX: f32 = 22.0;

/// Height (logical px) for per-mount capacity progress bars.
const MOUNT_BAR_HEIGHT_PX: f32 = 4.5;

/// Renders the full-width Row 3 Overview Storage Bento card (`416 px` card / `396 px` inner).
///
/// Clicking the card emits [`Message::SelectTab`] for [`TabId::Storage`].
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let card = model::build_storage_card_model(ctx, crate::sandbox::is_flatpak());
    render_storage_card(ctx, &card)
}

fn render_storage_card<'a>(
    ctx: &OverviewContext<'a>,
    card: &StorageCardModel,
) -> Element<'a, Message> {
    let card_accent_border = severity_border(card.overall_severity, card.colors);
    let content = build_storage_card_column(ctx, card);

    bento_card_button_with_accent(
        content,
        card.a11y_name.clone(),
        card.a11y_description.clone(),
        card_accent_border,
        Message::SelectTab(TabId::Storage),
    )
    .into()
}

fn render_header_io<'a>(card: &StorageCardModel) -> Element<'a, Message> {
    let colors = card.colors;
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(tabular_value(
            card.header_read_text.clone(),
            11.0,
            if card.aggregate_read_bps > 0.0 {
                colors.primary_text
            } else {
                colors.secondary_text
            },
        ))
        .push(tabular_value(
            card.header_write_text.clone(),
            11.0,
            if card.aggregate_write_bps > 0.0 {
                colors.primary_text
            } else {
                colors.secondary_text
            },
        ))
        .into()
}

fn build_storage_card_column<'a>(
    ctx: &OverviewContext<'a>,
    card: &StorageCardModel,
) -> Element<'a, Message> {
    let colors = card.colors;
    let header_icon_color = if card.icon_uses_threshold_spec {
        colors.icon
    } else {
        severity_color(card.overall_severity, colors, colors.icon)
    };

    let mut content = widget::column::with_capacity(8)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Storage,
            header_icon_color,
            fl!("overview-storage-title"),
            Some(render_header_io(card)),
        ));

    if let Some(read_series) = card.sparkline_read {
        let mut spark_cfg = AreaSparklineConfig::from_module_colors(colors);
        spark_cfg.stroke_width = 1.4;
        spark_cfg.show_midline = false;
        spark_cfg.highlight_latest_dot = false;
        spark_cfg.secondary = card
            .sparkline_write
            .map(|write_series| (write_series, card.write_spark_color));
        content = content.push(area_sparkline(
            &read_series,
            &spark_cfg,
            &ctx.caches.storage_io_sparkline,
            Length::Fill,
            IO_SPARKLINE_HEIGHT_PX,
        ));
    }

    match &card.body {
        StorageCardBody::Mounts {
            rows,
            unmatched_smart_drives,
            hidden_mount_count,
        } => {
            for row in rows {
                content = content.push(render_mount_row(ctx, card, row));
            }
            for drive in unmatched_smart_drives {
                content = content.push(render_drive_row(drive, colors, card.ok_color));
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
                content = content.push(render_drive_row(drive, colors, card.ok_color));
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
    card: &StorageCardModel,
    row: &MountRowModel,
) -> Element<'a, Message> {
    let colors = card.colors;
    let pct_color = if card.text_uses_threshold_spec {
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
    let bar_fill = if card.stroke_uses_threshold_spec {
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
        .push(semibold_text(
            row.mount_point.clone(),
            11.5,
            colors.primary_text,
        ));

    if let Some(ref tag) = row.device_tag {
        top_row = top_row.push(tabular_value(tag.clone(), 10.0, colors.secondary_text));
    }
    if row.read_only {
        top_row = top_row.push(tabular_value(
            fl!("overview-storage-read-only-badge"),
            9.5,
            colors.secondary_text,
        ));
    }

    top_row = top_row
        .push(widget::space::horizontal().width(Length::Fill))
        .push(tabular_value(
            row.capacity_text.clone(),
            10.5,
            colors.secondary_text,
        ))
        .push(tabular_value(row.percent_text.clone(), 11.0, pct_color));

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
            card.ok_color,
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
        .push(semibold_text(
            drive.device_name.clone(),
            11.5,
            colors.primary_text,
        ));

    if let Some(ref model_name) = drive.model {
        header_row = header_row.push(single_line_text(
            model_name.clone(),
            10.5,
            colors.secondary_text,
        ));
    }

    header_row = header_row.push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref size_text) = drive.size_text {
        header_row = header_row.push(tabular_value(
            size_text.clone(),
            10.5,
            colors.secondary_text,
        ));
    }
    if let Some(kind) = drive.kind_tag {
        header_row = header_row.push(tabular_value(kind, 10.0, colors.secondary_text));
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
        strip = strip.push(tabular_value(temp, 10.5, temp_color));
    }

    if let Some(wear) = wear_text {
        let wear_color = match wear_percent {
            Some(pct) if pct >= NVME_WEAR_CRIT_PCT => colors.critical,
            Some(pct) if pct >= NVME_WEAR_TEXT_WARN_PCT => colors.warn,
            _ => colors.secondary_text,
        };
        strip = strip.push(tabular_value(wear, 10.5, wear_color));
    }

    strip = strip.push(widget::space::horizontal().width(Length::Fill));

    if let Some(io) = io_text {
        strip = strip.push(tabular_value(io, 10.5, colors.secondary_text));
    }

    strip.into()
}

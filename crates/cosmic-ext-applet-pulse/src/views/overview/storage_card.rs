// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento Card (Full Width): Disk I/O rates, mounted filesystems, and SMART health badges.
//!
//! Owned by the `storage_card` worker during Slice 5 parallel implementation.

use cosmic::iced::Length;
use cosmic::{Element, font, widget};
use pulse_config::{ModuleId, TabId};

use crate::applet::Message;
use crate::format::{fmt_percent, fmt_storage_rate};
use crate::icons::PulseIcon;
use crate::views::overview::OverviewContext;
use crate::widgets::charts::{MAX_OVERVIEW_MOUNT_BARS, ThinProgressBarConfig, thin_progress_bar};
use crate::widgets::{bento_card_button, bento_card_header, muted_caption};

/// Renders the full-width Overview Storage Bento card (clicking jumps to [`TabId::Storage`]).
pub(crate) fn view<'a>(ctx: &OverviewContext<'a>) -> Element<'a, Message> {
    let storage = &ctx.snapshot.storage;
    let colors = ctx.module_colors(ModuleId::Storage, None);

    let (read_bps, write_bps) = storage.disks.iter().fold((0.0, 0.0), |(r, w), d| {
        (r + d.read_bytes_per_sec, w + d.write_bytes_per_sec)
    });
    let io_badge = format!(
        "{}  {}",
        fmt_storage_rate('↓', read_bps, ctx.config.units.size_standard, 1),
        fmt_storage_rate('↑', write_bps, ctx.config.units.size_standard, 1),
    );

    let mut content = widget::column::with_capacity(5)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Storage,
            colors.icon,
            "Storage",
            Some(widget::text::caption(io_badge).font(font::mono()).into()),
        ));

    if storage.mounts.is_empty() {
        content = content.push(muted_caption(
            "No mounted filesystems detected",
            colors.secondary_text,
        ));
    } else {
        for (idx, mount) in storage
            .mounts
            .iter()
            .take(MAX_OVERVIEW_MOUNT_BARS.min(2))
            .enumerate()
        {
            let ratio = (mount.usage_percent / 100.0).clamp(0.0, 1.0);
            let label = format!(
                "{}  {}",
                mount.mount_point,
                fmt_percent(Some(mount.usage_percent), 0)
            );
            content = content
                .push(widget::text::caption(label).font(font::mono()))
                .push(thin_progress_bar(
                    ThinProgressBarConfig::simple(
                        ratio,
                        colors.graph_stroke,
                        colors.secondary_text,
                    ),
                    &ctx.caches.storage_mount_bars[idx],
                    Length::Fill,
                    4.0,
                ));
        }
    }

    bento_card_button(
        content,
        "Storage summary card",
        "Open detailed Storage and SMART tab",
        Message::JumpToTab(TabId::Storage),
    )
    .into()
}

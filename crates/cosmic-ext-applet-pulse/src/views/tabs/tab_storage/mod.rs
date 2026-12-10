// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Storage telemetry tab (`UDisks2` `NVMe`/ATA SMART diagnostics, live per-device
//! dual-series Read/Write throughput sparklines, mounted filesystem capacity bars, and
//! graceful Flatpak sandbox fallback).

mod format;
mod model;
mod render;
#[cfg(test)]
mod tests;

use cosmic::Element;

use crate::applet::Message;
use crate::views::tabs::TabContext;

#[cfg(test)]
use crate::views::overview::storage_card::{sanitize_percent, sanitize_rate};
#[cfg(test)]
use crate::widgets::charts::{MAX_TAB_STORAGE_MOUNT_BARS, MAX_TAB_STORAGE_SPARKLINES};
#[cfg(test)]
use format::*;
#[cfg(test)]
use model::*;

/// Renders the detailed Storage telemetry tab (`TabId::Storage`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let age_secs = ctx
        .ui_state
        .smart_last_refreshed_at
        .map(|ts| ts.elapsed().as_secs());
    let model = model::build_storage_tab_model(ctx, age_secs);
    render::render_storage_tab(ctx, &model)
}

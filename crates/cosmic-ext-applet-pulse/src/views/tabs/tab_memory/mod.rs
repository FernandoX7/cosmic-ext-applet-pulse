// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Memory telemetry tab: Hero RAM segmented donut & breakdown, `60s / 5m`
//! history sparkline, ZRAM compression & swap priority correlation, disk swap devices,
//! and Tier-2 top-5 RAM processes (with Flatpak sandbox banner isolation).

mod helpers;
mod model;
mod render;
mod swap;
#[cfg(test)]
mod tests;

use cosmic::Element;

use crate::applet::Message;
use crate::views::tabs::TabContext;

#[cfg(test)]
use crate::views::tabs::HistoryRange;
#[cfg(test)]
use helpers::*;
#[cfg(test)]
use model::*;

/// Renders the detailed Memory telemetry tab inside a bounded Frosted-Glass scroll container.
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = model::build_memory_tab_model(ctx);
    render::render_memory_tab(ctx, &model)
}

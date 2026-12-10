// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Network telemetry tab: aggregate physical RX/TX summary, Virtual/Container &
//! VPN/Tailscale filters, per-NIC diagnostic cards with dual-series RX/TX sparklines,
//! session & boot byte totals, error/drop counters, and conditional Wi-Fi radio metadata.

mod model;
mod render;
#[cfg(test)]
mod tests;

use cosmic::Element;

use crate::applet::Message;
use crate::views::tabs::TabContext;

#[cfg(test)]
use crate::widgets::charts::MAX_TAB_NET_SPARKLINES;
#[cfg(test)]
use model::*;

/// Renders the detailed Network telemetry tab (`TabId::Network`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = model::build_net_tab_model(ctx);
    render::render_net_tab(ctx, &model)
}

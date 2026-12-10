// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed Power telemetry tab: AC mains status, per-battery charge, live wattage,
//! time remaining, health/cycles, read-only charge thresholds, and `system76-power` /
//! `UPower` power profile & switchable graphics status.

mod model;
mod render;
#[cfg(test)]
mod tests;

use cosmic::Element;

use crate::applet::Message;
use crate::views::tabs::TabContext;

#[cfg(test)]
use crate::icons::PulseIcon;
#[cfg(test)]
use model::*;

/// Renders the detailed Power telemetry tab wrapped in [`crate::views::tabs::tab_scroll`].
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = model::build_power_tab_model(ctx);
    render::render_power_tab(ctx, &model)
}

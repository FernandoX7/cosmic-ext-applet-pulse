// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Reusable `tiny-skia` (`iced::widget::canvas`) chart primitives and selective cache
//! invalidation for Pulse's Overview Bento dashboard and 7 detail tabs.
//!
//! Primitives provided:
//! - [`area_sparkline`] — stroke + vertical-fade translucent area fill (optional dual series)
//! - [`semicircle_gauge`] — 180° arc track + filled sweep + centered value & unit label
//! - [`segmented_donut`] — multi-segment donut ring (`Active` / `Cache` / `Free`) with center text
//! - [`per_core_bar_grid`] — responsive multi-row per-core utilization bars (handles 24-core P/E)
//! - [`thin_progress_bar`] — rounded pill progress bar (optional stacked secondary segment)
//!
//! Every primitive borrows an `&canvas::Cache` owned by [`OverviewChartCaches`] or
//! [`TabChartCaches`], which clear ONLY the individual caches whose quantized telemetry
//! series mutated on a tick.

mod caches;
mod primitives;

#[cfg(test)]
mod tests;

/// Maximum samples retained in a stack-allocated [`SparklineSeries`] (matches 60s history ring).
pub(crate) const SPARKLINE_MAX_SAMPLES: usize = 60;

/// Maximum logical cores rendered in a stack-allocated [`PerCoreValues`] grid.
pub(crate) const PER_CORE_MAX_BARS: usize = 64;

/// Maximum distinct colored arcs in a [`DonutRingConfig`].
pub(crate) const DONUT_MAX_SEGMENTS: usize = 4;

/// Maximum fan gauges with dedicated caches in [`OverviewChartCaches`].
pub(crate) const MAX_OVERVIEW_FAN_GAUGES: usize = 6;

/// Maximum thermal progress bars with dedicated caches in [`OverviewChartCaches`].
pub(crate) const MAX_OVERVIEW_THERMAL_BARS: usize = 3;

/// Maximum mount capacity bars with dedicated caches in [`OverviewChartCaches`].
pub(crate) const MAX_OVERVIEW_MOUNT_BARS: usize = 6;

/// Maximum per-disk sparklines with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_STORAGE_SPARKLINES: usize = 8;

/// Maximum mount capacity bars with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_STORAGE_MOUNT_BARS: usize = 12;

/// Maximum per-NIC sparklines with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_NET_SPARKLINES: usize = 8;

/// Maximum fan gauges with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_SENSOR_FAN_GAUGES: usize = 8;

#[allow(unused_imports)]
pub(crate) use caches::OverviewInvalidation;
pub(crate) use caches::{OverviewChartCaches, TabCacheInputs, TabChartCaches, TabInvalidation};
pub(crate) use primitives::{
    AreaSparklineConfig, DonutRingConfig, PerCoreBarGridConfig, PerCoreValues,
    SemicircleGaugeConfig, SparklineSeries, ThinProgressBarConfig, area_sparkline,
    format_gauge_rpm, per_core_bar_grid, segmented_donut, semicircle_gauge, thin_progress_bar,
};
#[allow(unused_imports)]
pub(crate) use primitives::{DonutSegment, compute_core_grid_layout, normalize_donut_fractions};

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Overview Bento dashboard grid composing the 5 interactive telemetry summary cards:
//! - Row 1 (2 columns): [`cpu_card`] | [`gpu_card`]
//! - Row 2 (2 columns): [`fans_thermals_card`] | [`memory_card`]
//! - Row 3 (full width): [`storage_card`]

pub(crate) mod cpu_card;
pub(crate) mod fans_thermals_card;
pub(crate) mod gpu_card;
pub(crate) mod memory_card;
pub(crate) mod storage_card;

use cosmic::iced::Length;
use cosmic::iced::widget::scrollable::{Direction, Scrollbar};
use cosmic::{Element, widget};
use pulse_config::{
    ColorResolver, MetricThresholdInput, ModuleId, PulseConfig, ResolvedModuleColors, ThemeContext,
};
use pulse_telemetry::{HistoryPoint, SystemSnapshot};

use crate::applet::Message;
use crate::widgets::BENTO_GRID_GAP;
use crate::widgets::charts::OverviewChartCaches;

/// Shared read-only context passed to every Overview Bento dashboard card.
#[derive(Debug)]
pub(crate) struct OverviewContext<'a> {
    /// Active persisted Pulse configuration (`units`, `theme`, `alerts`, `sensor_aliases`, etc.).
    pub(crate) config: &'a PulseConfig,
    /// Latest live telemetry snapshot (or frozen snapshot while paused).
    pub(crate) snapshot: &'a SystemSnapshot,
    /// Chronological 60-second time-series history for area sparklines (oldest to newest).
    pub(crate) history_60s: &'a [HistoryPoint],
    /// Current COSMIC desktop theme context (accent, foreground, backdrop, dark/light).
    #[allow(dead_code)]
    pub(crate) theme_ctx: ThemeContext,
    /// Pre-built 3-tier color resolver for the active palette and theme context.
    pub(crate) resolver: ColorResolver,
    /// Selectively invalidated per-card `canvas::Cache` handles.
    pub(crate) caches: &'a OverviewChartCaches,
    /// Whether live telemetry updates are currently paused in the popover.
    #[allow(dead_code)]
    pub(crate) paused: bool,
}

impl<'a> OverviewContext<'a> {
    /// Constructs an [`OverviewContext`] with a pre-built [`ColorResolver`].
    pub(crate) fn new(
        config: &'a PulseConfig,
        snapshot: &'a SystemSnapshot,
        history_60s: &'a [HistoryPoint],
        theme_ctx: ThemeContext,
        caches: &'a OverviewChartCaches,
        paused: bool,
    ) -> Self {
        let resolver = ColorResolver::from_theme_config(theme_ctx, &config.theme);
        Self {
            config,
            snapshot,
            history_60s,
            theme_ctx,
            resolver,
            caches,
            paused,
        }
    }

    /// Resolves the 3-tier WCAG-guarded color palette for `module` with optional live
    /// threshold evaluation (`warn` / `critical`).
    pub(crate) fn module_colors(
        &self,
        module: ModuleId,
        metric: Option<MetricThresholdInput>,
    ) -> ResolvedModuleColors {
        self.resolver
            .resolve_module(module, &self.config.theme, metric)
    }
}

/// Renders the 2-column + full-width Overview Bento grid (`440 px` popover target width).
pub(crate) fn view<'a>(
    config: &'a PulseConfig,
    snapshot: &'a SystemSnapshot,
    history_60s: &'a [HistoryPoint],
    theme_ctx: ThemeContext,
    caches: &'a OverviewChartCaches,
    paused: bool,
) -> Element<'a, Message> {
    let ctx = OverviewContext::new(config, snapshot, history_60s, theme_ctx, caches, paused);

    let row_compute = widget::row::with_capacity(2)
        .spacing(BENTO_GRID_GAP)
        .width(Length::Fill)
        .push(widget::container(cpu_card::view(&ctx)).width(Length::FillPortion(1)))
        .push(widget::container(gpu_card::view(&ctx)).width(Length::FillPortion(1)));

    let row_thermals_mem = widget::row::with_capacity(2)
        .spacing(BENTO_GRID_GAP)
        .width(Length::Fill)
        .push(widget::container(fans_thermals_card::view(&ctx)).width(Length::FillPortion(1)))
        .push(widget::container(memory_card::view(&ctx)).width(Length::FillPortion(1)));

    let row_storage = storage_card::view(&ctx);

    let grid = widget::column::with_capacity(3)
        .spacing(BENTO_GRID_GAP)
        .width(Length::Fill)
        .push(row_compute)
        .push(row_thermals_mem)
        .push(row_storage);

    // Generous scrollable cap (`640 px`): normal layouts shrink cleanly with zero scrollbar,
    // while 6-fan workstations, multi-mount desktops, or 720p/1080p@200% displays scroll
    // smoothly instead of clipping the bottom Storage card.
    let scroller = widget::scrollable(grid)
        .direction(Direction::Vertical(
            Scrollbar::new().width(4).scroller_width(4).spacing(2),
        ))
        .width(Length::Fill)
        .height(Length::Shrink);

    widget::container(scroller)
        .width(Length::Fill)
        .max_height(640.0)
        .into()
}

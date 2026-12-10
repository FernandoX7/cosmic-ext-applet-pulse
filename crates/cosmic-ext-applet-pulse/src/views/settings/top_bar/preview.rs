// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Live inert Top-Bar Mini-Preview Strip & Panel Space Budget Visualizer.
//!
//! Displays the live panel bar rendered on the active COSMIC panel theme alongside
//! a clear, tabular space-budget progress bar and status pill (`Fits` / `N hidden for space` /
//! `Icon fallback`) driven directly by the live [`pulse_config::TopBarFitPlan`] synced from
//! `PulseApplet` via `SettingsContext::panel_fit()`.

use std::borrow::Cow;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{PanelOrientation, Rgba8, TopBarFitPlan};

use super::super::{SettingsContext, SettingsMessage, SettingsTab};
use super::TopBarColors;
use super::module_list::count_enabled_pills;
use crate::fl;
use crate::icons::PulseIcon;
use crate::top_bar::view_top_bar_preview;
use crate::widgets::{bento_card, bento_card_header, muted_caption, rgba8_to_color, status_badge};

/// Fallback horizontal panel wing budget in logical pixels used only when unit tests leave
/// `SettingsContext::panel_fit()` unset (`None`); matches Pulse's conservative horizontal ceiling.
pub(crate) const DEFAULT_PREVIEW_BUDGET_PX: f32 = 540.0;

/// Resolution of the proportional container progress bar (`0..=1000` fill portions).
const BUDGET_BAR_SEGMENTS: u16 = 1_000;

/// Fill ratio threshold above which a still-fitting bar shifts from positive teal to accent tint.
const BUDGET_HIGH_FILL_RATIO: f32 = 0.88;

/// Copy-friendly UI projection of [`TopBarFitPlan`] summarizing how the configured top bar fits
/// inside the active COSMIC panel budget.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SpaceBudgetSummary {
    /// Logical pixels consumed by the enabled modules that fit within `budget_px`.
    pub(crate) used_px: f32,
    /// Total logical pixels requested by all enabled top-bar modules + non-orphaned separators.
    pub(crate) requested_px: f32,
    /// Available logical pixel budget on the active COSMIC panel wing.
    pub(crate) budget_px: f32,
    /// Number of enabled pills hidden due to insufficient panel space.
    pub(crate) shed_count: usize,
    /// True when even the first enabled pill exceeds `budget_px`, causing the panel to render
    /// Pulse's compact clickable icon fallback button.
    pub(crate) uses_icon_fallback: bool,
    /// Active panel orientation evaluated for this budget (`Horizontal` width or `Vertical` height).
    pub(crate) orientation: PanelOrientation,
}

impl SpaceBudgetSummary {
    /// Projects a canonical [`TopBarFitPlan`] into a compact summary for rendering.
    pub(crate) fn from_fit_plan(fit: &TopBarFitPlan) -> Self {
        Self {
            used_px: fit.used_px,
            requested_px: fit.requested_px,
            budget_px: fit.budget_px,
            shed_count: fit.shed_count(),
            uses_icon_fallback: fit.uses_icon_fallback,
            orientation: fit.orientation,
        }
    }

    /// Returns `true` when every enabled pill fits without shedding or falling back to an icon.
    pub(crate) fn fits_completely(&self) -> bool {
        self.shed_count == 0 && !self.uses_icon_fallback
    }

    /// Normalized `[0.0, 1.0]` fill ratio of requested major-axis size against `budget_px`.
    pub(crate) fn fill_ratio(&self) -> f32 {
        if !self.budget_px.is_finite() || self.budget_px <= 0.0 {
            return if self.requested_px > 0.0 || self.uses_icon_fallback {
                1.0
            } else {
                0.0
            };
        }
        if !self.requested_px.is_finite() || self.requested_px <= 0.0 {
            return 0.0;
        }
        (self.requested_px / self.budget_px).clamp(0.0, 1.0)
    }
}

/// Returns the live [`TopBarFitPlan`] synced from `PulseApplet` via `ctx.panel_fit()` without
/// cloning when present, falling back to a horizontal fit against [`DEFAULT_PREVIEW_BUDGET_PX`]
/// when unit tests leave `SettingsState::panel_fit` unset (`None`).
pub(crate) fn preview_space_budget<'a>(ctx: &'a SettingsContext<'a>) -> Cow<'a, TopBarFitPlan> {
    if let Some(live) = ctx.panel_fit() {
        Cow::Borrowed(live)
    } else {
        Cow::Owned(ctx.config.top_bar.fit_to_budget(
            &ctx.config.units,
            DEFAULT_PREVIEW_BUDGET_PX,
            PanelOrientation::Horizontal,
        ))
    }
}

/// Renders Card 1: Live Top-Bar Preview strip paired with the Space Budget Visualizer.
pub(super) fn render_preview_card<'a>(
    ctx: &SettingsContext<'a>,
    fit: &TopBarFitPlan,
    colors: TopBarColors,
) -> Element<'a, SettingsMessage> {
    let budget = SpaceBudgetSummary::from_fit_plan(fit);
    let (enabled, total) = count_enabled_pills(&ctx.config.top_bar.items);

    let pills_badge = status_badge(
        fl!(
            "settings-top-bar-pills-on",
            enabled = enabled,
            total = total
        ),
        colors.secondary,
    );

    let preview = view_top_bar_preview(
        ctx.panel_frame,
        ctx.visual_caches,
        ctx.config,
        ctx.panel_theme_ctx,
        SettingsMessage::SelectSection(SettingsTab::TopBar),
    );

    let budget_section = render_space_budget_meter(&budget, colors);

    let footer_hint: Element<'a, SettingsMessage> = if budget.uses_icon_fallback {
        let budget_u32 = round_px(budget.budget_px);
        render_budget_notice_banner(
            fl!(
                "settings-top-bar-budget-fallback-notice",
                budget = budget_u32
            ),
            colors.warn,
        )
    } else if budget.shed_count > 0 {
        render_budget_notice_banner(fl!("settings-top-bar-budget-compact-tip"), colors.warn)
    } else {
        muted_caption(fl!("settings-top-bar-preview-hint"), colors.secondary)
    };

    let body = widget::column::with_capacity(4)
        .spacing(7)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Pulse,
            colors.accent,
            fl!("settings-top-bar-preview-title"),
            Some(pills_badge),
        ))
        .push(preview)
        .push(budget_section)
        .push(footer_hint);

    bento_card(body).into()
}

/// Builds the localized status pill text and semantic color for `budget`.
pub(super) fn budget_status_pill(
    budget: &SpaceBudgetSummary,
    colors: TopBarColors,
) -> (String, Rgba8) {
    let budget_u32 = round_px(budget.budget_px);
    if budget.uses_icon_fallback {
        (fl!("settings-top-bar-budget-icon-fallback"), colors.warn)
    } else if budget.shed_count > 0 {
        let req_u32 = round_px(budget.requested_px);
        (
            fl!(
                "settings-top-bar-budget-shed",
                requested = req_u32,
                budget = budget_u32,
                count = budget.shed_count
            ),
            colors.warn,
        )
    } else {
        let used_u32 = round_px(budget.used_px);
        (
            fl!(
                "settings-top-bar-budget-fits",
                used = used_u32,
                budget = budget_u32
            ),
            colors.ok,
        )
    }
}

fn render_space_budget_meter<'a>(
    budget: &SpaceBudgetSummary,
    colors: TopBarColors,
) -> Element<'a, SettingsMessage> {
    let (status_label, status_color) = budget_status_pill(budget, colors);

    let bar_fill_color = if !budget.fits_completely() {
        colors.warn
    } else if budget.fill_ratio() >= BUDGET_HIGH_FILL_RATIO {
        colors.accent
    } else {
        colors.ok
    };

    let header_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("settings-top-bar-budget-title"))
                .size(10.5)
                .font(font::semibold())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(colors.secondary))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(budget_status_badge(status_label, status_color));

    let bar = render_budget_progress_bar(budget.fill_ratio(), bar_fill_color);

    widget::column::with_capacity(2)
        .spacing(5)
        .width(Length::Fill)
        .push(header_row)
        .push(bar)
        .into()
}

fn budget_status_badge<'a>(label: String, color: Rgba8) -> Element<'a, SettingsMessage> {
    let tint = rgba8_to_color(color);
    widget::container(
        widget::text::caption(label)
            .size(10.5)
            .font(font::mono())
            .wrapping(Wrapping::None)
            .class(theme::Text::Color(tint)),
    )
    .padding(Padding::from([2, 6]))
    .class(theme::Container::custom(move |theme| {
        let cosmic = theme.cosmic();
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(tint.scale_alpha(0.16))),
            text_color: Some(tint),
            border: Border {
                color: tint.scale_alpha(if cosmic.is_high_contrast { 0.90 } else { 0.36 }),
                width: 1.0,
                radius: cosmic.corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    }))
    .into()
}

fn render_budget_progress_bar<'a>(
    fill_ratio: f32,
    fill_rgba: Rgba8,
) -> Element<'a, SettingsMessage> {
    let clamped = fill_ratio.clamp(0.0, 1.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let filled = (clamped * f32::from(BUDGET_BAR_SEGMENTS)).round() as u16;
    let remaining = BUDGET_BAR_SEGMENTS.saturating_sub(filled);
    let fill_color = rgba8_to_color(fill_rgba);

    let mut track = widget::row::with_capacity(2)
        .width(Length::Fill)
        .height(Length::Fixed(6.0));

    if filled > 0 {
        track = track.push(
            widget::container(widget::space::horizontal().width(Length::Fill))
                .width(Length::FillPortion(filled))
                .height(Length::Fixed(6.0))
                .class(theme::Container::custom(move |_theme| {
                    cosmic::iced::widget::container::Style {
                        background: Some(Background::Color(fill_color)),
                        border: Border {
                            radius: 3.0.into(),
                            ..Default::default()
                        },
                        snap: true,
                        ..Default::default()
                    }
                })),
        );
    }
    if remaining > 0 {
        track = track.push(widget::space::horizontal().width(Length::FillPortion(remaining)));
    }

    widget::container(track)
        .width(Length::Fill)
        .height(Length::Fixed(6.0))
        .class(theme::Container::custom(budget_track_style))
        .into()
}

fn budget_track_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let track_bg = if cosmic.is_high_contrast {
        Color::from(bg_layer.component.base)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.28)
    };
    let track_border = if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.35)
    };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(track_bg)),
        border: Border {
            color: track_border,
            width: if cosmic.is_high_contrast { 1.0 } else { 0.5 },
            radius: 3.0.into(),
        },
        snap: true,
        ..Default::default()
    }
}

fn render_budget_notice_banner<'a>(message: String, tone: Rgba8) -> Element<'a, SettingsMessage> {
    let tint = rgba8_to_color(tone);
    widget::container(
        widget::text::caption(message)
            .size(10.5)
            .class(theme::Text::Color(tint)),
    )
    .padding(Padding::from([5, 7]))
    .width(Length::Fill)
    .class(theme::Container::custom(move |theme| {
        let cosmic = theme.cosmic();
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(tint.scale_alpha(0.12))),
            border: Border {
                color: tint.scale_alpha(if cosmic.is_high_contrast { 0.90 } else { 0.45 }),
                width: 1.0,
                radius: cosmic.corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    }))
    .into()
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn round_px(px: f32) -> u32 {
    if px.is_finite() {
        px.round().max(0.0) as u32
    } else {
        0
    }
}

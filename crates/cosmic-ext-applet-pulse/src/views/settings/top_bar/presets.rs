// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! One-Click Layout Presets card for the Top-Bar Composer (`SettingsTab::TopBar`).

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{LayoutPreset, PanelOrientation, TopBarConfig, TopBarFitPlan, UnitsConfig};

use super::super::{SettingsContext, SettingsMessage};
use super::{TopBarColors, chip_button_class};
use crate::fl;
use crate::icons::PulseIcon;
use crate::localize::layout_preset_display_name;
use crate::widgets::{bento_card, bento_card_header, rgba8_to_color, status_badge};

/// Returns the matching [`LayoutPreset`] when `top_bar`'s items, `container_style`, and
/// `font_scale` match one of the 5 built-in presets, or `None` when customized.
pub(crate) fn matching_layout_preset(top_bar: &TopBarConfig) -> Option<LayoutPreset> {
    LayoutPreset::ALL.into_iter().find(|&preset| {
        top_bar.container_style == preset.container_style()
            && top_bar.font_scale == preset.font_scale()
            && top_bar.items == preset.items()
    })
}

/// Evaluates how `preset` (with its recommended `container_style()` and `font_scale()`,
/// preserving `current_top_bar`'s pill padding) fits into `budget_px` along `orientation`.
pub(crate) fn preset_fit_plan(
    preset: LayoutPreset,
    current_top_bar: &TopBarConfig,
    units: UnitsConfig,
    budget_px: f32,
    orientation: PanelOrientation,
) -> TopBarFitPlan {
    let mut scratch = current_top_bar.clone();
    preset.apply(&mut scratch);
    scratch.fit_to_budget(&units, budget_px, orientation)
}

/// Estimates the conservative major-axis pixel size of `preset` under `units` and `orientation`.
pub(crate) fn preset_estimated_extent_px(
    preset: LayoutPreset,
    current_top_bar: &TopBarConfig,
    units: UnitsConfig,
    budget_px: f32,
    orientation: PanelOrientation,
) -> (u32, bool) {
    let plan = preset_fit_plan(preset, current_top_bar, units, budget_px, orientation);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let requested_px = if plan.requested_px.is_finite() {
        plan.requested_px.round().max(0.0) as u32
    } else {
        0
    };
    (requested_px, !plan.fits_completely())
}

/// Renders Card 2: 5 One-Click Layout Presets with live active indicator and panel-fit indicators.
pub(super) fn render_presets_card<'a>(
    ctx: &SettingsContext<'a>,
    fit: &TopBarFitPlan,
    colors: TopBarColors,
) -> Element<'a, SettingsMessage> {
    let active_preset = matching_layout_preset(&ctx.config.top_bar);
    let active_badge = active_preset.map_or_else(
        || status_badge(fl!("common-custom"), colors.secondary),
        |p| status_badge(layout_preset_display_name(p), colors.accent),
    );

    let mut row1 = widget::row::with_capacity(3).spacing(6).width(Length::Fill);
    for &preset in &LayoutPreset::ALL[..3] {
        row1 = row1.push(render_preset_tile(
            preset,
            active_preset == Some(preset),
            &ctx.config.top_bar,
            ctx.config.units,
            fit,
            colors,
        ));
    }

    let mut row2 = widget::row::with_capacity(2).spacing(6).width(Length::Fill);
    for &preset in &LayoutPreset::ALL[3..] {
        row2 = row2.push(render_preset_tile(
            preset,
            active_preset == Some(preset),
            &ctx.config.top_bar,
            ctx.config.units,
            fit,
            colors,
        ));
    }

    let body = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Cpu,
            colors.accent,
            fl!("settings-top-bar-presets-title"),
            Some(active_badge),
        ))
        .push(row1)
        .push(row2);

    bento_card(body).into()
}

fn render_preset_tile<'a>(
    preset: LayoutPreset,
    active: bool,
    current_top_bar: &TopBarConfig,
    units: UnitsConfig,
    fit: &TopBarFitPlan,
    colors: TopBarColors,
) -> Element<'a, SettingsMessage> {
    let preset_name = layout_preset_display_name(preset);
    let (est_px, exceeds_budget) = preset_estimated_extent_px(
        preset,
        current_top_bar,
        units,
        fit.budget_px,
        fit.orientation,
    );

    let name_text = widget::text::caption(preset_name.clone())
        .size(10.5)
        .font(if active {
            font::semibold()
        } else {
            font::default()
        })
        .wrapping(Wrapping::None);

    let px_label = fl!("settings-top-bar-px", value = est_px);
    let mut width_text = widget::text::caption(px_label)
        .size(9.5)
        .font(font::mono())
        .wrapping(Wrapping::None);

    if !active {
        let tint = if exceeds_budget {
            colors.warn
        } else {
            colors.secondary
        };
        width_text = width_text.class(theme::Text::Color(rgba8_to_color(tint)));
    }

    let content = widget::column::with_capacity(2)
        .align_x(Alignment::Center)
        .spacing(2)
        .width(Length::Fill)
        .push(name_text)
        .push(width_text);

    widget::button::custom(
        widget::container(content)
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .name(preset_name.clone())
    .description(fl!(
        "settings-top-bar-preset-apply-desc",
        preset = preset_name
    ))
    .selected(active)
    .width(Length::FillPortion(1))
    .padding(Padding::from([5, 6]))
    .on_press(SettingsMessage::ApplyPreset(preset))
    .class(chip_button_class(active))
    .into()
}

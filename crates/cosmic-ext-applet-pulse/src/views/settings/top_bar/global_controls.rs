// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Global Panel Controls card for the Top-Bar Composer (`SettingsTab::TopBar`):
//! container framing style, pill corner radius, inner padding, font scale, and click behavior.

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, widget};
use pulse_config::{ClickBehavior, FontScale, PillContainerStyle, TabId};

use super::super::{SettingsContext, SettingsMessage};
use super::{TopBarColors, fill_chip_button};
use crate::fl;
use crate::icons::PulseIcon;
use crate::widgets::{bento_card, bento_card_header, muted_caption};

/// Maximum slider bound for corner radius and padding controls in Global Panel Controls.
const MAX_UI_RADIUS_PX: f32 = 16.0;
const MAX_UI_PADDING_PX: u16 = 16;

/// Renders Card 4: Global Panel Controls.
#[allow(clippy::too_many_lines)]
pub(super) fn render_global_controls_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: TopBarColors,
) -> Element<'a, SettingsMessage> {
    let top_bar = &ctx.config.top_bar;

    let container_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-container-unified"),
            top_bar.container_style == PillContainerStyle::Unified,
            fl!("settings-top-bar-container-unified-desc"),
            SettingsMessage::SetContainerStyle(PillContainerStyle::Unified),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-container-individual"),
            top_bar.container_style == PillContainerStyle::Individual,
            fl!("settings-top-bar-container-individual-desc"),
            SettingsMessage::SetContainerStyle(PillContainerStyle::Individual),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-container-borderless"),
            top_bar.container_style == PillContainerStyle::Borderless,
            fl!("settings-top-bar-container-borderless-desc"),
            SettingsMessage::SetContainerStyle(PillContainerStyle::Borderless),
        ));

    let radius_label = fl!("settings-top-bar-corner-radius");
    let radius_val = top_bar.effective_pill_radius();
    let radius_slider_val = radius_val.clamp(0.0, MAX_UI_RADIUS_PX);
    let radius_row = widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(
            widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(widget::text::caption(radius_label.clone()).size(11.0))
                .push(widget::space::horizontal().width(Length::Fill))
                .push(
                    widget::text::caption(fl!(
                        "settings-top-bar-px",
                        value = format!("{radius_val:.0}")
                    ))
                    .size(11.0)
                    .font(font::mono())
                    .wrapping(Wrapping::None),
                ),
        )
        .push(
            widget::slider(
                0.0..=MAX_UI_RADIUS_PX,
                radius_slider_val,
                SettingsMessage::SetPillRadius,
            )
            .step(1.0_f32)
            .name(radius_label)
            .width(Length::Fill),
        );

    let pad_label = fl!("settings-top-bar-pill-padding");
    let pad_val = top_bar.effective_pill_padding();
    let pad_slider_val = pad_val.min(MAX_UI_PADDING_PX);
    let padding_row = widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(
            widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(widget::text::caption(pad_label.clone()).size(11.0))
                .push(widget::space::horizontal().width(Length::Fill))
                .push(
                    widget::text::caption(fl!("settings-top-bar-px", value = pad_val))
                        .size(11.0)
                        .font(font::mono())
                        .wrapping(Wrapping::None),
                ),
        )
        .push(
            widget::slider(
                0..=MAX_UI_PADDING_PX,
                pad_slider_val,
                SettingsMessage::SetPillPadding,
            )
            .step(1_u16)
            .name(pad_label)
            .width(Length::Fill),
        );

    let font_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-font-compact"),
            top_bar.font_scale == FontScale::Compact,
            fl!("settings-top-bar-font-compact-desc"),
            SettingsMessage::SetFontScale(FontScale::Compact),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-font-default"),
            top_bar.font_scale == FontScale::Default,
            fl!("settings-top-bar-font-default-desc"),
            SettingsMessage::SetFontScale(FontScale::Default),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-font-large"),
            top_bar.font_scale == FontScale::Large,
            fl!("settings-top-bar-font-large-desc"),
            SettingsMessage::SetFontScale(FontScale::Large),
        ));

    let is_jump_to_tab = matches!(ctx.config.click_behavior, ClickBehavior::JumpToTab(_));
    let jump_target = match ctx.config.click_behavior {
        ClickBehavior::OpenOverview => ClickBehavior::JumpToTab(TabId::Overview),
        ClickBehavior::JumpToTab(tab) => ClickBehavior::JumpToTab(tab),
    };
    let click_row = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-click-overview"),
            !is_jump_to_tab,
            fl!("settings-top-bar-click-overview-desc"),
            SettingsMessage::SetClickBehavior(ClickBehavior::OpenOverview),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-click-jump"),
            is_jump_to_tab,
            fl!("settings-top-bar-click-jump-desc"),
            SettingsMessage::SetClickBehavior(jump_target),
        ));

    let click_hint = if is_jump_to_tab {
        fl!("settings-top-bar-click-jump-hint")
    } else {
        fl!("settings-top-bar-click-overview-hint")
    };

    let body = widget::column::with_capacity(11)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Pulse,
            colors.accent,
            fl!("settings-top-bar-global-title"),
            None,
        ))
        .push(muted_caption(
            fl!("settings-top-bar-container-style"),
            colors.secondary,
        ))
        .push(container_row)
        .push(radius_row)
        .push(padding_row)
        .push(widget::divider::horizontal::light())
        .push(muted_caption(
            fl!("settings-top-bar-font-scale"),
            colors.secondary,
        ))
        .push(font_row)
        .push(muted_caption(
            fl!("settings-top-bar-click-behavior"),
            colors.secondary,
        ))
        .push(click_row)
        .push(muted_caption(click_hint, colors.secondary));

    bento_card(body).into()
}

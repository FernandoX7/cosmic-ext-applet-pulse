// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Reusable Frosted-Glass-safe Bento card surfaces, status badges, and cached
//! `tiny-skia` chart primitives for Pulse's COSMIC popover dashboard.
//!
//! All surface helpers read COSMIC theme layer tokens (`cosmic.background(theme.transparent)`)
//! so `libcosmic`'s native `theme.frosted_applets` Frosted Glass blur remains crisp across
//! Light, Dark, High-Contrast, and translucent desktop modes without redundant clip masks.

pub(crate) mod charts;
pub(crate) mod color_studio;

use std::rc::Rc;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::Rgba8;

use crate::icons::PulseIcon;
pub(crate) use crate::visuals::rgba8_to_color;

/// Standard inner padding (in logical pixels) for Overview Bento cards.
pub(crate) const BENTO_CARD_PADDING: u16 = 10;

/// Standard horizontal and vertical gutter (in logical pixels) between Bento cards.
pub(crate) const BENTO_GRID_GAP: u16 = 8;

/// Resolves Frosted-Glass-safe card surface, border, and text colors from COSMIC theme tokens.
///
/// Never returns hardcoded opaque backgrounds; when `theme.transparent` (COSMIC Frosted Glass)
/// is active, card fills softly blend over the blurred popover backdrop.
pub(crate) fn bento_surface_colors(
    theme: &cosmic::Theme,
    hovered: bool,
    pressed: bool,
    accent_border: Option<Rgba8>,
) -> (Color, Color, Color) {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let comp = &bg_layer.component;

    let fill = if pressed {
        Color::from(comp.pressed)
    } else if hovered {
        Color::from(comp.hover)
    } else if theme.transparent {
        let base = Color::from(comp.base);
        Color {
            a: base.a.min(0.62),
            ..base
        }
    } else {
        Color::from(comp.base)
    };

    let border = if let Some(accent) = accent_border {
        let c = rgba8_to_color(accent);
        if cosmic.is_high_contrast {
            c
        } else {
            c.scale_alpha(if hovered { 0.85 } else { 0.58 })
        }
    } else if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(if hovered { 0.85 } else { 0.50 })
    };

    let on = Color::from(comp.on);
    (fill, border, on)
}

/// Builds a Frosted-Glass-safe `container::Style` for non-interactive Bento cards.
pub(crate) fn bento_container_style(
    theme: &cosmic::Theme,
    accent_border: Option<Rgba8>,
) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let (fill, border_color, on) = bento_surface_colors(theme, false, false, accent_border);
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        text_color: Some(on),
        icon_color: Some(on),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: cosmic.corner_radii.radius_s.into(),
        },
        snap: true,
        ..Default::default()
    }
}

/// Builds a Frosted-Glass-safe `theme::Button` class for interactive clickable Bento cards.
pub(crate) fn bento_button_class(accent_border: Option<Rgba8>) -> theme::Button {
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let (fill, mut border_color, on) =
            bento_surface_colors(theme, hovered, pressed, accent_border);
        let mut border_width = 1.0_f32;

        if focused {
            border_color = Color::from(cosmic.accent.base);
            border_width = 1.5;
        }

        let mut s = widget::button::Style::new();
        s.background = Some(Background::Color(fill));
        s.text_color = Some(on);
        s.icon_color = Some(on);
        s.border_radius = cosmic.corner_radii.radius_s.into();
        s.border_width = border_width;
        s.border_color = border_color;
        s
    };

    theme::Button::Custom {
        active: Box::new(move |focused, theme| make_style(focused, theme, false, false)),
        disabled: Box::new(move |theme| make_style(false, theme, false, false)),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

/// Wraps `content` in a flat, Frosted-Glass-safe non-interactive Bento surface container.
#[allow(dead_code)]
pub(crate) fn bento_card<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> widget::Container<'a, Message, cosmic::Theme> {
    bento_card_with_accent(content, None)
}

/// Wraps `content` in a Frosted-Glass-safe Bento surface container with an optional
/// semantic status border tint (e.g. warning or critical threshold highlight).
#[allow(dead_code)]
pub(crate) fn bento_card_with_accent<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    accent_border: Option<Rgba8>,
) -> widget::Container<'a, Message, cosmic::Theme> {
    widget::container(content)
        .padding(BENTO_CARD_PADDING)
        .width(Length::Fill)
        .class(theme::Container::custom(move |theme| {
            bento_container_style(theme, accent_border)
        }))
}

/// Wraps `content` in a flat, accessible, Frosted-Glass-safe clickable Bento card button.
///
/// Uses a real `widget::button::custom` with screen-reader `name`/`description` metadata
/// and keyboard focus rings rather than raw mouse-area containers.
#[allow(dead_code)]
pub(crate) fn bento_card_button<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    a11y_name: impl Into<String>,
    a11y_description: impl Into<String>,
    on_press: Message,
) -> widget::Button<'a, Message> {
    bento_card_button_with_accent(content, a11y_name, a11y_description, None, on_press)
}

/// Clickable accessible Bento card button with an optional semantic status border tint.
pub(crate) fn bento_card_button_with_accent<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    a11y_name: impl Into<String>,
    a11y_description: impl Into<String>,
    accent_border: Option<Rgba8>,
    on_press: Message,
) -> widget::Button<'a, Message> {
    widget::button::custom(content)
        .name(a11y_name.into())
        .description(a11y_description.into())
        .padding(Padding::from(BENTO_CARD_PADDING))
        .width(Length::Fill)
        .on_press(on_press)
        .class(bento_button_class(accent_border))
}

/// Renders a symbolic [`PulseIcon`] tinted with `color` at `size_px × size_px`.
pub(crate) fn tinted_icon<'a, Message: 'a>(
    icon: PulseIcon,
    color: Rgba8,
    size_px: f32,
) -> Element<'a, Message> {
    let tint = rgba8_to_color(color);
    widget::icon(icon.handle())
        .width(Length::Fixed(size_px))
        .height(Length::Fixed(size_px))
        .class(theme::Svg::Custom(Rc::new(move |_theme| {
            cosmic::iced::widget::svg::Style { color: Some(tint) }
        })))
        .into()
}

/// Renders a consistent single-line Bento card header row: tinted symbolic icon + title +
/// optional right-aligned badge or metric pill.
pub(crate) fn bento_card_header<'a, Message: 'a>(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: impl Into<String>,
    right_badge: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .push(tinted_icon(icon, icon_color, 14.0))
        .push(
            widget::text::caption(title.into())
                .font(font::semibold())
                .size(12.0)
                .wrapping(Wrapping::None),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(badge) = right_badge {
        row = row.push(badge);
    }

    row.into()
}

/// Renders a compact translucent status pill badge (e.g. `D3cold`, `Healthy`, `Balanced`, `Paused`).
pub(crate) fn status_badge<'a, Message: 'a>(
    label: impl Into<String>,
    color: Rgba8,
) -> Element<'a, Message> {
    let tint = rgba8_to_color(color);
    widget::container(
        widget::text::caption(label.into())
            .size(10.5)
            .font(font::semibold())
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
                color: tint.scale_alpha(if cosmic.is_high_contrast { 0.85 } else { 0.32 }),
                width: 1.0,
                radius: cosmic.corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    }))
    .into()
}

/// Renders secondary muted caption text colored via `ColorResolver`'s `secondary_text`.
pub(crate) fn muted_caption<'a, Message: 'a>(
    text: impl Into<String>,
    color: Rgba8,
) -> Element<'a, Message> {
    widget::text::caption(text.into())
        .size(11.0)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

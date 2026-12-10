// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Shared COSMIC Frosted-Glass Bento UI primitive kit for Pulse's popover dashboard.
//!
//! All surface helpers read COSMIC theme layer tokens (`cosmic.background(theme.transparent)`)
//! so `libcosmic`'s native `theme.frosted_applets` Frosted Glass blur remains crisp across
//! Light, Dark, High-Contrast, and translucent desktop modes without redundant clip masks.
//!
//! ## Binary Size & Monomorphization Discipline
//!
//! Generic wrappers (`impl Into<Element>`, `impl Into<String>`) convert arguments immediately
//! and delegate to concrete inner functions, while container/button/SVG styles are built via
//! non-generic style factories (or bare function pointers when stateless). This prevents
//! Rust from monomorphizing duplicate styling closures across dozens of view call sites.

use std::rc::Rc;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, ModuleColorOverride, ModuleId, ResolvedModuleColors, Rgba8,
    ThemeConfig,
};

use crate::applet::Message;
use crate::icons::PulseIcon;
use crate::visuals::rgba8_to_color;

/// Standard inner padding (in logical pixels) for Overview Bento cards and tab section cards.
pub(crate) const BENTO_CARD_PADDING: u16 = 10;

/// Standard horizontal and vertical gutter (in logical pixels) between Bento cards.
pub(crate) const BENTO_GRID_GAP: u16 = 8;

/// Scale denominator used by [`inline_ratio_bar`] for `FillPortion` sub-pixel precision.
const RATIO_BAR_PARTS: u16 = 1_000;

/// Minimum visible fill portion (1.4%) when `min_visible_fill` is enabled on non-zero ratios.
const RATIO_BAR_MIN_VISIBLE_PARTS: u16 = 14;

// ============================================================================
// Non-Generic Frosted-Glass Style Factories (Zero Closure Bloat)
// ============================================================================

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

fn bento_container_style_plain(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    bento_container_style(theme, None)
}

/// Non-generic `theme::Container` class for Frosted-Glass Bento cards.
///
/// Uses a zero-capture function pointer when `accent_border` is `None`.
pub(crate) fn bento_container_class(accent_border: Option<Rgba8>) -> theme::Container<'static> {
    match accent_border {
        None => theme::Container::custom(bento_container_style_plain),
        Some(accent) => {
            theme::Container::custom(move |theme| bento_container_style(theme, Some(accent)))
        }
    }
}

fn bento_button_style(
    focused: bool,
    theme: &cosmic::Theme,
    hovered: bool,
    pressed: bool,
    accent_border: Option<Rgba8>,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let (fill, mut border_color, on) = bento_surface_colors(theme, hovered, pressed, accent_border);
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
}

fn bento_button_active_plain(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    bento_button_style(focused, theme, false, false, None)
}

fn bento_button_disabled_plain(theme: &cosmic::Theme) -> widget::button::Style {
    bento_button_style(false, theme, false, false, None)
}

fn bento_button_hovered_plain(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    bento_button_style(focused, theme, true, false, None)
}

fn bento_button_pressed_plain(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    bento_button_style(focused, theme, true, true, None)
}

/// Builds a Frosted-Glass-safe `theme::Button` class for interactive clickable Bento cards.
///
/// Uses zero-capture ZST `fn` items when `accent_border` is `None` (zero heap allocation
/// inside `Box::new`).
pub(crate) fn bento_button_class(accent_border: Option<Rgba8>) -> theme::Button {
    match accent_border {
        None => theme::Button::Custom {
            active: Box::new(bento_button_active_plain),
            disabled: Box::new(bento_button_disabled_plain),
            hovered: Box::new(bento_button_hovered_plain),
            pressed: Box::new(bento_button_pressed_plain),
        },
        Some(accent) => theme::Button::Custom {
            active: Box::new(move |focused, theme| {
                bento_button_style(focused, theme, false, false, Some(accent))
            }),
            disabled: Box::new(move |theme| {
                bento_button_style(false, theme, false, false, Some(accent))
            }),
            hovered: Box::new(move |focused, theme| {
                bento_button_style(focused, theme, true, false, Some(accent))
            }),
            pressed: Box::new(move |focused, theme| {
                bento_button_style(focused, theme, true, true, Some(accent))
            }),
        },
    }
}

/// Frosted-Glass-safe nested inset sub-surface style (e.g. per-core cells, CPU breakdown strip,
/// fan gauge tiles, and Wi-Fi radio sub-panels).
pub(crate) fn inset_surface_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if theme.transparent {
        Color {
            a: base.a.min(0.34),
            ..base
        }
    } else {
        base.scale_alpha(0.55)
    };
    let border = if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.34)
    };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        text_color: Some(bg_layer.component.on.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: cosmic.corner_radii.radius_xs.into(),
        },
        snap: true,
        ..Default::default()
    }
}

/// Zero-capture `theme::Container` class for subtle inset Bento sub-surfaces.
pub(crate) fn inset_surface_class() -> theme::Container<'static> {
    theme::Container::custom(inset_surface_style)
}

/// Frosted-Glass-safe translucent pill container style shared across status badges,
/// monospace protocol tags, and severity-colored thermal pills.
pub(crate) fn tinted_pill_container_class(
    tint: Rgba8,
    bg_alpha: f32,
    border_alpha: f32,
    hc_border_alpha: f32,
) -> theme::Container<'static> {
    let color = rgba8_to_color(tint);
    theme::Container::custom(move |theme| {
        let cosmic = theme.cosmic();
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(color.scale_alpha(bg_alpha))),
            text_color: Some(color),
            border: Border {
                color: color.scale_alpha(if cosmic.is_high_contrast {
                    hc_border_alpha
                } else {
                    border_alpha
                }),
                width: 1.0,
                radius: cosmic.corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    })
}

/// Non-generic solid rounded rectangle container style shared by inline ratio bars,
/// sensor range tracks, and threshold ticks.
pub(crate) fn solid_rounded_box_class(fill: Color, radius_px: f32) -> theme::Container<'static> {
    theme::Container::custom(move |_theme| cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        border: Border {
            radius: radius_px.into(),
            ..Border::default()
        },
        snap: true,
        ..Default::default()
    })
}

/// Non-generic 7×7 circular swatch dot container style (`is_track` renders an outlined track ring).
pub(crate) fn swatch_dot_container_class(
    color: Rgba8,
    is_track: bool,
) -> theme::Container<'static> {
    let base = rgba8_to_color(color);
    theme::Container::custom(move |_theme| {
        let (bg, border) = if is_track {
            (
                Color {
                    a: (base.a * 0.25).clamp(0.14, 0.38),
                    ..base
                },
                Border {
                    color: base.scale_alpha(0.55),
                    width: 1.0,
                    radius: 3.5.into(),
                },
            )
        } else {
            (
                base,
                Border {
                    radius: 3.5.into(),
                    ..Default::default()
                },
            )
        };
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(bg)),
            border,
            snap: true,
            ..Default::default()
        }
    })
}

/// Non-generic SVG tint class for symbolic [`PulseIcon`]s.
pub(crate) fn tinted_svg_class(color: Rgba8) -> theme::Svg {
    let tint = rgba8_to_color(color);
    theme::Svg::Custom(Rc::new(move |_theme| cosmic::iced::widget::svg::Style {
        color: Some(tint),
    }))
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PillVisualState {
    Normal,
    Hovered,
    Pressed,
}

#[allow(dead_code)]
fn pill_button_style(
    focused: bool,
    theme: &cosmic::Theme,
    state: PillVisualState,
    active: bool,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let comp = &bg_layer.component;

    let mut s = widget::button::Style::new();
    s.border_radius = cosmic.corner_radii.radius_xs.into();

    if active {
        s.background = Some(Background::Color(cosmic.accent.base.into()));
        s.text_color = Some(cosmic.accent.on.into());
        s.icon_color = Some(cosmic.accent.on.into());
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = if focused {
            Color::from(cosmic.accent.on)
        } else {
            Color::from(cosmic.accent.base)
        };
    } else {
        let hovered = state != PillVisualState::Normal;
        let fill = match state {
            PillVisualState::Pressed => Color::from(comp.pressed),
            PillVisualState::Hovered => Color::from(comp.hover),
            PillVisualState::Normal if theme.transparent => {
                let base = Color::from(comp.base);
                Color {
                    a: base.a.min(0.48),
                    ..base
                }
            }
            PillVisualState::Normal => Color::from(comp.base).scale_alpha(0.75),
        };
        let border = if focused {
            Color::from(cosmic.accent.base)
        } else if cosmic.is_high_contrast {
            Color::from(bg_layer.divider)
        } else {
            Color::from(bg_layer.divider).scale_alpha(if hovered { 0.80 } else { 0.45 })
        };
        s.background = Some(Background::Color(fill));
        s.text_color = Some(comp.on.into());
        s.icon_color = Some(comp.on.into());
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = border;
    }
    s
}

#[allow(dead_code)]
fn pill_button_disabled_style(theme: &cosmic::Theme, active: bool) -> widget::button::Style {
    let mut style = pill_button_style(false, theme, PillVisualState::Normal, active);
    if let Some(c) = style.text_color {
        style.text_color = Some(c.scale_alpha(0.50));
    }
    style
}

#[allow(dead_code)]
fn pill_active_normal(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(focused, theme, PillVisualState::Normal, true)
}

#[allow(dead_code)]
fn pill_active_disabled(theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_disabled_style(theme, true)
}

#[allow(dead_code)]
fn pill_active_hovered(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(focused, theme, PillVisualState::Hovered, true)
}

#[allow(dead_code)]
fn pill_active_pressed(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(focused, theme, PillVisualState::Pressed, true)
}

#[allow(dead_code)]
fn pill_inactive_normal(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(focused, theme, PillVisualState::Normal, false)
}

#[allow(dead_code)]
fn pill_inactive_disabled(theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_disabled_style(theme, false)
}

#[allow(dead_code)]
fn pill_inactive_hovered(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(focused, theme, PillVisualState::Hovered, false)
}

#[allow(dead_code)]
fn pill_inactive_pressed(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(focused, theme, PillVisualState::Pressed, false)
}

/// Non-generic Frosted-Glass pill button class for toggle, segmented, and filter pills.
///
/// Uses zero-capture ZST `fn` items (zero heap allocation inside `Box::new`).
#[allow(dead_code)]
pub(crate) fn pill_button_class(active: bool) -> theme::Button {
    if active {
        theme::Button::Custom {
            active: Box::new(pill_active_normal),
            disabled: Box::new(pill_active_disabled),
            hovered: Box::new(pill_active_hovered),
            pressed: Box::new(pill_active_pressed),
        }
    } else {
        theme::Button::Custom {
            active: Box::new(pill_inactive_normal),
            disabled: Box::new(pill_inactive_disabled),
            hovered: Box::new(pill_inactive_hovered),
            pressed: Box::new(pill_inactive_pressed),
        }
    }
}

/// Frosted-Glass track container style for segmented pill selectors.
#[allow(dead_code)]
pub(crate) fn segmented_track_style(
    theme: &cosmic::Theme,
) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if theme.transparent {
        Color {
            a: base.a.min(0.42),
            ..base
        }
    } else {
        base.scale_alpha(0.65)
    };
    let border = if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.45)
    };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        text_color: Some(bg_layer.on.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: cosmic.corner_radii.radius_xs.into(),
        },
        snap: true,
        ..Default::default()
    }
}

/// Zero-capture `theme::Container` class for segmented selector pill tracks.
#[allow(dead_code)]
pub(crate) fn segmented_track_class() -> theme::Container<'static> {
    theme::Container::custom(segmented_track_style)
}

// ============================================================================
// Bento Card Surfaces & Headers (Backwards-Compatible Public Exports)
// ============================================================================

/// Wraps `content` in a flat, Frosted-Glass-safe non-interactive Bento surface container.
#[inline]
#[allow(dead_code)]
pub(crate) fn bento_card<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
) -> widget::Container<'a, M, cosmic::Theme> {
    bento_card_element(content.into(), None)
}

/// Wraps `content` in a Frosted-Glass-safe Bento surface container with an optional
/// semantic status border tint (e.g. warning or critical threshold highlight).
#[inline]
#[allow(dead_code)]
pub(crate) fn bento_card_with_accent<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    accent_border: Option<Rgba8>,
) -> widget::Container<'a, M, cosmic::Theme> {
    bento_card_element(content.into(), accent_border)
}

fn bento_card_element<'a, M: 'a>(
    content: Element<'a, M>,
    accent_border: Option<Rgba8>,
) -> widget::Container<'a, M, cosmic::Theme> {
    widget::container(content)
        .padding(BENTO_CARD_PADDING)
        .width(Length::Fill)
        .class(bento_container_class(accent_border))
}

/// Wraps `content` in a flat, accessible, Frosted-Glass-safe clickable Bento card button.
///
/// Uses a real `widget::button::custom` with screen-reader `name`/`description` metadata
/// and keyboard focus rings rather than raw mouse-area containers.
#[inline]
#[allow(dead_code)]
pub(crate) fn bento_card_button<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    a11y_name: impl Into<String>,
    a11y_description: impl Into<String>,
    on_press: M,
) -> widget::Button<'a, M> {
    bento_card_button_element(
        content.into(),
        a11y_name.into(),
        a11y_description.into(),
        None,
        on_press,
    )
}

/// Clickable accessible Bento card button with an optional semantic status border tint.
#[inline]
pub(crate) fn bento_card_button_with_accent<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    a11y_name: impl Into<String>,
    a11y_description: impl Into<String>,
    accent_border: Option<Rgba8>,
    on_press: M,
) -> widget::Button<'a, M> {
    bento_card_button_element(
        content.into(),
        a11y_name.into(),
        a11y_description.into(),
        accent_border,
        on_press,
    )
}

fn bento_card_button_element<'a, M: Clone + 'a>(
    content: Element<'a, M>,
    a11y_name: String,
    a11y_description: String,
    accent_border: Option<Rgba8>,
    on_press: M,
) -> widget::Button<'a, M> {
    widget::button::custom(content)
        .name(a11y_name)
        .description(a11y_description)
        .padding(Padding::from(BENTO_CARD_PADDING))
        .width(Length::Fill)
        .on_press(on_press)
        .class(bento_button_class(accent_border))
}

/// Renders a symbolic [`PulseIcon`] tinted with `color` at `size_px × size_px`.
pub(crate) fn tinted_icon<'a, M: 'a>(
    icon: PulseIcon,
    color: Rgba8,
    size_px: f32,
) -> Element<'a, M> {
    widget::icon(icon.handle())
        .width(Length::Fixed(size_px))
        .height(Length::Fixed(size_px))
        .class(tinted_svg_class(color))
        .into()
}

/// Renders a consistent single-line Bento card header row: tinted symbolic icon + title +
/// optional right-aligned badge or metric pill.
#[inline]
pub(crate) fn bento_card_header<'a, M: 'a>(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: impl Into<String>,
    right_badge: Option<Element<'a, M>>,
) -> Element<'a, M> {
    bento_card_header_inner(icon, icon_color, title.into(), right_badge)
}

fn bento_card_header_inner<'a, M: 'a>(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: String,
    right_badge: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let mut row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .push(tinted_icon(icon, icon_color, 14.0))
        .push(
            widget::text::caption(title)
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

/// Wraps `content` in a Frosted-Glass-safe translucent nested sub-panel using [`inset_surface_class`].
#[inline]
pub(crate) fn inset_panel<'a>(
    content: impl Into<Element<'a, Message>>,
    padding: [u16; 2],
) -> widget::Container<'a, Message, cosmic::Theme> {
    inset_panel_element(content.into(), padding)
}

fn inset_panel_element(
    content: Element<'_, Message>,
    padding: [u16; 2],
) -> widget::Container<'_, Message, cosmic::Theme> {
    widget::container(content)
        .padding(Padding::from(padding))
        .width(Length::Fill)
        .class(inset_surface_class())
}

// ============================================================================
// Typography & Tabular Numeral Primitives (Zero Wrap Jitter)
// ============================================================================

/// Renders secondary muted caption text colored via `ColorResolver`'s `secondary_text`.
#[inline]
pub(crate) fn muted_caption<'a, M: 'a>(text: impl Into<String>, color: Rgba8) -> Element<'a, M> {
    muted_caption_inner(text.into(), color)
}

fn muted_caption_inner<'a, M: 'a>(text: String, color: Rgba8) -> Element<'a, M> {
    widget::text::caption(text)
        .size(11.0)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

/// Renders a single-line, non-wrapping colored caption without extra container wrappers.
#[inline]
pub(crate) fn single_line_text<'a>(
    text: impl Into<String>,
    size_px: f32,
    color: Rgba8,
) -> Element<'a, Message> {
    single_line_text_inner(text.into(), size_px, color)
}

fn single_line_text_inner<'a>(text: String, size_px: f32, color: Rgba8) -> Element<'a, Message> {
    widget::text::caption(text)
        .size(size_px)
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

/// Renders a single-line, non-wrapping semibold label colored with `color`.
#[inline]
pub(crate) fn semibold_text<'a>(
    text: impl Into<String>,
    size_px: f32,
    color: Rgba8,
) -> Element<'a, Message> {
    semibold_text_inner(text.into(), size_px, color)
}

fn semibold_text_inner<'a>(text: String, size_px: f32, color: Rgba8) -> Element<'a, Message> {
    widget::text::caption(text)
        .size(size_px)
        .font(font::semibold())
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

/// Renders a single-line tabular monospace numeric readout (`font::mono()`, `Wrapping::None`).
#[inline]
pub(crate) fn tabular_value<'a>(
    text: impl Into<String>,
    size_px: f32,
    color: Rgba8,
) -> Element<'a, Message> {
    tabular_value_inner(text.into(), size_px, color)
}

fn tabular_value_inner<'a>(text: String, size_px: f32, color: Rgba8) -> Element<'a, Message> {
    widget::text::caption(text)
        .size(size_px)
        .font(font::mono())
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

/// Renders a prominent hero tabular monospace readout (`widget::text::title4` + `font::mono()`).
#[inline]
pub(crate) fn hero_metric<'a>(
    text: impl Into<String>,
    size_px: f32,
    color: Rgba8,
) -> Element<'a, Message> {
    hero_metric_inner(text.into(), size_px, color)
}

fn hero_metric_inner<'a>(text: String, size_px: f32, color: Rgba8) -> Element<'a, Message> {
    widget::text::title4(text)
        .size(size_px)
        .font(font::mono())
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

// ============================================================================
// Badges, Tag Pills & Semantic Severity Helpers
// ============================================================================

/// Renders a compact translucent status pill badge (e.g. `D3cold`, `Healthy`, `Balanced`, `Paused`).
#[inline]
pub(crate) fn status_badge<'a, M: 'a>(label: impl Into<String>, color: Rgba8) -> Element<'a, M> {
    status_badge_inner(label.into(), color)
}

fn status_badge_inner<'a, M: 'a>(label: String, color: Rgba8) -> Element<'a, M> {
    let tint = rgba8_to_color(color);
    widget::container(
        widget::text::caption(label)
            .size(10.5)
            .font(font::semibold())
            .wrapping(Wrapping::None)
            .class(theme::Text::Color(tint)),
    )
    .padding(Padding::from([2, 6]))
    .class(tinted_pill_container_class(color, 0.16, 0.32, 0.85))
    .into()
}

/// Renders a compact `9.5 px` monospace protocol/attribute tag pill (e.g. `NVMe`, `SATA`, `RO`).
#[inline]
pub(crate) fn mono_tag_pill<'a>(label: impl Into<String>, tint: Rgba8) -> Element<'a, Message> {
    mono_tag_pill_inner(label.into(), tint)
}

fn mono_tag_pill_inner<'a>(label: String, tint: Rgba8) -> Element<'a, Message> {
    widget::container(tabular_value_inner(label, 9.5, tint))
        .padding(Padding::from([1, 5]))
        .class(tinted_pill_container_class(tint, 0.12, 0.30, 0.80))
        .into()
}

/// Renders a semantic severity pill badge that maps `Normal` / `Warn` / `Critical` to its
/// corresponding status color.
#[inline]
#[allow(dead_code)]
pub(crate) fn severity_pill<'a>(
    label: impl Into<String>,
    severity: AlertSeverity,
    normal_color: Rgba8,
    warn_color: Rgba8,
    critical_color: Rgba8,
) -> Element<'a, Message> {
    let color = match severity {
        AlertSeverity::Normal => normal_color,
        AlertSeverity::Warn => warn_color,
        AlertSeverity::Critical => critical_color,
    };
    status_badge_inner(label.into(), color)
}

/// Renders a severity-tinted key-value metric pill (e.g. Overview thermal summary pills)
/// whose translucent fill and border escalate cleanly from `Normal` -> `Warn` -> `Critical`.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn tinted_metric_pill<'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    width: Length,
    severity: AlertSeverity,
    accent_color: Rgba8,
    label_color: Rgba8,
    value_color: Rgba8,
) -> Element<'a, Message> {
    tinted_metric_pill_inner(
        label.into(),
        value.into(),
        width,
        severity,
        accent_color,
        label_color,
        value_color,
    )
}

fn tinted_metric_pill_inner<'a>(
    label: String,
    value: String,
    width: Length,
    severity: AlertSeverity,
    accent_color: Rgba8,
    label_color: Rgba8,
    value_color: Rgba8,
) -> Element<'a, Message> {
    let (bg_alpha, border_alpha) = match severity {
        AlertSeverity::Normal => (0.10_f32, 0.26_f32),
        AlertSeverity::Warn => (0.16_f32, 0.54_f32),
        AlertSeverity::Critical => (0.22_f32, 0.72_f32),
    };

    let inner = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(single_line_text_inner(label, 10.5, label_color))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(tabular_value_inner(value, 10.5, value_color));

    widget::container(inner)
        .padding(Padding::from([3, 6]))
        .width(width)
        .class(tinted_pill_container_class(
            accent_color,
            bg_alpha,
            border_alpha,
            0.85,
        ))
        .into()
}

/// Resolves a semantic severity color against `ResolvedModuleColors` (`normal` for `Normal`).
pub(crate) const fn severity_color(
    severity: AlertSeverity,
    colors: ResolvedModuleColors,
    normal: Rgba8,
) -> Rgba8 {
    match severity {
        AlertSeverity::Normal => normal,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

/// Returns the optional Bento card border accent tint for an [`AlertSeverity`].
pub(crate) const fn severity_border(
    severity: AlertSeverity,
    colors: ResolvedModuleColors,
) -> Option<Rgba8> {
    match severity {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(colors.warn),
        AlertSeverity::Critical => Some(colors.critical),
    }
}

/// Resolves `normal`/`warn`/`critical` color while preserving user-defined `ColorSpec::Threshold`
/// gradients when `custom_threshold` is `true`.
pub(crate) const fn resolve_severity_color(
    normal: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return normal;
    }
    match severity {
        AlertSeverity::Normal => normal,
        AlertSeverity::Warn => warn,
        AlertSeverity::Critical => critical,
    }
}

/// Merges a module's per-module color override over the global override in `ThemeConfig`.
pub(crate) fn merged_module_override(theme: &ThemeConfig, module: ModuleId) -> ModuleColorOverride {
    theme.module_overrides.get(&module).map_or_else(
        || theme.global_override.clone(),
        |module_ov| module_ov.merge_over(&theme.global_override),
    )
}

/// Returns `true` when an optional [`ColorSpec`] is a user-defined threshold gradient.
pub(crate) const fn is_threshold_override(spec: Option<&ColorSpec>) -> bool {
    matches!(spec, Some(ColorSpec::Threshold { .. }))
}

// ============================================================================
// Key-Value Stat Rows, Metric Cells & Swatch Legends
// ============================================================================

/// Renders a standard two-column telemetry key-value row with muted left label (`11.0 px`)
/// and right-aligned tabular `font::mono()` readout (`11.5 px`).
#[inline]
#[allow(dead_code)]
pub(crate) fn stat_row<'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    label_color: Rgba8,
    value_color: Rgba8,
) -> Element<'a, Message> {
    stat_row_inner(label.into(), value.into(), label_color, value_color)
}

fn stat_row_inner<'a>(
    label: String,
    value: String,
    label_color: Rgba8,
    value_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(label)
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(label_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(tabular_value_inner(value, 11.5, value_color))
        .into()
}

/// Renders a compact single-line telemetry key-value row (`10.5 px` label + `10.5 px` or
/// `11.0 px` tabular mono value) with zero wrap jitter.
#[inline]
pub(crate) fn compact_stat_row<'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    label_color: Rgba8,
    value_color: Rgba8,
    value_size_px: f32,
) -> Element<'a, Message> {
    compact_stat_row_inner(
        label.into(),
        value.into(),
        label_color,
        value_color,
        value_size_px,
    )
}

fn compact_stat_row_inner<'a>(
    label: String,
    value: String,
    label_color: Rgba8,
    value_color: Rgba8,
    value_size_px: f32,
) -> Element<'a, Message> {
    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(single_line_text_inner(label, 10.5, label_color))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(tabular_value_inner(value, value_size_px, value_color))
        .into()
}

/// Renders two equal-width telemetry key-value rows side by side (`FillPortion(1)` each).
#[inline]
pub(crate) fn two_col_stat_row<'a>(
    left: (impl Into<String>, impl Into<String>, Rgba8),
    right: (impl Into<String>, impl Into<String>, Rgba8),
    label_color: Rgba8,
) -> Element<'a, Message> {
    two_col_stat_row_inner(
        (left.0.into(), left.1.into(), left.2),
        (right.0.into(), right.1.into(), right.2),
        label_color,
    )
}

fn two_col_stat_row_inner<'a>(
    left: (String, String, Rgba8),
    right: (String, String, Rgba8),
    label_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(14)
        .width(Length::Fill)
        .push(
            widget::container(stat_row_inner(left.0, left.1, label_color, left.2))
                .width(Length::FillPortion(1)),
        )
        .push(
            widget::container(stat_row_inner(right.0, right.1, label_color, right.2))
                .width(Length::FillPortion(1)),
        )
        .into()
}

/// Renders a two-column key-value row whose right-hand value is a semantic [`status_badge`].
#[inline]
pub(crate) fn badge_stat_row<'a>(
    label: impl Into<String>,
    badge_label: impl Into<String>,
    badge_color: Rgba8,
    label_color: Rgba8,
) -> Element<'a, Message> {
    badge_stat_row_inner(label.into(), badge_label.into(), badge_color, label_color)
}

fn badge_stat_row_inner<'a>(
    label: String,
    badge_label: String,
    badge_color: Rgba8,
    label_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(label)
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(label_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(status_badge_inner(badge_label, badge_color))
        .into()
}

/// Renders a compact label + optional tabular detail + right-aligned [`status_badge`] row
/// (e.g. Overview Memory ZRAM and swap topology rows).
#[inline]
pub(crate) fn metric_badge_row<'a>(
    label: impl Into<String>,
    detail_text: Option<String>,
    detail_color: Rgba8,
    badge_label: impl Into<String>,
    badge_color: Rgba8,
    label_color: Rgba8,
) -> Element<'a, Message> {
    metric_badge_row_inner(
        label.into(),
        detail_text,
        detail_color,
        badge_label.into(),
        badge_color,
        label_color,
    )
}

fn metric_badge_row_inner<'a>(
    label: String,
    detail_text: Option<String>,
    detail_color: Rgba8,
    badge_label: String,
    badge_color: Rgba8,
    label_color: Rgba8,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(single_line_text_inner(label, 10.5, label_color))
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(detail) = detail_text {
        row = row.push(tabular_value_inner(detail, 10.5, detail_color));
    }

    row.push(status_badge_inner(badge_label, badge_color))
        .into()
}

/// Renders a vertical stacked stat cell (`10.0 px` muted label over `11.5 px` mono value)
/// occupying `Length::FillPortion(1)` inside a multi-column metric strip.
#[inline]
pub(crate) fn stat_cell<'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    label_color: Rgba8,
    value_color: Rgba8,
) -> Element<'a, Message> {
    stat_cell_inner(label.into(), value.into(), label_color, value_color)
}

fn stat_cell_inner<'a>(
    label: String,
    value: String,
    label_color: Rgba8,
    value_color: Rgba8,
) -> Element<'a, Message> {
    widget::column::with_capacity(2)
        .spacing(1)
        .width(Length::FillPortion(1))
        .push(single_line_text_inner(label, 10.0, label_color))
        .push(tabular_value_inner(value, 11.5, value_color))
        .into()
}

/// Renders a 7×7 circular chart legend swatch dot (`is_track` renders an outlined track ring).
pub(crate) fn swatch_dot<'a>(color: Rgba8, is_track: bool) -> Element<'a, Message> {
    widget::container(widget::space())
        .width(Length::Fixed(7.0))
        .height(Length::Fixed(7.0))
        .padding(Padding::ZERO)
        .class(swatch_dot_container_class(color, is_track))
        .into()
}

/// Renders a swatch dot + label + spacer + right-aligned tabular monospace value row.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn swatch_legend_row<'a>(
    dot_color: Rgba8,
    is_track: bool,
    label: impl Into<String>,
    value: impl Into<String>,
    value_color: Rgba8,
    label_color: Rgba8,
    font_size: f32,
) -> Element<'a, Message> {
    swatch_legend_row_inner(
        dot_color,
        is_track,
        label.into(),
        value.into(),
        value_color,
        label_color,
        font_size,
    )
}

fn swatch_legend_row_inner<'a>(
    dot_color: Rgba8,
    is_track: bool,
    label: String,
    value: String,
    value_color: Rgba8,
    label_color: Rgba8,
    font_size: f32,
) -> Element<'a, Message> {
    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(swatch_dot(dot_color, is_track))
        .push(single_line_text_inner(label, font_size, label_color))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(tabular_value_inner(value, font_size, value_color))
        .into()
}

/// Renders a compact inline legend chip (solid swatch dot + `10.0 px` label).
#[inline]
pub(crate) fn swatch_label_chip<'a>(
    color: Rgba8,
    label: impl Into<String>,
    text_color: Rgba8,
) -> Element<'a, Message> {
    swatch_label_chip_inner(color, label.into(), text_color)
}

fn swatch_label_chip_inner<'a>(
    color: Rgba8,
    label: String,
    text_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(3)
        .push(swatch_dot(color, false))
        .push(single_line_text_inner(label, 10.0, text_color))
        .into()
}

// ============================================================================
// Inline Ratio Bars, Notice Cards & Segmented Selectors
// ============================================================================

/// Computes quantized `[0, 1000]` fill parts for [`inline_ratio_bar`].
pub(crate) fn ratio_bar_fill_parts(ratio: f32, min_visible_fill: bool) -> u16 {
    let clamped = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    if min_visible_fill {
        if clamped > 0.002 {
            ((clamped * f32::from(RATIO_BAR_PARTS)).round() as u16)
                .clamp(RATIO_BAR_MIN_VISIBLE_PARTS, RATIO_BAR_PARTS)
        } else {
            0
        }
    } else {
        (clamped * f32::from(RATIO_BAR_PARTS)).round() as u16
    }
}

/// Renders a lightweight Frosted-Glass-safe horizontal pill progress bar without needing
/// a `canvas::Cache` handle (used for DRM `fdinfo` engines, secondary batteries, and Wi-Fi signal).
pub(crate) fn inline_ratio_bar<'a>(
    ratio: f32,
    fill: Rgba8,
    track: Rgba8,
    height_px: f32,
    min_visible_fill: bool,
) -> Element<'a, Message> {
    let h = height_px.max(3.0);
    let radius = (h * 0.5).min(4.0);
    let filled_parts = ratio_bar_fill_parts(ratio, min_visible_fill);

    let fill_color = rgba8_to_color(fill);
    let track_base = rgba8_to_color(track);
    let track_color = Color {
        a: (track_base.a * 0.24).clamp(0.12, 0.36),
        ..track_base
    };

    let inner: Element<'a, Message> = if filled_parts == 0 {
        widget::space::horizontal().width(Length::Fill).into()
    } else if filled_parts >= RATIO_BAR_PARTS {
        widget::container(widget::space::horizontal().width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fixed(h))
            .class(solid_rounded_box_class(fill_color, radius))
            .into()
    } else {
        let rem_parts = RATIO_BAR_PARTS.saturating_sub(filled_parts);
        let fill_seg = widget::container(widget::space::horizontal().width(Length::Fill))
            .width(Length::FillPortion(filled_parts))
            .height(Length::Fixed(h))
            .class(solid_rounded_box_class(fill_color, radius));
        widget::row::with_capacity(2)
            .width(Length::Fill)
            .height(Length::Fixed(h))
            .push(fill_seg)
            .push(widget::space::horizontal().width(Length::FillPortion(rem_parts)))
            .into()
    };

    widget::container(inner)
        .width(Length::Fill)
        .height(Length::Fixed(h))
        .padding(Padding::ZERO)
        .class(solid_rounded_box_class(track_color, radius))
        .into()
}

/// Renders a Frosted-Glass-safe empty / unavailable / informational Bento notice card
/// with an optional status border accent (e.g. D3cold, no-sensor, or sandbox notices).
#[inline]
#[allow(dead_code)]
pub(crate) fn notice_card<'a>(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    secondary_color: Rgba8,
    accent_border: Option<Rgba8>,
) -> Element<'a, Message> {
    notice_card_inner(
        icon,
        icon_color,
        title.into(),
        subtitle.into(),
        secondary_color,
        accent_border,
    )
}

#[allow(dead_code)]
fn notice_card_inner<'a>(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: String,
    subtitle: String,
    secondary_color: Rgba8,
    accent_border: Option<Rgba8>,
) -> Element<'a, Message> {
    let col = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header_inner(icon, icon_color, title, None))
        .push(muted_caption_inner(subtitle, secondary_color));
    bento_card_element(col.into(), accent_border).into()
}

/// Renders a compact accessible segmented selector pill strip inside a Frosted-Glass track.
///
/// Each entry in `items` is `(value, visible_label, a11y_description)`.
#[allow(dead_code)]
pub(crate) fn segmented_pill_strip<'a, T: Copy + PartialEq>(
    items: &[(T, String, String)],
    active: T,
    on_select: impl Fn(T) -> Message,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(items.len())
        .align_y(Alignment::Center)
        .spacing(2);

    for (value, label, desc) in items {
        let is_active = *value == active;
        row = row.push(
            widget::button::custom(
                widget::text::caption(label.clone())
                    .size(10.5)
                    .font(if is_active {
                        font::semibold()
                    } else {
                        font::default()
                    })
                    .wrapping(Wrapping::None),
            )
            .name(label.clone())
            .description(desc.clone())
            .selected(is_active)
            .padding(Padding::from([2, 6]))
            .on_press(on_select(*value))
            .class(pill_button_class(is_active)),
        );
    }

    widget::container(row)
        .padding(Padding::from(1))
        .class(segmented_track_class())
        .into()
}

/// UTF-8 char-safe truncation appending `'…'` when `text` exceeds `max_chars`
/// (stripping any trailing whitespace immediately preceding the ellipsis).
pub(crate) fn truncate_ellipsis(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    while out.ends_with(char::is_whitespace) {
        out.pop();
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use pulse_config::{ColorResolver, PresetSwatch, PulseConfig, ThemeContext};

    use super::*;

    #[test]
    fn truncate_ellipsis_handles_ascii_and_multibyte_utf8() {
        assert_eq!(truncate_ellipsis("short", 10), "short");
        assert_eq!(truncate_ellipsis("exact", 5), "exact");
        assert_eq!(truncate_ellipsis("abcdef", 5), "abcd…");
        assert_eq!(truncate_ellipsis("café-temp°C", 6), "café-…");
        assert_eq!(truncate_ellipsis("anything", 0), "");
        assert_eq!(truncate_ellipsis("abc", 1), "…");
    }

    #[test]
    fn severity_helpers_map_all_tiers_and_respect_custom_threshold() {
        let cfg = PulseConfig::default();
        let resolver = ColorResolver::from_theme_config(ThemeContext::cosmic_dark(), &cfg.theme);
        let colors = resolver.resolve_module(ModuleId::Cpu, &cfg.theme, None);

        assert_eq!(
            severity_color(AlertSeverity::Normal, colors, colors.icon),
            colors.icon
        );
        assert_eq!(
            severity_color(AlertSeverity::Warn, colors, colors.icon),
            colors.warn
        );
        assert_eq!(
            severity_color(AlertSeverity::Critical, colors, colors.icon),
            colors.critical
        );

        assert_eq!(severity_border(AlertSeverity::Normal, colors), None);
        assert_eq!(
            severity_border(AlertSeverity::Warn, colors),
            Some(colors.warn)
        );
        assert_eq!(
            severity_border(AlertSeverity::Critical, colors),
            Some(colors.critical)
        );

        assert_eq!(
            resolve_severity_color(
                colors.icon,
                colors.warn,
                colors.critical,
                AlertSeverity::Critical,
                true,
            ),
            colors.icon,
            "custom threshold override must preserve normal gradient output"
        );
        assert_eq!(
            resolve_severity_color(
                colors.icon,
                colors.warn,
                colors.critical,
                AlertSeverity::Warn,
                false,
            ),
            colors.warn
        );
    }

    #[test]
    fn merged_module_override_merges_module_over_global_and_detects_threshold_spec() {
        let mut theme = ThemeConfig::default();
        theme.global_override.icon = Some(ColorSpec::Preset(PresetSwatch::Accent));
        theme.global_override.primary_text = Some(ColorSpec::Threshold {
            normal: Rgba8::rgb(10, 200, 100),
            warn: Rgba8::rgb(240, 180, 0),
            critical: Rgba8::rgb(230, 50, 50),
            mode: pulse_config::ThresholdMode::Step,
        });
        theme.module_overrides.insert(
            ModuleId::Gpu,
            ModuleColorOverride {
                icon: Some(ColorSpec::CustomHex(Rgba8::rgb(100, 150, 250))),
                ..ModuleColorOverride::default()
            },
        );

        let merged = merged_module_override(&theme, ModuleId::Gpu);
        assert_eq!(
            merged.icon,
            Some(ColorSpec::CustomHex(Rgba8::rgb(100, 150, 250)))
        );
        assert!(is_threshold_override(merged.primary_text.as_ref()));
        assert!(!is_threshold_override(merged.icon.as_ref()));
    }

    #[test]
    fn ratio_bar_fill_parts_clamps_nan_and_enforces_min_visible_fill() {
        assert_eq!(ratio_bar_fill_parts(f32::NAN, false), 0);
        assert_eq!(ratio_bar_fill_parts(-0.5, false), 0);
        assert_eq!(ratio_bar_fill_parts(1.8, false), RATIO_BAR_PARTS);
        assert_eq!(ratio_bar_fill_parts(0.5, false), 500);

        assert_eq!(ratio_bar_fill_parts(0.001, true), 0);
        assert_eq!(
            ratio_bar_fill_parts(0.005, true),
            RATIO_BAR_MIN_VISIBLE_PARTS
        );
        assert_eq!(ratio_bar_fill_parts(1.0, true), RATIO_BAR_PARTS);
    }
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Top-Bar Composer settings sub-tab (`SettingsTab::TopBar`).
//!
//! Organized into focused sub-modules:
//! - [`preview`]: Live inert Mini-Preview Strip + Panel Space Budget Visualizer
//! - [`presets`]: 5 one-click [`pulse_config::LayoutPreset`] cards with width indicators
//! - [`module_list`]: Priority-ordered module list, `Hidden — no space` status badges, and pickers
//! - [`editors`]: Expandable per-item Granular Sub-Field Editors (all 7 pill structs + separators)
//! - [`global_controls`]: Global panel style, corner radius, padding, font scale, and click behavior

mod editors;
mod global_controls;
pub(crate) mod module_list;
pub(crate) mod presets;
pub(crate) mod preview;
#[cfg(test)]
mod tests;

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{ColorResolver, ColorSpec, PresetSwatch, PulseConfig, Rgba8};

use super::{SettingsContext, SettingsMessage};

#[allow(unused_imports)]
pub(crate) use module_list::{count_enabled_pills, is_hwmon_sensor_in_bar, item_subtitle};
#[allow(unused_imports)]
pub(crate) use presets::matching_layout_preset;
#[allow(unused_imports)]
pub(crate) use preview::{DEFAULT_PREVIEW_BUDGET_PX, SpaceBudgetSummary, preview_space_budget};

/// Resolved WCAG-guarded semantic palette colors shared across Top-Bar Composer cards.
#[derive(Debug, Clone, Copy)]
pub(super) struct TopBarColors {
    pub(super) accent: Rgba8,
    pub(super) ok: Rgba8,
    pub(super) warn: Rgba8,
    pub(super) secondary: Rgba8,
}

/// Renders the Top-Bar Composer settings section inside `416 px` inner popover width.
pub(crate) fn view<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let resolver = ColorResolver::from_theme_config(ctx.popup_theme_ctx, &ctx.config.theme);
    let colors = TopBarColors {
        accent: resolve_guarded(&resolver, ctx.config, PresetSwatch::Accent),
        ok: resolve_guarded(&resolver, ctx.config, PresetSwatch::Ok),
        warn: resolve_guarded(&resolver, ctx.config, PresetSwatch::Warn),
        secondary: resolve_guarded(&resolver, ctx.config, PresetSwatch::SecondaryText),
    };
    let budget = preview::preview_space_budget(ctx);

    widget::column::with_capacity(4)
        .spacing(8)
        .width(Length::Fill)
        .push(preview::render_preview_card(ctx, &budget, colors))
        .push(presets::render_presets_card(ctx, &budget, colors))
        .push(module_list::render_modules_card(ctx, &budget, colors))
        .push(global_controls::render_global_controls_card(ctx, colors))
        .into()
}

pub(super) fn resolve_guarded(
    resolver: &ColorResolver,
    config: &PulseConfig,
    swatch: PresetSwatch,
) -> Rgba8 {
    let spec = ColorSpec::Preset(swatch);
    if config.theme.contrast_guard_enabled {
        resolver.resolve_with_contrast_guard(
            &spec,
            None,
            resolver.theme().bg_base,
            f64::from(config.theme.effective_min_contrast_ratio()),
        )
    } else {
        resolver.resolve(&spec, None)
    }
}

pub(super) fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

pub(super) fn optional_text_from_input(raw: String) -> Option<String> {
    if raw.is_empty() { None } else { Some(raw) }
}

// ============================================================================
// Shared Frosted-Glass & High-Contrast Sub-Widgets
// ============================================================================

/// Compact shrink-to-fit pill button for inline toolbars and trailing actions.
pub(super) fn chip_button<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_desc: impl Into<String>,
    on_press: SettingsMessage,
) -> widget::Button<'a, SettingsMessage> {
    let text = label.into();
    widget::button::custom(
        widget::container(
            widget::text::caption(text.clone())
                .size(10.5)
                .font(if active {
                    font::semibold()
                } else {
                    font::default()
                })
                .wrapping(Wrapping::None),
        )
        .width(Length::Shrink)
        .align_x(Horizontal::Center),
    )
    .name(text)
    .description(a11y_desc.into())
    .selected(active)
    .padding(Padding::from([3, 7]))
    .on_press(on_press)
    .class(chip_button_class(active))
}

/// Equal-portion segmented pill button with horizontally centered label text.
pub(super) fn fill_chip_button<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_desc: impl Into<String>,
    on_press: SettingsMessage,
) -> widget::Button<'a, SettingsMessage> {
    let text = label.into();
    widget::button::custom(
        widget::container(
            widget::text::caption(text.clone())
                .size(10.5)
                .font(if active {
                    font::semibold()
                } else {
                    font::default()
                })
                .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .align_x(Horizontal::Center),
    )
    .name(text)
    .description(a11y_desc.into())
    .selected(active)
    .width(Length::FillPortion(1))
    .padding(Padding::from([4, 6]))
    .on_press(on_press)
    .class(chip_button_class(active))
}

/// Equal-portion toggle pill button used inside granular item editors.
pub(super) fn toggle_chip<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_desc: impl Into<String>,
    on_press: SettingsMessage,
) -> widget::Button<'a, SettingsMessage> {
    fill_chip_button(label, active, a11y_desc, on_press)
}

/// Compact square-ish glyph button for Up/Down priority reordering and Remove actions.
pub(super) fn small_icon_button<'a>(
    glyph: &'static str,
    enabled: bool,
    danger: bool,
    a11y_desc: impl Into<String>,
    on_press: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let mut btn = widget::button::custom(
        widget::text::caption(glyph)
            .size(11.0)
            .font(font::semibold())
            .wrapping(Wrapping::None),
    )
    .name(glyph)
    .description(a11y_desc.into())
    .padding(Padding::from([3, 6]))
    .class(small_action_button_class(danger));

    if enabled {
        btn = btn.on_press(on_press);
    }
    btn.into()
}

/// Frosted-Glass-safe nested inset container used for module rows, pickers, and inline notices.
pub(super) fn nested_panel<'a>(
    content: impl Into<Element<'a, SettingsMessage>>,
    highlighted: bool,
) -> Element<'a, SettingsMessage> {
    nested_panel_with_border(content, highlighted, None)
}

/// Nested inset container with optional semantic accent/warning border tint (e.g. shed modules).
pub(super) fn nested_panel_with_border<'a>(
    content: impl Into<Element<'a, SettingsMessage>>,
    highlighted: bool,
    border_accent: Option<Rgba8>,
) -> Element<'a, SettingsMessage> {
    widget::container(content)
        .padding(Padding::from([6, 8]))
        .width(Length::Fill)
        .class(theme::Container::custom(move |theme| {
            nested_panel_style(theme, highlighted, border_accent)
        }))
        .into()
}

fn nested_panel_style(
    theme: &cosmic::Theme,
    highlighted: bool,
    border_accent: Option<Rgba8>,
) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if cosmic.is_high_contrast {
        base
    } else if theme.transparent {
        Color {
            a: base.a.min(if highlighted { 0.44 } else { 0.30 }),
            ..base
        }
    } else {
        base.scale_alpha(if highlighted { 0.72 } else { 0.50 })
    };
    let border = if let Some(accent_rgba) = border_accent {
        let c = crate::widgets::rgba8_to_color(accent_rgba);
        if cosmic.is_high_contrast {
            c
        } else {
            c.scale_alpha(0.60)
        }
    } else if highlighted {
        Color::from(cosmic.accent.base).scale_alpha(if cosmic.is_high_contrast {
            1.0
        } else {
            0.65
        })
    } else if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.38)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointerState {
    Idle,
    Hovered,
    Pressed,
}

fn chip_button_style(
    active: bool,
    focused: bool,
    theme: &cosmic::Theme,
    pointer: PointerState,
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
        } else if cosmic.is_high_contrast {
            Color::from(bg_layer.divider)
        } else {
            Color::from(cosmic.accent.base)
        };
    } else {
        let fill = match pointer {
            PointerState::Pressed => Color::from(comp.pressed),
            PointerState::Hovered => Color::from(comp.hover),
            PointerState::Idle if cosmic.is_high_contrast => Color::from(comp.base),
            PointerState::Idle if theme.transparent => {
                let base = Color::from(comp.base);
                Color {
                    a: base.a.min(0.48),
                    ..base
                }
            }
            PointerState::Idle => Color::from(comp.base).scale_alpha(0.75),
        };
        let border = if focused {
            Color::from(cosmic.accent.base)
        } else if cosmic.is_high_contrast {
            Color::from(bg_layer.divider)
        } else {
            let alpha = if pointer == PointerState::Idle {
                0.45
            } else {
                0.80
            };
            Color::from(bg_layer.divider).scale_alpha(alpha)
        };
        s.background = Some(Background::Color(fill));
        s.text_color = Some(comp.on.into());
        s.icon_color = Some(comp.on.into());
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = border;
    }
    s
}

pub(super) fn chip_button_class(active: bool) -> theme::Button {
    theme::Button::Custom {
        active: Box::new(move |focused, theme| {
            chip_button_style(active, focused, theme, PointerState::Idle)
        }),
        disabled: Box::new(move |theme| {
            let mut style = chip_button_style(active, false, theme, PointerState::Idle);
            if let Some(c) = style.text_color {
                style.text_color = Some(c.scale_alpha(0.45));
            }
            style
        }),
        hovered: Box::new(move |focused, theme| {
            chip_button_style(active, focused, theme, PointerState::Hovered)
        }),
        pressed: Box::new(move |focused, theme| {
            chip_button_style(active, focused, theme, PointerState::Pressed)
        }),
    }
}

fn small_action_button_style(
    danger: bool,
    focused: bool,
    theme: &cosmic::Theme,
    pointer: PointerState,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let comp = &bg_layer.component;
    let engaged = pointer != PointerState::Idle;

    let fill = if danger && engaged {
        let alpha = if pointer == PointerState::Pressed {
            0.35
        } else {
            0.22
        };
        Color::from(cosmic.destructive.base).scale_alpha(alpha)
    } else {
        match pointer {
            PointerState::Pressed => Color::from(comp.pressed),
            PointerState::Hovered => Color::from(comp.hover),
            PointerState::Idle if cosmic.is_high_contrast => Color::from(comp.base),
            PointerState::Idle if theme.transparent => {
                let base = Color::from(comp.base);
                Color {
                    a: base.a.min(0.40),
                    ..base
                }
            }
            PointerState::Idle => Color::from(comp.base).scale_alpha(0.65),
        }
    };

    let text_color = if danger && engaged {
        Color::from(cosmic.destructive.base)
    } else {
        Color::from(comp.on)
    };

    let border = if focused {
        Color::from(cosmic.accent.base)
    } else if danger && engaged {
        Color::from(cosmic.destructive.base).scale_alpha(0.65)
    } else if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.40)
    };

    let mut s = widget::button::Style::new();
    s.background = Some(Background::Color(fill));
    s.text_color = Some(text_color);
    s.icon_color = Some(text_color);
    s.border_radius = cosmic.corner_radii.radius_xs.into();
    s.border_width = if focused { 1.5 } else { 1.0 };
    s.border_color = border;
    s
}

fn small_action_button_class(danger: bool) -> theme::Button {
    theme::Button::Custom {
        active: Box::new(move |focused, theme| {
            small_action_button_style(danger, focused, theme, PointerState::Idle)
        }),
        disabled: Box::new(move |theme| {
            let mut style = small_action_button_style(danger, false, theme, PointerState::Idle);
            if let Some(c) = style.text_color {
                style.text_color = Some(c.scale_alpha(0.30));
            }
            style
        }),
        hovered: Box::new(move |focused, theme| {
            small_action_button_style(danger, focused, theme, PointerState::Hovered)
        }),
        pressed: Box::new(move |focused, theme| {
            small_action_button_style(danger, focused, theme, PointerState::Pressed)
        }),
    }
}

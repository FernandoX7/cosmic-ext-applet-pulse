// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Flatpak sandbox detection (cached once via [`OnceLock`]) and reusable subtle
//! COSMIC Frosted-Glass-safe inline notice banner for detail tabs.

use std::path::Path;
use std::sync::OnceLock;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{ColorResolver, ColorSpec, PresetSwatch, PulseConfig, Rgba8};

use crate::applet::Message;
use crate::widgets::{bento_container_style, rgba8_to_color};

/// Standard headline rendered by [`flatpak_banner`] inside Flatpak-restricted tabs.
pub(crate) const FLATPAK_BANNER_HEADLINE: &str = "Isolated inside Flatpak — use System Monitor or the native `.deb` for full host process/mount inspection";

/// Process-lifetime cache for Flatpak sandbox detection so UI views never stat `/.flatpak-info` per frame.
static IN_FLATPAK: OnceLock<bool> = OnceLock::new();

/// Pure helper evaluating whether either Flatpak sandbox indicator is present.
pub(crate) const fn detect_flatpak(has_flatpak_id_env: bool, has_flatpak_info_file: bool) -> bool {
    has_flatpak_id_env || has_flatpak_info_file
}

/// Returns `true` when Pulse is executing inside a Flatpak sandbox (`FLATPAK_ID` or `/.flatpak-info`),
/// detected once and cached for the lifetime of the process via [`OnceLock`].
pub(crate) fn is_flatpak() -> bool {
    *IN_FLATPAK.get_or_init(|| {
        detect_flatpak(
            std::env::var_os("FLATPAK_ID").is_some(),
            Path::new("/.flatpak-info").exists(),
        )
    })
}

/// Sanitizes an optional contextual detail line for [`flatpak_banner`].
fn normalize_detail(context_detail: Option<&str>) -> Option<&str> {
    context_detail.map(str::trim).filter(|s| !s.is_empty())
}

fn resolve_guarded_swatch(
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

/// Renders a subtle COSMIC Frosted-Glass-safe inline banner informing Flatpak users of
/// sandbox isolation, with an optional tab-specific `context_detail` line and a one-click
/// accessible "Open System Monitor" button wired to [`Message::LaunchSystemMonitor`].
#[allow(dead_code)]
pub(crate) fn flatpak_banner<'a>(
    context_detail: Option<&'a str>,
    resolver: &ColorResolver,
    config: &PulseConfig,
) -> Element<'a, Message> {
    let warn_color = resolve_guarded_swatch(resolver, config, PresetSwatch::Warn);
    let secondary_color = resolve_guarded_swatch(resolver, config, PresetSwatch::SecondaryText);
    let detail = normalize_detail(context_detail);

    let headline = widget::text::caption(FLATPAK_BANNER_HEADLINE)
        .size(11.0)
        .font(font::semibold());

    let monitor_btn = widget::button::custom(
        widget::text::caption("Open System Monitor")
            .size(11.0)
            .font(font::semibold())
            .wrapping(Wrapping::None),
    )
    .name("Open System Monitor")
    .description("Launch COSMIC System Monitor on the host for full process and mount inspection")
    .on_press(Message::LaunchSystemMonitor)
    .padding(Padding::from([4, 8]))
    .class(banner_button_class(warn_color));

    let action_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(widget::space::horizontal().width(Length::Fill))
        .push(monitor_btn);

    let mut col = widget::column::with_capacity(if detail.is_some() { 3 } else { 2 })
        .spacing(5)
        .width(Length::Fill)
        .push(headline);

    if let Some(extra) = detail {
        col = col.push(
            widget::text::caption(extra)
                .size(10.5)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        );
    }

    col = col.push(action_row);

    widget::container(col)
        .padding(Padding::from([8, 10]))
        .width(Length::Fill)
        .class(theme::Container::custom(move |theme| {
            let mut style = bento_container_style(theme, Some(warn_color));
            let warn = rgba8_to_color(warn_color);
            if !theme.cosmic().is_high_contrast {
                style.border = Border {
                    color: warn.scale_alpha(0.42),
                    width: 1.0,
                    radius: theme.cosmic().corner_radii.radius_s.into(),
                };
            }
            style
        }))
        .into()
}

fn banner_button_class(accent_color: Rgba8) -> theme::Button {
    let accent = rgba8_to_color(accent_color);
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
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
                a: base.a.min(0.55),
                ..base
            }
        } else {
            Color::from(comp.base).scale_alpha(0.85)
        };

        let border_color = if focused {
            Color::from(cosmic.accent.base)
        } else if cosmic.is_high_contrast {
            accent
        } else {
            accent.scale_alpha(if hovered { 0.85 } else { 0.50 })
        };

        let mut s = widget::button::Style::new();
        s.background = Some(Background::Color(fill));
        s.text_color = Some(comp.on.into());
        s.icon_color = Some(comp.on.into());
        s.border_radius = cosmic.corner_radii.radius_xs.into();
        s.border_width = if focused { 1.5 } else { 1.0 };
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

#[cfg(test)]
mod tests {
    use pulse_config::ThemeContext;

    use super::*;

    #[test]
    fn detect_flatpak_truth_table() {
        assert!(!detect_flatpak(false, false));
        assert!(detect_flatpak(true, false));
        assert!(detect_flatpak(false, true));
        assert!(detect_flatpak(true, true));
    }

    #[test]
    fn normalize_detail_trims_and_ignores_blank_strings() {
        assert_eq!(normalize_detail(None), None);
        assert_eq!(normalize_detail(Some("")), None);
        assert_eq!(normalize_detail(Some("   \t\n  ")), None);
        assert_eq!(
            normalize_detail(Some("  Host mounts hidden  ")),
            Some("Host mounts hidden")
        );
    }

    #[test]
    fn flatpak_banner_constructs_cleanly_with_and_without_detail() {
        let config = PulseConfig::default();
        let resolver = ColorResolver::from_theme_config(ThemeContext::cosmic_dark(), &config.theme);
        let _without_detail = flatpak_banner(None, &resolver, &config);
        let _with_detail = flatpak_banner(
            Some("Host /proc process list is restricted to this sandbox."),
            &resolver,
            &config,
        );
        assert!(FLATPAK_BANNER_HEADLINE.contains("Isolated inside Flatpak"));
        assert!(FLATPAK_BANNER_HEADLINE.contains(".deb"));
    }
}

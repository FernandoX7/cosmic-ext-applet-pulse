// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Popover header bar, Pop!_OS Power Profile pill badge, Pause/Resume freeze toggle,
//! Settings/Close controls, and single-row 8-tab navigation bar.

use std::rc::Rc;
use std::sync::LazyLock;
use std::time::Duration;

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding, Shadow, Vector};
use cosmic::{Element, font, theme, widget};
use pulse_config::{ColorResolver, PresetSwatch, PulseConfig, Rgba8, TabId, ThemeContext};
use pulse_telemetry::{PowerProfile, SystemSnapshot};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::widgets::{rgba8_to_color, status_badge, tinted_icon};

/// Maximum display characters for an unrecognized `PowerProfile::Other` label before truncation.
const MAX_CUSTOM_PROFILE_CHARS: usize = 14;

/// Placement for header action tooltips (`Pause`, `Settings`, `Close`).
///
/// Positioned to the left of the right-aligned control cluster so tooltips float inside the
/// open header whitespace without obscuring the 8-tab navigation strip below or clamping over
/// the hovered button against the top popover edge.
pub(crate) const HEADER_TOOLTIP_POSITION: widget::tooltip::Position =
    widget::tooltip::Position::Left;

/// Logical pixel gap between a header control button and its floating tooltip bubble.
pub(crate) const HEADER_TOOLTIP_GAP_PX: f32 = 6.0;

/// Hover delay before displaying header tooltips so moving the pointer from the top row down
/// to the tab bar does not flash transient tooltip bubbles.
const HEADER_TOOLTIP_DELAY_MS: u64 = 300;

/// Clean-room 16×16 monochrome pause icon (`||`) for the header freeze toggle.
const PAUSE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <rect x="4" y="3" width="2.8" height="10" rx="0.9" fill="#232323"/>
  <rect x="9.2" y="3" width="2.8" height="10" rx="0.9" fill="#232323"/>
</svg>"##;

/// Clean-room 16×16 monochrome play/resume icon (`▶`) for the paused header state.
const PLAY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <path d="M4.75 3.35L12.5 8L4.75 12.65V3.35Z" fill="#232323" stroke="#232323" stroke-width="1.1" stroke-linejoin="round"/>
</svg>"##;

/// Clean-room 16×16 monochrome settings gear icon (`⚙`) for the header Settings shortcut.
const SETTINGS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <circle cx="8" cy="8" r="2.35" stroke="#232323" stroke-width="1.35"/>
  <path d="M8 2.1V3.55M8 12.45V13.9M2.1 8H3.55M12.45 8H13.9M3.83 3.83L4.86 4.86M11.14 11.14L12.17 12.17M12.17 3.83L11.14 4.86M4.86 11.14L3.83 12.17" stroke="#232323" stroke-width="1.45" stroke-linecap="round"/>
  <circle cx="8" cy="8" r="4.55" stroke="#232323" stroke-width="1.25"/>
</svg>"##;

/// Clean-room 16×16 monochrome close cross icon (`×`) for the header close button.
const CLOSE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <path d="M4.25 4.25L11.75 11.75M11.75 4.25L4.25 11.75" stroke="#232323" stroke-width="1.5" stroke-linecap="round"/>
</svg>"##;

static HANDLE_PAUSE: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(PAUSE_SVG).symbolic(true));
static HANDLE_PLAY: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(PLAY_SVG).symbolic(true));
static HANDLE_SETTINGS: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(SETTINGS_SVG).symbolic(true));
static HANDLE_CLOSE: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(CLOSE_SVG).symbolic(true));

/// All 8 telemetry navigation tabs in presentation order: `(tab_id, width_portion)`.
///
/// Proportions are tuned for the `416 px` inner popover width (`440 px` minus `24 px` padding)
/// so every tab label stays on a single line (`Wrapping::None`) with zero clipping.
pub(crate) const HEADER_TABS: &[(TabId, u16)] = &[
    (TabId::Overview, 62),
    (TabId::Cpu, 32),
    (TabId::Gpu, 32),
    (TabId::Sensors, 58),
    (TabId::Storage, 57),
    (TabId::Memory, 59),
    (TabId::Network, 36),
    (TabId::Power, 49),
];

/// Returns the localized header tab label for `tab_id`.
pub(crate) fn header_tab_label(tab_id: TabId) -> String {
    match tab_id {
        TabId::Overview => fl!("header-tab-overview"),
        TabId::Cpu => fl!("header-tab-cpu"),
        TabId::Gpu => fl!("header-tab-gpu"),
        TabId::Sensors => fl!("header-tab-fans"),
        TabId::Storage => fl!("header-tab-storage"),
        TabId::Memory => fl!("header-tab-memory"),
        TabId::Network => fl!("header-tab-net"),
        TabId::Power => fl!("header-tab-power"),
        TabId::Settings => fl!("header-settings-name"),
    }
}

/// Read-only view properties passed from `popup::view_popup` to [`view`].
#[derive(Debug)]
pub(crate) struct HeaderProps<'a> {
    pub(crate) config: &'a PulseConfig,
    pub(crate) snapshot: Option<&'a SystemSnapshot>,
    pub(crate) theme_ctx: ThemeContext,
    pub(crate) active_tab: TabId,
    pub(crate) paused: bool,
}

/// Renders the Pulse popover header row and Frosted-Glass-safe 8-tab navigation strip.
pub(crate) fn view<'a>(props: &HeaderProps<'a>) -> Element<'a, Message> {
    let resolver = ColorResolver::from_theme_config(props.theme_ctx, &props.config.theme);
    let top_row = render_top_row(props, &resolver);
    let tab_bar = render_tab_bar(props.active_tab);

    widget::column::with_capacity(2)
        .spacing(8)
        .width(Length::Fill)
        .push(top_row)
        .push(tab_bar)
        .into()
}

/// Formats a [`PowerProfile`] into its concise pill badge label (`"Performance"`, `"Balanced"`,
/// `"Battery"` on laptops or `"Power Saver"` on desktops/VMs, or a bounded custom profile name).
pub(crate) fn power_profile_badge_text_for_host(
    profile: &PowerProfile,
    has_battery: bool,
) -> Option<String> {
    match profile {
        PowerProfile::Performance => Some(fl!("header-power-profile-performance")),
        PowerProfile::Balanced => Some(fl!("header-power-profile-balanced")),
        PowerProfile::Battery => Some(if has_battery {
            fl!("header-power-profile-battery")
        } else {
            fl!("header-power-profile-power-saver")
        }),
        PowerProfile::Other(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return None;
            }
            if trimmed.chars().count() <= MAX_CUSTOM_PROFILE_CHARS {
                Some(trimmed.to_owned())
            } else {
                let mut truncated: String = trimmed
                    .chars()
                    .take(MAX_CUSTOM_PROFILE_CHARS.saturating_sub(1))
                    .collect();
                truncated.push('…');
                Some(truncated)
            }
        }
    }
}

/// Formats a [`PowerProfile`] assuming a battery-equipped host (convenience wrapper).
#[cfg(test)]
pub(crate) fn power_profile_badge_text(profile: &PowerProfile) -> Option<String> {
    power_profile_badge_text_for_host(profile, true)
}

/// Maps a [`PowerProfile`] to its semantic palette swatch for the header pill badge.
const fn power_profile_swatch(profile: &PowerProfile) -> PresetSwatch {
    match profile {
        PowerProfile::Performance => PresetSwatch::Warn,
        PowerProfile::Balanced => PresetSwatch::Accent,
        PowerProfile::Battery => PresetSwatch::Ok,
        PowerProfile::Other(_) => PresetSwatch::SecondaryText,
    }
}

fn resolve_guarded_swatch(
    resolver: &ColorResolver,
    config: &PulseConfig,
    swatch: PresetSwatch,
) -> Rgba8 {
    let spec = pulse_config::ColorSpec::Preset(swatch);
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

fn render_top_row<'a>(props: &HeaderProps<'a>, resolver: &ColorResolver) -> Element<'a, Message> {
    let brand_accent = resolve_guarded_swatch(resolver, props.config, PresetSwatch::Accent);
    let warn_color = resolve_guarded_swatch(resolver, props.config, PresetSwatch::Warn);

    let brand_icon = tinted_icon(PulseIcon::Pulse, brand_accent, 18.0);
    let title = widget::text::title4(fl!("app-name")).wrapping(Wrapping::None);

    let mut row = widget::row::with_capacity(7)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(brand_icon)
        .push(title);

    let has_battery = props
        .snapshot
        .is_some_and(|s| s.power.batteries.iter().any(|b| b.present));
    if let Some(profile) = props.snapshot.and_then(|s| s.power.active_profile.as_ref())
        && let Some(label) = power_profile_badge_text_for_host(profile, has_battery)
    {
        let badge_color =
            resolve_guarded_swatch(resolver, props.config, power_profile_swatch(profile));
        row = row.push(status_badge(label, badge_color));
    }

    row = row.push(widget::space::horizontal().width(Length::Fill));

    let pause_ctrl = render_pause_toggle(props.paused, warn_color);
    let settings_ctrl = render_settings_button(props.active_tab == TabId::Settings);
    let close_ctrl = render_close_button();

    let controls = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4)
        .push(pause_ctrl)
        .push(settings_ctrl)
        .push(close_ctrl);

    row.push(controls).into()
}

fn render_pause_toggle<'a>(paused: bool, warn_color: Rgba8) -> Element<'a, Message> {
    let (icon_handle, label, a11y_name, a11y_desc, tooltip_text) = if paused {
        (
            HANDLE_PLAY.clone(),
            fl!("common-paused"),
            fl!("header-pause-resume-name"),
            fl!("header-pause-resume-desc"),
            fl!("header-pause-resume-tooltip"),
        )
    } else {
        (
            HANDLE_PAUSE.clone(),
            fl!("common-pause"),
            fl!("header-pause-name"),
            fl!("header-pause-desc"),
            fl!("header-pause-tooltip"),
        )
    };

    let icon_widget: Element<'a, Message> = if paused {
        let tint = rgba8_to_color(warn_color);
        widget::icon(icon_handle)
            .width(Length::Fixed(11.0))
            .height(Length::Fixed(11.0))
            .class(theme::Svg::Custom(Rc::new(move |_theme| {
                cosmic::iced::widget::svg::Style { color: Some(tint) }
            })))
            .into()
    } else {
        widget::icon(icon_handle)
            .width(Length::Fixed(11.0))
            .height(Length::Fixed(11.0))
            .into()
    };

    let text_widget = widget::text::caption(label)
        .size(11.0)
        .font(if paused {
            font::semibold()
        } else {
            font::default()
        })
        .wrapping(Wrapping::None);

    let content = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(4)
        .push(icon_widget)
        .push(text_widget);

    let btn = widget::button::custom(content)
        .name(a11y_name)
        .description(a11y_desc)
        .selected(paused)
        .padding(Padding::from([4, 8]))
        .on_press(Message::TogglePause)
        .class(pause_button_class(paused, warn_color));

    header_tooltip(btn, tooltip_text)
}

fn render_settings_button<'a>(is_active: bool) -> Element<'a, Message> {
    let icon = widget::icon(HANDLE_SETTINGS.clone())
        .width(Length::Fixed(14.0))
        .height(Length::Fixed(14.0));

    let btn = widget::button::custom(icon)
        .name(fl!("header-settings-name"))
        .description(if is_active {
            fl!("header-settings-desc-active")
        } else {
            fl!("header-settings-desc")
        })
        .selected(is_active)
        .padding(Padding::from([5, 6]))
        .on_press(Message::OpenSettings)
        .class(header_icon_button_class(is_active));

    let tip = if is_active {
        fl!("header-settings-tooltip-active")
    } else {
        fl!("header-settings-tooltip")
    };
    header_tooltip(btn, tip)
}

fn render_close_button<'a>() -> Element<'a, Message> {
    let icon = widget::icon(HANDLE_CLOSE.clone())
        .width(Length::Fixed(14.0))
        .height(Length::Fixed(14.0));

    let btn = widget::button::custom(icon)
        .name(fl!("header-close-name"))
        .description(fl!("header-close-desc"))
        .padding(Padding::from([5, 6]))
        .on_press(Message::ClosePopup)
        .class(header_icon_button_class(false));

    header_tooltip(btn, fl!("header-close-tooltip"))
}

fn header_tooltip<'a>(
    content: impl Into<Element<'a, Message>>,
    tip: String,
) -> Element<'a, Message> {
    widget::tooltip(
        content,
        widget::text::caption(tip)
            .size(11.0)
            .wrapping(Wrapping::None),
        HEADER_TOOLTIP_POSITION,
    )
    .gap(HEADER_TOOLTIP_GAP_PX)
    .padding(6)
    .delay(Duration::from_millis(HEADER_TOOLTIP_DELAY_MS))
    .snap_within_viewport(true)
    .class(theme::Container::custom(header_tooltip_container_style))
    .into()
}

fn header_tooltip_container_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let solid = cosmic.background(false);
    let border_color = if cosmic.is_high_contrast {
        Color::from(solid.divider)
    } else {
        Color::from(solid.divider).scale_alpha(0.75)
    };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(Color::from(solid.base))),
        text_color: Some(Color::from(solid.on)),
        icon_color: Some(Color::from(solid.on)),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: cosmic.corner_radii.radius_xs.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if cosmic.is_dark { 0.35 } else { 0.16 }),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
        snap: true,
    }
}

fn render_tab_bar<'a>(active_tab: TabId) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(HEADER_TABS.len())
        .align_y(Alignment::Center)
        .spacing(2)
        .width(Length::Fill);

    for &(tab_id, portion) in HEADER_TABS {
        let is_active = tab_id == active_tab;
        let label = header_tab_label(tab_id);
        let label_text = widget::text::caption(label.clone())
            .size(11.0)
            .font(if is_active {
                font::semibold()
            } else {
                font::default()
            })
            .wrapping(Wrapping::None);

        let desc = if is_active {
            fl!("header-tab-desc-selected", label = label.as_str())
        } else {
            fl!("header-tab-desc-switch", label = label.as_str())
        };
        let btn = widget::button::custom(
            widget::container(label_text)
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        )
        .name(label)
        .description(desc)
        .selected(is_active)
        .width(Length::FillPortion(portion))
        .padding(Padding::from([5, 2]))
        .on_press(Message::SelectTab(tab_id))
        .class(tab_button_class(is_active));

        row = row.push(btn);
    }

    widget::container(row)
        .width(Length::Fill)
        .padding(Padding::from(2))
        .class(theme::Container::custom(tab_bar_container_style))
        .into()
}

fn tab_bar_container_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if cosmic.is_high_contrast {
        base
    } else if theme.transparent {
        Color {
            a: base.a.min(0.45),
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
            radius: cosmic.corner_radii.radius_s.into(),
        },
        snap: true,
        ..Default::default()
    }
}

fn pause_button_class(paused: bool, warn_color: Rgba8) -> theme::Button {
    let warn = rgba8_to_color(warn_color);
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let bg_layer = cosmic.background(theme.transparent);
        let comp = &bg_layer.component;

        let mut s = widget::button::Style::new();
        s.border_radius = cosmic.corner_radii.radius_xs.into();

        if paused {
            let fill_alpha = if pressed {
                0.30
            } else if hovered {
                0.24
            } else {
                0.18
            };
            s.background = Some(Background::Color(warn.scale_alpha(fill_alpha)));
            s.text_color = Some(warn);
            s.icon_color = Some(warn);
            s.border_width = if focused || cosmic.is_high_contrast {
                1.5
            } else {
                1.0
            };
            s.border_color = if focused {
                Color::from(cosmic.accent.base)
            } else {
                warn.scale_alpha(if cosmic.is_high_contrast { 0.95 } else { 0.55 })
            };
        } else {
            let fill = if pressed {
                Color::from(comp.pressed)
            } else if hovered {
                Color::from(comp.hover)
            } else if cosmic.is_high_contrast {
                Color::from(comp.base)
            } else if theme.transparent {
                let base = Color::from(comp.base);
                Color {
                    a: base.a.min(0.48),
                    ..base
                }
            } else {
                Color::from(comp.base).scale_alpha(0.75)
            };
            s.background = Some(Background::Color(fill));
            s.text_color = Some(comp.on.into());
            s.icon_color = Some(comp.on.into());
            s.border_width = if focused { 1.5 } else { 1.0 };
            s.border_color = if focused {
                Color::from(cosmic.accent.base)
            } else if cosmic.is_high_contrast {
                Color::from(bg_layer.divider)
            } else {
                Color::from(bg_layer.divider).scale_alpha(if hovered { 0.78 } else { 0.45 })
            };
        }
        s
    };

    theme::Button::Custom {
        active: Box::new(move |focused, theme| make_style(focused, theme, false, false)),
        disabled: Box::new(move |theme| make_style(false, theme, false, false)),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

fn header_icon_button_class(is_active: bool) -> theme::Button {
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let bg_layer = cosmic.background(theme.transparent);
        let comp = &bg_layer.component;

        let mut s = widget::button::Style::new();
        s.border_radius = cosmic.corner_radii.radius_xs.into();

        if is_active {
            s.background = Some(Background::Color(cosmic.accent.base.into()));
            s.text_color = Some(cosmic.accent.on.into());
            s.icon_color = Some(cosmic.accent.on.into());
            s.border_width = if focused {
                1.5
            } else if cosmic.is_high_contrast {
                1.0
            } else {
                0.0
            };
            s.border_color = if focused {
                Color::from(cosmic.accent.on)
            } else {
                Color::from(bg_layer.divider)
            };
        } else {
            s.background = if pressed {
                Some(Background::Color(comp.pressed.into()))
            } else if hovered {
                Some(Background::Color(comp.hover.into()))
            } else if cosmic.is_high_contrast {
                Some(Background::Color(comp.base.into()))
            } else {
                None
            };
            let on = if hovered || pressed || cosmic.is_high_contrast {
                Color::from(comp.on)
            } else {
                Color::from(bg_layer.on)
            };
            s.text_color = Some(on);
            s.icon_color = Some(on);
            s.border_width = if focused {
                1.5
            } else if cosmic.is_high_contrast || hovered || pressed {
                1.0
            } else {
                0.0
            };
            s.border_color = if focused {
                Color::from(cosmic.accent.base)
            } else if cosmic.is_high_contrast {
                Color::from(bg_layer.divider)
            } else {
                Color::from(bg_layer.divider).scale_alpha(0.55)
            };
        }
        s
    };

    theme::Button::Custom {
        active: Box::new(move |focused, theme| make_style(focused, theme, false, false)),
        disabled: Box::new(move |theme| make_style(false, theme, false, false)),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

fn tab_button_class(is_active: bool) -> theme::Button {
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let bg_layer = cosmic.background(theme.transparent);
        let comp = &bg_layer.component;

        let mut s = widget::button::Style::new();
        s.border_radius = cosmic.corner_radii.radius_xs.into();
        if is_active {
            s.background = Some(Background::Color(cosmic.accent.base.into()));
            s.text_color = Some(cosmic.accent.on.into());
            s.border_width = if focused {
                1.5
            } else if cosmic.is_high_contrast {
                1.0
            } else {
                0.0
            };
            s.border_color = if focused {
                Color::from(cosmic.accent.on)
            } else {
                Color::from(bg_layer.divider)
            };
        } else {
            s.background = if pressed {
                Some(Background::Color(comp.pressed.into()))
            } else if hovered {
                Some(Background::Color(comp.hover.into()))
            } else {
                None
            };
            let text = if hovered || pressed {
                Color::from(comp.on)
            } else {
                Color::from(bg_layer.on)
            };
            s.text_color = Some(text);
            s.border_width = if focused {
                1.5
            } else if cosmic.is_high_contrast && (hovered || pressed) {
                1.0
            } else {
                0.0
            };
            s.border_color = if focused {
                Color::from(cosmic.accent.base)
            } else {
                Color::from(bg_layer.divider)
            };
        }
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
    use super::*;

    #[test]
    fn header_tabs_preserve_all_eight_tabs_and_map_fans_to_sensors() {
        assert_eq!(HEADER_TABS.len(), 8);
        let labels: Vec<String> = HEADER_TABS
            .iter()
            .map(|&(id, _)| header_tab_label(id))
            .collect();
        assert_eq!(
            labels,
            vec![
                "Overview", "CPU", "GPU", "Sensors", "Storage", "Memory", "Net", "Power"
            ]
        );

        let sensors_entry = HEADER_TABS
            .iter()
            .find(|&&(id, _)| header_tab_label(id) == "Sensors")
            .expect("Sensors tab present");
        assert_eq!(sensors_entry.0, TabId::Sensors);

        let tab_ids: Vec<TabId> = HEADER_TABS.iter().map(|&(id, _)| id).collect();
        assert_eq!(
            tab_ids,
            vec![
                TabId::Overview,
                TabId::Cpu,
                TabId::Gpu,
                TabId::Sensors,
                TabId::Storage,
                TabId::Memory,
                TabId::Network,
                TabId::Power,
            ]
        );
    }

    #[test]
    fn header_tab_proportions_fit_416px_inner_width_without_clipping() {
        // 440 px target popup width minus 24 px outer padding = 416 px inner width.
        // Segmented bar has 2 px padding each side (4 px) + 7 * 2 px gaps (14 px) = 398 px.
        let gap_count = u16::try_from(HEADER_TABS.len() - 1).expect("tab count fits in u16");
        let available_px = 416.0_f32 - 4.0 - f32::from(gap_count) * 2.0;
        let total_portions: u32 = HEADER_TABS.iter().map(|&(_, p)| u32::from(p)).sum();

        let mut allocated_sum = 0.0_f32;
        for &(tab_id, portion) in HEADER_TABS {
            let label = header_tab_label(tab_id);
            #[allow(clippy::cast_precision_loss)]
            let slot_px = available_px * (f32::from(portion) / total_portions as f32);
            allocated_sum += slot_px;

            // Conservative worst-case sans-serif glyph budget at 11.0 px (6.5 px/char) + 4 px button padding.
            #[allow(clippy::cast_precision_loss)]
            let min_required_px = (label.chars().count() as f32) * 6.5 + 4.0;
            assert!(
                slot_px >= min_required_px,
                "tab {label:?} allocated {slot_px:.1}px < min required {min_required_px:.1}px"
            );
        }
        assert!((allocated_sum - available_px).abs() < 0.01);
    }

    #[test]
    fn power_profile_badge_formats_all_variants_cleanly() {
        assert_eq!(
            power_profile_badge_text(&PowerProfile::Performance).as_deref(),
            Some("Performance")
        );
        assert_eq!(
            power_profile_badge_text(&PowerProfile::Balanced).as_deref(),
            Some("Balanced")
        );
        assert_eq!(
            power_profile_badge_text(&PowerProfile::Battery).as_deref(),
            Some("Battery")
        );
        assert_eq!(
            power_profile_badge_text_for_host(&PowerProfile::Battery, false).as_deref(),
            Some("Power Saver")
        );
        assert_eq!(
            power_profile_badge_text(&PowerProfile::Other(String::from("  CustomEco  ")))
                .as_deref(),
            Some("CustomEco")
        );
        assert_eq!(
            power_profile_badge_text(&PowerProfile::Other(String::from("   "))),
            None
        );

        let long = power_profile_badge_text(&PowerProfile::Other(String::from(
            "UltraExtremeOverclockMode",
        )))
        .expect("non-empty custom profile");
        assert!(long.chars().count() <= MAX_CUSTOM_PROFILE_CHARS);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn header_tooltips_avoid_tab_bar_collision_and_fit_440px_popover() {
        assert_eq!(HEADER_TOOLTIP_POSITION, widget::tooltip::Position::Left);
        const { assert!(HEADER_TOOLTIP_GAP_PX >= 6.0) };

        // Right-aligned control cluster begins around x ≈ 300 px inside the 440 px popover
        // (12 px right margin + Close ~26 px + 4 + Settings ~26 px + 4 + Pause ~68 px = 140 px).
        let pause_left_edge_px = 440.0_f32 - 140.0;
        let longest_tip_chars = [
            fl!("header-pause-tooltip"),
            fl!("header-pause-resume-tooltip"),
            fl!("header-settings-tooltip"),
            fl!("header-settings-tooltip-active"),
            fl!("header-close-tooltip"),
        ]
        .iter()
        .map(|s| s.chars().count())
        .max()
        .unwrap_or(0);

        #[allow(clippy::cast_precision_loss)]
        let est_tooltip_w = (longest_tip_chars as f32) * 6.0 + 12.0;
        assert!(
            est_tooltip_w + HEADER_TOOLTIP_GAP_PX <= pause_left_edge_px,
            "tooltip ({est_tooltip_w:.1}px + gap) exceeds space left of controls ({pause_left_edge_px:.1}px)"
        );

        let cfg = PulseConfig::default();
        for paused in [false, true] {
            for active_tab in [TabId::Overview, TabId::Settings] {
                let _el = view(&HeaderProps {
                    config: &cfg,
                    snapshot: None,
                    theme_ctx: ThemeContext::cosmic_dark(),
                    active_tab,
                    paused,
                });
            }
        }
    }
}

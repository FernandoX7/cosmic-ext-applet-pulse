// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Popover header bar, Power Profile badge, Pause/Settings/Close controls, and tab navigation.
//!
//! Owned by the `header_footer` worker during Slice 5 parallel implementation.

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Color, Length, Padding};
use cosmic::{Element, theme, widget};
use pulse_config::{PulseConfig, Rgba8, TabId, ThemeContext};
use pulse_telemetry::{PowerProfile, SystemSnapshot};

use crate::applet::Message;
use crate::icons::PulseIcon;
use crate::widgets::status_badge;

/// Row 1 tabs in the popover navigation bar: `(tab_id, label, width_portion)`.
const TAB_ROW_PRIMARY: &[(TabId, &str, u16)] = &[
    (TabId::Overview, "Overview", 11),
    (TabId::Cpu, "CPU", 6),
    (TabId::Gpu, "GPU", 6),
    (TabId::Sensors, "Fans", 7),
    (TabId::Storage, "Storage", 9),
];

/// Row 2 tabs in the popover navigation bar: `(tab_id, label, width_portion)`.
const TAB_ROW_SECONDARY: &[(TabId, &str, u16)] = &[
    (TabId::Memory, "Memory", 9),
    (TabId::Network, "Net", 6),
    (TabId::Power, "Power", 7),
    (TabId::Settings, "Settings", 10),
];

/// Read-only view properties passed from `popup::view_popup` to [`view`].
#[derive(Debug)]
pub(crate) struct HeaderProps<'a> {
    pub(crate) config: &'a PulseConfig,
    pub(crate) snapshot: Option<&'a SystemSnapshot>,
    pub(crate) theme_ctx: ThemeContext,
    pub(crate) active_tab: TabId,
    pub(crate) paused: bool,
}

/// Renders the Pulse popover header row and accessible 2-row tab navigation strip.
pub(crate) fn view<'a>(props: &HeaderProps<'a>) -> Element<'a, Message> {
    let _ = props.config;
    let top_row = render_top_row(props);
    let tab_bar = render_tab_bar(props.active_tab);

    widget::column::with_capacity(2)
        .spacing(8)
        .width(Length::Fill)
        .push(top_row)
        .push(tab_bar)
        .into()
}

fn render_top_row<'a>(props: &HeaderProps<'a>) -> Element<'a, Message> {
    let icon = widget::icon(PulseIcon::Pulse.handle())
        .width(Length::Fixed(18.0))
        .height(Length::Fixed(18.0));

    let title = widget::text::title4("Pulse");

    let mut row = widget::row::with_capacity(7)
        .align_y(Alignment::Center)
        .spacing(6)
        .push(icon)
        .push(title)
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(profile) = props.snapshot.and_then(|s| s.power.active_profile.as_ref()) {
        let label = match profile {
            PowerProfile::Battery => "Battery",
            PowerProfile::Balanced => "Balanced",
            PowerProfile::Performance => "Performance",
            PowerProfile::Other(s) => s.as_str(),
        };
        row = row.push(status_badge(label, props.theme_ctx.accent));
    }

    if props.paused {
        row = row.push(status_badge("Paused", Rgba8::rgb(0xFB, 0xBF, 0x24)));
    }

    let pause_label = if props.paused { "Resume" } else { "Pause" };
    let pause_btn = widget::button::text(pause_label)
        .description(if props.paused {
            "Resume live telemetry updates"
        } else {
            "Pause live telemetry updates"
        })
        .on_press(Message::TogglePause)
        .padding([2, 6])
        .class(theme::Button::Text);

    let settings_btn = widget::button::text("Settings")
        .description("Open Pulse settings")
        .on_press(Message::OpenSettings)
        .padding([2, 6])
        .class(theme::Button::Text);

    let close_btn = widget::button::custom(widget::text::body("×"))
        .name("Close Pulse")
        .description("Close Pulse popover")
        .on_press(Message::ClosePopup)
        .padding([2, 6])
        .class(theme::Button::Text);

    row = row.push(pause_btn).push(settings_btn).push(close_btn);
    row.into()
}

fn render_tab_bar<'a>(active_tab: TabId) -> Element<'a, Message> {
    let build_row = |tabs: &'static [(TabId, &'static str, u16)]| -> Element<'a, Message> {
        let mut r = widget::row::with_capacity(tabs.len()).spacing(4);
        for &(tab_id, label, portion) in tabs {
            let is_active = tab_id == active_tab;
            let btn = widget::button::custom(
                widget::container(widget::text::caption(label).wrapping(Wrapping::None))
                    .width(Length::Fill)
                    .align_x(Horizontal::Center),
            )
            .name(label)
            .description(if is_active {
                format!("{label} tab, selected")
            } else {
                format!("Switch to {label} tab")
            })
            .selected(is_active)
            .width(Length::FillPortion(portion))
            .padding(Padding::from([4, 4]))
            .on_press(Message::SelectTab(tab_id))
            .class(tab_button_class(is_active));
            r = r.push(btn);
        }
        r.into()
    };

    widget::column::with_capacity(2)
        .push(build_row(TAB_ROW_PRIMARY))
        .push(build_row(TAB_ROW_SECONDARY))
        .spacing(4)
        .width(Length::Fill)
        .into()
}

fn tab_button_class(is_active: bool) -> theme::Button {
    let make_style = move |theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let mut s = widget::button::Style::new();
        s.border_radius = cosmic.corner_radii.radius_xs.into();
        if is_active {
            s.background = Some(Background::Color(cosmic.accent.base.into()));
            s.text_color = Some(cosmic.accent.on.into());
        } else if pressed {
            s.background = Some(Background::Color(cosmic.button.pressed.into()));
            s.text_color = Some(cosmic.button.on.into());
        } else if hovered {
            s.background = Some(Background::Color(cosmic.button.hover.into()));
            s.text_color = Some(cosmic.button.on.into());
        } else {
            s.background = Some(Background::Color(
                Color::from(cosmic.button.base).scale_alpha(0.45),
            ));
            s.text_color = Some(cosmic.on_bg_color().into());
        }
        s
    };

    theme::Button::Custom {
        active: Box::new(move |_focused, theme| make_style(theme, false, false)),
        disabled: Box::new(move |theme| make_style(theme, false, false)),
        hovered: Box::new(move |_focused, theme| make_style(theme, true, false)),
        pressed: Box::new(move |_focused, theme| make_style(theme, true, true)),
    }
}

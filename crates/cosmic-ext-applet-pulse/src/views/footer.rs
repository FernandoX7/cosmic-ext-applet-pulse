// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Popover footer bar with telemetry sweep status, Customize Top Bar shortcut,
//! and external System Monitor launcher (`cosmic-monitor` / `flatpak-spawn --host`).
//!
//! Owned by the `header_footer` worker during Slice 5 parallel implementation.

use cosmic::iced::{Alignment, Length};
use cosmic::{Element, theme, widget};
use pulse_config::{PulseConfig, TabId, ThemeContext};
use pulse_telemetry::SystemSnapshot;

use crate::applet::Message;

/// Read-only view properties passed from `popup::view_popup` to [`view`].
#[derive(Debug)]
pub(crate) struct FooterProps<'a> {
    pub(crate) config: &'a PulseConfig,
    pub(crate) snapshot: Option<&'a SystemSnapshot>,
    pub(crate) theme_ctx: ThemeContext,
    pub(crate) active_tab: TabId,
    pub(crate) paused: bool,
}

/// Renders the Pulse popover footer action bar.
pub(crate) fn view<'a>(props: &FooterProps<'a>) -> Element<'a, Message> {
    let _ = (props.theme_ctx, props.active_tab);

    let sweep_text = if props.paused {
        String::from("Paused")
    } else if let Some(s) = props.snapshot {
        format!(
            "{} µs · {} ms",
            s.timings.total_us,
            props.config.effective_open_poll_ms()
        )
    } else {
        format!("Poll {} ms", props.config.effective_open_poll_ms())
    };

    let customize_btn = widget::button::text("Customize Top Bar")
        .description("Configure top-bar pills and visual presets")
        .on_press(Message::OpenCustomizeTopBar)
        .padding([2, 6])
        .class(theme::Button::Text);

    let monitor_btn = widget::button::text("System Monitor")
        .description("Launch COSMIC System Monitor")
        .on_press(Message::LaunchSystemMonitor)
        .padding([2, 6])
        .class(theme::Button::Text);

    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(widget::text::caption(sweep_text))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(customize_btn)
        .push(monitor_btn)
        .into()
}

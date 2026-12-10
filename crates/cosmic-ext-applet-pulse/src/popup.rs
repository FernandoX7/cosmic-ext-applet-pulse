// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Floating COSMIC `popup_container` shell for Pulse.
//!
//! Overrides `libcosmic@3479b2fd`'s default `360.0 px` popup width clamp to a widened
//! `440.0 px` (`420.0–460.0 px`) dashboard layout so the 2-column Overview Bento grid
//! and Slice 7's RGBA Color/Hex Studio never clip, while preserving native COSMIC
//! Frosted Glass (`theme.frosted_applets`) translucency.

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length, Limits};
use cosmic::{Core, Element, font, widget};
use pulse_config::{PulseConfig, TabId, ThemeContext};
use pulse_telemetry::{HistoryPoint, SystemSnapshot};

use crate::applet::Message;
use crate::views::footer::{self, FooterProps};
use crate::views::header::{self, HeaderProps};
use crate::views::overview;
use crate::views::tabs::{self, TabContext, TabUiState};
use crate::widgets::charts::OverviewChartCaches;

/// Minimum floating popover width in logical pixels (overrides `libcosmic`'s 360 px clamp).
pub(crate) const POPUP_MIN_WIDTH: f32 = 420.0;

/// Target floating popover width in logical pixels for the 2-column Bento dashboard.
pub(crate) const POPUP_TARGET_WIDTH: f32 = 440.0;

/// Maximum floating popover width in logical pixels (overrides `libcosmic`'s 360 px clamp).
pub(crate) const POPUP_MAX_WIDTH: f32 = 460.0;

/// Maximum `Autosize` container height in logical pixels.
pub(crate) const POPUP_MAX_HEIGHT: f32 = 1000.0;

/// Maximum Wayland `xdg_positioner` height in logical pixels.
pub(crate) const POPUP_POSITIONER_MAX_HEIGHT: f32 = 1080.0;

/// Returns widened `Autosize` limits for `core.applet.popup_container(content)`.
pub(crate) fn popup_container_limits() -> Limits {
    Limits::NONE
        .min_height(1.0)
        .min_width(POPUP_MIN_WIDTH)
        .max_width(POPUP_MAX_WIDTH)
        .max_height(POPUP_MAX_HEIGHT)
}

/// Returns matching widened `xdg_positioner` size limits for `get_popup_settings`.
pub(crate) fn popup_positioner_limits() -> Limits {
    Limits::NONE
        .min_height(1.0)
        .min_width(POPUP_MIN_WIDTH)
        .max_width(POPUP_MAX_WIDTH)
        .max_height(POPUP_POSITIONER_MAX_HEIGHT)
}

/// Read-only view inputs passed from [`crate::applet::PulseApplet::view_window`] to [`view_popup`].
pub(crate) struct PopupViewProps<'a> {
    pub(crate) core: &'a Core,
    pub(crate) config: &'a PulseConfig,
    pub(crate) snapshot: Option<&'a SystemSnapshot>,
    pub(crate) history_60s: &'a [HistoryPoint],
    pub(crate) history_300s: &'a [HistoryPoint],
    pub(crate) theme_ctx: ThemeContext,
    pub(crate) active_tab: TabId,
    pub(crate) paused: bool,
    pub(crate) settings_focus_top_bar: bool,
    pub(crate) overview_caches: &'a OverviewChartCaches,
    pub(crate) tab_ui: &'a TabUiState,
    pub(crate) in_flatpak: bool,
}

/// Renders the complete Pulse floating popover shell wrapped in `core.applet.popup_container`
/// with widened `420–460 px` (`440 px` target) width limits.
pub(crate) fn view_popup<'a>(props: &PopupViewProps<'a>) -> Element<'a, Message> {
    let header_el = header::view(&HeaderProps {
        config: props.config,
        snapshot: props.snapshot,
        theme_ctx: props.theme_ctx,
        active_tab: props.active_tab,
        paused: props.paused,
    });
    let body_el = render_tab_body(props);
    let footer_el = footer::view(&FooterProps {
        config: props.config,
        snapshot: props.snapshot,
        theme_ctx: props.theme_ctx,
        active_tab: props.active_tab,
        paused: props.paused,
    });

    let content = widget::column::with_capacity(5)
        .push(header_el)
        .push(widget::divider::horizontal::default())
        .push(body_el)
        .push(widget::divider::horizontal::default())
        .push(footer_el)
        .spacing(8)
        .padding(12)
        .width(Length::Fixed(POPUP_TARGET_WIDTH));

    props
        .core
        .applet
        .popup_container(content)
        .limits(popup_container_limits())
        .into()
}

fn render_tab_body<'a>(props: &PopupViewProps<'a>) -> Element<'a, Message> {
    if props.active_tab == TabId::Settings {
        return render_settings_summary(props.config, props.settings_focus_top_bar);
    }

    let Some(snap) = props.snapshot else {
        return widget::container(widget::text::body("Sampling telemetry…"))
            .padding([16, 4])
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .into();
    };

    match props.active_tab {
        TabId::Overview => overview::view(
            props.config,
            snap,
            props.history_60s,
            props.theme_ctx,
            props.overview_caches,
            props.paused,
        ),
        TabId::Settings => render_settings_summary(props.config, props.settings_focus_top_bar),
        detail_tab => {
            let tab_ctx = TabContext::new(
                props.config,
                snap,
                props.history_60s,
                props.history_300s,
                props.theme_ctx,
                props.tab_ui,
                props.paused,
                props.in_flatpak,
            );
            match detail_tab {
                TabId::Cpu => tabs::tab_cpu::view(&tab_ctx),
                TabId::Gpu => tabs::tab_gpu::view(&tab_ctx),
                TabId::Sensors => tabs::tab_sensors::view(&tab_ctx),
                TabId::Storage => tabs::tab_storage::view(&tab_ctx),
                TabId::Memory => tabs::tab_memory::view(&tab_ctx),
                TabId::Network => tabs::tab_net::view(&tab_ctx),
                TabId::Power => tabs::tab_power::view(&tab_ctx),
                TabId::Overview | TabId::Settings => unreachable!(),
            }
        }
    }
}

fn kv_row<'a>(label: impl Into<String>, value: impl Into<String>) -> Element<'a, Message> {
    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(widget::text::caption(label.into()))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::body(value.into())
                .font(font::mono())
                .size(12.5)
                .wrapping(Wrapping::None),
        )
        .into()
}

fn render_settings_summary(config: &PulseConfig, focus_top_bar: bool) -> Element<'_, Message> {
    let mut col = widget::column::with_capacity(7)
        .spacing(6)
        .push(kv_row("Palette", config.theme.palette.display_name()))
        .push(kv_row(
            "Top-Bar Style",
            format!("{:?}", config.top_bar.container_style),
        ))
        .push(kv_row(
            "Pinned Items",
            format!("{}", config.top_bar.items.len()),
        ))
        .push(kv_row(
            "Poll (Closed / Open)",
            format!(
                "{}ms / {}ms",
                config.effective_closed_poll_ms(),
                config.effective_open_poll_ms()
            ),
        ))
        .push(kv_row(
            "Click Behavior",
            match config.click_behavior {
                pulse_config::ClickBehavior::OpenOverview => String::from("Open Overview"),
                pulse_config::ClickBehavior::JumpToTab(_) => String::from("Jump to Pill Tab"),
            },
        ));

    let note = if focus_top_bar {
        "Top Bar customization section selected — full interactive Top Bar & RGBA Studio arrives in Slice 7."
    } else {
        "Live cosmic-config v1 watching is active; full interactive editor arrives in Slice 7."
    };
    col = col.push(widget::text::caption(note));
    col.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_width_limits_override_libcosmic_360px_clamp_consistently() {
        let container = popup_container_limits();
        let positioner = popup_positioner_limits();

        assert!((container.min().width - 420.0).abs() < f32::EPSILON);
        assert!((container.max().width - 460.0).abs() < f32::EPSILON);
        assert!((positioner.min().width - 420.0).abs() < f32::EPSILON);
        assert!((positioner.max().width - 460.0).abs() < f32::EPSILON);
        assert!(POPUP_TARGET_WIDTH >= container.min().width);
        assert!(POPUP_TARGET_WIDTH <= container.max().width);
        assert!((POPUP_TARGET_WIDTH - 440.0).abs() < f32::EPSILON);
    }
}

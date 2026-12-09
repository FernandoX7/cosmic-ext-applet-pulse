// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! COSMIC panel applet UI for Pulse.

use std::time::Duration;

use cosmic::app::Task;
use cosmic::iced::platform_specific::shell::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Length, Subscription, window};
use cosmic::widget;
use cosmic::{Application, Core, Element};
use pulse_config::{APP_ID, PulseConfig};
use pulse_telemetry::{TelemetryCollector, TelemetrySnapshot};

/// Embedded clean-room symbolic SVG icon so panel rendering works both before
/// and after hicolor icon theme installation.
const PULSE_ICON_SVG: &[u8] = include_bytes!(
    "../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg"
);

/// Maximum number of temperature sensors shown in the initial popup summary.
const MAX_POPUP_TEMPS: usize = 6;

/// Messages handled by [`PulseApplet`].
#[derive(Debug, Clone)]
pub enum Message {
    /// Toggles the telemetry popup window.
    TogglePopup,
    /// Notification that a popup window closed.
    PopupClosed(window::Id),
    /// Periodic telemetry polling tick.
    Tick,
    /// Updated configuration pushed from `cosmic-config`.
    ConfigChanged(PulseConfig),
}

/// Main state for the Pulse COSMIC panel applet.
pub(crate) struct PulseApplet {
    core: Core,
    popup: Option<window::Id>,
    config: PulseConfig,
    collector: TelemetryCollector,
    snapshot: TelemetrySnapshot,
}

impl Application for PulseApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let config = PulseConfig::load();
        let mut collector = TelemetryCollector::new();
        let snapshot = collector.sample();

        let app = Self {
            core,
            popup: None,
            config,
            collector,
            snapshot,
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Self::Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let poll_ms = self.config.effective_poll_interval_ms();
        let ticker =
            cosmic::iced::time::every(Duration::from_millis(poll_ms)).map(|_| Message::Tick);

        let config_watch = self
            .core
            .watch_config::<PulseConfig>(Self::APP_ID)
            .map(|update| Message::ConfigChanged(update.config));

        Subscription::batch([ticker, config_watch])
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::TogglePopup => {
                if let Some(id) = self.popup.take() {
                    destroy_popup(id)
                } else {
                    let Some(main_window) = self.core.main_window_id() else {
                        return Task::none();
                    };
                    let new_id = window::Id::unique();
                    self.popup = Some(new_id);
                    let popup_settings =
                        self.core
                            .applet
                            .get_popup_settings(main_window, new_id, None, None, None);
                    get_popup(popup_settings)
                }
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
                Task::none()
            }
            Message::Tick => {
                self.snapshot = self.collector.sample();
                Task::none()
            }
            Message::ConfigChanged(config) => {
                self.config = config;
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let (icon_w, icon_h) = self.core.applet.suggested_size(true);
        let handle = widget::icon::from_svg_bytes(PULSE_ICON_SVG).symbolic(true);
        let icon = widget::icon(handle)
            .width(Length::Fixed(f32::from(icon_w)))
            .height(Length::Fixed(f32::from(icon_h)));

        let button = self
            .core
            .applet
            .button_from_element(icon, true)
            .on_press(Message::TogglePopup);

        self.core.applet.autosize_window(button).into()
    }

    fn view_window(&self, _id: window::Id) -> Element<'_, Self::Message> {
        let mut content = widget::column::with_capacity(8).spacing(8).padding(12);

        content = content.push(widget::text::title4("Pulse"));

        if self.config.show_cpu {
            let cpu_text = match self.snapshot.cpu_percent {
                Some(pct) => format!("CPU: {pct:.1}%"),
                None => String::from("CPU: sampling…"),
            };
            content = content.push(widget::text::body(cpu_text));
        }

        if self.config.show_memory {
            let mem_text = match self.snapshot.memory {
                Some(mem) => format!(
                    "Memory: {:.1} / {:.1} GiB ({:.1}%)",
                    mem.used_gib(),
                    mem.total_gib(),
                    mem.usage_percent(),
                ),
                None => String::from("Memory: unavailable"),
            };
            content = content.push(widget::text::body(mem_text));
        }

        if self.config.show_temperature {
            if self.snapshot.temperatures.is_empty() {
                content = content.push(widget::text::caption("Sensors: none detected"));
            } else {
                content = content.push(widget::divider::horizontal::default());
                for reading in self.snapshot.temperatures.iter().take(MAX_POPUP_TEMPS) {
                    let formatted = self.config.temperature_unit.format_celsius(reading.celsius);
                    content = content.push(widget::text::caption(format!(
                        "{}: {formatted}",
                        reading.label
                    )));
                }
            }
        }

        self.core.applet.popup_container(content).into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

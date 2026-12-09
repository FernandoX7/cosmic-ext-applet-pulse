// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Floating COSMIC `popup_container` shell for Pulse.
//!
//! Provides a clean header (`Pulse`), accessible tab bar (`Overview | CPU | GPU |
//! Fans | Storage | Memory | Net | Power | Settings`), live telemetry summary
//! panels ready for Slices 5–7, and a diagnostic footer.

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Core, Element, font, theme, widget};
use pulse_config::{PulseConfig, TabId};
use pulse_telemetry::{GpuPowerState, SystemSnapshot};

use crate::format::{
    fmt_bytes_compact, fmt_cpu_freq_mhz, fmt_fan_rpm, fmt_net_rate, fmt_percent, fmt_storage_rate,
    fmt_temp, fmt_watts,
};
use crate::icons::PulseIcon;

/// Row 1 tabs in the compact 360 px popup header bar: `(tab_id, label, width_portion)`.
const TAB_ROW_PRIMARY: &[(TabId, &str, u16)] = &[
    (TabId::Overview, "Overview", 11),
    (TabId::Cpu, "CPU", 6),
    (TabId::Gpu, "GPU", 6),
    (TabId::Sensors, "Fans", 7),
    (TabId::Storage, "Storage", 9),
];

/// Row 2 tabs in the compact 360 px popup header bar: `(tab_id, label, width_portion)`.
const TAB_ROW_SECONDARY: &[(TabId, &str, u16)] = &[
    (TabId::Memory, "Memory", 9),
    (TabId::Network, "Net", 6),
    (TabId::Power, "Power", 7),
    (TabId::Settings, "Settings", 10),
];

/// Renders the complete Pulse floating popover shell wrapped in `core.applet.popup_container`.
pub(crate) fn view_popup<'a, Message: Clone + 'static>(
    core: &'a Core,
    config: &'a PulseConfig,
    snapshot: Option<&'a SystemSnapshot>,
    active_tab: TabId,
    on_select_tab: impl Fn(TabId) -> Message + Copy + 'static,
    on_close: Message,
) -> Element<'a, Message> {
    let header = render_header(snapshot, on_close);
    let tab_bar = render_tab_bar(active_tab, on_select_tab);
    let body = render_tab_body(config, snapshot, active_tab);
    let footer = render_footer(config, snapshot, active_tab, on_select_tab);

    let content = widget::column::with_capacity(6)
        .push(header)
        .push(tab_bar)
        .push(widget::divider::horizontal::default())
        .push(body)
        .push(widget::divider::horizontal::default())
        .push(footer)
        .spacing(8)
        .padding(12)
        .width(Length::Fill);

    core.applet.popup_container(content).into()
}

fn render_header<Message: Clone + 'static>(
    snapshot: Option<&SystemSnapshot>,
    on_close: Message,
) -> Element<'_, Message> {
    let icon = widget::icon(PulseIcon::Pulse.handle())
        .width(Length::Fixed(18.0))
        .height(Length::Fixed(18.0));

    let title = widget::text::title4("Pulse");

    let mut row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(icon)
        .push(title)
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(profile) = snapshot.and_then(|s| s.power.active_profile.as_ref()) {
        let label = match profile {
            pulse_telemetry::PowerProfile::Battery => "Battery",
            pulse_telemetry::PowerProfile::Balanced => "Balanced",
            pulse_telemetry::PowerProfile::Performance => "Performance",
            pulse_telemetry::PowerProfile::Other(s) => s.as_str(),
        };
        row = row.push(
            widget::container(widget::text::caption(label))
                .padding([2, 6])
                .class(theme::Container::custom(|theme| {
                    let cosmic = theme.cosmic();
                    cosmic::iced::widget::container::Style {
                        background: Some(Background::Color(
                            Color::from(cosmic.accent.base).scale_alpha(0.18),
                        )),
                        text_color: Some(cosmic.accent_text_color().into()),
                        border: Border {
                            radius: cosmic.corner_radii.radius_xs.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                })),
        );
    }

    let close_btn = widget::button::custom(widget::text::body("×"))
        .name("Close Pulse")
        .description("Close Pulse popover")
        .on_press(on_close)
        .padding([2, 6])
        .class(theme::Button::Text);

    row = row.push(close_btn);
    row.into()
}

fn render_tab_bar<'a, Message: Clone + 'static>(
    active_tab: TabId,
    on_select_tab: impl Fn(TabId) -> Message + Copy + 'static,
) -> Element<'a, Message> {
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
            .on_press(on_select_tab(tab_id))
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

fn render_tab_body<'a, Message: 'a>(
    config: &'a PulseConfig,
    snapshot: Option<&'a SystemSnapshot>,
    active_tab: TabId,
) -> Element<'a, Message> {
    if active_tab == TabId::Settings {
        return render_settings_summary(config);
    }

    let Some(snap) = snapshot else {
        return widget::container(widget::text::body("Sampling telemetry…"))
            .padding([16, 4])
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .into();
    };

    match active_tab {
        TabId::Overview => render_overview(config, snap),
        TabId::Cpu => render_cpu_summary(config, snap),
        TabId::Gpu => render_gpu_summary(config, snap),
        TabId::Sensors => render_fans_sensors_summary(config, snap),
        TabId::Storage => render_storage_summary(config, snap),
        TabId::Memory => render_memory_summary(config, snap),
        TabId::Network => render_network_summary(config, snap),
        TabId::Power => render_power_summary(snap),
        TabId::Settings => render_settings_summary(config),
    }
}

fn kv_row<'a, Message: 'a>(
    label: impl Into<String>,
    value: impl Into<String>,
) -> Element<'a, Message> {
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

fn render_overview<'a, Message: 'a>(
    config: &'a PulseConfig,
    snap: &'a SystemSnapshot,
) -> Element<'a, Message> {
    let cpu_val = format!(
        "{}  ·  {}",
        fmt_percent(snap.cpu.usage_percent, 1),
        fmt_temp(snap.cpu.coretemp.package_celsius, config.units.temp, 0)
    );

    let mem_val = if snap.memory.total_kib > 0 {
        format!(
            "{} / {} ({})",
            fmt_bytes_compact(
                snap.memory.used_kib.saturating_mul(1024),
                config.units.size_standard,
                1
            ),
            fmt_bytes_compact(
                snap.memory.total_kib.saturating_mul(1024),
                config.units.size_standard,
                0
            ),
            fmt_percent(Some(snap.memory.usage_percent), 0),
        )
    } else {
        String::from("unavailable")
    };

    let gpu_val = if let Some(nv) = snap.nvidia_gpus.first() {
        match nv.power_state {
            GpuPowerState::SuspendedD3 => String::from("dGPU suspended (D3cold)"),
            GpuPowerState::Transitioning => String::from("dGPU waking…"),
            GpuPowerState::Active | GpuPowerState::Unknown => {
                #[allow(clippy::cast_precision_loss)]
                let pct = nv.gpu_util_percent.map(|v| v as f32);
                format!(
                    "{}  ·  {}",
                    fmt_percent(pct, 0),
                    fmt_temp(nv.temperature_celsius, config.units.temp, 0),
                )
            }
        }
    } else if let Some(drm) = snap.drm_gpus.first() {
        format!(
            "{}  ·  {}",
            fmt_percent(drm.gpu_busy_percent, 0),
            fmt_temp(drm.temperature_celsius, config.units.temp, 0),
        )
    } else {
        String::from("none detected")
    };

    let net_val = format!(
        "{}  {}",
        fmt_net_rate(
            '↓',
            snap.network.total_rx_bytes_per_sec,
            config.units.net,
            config.units.size_standard,
            1,
        ),
        fmt_net_rate(
            '↑',
            snap.network.total_tx_bytes_per_sec,
            config.units.net,
            config.units.size_standard,
            1,
        ),
    );

    let (disk_r, disk_w) = snap.storage.disks.iter().fold((0.0, 0.0), |(r, w), d| {
        (r + d.read_bytes_per_sec, w + d.write_bytes_per_sec)
    });
    let disk_val = format!(
        "{}  {}",
        fmt_storage_rate('↓', disk_r, config.units.size_standard, 1),
        fmt_storage_rate('↑', disk_w, config.units.size_standard, 1),
    );

    let mut col = widget::column::with_capacity(7)
        .spacing(6)
        .push(kv_row("CPU", cpu_val))
        .push(kv_row("GPU", gpu_val))
        .push(kv_row("Memory", mem_val))
        .push(kv_row("Storage I/O", disk_val))
        .push(kv_row("Network", net_val));

    if let Some(bat) = snap.power.batteries.first() {
        let bat_val = format!(
            "{}  ·  {}",
            fmt_percent(bat.capacity_percent, 0),
            fmt_watts(bat.power_watts, 1),
        );
        col = col.push(kv_row("Battery", bat_val));
    }

    if let Some(fastest) = snap.hwmon.fans.iter().max_by_key(|f| f.rpm) {
        col = col.push(kv_row(
            "Max Fan",
            fmt_fan_rpm(Some(fastest.rpm)).to_string(),
        ));
    }

    col.into()
}

fn render_cpu_summary<'a, Message: 'a>(
    config: &'a PulseConfig,
    snap: &'a SystemSnapshot,
) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(6)
        .spacing(6)
        .push(kv_row(
            "Aggregate Usage",
            fmt_percent(snap.cpu.usage_percent, 1).to_string(),
        ))
        .push(kv_row(
            "Package Temp",
            fmt_temp(snap.cpu.coretemp.package_celsius, config.units.temp, 1).to_string(),
        ))
        .push(kv_row(
            "Avg Frequency",
            fmt_cpu_freq_mhz(snap.cpu.avg_freq_mhz).to_string(),
        ))
        .push(kv_row("Logical Cores", format!("{}", snap.cpu.cores.len())));

    if let Some(load) = snap.cpu.load_avg {
        col = col.push(kv_row(
            "Load Avg (1/5/15m)",
            format!("{:.2} / {:.2} / {:.2}", load.one, load.five, load.fifteen),
        ));
    }

    if let Some(ref gov) = snap.cpu.governor {
        col = col.push(kv_row("Governor", gov.clone()));
    }

    col.into()
}

fn render_gpu_summary<'a, Message: 'a>(
    config: &'a PulseConfig,
    snap: &'a SystemSnapshot,
) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(6).spacing(6);

    if snap.nvidia_gpus.is_empty() && snap.drm_gpus.is_empty() {
        return col
            .push(widget::text::caption("No supported GPUs detected"))
            .into();
    }

    for nv in &snap.nvidia_gpus {
        let status = match nv.power_state {
            GpuPowerState::SuspendedD3 => String::from("Suspended (D3cold)"),
            GpuPowerState::Transitioning => String::from("Waking…"),
            GpuPowerState::Active | GpuPowerState::Unknown => {
                #[allow(clippy::cast_precision_loss)]
                let pct = nv.gpu_util_percent.map(|v| v as f32);
                format!(
                    "{} · {} · {}",
                    fmt_percent(pct, 0),
                    fmt_temp(nv.temperature_celsius, config.units.temp, 0),
                    fmt_watts(nv.power_draw_watts, 0),
                )
            }
        };
        col = col.push(kv_row(nv.name.clone(), status));
    }

    for drm in &snap.drm_gpus {
        let status = format!(
            "{} · {}",
            fmt_percent(drm.gpu_busy_percent, 0),
            drm.act_freq_mhz
                .or(drm.cur_freq_mhz)
                .map_or_else(|| String::from("-- MHz"), |m| format!("{m} MHz")),
        );
        col = col.push(kv_row(
            format!("{} ({})", drm.card_name, drm.driver),
            status,
        ));
    }

    col.into()
}

fn render_fans_sensors_summary<'a, Message: 'a>(
    config: &'a PulseConfig,
    snap: &'a SystemSnapshot,
) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(8).spacing(5);

    if snap.hwmon.fans.is_empty() {
        col = col.push(kv_row("Fans", "none detected"));
    } else {
        for fan in snap.hwmon.fans.iter().take(4) {
            col = col.push(kv_row(
                format!("{}: {}", fan.chip_name, fan.label),
                fmt_fan_rpm(Some(fan.rpm)).to_string(),
            ));
        }
    }

    let mut temp_shown = 0_usize;
    for (chip, sensor) in snap.hwmon.all_temperatures() {
        if config.is_sensor_id_hidden(&sensor.id) {
            continue;
        }
        let key = sensor.id.canonical_key();
        let label = config.resolve_sensor_label(&key, &sensor.label);
        col = col.push(kv_row(
            format!("{}: {label}", chip.chip_name),
            fmt_temp(Some(sensor.value), config.units.temp, 1).to_string(),
        ));
        temp_shown += 1;
        if temp_shown >= 5 {
            break;
        }
    }

    if temp_shown == 0 && snap.hwmon.fans.is_empty() {
        col = col.push(widget::text::caption("No hwmon sensors detected"));
    }

    col.into()
}

fn render_storage_summary<'a, Message: 'a>(
    config: &'a PulseConfig,
    snap: &'a SystemSnapshot,
) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(8).spacing(5);

    if snap.storage.disks.is_empty() {
        col = col.push(kv_row("Block Devices", "none detected"));
    } else {
        for disk in snap.storage.disks.iter().take(3) {
            let io = format!(
                "{} {}",
                fmt_storage_rate('↓', disk.read_bytes_per_sec, config.units.size_standard, 1),
                fmt_storage_rate('↑', disk.write_bytes_per_sec, config.units.size_standard, 1),
            );
            col = col.push(kv_row(disk.name.clone(), io));
        }
    }

    for mount in snap.storage.mounts.iter().take(3) {
        col = col.push(kv_row(
            mount.mount_point.clone(),
            format!(
                "{} ({})",
                fmt_bytes_compact(mount.used_bytes, config.units.size_standard, 1),
                fmt_percent(Some(mount.usage_percent), 0),
            ),
        ));
    }

    if !snap.storage.smart.is_empty() {
        for smart in snap.storage.smart.iter().take(2) {
            let health = match smart.healthy {
                Some(true) => "Healthy",
                Some(false) => "Warning",
                None => "Unknown",
            };
            col = col.push(kv_row(
                format!("SMART {}", smart.device_name),
                format!(
                    "{health} · {}",
                    fmt_temp(smart.temperature_celsius, config.units.temp, 0)
                ),
            ));
        }
    }

    col.into()
}

fn render_memory_summary<'a, Message: 'a>(
    config: &'a PulseConfig,
    snap: &'a SystemSnapshot,
) -> Element<'a, Message> {
    let mem = &snap.memory;
    let std = config.units.size_standard;

    let mut col = widget::column::with_capacity(6)
        .spacing(6)
        .push(kv_row(
            "Used RAM",
            format!(
                "{} / {} ({})",
                fmt_bytes_compact(mem.used_kib.saturating_mul(1024), std, 1),
                fmt_bytes_compact(mem.total_kib.saturating_mul(1024), std, 1),
                fmt_percent(Some(mem.usage_percent), 1),
            ),
        ))
        .push(kv_row(
            "Available",
            fmt_bytes_compact(mem.available_kib.saturating_mul(1024), std, 1).to_string(),
        ))
        .push(kv_row(
            "Cache + Buffers",
            fmt_bytes_compact(
                mem.cached_kib
                    .saturating_add(mem.buffers_kib)
                    .saturating_mul(1024),
                std,
                1,
            )
            .to_string(),
        ));

    if mem.swap_total_kib > 0 {
        col = col.push(kv_row(
            "Swap",
            format!(
                "{} / {}",
                fmt_bytes_compact(mem.swap_used_kib.saturating_mul(1024), std, 1),
                fmt_bytes_compact(mem.swap_total_kib.saturating_mul(1024), std, 1),
            ),
        ));
    }

    if let Some(zram) = mem.zram_devices.first() {
        let ratio = zram
            .compression_ratio()
            .map_or_else(|| String::from("--"), |r| format!("{r:.2}×"));
        col = col.push(kv_row(format!("ZRAM ({})", zram.name), ratio));
    }

    col.into()
}

fn render_network_summary<'a, Message: 'a>(
    config: &'a PulseConfig,
    snap: &'a SystemSnapshot,
) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(6).spacing(5);

    let physical: Vec<_> = snap
        .network
        .interfaces
        .iter()
        .filter(|i| !i.is_virtual)
        .take(4)
        .collect();

    if physical.is_empty() {
        return col
            .push(widget::text::caption(
                "No physical network interfaces detected",
            ))
            .into();
    }

    for nic in physical {
        let rates = format!(
            "{}  {}",
            fmt_net_rate(
                '↓',
                nic.rx_bytes_per_sec,
                config.units.net,
                config.units.size_standard,
                1,
            ),
            fmt_net_rate(
                '↑',
                nic.tx_bytes_per_sec,
                config.units.net,
                config.units.size_standard,
                1,
            ),
        );
        let label = match nic.wifi.as_ref().and_then(|w| w.ssid.as_deref()) {
            Some(ssid) => format!("{} ({ssid})", nic.name),
            None => nic.name.clone(),
        };
        col = col.push(kv_row(label, rates));
    }

    col.into()
}

fn render_power_summary<'a, Message: 'a>(snap: &'a SystemSnapshot) -> Element<'a, Message> {
    let mut col = widget::column::with_capacity(6).spacing(6);

    let ac_str = match snap.power.ac_online {
        Some(true) => "Connected",
        Some(false) => "On Battery",
        None => "Unknown",
    };
    col = col.push(kv_row("AC Power", ac_str));

    if let Some(ref mode) = snap.power.graphics_mode {
        col = col.push(kv_row("Graphics Mode", format!("{mode:?}")));
    }

    if snap.power.batteries.is_empty() {
        col = col.push(widget::text::caption("No batteries detected"));
    } else {
        for bat in &snap.power.batteries {
            col = col.push(kv_row(
                format!("{} ({:?})", bat.name, bat.status),
                format!(
                    "{} · {}",
                    fmt_percent(bat.capacity_percent, 0),
                    fmt_watts(bat.power_watts, 1),
                ),
            ));
            if let Some(health) = bat.health_percent {
                col = col.push(kv_row(
                    "Battery Health",
                    fmt_percent(Some(health), 1).to_string(),
                ));
            }
        }
    }

    col.into()
}

fn render_settings_summary<'a, Message: 'a>(config: &'a PulseConfig) -> Element<'a, Message> {
    widget::column::with_capacity(6)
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
        ))
        .push(widget::text::caption(
            "Live cosmic-config v1 watching is active; full interactive editor arrives in Slice 7.",
        ))
        .into()
}

fn render_footer<'a, Message: Clone + 'static>(
    config: &'a PulseConfig,
    snapshot: Option<&'a SystemSnapshot>,
    active_tab: TabId,
    on_select_tab: impl Fn(TabId) -> Message + Copy + 'static,
) -> Element<'a, Message> {
    let sweep_text = match snapshot {
        Some(s) => format!(
            "Sweep: {} µs · {} ms",
            s.timings.total_us,
            config.effective_open_poll_ms()
        ),
        None => format!("Poll: {} ms", config.effective_open_poll_ms()),
    };

    let target_tab = if active_tab == TabId::Settings {
        TabId::Overview
    } else {
        TabId::Settings
    };
    let toggle_label = if active_tab == TabId::Settings {
        "Overview"
    } else {
        "Settings"
    };

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .push(widget::text::caption(sweep_text))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::button::text(toggle_label)
                .description(if active_tab == TabId::Settings {
                    "Return to Overview tab"
                } else {
                    "Open Settings tab"
                })
                .on_press(on_select_tab(target_tab))
                .padding([2, 6])
                .class(theme::Button::Text),
        )
        .into()
}

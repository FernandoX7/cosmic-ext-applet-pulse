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
use pulse_telemetry::{GpuPowerState, HistoryPoint, SystemSnapshot};

use crate::applet::Message;
use crate::format::{
    fmt_bytes_compact, fmt_cpu_freq_mhz, fmt_fan_rpm, fmt_net_rate, fmt_percent, fmt_storage_rate,
    fmt_temp, fmt_watts,
};
use crate::views::footer::{self, FooterProps};
use crate::views::header::{self, HeaderProps};
use crate::views::overview;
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
    pub(crate) theme_ctx: ThemeContext,
    pub(crate) active_tab: TabId,
    pub(crate) paused: bool,
    pub(crate) settings_focus_top_bar: bool,
    pub(crate) overview_caches: &'a OverviewChartCaches,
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
        TabId::Cpu => render_cpu_summary(props.config, snap),
        TabId::Gpu => render_gpu_summary(props.config, snap),
        TabId::Sensors => render_fans_sensors_summary(props.config, snap),
        TabId::Storage => render_storage_summary(props.config, snap),
        TabId::Memory => render_memory_summary(props.config, snap),
        TabId::Network => render_network_summary(props.config, snap),
        TabId::Power => render_power_summary(snap),
        TabId::Settings => render_settings_summary(props.config, props.settings_focus_top_bar),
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

fn render_cpu_summary<'a>(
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

fn render_gpu_summary<'a>(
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

fn render_fans_sensors_summary<'a>(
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

fn render_storage_summary<'a>(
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

fn render_memory_summary<'a>(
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

fn render_network_summary<'a>(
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

fn render_power_summary(snap: &SystemSnapshot) -> Element<'_, Message> {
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
